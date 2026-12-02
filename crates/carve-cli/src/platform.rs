//! Standalone filesystem, locking, and atomic publication helpers for `carve-cli`.

use std::{
    ffi::OsStr,
    fs::{self, File},
    io as std_io,
    path::{Component, Path},
    time::SystemTime,
};

pub mod io {
    use std::{fs::File, io, ops::Range};

    pub fn read_exact_at(file: &File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.read_exact_at(buf, offset)
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            let mut at = offset;
            let mut rest = buf;
            while !rest.is_empty() {
                let n = file.seek_read(rest, at)?;
                if n == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "failed to fill whole buffer",
                    ));
                }
                at = at.checked_add(n as u64).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "file offset overflow")
                })?;
                rest = &mut rest[n..];
            }
            Ok(())
        }
    }

    pub fn write_all_at(file: &File, offset: u64, buf: &[u8]) -> io::Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.write_all_at(buf, offset)
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            let mut at = offset;
            let mut rest = buf;
            while !rest.is_empty() {
                let n = file.seek_write(rest, at)?;
                if n == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "failed to write whole buffer",
                    ));
                }
                at = at.checked_add(n as u64).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "file offset overflow")
                })?;
                rest = &rest[n..];
            }
            Ok(())
        }
    }

    pub fn next_data_range(_file: &File, range: Range<u64>) -> io::Result<Option<Range<u64>>> {
        if range.start < range.end {
            Ok(Some(range))
        } else {
            Ok(None)
        }
    }
}

pub mod durable {
    use std::{fs::File, io};

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Durability {
        Full,
    }

    pub fn sync_file(file: &File, _durability: Durability) -> io::Result<()> {
        #[cfg(unix)]
        {
            rustix::fs::fsync(file).map_err(io::Error::from)
        }
        #[cfg(not(unix))]
        {
            file.sync_all()
        }
    }
}

pub mod lock {
    use std::fs::{File, TryLockError};

    pub fn try_exclusive(file: &File) -> Result<(), TryLockError> {
        file.try_lock()
    }
}

pub mod fsid {
    use std::{fs::File, io, path::Path, time::SystemTime};

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub struct FileId {
        pub dev: u64,
        pub ino: u64,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct FileStamp {
        pub id: FileId,
        pub len: u64,
        pub modified: Option<SystemTime>,
        pub ctime: Option<(i64, i64)>,
    }

    pub fn id(file: &File) -> io::Result<FileId> {
        Ok(stamp(file)?.id)
    }

    pub fn stamp(file: &File) -> io::Result<FileStamp> {
        let meta = file.metadata()?;
        if !meta.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "not a regular file",
            ));
        }
        stamp_from_meta(&meta)
    }

    pub fn stamp_path(path: &Path) -> io::Result<FileStamp> {
        let meta = std::fs::metadata(path)?;
        if !meta.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "not a regular file",
            ));
        }
        stamp_from_meta(&meta)
    }

    fn stamp_from_meta(meta: &std::fs::Metadata) -> io::Result<FileStamp> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            Ok(FileStamp {
                id: FileId {
                    dev: meta.dev(),
                    ino: meta.ino(),
                },
                len: meta.len(),
                modified: meta.modified().ok(),
                ctime: Some((meta.ctime(), meta.ctime_nsec())),
            })
        }
        #[cfg(not(unix))]
        {
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() == 0
                    || meta.creation_time() == 0
                    || meta.last_write_time() == 0
                {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "not a regular file",
                    ));
                }
            }
            Ok(FileStamp {
                id: FileId {
                    dev: 0,
                    ino: meta.len(),
                },
                len: meta.len(),
                modified: meta.modified().ok(),
                ctime: None,
            })
        }
    }
}

pub mod publish {
    use super::*;
    use durable::Durability;
    use fsid::FileId;

    #[derive(Debug)]
    pub struct Directory {
        #[cfg(unix)]
        file: File,
        #[cfg(not(unix))]
        path: std::path::PathBuf,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
    pub enum OpenMode {
        Read,
        ReadWrite,
        CreateNew,
        OpenOrCreate,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
    pub enum Classes {
        Identity,
    }

    #[derive(Clone, Debug)]
    pub struct MetadataSnapshot {
        pub mode: Option<u32>,
        pub accessed: Option<SystemTime>,
        pub modified: Option<SystemTime>,
        pub permissions: fs::Permissions,
    }

    fn valid_leaf(leaf: &OsStr) -> bool {
        if leaf.is_empty() {
            return false;
        }
        let mut components = Path::new(leaf).components();
        matches!(components.next(), Some(Component::Normal(_))) && components.next().is_none()
    }

    fn check_leaf(leaf: &OsStr) -> std_io::Result<()> {
        if valid_leaf(leaf) {
            Ok(())
        } else {
            Err(std_io::Error::new(
                std_io::ErrorKind::InvalidInput,
                "not a single valid path component",
            ))
        }
    }

