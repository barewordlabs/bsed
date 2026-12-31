use crate::{
    args::{Dump, Undump},
    color::{self, ColorConfig, Palette},
    files,
};
use anyhow::{Context, Result, bail, ensure};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};

const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";
const HEX_UPPER: &[u8; 16] = b"0123456789ABCDEF";
const OUT_FLUSH_THRESHOLD: usize = 60 * 1024;
const IN_CHUNK_BYTES: usize = 64 * 1024;

#[inline]
fn push_hex_u64_min8(buf: &mut Vec<u8>, value: u64) {
    let mut digits = [b'0'; 16];
    let mut v = value;
    let mut at = 16usize;
    while v != 0 {
        at -= 1;
        digits[at] = HEX_LOWER[(v & 0xf) as usize];
        v >>= 4;
    }
    let start = at.min(8);
    buf.extend_from_slice(&digits[start..]);
}

#[inline]
fn push_hex_bytes(buf: &mut Vec<u8>, bytes: &[u8], table: &[u8; 16]) {
    let start = buf.len();
    buf.resize(start + bytes.len() * 2, 0);
    let dst = &mut buf[start..];
    for (i, &b) in bytes.iter().enumerate() {
        dst[i * 2] = table[(b >> 4) as usize];
        dst[i * 2 + 1] = table[(b & 0xf) as usize];
    }
}

#[inline]
fn push_bits_byte(buf: &mut Vec<u8>, b: u8) {
    let bits = [
        b'0' + ((b >> 7) & 1),
        b'0' + ((b >> 6) & 1),
        b'0' + ((b >> 5) & 1),
        b'0' + ((b >> 4) & 1),
        b'0' + ((b >> 3) & 1),
        b'0' + ((b >> 2) & 1),
        b'0' + ((b >> 1) & 1),
        b'0' + (b & 1),
    ];
    buf.extend_from_slice(&bits);
}

struct Layout {
    cols: usize,
    group: usize,
    bits: bool,
    upper: bool,
    plain: bool,
    palette: Palette,
}

