use std::{cmp::Reverse, collections::BinaryHeap, io::Read, ops::Range, path::Path};

use anyhow::{Context, Result};
use bsed_lang::{Candidate, Capture, CompiledPattern, MatchRequest};
use regex::bytes::{Captures, Regex, RegexBuilder};
use serde_json::{Value, json};

use super::{OutputError, Report, fixed::Fixed};
use crate::{
    args::{Search, SearchInput},
    assembly::{Programs, header},
    files,
    input::WindowInput,
    language::{self, Host},
};

pub(super) enum Matcher {
    Fixed(Fixed),
    Regex(Regex),
    Bsed(Box<CompiledPattern>),
    Assembly(Box<Programs<CompiledPattern>>),
}

impl Matcher {
    pub(super) fn is_native(&self) -> bool {
        matches!(self, Self::Bsed(_) | Self::Assembly(_))
    }

    pub fn compile(
        host: &Host,
        args: &Search,
        hints: &[String],
        source: SearchInput,
    ) -> Result<Self> {
        let source = match source {
            SearchInput::Default(s) if args.regex => SearchInput::Regex(s),
            SearchInput::Default(s) if args.fixed_strings => SearchInput::Literal(s),
            SearchInput::Default(s) if args.bsed => SearchInput::Structural(s),
            source => source,
        };
        let expression = match source {
            SearchInput::Default(text) if args.asm => {
                return Ok(Self::Assembly(Box::new(host.assembly_pattern_with_hints(
                    language::inline(text)?,
                    args.code_start.is_some(),
                    hints,
                )?)));
            }
            SearchInput::File(path) if args.asm => {
                return Ok(Self::Assembly(Box::new(host.assembly_pattern_with_hints(
                    language::source_file(&path)?,
                    args.code_start.is_some(),
                    hints,
                )?)));
            }
            SearchInput::File(path) if args.fixed_strings => {
                let source = language::source_file(&path)?;
                let raw = source.text()?;
                let body = raw
                    .strip_suffix("\r\n")
                    .or_else(|| raw.strip_suffix('\n'))
                    .filter(|s| !s.is_empty())
                    .unwrap_or(raw);
                return Ok(Self::Fixed(Fixed::literal(
                    body.as_bytes().to_vec(),
                    args.ignore_case,
                )?));
            }
            SearchInput::File(path) if args.regex => {
                let source = language::source_file(&path)?;
                let raw = source.text()?;
                let body = raw
                    .strip_suffix("\r\n")
                    .or_else(|| raw.strip_suffix('\n'))
                    .filter(|s| !s.is_empty())
                    .unwrap_or(raw);
                return Ok(Self::Regex(
                    RegexBuilder::new(body)
                        .unicode(false)
                        .case_insensitive(args.ignore_case)
                        .build()?,
                ));
            }
            SearchInput::File(path) => {
                return Ok(Self::Bsed(Box::new(
                    host.pattern(language::source_file(&path)?)?,
                )));
            }
            SearchInput::Literal(text) => {
                return Ok(Self::Fixed(Fixed::literal(
                    text.into_bytes(),
                    args.ignore_case,
                )?));
            }
            SearchInput::Regex(text) => {
                return Ok(Self::Regex(
                    RegexBuilder::new(&text)
                        .unicode(false)
                        .case_insensitive(args.ignore_case)
                        .build()?,
                ));
            }
            SearchInput::Structural(text) => {
                return Ok(Self::Bsed(Box::new(host.pattern(language::inline(text)?)?)));
            }
            SearchInput::Default(text) => text,
        };
        let shorthand = language::hex_shorthand(&expression);
        if shorthand && !expression.contains('?') {
            return Ok(Self::Fixed(Fixed::literal(
                language::bytes_arg(&expression, false)?,
                false,
            )?));
        }
        let source = if shorthand {
            language::pattern_arg(&expression)?
        } else {
            expression
        };
        let compiled = host.pattern(language::inline(source)?)?;
        if shorthand
            && let bsed_lang::syntax::Atom::Bytes(atoms) = &compiled.ast().alternatives[0][0].atom
        {
            return Ok(Self::Fixed(Fixed::masked(atoms)));
        }
        Ok(Self::Bsed(Box::new(compiled)))
    }
}

