//! Bounded UCL NRV2B/D/E decoding. Control words are little-endian and
//! consumed most significant bit first; literals share the same input cursor.

use crate::CarveError;
type Result<T> = std::result::Result<T, CarveError>;

pub(super) fn decode(input: &[u8], size: usize, variant: &str, bits: usize) -> Result<Vec<u8>> {
    let variant = match variant {
        "2b" => Variant::B,
        "2d" => Variant::D,
        "2e" => Variant::E,
        _ => return Err(CarveError::Evaluation("unsupported NRV variant".into())),
    };
    if !matches!(bits, 8 | 16 | 32) {
        return Err(CarveError::Evaluation(
            "NRV control width must be 8, 16 or 32".into(),
        ));
    }

    let mut stream = Stream {
        rest: input,
        bits: 0,
        remaining: 0,
        word_bytes: bits / 8,
    };
    let mut output = Vec::with_capacity(size);
    let mut distance = 1;
    loop {
        if stream.bit()? != 0 {
            if output.len() == size {
                return Err(invalid_stream());
            }
            output.push(stream.byte()?);
            continue;
        }

        let offset = stream.offset_code(variant)?;
        let mut length_bit = 0;
        if offset == 2 {
            if variant != Variant::B {
                length_bit = stream.bit()?;
            }
        } else {
            let low = stream.byte()? as usize;
            let encoded = offset
                .checked_sub(3)
                .and_then(|offset| offset.checked_mul(256))
                .and_then(|offset| offset.checked_add(low))
                .ok_or_else(invalid_stream)?;
            if encoded == u32::MAX as usize {
                break;
            }
            distance = match variant {
                Variant::B => encoded + 1,
                _ => {
                    length_bit = encoded & 1 ^ 1;
                    (encoded >> 1) + 1
                }
            };
        }

        let length_code = match variant {
            Variant::B => {
                let short = stream.bit()? * 2 + stream.bit()?;
                if short == 0 {
                    stream.long_length(size)? + 2
                } else {
                    short
                }
            }
            Variant::D => {
                let short = length_bit * 2 + stream.bit()?;
                if short == 0 {
                    stream.long_length(size)? + 2
                } else {
                    short
                }
            }
            Variant::E if length_bit != 0 => 1 + stream.bit()?,
            Variant::E if stream.bit()? != 0 => 3 + stream.bit()?,
            Variant::E => stream.long_length(size)? + 3,
        };
        let distant_threshold = if variant == Variant::B { 0xd00 } else { 0x500 };
        let length = length_code + 1 + usize::from(distance > distant_threshold);
        if distance > output.len() || length > size - output.len() {
            return Err(invalid_stream());
        }
        for _ in 0..length {
            output.push(output[output.len() - distance]);
        }
    }
    if output.len() != size || !stream.rest.is_empty() {
        return Err(invalid_stream());
    }
    Ok(output)
}

fn invalid_stream() -> CarveError {
    CarveError::Evaluation("invalid or truncated NRV stream".into())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    B,
    D,
    E,
}

struct Stream<'a> {
    rest: &'a [u8],
    bits: u32,
    remaining: usize,
    word_bytes: usize,
}

impl Stream<'_> {
    fn byte(&mut self) -> Result<u8> {
        let (byte, rest) = self.rest.split_first().ok_or_else(invalid_stream)?;
        self.rest = rest;
        Ok(*byte)
    }

    fn bit(&mut self) -> Result<usize> {
        if self.remaining == 0 {
            let (word, rest) = self
                .rest
                .split_at_checked(self.word_bytes)
                .ok_or_else(invalid_stream)?;
            let mut padded = [0; 4];
            padded[4 - self.word_bytes..].copy_from_slice(word);
            self.rest = rest;
            self.bits = u32::from_le_bytes(padded);
            self.remaining = self.word_bytes * 8;
        }
        let bit = self.bits >> 31;
        self.bits <<= 1;
        self.remaining -= 1;
        Ok(bit as usize)
    }

    fn offset_code(&mut self, variant: Variant) -> Result<usize> {
        let mut prefix = 1;
        loop {
            prefix = prefix * 2 + self.bit()?;
            if prefix > 0x00ff_ffff + 3 {
                return Err(invalid_stream());
            }
            if self.bit()? != 0 {
                return Ok(prefix);
            }
            if variant != Variant::B {
                prefix = (prefix - 1) * 2 + self.bit()?;
            }
        }
    }

    fn long_length(&mut self, limit: usize) -> Result<usize> {
        let mut length = 1;
        loop {
            length = length * 2 + self.bit()?;
            if length > limit {
                return Err(invalid_stream());
            }
            if self.bit()? != 0 {
                return Ok(length);
            }
        }
    }
}
