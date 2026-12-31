use crate::{
    args::{Search, SearchInput},
    color::{ColorConfig, Palette},
    files,
    language::Host,
};
use anyhow::{Context, Result, ensure};
use bsed_lang::Capture;
use ignore::{WalkBuilder, WalkState, overrides::OverrideBuilder};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

mod fixed;
mod scan;
use scan::{Hit, Matcher};

pub fn run(
    mut args: Search,
    extract: bool,
    color: ColorConfig,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<u8> {
    ensure!(
        !args.null || args.files_with_matches || args.files_without_match,
        "-0 requires a file-list mode"
    );
    ensure!(
        !args.quiet || args.output.is_none(),
        "--quiet does not produce an output file"
    );
    if args.disasm
        && let Some(explicit) = args.language.arch.as_deref()
    {
        crate::asm::validate_arch_arg(explicit)?;
    }
    if extract
        && !(args.json
            || args.hex
            || args.offsets
            || args.count
            || args.quiet
            || args.files_with_matches
            || args.files_without_match
            || args.captures
            || args.disasm)
    {
        args.raw = true;
    }
    if let Some(name) = &args.select {
        ensure!(name.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b == b'_' || b.is_ascii_alphanumeric())),
            "expected a capture name, field path, or regex group number");
    }
    let mut host: Option<Host> = None;
    let mut sources = std::mem::take(&mut args.ordered);
    if sources.is_empty() {
        ensure!(
            !args.operands.is_empty(),
            "missing search pattern (see 'bsed search --help')"
        );
        let expression = args
            .operands
            .remove(0)
            .into_os_string()
            .into_string()
            .map_err(|_| {
                anyhow::anyhow!("the search pattern must be UTF-8; use hex for arbitrary bytes")
            })?;
        sources.push(SearchInput::Default(expression));
    }
    let stdin_sources = sources
        .iter()
        .filter(|s| matches!(s, SearchInput::File(path) if files::stdin_path(path)))
        .count();
    let mut paths = std::mem::take(&mut args.operands);
    if paths.is_empty() {
        paths.push(PathBuf::from(
            if stdin_sources != 0 || io::stdin().is_terminal() {
                "."
            } else {
                "-"
            },
        ));
    }
    ensure!(
        paths.iter().filter(|p| files::stdin_path(p)).count() + stdin_sources <= 1,
        "stdin can be read only once"
    );
    let hints = if args.asm
        && args.language.arch.is_none()
        && !args.language.syntax_only
        && paths.len() == 1
    {
        crate::assembly::header::probe_file_hints(&paths[0], Some(args.offset), args.length)
    } else {
        Vec::new()
    };
    let matchers = sources
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            Matcher::compile(&mut host, &args, &hints, s)
                .with_context(|| format!("pattern {}", i + 1))
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(
        !args.ignore_case
            || matchers.iter().any(|m| match m {
                Matcher::Regex(_) => true,
                Matcher::Fixed(f) => f.fold,
                Matcher::Bsed(_) | Matcher::Assembly(_) => false,
            }),
        "-i requires a literal text or byte regex expression"
    );
    ensure!(
        args.language.is_empty()
            || matchers.iter().any(Matcher::is_native)
            || ((args.disasm || args.section.is_some() || args.symbol.is_some())
                && args.language.arch.is_some()
                && args.language.library.is_none()
                && args.language.stdlib.is_none()
                && args.language.definitions.is_empty()
                && args.language.bindings.is_empty()
                && args.language.enums.is_empty()
                && args.language.target.is_none()),
        "Bsed language options require a structural pattern (use --bsed to select it)"
    );
    let has_dir = paths.iter().any(|p| !files::stdin_path(p) && p.is_dir());
    let has_stdin = paths.iter().any(|p| files::stdin_path(p));
    let direct_files = !has_dir && args.glob.is_empty();
    let use_parallel = has_dir && !has_stdin && args.threads != 1;
    let mut walk = if direct_files {
        None
    } else {
        let glob_root = if paths.len() == 1 && paths[0].is_dir() {
            paths[0].as_path()
        } else {
            Path::new(".")
        };
        let mut globs = OverrideBuilder::new(glob_root);
        for glob in &args.glob {
            globs.add(glob)?;
        }
        let mut walk = WalkBuilder::new(&paths[0]);
        for path in &paths[1..] {
            walk.add(path);
        }
        walk.standard_filters(!args.no_ignore)
            .hidden(!args.hidden)
            .follow_links(args.follow)
            .overrides(globs.build()?)
            .skip_stdout(args.output.as_deref().is_none_or(files::stdin_path));
        if use_parallel {
            walk.threads(args.threads);
        } else {
            walk.sort_by_file_path(Path::cmp);
        }
        Some(walk)
    };
    let palette = color.for_output(args.output.as_deref());
    let err_palette = color.stderr();
    let mut status = 1;
    files::output_if(args.output.as_deref(), out, None, |out, stage| {
        if let (Some(walk), Some(stage)) = (&mut walk, stage) {
            let stage = stage.to_owned();
            let follow = args.follow;
            walk.filter_entry(move |entry| {
                (entry.path().file_name() != stage.file_name() && !follow)
                    || !entry.path().canonicalize().is_ok_and(|path| path == stage)
            });
        }
        let mut found = false;
        let mut failed = false;
        match walk {
            None => {
                for raw_path in &paths {
                    let path = if files::stdin_path(raw_path) {
                        Path::new("-")
                    } else {
                        raw_path.as_path()
                    };
                    let mut report = Report::new(&args, path, matchers.len() > 1, palette, out);
                    match scan::scan(host.as_ref(), &matchers, path, &mut report) {
                        Ok(()) => {
                            found |= report.finish()?;
                        }
                        Err(error) if error.is::<OutputError>() => return Err(error),
                        Err(error) => {
                            let _ =
                                writeln!(err, "{}", format_path_error(err_palette, path, &error));
                            failed = true;
                        }
                    }
                    if args.quiet && found {
                        break;
                    }
                }
            }
            Some(walk) if use_parallel => {
                struct FileOutcome {
                    path: PathBuf,
                    output: Vec<u8>,
                    errors: Vec<String>,
                    found: bool,
                    failed: bool,
                }

                let outcomes: Mutex<Vec<FileOutcome>> = Mutex::new(Vec::new());
                let quiet_hit = AtomicBool::new(false);
                let args_ref = &args;
                let host_ref = host.as_ref();
                let matchers_ref = &matchers;

                walk.build_parallel().run(|| {
                    let outcomes = &outcomes;
                    let quiet_hit = &quiet_hit;
                    Box::new(move |entry| {
                        if args_ref.quiet && quiet_hit.load(Ordering::Relaxed) {
                            return WalkState::Quit;
                        }
                        let entry = match entry {
                            Ok(entry) => entry,
                            Err(error) => {
                                if let Ok(mut guard) = outcomes.lock() {
                                    guard.push(FileOutcome {
                                        path: PathBuf::new(),
                                        output: Vec::new(),
                                        errors: vec![format_walk_error(err_palette, &error)],
                                        found: false,
                                        failed: true,
                                    });
                                }
                                return WalkState::Continue;
                            }
                        };
                        let mut entry_errors = Vec::new();
                        let mut entry_failed = false;
                        if let Some(error) = entry.error() {
                            entry_errors.push(format!(
                                "{}bsed:{} {error}",
                                err_palette.bold_red(),
                                err_palette.reset()
                            ));
                            entry_failed = true;
                        }
                        if !(entry.is_stdin()
                            || entry.file_type().is_some_and(|t| t.is_file())
                            || (entry.depth() == 0
                                && std::fs::metadata(entry.path()).is_ok_and(|m| !m.is_dir())))
                        {
                            if entry_failed && let Ok(mut guard) = outcomes.lock() {
                                guard.push(FileOutcome {
                                    path: entry.path().to_path_buf(),
                                    output: Vec::new(),
                                    errors: entry_errors,
                                    found: false,
                                    failed: true,
                                });
                            }
                            return WalkState::Continue;
                        }
                        let path = entry.path().to_path_buf();
                        let mut buf = Vec::new();
                        let mut report =
                            Report::new(args_ref, &path, matchers_ref.len() > 1, palette, &mut buf);
                        let entry_found =
                            match scan::scan(host_ref, matchers_ref, &path, &mut report) {
                                Ok(()) => match report.finish() {
                                    Ok(hit) => hit,
                                    Err(error) => {
                                        entry_errors.push(format_path_error(
                                            err_palette,
                                            &path,
                                            &error,
                                        ));
                                        entry_failed = true;
                                        false
                                    }
                                },
                                Err(error) => {
                                    entry_errors.push(format_path_error(
                                        err_palette,
                                        &path,
                                        &error,
                                    ));
                                    entry_failed = true;
                                    false
                                }
                            };
                        if let Ok(mut guard) = outcomes.lock() {
                            guard.push(FileOutcome {
                                path,
                                output: buf,
                                errors: entry_errors,
                                found: entry_found,
                                failed: entry_failed,
                            });
                        }
                        if args_ref.quiet && entry_found {
                            quiet_hit.store(true, Ordering::Relaxed);
                            return WalkState::Quit;
                        }
                        WalkState::Continue
                    })
                });

                let mut results = outcomes
                    .into_inner()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                results.sort_by(|a, b| a.path.cmp(&b.path));
                for item in results {
                    for line in item.errors {
                        let _ = writeln!(err, "{line}");
                    }
                    if !item.output.is_empty() {
                        out.write_all(&item.output).context(OutputError)?;
                    }
                    found |= item.found;
                    failed |= item.failed;
                    if args.quiet && found {
                        break;
                    }
                }
            }
            Some(walk) => {
                for entry in walk.build() {
                    let entry = match entry {
                        Ok(entry) => entry,
                        Err(error) => {
                            let _ = writeln!(err, "{}", format_walk_error(err_palette, &error));
                            failed = true;
                            continue;
                        }
                    };
                    if let Some(error) = entry.error() {
                        let _ = writeln!(err, "{}", format_walk_error(err_palette, error));
                        failed = true;
                    }
                    if !(entry.is_stdin()
                        || entry.file_type().is_some_and(|t| t.is_file())
                        || (entry.depth() == 0
                            && std::fs::metadata(entry.path()).is_ok_and(|m| !m.is_dir())))
                    {
                        continue;
                    }
                    let path = if entry.is_stdin() {
                        Path::new("-")
                    } else {
                        entry.path()
                    };
                    let mut report = Report::new(&args, path, matchers.len() > 1, palette, out);
                    match scan::scan(host.as_ref(), &matchers, path, &mut report) {
                        Ok(()) => {
                            found |= report.finish()?;
                        }
                        Err(error) if error.is::<OutputError>() => return Err(error),
                        Err(error) => {
                            let _ =
                                writeln!(err, "{}", format_path_error(err_palette, path, &error));
                            failed = true;
                        }
                    }
                    if args.quiet && found {
                        break;
                    }
                }
            }
        }
        status = if failed {
            2
        } else if found {
            0
        } else {
            1
        };
        Ok(!failed && (found || args.count))
    })?;
    Ok(status)
}

