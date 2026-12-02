//! Raw nibble-coded LZMAT streams. See the format used by the MIT-licensed
//! RetDec LzmatData decoder. The caller supplies the available output extent.

pub(super) fn decode(input: &[u8], limit: usize) -> Option<Vec<u8>> {
    let mut output = vec![*input.first()?];
    let mut stream = Nibbles { input, at: 2 };
    while stream.has_byte() {
        let mut flags = stream.read(2)?;
        for _ in 0..8 {
            if !stream.has_byte() {
                break;
            }
            if flags & 128 == 0 {
                if output.len() >= limit {
                    return None;
                }
                output.push(stream.read(2)? as u8);
            } else {
                let low = stream.peek()? as usize;
                let distance = if output.len() < 0x881 {
                    let large = low & 1;
                    (stream.read(2 + large)? >> 1) + if large == 0 { 1 } else { 0x81 }
                } else {
                    let mode = low & 3;
                    (stream.read(2 + mode)? >> 2) + [1, 0x41, 0x441, 0x4441][mode]
                };
                let mut count = stream.read(1)? + 3;
                if count == 18 {
                    count += stream.read(2)?;
                    if count == 273 {
                        count += stream.read(4)?;
                    }
                }
                if count == 0x10110 {
                    let pos = stream.at / 2;
                    let run = if stream.at & 1 != 0 {
                        usize::from(input[pos.checked_sub(4)?] & 0xfc) << 5
                    } else {
                        let pos = pos.checked_sub(5)?;
                        let word = u16::from_le_bytes(input.get(pos..pos + 2)?.try_into().ok()?);
                        usize::from(word & 0xfc0) << 1
                    };
                    stream.at = (stream.at + 1) & !1;
                    let start = stream.at / 2;
                    let count = (run + (flags & 127) + 4) * 8;
                    if count > limit.checked_sub(output.len())? {
                        return None;
                    }
                    output.extend_from_slice(input.get(start..start + count)?);
                    stream.at += 2 * count;
                    break;
                }
                if distance > output.len() || count > limit.checked_sub(output.len())? {
                    return None;
                }
                for _ in 0..count {
                    output.push(output[output.len() - distance]);
                }
            }
            flags = (flags << 1) & 255;
        }
    }
    (output.len() <= limit).then_some(output)
}

struct Nibbles<'a> {
    input: &'a [u8],
    at: usize,
}

impl Nibbles<'_> {
    fn has_byte(&self) -> bool {
        self.at + 2 <= self.input.len() * 2
    }

    fn peek(&self) -> Option<u8> {
        Some((self.input.get(self.at / 2)? >> (4 * (self.at & 1))) & 15)
    }

    fn read(&mut self, n: usize) -> Option<usize> {
        let mut value = 0;
        for shift in 0..n {
            value |= usize::from(self.peek()?) << (4 * shift);
            self.at += 1;
        }
        Some(value)
    }
}
