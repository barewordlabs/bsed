use std::{cmp::Reverse, collections::BinaryHeap, io::Read, ops::Range, path::Path};

use anyhow::{Context, Result};
use bsed_lang::{Candidate, Capture, CompiledPattern, MatchRequest, MatchVisit};
use regex::bytes::{Captures, Regex, RegexBuilder};
use serde_json::{Value, json};
use std::io::Write;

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
        host: &mut Option<Host>,
        args: &Search,
        hints: &[String],
        source: SearchInput,
    ) -> Result<Self> {
        fn get_host<'a>(host: &'a mut Option<Host>, args: &Search) -> Result<&'a Host> {
            if host.is_none() {
                *host = Some(Host::new(&args.language)?);
            }
            Ok(host.as_ref().unwrap())
        }
        let source = match source {
            SearchInput::Default(s) if args.regex => SearchInput::Regex(s),
            SearchInput::Default(s) if args.fixed_strings => SearchInput::Literal(s),
            SearchInput::Default(s) if args.bsed => SearchInput::Structural(s),
            source => source,
        };
        let expression = match source {
            SearchInput::Default(text) if args.asm => {
                return Ok(Self::Assembly(Box::new(
                    get_host(host, args)?.assembly_pattern_with_hints(
                        language::inline(text)?,
                        args.code_start.is_some(),
                        hints,
                    )?,
                )));
            }
            SearchInput::File(path) if args.asm => {
                return Ok(Self::Assembly(Box::new(
                    get_host(host, args)?.assembly_pattern_with_hints(
                        language::source_file(&path)?,
                        args.code_start.is_some(),
                        hints,
                    )?,
                )));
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
                    get_host(host, args)?.pattern(language::source_file(&path)?)?,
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
                return Ok(Self::Bsed(Box::new(
                    get_host(host, args)?.pattern(language::inline(text)?)?,
                )));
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
        let compiled = get_host(host, args)?.pattern(language::inline(source)?)?;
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
    Visit(&'a MatchVisit<'a>, u64),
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
            Details::Visit(visit, _) => visit.capture_range(name),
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

    pub fn write_captures_json(
        &self,
        origin: u64,
        asm_text_buf: &mut String,
        out: &mut dyn Write,
    ) -> std::io::Result<()> {
        match &self.details {
            Details::Bytes => out.write_all(b"{}"),
            Details::Visit(visit, base) => {
                if visit.has_nested_captures() {
                    let materialized = visit.materialize_captures().unwrap_or_default();
                    return write!(out, "{}", super::capture_values(&materialized, *base));
                }
                out.write_all(b"{")?;
                let mut first = true;
                let mut write_err: Option<std::io::Error> = None;
                visit.for_each_capture(|cap| {
                    if write_err.is_some() {
                        return;
                    }
                    let res = (|| -> std::io::Result<()> {
                        if !first {
                            out.write_all(b",")?;
                        }
                        first = false;
                        super::write_json_str(out, cap.name())?;
                        out.write_all(b":{")?;
                        let mut need_comma = false;
                        if cap.write_assembly_text(asm_text_buf) {
                            out.write_all(b"\"assembly_text\":")?;
                            super::write_json_str(out, asm_text_buf)?;
                            need_comma = true;
                        }
                        if let Some(kind) = cap.assembly_type() {
                            if need_comma {
                                out.write_all(b",")?;
                            }
                            out.write_all(b"\"assembly_type\":")?;
                            super::write_json_str(out, kind)?;
                            need_comma = true;
                        }
                        if let Some(count) = cap.count() {
                            if need_comma {
                                out.write_all(b",")?;
                            }
                            write!(out, "\"count\":{count}")?;
                            need_comma = true;
                        }
                        if need_comma {
                            out.write_all(b",")?;
                        }
                        out.write_all(b"\"hex\":\"")?;
                        super::write_hex(out, cap.bytes())?;
                        out.write_all(b"\"")?;
                        write!(
                            out,
                            ",\"length\":{},\"offset\":{}",
                            cap.bytes().len(),
                            base + cap.range().start as u64
                        )?;
                        if let Some(target) = cap.signed_file_target() {
                            if let Ok(v) = i64::try_from(target) {
                                write!(out, ",\"target\":{v}")?;
                            } else if let Ok(v) = u64::try_from(target) {
                                write!(out, ",\"target\":{v}")?;
                            } else {
                                write!(out, ",\"target\":\"{target}\"")?;
                            }
                        }
                        if let Some(number) = cap.value() {
                            write!(out, ",\"value\":\"{number}\"")?;
                        }
                        out.write_all(b"}")
                    })();
                    if let Err(err) = res {
                        write_err = Some(err);
                    }
                });
                if let Some(err) = write_err {
                    return Err(err);
                }
                out.write_all(b"}")
            }
            Details::Native(candidate, base) => {
                write!(
                    out,
                    "{}",
                    super::capture_values(candidate.captures(), *base)
                )
            }
            Details::Regex(regex, caps) => {
                let obj = Value::Object(
                    regex
                        .capture_names()
                        .flatten()
                        .filter_map(|name| {
                            let m = caps.name(name)?;
                            Some((
                                name.into(),
                                json!({
                                    "offset": origin + m.start() as u64,
                                    "length": m.len(),
                                    "hex": hex::encode(m.as_bytes()),
                                }),
                            ))
                        })
                        .collect(),
                );
                write!(out, "{obj}")
            }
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
    host: Option<&Host>,
    matchers: &[Matcher],
    path: &Path,
    report: &mut Report<'_>,
) -> Result<()> {
    if report.limit() == 0 {
        return Ok(());
    }
    let args = report.args;
    let (effective_offset, effective_length, section_arch, prepared) =
        if let Some(sec_name) = &args.section {
            let prepared = files::prepare_seekable(path)?;
            let sec = crate::container::resolve_section_input(
                &prepared,
                path,
                sec_name,
                args.language.arch.as_deref(),
            )?;
            let (abs_offset, eff_len, eff_vma) =
                crate::container::apply_section_range(&sec, args.offset, args.length)?;
            report.vma_delta = eff_vma.wrapping_sub(abs_offset);
            report.has_vma_delta = true;
            (abs_offset, Some(eff_len), sec.arch, Some(prepared))
        } else if let Some(sym_name) = &args.symbol {
            let prepared = files::prepare_seekable(path)?;
            let sym = crate::container::resolve_symbol_input(
                &prepared,
                path,
                sym_name,
                args.language.arch.as_deref(),
            )?;
            let eff_len = match (args.length, sym.size) {
                (Some(req), Some(sz)) => Some(req.min(sz)),
                (Some(req), None) => Some(req),
                (None, Some(sz)) => Some(sz),
                (None, None) => None,
            };
            report.vma_delta = sym.vma.wrapping_sub(sym.file_offset);
            report.has_vma_delta = true;
            (sym.file_offset, eff_len, sym.arch, Some(prepared))
        } else {
            (args.offset, args.length, None, None)
        };
    let need_vma = args.disasm || args.vma;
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
        let needles = matchers
            .iter()
            .filter_map(|m| match m {
                Matcher::Fixed(f) => Some(f),
                _ => None,
            })
            .collect::<Vec<_>>();
        let requested_end =
            effective_length.map_or(u64::MAX, |len| effective_offset.saturating_add(len));
        if need_vma {
            if let Some(prepared) = &prepared {
                if !report.has_vma_delta && report.vma_map.is_none() {
                    report.vma_map = crate::container::load_vma_map_input(prepared);
                }
                if args.disasm
                    && report.disasm_arch.is_none()
                    && let Ok(mut rr) = prepared.region_reader()
                {
                    let range = effective_offset.min(prepared.len)..requested_end.min(prepared.len);
                    if let Ok(hints) = header::probe_range(&mut rr, prepared.len, &range) {
                        let names = hints.names(range);
                        if names.len() == 1 {
                            report.disasm_arch = Some(names[0].clone());
                        }
                    }
                }
                let mut reader = prepared.reader(effective_offset, effective_length)?;
                return stream_fixed(&mut reader, effective_offset, &needles, report);
            }
            if files::stdin_path(path) {
                let mut input = WindowInput::open(path, effective_offset..requested_end)?;
                if let Some(view) = input.try_prepared_view() {
                    if !report.has_vma_delta && report.vma_map.is_none() {
                        report.vma_map = crate::container::load_vma_map_input(&view);
                    }
                    if args.disasm
                        && report.disasm_arch.is_none()
                        && let Ok(mut rr) = view.region_reader()
                    {
                        let range = effective_offset.min(view.len)..requested_end.min(view.len);
                        if let Ok(hints) = header::probe_range(&mut rr, view.len, &range) {
                            let names = hints.names(range);
                            if names.len() == 1 {
                                report.disasm_arch = Some(names[0].clone());
                            }
                        }
                    }
                } else {
                    let (prefix, complete) =
                        input.peek_pipe_prefix(crate::input::PIPE_HEADER_PREFIX_BYTES)?;
                    if !report.has_vma_delta && report.vma_map.is_none() {
                        report.vma_map = crate::container::load_vma_map_prefix(prefix, complete);
                    }
                    if args.disasm && report.disasm_arch.is_none() {
                        let size = complete.then_some(prefix.len() as u64);
                        let mut cursor = std::io::Cursor::new(prefix);
                        if let Ok(hints) = header::probe(&mut cursor, size, true) {
                            let end = requested_end.min(size.unwrap_or(u64::MAX));
                            let names = hints.names(effective_offset..end);
                            if names.len() == 1 {
                                report.disasm_arch = Some(names[0].clone());
                            }
                        }
                    }
                }
                if let Some(map) = report.vma_map.as_mut()
                    && map.has_pending_slices()
                {
                    input.advance_to_window_observing(|off, chunk| {
                        map.ingest_stream_bytes(off, chunk);
                    })?;
                }
                let mut reader = input.into_window_reader(requested_end)?;
                return stream_fixed(&mut reader, effective_offset, &needles, report);
            }
            if !report.has_vma_delta && report.vma_map.is_none() {
                report.vma_map = crate::container::load_vma_map_file(path);
            }
            if args.disasm && report.disasm_arch.is_none() {
                let hints =
                    header::probe_file_hints(path, Some(effective_offset), effective_length);
                if hints.len() == 1 {
                    report.disasm_arch = Some(hints[0].clone());
                }
            }
        }
        let mut reader = if let Some(prepared) = &prepared {
            prepared.reader(effective_offset, effective_length)?
        } else {
            files::reader(path, effective_offset, effective_length)?
        };
        return stream_fixed(&mut reader, effective_offset, &needles, report);
    }
    let base = args
        .code_start
        .map_or(effective_offset, |at| at.min(effective_offset));
    let requested_end =
        effective_length.map_or(u64::MAX, |len| effective_offset.saturating_add(len));
    let mut input = if let Some(prepared) = &prepared {
        prepared.window_input(base..requested_end)?
    } else {
        WindowInput::open(path, base..requested_end)?
    };
    if need_vma && !report.has_vma_delta && report.vma_map.is_none() {
        if let Some(view) = input.try_prepared_view() {
            report.vma_map = crate::container::load_vma_map_input(&view);
        } else if input.length().is_none() {
            let (prefix, complete) =
                input.peek_pipe_prefix(crate::input::PIPE_HEADER_PREFIX_BYTES)?;
            report.vma_map = crate::container::load_vma_map_prefix(prefix, complete);
        }
    }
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
    const STREAM_THRESHOLD: u64 = 2 * 1024 * 1024;
    if args.code_start.is_none()
        && let Some(total_size) = size
        && let Some(names) = resolved_names.as_deref()
        && let range_end = requested_end.min(total_size)
        && range_end.saturating_sub(effective_offset) >= STREAM_THRESHOLD
        && let Some(max_width) = bounded_matchers_max_width(matchers, names)?
    {
        return stream_bounded_native(
            host.context("missing language host for native matcher")?,
            matchers,
            names,
            path,
            prepared.as_ref(),
            effective_offset..range_end,
            max_width,
            report,
        );
    }
    if let Some(map) = report.vma_map.as_mut()
        && map.has_pending_slices()
    {
        input.advance_to_window_observing(|off, chunk| {
            map.ingest_stream_bytes(off, chunk);
        })?;
    }
    let Some(mut bytes) = input.read_window(requested_end)? else {
        return Ok(());
    };
    if let Some(map) = report.vma_map.as_mut()
        && map.has_pending_slices()
    {
        map.ingest_stream_bytes(base, &bytes);
    }
    let start = effective_offset - base;
    if start > bytes.len() as u64 {
        return Ok(());
    }
    let (_, end) = files::checked_range(bytes.len() as u64, Some(start), effective_length)?;
    let native = matchers.iter().any(Matcher::is_native);
    let region = if native {
        let host = host.context("missing language host for native matcher")?;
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
    if let [matcher] = matchers
        && matcher.is_native()
    {
        let host = host.context("missing language host for native matcher")?;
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
        let mut output_err: Option<anyhow::Error> = None;
        if !args.captures && !args.json && args.select.is_none() {
            host.engine.visit_match_spans(&req, |span| {
                let hit = Hit {
                    span,
                    details: Details::Bytes,
                };
                match report
                    .hit(0, effective_offset, data, hit)
                    .context(OutputError)
                {
                    Ok(keep_going) => Ok(keep_going),
                    Err(err) => {
                        output_err = Some(err);
                        Ok(false)
                    }
                }
            })?;
        } else {
            host.engine.visit_matches(&req, |visit| {
                let hit = Hit {
                    span: visit.range(),
                    details: Details::Visit(&visit, base),
                };
                match report
                    .hit(0, effective_offset, data, hit)
                    .context(OutputError)
                {
                    Ok(keep_going) => Ok(keep_going),
                    Err(err) => {
                        output_err = Some(err);
                        Ok(false)
                    }
                }
            })?;
        }
        if let Some(err) = output_err {
            return Err(err);
        }
        return Ok(());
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
                let host = host.context("missing language host for native matcher")?;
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
                native_hits(host, req, report.limit().min(4096) as u32, base)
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
    let mut stream_pos = start_offset;
    let mut next = 0usize;
    loop {
        let n = input.read(&mut block)?;
        if n > 0 {
            if let Some(map) = report.vma_map.as_mut()
                && map.has_pending_slices()
            {
                map.ingest_stream_bytes(stream_pos, &block[..n]);
            }
            stream_pos = stream_pos.saturating_add(n as u64);
        }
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
            if let [only] = needles {
                let data = if only.fold {
                    lower.as_deref().unwrap()
                } else {
                    candidates
                };
                let limit_end = data.len().min((last - next).saturating_add(only.width));
                let mut pos = 0usize;
                while let Some(rel) = data.get(pos..limit_end).and_then(|s| only.find(s)) {
                    let offset = pos + rel;
                    pos = offset + 1;
                    let hit = Hit {
                        span: next + offset..next + offset + only.width,
                        details: Details::Bytes,
                    };
                    if !report.hit(0, origin, &window, hit).context(OutputError)? {
                        break;
                    }
                }
            } else {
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
            }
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
                Atom::Assembly { architecture, .. } => {
                    if matches!(architecture.as_str(), "wasm32" | "wasm64") {
                        return None;
                    }
                    64
                }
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
    prepared: Option<&files::PreparedInput>,
    range: Range<u64>,
    max_width: usize,
    report: &mut Report<'_>,
) -> Result<()> {
    const CHUNK_LEN: u64 = 2 * 1024 * 1024;
    let (before_ctx, after_ctx) = report.context();
    let (file, origin) = if let Some(prepared) = prepared {
        (prepared.file.try_clone()?, prepared.origin)
    } else {
        let (f, o, _) = files::open_input(path)?;
        (f, o)
    };
    let budgets: Vec<bsed_lang::ScanBudget> = (0..matchers.len())
        .map(|_| bsed_lang::ScanBudget::new())
        .collect();
    let mut reusable_buf: Vec<u8> = Vec::new();
    let mut pos = range.start;
    while pos < range.end {
        let chunk_end = pos.saturating_add(CHUNK_LEN).min(range.end);
        let read_start = pos.saturating_sub(before_ctx as u64).max(range.start);
        let read_end = chunk_end
            .saturating_add(max_width.saturating_add(after_ctx) as u64)
            .min(range.end);
        let read_len = usize::try_from(read_end - read_start)?;
        reusable_buf.resize(read_len, 0);
        crate::platform::io::read_exact_at(&file, origin + read_start, &mut reusable_buf)?;

        let active_start = (pos - read_start) as usize;
        let active_end = (chunk_end - read_start) as usize;
        let snap = host.engine.snapshot(std::mem::take(&mut reusable_buf))?;
        {
            let region = host
                .engine
                .file_region(&snap, 0, read_len as u64, read_start)?
                .with_region_origin(range.start)?;
            let data = region.snapshot().bytes();
            if let [matcher] = matchers
                && matcher.is_native()
            {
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
                )?
                .with_budget(budgets[0].clone());
                let mut output_err: Option<anyhow::Error> = None;
                if !report.args.captures && !report.args.json && report.args.select.is_none() {
                    host.engine.visit_match_spans(&req, |span| {
                        if span.start < active_start {
                            return Ok(true);
                        }
                        if span.start >= active_end {
                            return Ok(false);
                        }
                        let hit = Hit {
                            span,
                            details: Details::Bytes,
                        };
                        match report.hit(0, read_start, data, hit).context(OutputError) {
                            Ok(keep_going) => Ok(keep_going),
                            Err(err) => {
                                output_err = Some(err);
                                Ok(false)
                            }
                        }
                    })?;
                } else {
                    host.engine.visit_matches(&req, |visit| {
                        let span = visit.range();
                        if span.start < active_start {
                            return Ok(true);
                        }
                        if span.start >= active_end {
                            return Ok(false);
                        }
                        let hit = Hit {
                            span,
                            details: Details::Visit(&visit, read_start),
                        };
                        match report.hit(0, read_start, data, hit).context(OutputError) {
                            Ok(keep_going) => Ok(keep_going),
                            Err(err) => {
                                output_err = Some(err);
                                Ok(false)
                            }
                        }
                    })?;
                }
                if let Some(err) = output_err {
                    return Err(err);
                }
            } else {
                let lower = matchers
                    .iter()
                    .any(|m| matches!(m, Matcher::Fixed(f) if f.fold))
                    .then(|| data.to_ascii_lowercase());
                let mut sources: Vec<Hits<'_>> = Vec::with_capacity(matchers.len());
                for (idx, matcher) in matchers.iter().enumerate() {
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
                            )?
                            .with_budget(budgets[idx].clone());
                            native_hits(host, req, report.limit().min(4096) as u32, read_start)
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
            }
        }
        reusable_buf = snap.try_into_bytes().unwrap_or_default();
        if report.count == report.limit() {
            break;
        }
        pos = chunk_end;
    }
    Ok(())
}
