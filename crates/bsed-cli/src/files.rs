use std::{
    ffi::{OsStr, OsString},
    fs::{self, File, Permissions},
    io::{self, BufWriter, Read, Seek, SeekFrom, Write},
    ops::Range,
    path::Path,
};

use crate::{
    input::WindowInput,
    platform::{
        durable::{self, Durability},
        fsid::{self, FileId},
        publish::{Directory, OpenMode},
    },
};
use anyhow::{Context, Result, ensure};
use tempfile::NamedTempFile;

pub fn stdin_path(path: &Path) -> bool {
    path == Path::new("-")
}

pub fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

fn is_regular_disk_file(stat: &fs::Metadata) -> bool {
    if !stat.is_file() {
        return false;
    }
    #[cfg(windows)]
    {
        // On Windows, `GetFileInformationByHandle` on an anonymous/named pipe leaves
        // `file_attributes` and file timestamps zeroed while reporting `is_file() == true`
        // and the currently buffered pipe byte count as `len()`.
        use std::os::windows::fs::MetadataExt;
        stat.file_attributes() != 0 && stat.creation_time() != 0 && stat.last_write_time() != 0
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// The origin is the descriptor's current position for redirected regular stdin.
/// Reading the descriptor directly leaves the rest of a bounded pipe for its next reader.
pub fn open_input(path: &Path) -> Result<(File, u64, Option<u64>)> {
    let mut file = if stdin_path(path) {
        #[cfg(unix)]
        {
            use std::os::fd::AsFd;
            File::from(io::stdin().as_fd().try_clone_to_owned()?)
        }
        #[cfg(windows)]
        {
            use std::os::windows::io::AsHandle;
            File::from(io::stdin().as_handle().try_clone_to_owned()?)
        }
    } else {
        File::open(path).with_context(|| format!("open {}", path.display()))?
    };
    if let Ok(stat) = file.metadata()
        && is_regular_disk_file(&stat)
        && let Ok(origin) = file.stream_position()
    {
        return Ok((file, origin, Some(stat.len().saturating_sub(origin))));
    }
    Ok((file, 0, None))
}

/// A seekable input handle whose logical bytes `0..len` start at `origin` in
/// `file`. Regular files and redirected seekable stdin are used directly in
/// O(1) RAM; non-seekable streams (piped stdin, FIFOs) are spooled once into an
/// anonymous temporary file so container inspection and command execution never
/// double-read or drain the pipe.
pub struct PreparedInput {
    pub file: File,
    pub origin: u64,
    pub len: u64,
    pub spooled: bool,
}

impl PreparedInput {
    pub fn from_file(file: File, origin: u64, len: u64) -> Self {
        Self {
            file,
            origin,
            len,
            spooled: false,
        }
    }

    pub fn reader(&self, offset: u64, length: Option<u64>) -> io::Result<Box<dyn Read>> {
        if offset >= self.len {
            return Ok(Box::new(io::empty()));
        }
        let mut file = self.file.try_clone()?;
        file.seek(SeekFrom::Start(self.origin + offset))?;
        let remaining = self.len - offset;
        let take = length.map_or(remaining, |l| l.min(remaining));
        Ok(Box::new(file.take(take)))
    }

    pub(crate) fn window_input(&self, window: Range<u64>) -> io::Result<WindowInput<File>> {
        WindowInput::from_seekable(self.file.try_clone()?, self.origin, self.len, window)
    }

    /// Positional reader over logical bytes `0..len` that never mutates the
    /// underlying kernel open-file-description offset (critical for redirected stdin).
    pub fn region_reader(&self) -> io::Result<RegionReader> {
        Ok(RegionReader {
            file: self.file.try_clone()?,
            origin: self.origin,
            len: self.len,
            pos: 0,
        })
    }
}

/// Bounded positional `Read + Seek` view of logical bytes `0..len` at `origin` inside a `File`.
pub struct RegionReader {
    file: File,
    origin: u64,
    len: u64,
    pos: u64,
}

impl Read for RegionReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.len {
            return Ok(0);
        }
        let avail = (self.len - self.pos).min(buf.len() as u64) as usize;
        let n =
            crate::platform::io::read_at(&self.file, self.origin + self.pos, &mut buf[..avail])?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for RegionReader {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let next = match from {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::Current(delta) => self.pos.checked_add_signed(delta),
            SeekFrom::End(delta) => self.len.checked_add_signed(delta),
        }
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid seek position"))?;
        self.pos = next.min(self.len);
        Ok(self.pos)
    }
}

/// Open `path` as a seekable [`PreparedInput`], spooling pipes/FIFOs once into
/// an anonymous temporary file.
pub fn prepare_seekable(path: &Path) -> Result<PreparedInput> {
    let (mut input, origin, length) = open_input(path)?;
    if let Some(len) = length {
        if len == 0 && origin == 0 {
            let mut first = [0u8; 1];
            match input.read_exact(&mut first) {
                Ok(()) => {
                    let mut tmp =
                        tempfile::tempfile().context("create temporary file for stream input")?;
                    tmp.write_all(&first)?;
                    let rest = io::copy(&mut input, &mut tmp)?;
                    return Ok(PreparedInput {
                        file: tmp,
                        origin: 0,
                        len: rest + 1,
                        spooled: true,
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {}
                Err(e) => return Err(e.into()),
            }
        }
        return Ok(PreparedInput {
            file: input,
            origin,
            len,
            spooled: false,
        });
    }
    let mut tmp = tempfile::tempfile().context("create temporary file for stream input")?;
    let len = io::copy(&mut input, &mut tmp)?;
    Ok(PreparedInput {
        file: tmp,
        origin: 0,
        len,
        spooled: true,
    })
}

pub fn reader(path: &Path, offset: u64, length: Option<u64>) -> Result<Box<dyn Read>> {
    let (mut file, origin, size) = open_input(path)?;
    if offset != 0 {
        if let Some(size) = size {
            if offset > size {
                return Ok(Box::new(io::empty()));
            }
            file.seek(SeekFrom::Start(origin + offset))?;
        } else if io::copy(&mut (&mut file).take(offset), &mut io::sink())? != offset {
            return Ok(Box::new(io::empty()));
        }
    }
    Ok(Box::new(file.take(length.unwrap_or(u64::MAX))))
}

pub fn read_all(path: &Path) -> Result<Vec<u8>> {
    if stdin_path(path) {
        let mut bytes = Vec::new();
        io::stdin().lock().read_to_end(&mut bytes)?;
        Ok(bytes)
    } else {
        fs::read(path).with_context(|| format!("read {}", path.display()))
    }
}

/// Keep creation, cleanup and rename relative to the same open directory.
pub struct StagedFile<'a> {
    directory: &'a Directory,
    temporary: NamedTempFile,
    leaf: OsString,
    published: bool,
}

impl<'a> StagedFile<'a> {
    pub fn new(directory: &'a Directory, parent: &Path) -> Result<Self> {
        // CreateNew grants the handle access to restore a Windows DACL.
        let temporary = tempfile::Builder::new()
            .prefix(".bsed-")
            .disable_cleanup(true)
            .make_in(parent, |path| {
                let leaf = path
                    .file_name()
                    .ok_or_else(|| io::Error::other("invalid staging name"))?;
                directory.open_leaf(leaf, OpenMode::CreateNew)
            })?;
        let leaf = temporary
            .path()
            .file_name()
            .context("invalid staging name")?
            .to_owned();
        Ok(Self {
            directory,
            temporary,
            leaf,
            published: false,
        })
    }

    pub fn file(&self) -> &File {
        self.temporary.as_file()
    }

    pub fn publish(
        mut self,
        name: &OsStr,
        original: Option<FileId>,
        recheck: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        durable::sync_file(self.file(), Durability::Full)?;
        let id = fsid::id(self.file())?;
        recheck()?;
        if let Some(original) = original {
            self.directory
                .rename_replace(&self.leaf, id, name, Some(original))?;
        } else {
            self.directory.rename_noclobber(&self.leaf, name)?;
        }
        self.published = true;
        self.directory
            .sync(Durability::Full)
            .context("file was published but its directory could not be synced")?;
        Ok(())
    }
}

impl Drop for StagedFile<'_> {
    fn drop(&mut self) {
        if !self.published {
            let _ = self.directory.remove(&self.leaf);
        }
    }
}

/// Keep named outputs private until the entire operation has succeeded.
pub fn output(
    path: Option<&Path>,
    stdout: &mut dyn Write,
    permissions: Option<Permissions>,
    write: impl FnOnce(&mut dyn Write) -> Result<()>,
) -> Result<()> {
    output_if(path, stdout, permissions, |out, _| {
        write(out)?;
        Ok(true)
    })
}

/// A recursive search can exclude its own staging file and decide whether
/// the report should be published after traversal.
pub fn output_if(
    path: Option<&Path>,
    stdout: &mut dyn Write,
    permissions: Option<Permissions>,
    write: impl FnOnce(&mut dyn Write, Option<&Path>) -> Result<bool>,
) -> Result<()> {
    let Some(path) = path.filter(|path| !stdin_path(path)) else {
        write(stdout, None)?;
        return Ok(());
    };
    named_output(path, permissions, |file, stage| {
        let mut out = BufWriter::new(file);
        let publish = write(&mut out, Some(stage))?;
        if publish {
            out.flush()?;
        }
        Ok(publish)
    })
}

pub fn named_output(
    path: &Path,
    permissions: Option<Permissions>,
    write: impl FnOnce(&File, &Path) -> Result<bool>,
) -> Result<()> {
    named_output_checked(path, permissions, write, || Ok(()))
}

pub fn named_output_checked(
    path: &Path,
    permissions: Option<Permissions>,
    write: impl FnOnce(&File, &Path) -> Result<bool>,
    recheck: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let parent = fs::canonicalize(parent(path))
        .with_context(|| format!("open parent of {}", path.display()))?;
    let directory = Directory::open(&parent)?;
    let temp = StagedFile::new(&directory, &parent)
        .with_context(|| format!("stage {}", path.display()))?;
    if !write(temp.file(), temp.temporary.path())? {
        return Ok(());
    }
    if let Some(mode) = permissions.or_else(crate::platform::publish::default_output_permissions) {
        temp.file().set_permissions(mode)?;
    }
    temp.publish(
        path.file_name().context("invalid output file name")?,
        None,
        recheck,
    )
    .with_context(|| format!("create new output {}", path.display()))?;
    Ok(())
}

pub fn checked_range(size: u64, offset: Option<u64>, length: Option<u64>) -> Result<(u64, u64)> {
    let start = offset.unwrap_or(0);
    ensure!(
        start <= size,
        "offset {start:#x} exceeds file size {size:#x}"
    );
    Ok((start, start + length.unwrap_or(u64::MAX).min(size - start)))
}
