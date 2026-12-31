//! File-backed previews. Hold the transcript until the last rule succeeds and
//! retain only span descriptors while a stage's output is still being built.
use std::{
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Read, Seek, Write},
    ops::Range,
    path::Path,
};

use crate::{color::Palette, platform::io::read_exact_at};
use anyhow::Result;
use bsed_lang::RewriteBatch;

use super::{
    Precondition, PreviewDisasm,
    source::{BLOCK, Source},
};

pub(super) struct MatchLog {
    file: BufWriter<File>,
    pending: Option<RewriteBatch>,
}

impl MatchLog {
    pub(super) fn new() -> io::Result<Self> {
        Ok(Self {
            file: BufWriter::new(tempfile::tempfile()?),
            pending: None,
        })
    }

    pub(super) fn push(&mut self, b: RewriteBatch) -> io::Result<()> {
        // Dense captures and guarded rules also share a record when their
        // geometry agrees. Keep page-sized groups so a single changed byte
        // never forces a per-match walk across an adjoining sparse hole.
        if let Some(p) = &mut self.pending
            && b.count == 1
            && p.arm == b.arm
            && p.input.end == b.input.start
            && p.output.end == b.output.start
            && b.input.end - p.input.start <= BLOCK as u64
            && b.output.end - p.output.start <= BLOCK as u64
            && (p.input.end - p.input.start) / p.count == b.input.end - b.input.start
            && (p.output.end - p.output.start) / p.count == b.output.end - b.output.start
        {
            p.input.end = b.input.end;
            p.output.end = b.output.end;
            p.count += 1;
            return Ok(());
        }
        self.flush_pending()?;
        self.pending = Some(b);
        Ok(())
    }

    fn flush_pending(&mut self) -> io::Result<()> {
        let Some(b) = self.pending.take() else {
            return Ok(());
        };
        for n in [
            b.input.start,
            b.input.end,
            b.output.start,
            b.output.end,
            b.count,
            b.arm.unwrap_or(u64::MAX),
        ] {
            self.file.write_all(&n.to_le_bytes())?;
        }
        Ok(())
    }

    fn visit(mut self, mut f: impl FnMut(RewriteBatch) -> io::Result<()>) -> io::Result<()> {
        self.flush_pending()?;
        let mut file = self.file.into_inner().map_err(|e| e.into_error())?;
        file.rewind()?;
        let mut reader = BufReader::new(file);
        while !reader.fill_buf()?.is_empty() {
            let mut words = [0; 6];
            for n in &mut words {
                let mut bytes = [0; 8];
                reader.read_exact(&mut bytes)?;
                *n = u64::from_le_bytes(bytes);
            }
            let [start, end, out, next, count, arm] = words;
            f(RewriteBatch {
                input: start..end,
                output: out..next,
                count,
                arm: (arm != u64::MAX).then_some(arm),
            })?;
        }
        Ok(())
    }
}

struct Window<'a> {
    source: &'a Source,
    start: u64,
    bytes: Vec<u8>,
}

impl<'a> Window<'a> {
    fn new(source: &'a Source) -> Self {
        Self {
            source,
            start: 0,
            bytes: Vec::new(),
        }
    }

    fn chunk(&mut self, range: Range<u64>) -> io::Result<&[u8]> {
        if self.bytes.is_empty()
            || range.start < self.start
            || range.start - self.start >= self.bytes.len() as u64
        {
            self.start = range.start / BLOCK as u64 * BLOCK as u64;
            self.bytes
                .resize((self.source.len - self.start).min(BLOCK as u64) as usize, 0);
            read_exact_at(
                &self.source.file,
                self.source.origin + self.start,
                &mut self.bytes,
            )?;
        }
        let at = (range.start - self.start) as usize;
        let n = (range.end - range.start).min((self.bytes.len() - at) as u64) as usize;
        Ok(&self.bytes[at..at + n])
    }