impl Layout {
    #[inline]
    fn row(&self, buf: &mut Vec<u8>, offset: u64, data: &[u8]) {
        let hex_table = if self.upper { HEX_UPPER } else { HEX_LOWER };
        if self.plain {
            push_hex_bytes(buf, data, hex_table);
            buf.push(b'\n');
            return;
        }
        let p = self.palette;
        if !p.enabled && !self.bits {
            if self.cols == 16 && self.group == 2 && data.len() == 16 && offset <= 0xffff_ffff {
                let mut line = [b' '; 68];
                let o = offset as u32;
                line[0] = HEX_LOWER[((o >> 28) & 0xf) as usize];
                line[1] = HEX_LOWER[((o >> 24) & 0xf) as usize];
                line[2] = HEX_LOWER[((o >> 20) & 0xf) as usize];
                line[3] = HEX_LOWER[((o >> 16) & 0xf) as usize];
                line[4] = HEX_LOWER[((o >> 12) & 0xf) as usize];
                line[5] = HEX_LOWER[((o >> 8) & 0xf) as usize];
                line[6] = HEX_LOWER[((o >> 4) & 0xf) as usize];
                line[7] = HEX_LOWER[(o & 0xf) as usize];
                line[8] = b':';
                for g in 0..8 {
                    let b0 = data[g * 2];
                    let b1 = data[g * 2 + 1];
                    let base = 10 + g * 5;
                    line[base] = hex_table[(b0 >> 4) as usize];
                    line[base + 1] = hex_table[(b0 & 0xf) as usize];
                    line[base + 2] = hex_table[(b1 >> 4) as usize];
                    line[base + 3] = hex_table[(b1 & 0xf) as usize];
                }
                for i in 0..16 {
                    let b = data[i];
                    line[51 + i] = if b.wrapping_sub(0x20) < 0x5f { b } else { b'.' };
                }
                line[67] = b'\n';
                buf.extend_from_slice(&line);
                return;
            }
            // Fast path: uncolored hex dump (general cols/group/tail).
            push_hex_u64_min8(buf, offset);
            buf.extend_from_slice(b": ");
            for (index, group) in data.chunks(self.group).enumerate() {
                if index > 0 {
                    buf.push(b' ');
                }
                push_hex_bytes(buf, group, hex_table);
            }
            let width = |n: usize| n * 2 + (n - 1) / self.group;
            let pad = width(self.cols) - width(data.len()) + 2;
            let old_len = buf.len();
            buf.resize(old_len + pad + data.len() + 1, b' ');
            let ascii = &mut buf[old_len + pad..old_len + pad + data.len()];
            for (dst, &b) in ascii.iter_mut().zip(data.iter()) {
                *dst = if b.wrapping_sub(0x20) < 0x5f { b } else { b'.' };
            }
            buf[old_len + pad + data.len()] = b'\n';
            return;
        }
        if p.enabled {
            buf.extend_from_slice(p.yellow().as_bytes());
        }
        push_hex_u64_min8(buf, offset);
        if p.enabled {
            buf.extend_from_slice(p.reset().as_bytes());
            buf.extend_from_slice(p.dim().as_bytes());
            buf.push(b':');
            buf.extend_from_slice(p.reset().as_bytes());
            buf.push(b' ');
        } else {
            buf.extend_from_slice(b": ");
        }
        let mut active = "";
        for (index, group) in data.chunks(self.group).enumerate() {
            if index > 0 {
                if !active.is_empty() {
                    buf.extend_from_slice(color::RESET.as_bytes());
                    active = "";
                }
                buf.push(b' ');
            }
            if !p.enabled {
                if self.bits {
                    for &byte in group {
                        push_bits_byte(buf, byte);
                    }
                } else {
                    push_hex_bytes(buf, group, hex_table);
                }
                continue;
            }
            for &byte in group {
                let next = color::byte_style(byte);
                if next != active {
                    if !active.is_empty() {
                        buf.extend_from_slice(color::RESET.as_bytes());
                    }
                    if !next.is_empty() {
                        buf.extend_from_slice(next.as_bytes());
                    }
                    active = next;
                }
                if self.bits {
                    push_bits_byte(buf, byte);
                } else {
                    buf.push(hex_table[(byte >> 4) as usize]);
                    buf.push(hex_table[(byte & 0xf) as usize]);
                }
            }
        }
        if !active.is_empty() {
            buf.extend_from_slice(color::RESET.as_bytes());
            active = "";
        }
        let digits = if self.bits { 8 } else { 2 };
        let width = |n: usize| n * digits + (n - 1) / self.group;
        let pad = width(self.cols) - width(data.len()) + 2;
        buf.resize(buf.len() + pad, b' ');
        for &b in data {
            if p.enabled {
                let next = color::byte_style(b);
                if next != active {
                    if !active.is_empty() {
                        buf.extend_from_slice(color::RESET.as_bytes());
                    }
                    if !next.is_empty() {
                        buf.extend_from_slice(next.as_bytes());
                    }
                    active = next;
                }
            }
            buf.push(if b.wrapping_sub(0x20) < 0x5f { b } else { b'.' });
        }
        if !active.is_empty() {
            buf.extend_from_slice(color::RESET.as_bytes());
        }
        buf.push(b'\n');
    }
}

