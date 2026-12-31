//! `bsed info` — quick, bounded-memory ELF, Mach-O, PE, and WebAssembly container inspector.
use std::io::Write;

use anyhow::Result;

use crate::{
    args::Info,
    color::{ColorConfig, Palette},
    container, files,
};

struct HexCol {
    val: u64,
    width: usize,
    right: bool,
}

impl std::fmt::Display for HexCol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut buf = [0u8; 18];
        let mut pos = buf.len();
        let mut v = self.val;
        loop {
            pos -= 1;
            buf[pos] = HEX[(v & 0xf) as usize];
            v >>= 4;
            if v == 0 {
                break;
            }
        }
        pos -= 2;
        buf[pos] = b'0';
        buf[pos + 1] = b'x';
        let s = std::str::from_utf8(&buf[pos..]).unwrap_or("0x0");
        let pad = self.width.saturating_sub(s.len());
        if self.right {
            for _ in 0..pad {
                f.write_str(" ")?;
            }
            f.write_str(s)
        } else {
            f.write_str(s)?;
            for _ in 0..pad {
                f.write_str(" ")?;
            }
            Ok(())
        }
    }
}

fn hex_left(val: u64, width: usize) -> HexCol {
    HexCol {
        val,
        width,
        right: false,
    }
}

fn hex_right(val: u64, width: usize) -> HexCol {
    HexCol {
        val,
        width,
        right: true,
    }
}

fn matches_filter(name: &str, filter: Option<&str>) -> bool {
    match filter {
        Some(f) => name.to_ascii_lowercase().contains(&f.to_ascii_lowercase()),
        None => true,
    }
}

