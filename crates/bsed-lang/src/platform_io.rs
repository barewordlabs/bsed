//! Safe positional file reads without external workspace dependencies.

use std::{fs::File, io, ops::Range};

pub(crate) fn read_exact_at(file: &File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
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
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (file, offset, buf);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "positional file reads are unsupported on this platform",
        ))
    }
}

pub(crate) fn next_data_range(file: &File, range: Range<u64>) -> io::Result<Option<Range<u64>>> {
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
        use rustix::{
            fs::{SeekFrom, seek},
            io::Errno,
        };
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
            Err(Errno::INVAL | Errno::NOTSUP | Errno::SPIPE | Errno::NOSYS) => Ok(Some(range)),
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