    fn hex(
        &mut self,
        mut span: Range<u64>,
        encoded: &mut [u8],
        out: &mut dyn Write,
    ) -> io::Result<()> {
        while !span.is_empty() {
            let b = self.chunk(span.clone())?;
            let dest = &mut encoded[..b.len() * 2];
            hex::encode_to_slice(b, &mut *dest).map_err(io::Error::other)?;
            out.write_all(dest)?;
            span.start += b.len() as u64;
        }
        Ok(())
    }
    fn read_small_into(&mut self, span: Range<u64>, out: &mut Vec<u8>) -> io::Result<bool> {
        out.clear();
        let len = span.end.saturating_sub(span.start);
        if len == 0 || len > 4096 {
            return Ok(false);
        }
        let mut cur = span.start;
        while cur < span.end {
            let b = self.chunk(cur..span.end)?;
            out.extend_from_slice(b);
            cur += b.len() as u64;
        }
        Ok(true)
    }
}

struct Edits<'a> {
    before: Window<'a>,
    after: Window<'a>,
    encoded: Vec<u8>,
    before_buf: Vec<u8>,
    after_buf: Vec<u8>,
    disasm_buf: String,
    count: u64,
    json: bool,
    palette: Palette,
    disasm: Option<&'a PreviewDisasm>,
}

impl Edits<'_> {
    fn equal(&mut self, a: &Range<u64>, b: &Range<u64>) -> io::Result<bool> {
        let n = a.end - a.start;
        if n != b.end - b.start {
            return Ok(false);
        }
        if std::ptr::eq(self.before.source, self.after.source) && a.start == b.start {
            return Ok(true);
        }
        if n >= BLOCK as u64 {
            return self
                .before
                .source
                .same_range(a.start, Some((self.after.source, b.start)), n);
        }
        let mut done = 0;
        while done < n {
            let x = self.before.chunk(a.start + done..a.end)?;
            let y = self.after.chunk(b.start + done..b.end)?;
            let take = x.len().min(y.len());
            if x[..take] != y[..take] {
                return Ok(false);
            }
            done += take as u64;
        }
        Ok(true)
    }

    fn batch(&mut self, b: RewriteBatch, out: &mut dyn Write) -> io::Result<()> {
        if self.equal(&b.input, &b.output)? {
            return Ok(());
        }
        let input_width = (b.input.end - b.input.start) / b.count;
        let output_width = (b.output.end - b.output.start) / b.count;
        for i in 0..b.count {
            let at = b.input.start + i * input_width;
            let to = b.output.start + i * output_width;
            let before = at..at + input_width;
            let after = to..to + output_width;
            if b.count > 1 && input_width == output_width && self.equal(&before, &after)? {
                continue;
            }
            let has_disasm = if let Some(d) = self.disasm {
                let has_b = self
                    .before
                    .read_small_into(before.clone(), &mut self.before_buf)?;
                let has_a = self
                    .after
                    .read_small_into(after.clone(), &mut self.after_buf)?;
                let b_info = has_b
                    .then(|| d.resolve_arch_vma(at, &self.before_buf))
                    .flatten();
                let a_info = has_a
                    .then(|| d.resolve_arch_vma(at, &self.after_buf))
                    .flatten();
                Some((b_info, a_info))
            } else {
                None
            };
            if self.json {
                if self.count != 0 {
                    out.write_all(b",")?;
                }
                write!(out, "{{\"offset\":{at},\"before\":\"")?;
                self.before.hex(before, &mut self.encoded, out)?;
                out.write_all(b"\",\"after\":\"")?;
                self.after.hex(after, &mut self.encoded, out)?;
                out.write_all(b"\"")?;
                if let Some(arm) = b.arm {
                    write!(out, ",\"arm\":{arm}")?;
                }
                if let Some((b_info, a_info)) = has_disasm {
                    if let Some((arch, vma)) = b_info {
                        out.write_all(b",\"before_disasm\":")?;
                        crate::asm::write_disasm_slice(
                            arch,
                            &self.before_buf,
                            vma,
                            true,
                            &mut self.disasm_buf,
                            out,
                        )?;
                    }
                    if let Some((arch, vma)) = a_info {
                        out.write_all(b",\"after_disasm\":")?;
                        crate::asm::write_disasm_slice(
                            arch,
                            &self.after_buf,
                            vma,
                            true,
                            &mut self.disasm_buf,
                            out,
                        )?;
                    }
                }
                out.write_all(b"}")?;
            } else {
                let p = self.palette;
                write!(
                    out,
                    "{}{at:#010x}{}{}:{} {}",
                    p.cyan(),
                    p.reset(),
                    p.dim(),
                    p.reset(),
                    p.red()
                )?;
                self.before.hex(before, &mut self.encoded, out)?;
                write!(
                    out,
                    "{} {}->{} {}",
                    p.reset(),
                    p.dim(),
                    p.reset(),
                    p.green()
                )?;
                self.after.hex(after, &mut self.encoded, out)?;
                writeln!(out, "{}", p.reset())?;
                if let Some((b_info, a_info)) = has_disasm {
                    if let Some((arch, vma)) = b_info {
                        write!(out, "  {}- ", p.red())?;
                        crate::asm::write_disasm_slice(
                            arch,
                            &self.before_buf,
                            vma,
                            false,
                            &mut self.disasm_buf,
                            out,
                        )?;
                        writeln!(out, "{}", p.reset())?;
                    }
                    if let Some((arch, vma)) = a_info {
                        write!(out, "  {}+ ", p.green())?;
                        crate::asm::write_disasm_slice(
                            arch,
                            &self.after_buf,
                            vma,
                            false,
                            &mut self.disasm_buf,
                            out,
                        )?;
                        writeln!(out, "{}", p.reset())?;
                    }
                }
            }
            self.count += 1;
        }
        Ok(())
    }
}