#[derive(Debug)]
struct OutputError;

fn format_walk_error(err_palette: Palette, error: &ignore::Error) -> String {
    let raw = error.to_string();
    let clean = if let Some((head, tail)) = raw.split_once(": IO error for operation on ")
        && let Some(rest) = tail.strip_prefix(head)
    {
        format!("{head}{rest}")
    } else {
        raw
    };
    format!(
        "{}bsed:{} {clean}",
        err_palette.bold_red(),
        err_palette.reset()
    )
}

fn format_path_error(err_palette: Palette, path: &Path, error: &anyhow::Error) -> String {
    let msg = format!("{error:#}");
    let display = path.display().to_string();
    let prefix = format!("{display}: ");
    let open_prefix = format!("open {display}: ");
    let read_prefix = format!("read {display}: ");
    let ignore_marker = format!("operation on {display}: ");
    if msg.starts_with(&prefix)
        || msg.starts_with(&open_prefix)
        || msg.starts_with(&read_prefix)
        || msg.contains(&ignore_marker)
    {
        format!(
            "{}bsed:{} {msg}",
            err_palette.bold_red(),
            err_palette.reset()
        )
    } else {
        format!(
            "{}bsed:{} {prefix}{msg}",
            err_palette.bold_red(),
            err_palette.reset()
        )
    }
}
impl std::fmt::Display for OutputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("write search output")
    }
}