pub fn run(args: Dump, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    if args.reverse {
        return reverse(
            Undump {
                input: args.input,
                output: args.output,
                plain: args.plain,
                bits: args.bits,
            },
            out,
        );
    }
    ensure!(
        args.arch.is_none()
            || args.section.is_some()
            || args.vma.is_some()
            || args.symbol.is_some(),
        "--arch requires --section, --vma, or --symbol"
    );
    let (mut offset, mut input) = if let Some(sec_name) = &args.section {
        let prepared = files::prepare_seekable(&args.input)?;
        let sec = crate::container::resolve_section_input(
            &prepared,
            &args.input,
            sec_name,
            args.arch.as_deref(),
        )?;
        let (abs_offset, eff_len, eff_vma) = crate::container::apply_section_range(
            &sec,
            args.range.offset.unwrap_or(0),
            args.range.length,
        )?;
        let display_offset = if sec.mapped { eff_vma } else { abs_offset };
        (display_offset, prepared.reader(abs_offset, Some(eff_len))?)
    } else if let Some(vma) = args.vma {
        let prepared = files::prepare_seekable(&args.input)?;
        let resolved =
            crate::container::resolve_vma_input(&prepared, &args.input, vma, args.arch.as_deref())?;
        let eff_len = args
            .range
            .length
            .map_or(resolved.remaining, |l| l.min(resolved.remaining));
        (
            resolved.vma,
            prepared.reader(resolved.file_offset, Some(eff_len))?,
        )
    } else if let Some(sym_name) = &args.symbol {
        let prepared = files::prepare_seekable(&args.input)?;
        let sym = crate::container::resolve_symbol_input(
            &prepared,
            &args.input,
            sym_name,
            args.arch.as_deref(),
        )?;
        let eff_len = match (args.range.length, sym.size) {
            (Some(req), Some(sz)) => Some(req.min(sz)),
            (Some(req), None) => Some(req),
            (None, Some(sz)) => Some(sz),
            (None, None) => None,
        };
        (sym.vma, prepared.reader(sym.file_offset, eff_len)?)
    } else {
        let offset = args.range.offset.unwrap_or(0);
        (
            offset,
            files::reader(&args.input, offset, args.range.length)?,
        )
    };
    let cols = args.cols.unwrap_or(if args.plain {
        30
    } else if args.bits {
        6
    } else {
        16
    });
    let group = match args.group {
        Some(0) => cols,
        Some(n) => n,
        None if args.bits => 1,
        None => 2,
    };
    let palette = if args.plain || args.raw {
        Palette::disabled()
    } else {
        color.for_output(args.output.as_deref())
    };
    let layout = Layout {
        cols,
        group,
        bits: args.bits,
        upper: args.upper,
        plain: args.plain,
        palette,
    };
    files::output(args.output.as_deref(), out, None, |out| {
        if args.raw {
            io::copy(&mut input, out)?;
            return Ok(());
        }
        let mut out_buf = Vec::with_capacity(64 * 1024);
        let zero_row = if args.autoskip {
            vec![0u8; cols]
        } else {
            Vec::new()
        };
        let mut zeros = 0u64;
        let mut in_buf = vec![0u8; IN_CHUNK_BYTES.max(cols)];
        let mut filled = 0usize;
        let mut eof = false;

        let emit_row = |row: &[u8],
                        offset: &mut u64,
                        zeros: &mut u64,
                        out_buf: &mut Vec<u8>,
                        out: &mut dyn Write|
         -> Result<()> {
            if args.autoskip && row.len() == cols && row.iter().all(|&b| b == 0) {
                if *zeros == 0 {
                    layout.row(out_buf, *offset, row);
                }
                *zeros += 1;
            } else {
                if *zeros > 1 {
                    let trailing = u64::from(row.is_empty());
                    let hidden = *zeros - 1 - trailing;
                    if hidden >= 2 {
                        if palette.enabled {
                            out_buf.extend_from_slice(palette.gray().as_bytes());
                            out_buf.push(b'*');
                            out_buf.extend_from_slice(palette.reset().as_bytes());
                            out_buf.push(b'\n');
                        } else {
                            out_buf.extend_from_slice(b"*\n");
                        }
                    } else if hidden == 1 {
                        layout.row(out_buf, *offset - (*zeros - 1) * cols as u64, &zero_row);
                    }
                    if trailing != 0 {
                        layout.row(out_buf, *offset - cols as u64, &zero_row);
                    }
                }
                *zeros = 0;
                if row.is_empty() {
                    return Ok(());
                }
                layout.row(out_buf, *offset, row);
            }
            *offset = offset
                .checked_add(row.len() as u64)
                .context("dump offset overflow")?;
            if out_buf.len() >= OUT_FLUSH_THRESHOLD {
                out.write_all(out_buf)?;
                out_buf.clear();
            }
            Ok(())
        };

        loop {
            while !eof && filled < in_buf.len() {
                match input.read(&mut in_buf[filled..]) {
                    Ok(0) => {
                        eof = true;
                        break;
                    }
                    Ok(n) => filled += n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) => return Err(e.into()),
                }
            }
            let full_bytes = (filled / cols) * cols;
            let mut pos = 0usize;
            while pos < full_bytes {
                emit_row(
                    &in_buf[pos..pos + cols],
                    &mut offset,
                    &mut zeros,
                    &mut out_buf,
                    out,
                )?;
                pos += cols;
            }
            let rem = filled - full_bytes;
            if rem > 0 {
                in_buf.copy_within(full_bytes..filled, 0);
            }
            filled = rem;
            if eof {
                if filled > 0 {
                    emit_row(
                        &in_buf[..filled],
                        &mut offset,
                        &mut zeros,
                        &mut out_buf,
                        out,
                    )?;
                }
                emit_row(&[], &mut offset, &mut zeros, &mut out_buf, out)?;
                break;
            }
        }
        if !out_buf.is_empty() {
            out.write_all(&out_buf)?;
        }
        Ok(())
    })
}