pub(super) struct Reports {
    file: BufWriter<File>,
    json: bool,
    palette: Palette,
}

impl Reports {
    pub(super) fn new(json: bool, palette: Palette) -> io::Result<Self> {
        Ok(Self {
            file: BufWriter::new(tempfile::tempfile()?),
            json,
            palette: if json { Palette::disabled() } else { palette },
        })
    }

    pub(super) fn append(
        &mut self,
        step: usize,
        label: &Path,
        matched: u64,
        log: MatchLog,
        input: &Source,
        output: &Source,
        precondition: Option<&Precondition>,
        disasm: Option<&PreviewDisasm>,
    ) -> Result<()> {
        let mut edits = Edits {
            before: Window::new(input),
            after: Window::new(output),
            encoded: vec![0; 2 * BLOCK],
            before_buf: Vec::new(),
            after_buf: Vec::new(),
            disasm_buf: String::new(),
            count: 0,
            json: self.json,
            palette: self.palette,
            disasm,
        };
        if self.json {
            write!(self.file, "{{\"step\":{step},\"source\":")?;
            serde_json::to_writer(&mut self.file, &label.to_string_lossy())?;
            write!(self.file, ",\"matches\":{matched},\"edits\":[")?;
            log.visit(|b| edits.batch(b, &mut self.file))?;
            write!(
                self.file,
                "],\"input_size\":{},\"output_size\":{}",
                input.len, output.len
            )?;
            if let Some(precondition) = precondition {
                self.file.write_all(b",\"precondition\":")?;
                serde_json::to_writer(&mut self.file, precondition)?;
            }
            writeln!(self.file, "}}")?;
        } else {
            // The human header reports the number of changed matches before its lines.
            let mut body = BufWriter::new(tempfile::tempfile()?);
            log.visit(|b| edits.batch(b, &mut body))?;
            let mut body = body.into_inner().map_err(|e| e.into_error())?;
            body.rewind()?;
            let p = self.palette;
            writeln!(
                self.file,
                "{}{}{}{}:{} {}{matched}{} {}, {}{}{} {}",
                p.bold(),
                label.display(),
                p.reset(),
                p.dim(),
                p.reset(),
                p.cyan(),
                p.reset(),
                if matched == 1 { "match" } else { "matches" },
                p.yellow(),
                edits.count,
                p.reset(),
                if edits.count == 1 { "edit" } else { "edits" }
            )?;
            io::copy(&mut body, &mut self.file)?;
        }
        Ok(())
    }

    pub(super) fn publish(&mut self, out: &mut dyn Write) -> Result<()> {
        self.file.flush()?;
        let file = self.file.get_mut();
        file.rewind()?;
        io::copy(file, out)?;
        Ok(())
    }
}
