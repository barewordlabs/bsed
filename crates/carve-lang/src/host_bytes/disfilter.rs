//! Restore the 22-stream IA-32 DisFilter representation published by
//! Fabian Giesen. The opcode classification table travels beside the streams.

const STREAMS: usize = 22;
const MODRM: u8 = 2;
const OPERAND: u8 = 12;

pub(super) fn decode(input: &[u8], table: &[u8], size: usize) -> Option<Vec<u8>> {
    if table.len() != 256 {
        return None;
    }
    let (sizes, mut tail) = input.split_at_checked(STREAMS * 4)?;
    let mut streams = [b"".as_slice(); STREAMS];
    for (stream, len) in streams.iter_mut().zip(sizes.chunks_exact(4)) {
        let length = u32::from_le_bytes(len.try_into().ok()?) as usize;
        (*stream, tail) = tail.split_at_checked(length)?;
    }
    if !tail.is_empty() {
        return None;
    }
    let count = value(&mut streams[0], 1)? as usize;
    let mut macros = Vec::with_capacity(count);
    for _ in 0..count {
        let core = read_core(&mut streams[0], table)?;
        if core.opcode == 0xce {
            return None;
        }
        macros.push(core);
    }

    let mut out = Vec::new();
    let mut functions = [None; 256];
    let mut next_slot = 1;
    let mut next_function = true;
    let mut jump = 0_u32;
    while !streams[0].is_empty() {
        let which = value(&mut streams[0], 1)? as usize;
        let core = if which == 255 {
            read_core(&mut streams[0], table)?
        } else {
            *macros.get(which)?
        };
        if next_function && core.opcode != 0xcc {
            remember(&mut functions, &mut next_slot, out.len() as u32);
            next_function = false;
        }
        if core.opcode == 0xce {
            out.push(value(&mut streams[0], 1)? as u8);
        } else {
            out.extend_from_slice(core.bytes);
            next_function |= matches!(core.opcode, 0xc2 | 0xc3 | 0xcc);
            let mut flags = core.flags;
            if let Some(modrm) = core.modrm {
                if flags & 3 == 3 {
                    flags = MODRM
                        | if modrm & 0x38 == 0 && core.opcode & 8 == 0 {
                            4
                        } else {
                            0
                        };
                }
                let mode = modrm >> 6;
                let register = modrm & 7;
                let mut sib = 0;
                if register == 4 && mode != 3 {
                    sib = value(&mut streams[21], 1)?;
                    out.push(sib as u8);
                }
                if mode == 1 {
                    out.push(value(&mut streams[usize::from(register) + 1], 1)? as u8);
                }
                if mode == 2 || (mode == 0 && (register == 5 || sib & 7 == 5)) {
                    let stream = if mode == 0 && register == 5 { 14 } else { 13 };
                    let number =
                        value(&mut streams[stream], 3)? | (value(&mut streams[18], 1)? << 24);
                    out.extend_from_slice(&number.to_le_bytes());
                }
            }

            if flags & 3 == 1 {
                match flags & OPERAND {
                    0 => {
                        let address =
                            value(&mut streams[15], 3)? | (value(&mut streams[19], 1)? << 24);
                        out.extend_from_slice(&address.to_le_bytes());
                    }
                    4 => out.push(value(&mut streams[9], 1)? as u8),
                    12 => {
                        let target = if core.opcode == 0xe8 {
                            let slot = value(&mut streams[16], 1)? as usize;
                            if slot != 0 {
                                functions[slot]?
                            } else {
                                let target = value(&mut streams[16], 2)?
                                    | (value(&mut streams[20], 2)? << 16);
                                remember(&mut functions, &mut next_slot, target);
                                target
                            }
                        } else {
                            let delta =
                                value(&mut streams[17], 2)? | (value(&mut streams[20], 2)? << 16);
                            let signed = if delta & 1 == 0 {
                                delta >> 1
                            } else {
                                !(delta >> 1)
                            };
                            jump = jump.wrapping_add(signed);
                            jump
                        };
                        out.extend_from_slice(
                            &target.wrapping_sub(out.len() as u32 + 4).to_le_bytes(),
                        );
                    }
                    _ => return None,
                }
            } else {
                match flags & OPERAND {
                    0 => {}
                    4 => out.push(value(&mut streams[10], 1)? as u8),
                    8 if core.bytes[0] != 0x66 => {
                        out.extend_from_slice(&value(&mut streams[12], 4)?.to_le_bytes())
                    }
                    8 | 12 => {
                        out.extend_from_slice(&(value(&mut streams[11], 2)? as u16).to_le_bytes())
                    }
                    _ => return None,
                }
            }
        }
        if out.len() > size {
            return None;
        }
    }
    (out.len() == size && streams.iter().all(|stream| stream.is_empty())).then_some(out)
}

fn remember(table: &mut [Option<u32>; 256], next: &mut usize, address: u32) {
    table[*next] = Some(address);
    *next = *next % 255 + 1;
}

fn value(stream: &mut &[u8], n: usize) -> Option<u32> {
    let (bytes, tail) = stream.split_at_checked(n)?;
    *stream = tail;
    let mut word = [0; 4];
    word[..n].copy_from_slice(bytes);
    Some(u32::from_le_bytes(word))
}

#[derive(Clone, Copy)]
struct Core<'a> {
    bytes: &'a [u8],
    opcode: u8,
    flags: u8,
    modrm: Option<u8>,
}

fn read_core<'a>(stream: &mut &'a [u8], table: &[u8]) -> Option<Core<'a>> {
    let bytes = *stream;
    let mut opcode = value(stream, 1)? as u8;
    if opcode == 0xce {
        return Some(Core {
            bytes: &bytes[..1],
            opcode,
            flags: 0,
            modrm: None,
        });
    }
    if opcode == 0x66 {
        opcode = value(stream, 1)? as u8;
    }
    let key = if opcode == 0x0f {
        256 + value(stream, 1)? as usize
    } else {
        usize::from(opcode)
    };
    let flags = (table[key / 2] >> (4 * (key & 1))) & 15;
    let modrm = if flags & MODRM != 0 {
        Some(value(stream, 1)? as u8)
    } else {
        None
    };
    Some(Core {
        bytes: &bytes[..bytes.len() - stream.len()],
        opcode,
        flags,
        modrm,
    })
}