    impl Directory {
        pub fn open(path: &Path) -> std_io::Result<Self> {
            #[cfg(unix)]
            {
                use rustix::fs::{Mode, OFlags, open};
                let fd = open(
                    path,
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW,
                    Mode::empty(),
                )
                .map_err(std_io::Error::from)?;
                Ok(Self {
                    file: File::from(fd),
                })
            }
            #[cfg(not(unix))]
            {
                let meta = fs::symlink_metadata(path)?;
                if !meta.is_dir() {
                    return Err(std_io::Error::new(
                        std_io::ErrorKind::InvalidInput,
                        "not a directory",
                    ));
                }
                Ok(Self {
                    path: path.to_path_buf(),
                })
            }
        }

        pub fn open_leaf(&self, leaf: &OsStr, mode: OpenMode) -> std_io::Result<File> {
            check_leaf(leaf)?;
            #[cfg(unix)]
            {
                use rustix::fs::{Mode, OFlags, openat};
                let flags = match mode {
                    OpenMode::Read => OFlags::RDONLY | OFlags::NOFOLLOW,
                    OpenMode::ReadWrite => OFlags::RDWR | OFlags::NOFOLLOW,
                    OpenMode::CreateNew => {
                        OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW
                    }
                    OpenMode::OpenOrCreate => OFlags::RDWR | OFlags::CREATE | OFlags::NOFOLLOW,
                };
                let file_mode = Mode::from_raw_mode(0o600);
                let fd = openat(&self.file, leaf, flags, file_mode).map_err(std_io::Error::from)?;
                Ok(File::from(fd))
            }
            #[cfg(not(unix))]
            {
                let target = self.path.join(leaf);
                let mut opts = fs::OpenOptions::new();
                match mode {
                    OpenMode::Read => {
                        opts.read(true);
                    }
                    OpenMode::ReadWrite => {
                        opts.read(true).write(true);
                    }
                    OpenMode::CreateNew => {
                        opts.read(true).write(true).create_new(true);
                    }
                    OpenMode::OpenOrCreate => {
                        opts.read(true).write(true).create(true);
                    }
                }
                opts.open(target)
            }
        }

        pub fn remove(&self, leaf: &OsStr) -> std_io::Result<()> {
            check_leaf(leaf)?;
            #[cfg(unix)]
            {
                use rustix::fs::{AtFlags, unlinkat};
                unlinkat(&self.file, leaf, AtFlags::empty()).map_err(std_io::Error::from)
            }
            #[cfg(not(unix))]
            {
                fs::remove_file(self.path.join(leaf))
            }
        }

        pub fn rename_noclobber(&self, from: &OsStr, to: &OsStr) -> std_io::Result<()> {
            check_leaf(from)?;
            check_leaf(to)?;
            #[cfg(unix)]
            {
                use rustix::fs::{AtFlags, linkat, unlinkat};
                linkat(&self.file, from, &self.file, to, AtFlags::empty())
                    .map_err(std_io::Error::from)?;
                let _ = unlinkat(&self.file, from, AtFlags::empty());
                Ok(())
            }
            #[cfg(not(unix))]
            {
                let dst = self.path.join(to);
                if dst.exists() {
                    return Err(std_io::Error::new(
                        std_io::ErrorKind::AlreadyExists,
                        "destination already exists",
                    ));
                }
                fs::rename(self.path.join(from), dst)
            }
        }

        pub fn rename_replace(
            &self,
            from: &OsStr,
            from_id: FileId,
            to: &OsStr,
            to_id: Option<FileId>,
        ) -> std_io::Result<()> {
            check_leaf(from)?;
            check_leaf(to)?;
            #[cfg(unix)]
            {
                use rustix::fs::{AtFlags, renameat, statat};
                let from_stat = statat(&self.file, from, AtFlags::SYMLINK_NOFOLLOW)
                    .map_err(std_io::Error::from)?;
                if (from_stat.st_dev as u64, from_stat.st_ino as u64) != (from_id.dev, from_id.ino)
                {
                    return Err(std_io::Error::other("staged file identity changed"));
                }
                if let Some(expected_to) = to_id {
                    let to_stat = statat(&self.file, to, AtFlags::SYMLINK_NOFOLLOW)
                        .map_err(std_io::Error::from)?;
                    if (to_stat.st_dev as u64, to_stat.st_ino as u64)
                        != (expected_to.dev, expected_to.ino)
                    {
                        return Err(std_io::Error::other("destination file identity changed"));
                    }
                }
                renameat(&self.file, from, &self.file, to).map_err(std_io::Error::from)
            }
            #[cfg(not(unix))]
            {
                let _ = (from_id, to_id);
                fs::rename(self.path.join(from), self.path.join(to))
            }
        }

        pub fn sync(&self, durability: Durability) -> std_io::Result<()> {
            #[cfg(unix)]
            {
                durable::sync_file(&self.file, durability)
            }
            #[cfg(not(unix))]
            {
                let _ = durability;
                Ok(())
            }
        }
    }