pub fn reverse(args: Undump, out: &mut dyn Write) -> Result<()> {
    let mut input = BufReader::new(files::reader(&args.input, 0, None)?);
    if args.plain {
        return files::output(args.output.as_deref(), out, None, |out| {
            decode_plain(&mut input, out)
        });
    }
    if let Some(path) = args.output.as_deref().filter(|p| !files::stdin_path(p)) {
        return files::named_output(path, None, |file, _| {
            let mut output = BufWriter::new(file);
            decode_rows(&mut input, args.bits, |address, gap, row| {
                if gap != 0 {
                    output.seek(SeekFrom::Start(address))?;
                }
                output.write_all(row)
            })?;
            output.flush()?;
            Ok(true)
        });
    }
    decode_rows(&mut input, args.bits, |_, gap, row| {
        io::copy(&mut io::repeat(0).take(gap), out)?;
        out.write_all(row)
    })
}

fn decode_plain(input: &mut dyn BufRead, out: &mut dyn Write) -> Result<()> {
    let mut high = None;
    let mut decoded = Vec::new();
    let mut position = 0u64;
    loop {
        let block = input.fill_buf()?;
        if block.is_empty() {
            break;
        }
        decoded.clear();
        for &b in block {
            position += 1;
            if b.is_ascii_whitespace() {
                continue;
            }
            let digit = (b as char)
                .to_digit(16)
                .with_context(|| format!("invalid hex digit at input byte {position}"))?
                as u8;
            if let Some(first) = high.take() {
                decoded.push(first << 4 | digit);
            } else {
                high = Some(digit);
            }
        }
        out.write_all(&decoded)?;
        let consumed = block.len();
        input.consume(consumed);
    }
    ensure!(high.is_none(), "incomplete final hex byte");
    Ok(())
}

#[inline]
fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn decode_rows(
    input: &mut dyn BufRead,
    bits: bool,
    mut write: impl FnMut(u64, u64, &[u8]) -> io::Result<()>,
) -> Result<()> {
    let mut offset = 0u64;
    let mut line = String::new();
    let mut row = Vec::new();
    let mut number = 0;
    let mut star = false;
    let mut saw_row = false;
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        number += 1;
        if line.trim().is_empty() {
            continue;
        }
        if line.trim() == "*" {
            ensure!(
                saw_row && !star,
                "line {number}: unexpected zero-row marker"
            );
            star = true;
            continue;
        }
        let (address, columns) = line
            .trim_end_matches(['\r', '\n'])
            .split_once(':')
            .with_context(|| format!("line {number}: expected a hex address followed by ':'"))?;
        let address = u64::from_str_radix(address.trim(), 16)
            .with_context(|| format!("line {number}: invalid hex address"))?;
        ensure!(
            address >= offset,
            "line {number}: address {address:#x} precedes {offset:#x}"
        );
        ensure!(
            !star || address > offset,
            "line {number}: zero-row marker requires a forward address"
        );
        star = false;
        saw_row = true;
        let columns = columns.strip_prefix(' ').unwrap_or(columns);
        let hex_field = columns.split_once("  ").map_or(columns, |(field, _)| field);
        row.clear();
        for group in hex_field.split_ascii_whitespace() {
            if bits {
                ensure!(
                    group.len().is_multiple_of(8)
                        && group.bytes().all(|b| matches!(b, b'0' | b'1')),
                    "line {number}: invalid bit group '{group}'"
                );
                for byte in group.as_bytes().as_chunks::<8>().0 {
                    row.push(byte.iter().fold(0, |value, b| (value << 1) | (b - b'0')));
                }
            } else {
                let raw = group.as_bytes();
                ensure!(
                    raw.len().is_multiple_of(2),
                    "line {number}: invalid hex group '{group}'"
                );
                for pair in raw.as_chunks::<2>().0 {
                    let hi = hex_nibble(pair[0])
                        .with_context(|| format!("line {number}: invalid hex group '{group}'"))?;
                    let lo = hex_nibble(pair[1])
                        .with_context(|| format!("line {number}: invalid hex group '{group}'"))?;
                    row.push((hi << 4) | lo);
                }
            }
        }
        if row.is_empty() {
            bail!("line {number}: missing hex bytes");
        }
        let end = address
            .checked_add(row.len() as u64)
            .context("dump address overflow")?;
        write(address, address - offset, &row)?;
        offset = end;
    }
    ensure!(!star, "unterminated zero-row marker");
    Ok(())
}