enum Details<'a> {
    Bytes,
    Regex(&'a Regex, Captures<'a>),
    Native(Candidate, u64),
}

pub(super) struct Hit<'a> {
    pub span: Range<usize>,
    details: Details<'a>,
}

impl Hit<'_> {
    pub fn selected(&self, selector: Option<&str>) -> Option<Range<usize>> {
        let name = match selector {
            None | Some("0") => return Some(self.span.clone()),
            Some(name) => name,
        };
        match &self.details {
            Details::Bytes => None,
            Details::Regex(_, caps) => name
                .parse::<usize>()
                .ok()
                .map_or_else(|| caps.name(name), |i| caps.get(i))
                .map(|m| m.range()),
            Details::Native(candidate, _) => {
                let mut fields = candidate.captures();
                let mut result: Option<&Capture> = None;
                for part in name.split('.') {
                    let capture = fields.get(part)?;
                    result = Some(capture);
                    fields = capture.fields();
                }
                let range = result?.range();
                Some(range.start() as usize..range.end() as usize)
            }
        }
    }

    pub fn captures(&self, origin: u64) -> Value {
        match &self.details {
            Details::Bytes => json!({}),
            Details::Native(candidate, base) => super::capture_values(candidate.captures(), *base),
            Details::Regex(regex, caps) => Value::Object(regex.capture_names().flatten().filter_map(|name| {
                let m = caps.name(name)?;
                Some((name.into(), json!({"offset": origin + m.start() as u64, "length": m.len(), "hex": hex::encode(m.as_bytes())})))
            }).collect()),
        }
    }
}

type Hits<'a> = Box<dyn Iterator<Item = Result<Hit<'a>>> + 'a>;

/// Each matcher supplies an ordered cursor. Keep exactly one pending hit per
/// cursor, so a dense match in a large binary never becomes a list to sort.
fn merge<'a>(
    mut sources: Vec<Hits<'a>>,
    mut emit: impl FnMut(usize, Hit<'a>) -> Result<bool>,
) -> Result<()> {
    if sources.len() == 1 {
        for hit in sources.pop().unwrap() {
            if !emit(0, hit?)? {
                break;
            }
        }
        return Ok(());
    }
    let mut heap = BinaryHeap::new();
    let mut pending = Vec::with_capacity(sources.len());
    for (id, source) in sources.iter_mut().enumerate() {
        let item = source.next().transpose()?;
        if let Some(hit) = &item {
            heap.push(Reverse((hit.span.start, id)));
        }
        pending.push(item);
    }
    while let Some(Reverse((_, id))) = heap.pop() {
        let hit = pending[id].take().expect("queued search cursor has a hit");
        if !emit(id, hit)? {
            break;
        }
        if let Some(next) = sources[id].next().transpose()? {
            heap.push(Reverse((next.span.start, id)));
            pending[id] = Some(next);
        }
    }
    Ok(())
}

fn fixed_hits<'a>(needle: &'a Fixed, data: &'a [u8], start: usize, last: usize) -> Hits<'a> {
    let end = data.len().min(last.saturating_add(needle.width));
    let mut next = start;
    Box::new(std::iter::from_fn(move || {
        let offset = next + needle.find(data.get(next..end)?)?;
        next = offset + 1;
        Some(Ok(Hit {
            span: offset..offset + needle.width,
            details: Details::Bytes,
        }))
    }))
}

