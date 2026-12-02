use std::io::{Seek, SeekFrom, Write};
use std::ops::Range;

use super::input::{FileInput, read_error};
use crate::{
    CarveError,
    assembly::{Architecture, active_backend},
};

/// One bit per byte in the scan range, stored on disk. Decode from the original
/// anchor even when it precedes the requested range by many bytes.
pub(crate) struct Boundaries {
    first: usize,
    bits: FileInput,
}

impl Boundaries {
    pub(super) fn build(
        input: &FileInput,
        arch: &str,
        anchor: u64,
        range: Range<usize>,
    ) -> Result<Self, CarveError> {
        let arch = Architecture::parse(arch).map_err(|e| CarveError::Evaluation(e.to_string()))?;
        let first = range.start;
        let size = (range.end - first) / 8 + 1;
        let mut file = tempfile::tempfile().map_err(read_error)?;
        file.set_len(size as u64).map_err(read_error)?;
        if anchor <= range.end as u64 {
            arch.check_alignment(anchor)?;
            let backend = active_backend().ok_or_else(|| {
                CarveError::Evaluation("no assembly backend is registered".to_owned())
            })?;
            let mut at = anchor as usize;
            let mut decoder =
                backend.new_instruction_reader(arch.key(), Box::new(input.reader(at..range.end)));
            let mut bits = vec![0u8; size.min(64 * 1024)];
            let mut page = None;
            loop {
                if at >= first {
                    let bit = at - first;
                    let byte = bit / 8;
                    let base = byte / bits.len() * bits.len();
                    if page != Some(base) {
                        if let Some(prev) = page {
                            file.seek(SeekFrom::Start(prev as u64))
                                .map_err(read_error)?;
                            file.write_all(&bits).map_err(read_error)?;
                            bits.fill(0);
                        }
                        page = Some(base);
                    }
                    bits[byte - base] |= 1 << (bit % 8);
                }
                if at == range.end {
                    break;
                }
                let outcome = decoder.next_len().map_err(read_error)?;
                let Some(len) = arch.decoded_width(at as u64, (range.end - at) as u64, outcome)?
                else {
                    break;
                };
                at += len as usize;
            }
            if let Some(base) = page {
                file.seek(SeekFrom::Start(base as u64))
                    .map_err(read_error)?;
                file.write_all(&bits[..bits.len().min(size - base)])
                    .map_err(read_error)?;
            }
        }
        Ok(Self {
            first,
            bits: FileInput::new(file, 0, size),
        })
    }
    pub(crate) fn admits(&self, at: usize) -> Result<bool, CarveError> {
        let Some(bit) = at.checked_sub(self.first) else {
            return Ok(false);
        };
        self.bits
            .bytes(bit / 8, 1, |b| b[0] & (1 << (bit % 8)) != 0)
    }
}