struct Report<'a> {
    args: &'a Search,
    path: &'a Path,
    path_display: String,
    count: u64,
    accepted_end: u64,
    multi: bool,
    disasm_arch: Option<String>,
    disasm_arch_info: Option<Option<bsed_lang::ArchitectureInfo>>,
    vma_delta: u64,
    has_vma_delta: bool,
    vma_map: Option<crate::container::VmaMap>,
    palette: Palette,
    disasm_buf: String,
    asm_text_buf: String,
    out_buf: Vec<u8>,
    out: &'a mut dyn Write,
}

const REPORT_FLUSH_THRESHOLD: usize = 60 * 1024;
const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";

#[inline]
fn push_hex_prefixed_min8(buf: &mut Vec<u8>, value: u64) {
    buf.extend_from_slice(b"0x");
    let mut digits = [b'0'; 16];
    let mut v = value;
    let mut at = 16usize;
    while v != 0 {
        at -= 1;
        digits[at] = HEX_LOWER[(v & 0xf) as usize];
        v >>= 4;
    }
    buf.extend_from_slice(&digits[at.min(8)..]);
}

#[inline]
fn push_hex_prefixed_min1(buf: &mut Vec<u8>, value: u64) {
    buf.extend_from_slice(b"0x");
    let mut digits = [0u8; 16];
    let mut v = value;
    let mut at = 16usize;
    loop {
        at -= 1;
        digits[at] = HEX_LOWER[(v & 0xf) as usize];
        v >>= 4;
        if v == 0 {
            break;
        }
    }
    buf.extend_from_slice(&digits[at..]);
}

