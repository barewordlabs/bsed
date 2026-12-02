//! Bounded CCA stream decoder for the original 0.23alpha range coding format.
//! Format reference: Fabian Giesen's public-domain depacker_simple.cpp.

const CODE: usize = 0;
const REPEAT: usize = 2;
const DISTANCE: usize = 3;
const LITERAL: usize = 35;
const DISTANCE_PREFIX: usize = 291;
const LENGTH: usize = 547;

pub(super) fn decode(input: &[u8], limit: usize) -> Option<Vec<u8>> {
    let (initial, input) = input.split_first_chunk::<4>()?;
    let mut decoder = Decoder {
        input,
        code: u32::from_be_bytes(*initial),
        range: u32::MAX,
        probabilities: [1024; 803],
    };
    let mut output = Vec::new();
    let mut previous_match = false;
    let mut next_match = false;
    let mut distance = 0;
    loop {
        if next_match {
            let mut extra = 0;
            if previous_match || decoder.bit(REPEAT, 5)? == 0 {
                let prefix = decoder.gamma(DISTANCE_PREFIX)?;
                if prefix == 0 {
                    return Some(output);
                }
                let high = usize::try_from(prefix.checked_sub(2)?).ok()?;
                let model = DISTANCE + 16 * usize::from(high != 0);
                distance = high.checked_mul(16)? + decoder.tree(model, 16, 5)? + 1;
                extra = usize::from(distance >= 96) + usize::from(distance >= 2048);
            }
            let count = usize::try_from(decoder.gamma(LENGTH)?)
                .ok()?
                .checked_add(extra)?;
            if distance == 0
                || distance > output.len()
                || count == 0
                || count > limit.checked_sub(output.len())?
            {
                return None;
            }
            for _ in 0..count {
                output.push(output[output.len() - distance]);
            }
        } else {
            if output.len() == limit {
                return None;
            }
            output.push(decoder.tree(LITERAL, 256, 4)? as u8);
        }
        previous_match = next_match;
        next_match = decoder.bit(CODE + usize::from(previous_match), 5)? != 0;
    }
}

struct Decoder<'a> {
    input: &'a [u8],
    code: u32,
    range: u32,
    probabilities: [u32; 803],
}

impl Decoder<'_> {
    fn bit(&mut self, model: usize, shift: u32) -> Option<usize> {
        let p = self.probabilities.get_mut(model)?;
        let split = (self.range >> 11) * *p;
        let upper = self.code >= split;
        if upper {
            self.range -= split;
            self.code -= split;
            *p -= *p >> shift;
        } else {
            self.range = split;
            *p += (2048 - *p) >> shift;
        }
        if self.range < 0x0100_0000 {
            let (byte, remaining) = self.input.split_first()?;
            self.input = remaining;
            self.code = (self.code << 8) | u32::from(*byte);
            self.range <<= 8;
        }
        Some(usize::from(upper))
    }

    fn tree(&mut self, model: usize, leaves: usize, shift: u32) -> Option<usize> {
        let mut path = 1;
        while path < leaves {
            path = 2 * path + self.bit(model + path, shift)?;
        }
        Some(path - leaves)
    }

    fn gamma(&mut self, model: usize) -> Option<u32> {
        let mut history = 1;
        let mut value = 1_u32;
        for _ in 0..32 {
            let more = self.bit(model + history, 5)?;
            history = (2 * history + more) & 255;
            let data = self.bit(model + history, 5)?;
            history = (2 * history + data) & 255;
            // The encoded end-of-stream marker wraps through 32 bits to zero.
            value = (value << 1) | data as u32;
            if more == 0 {
                return Some(value);
            }
        }
        None
    }
}
