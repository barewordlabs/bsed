use std::io::{self, Read};

use bsed_lang::{AssemblyBackend, InstructionDecodeOutcome, InstructionStreamReader};

const LOOKAHEAD: usize = 64;

pub struct BufferedInstructionReader<'a> {
    backend: &'static dyn AssemblyBackend,
    arch_key: &'static str,
    is_wasm: bool,
    input: Box<dyn Read + 'a>,
    buf: Box<[u8]>,
    start: usize,
    end: usize,
    eof: bool,
}

impl<'a> BufferedInstructionReader<'a> {
    pub fn new(
        backend: &'static dyn AssemblyBackend,
        arch_key: &'static str,
        is_wasm: bool,
        input: Box<dyn Read + 'a>,
    ) -> Self {
        Self {
            backend,
            arch_key,
            is_wasm,
            input,
            buf: vec![0; 64 * 1024].into_boxed_slice(),
            start: 0,
            end: 0,
            eof: false,
        }
    }

    fn window(&mut self) -> io::Result<&[u8]> {
        if self.end - self.start < LOOKAHEAD && !self.eof {
            self.buf.copy_within(self.start..self.end, 0);
            self.end -= self.start;
            self.start = 0;
            while self.end < LOOKAHEAD {
                match self.input.read(&mut self.buf[self.end..]) {
                    Ok(0) => {
                        self.eof = true;
                        break;
                    }
                    Ok(n) => self.end += n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(&self.buf[self.start..self.end.min(self.start + LOOKAHEAD)])
    }

    #[cfg(feature = "wasm")]
    fn wasm_table(&mut self, vector: crate::wasm::StreamVector) -> io::Result<u64> {
        let bytes = self.window()?;
        let prefix = vector.prefix_len;
        let mut single = [0; LOOKAHEAD];
        single[..prefix].copy_from_slice(&bytes[..prefix]);
        single[prefix] = 1;
        let head = if vector.extra_default {
            &[]
        } else {
            &single[..=prefix]
        };
        let header_len = prefix + vector.count_len;
        self.start += header_len;
        let mut length = header_len as u64;
        for _ in 0..u64::from(vector.count) + u64::from(vector.extra_default) {
            let bytes = self.window()?;
            let width = crate::wasm::stream_entry(head, bytes).map_err(|(trunc, msg)| {
                io::Error::new(
                    if trunc {
                        io::ErrorKind::UnexpectedEof
                    } else {
                        io::ErrorKind::InvalidData
                    },
                    msg,
                )
            })?;
            self.start += width;
            length += width as u64;
        }
        Ok(length)
    }
}

impl InstructionStreamReader for BufferedInstructionReader<'_> {
    fn next_len(&mut self) -> io::Result<InstructionDecodeOutcome> {
        let backend = self.backend;
        let arch_key = self.arch_key;
        let is_wasm = self.is_wasm;
        let bytes = self.window()?;
        if bytes.is_empty() {
            return Ok(InstructionDecodeOutcome::Truncated);
        }
        let outcome = backend.template_instruction_len(arch_key, bytes);
        if let InstructionDecodeOutcome::Decoded(width) = outcome {
            self.start += width as usize;
            return Ok(outcome);
        }
        #[cfg(feature = "wasm")]
        if is_wasm
            && matches!(outcome, InstructionDecodeOutcome::Truncated)
            && bytes.len() == LOOKAHEAD
            && let Some(table) = crate::wasm::stream_vector(bytes)
        {
            return match table
                .map_err(|(trunc, msg)| {
                    io::Error::new(
                        if trunc {
                            io::ErrorKind::UnexpectedEof
                        } else {
                            io::ErrorKind::InvalidData
                        },
                        msg,
                    )
                })
                .and_then(|vector| self.wasm_table(vector))
            {
                Ok(n) => Ok(InstructionDecodeOutcome::Decoded(n)),
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                    Ok(InstructionDecodeOutcome::Truncated)
                }
                Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                    Ok(InstructionDecodeOutcome::Unknown(e.to_string()))
                }
                Err(e) => Err(e),
            };
        }
        #[cfg(not(feature = "wasm"))]
        let _ = is_wasm;
        Ok(outcome)
    }

    fn wildcard_table_len(
        &mut self,
        check: &mut dyn FnMut(&[u8]) -> bool,
    ) -> io::Result<Option<u64>> {
        #[cfg(feature = "wasm")]
        if self.is_wasm {
            let bytes = self.window()?;
            let Some(Ok(table)) = crate::wasm::stream_vector(bytes) else {
                return Ok(None);
            };
            let mut sample = bytes[..table.prefix_len].to_vec();
            sample.extend_from_slice(table.empty);
            if !check(&sample) {
                return Ok(None);
            }
            sample.truncate(table.prefix_len);
            sample.extend_from_slice(table.single);
            if !check(&sample) {
                return Ok(None);
            }
            return Ok(match self.next_len()? {
                InstructionDecodeOutcome::Decoded(n) => Some(n),
                _ => None,
            });
        }
        let _ = check;
        Ok(None)
    }
}

/// Stream reader returned for unknown/unsupported architecture keys instead of
/// silently decoding as another ISA.
pub struct UnsupportedInstructionReader;

impl InstructionStreamReader for UnsupportedInstructionReader {
    fn next_len(&mut self) -> io::Result<InstructionDecodeOutcome> {
        Ok(InstructionDecodeOutcome::Unsupported)
    }

    fn wildcard_table_len(
        &mut self,
        _check: &mut dyn FnMut(&[u8]) -> bool,
    ) -> io::Result<Option<u64>> {
        Ok(None)
    }
}