fn native_hits<'a>(host: &'a Host, request: MatchRequest, size: u32, base: u64) -> Hits<'a> {
    let mut candidates = Vec::<Candidate>::new().into_iter();
    let mut boundary = None;
    let mut finished = false;
    let mut ordinal = 0;
    Box::new(std::iter::from_fn(move || {
        loop {
            if let Some(candidate) = candidates.next() {
                let r = candidate.range();
                return Some(Ok(Hit {
                    span: r.start() as usize..r.end() as usize,
                    details: Details::Native(candidate, base),
                }));
            }
            if finished {
                return None;
            }
            match host
                .engine
                .match_page(&request, boundary, u64::MAX, size, ordinal)
            {
                Ok(next) => {
                    ordinal += next.candidates().len() as u64;
                    boundary = next.next_boundary();
                    finished = boundary.is_none();
                    candidates = next.into_candidates().into_iter();
                }
                Err(error) => return Some(Err(error.into())),
            }
        }
    }))
}

pub(super) fn scan(
    host: &Host,
    matchers: &[Matcher],
    path: &Path,
    report: &mut Report<'_>,
) -> Result<()> {
    if report.limit() == 0 {
        return Ok(());
    }
    let args = report.args;
    let (effective_offset, effective_length, section_arch) = if let Some(sec_name) = &args.section {
        let sec = crate::container::resolve_section_for_arch(
            path,
            sec_name,
            args.language.arch.as_deref(),
        )?;
        (sec.offset, Some(sec.size), sec.arch)
    } else {
        (args.offset, args.length, None)
    };
    if args.disasm {
        report.disasm_arch = args
            .language
            .arch
            .clone()
            .or_else(|| section_arch.map(str::to_owned))
            .or_else(|| {
                matchers.iter().find_map(|m| match m {
                    Matcher::Assembly(p) => match p.as_ref() {
                        Programs::One(pat) => pat.schema().assembly_arch().map(str::to_owned),
                        Programs::Ambiguous(_) => None,
                    },
                    _ => None,
                })
            });
    }
    if matchers.iter().all(|m| matches!(m, Matcher::Fixed(_))) {
        if args.disasm && report.disasm_arch.is_none() {
            let hints = header::probe_file_hints(path, Some(effective_offset), effective_length);
            if hints.len() == 1 {
                report.disasm_arch = Some(hints[0].clone());
            }
        }
        let needles = matchers
            .iter()
            .filter_map(|m| match m {
                Matcher::Fixed(f) => Some(f),
                _ => None,
            })
            .collect::<Vec<_>>();
        return stream_fixed(
            &mut files::reader(path, effective_offset, effective_length)?,
            effective_offset,
            &needles,
            report,
        );
    }
    let base = args
        .code_start
        .map_or(effective_offset, |at| at.min(effective_offset));
    let requested_end =
        effective_length.map_or(u64::MAX, |len| effective_offset.saturating_add(len));
    let mut input = WindowInput::open(path, base..requested_end)?;
    let size = input.length();
    if size.is_some_and(|n| effective_offset > n) {
        return Ok(());
    }
    let ambiguous = || {
        matchers.iter().filter_map(|m| match m {
            Matcher::Assembly(p) if matches!(p.as_ref(), Programs::Ambiguous(_)) => {
                Some(p.as_ref())
            }
            _ => None,
        })
    };
    let need_probe = ambiguous().next().is_some() || (args.disasm && report.disasm_arch.is_none());
    let hints = if need_probe {
        let need_width = ambiguous().any(|p| p.needs_wasm_width(args.code_start.is_some()));
        header::probe(&mut input, size, need_width)?
    } else {
        header::Hints::Unknown
    };
    // Reject an incompatible header before waiting for a long or open-ended window.
    // On streams a universal slice depends on the actual (possibly EOF-clamped) range.
    let resolved_names = if size.is_some() || effective_offset == 0 {
        let names = hints.names(effective_offset..requested_end.min(size.unwrap_or(u64::MAX)));
        for p in ambiguous() {
            p.select(&names)?;
        }
        Some(names)
    } else {
        None
    };
    if args.disasm && report.disasm_arch.is_none() {
        let names_for_disasm = resolved_names.as_deref().unwrap_or(&[]);
        report.disasm_arch = matchers
            .iter()
            .find_map(|m| match m {
                Matcher::Assembly(p) => p
                    .select(names_for_disasm)
                    .ok()
                    .and_then(|pat| pat.schema().assembly_arch())
                    .map(str::to_owned),
                _ => None,
            })
            .or_else(|| (names_for_disasm.len() == 1).then(|| names_for_disasm[0].clone()));
    }
    const STREAM_THRESHOLD: u64 = 16 * 1024 * 1024;
    if args.code_start.is_none()
        && let Some(total_size) = size
        && let Some(names) = resolved_names.as_deref()
        && let range_end = requested_end.min(total_size)
        && range_end.saturating_sub(effective_offset) > STREAM_THRESHOLD
        && let Some(max_width) = bounded_matchers_max_width(matchers, names)?
    {
        return stream_bounded_native(
            host,
            matchers,
            names,
            path,
            effective_offset..range_end,
            max_width,
            report,
        );
    }
    let Some(mut bytes) = input.read_window(requested_end)? else {
        return Ok(());
    };
    let start = effective_offset - base;
    if start > bytes.len() as u64 {
        return Ok(());
    }
    let (_, end) = files::checked_range(bytes.len() as u64, Some(start), effective_length)?;
    let native = matchers.iter().any(Matcher::is_native);
    let region = if native {
        let input = host.engine.snapshot(std::mem::take(&mut bytes))?;
        Some(host.engine.file_region(&input, start, end, base)?)
    } else {
        None
    };
    let snapshot = region
        .as_ref()
        .map_or(bytes.as_slice(), |r| r.snapshot().bytes());
    let data = &snapshot[start as usize..end as usize];
    let lower = matchers
        .iter()
        .any(|m| matches!(m, Matcher::Fixed(f) if f.fold))
        .then(|| data.to_ascii_lowercase());
    let mut sources: Vec<Hits<'_>> = Vec::with_capacity(matchers.len());
    let names = resolved_names.unwrap_or_else(|| hints.names(effective_offset..base + end));
    if args.disasm && report.disasm_arch.is_none() {
        report.disasm_arch = matchers
            .iter()
            .find_map(|m| match m {
                Matcher::Assembly(p) => p
                    .select(&names)
                    .ok()
                    .and_then(|pat| pat.schema().assembly_arch())
                    .map(str::to_owned),
                _ => None,
            })
            .or_else(|| (names.len() == 1).then(|| names[0].clone()));
    }
    for matcher in matchers {
        sources.push(match matcher {
            Matcher::Fixed(f) => fixed_hits(
                f,
                if f.fold {
                    lower.as_deref().unwrap()
                } else {
                    data
                },
                0,
                data.len(),
            ),
            Matcher::Regex(re) => Box::new(re.captures_iter(data).map(|caps| {
                Ok(Hit {
                    span: caps.get(0).unwrap().range(),
                    details: Details::Regex(re, caps),
                })
            })),
            Matcher::Assembly(_) | Matcher::Bsed(_) => {
                let mut selected_region = region.as_ref().unwrap().clone();
                let pattern = match matcher {
                    Matcher::Assembly(programs) => {
                        let pattern = programs.select(&names)?;
                        if let Some(anchor) = args.code_start {
                            selected_region = selected_region.with_instruction_boundaries(
                                pattern
                                    .schema()
                                    .assembly_arch()
                                    .context("missing assembly architecture")?,
                                anchor - base,
                            )?;
                        }
                        pattern
                    }
                    Matcher::Bsed(pattern) => pattern.as_ref(),
                    _ => unreachable!(),
                };
                let req = MatchRequest::new(
                    pattern.clone(),
                    selected_region,
                    host.engine.cardinality(0, None)?,
                    host.bindings.pattern_values()?,
                )?;
                native_hits(host, req, report.limit().min(256) as u32, base)
            }
        });
    }
    merge(sources, |id, hit| {
        report
            .hit(id, effective_offset, data, hit)
            .context(OutputError)
    })
}