pub fn run(args: Info, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    let prepared = files::prepare_seekable(&args.input)?;
    let explicit_view = args.sections || args.symbols || args.imports || args.exports || args.all;
    let show_summary = !explicit_view || args.all;
    let show_sections = !explicit_view || args.sections || args.all;
    let show_symbols = args.symbols || args.all;
    let show_imports = args.imports || args.all;
    let show_exports = args.exports || args.all;
    let opts = container::InspectOptions {
        symbols: args.json || show_summary || show_symbols,
        imports: args.json || show_summary || show_imports,
        exports: args.json || show_summary || show_exports,
    };
    let mut info = container::inspect_input(&prepared, &args.input, args.arch.as_deref(), opts)?;
    let filter = args.filter.as_deref();
    if filter.is_some() {
        info.sections.retain(|s| matches_filter(&s.name, filter));
        info.symbols.retain(|s| matches_filter(&s.name, filter));
        info.imports.retain(|i| {
            matches_filter(&i.name, filter)
                || i.library
                    .as_deref()
                    .is_some_and(|lib| matches_filter(lib, filter))
        });
        info.exports.retain(|e| matches_filter(&e.name, filter));
    }

    let palette = if args.json {
        Palette::disabled()
    } else {
        color.for_output(args.output.as_deref())
    };

    files::output(args.output.as_deref(), out, None, |out| {
        if args.json {
            serde_json::to_writer_pretty(&mut *out, &info).map_err(std::io::Error::from)?;
            writeln!(out)?;
            return Ok(());
        }

        let p = palette;
        if show_summary {
            writeln!(
                out,
                "{}{}{}  {}({} · {} · {}-endian · {} bytes){}",
                p.bold(),
                args.input.display(),
                p.reset(),
                p.dim(),
                info.format,
                info.arch.unwrap_or("unknown"),
                info.endian,
                info.file_size,
                p.reset()
            )?;
            if let Some(entry) = info.entry {
                writeln!(
                    out,
                    "  {}entry:{}       {}{entry:#x}{}",
                    p.dim(),
                    p.reset(),
                    p.cyan(),
                    p.reset()
                )?;
            }
            if !info.slices.is_empty() {
                let slice_list: Vec<String> = info
                    .slices
                    .iter()
                    .map(|s| format!("{} ({:#x}..+{:#x})", s.arch, s.offset, s.size))
                    .collect();
                writeln!(
                    out,
                    "  {}slices:{}      {}",
                    p.dim(),
                    p.reset(),
                    slice_list.join(", ")
                )?;
            }
            writeln!(
                out,
                "  {}counts:{}      {} sections · {} symbols · {} imports · {} exports{}",
                p.dim(),
                p.reset(),
                info.sections.len(),
                info.symbols.len(),
                info.imports.len(),
                info.exports.len(),
                if info.data_in_code_count > 0 {
                    format!(" · {} data-in-code ranges", info.data_in_code_count)
                } else {
                    String::new()
                }
            )?;
        }

        if show_sections {
            if show_summary {
                writeln!(out)?;
            }
            writeln!(
                out,
                "{}Sections ({}):{}",
                p.bold_green(),
                info.sections.len(),
                p.reset()
            )?;
            if info.sections.is_empty() {
                writeln!(out, "  {}(none){}", p.dim(), p.reset())?;
            } else {
                writeln!(
                    out,
                    "  {}{:<28} {:>12} {:>12} {:>18}{}",
                    p.dim(),
                    "NAME",
                    "FILE OFFSET",
                    "SIZE",
                    "VMA",
                    p.reset()
                )?;
                for sec in &info.sections {
                    writeln!(
                        out,
                        "  {}{:<28}{} {}{}{} {} {}{}{}",
                        p.yellow(),
                        sec.name,
                        p.reset(),
                        p.cyan(),
                        hex_right(sec.offset, 12),
                        p.reset(),
                        hex_right(sec.size, 12),
                        p.green(),
                        hex_right(sec.vma, 18),
                        p.reset()
                    )?;
                }
            }
        }

        if show_symbols {
            if show_summary || show_sections {
                writeln!(out)?;
            }
            writeln!(
                out,
                "{}Symbols ({}):{}",
                p.bold_green(),
                info.symbols.len(),
                p.reset()
            )?;
            if info.symbols.is_empty() {
                writeln!(out, "  {}(none){}", p.dim(), p.reset())?;
            } else {
                writeln!(
                    out,
                    "  {}{:<18} {:>10} {:<6} {:<20} NAME{}",
                    p.dim(),
                    "VMA",
                    "SIZE",
                    "KIND",
                    "SECTION",
                    p.reset()
                )?;
                for sym in &info.symbols {
                    writeln!(
                        out,
                        "  {}{}{} {} {}{:<6}{} {}{:<20}{} {}",
                        p.cyan(),
                        hex_left(sym.address, 18),
                        p.reset(),
                        hex_right(sym.size, 10),
                        p.dim(),
                        sym.kind,
                        p.reset(),
                        p.yellow(),
                        sym.section.as_deref().unwrap_or("-"),
                        p.reset(),
                        sym.name
                    )?;
                }
            }
        }

        if show_imports {
            if show_summary || show_sections || show_symbols {
                writeln!(out)?;
            }
            writeln!(
                out,
                "{}Imports ({}):{}",
                p.bold_green(),
                info.imports.len(),
                p.reset()
            )?;
            if info.imports.is_empty() {
                writeln!(out, "  {}(none){}", p.dim(), p.reset())?;
            } else {
                for imp in &info.imports {
                    if let Some(lib) = &imp.library {
                        writeln!(
                            out,
                            "  {}{}{}  {}({lib}){}",
                            p.green(),
                            imp.name,
                            p.reset(),
                            p.dim(),
                            p.reset()
                        )?;
                    } else {
                        writeln!(out, "  {}{}{}", p.green(), imp.name, p.reset())?;
                    }
                }
            }
        }

        if show_exports {
            if show_summary || show_sections || show_symbols || show_imports {
                writeln!(out)?;
            }
            writeln!(
                out,
                "{}Exports ({}):{}",
                p.bold_green(),
                info.exports.len(),
                p.reset()
            )?;
            if info.exports.is_empty() {
                writeln!(out, "  {}(none){}", p.dim(), p.reset())?;
            } else {
                for exp in &info.exports {
                    writeln!(
                        out,
                        "  {}{}{} {}{}{}",
                        p.cyan(),
                        hex_left(exp.address, 18),
                        p.reset(),
                        p.green(),
                        exp.name,
                        p.reset()
                    )?;
                }
            }
        }

        Ok(())
    })
}
