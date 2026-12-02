use std::io::Read;

use super::Architecture;
use super::backend::{InstructionDecodeOutcome, active_backend};
use crate::CarveError;

impl Architecture {
    pub(crate) fn check_alignment(self, address: u64) -> Result<(), CarveError> {
        if !address.is_multiple_of(self.alignment() as u64) {
            return Err(CarveError::Evaluation(format!(
                "unaligned instruction start at {address:#x}"
            )));
        }
        Ok(())
    }

    pub(crate) fn decoded_width(
        self,
        address: u64,
        remaining: u64,
        outcome: InstructionDecodeOutcome,
    ) -> Result<Option<u64>, CarveError> {
        match outcome {
            InstructionDecodeOutcome::Decoded(width) if width > 0 && width <= remaining => {
                Ok(Some(width))
            }
            InstructionDecodeOutcome::Truncated => Ok(None),
            InstructionDecodeOutcome::Unknown(error) => Err(CarveError::Evaluation(format!(
                "cannot decode instruction at file offset {address:#x}: {error}"
            ))),
            InstructionDecodeOutcome::Unsupported => Err(CarveError::Evaluation(format!(
                "no instruction decoder for {} at file offset {address:#x}",
                self.key()
            ))),
            InstructionDecodeOutcome::Decoded(_) => Err(CarveError::Range),
        }
    }
}

/// Check both endpoints of a single edit by decoding forward from a known
/// file offset. The reader starts at `anchor` and is read at most through
/// `end`. Working memory is independent of the distance between offsets.
pub fn is_instruction_span<'a>(
    input: impl Read + 'a,
    architecture: &str,
    anchor: u64,
    start: u64,
    end: u64,
) -> Result<bool, CarveError> {
    let arch =
        Architecture::parse(architecture).map_err(|e| CarveError::Evaluation(e.to_string()))?;
    if anchor > start || start > end {
        return Ok(false);
    }
    arch.check_alignment(anchor)?;
    let backend = active_backend()
        .ok_or_else(|| CarveError::Evaluation("no assembly backend is registered".to_owned()))?;
    let mut reader = backend.new_instruction_reader(arch.key(), Box::new(input.take(end - anchor)));
    let mut at = anchor;
    let mut found_start = at == start;
    while at < end {
        let outcome = reader.next_len().map_err(|e| {
            CarveError::Evaluation(format!("read instruction at file offset {at:#x}: {e}"))
        })?;
        let Some(width) = arch.decoded_width(at, end - at, outcome)? else {
            return Ok(false);
        };
        at += width;
        found_start |= at == start;
    }
    Ok(found_start)
}