/// Only finish start positions for which the longest needle and its trailing
/// context are available. At EOF shorter needles can consume the remaining tail.
fn stream_fixed(
    input: &mut dyn Read,
    start_offset: u64,
    needles: &[&Fixed],
    report: &mut Report<'_>,
) -> Result<()> {
    let (before, after) = report.context();
    let max_width = needles.iter().map(|n| n.width).max().unwrap();
    let min_width = needles.iter().map(|n| n.width).min().unwrap();
    let folded = needles.iter().any(|n| n.fold);
    let mut block = [0u8; 64 * 1024];
    let mut window = Vec::new();
    let mut origin = start_offset;
    let mut next = 0usize;
    loop {
        let n = input.read(&mut block)?;
        window.extend_from_slice(&block[..n]);
        let reserve = if n == 0 {
            min_width
        } else {
            max_width.saturating_add(after)
        };
        if let Some(last) = window.len().checked_sub(reserve)
            && next <= last
        {
            let end = window.len().min(last.saturating_add(max_width));
            let candidates = &window[next..end];
            let lower = folded.then(|| candidates.to_ascii_lowercase());
            let sources = needles
                .iter()
                .map(|f| {
                    let data = if f.fold {
                        lower.as_deref().unwrap()
                    } else {
                        candidates
                    };
                    fixed_hits(f, data, 0, last - next)
                })
                .collect();
            merge(sources, |id, mut hit| {
                hit.span = next + hit.span.start..next + hit.span.end;
                report.hit(id, origin, &window, hit).context(OutputError)
            })?;
            if report.count == report.limit() {
                break;
            }
            next = last + 1;
            let discard = next.saturating_sub(before);
            // Compact in batches so large context windows do not move for every read.
            if discard >= window.len() - discard {
                window.drain(..discard);
                origin += discard as u64;
                next -= discard;
            }
        }
        if n == 0 {
            break;
        }
    }
    Ok(())
}