#[inline]
fn push_dec_usize(buf: &mut Vec<u8>, mut value: usize) {
    let mut digits = [0u8; 20];
    let mut at = 20usize;
    loop {
        at -= 1;
        digits[at] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    buf.extend_from_slice(&digits[at..]);
}

#[inline]
fn push_hex_bytes(buf: &mut Vec<u8>, bytes: &[u8]) {
    let start = buf.len();
    buf.resize(start + bytes.len() * 2, 0);
    let dst = &mut buf[start..];
    for (i, &b) in bytes.iter().enumerate() {
        dst[i * 2] = HEX_LOWER[(b >> 4) as usize];
        dst[i * 2 + 1] = HEX_LOWER[(b & 0xf) as usize];
    }
}

impl<'a> Report<'a> {
    fn new(
        args: &'a Search,
        path: &'a Path,
        multi: bool,
        palette: Palette,
        out: &'a mut dyn Write,
    ) -> Self {
        Self {
            args,
            path,
            path_display: path.display().to_string(),
            count: 0,
            accepted_end: 0,
            multi,
            disasm_arch: None,
            disasm_arch_info: None,
            vma_delta: 0,
            has_vma_delta: false,
            vma_map: None,
            palette,
            disasm_buf: String::new(),
            asm_text_buf: String::new(),
            out_buf: Vec::new(),
            out,
        }
    }

    #[inline]
    fn maybe_flush_buf(&mut self) -> std::io::Result<()> {
        if self.out_buf.len() >= REPORT_FLUSH_THRESHOLD {
            self.out.write_all(&self.out_buf)?;
            self.out_buf.clear();
        }
        Ok(())
    }

    #[inline]
    fn flush_buf(&mut self) -> std::io::Result<()> {
        if !self.out_buf.is_empty() {
            self.out.write_all(&self.out_buf)?;
            self.out_buf.clear();
        }
        Ok(())
    }

    #[inline]
    fn validated_disasm_arch(&mut self, offset: u64) -> Option<&'static str> {
        if !self.args.disasm {
            return None;
        }
        if let Some(arch) = self.disasm_arch.as_deref() {
            let info = *self.disasm_arch_info.get_or_insert_with(|| {
                bsed_lang::active_backend().and_then(|bk| bk.parse_architecture(arch))
            });
            return info.map(|i| i.key);
        }
        self.vma_map
            .as_ref()
            .and_then(|m| m.arch_at(offset))
            .and_then(|arch| bsed_lang::active_backend().and_then(|bk| bk.parse_architecture(arch)))
            .map(|i| i.key)
    }

    fn resolved_vma(&self, offset: u64) -> Option<u64> {
        if let Some(map) = &self.vma_map {
            map.resolve(offset)
        } else if self.has_vma_delta {
            Some(offset.wrapping_add(self.vma_delta))
        } else {
            None
        }
    }
    fn display_addr(&self, offset: u64) -> u64 {
        self.resolved_vma(offset).unwrap_or(offset)
    }
    fn limit(&self) -> u64 {
        let max = self.args.max_count.unwrap_or(u64::MAX);
        if self.args.quiet || self.args.files_with_matches || self.args.files_without_match {
            max.min(1)
        } else {
            max
        }
    }
    fn detailed(&self) -> bool {
        !(self.args.count
            || self.args.quiet
            || self.args.files_with_matches
            || self.args.files_without_match)
    }
    fn context(&self) -> (usize, usize) {
        if !self.detailed() || self.args.raw || self.args.offsets || self.args.hex {
            return (0, 0);
        }
        (
            self.args.before_context.unwrap_or(self.args.context),
            self.args.after_context.unwrap_or(self.args.context),
        )
    }
    fn hit(&mut self, id: usize, origin: u64, bytes: &[u8], hit: Hit<'_>) -> Result<bool> {
        let start = origin + hit.span.start as u64;
        if !start.is_multiple_of(self.args.align)
            || (self.args.no_overlap && start < self.accepted_end)
        {
            return Ok(true);
        }
        let Some(range) = hit.selected(self.args.select.as_deref()) else {
            return Ok(true);
        };
        self.count += 1;
        self.accepted_end = origin + hit.span.end as u64;
        if self.detailed() {
            let offset = origin + range.start as u64;
            let selected = &bytes[range.clone()];
            if self.args.raw {
                self.out_buf.extend_from_slice(selected);
                self.maybe_flush_buf()?;
            } else if self.args.hex {
                push_hex_bytes(&mut self.out_buf, selected);
                self.out_buf.push(b'\n');
                self.maybe_flush_buf()?;
            } else if self.args.offsets {
                let coord = if self.args.vma {
                    self.display_addr(offset)
                } else {
                    offset
                };
                push_hex_prefixed_min1(&mut self.out_buf, coord);
                self.out_buf.push(b'\n');
                self.maybe_flush_buf()?;
            } else {
                let (b, a) = self.context();
                let before = &bytes[range.start.saturating_sub(b)..range.start];
                let after = &bytes[range.end..range.end.saturating_add(a).min(bytes.len())];
                if self.args.json {
                    self.flush_buf()?;
                    let display_addr = self.display_addr(offset);
                    let vma = self.args.vma.then(|| self.resolved_vma(offset)).flatten();
                    let disasm_arch = self.validated_disasm_arch(offset);
                    self.out.write_all(b"{")?;
                    let mut need_comma = false;
                    let mut sep = |out: &mut dyn Write| -> std::io::Result<()> {
                        if need_comma {
                            out.write_all(b",")?;
                        }
                        need_comma = true;
                        Ok(())
                    };
                    if a > 0 {
                        sep(self.out)?;
                        self.out.write_all(b"\"after\":\"")?;
                        write_hex(self.out, after)?;
                        self.out.write_all(b"\"")?;
                    }
                    if let Some(arch) = disasm_arch {
                        sep(self.out)?;
                        self.out.write_all(b"\"arch\":")?;
                        write_json_str(self.out, arch)?;
                    }
                    if b > 0 {
                        sep(self.out)?;
                        self.out.write_all(b"\"before\":\"")?;
                        write_hex(self.out, before)?;
                        self.out.write_all(b"\"")?;
                    }
                    sep(self.out)?;
                    self.out.write_all(b"\"captures\":")?;
                    hit.write_captures_json(origin, &mut self.asm_text_buf, self.out)?;
                    if let Some(arch) = disasm_arch {
                        sep(self.out)?;
                        self.out.write_all(b"\"disasm\":")?;
                        crate::asm::write_disasm_slice(
                            arch,
                            selected,
                            display_addr,
                            true,
                            &mut self.disasm_buf,
                            self.out,
                        )?;
                    }
                    sep(self.out)?;
                    self.out.write_all(b"\"hex\":\"")?;
                    write_hex(self.out, selected)?;
                    self.out.write_all(b"\"")?;
                    sep(self.out)?;
                    write!(self.out, "\"length\":{}", range.len())?;
                    if let Some(name) = &self.args.select {
                        sep(self.out)?;
                        write!(self.out, "\"match_length\":{}", hit.span.len())?;
                        sep(self.out)?;
                        write!(self.out, "\"match_offset\":{start}")?;
                        sep(self.out)?;
                        write!(self.out, "\"offset\":{offset}")?;
                        sep(self.out)?;
                        self.out.write_all(b"\"path\":")?;
                        match self.path.to_str() {
                            Some(s) => write_json_str(self.out, s)?,
                            None => write_json_str(self.out, &self.path.to_string_lossy())?,
                        }
                        if self.path.to_str().is_none() {
                            sep(self.out)?;
                            self.out.write_all(b"\"path_hex\":\"")?;
                            write_hex(self.out, self.path.as_os_str().as_encoded_bytes())?;
                            self.out.write_all(b"\"")?;
                        }
                        if self.multi {
                            sep(self.out)?;
                            write!(self.out, "\"pattern\":{}", id + 1)?;
                        }
                        sep(self.out)?;
                        self.out.write_all(b"\"select\":")?;
                        write_json_str(self.out, name)?;
                    } else {
                        sep(self.out)?;
                        write!(self.out, "\"offset\":{offset}")?;
                        sep(self.out)?;
                        self.out.write_all(b"\"path\":")?;
                        match self.path.to_str() {
                            Some(s) => write_json_str(self.out, s)?,
                            None => write_json_str(self.out, &self.path.to_string_lossy())?,
                        }
                        if self.path.to_str().is_none() {
                            sep(self.out)?;
                            self.out.write_all(b"\"path_hex\":\"")?;
                            write_hex(self.out, self.path.as_os_str().as_encoded_bytes())?;
                            self.out.write_all(b"\"")?;
                        }
                        if self.multi {
                            sep(self.out)?;
                            write!(self.out, "\"pattern\":{}", id + 1)?;
                        }
                    }
                    if let Some(vma) = vma {
                        sep(self.out)?;
                        write!(self.out, "\"vma\":{vma}")?;
                    }
                    self.out.write_all(b"}\n")?;
                } else {
                    let p = self.palette;
                    let coord = if self.args.vma {
                        self.display_addr(offset)
                    } else {
                        offset
                    };
                    if !p.enabled {
                        self.out_buf.extend_from_slice(self.path_display.as_bytes());
                        self.out_buf.push(b':');
                        push_hex_prefixed_min8(&mut self.out_buf, coord);
                        self.out_buf.extend_from_slice(b": ");
                        if self.multi {
                            self.out_buf.push(b'[');
                            push_dec_usize(&mut self.out_buf, id + 1);
                            self.out_buf.extend_from_slice(b"] ");
                        }
                        if b > 0 || a > 0 {
                            push_hex_bytes(&mut self.out_buf, before);
                            self.out_buf.extend_from_slice(b" [");
                            push_hex_bytes(&mut self.out_buf, selected);
                            self.out_buf.extend_from_slice(b"] ");
                            push_hex_bytes(&mut self.out_buf, after);
                        } else {
                            push_hex_bytes(&mut self.out_buf, selected);
                        }
                    } else {
                        self.out_buf.extend_from_slice(p.magenta().as_bytes());
                        self.out_buf.extend_from_slice(self.path_display.as_bytes());
                        self.out_buf.extend_from_slice(p.reset().as_bytes());
                        self.out_buf.extend_from_slice(p.dim().as_bytes());
                        self.out_buf.push(b':');
                        self.out_buf.extend_from_slice(p.reset().as_bytes());
                        self.out_buf.extend_from_slice(p.cyan().as_bytes());
                        push_hex_prefixed_min8(&mut self.out_buf, coord);
                        self.out_buf.extend_from_slice(p.reset().as_bytes());
                        self.out_buf.extend_from_slice(p.dim().as_bytes());
                        self.out_buf.push(b':');
                        self.out_buf.extend_from_slice(p.reset().as_bytes());
                        self.out_buf.push(b' ');
                        if self.multi {
                            self.out_buf.extend_from_slice(p.yellow().as_bytes());
                            self.out_buf.push(b'[');
                            push_dec_usize(&mut self.out_buf, id + 1);
                            self.out_buf.push(b']');
                            self.out_buf.extend_from_slice(p.reset().as_bytes());
                            self.out_buf.push(b' ');
                        }
                        if b > 0 || a > 0 {
                            self.out_buf.extend_from_slice(p.dim().as_bytes());
                            push_hex_bytes(&mut self.out_buf, before);
                            self.out_buf.extend_from_slice(p.reset().as_bytes());
                            self.out_buf.push(b' ');
                            self.out_buf.extend_from_slice(p.dim().as_bytes());
                            self.out_buf.push(b'[');
                            self.out_buf.extend_from_slice(p.reset().as_bytes());
                            self.out_buf.extend_from_slice(p.bold_red().as_bytes());
                            push_hex_bytes(&mut self.out_buf, selected);
                            self.out_buf.extend_from_slice(p.reset().as_bytes());
                            self.out_buf.extend_from_slice(p.dim().as_bytes());
                            self.out_buf.push(b']');
                            self.out_buf.extend_from_slice(p.reset().as_bytes());
                            self.out_buf.push(b' ');
                            self.out_buf.extend_from_slice(p.dim().as_bytes());
                            push_hex_bytes(&mut self.out_buf, after);
                            self.out_buf.extend_from_slice(p.reset().as_bytes());
                        } else {
                            self.out_buf.extend_from_slice(p.bold_red().as_bytes());
                            push_hex_bytes(&mut self.out_buf, selected);
                            self.out_buf.extend_from_slice(p.reset().as_bytes());
                        }
                    }
                    if self.args.disasm {
                        let display_addr = self.display_addr(offset);
                        if let Some(arch_key) = self.validated_disasm_arch(offset) {
                            self.out_buf.extend_from_slice(b"  ");
                            if p.enabled {
                                self.out_buf.extend_from_slice(p.green().as_bytes());
                            }
                            crate::asm::write_disasm_slice(
                                arch_key,
                                selected,
                                display_addr,
                                false,
                                &mut self.disasm_buf,
                                &mut self.out_buf,
                            )?;
                            if p.enabled {
                                self.out_buf.extend_from_slice(p.reset().as_bytes());
                            }
                        }
                    }
                    if self.args.captures {
                        self.out_buf.push(b' ');
                        if p.enabled {
                            self.out_buf.extend_from_slice(p.gray().as_bytes());
                        }
                        hit.write_captures_json(origin, &mut self.asm_text_buf, &mut self.out_buf)?;
                        if p.enabled {
                            self.out_buf.extend_from_slice(p.reset().as_bytes());
                        }
                    }
                    self.out_buf.push(b'\n');
                    self.maybe_flush_buf()?;
                }
            }
        }
        Ok(self.count < self.limit())
    }
    fn finish(&mut self) -> Result<bool> {
        self.flush_buf()?;
        let found = if self.args.files_without_match {
            self.count == 0
        } else {
            self.count != 0
        };
        if self.args.count {
            let p = self.palette;
            writeln!(
                self.out,
                "{}{}{}{}:{}{}{}{}",
                p.magenta(),
                self.path.display(),
                p.reset(),
                p.dim(),
                p.reset(),
                p.bold_green(),
                self.count,
                p.reset()
            )?;
        } else if (self.args.files_with_matches || self.args.files_without_match) && found {
            self.out
                .write_all(self.path.as_os_str().as_encoded_bytes())?;
            self.out
                .write_all(if self.args.null { b"\0" } else { b"\n" })?;
        }
        Ok(found)
    }
}

