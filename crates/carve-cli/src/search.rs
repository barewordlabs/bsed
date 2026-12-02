use crate::{
    args::{Search, SearchInput},
    files,
    language::Host,
};
use anyhow::{Context, Result, ensure};
use carve_lang::Capture;
use ignore::{WalkBuilder, overrides::OverrideBuilder};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

mod fixed;
mod scan;
use scan::{Hit, Matcher};

pub fn run(
    mut args: Search,
    extract: bool,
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
    if extract
        && !(args.json
            || args.hex
            || args.offsets
            || args.count
            || args.quiet
            || args.files_with_matches
            || args.files_without_match
            || args.captures)
    {
        args.raw = true;
    }
    if let Some(name) = &args.select {
        ensure!(name.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b == b'_' || b.is_ascii_alphanumeric())),
            "expected a capture name, field path, or regex group number");
    }
    let host = Host::new(&args.language)?;
    let mut sources = std::mem::take(&mut args.ordered);
    if sources.is_empty() {
        ensure!(
            !args.operands.is_empty(),
            "missing search pattern (see 'carve search --help')"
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
            Matcher::compile(&host, &args, &hints, s).with_context(|| format!("pattern {}", i + 1))
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(
        !args.ignore_case
            || matchers.iter().any(|m| match m {
                Matcher::Regex(_) => true,
                Matcher::Fixed(f) => f.fold,
                Matcher::Carve(_) | Matcher::Assembly(_) => false,
            }),
        "-i requires a literal text or byte regex expression"
    );
    ensure!(
        args.language.is_empty() || matchers.iter().any(Matcher::is_native),
        "Carve language options require a structural pattern (use --carve to select it)"
    );
    let mut globs = OverrideBuilder::new(".");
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
        .sort_by_file_path(Path::cmp)
        .skip_stdout(args.output.as_deref().is_none_or(files::stdin_path));
    let mut status = 1;
    files::output_if(args.output.as_deref(), out, None, |out, stage| {
        if let Some(stage) = stage {
            let stage = stage.to_owned();
            let follow = args.follow;
            walk.filter_entry(move |entry| {
                (entry.path().file_name() != stage.file_name() && !follow)
                    || !entry.path().canonicalize().is_ok_and(|path| path == stage)
            });
        }
        let mut found = false;
        let mut failed = false;
        for entry in walk.build() {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    let _ = writeln!(err, "carve: {error}");
                    failed = true;
                    continue;
                }
            };
            if let Some(error) = entry.error() {
                let _ = writeln!(err, "carve: {error}");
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
            let mut report = Report {
                args: &args,
                path,
                count: 0,
                accepted_end: 0,
                multi: matchers.len() > 1,
                out,
            };
            match scan::scan(&host, &matchers, path, &mut report) {
                Ok(()) => {
                    found |= report.finish()?;
                }
                Err(error) if error.is::<OutputError>() => return Err(error),
                Err(error) => {
                    let _ = writeln!(err, "carve: {}: {error:#}", path.display());
                    failed = true;
                }
            }
            if args.quiet && found {
                break;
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
impl std::fmt::Display for OutputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("write search output")
    }
}

struct Report<'a> {
    args: &'a Search,
    path: &'a Path,
    count: u64,
    accepted_end: u64,
    multi: bool,
    out: &'a mut dyn Write,
}

impl Report<'_> {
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
                self.out.write_all(selected)?;
            } else if self.args.hex {
                writeln!(self.out, "{}", hex::encode(selected))?;
            } else if self.args.offsets {
                writeln!(self.out, "{offset:#x}")?;
            } else {
                let (b, a) = self.context();
                let before = &bytes[range.start.saturating_sub(b)..range.start];
                let after = &bytes[range.end..range.end.saturating_add(a).min(bytes.len())];
                let hex = hex::encode(selected);
                if self.args.json {
                    let mut item = json!({"path":self.path.to_string_lossy(),"offset":offset,"length":range.len(),"hex":hex,"captures":hit.captures(origin)});
                    if self.path.to_str().is_none() {
                        item["path_hex"] =
                            hex::encode(self.path.as_os_str().as_encoded_bytes()).into();
                    }
                    if self.multi {
                        item["pattern"] = (id + 1).into();
                    }
                    if let Some(name) = &self.args.select {
                        item["select"] = name.as_str().into();
                        item["match_offset"] = start.into();
                        item["match_length"] = hit.span.len().into();
                    }
                    if b > 0 {
                        item["before"] = hex::encode(before).into();
                    }
                    if a > 0 {
                        item["after"] = hex::encode(after).into();
                    }
                    writeln!(self.out, "{item}")?;
                } else {
                    write!(self.out, "{}:{offset:#010x}: ", self.path.display())?;
                    if self.multi {
                        write!(self.out, "[{}] ", id + 1)?;
                    }
                    if b > 0 || a > 0 {
                        write!(
                            self.out,
                            "{} [{hex}] {}",
                            hex::encode(before),
                            hex::encode(after)
                        )?;
                    } else {
                        write!(self.out, "{hex}")?;
                    }
                    if self.args.captures {
                        write!(self.out, " {}", hit.captures(origin))?;
                    }
                    writeln!(self.out)?;
                }
            }
        }
        Ok(self.count < self.limit())
    }
    fn finish(&mut self) -> Result<bool> {
        let found = if self.args.files_without_match {
            self.count == 0
        } else {
            self.count != 0
        };
        if self.args.count {
            writeln!(self.out, "{}:{}", self.path.display(), self.count)?;
        } else if (self.args.files_with_matches || self.args.files_without_match) && found {
            self.out
                .write_all(self.path.as_os_str().as_encoded_bytes())?;
            self.out
                .write_all(if self.args.null { b"\0" } else { b"\n" })?;
        }
        Ok(found)
    }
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
        if let Some(target) = capture.file_target() {
            value["target"] = target.into();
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
