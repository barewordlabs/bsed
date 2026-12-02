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
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (file, offset, buf);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "positional file reads are unsupported on this platform",
        ))
    }
}

pub(crate) fn next_data_range(_file: &File, range: Range<u64>) -> io::Result<Option<Range<u64>>> {
    if range.start < range.end {
        Ok(Some(range))
    } else {
        Ok(None)
    }
}
