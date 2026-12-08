use crate::{
    args::{Dump, Undump},
    color::{self, ColorConfig, Palette},
    files,
};
use anyhow::{Context, Result, bail, ensure};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};

struct Layout {
    cols: usize,
    group: usize,
    bits: bool,
    upper: bool,
    plain: bool,
    palette: Palette,
}

impl Layout {
    fn write_hex(&self, out: &mut dyn Write, bytes: &[u8]) -> Result<()> {
        let mut stack = [0u8; 64];
        for chunk in bytes.chunks(32) {
            let dst = &mut stack[..chunk.len() * 2];
            if self.upper {
                hex::encode_to_slice(chunk, dst).expect("hex buffer sized to 2 * chunk");
                dst.make_ascii_uppercase();
            } else {
                hex::encode_to_slice(chunk, dst).expect("hex buffer sized to 2 * chunk");
            }
            out.write_all(dst)?;
        }
        Ok(())
    }

    fn row(&self, out: &mut dyn Write, offset: u64, data: &[u8]) -> Result<()> {
        if self.plain {
            self.write_hex(out, data)?;
            writeln!(out)?;
            return Ok(());
        }
        let p = self.palette;
        write!(
            out,
            "{}{offset:08x}{}{}:{} ",
            p.yellow(),
            p.reset(),
            p.dim(),
            p.reset()
        )?;
        let mut active = "";
        for (index, group) in data.chunks(self.group).enumerate() {
            if index > 0 {
                if !active.is_empty() {
                    out.write_all(color::RESET.as_bytes())?;
                    active = "";
                }
                out.write_all(b" ")?;
            }
            if !p.enabled {
                if self.bits {
                    for byte in group {
                        write!(out, "{byte:08b}")?;
                    }
                } else {
                    self.write_hex(out, group)?;
                }
                continue;
            }
            for &byte in group {
                let next = color::byte_style(byte);
                if next != active {
                    if !active.is_empty() {
                        out.write_all(color::RESET.as_bytes())?;
                    }
                    if !next.is_empty() {
                        out.write_all(next.as_bytes())?;
                    }
                    active = next;
                }
                if self.bits {
                    write!(out, "{byte:08b}")?;
                } else if self.upper {
                    write!(out, "{byte:02X}")?;
                } else {
                    write!(out, "{byte:02x}")?;
                }
            }
        }
        if !active.is_empty() {
            out.write_all(color::RESET.as_bytes())?;
            active = "";
        }
        let digits = if self.bits { 8 } else { 2 };
        let width = |n: usize| n * digits + (n - 1) / self.group;
        write!(
            out,
            "{:padding$}  ",
            "",
            padding = width(self.cols) - width(data.len())
        )?;
        for &b in data {
            if p.enabled {
                let next = color::byte_style(b);
                if next != active {
                    if !active.is_empty() {
                        out.write_all(color::RESET.as_bytes())?;
                    }
                    if !next.is_empty() {
                        out.write_all(next.as_bytes())?;
                    }
                    active = next;
                }
            }
            out.write_all(&[if b.is_ascii_graphic() || b == b' ' {
                b
            } else {
                b'.'
            }])?;
        }
        if !active.is_empty() {
            out.write_all(color::RESET.as_bytes())?;
        }
        writeln!(out)?;
        Ok(())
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
    let (mut offset, length) = if let Some(sec_name) = &args.section {
        let sec = crate::container::resolve_section(&args.input, sec_name)?;
        (sec.offset, Some(sec.size))
    } else {
        (args.range.offset.unwrap_or(0), args.range.length)
    };
    let mut input = BufReader::new(files::reader(&args.input, offset, length)?);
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
        let mut row = Vec::with_capacity(cols);
        let zero_row = vec![0u8; cols];
        let mut zeros = 0u64;
        loop {
            row.clear();
            input.by_ref().take(cols as u64).read_to_end(&mut row)?;
            if args.autoskip && row == zero_row {
                if zeros == 0 {
                    layout.row(out, offset, &row)?;
                }
                zeros += 1;
            } else {
                if zeros > 1 {
                    let trailing = u64::from(row.is_empty());
                    let hidden = zeros - 1 - trailing;
                    if hidden >= 2 {
                        writeln!(out, "{}*{}", palette.gray(), palette.reset())?;
                    } else if hidden == 1 {
                        layout.row(out, offset - (zeros - 1) * cols as u64, &zero_row)?;
                    }
                    if trailing != 0 {
                        layout.row(out, offset - cols as u64, &zero_row)?;
                    }
                }
                zeros = 0;
                if row.is_empty() {
                    break;
                }
                layout.row(out, offset, &row)?;
            }
            offset = offset
                .checked_add(row.len() as u64)
                .context("dump offset overflow")?;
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

fn decode_rows(
    input: &mut dyn BufRead,
    bits: bool,
    mut write: impl FnMut(u64, u64, &[u8]) -> io::Result<()>,
) -> Result<()> {
    let mut offset = 0u64;
    let mut line = String::new();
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
        let mut row = Vec::new();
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
                row.extend(
                    hex::decode(group)
                        .with_context(|| format!("line {number}: invalid hex group '{group}'"))?,
                );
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