    pub fn snapshot(file: &File, _classes: Classes) -> std_io::Result<MetadataSnapshot> {
        let meta = file.metadata()?;
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::PermissionsExt;
            Some(meta.permissions().mode())
        };
        #[cfg(not(unix))]
        let mode = None;
        Ok(MetadataSnapshot {
            mode,
            accessed: meta.accessed().ok(),
            modified: meta.modified().ok(),
            permissions: meta.permissions(),
        })
    }

    pub fn unrestorable(_snapshot: &MetadataSnapshot) -> Option<&'static str> {
        None
    }

    #[cfg(unix)]
    fn list_xattrs(file: &File) -> std_io::Result<Vec<std::ffi::CString>> {
        use rustix::io::Errno;
        let mut cap = 1024usize;
        loop {
            let mut buf = vec![0u8; cap];
            match rustix::fs::flistxattr(file, &mut buf[..]) {
                Ok(len) => {
                    buf.truncate(len);
                    let mut names = Vec::new();
                    for part in buf.split(|&b| b == 0) {
                        if !part.is_empty()
                            && let Ok(name) = std::ffi::CString::new(part)
                        {
                            names.push(name);
                        }
                    }
                    return Ok(names);
                }
                Err(Errno::RANGE) => {
                    cap = cap.checked_mul(2).ok_or_else(|| {
                        std_io::Error::new(std_io::ErrorKind::InvalidInput, "xattr list too large")
                    })?;
                }
                Err(Errno::NOTSUP | Errno::NOSYS) => return Ok(Vec::new()),
                Err(err) => return Err(err.into()),
            }
        }
    }

    #[cfg(unix)]
    fn read_xattr(file: &File, name: &std::ffi::CStr) -> std_io::Result<Vec<u8>> {
        use rustix::io::Errno;
        let mut cap = 1024usize;
        loop {
            let mut buf = vec![0u8; cap];
            match rustix::fs::fgetxattr(file, name, &mut buf[..]) {
                Ok(len) => {
                    buf.truncate(len);
                    return Ok(buf);
                }
                Err(Errno::RANGE) => {
                    cap = cap.checked_mul(2).ok_or_else(|| {
                        std_io::Error::new(std_io::ErrorKind::InvalidInput, "xattr value too large")
                    })?;
                }
                Err(err) => return Err(err.into()),
            }
        }
    }

    #[cfg(target_vendor = "apple")]
    fn copy_resource_fork(from: &File, to: &File) -> std_io::Result<()> {
        use std::os::unix::ffi::OsStrExt;
        fn open_fork(file: &File, write: bool) -> std_io::Result<File> {
            let raw_path = rustix::fs::getpath(file).map_err(std_io::Error::from)?;
            let fork_path =
                Path::new(OsStr::from_bytes(raw_path.as_bytes())).join("..namedfork/rsrc");
            let fork = File::options().read(!write).write(write).open(fork_path)?;
            if fsid::id(file)? != fsid::id(&fork)? {
                return Err(std_io::Error::other(
                    "resource fork changed before it could be opened",
                ));
            }
            Ok(fork)
        }

        let mut input = open_fork(from, false)?;
        rustix::fs::fsetxattr(
            to,
            c"com.apple.ResourceFork",
            &[0],
            rustix::fs::XattrFlags::empty(),
        )
        .map_err(std_io::Error::from)?;
        let mut output = open_fork(to, true)?;
        output.set_len(0)?;
        std_io::copy(&mut input, &mut output)?;
        Ok(())
    }

    pub fn copy_replacement_metadata(
        from: &File,
        to: &File,
        snapshot: MetadataSnapshot,
    ) -> std_io::Result<()> {
        #[cfg(unix)]
        {
            let mut inherited: std::collections::BTreeSet<_> =
                list_xattrs(to)?.into_iter().collect();
            for name in list_xattrs(from)? {
                let present = inherited.remove(&name);
                #[cfg(target_vendor = "apple")]
                if name.as_bytes() == b"com.apple.ResourceFork" {
                    copy_resource_fork(from, to)?;
                    continue;
                }
                let value = read_xattr(from, &name)?;
                if !present || read_xattr(to, &name)? != value {
                    rustix::fs::fsetxattr(to, &name, &value, rustix::fs::XattrFlags::empty())
                        .map_err(std_io::Error::from)?;
                }
            }
            for extra in inherited {
                let _ = rustix::fs::fremovexattr(to, &extra);
            }
        }
        #[cfg(not(unix))]
        let _ = from;
        to.set_permissions(snapshot.permissions)?;
        let mut times = fs::FileTimes::new();
        if let Some(accessed) = snapshot.accessed {
            times = times.set_accessed(accessed);
        }
        if let Some(modified) = snapshot.modified {
            times = times.set_modified(modified);
        }
        let _ = to.set_times(times);
        Ok(())
    }
}
