//! Standalone filesystem, locking, and atomic publication helpers for `bsed-cli`.

use std::{
    ffi::OsStr,
    fs::{self, File},
    io as std_io,
    path::{Component, Path},
    time::SystemTime,
};

pub mod io {
    use std::{fs::File, io, ops::Range};

    pub fn read_at(file: &File, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.read_at(buf, offset)
        }
        #[cfg(windows)]
        {
            use std::io::{Seek, SeekFrom};
            use std::os::windows::fs::FileExt;
            // Windows `ReadFile` with `OVERLAPPED.Offset` updates a synchronous
            // handle's current file offset; save and restore it to preserve
            // POSIX `pread` semantics for shared/cloned handles and redirected stdin.
            let mut cursor = file;
            let saved = cursor.stream_position().ok();
            let res = file.seek_read(buf, offset);
            if let Some(pos) = saved {
                let _ = cursor.seek(SeekFrom::Start(pos));
            }
            res
        }
    }

    pub fn read_exact_at(file: &File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.read_exact_at(buf, offset)
        }
        #[cfg(windows)]
        {
            use std::io::{Seek, SeekFrom};
            use std::os::windows::fs::FileExt;
            let mut cursor = file;
            let saved = cursor.stream_position().ok();
            let res = (|| {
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
            })();
            if let Some(pos) = saved {
                let _ = cursor.seek(SeekFrom::Start(pos));
            }
            res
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
            use std::io::{Seek, SeekFrom};
            use std::os::windows::fs::FileExt;
            let mut cursor = file;
            let saved = cursor.stream_position().ok();
            let res = (|| {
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
            })();
            if let Some(pos) = saved {
                let _ = cursor.seek(SeekFrom::Start(pos));
            }
            res
        }
    }

    pub fn next_data_range(file: &File, range: Range<u64>) -> io::Result<Option<Range<u64>>> {
        if range.start >= range.end {
            return Ok(None);
        }
        #[cfg(any(
            target_vendor = "apple",
            target_os = "linux",
            target_os = "freebsd",
            target_os = "dragonfly",
            target_os = "illumos",
            target_os = "solaris",
        ))]
        {
            use rustix::fs::{SeekFrom, seek};
            use rustix::io::Errno;

            #[cfg(target_vendor = "apple")]
            {
                // On macOS APFS, transparent-compressed files (`UF_COMPRESSED`, 0x20)
                // store compressed payloads in `com.apple.decmpfs` / resource forks,
                // so `SEEK_DATA` returns `ENXIO` even though `pread` returns full data.
                const UF_COMPRESSED: u32 = 0x20;
                match rustix::fs::fstat(file) {
                    Ok(stat) if stat.st_flags & UF_COMPRESSED != 0 => return Ok(Some(range)),
                    Ok(_) => {}
                    Err(_) => return Ok(Some(range)),
                }
            }
            let saved = seek(file, SeekFrom::Current(0)).ok();
            let result = match seek(file, SeekFrom::Data(range.start)) {
                Ok(data_start) => {
                    if data_start >= range.end {
                        Ok(None)
                    } else {
                        let data_end = match seek(file, SeekFrom::Hole(data_start)) {
                            Ok(hole_start) if hole_start > data_start => hole_start.min(range.end),
                            _ => range.end,
                        };
                        Ok(Some(data_start..data_end))
                    }
                }
                Err(Errno::NXIO) => Ok(None),
                Err(Errno::INVAL | Errno::NOTSUP | Errno::NOSYS | Errno::SPIPE) => Ok(Some(range)),
                Err(err) => Err(io::Error::from(err)),
            };
            if let Some(pos) = saved {
                let _ = seek(file, SeekFrom::Start(pos));
            }
            result
        }
        #[cfg(not(any(
            target_vendor = "apple",
            target_os = "linux",
            target_os = "freebsd",
            target_os = "dragonfly",
            target_os = "illumos",
            target_os = "solaris",
        )))]
        {
            let _ = file;
            Ok(Some(range))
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
            let info = winapi_util::file::information(file)?;
            Ok(FileStamp {
                id: FileId {
                    dev: info.volume_serial_number(),
                    ino: info.file_index(),
                },
                len: meta.len(),
                modified: meta.modified().ok(),
                ctime: None,
            })
        }
        #[cfg(not(windows))]
        {
            stamp_from_meta(&meta)
        }
    }

    pub fn stamp_path(path: &Path) -> io::Result<FileStamp> {
        #[cfg(windows)]
        {
            let file = File::open(path)?;
            stamp(&file)
        }
        #[cfg(not(windows))]
        {
            let meta = std::fs::metadata(path)?;
            if !meta.is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "not a regular file",
                ));
            }
            stamp_from_meta(&meta)
        }
    }

    #[cfg(not(windows))]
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
            Ok(FileStamp {
                id: FileId { dev: 0, ino: 0 },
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
        #[cfg(unix)]
        uid: u32,
        #[cfg(unix)]
        gid: u32,
    }

    #[cfg(unix)]
    static PROCESS_UMASK: std::sync::OnceLock<u32> = std::sync::OnceLock::new();

    /// Capture the process umask once before worker threads spawn so `-o FILE`
    /// outputs receive standard `0o666 & !umask` permissions without mutating
    /// process-global umask concurrently.
    pub fn init_umask() {
        #[cfg(unix)]
        {
            let _ = current_umask();
        }
    }

    #[cfg(unix)]
    fn current_umask() -> u32 {
        *PROCESS_UMASK.get_or_init(|| {
            #[cfg(target_os = "linux")]
            if let Ok(status) = fs::read_to_string("/proc/self/status") {
                for line in status.lines() {
                    if let Some(rest) = line.strip_prefix("Umask:")
                        && let Ok(mask) = u32::from_str_radix(rest.trim(), 8)
                    {
                        return mask & 0o777;
                    }
                }
            }
            let previous = rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o022));
            let _ = rustix::process::umask(previous);
            (previous.as_raw_mode() as u32) & 0o777
        })
    }

    pub fn default_output_permissions() -> Option<fs::Permissions> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            Some(fs::Permissions::from_mode(0o666 & !current_umask()))
        }
        #[cfg(not(unix))]
        {
            None
        }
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
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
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
                    OpenMode::Read => OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    OpenMode::ReadWrite => OFlags::RDWR | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    OpenMode::CreateNew => {
                        OFlags::RDWR
                            | OFlags::CREATE
                            | OFlags::EXCL
                            | OFlags::NOFOLLOW
                            | OFlags::CLOEXEC
                    }
                    OpenMode::OpenOrCreate => {
                        OFlags::RDWR | OFlags::CREATE | OFlags::NOFOLLOW | OFlags::CLOEXEC
                    }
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
                use rustix::fs::{AtFlags, linkat, renameat, statat, unlinkat};
                use rustix::io::Errno;
                match linkat(&self.file, from, &self.file, to, AtFlags::empty()) {
                    Ok(()) => {
                        let _ = unlinkat(&self.file, from, AtFlags::empty());
                        Ok(())
                    }
                    Err(Errno::PERM | Errno::OPNOTSUPP | Errno::XDEV) => {
                        // Prefer atomic kernel no-clobber rename on filesystems without hard links.
                        #[cfg(any(target_os = "linux", target_vendor = "apple"))]
                        match rustix::fs::renameat_with(
                            &self.file,
                            from,
                            &self.file,
                            to,
                            rustix::fs::RenameFlags::NOREPLACE,
                        ) {
                            Ok(()) => return Ok(()),
                            Err(Errno::NOSYS | Errno::INVAL | Errno::OPNOTSUPP) => {}
                            Err(err) => return Err(err.into()),
                        }
                        match statat(&self.file, to, AtFlags::SYMLINK_NOFOLLOW) {
                            Ok(_) => Err(std_io::Error::new(
                                std_io::ErrorKind::AlreadyExists,
                                "destination already exists",
                            )),
                            Err(Errno::NOENT) => renameat(&self.file, from, &self.file, to)
                                .map_err(std_io::Error::from),
                            Err(err) => Err(err.into()),
                        }
                    }
                    Err(err) => Err(err.into()),
                }
            }
            #[cfg(not(unix))]
            {
                let src = self.path.join(from);
                let dst = self.path.join(to);
                match fs::hard_link(&src, &dst) {
                    Ok(()) => {
                        let _ = fs::remove_file(&src);
                        Ok(())
                    }
                    Err(err) if err.kind() == std_io::ErrorKind::AlreadyExists => Err(err),
                    Err(err)
                        if matches!(
                            err.kind(),
                            std_io::ErrorKind::Unsupported | std_io::ErrorKind::PermissionDenied
                        ) =>
                    {
                        if dst.exists() {
                            return Err(std_io::Error::new(
                                std_io::ErrorKind::AlreadyExists,
                                "destination already exists",
                            ));
                        }
                        fs::rename(src, dst)
                    }
                    Err(err) => Err(err),
                }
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
        let (mode, uid, gid) = {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            (Some(meta.permissions().mode()), meta.uid(), meta.gid())
        };
        #[cfg(not(unix))]
        let mode = None;
        Ok(MetadataSnapshot {
            mode,
            accessed: meta.accessed().ok(),
            modified: meta.modified().ok(),
            permissions: meta.permissions(),
            #[cfg(unix)]
            uid,
            #[cfg(unix)]
            gid,
        })
    }

    pub fn unrestorable(snapshot: &MetadataSnapshot) -> Option<&'static str> {
        #[cfg(unix)]
        {
            let euid = rustix::process::geteuid().as_raw();
            if euid != 0 {
                if snapshot.uid != euid {
                    return Some("file owner differs from current user");
                }
                let egid = rustix::process::getegid().as_raw();
                if snapshot.mode.is_some_and(|m| m & 0o4000 != 0) {
                    return Some("setuid permission bit cannot be preserved");
                }
                if snapshot.mode.is_some_and(|m| m & 0o2000 != 0) && snapshot.gid != egid {
                    return Some("setgid permission bit with different group cannot be preserved");
                }
            }
        }
        #[cfg(not(unix))]
        let _ = snapshot;
        None
    }

    #[cfg(unix)]
    fn is_kernel_protected_xattr(name: &[u8]) -> bool {
        name.starts_with(b"security.")
            || name.starts_with(b"system.")
            || name == b"com.apple.provenance"
            || name == b"com.apple.macl"
            || name == b"com.apple.quarantine"
            || name == b"com.apple.decmpfs"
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
    fn open_resource_fork(file: &File, write: bool) -> std_io::Result<File> {
        use std::os::unix::ffi::OsStrExt;
        let raw_path = rustix::fs::getpath(file).map_err(std_io::Error::from)?;
        let fork_path = Path::new(OsStr::from_bytes(raw_path.as_bytes())).join("..namedfork/rsrc");
        let fork = File::options().read(!write).write(write).open(fork_path)?;
        if fsid::id(file)? != fsid::id(&fork)? {
            return Err(std_io::Error::other(
                "resource fork changed before it could be opened",
            ));
        }
        Ok(fork)
    }

    #[cfg(target_vendor = "apple")]
    fn copy_resource_fork_from(mut input: File, to: &File) -> std_io::Result<()> {
        let expected_len = input.metadata()?.len();
        rustix::fs::fsetxattr(
            to,
            c"com.apple.ResourceFork",
            &[0],
            rustix::fs::XattrFlags::empty(),
        )
        .map_err(std_io::Error::from)?;
        let mut output = open_resource_fork(to, true)?;
        output.set_len(0)?;
        let copied = std_io::copy(&mut input, &mut output)?;
        if copied != expected_len {
            return Err(std_io::Error::other(format!(
                "short resource fork copy: copied {copied} of {expected_len} bytes"
            )));
        }
        output.sync_all()?;
        Ok(())
    }

    #[cfg(target_vendor = "apple")]
    fn copy_resource_fork(from: &File, to: &File) -> std_io::Result<()> {
        let input = open_resource_fork(from, false)?;
        copy_resource_fork_from(input, to)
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
            #[cfg(target_vendor = "apple")]
            let mut copied_resource_fork = false;
            for name in list_xattrs(from)? {
                let present = inherited.remove(&name);
                #[cfg(target_vendor = "apple")]
                if name.as_bytes() == b"com.apple.ResourceFork" {
                    copy_resource_fork(from, to)?;
                    copied_resource_fork = true;
                    continue;
                }
                let value = read_xattr(from, &name)?;
                if !present || read_xattr(to, &name).ok().as_deref() != Some(value.as_slice()) {
                    match rustix::fs::fsetxattr(to, &name, &value, rustix::fs::XattrFlags::empty())
                    {
                        Ok(()) => {}
                        Err(
                            rustix::io::Errno::PERM
                            | rustix::io::Errno::ACCESS
                            | rustix::io::Errno::NOTSUP
                            | rustix::io::Errno::INVAL,
                        ) if is_kernel_protected_xattr(name.as_bytes()) => {}
                        Err(err) => return Err(err.into()),
                    }
                }
            }
            // On macOS APFS, `flistxattr` can temporarily omit `com.apple.ResourceFork`
            // while another fd (e.g. a freshly forked child before exec) still holds
            // the resource fork open, even though `..namedfork/rsrc` is present and
            // readable. Probe `..namedfork/rsrc` directly as a fallback so auxiliary
            // streams are never silently lost.
            #[cfg(target_vendor = "apple")]
            if !copied_resource_fork {
                match open_resource_fork(from, false) {
                    Ok(input) => {
                        if input.metadata()?.len() > 0 {
                            inherited.remove(c"com.apple.ResourceFork");
                            copy_resource_fork_from(input, to)?;
                        }
                    }
                    Err(err)
                        if matches!(
                            err.kind(),
                            std_io::ErrorKind::NotFound
                                | std_io::ErrorKind::Unsupported
                                | std_io::ErrorKind::InvalidInput
                                | std_io::ErrorKind::NotADirectory
                        ) => {}
                    Err(err) => return Err(err),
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

    #[cfg(all(test, unix))]
    mod tests {
        use super::Directory;
        use rustix::io::{FdFlags, fcntl_getfd};

        #[test]
        fn directory_open_sets_cloexec() {
            let dir = tempfile::tempdir().unwrap();
            let opened = Directory::open(dir.path()).unwrap();
            let flags = fcntl_getfd(&opened.file).unwrap();
            assert!(
                flags.contains(FdFlags::CLOEXEC),
                "expected FD_CLOEXEC on Directory::open fd, got {flags:?}"
            );
        }
    }
}