/// Statically compute a safe upper bound on byte width for patterns that do not
/// depend on file-start/end anchors or unaligned region offsets, enabling
/// bounded-memory chunked streaming over multi-gigabyte regular files.
fn bounded_pattern_max_width(pattern: &bsed_lang::syntax::Pattern) -> Option<usize> {
    use bsed_lang::syntax::{Atom, Repetition, StringEncoding};

    let mut max_alt = 0usize;
    for seq in &pattern.alternatives {
        let mut seq_max = 0usize;
        for term in seq {
            let atom_max = match &term.atom {
                Atom::Bytes(b) => b.len(),
                Atom::Fragment(f) => f.len(),
                Atom::Wildcard | Atom::Class(_) => 1,
                Atom::Scalar(s) | Atom::Computed { kind: s, .. } => s.width(),
                Atom::EncodedString { value, encoding } => match encoding {
                    StringEncoding::Ascii | StringEncoding::Utf8 => value.len(),
                    StringEncoding::AsciiZ | StringEncoding::Utf8Z => value.len() + 1,
                    StringEncoding::Utf16Le | StringEncoding::Utf16Be => {
                        value.encode_utf16().count() * 2
                    }
                },
                Atom::Assembly { .. } => 64,
                Atom::Group(inner) => bounded_pattern_max_width(inner)?,
                Atom::AnchorStart
                | Atom::AnchorEnd
                | Atom::Align(_)
                | Atom::Assertion { .. }
                | Atom::Named(_) => return None,
            };
            let rep_max = match &term.repetition {
                Repetition::Once => atom_max,
                Repetition::Fixed(n) => atom_max.checked_mul(*n as usize)?,
                Repetition::Range { maximum, .. } => atom_max.checked_mul(*maximum as usize)?,
                Repetition::Expression(_) | Repetition::CaptureValue(_) => return None,
            };
            seq_max = seq_max.checked_add(rep_max)?;
        }
        max_alt = max_alt.max(seq_max);
    }
    (max_alt > 0 && max_alt <= 4096).then_some(max_alt)
}