pub(super) fn write_hex(out: &mut dyn Write, bytes: &[u8]) -> std::io::Result<()> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut buf = [0u8; 128];
    for chunk in bytes.chunks(64) {
        let mut i = 0;
        for &b in chunk {
            buf[i] = HEX[(b >> 4) as usize];
            buf[i + 1] = HEX[(b & 0x0f) as usize];
            i += 2;
        }
        out.write_all(&buf[..i])?;
    }
    Ok(())
}

pub(super) fn write_json_str(out: &mut dyn Write, text: &str) -> std::io::Result<()> {
    out.write_all(b"\"")?;
    let mut last = 0usize;
    for (i, b) in text.bytes().enumerate() {
        let esc = match b {
            b'"' => Some(b"\\\"".as_slice()),
            b'\\' => Some(b"\\\\".as_slice()),
            b'\n' => Some(b"\\n".as_slice()),
            b'\r' => Some(b"\\r".as_slice()),
            b'\t' => Some(b"\\t".as_slice()),
            0..=0x1f => {
                if i > last {
                    out.write_all(&text.as_bytes()[last..i])?;
                }
                write!(out, "\\u{b:04x}")?;
                last = i + 1;
                continue;
            }
            _ => None,
        };
        if let Some(esc) = esc {
            if i > last {
                out.write_all(&text.as_bytes()[last..i])?;
            }
            out.write_all(esc)?;
            last = i + 1;
        }
    }
    if last < text.len() {
        out.write_all(&text.as_bytes()[last..])?;
    }
    out.write_all(b"\"")
}

fn capture_values(captures: &BTreeMap<String, Capture>, origin: u64) -> Value {
    let mut values = serde_json::Map::new();
    for (name, capture) in captures {
        let bytes = capture.bytes();
        let mut value = json!({
            "offset": origin + bytes.range().start(),
            "length": bytes.bytes().len(),
            "hex": hex::encode(bytes.bytes()),
        });
        if let Some(number) = capture.value() {
            value["value"] = number.to_string().into();
        }
        if let Some(count) = capture.count() {
            value["count"] = count.into();
        }
        if let Some(target) = capture.signed_file_target() {
            value["target"] = if let Ok(v) = i64::try_from(target) {
                v.into()
            } else if let Ok(v) = u64::try_from(target) {
                v.into()
            } else {
                target.to_string().into()
            };
        }
        if let Some(kind) = capture.assembly_type() {
            value["assembly_type"] = kind.into();
        }
        if let Some(text) = capture.assembly_text() {
            value["assembly_text"] = text.into();
        }
        if !capture.fields().is_empty() {
            value["fields"] = capture_values(capture.fields(), origin);
        }
        values.insert(name.clone(), value);
    }
    Value::Object(values)
}