fn bounded_matchers_max_width(matchers: &[Matcher], names: &[String]) -> Result<Option<usize>> {
    let mut max_w = 0usize;
    for matcher in matchers {
        let w = match matcher {
            Matcher::Fixed(f) => f.width,
            Matcher::Regex(_) => return Ok(None),
            Matcher::Bsed(p) => {
                let Some(w) = bounded_pattern_max_width(p.ast()) else {
                    return Ok(None);
                };
                w
            }
            Matcher::Assembly(progs) => {
                let p = progs.select(names)?;
                let Some(w) = bounded_pattern_max_width(p.ast()) else {
                    return Ok(None);
                };
                w
            }
        };
        max_w = max_w.max(w);
    }
    Ok((max_w > 0 && max_w <= 4096).then_some(max_w))
}

fn stream_bounded_native(
    host: &Host,
    matchers: &[Matcher],
    names: &[String],
    path: &Path,
    range: Range<u64>,
    max_width: usize,
    report: &mut Report<'_>,
) -> Result<()> {
    const CHUNK_LEN: u64 = 8 * 1024 * 1024;
    let (before_ctx, after_ctx) = report.context();
    let (file, origin, _) = files::open_input(path)?;
    let mut pos = range.start;
    while pos < range.end {
        let chunk_end = pos.saturating_add(CHUNK_LEN).min(range.end);
        let read_start = pos.saturating_sub(before_ctx as u64).max(range.start);
        let read_end = chunk_end
            .saturating_add(max_width.saturating_add(after_ctx) as u64)
            .min(range.end);
        let read_len = usize::try_from(read_end - read_start)?;
        let mut buf = vec![0u8; read_len];
        crate::platform::io::read_exact_at(&file, origin + read_start, &mut buf)?;

        let active_start = (pos - read_start) as usize;
        let active_end = (chunk_end - read_start) as usize;
        let snap = host.engine.snapshot(buf)?;
        let region = host
            .engine
            .file_region(&snap, 0, read_len as u64, read_start)?;
        let data = region.snapshot().bytes();
        let lower = matchers
            .iter()
            .any(|m| matches!(m, Matcher::Fixed(f) if f.fold))
            .then(|| data.to_ascii_lowercase());
        let mut sources: Vec<Hits<'_>> = Vec::with_capacity(matchers.len());
        for matcher in matchers {
            sources.push(match matcher {
                Matcher::Fixed(f) => fixed_hits(
                    f,
                    if f.fold {
                        lower.as_deref().unwrap()
                    } else {
                        data
                    },
                    active_start,
                    active_end,
                ),
                Matcher::Assembly(_) | Matcher::Bsed(_) => {
                    let pattern = match matcher {
                        Matcher::Assembly(programs) => programs.select(names)?,
                        Matcher::Bsed(pattern) => pattern.as_ref(),
                        _ => unreachable!(),
                    };
                    let req = MatchRequest::new(
                        pattern.clone(),
                        region.clone(),
                        host.engine.cardinality(0, None)?,
                        host.bindings.pattern_values()?,
                    )?;
                    native_hits(host, req, report.limit().min(256) as u32, read_start)
                }
                Matcher::Regex(_) => unreachable!(),
            });
        }
        merge(sources, |id, hit| {
            if hit.span.start < active_start {
                return Ok(true);
            }
            if hit.span.start >= active_end {
                return Ok(false);
            }
            report.hit(id, read_start, data, hit).context(OutputError)
        })?;
        if report.count == report.limit() {
            break;
        }
        pos = chunk_end;
    }
    Ok(())
}
