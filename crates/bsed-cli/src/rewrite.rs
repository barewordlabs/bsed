use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};

use crate::platform::{
    fsid, lock,
    publish::{self, Classes, Directory, OpenMode},
};
use anyhow::{Context, Result, bail, ensure};
use bsed_lang::{
    ByteSnapshot, Cardinality, CompiledRule, GuardedRewriteRequest, RewriteRequest, WidthPolicy,
    syntax::RuleBody,
};

use crate::{
    args::{Destination, Patch, RewriteOptions, RuleInput, Run},
    assembly::{Programs, Sequence},
    color::{ColorConfig, Palette},
    files,
    language::{self, Host},
    script,
    symbols::Symbols,
};

pub mod delta;
mod offset;
mod pattern;
mod recheck;
mod report;
mod source;
mod stage;
use recheck::Precondition;

/// An in-place operation pins the directory and locks the original file from
/// capture through publication. A pathname replaced while waiting is stale.
struct EditFile {
    path: PathBuf,
    requested: PathBuf,
    directory: Directory,
    file: File,
    stamp: fsid::FileStamp,
}

impl EditFile {
    fn open(path: &Path) -> Result<Self> {
        ensure!(
            !files::stdin_path(path),
            "--in-place requires a regular input file"
        );
        let absolute = fs::canonicalize(path)?;
        ensure!(
            absolute.is_file(),
            "{} is not a regular file",
            path.display()
        );
        let directory = Directory::open(files::parent(&absolute))?;
        let file = directory.open_leaf(
            absolute.file_name().context("invalid file name")?,
            OpenMode::ReadWrite,
        )?;
        lock::try_exclusive(&file).context("another writer holds the input file")?;
        let stamp = fsid::stamp(&file)?;
        let this = Self {
            path: absolute,
            requested: path.to_owned(),
            directory,
            file,
            stamp,
        };
        this.check_current()?;
        Ok(this)
    }

    fn check_current(&self) -> Result<()> {
        ensure!(
            fsid::stamp(&self.file)? == self.stamp
                && fsid::stamp_path(&self.requested)? == self.stamp,
            "{} changed since it was opened",
            self.requested.display()
        );
        Ok(())
    }

    fn stage(&self) -> Result<files::StagedFile<'_>> {
        files::StagedFile::new(&self.directory, files::parent(&self.path))
    }

    fn replace_with(&self, write: impl FnOnce(&File) -> Result<()>) -> Result<()> {
        let temp = self.stage()?;
        write(temp.file())?;
        self.publish(temp)
    }

    fn publish(&self, temp: files::StagedFile<'_>) -> Result<()> {
        self.check_current()?;
        let mut metadata = publish::snapshot(&self.file, Classes::Identity)?;
        if let Some(why) = publish::unrestorable(&metadata) {
            bail!("cannot preserve input metadata ({why}); use -o to write a new file");
        }
        metadata.modified = publish::snapshot(temp.file(), Classes::Identity)?.modified;
        publish::copy_replacement_metadata(&self.file, temp.file(), metadata)
            .context("cannot preserve input metadata; use -o to write a new file")?;
        temp.publish(
            self.path.file_name().context("invalid input name")?,
            Some(self.stamp.id),
            || self.check_current(),
        )
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    offset: u64,
    #[serde(with = "delta::hex_bytes")]
    before: Vec<u8>,
    #[serde(with = "delta::hex_bytes")]
    after: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    arm: Option<u64>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview {
    step: usize,
    #[serde(rename = "source")]
    label: String,
    #[serde(rename = "matches")]
    matched: usize,
    #[serde(rename = "edits")]
    changes: Vec<Change>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    input_size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    output_size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    input_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    output_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    precondition: Option<Precondition>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    reversed: bool,
}

impl Preview {
    fn new(label: String, matched: usize, input_size: u64, output_size: u64) -> Self {
        Self {
            step: 1,
            label,
            matched,
            changes: Vec::new(),
            input_size: Some(input_size),
            output_size: Some(output_size),
            input_sha256: None,
            output_sha256: None,
            precondition: None,
            reversed: false,
        }
    }

    fn change(&mut self, offset: u64, before: &[u8], after: &[u8], arm: Option<u64>) {
        self.changes.push(Change {
            offset,
            before: before.to_owned(),
            after: after.to_owned(),
            arm,
        });
    }

    fn print(&self, json: bool, palette: Palette, out: &mut dyn Write) -> Result<()> {
        if json {
            serde_json::to_writer(&mut *out, self).map_err(std::io::Error::from)?;
            writeln!(out)?;
            return Ok(());
        }
        let p = palette;
        writeln!(
            out,
            "{}{}{}{}:{} {}{}{} {}, {}{}{} {}",
            p.bold(),
            self.label,
            p.reset(),
            p.dim(),
            p.reset(),
            p.cyan(),
            self.matched,
            p.reset(),
            if self.matched == 1 {
                "match"
            } else {
                "matches"
            },
            p.yellow(),
            self.changes.len(),
            p.reset(),
            if self.changes.len() == 1 {
                "edit"
            } else {
                "edits"
            },
        )?;
        for change in &self.changes {
            writeln!(
                out,
                "{}{:#010x}{}{}:{} {}{}{} {}->{} {}{}{}",
                p.cyan(),
                change.offset,
                p.reset(),
                p.dim(),
                p.reset(),
                p.red(),
                hex::encode(&change.before),
                p.reset(),
                p.dim(),
                p.reset(),
                p.green(),
                hex::encode(&change.after),
                p.reset(),
            )?;
        }
        Ok(())
    }
}

fn edit(
    host: &Host,
    path: &Path,
    dest: &Destination,
    color: ColorConfig,
    out: &mut dyn Write,
    transform: impl FnOnce(ByteSnapshot, Option<&mut Vec<Preview>>) -> Result<ByteSnapshot>,
) -> Result<()> {
    let mut editing = if dest.in_place {
        Some(EditFile::open(path)?)
    } else {
        None
    };
    let bytes = if let Some(file) = &mut editing {
        let mut bytes = Vec::new();
        file.file.read_to_end(&mut bytes)?;
        file.check_current()?;
        bytes
    } else {
        files::read_all(path)?
    };
    let input = host.engine.snapshot(bytes)?;
    let mut previews = Vec::new();
    let preview = !dest.in_place && dest.output.is_none();
    let result = transform(input.clone(), preview.then_some(&mut previews))?;
    if let Some(file) = editing {
        if result.bytes() != input.bytes() {
            file.replace_with(|mut stage| Ok(stage.write_all(result.bytes())?))?;
        } else {
            file.check_current()?;
        }
    } else if let Some(output) = &dest.output {
        let permissions = if files::stdin_path(path) || files::stdin_path(output) {
            None
        } else {
            Some(output_permissions(fs::metadata(path)?.permissions()))
        };
        files::output(Some(output), out, permissions, |out| {
            Ok(out.write_all(result.bytes())?)
        })?;
    } else {
        let palette = if dest.json {
            Palette::disabled()
        } else {
            color.stdout()
        };
        for (index, step) in previews.iter_mut().enumerate() {
            step.step = index + 1;
            step.print(dest.json, palette, out)?;
        }
    }
    Ok(())
}

fn output_permissions(mode: fs::Permissions) -> fs::Permissions {
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        fs::Permissions::from_mode(mode.mode() & 0o777)
    };
    mode
}

fn check_boundaries(
    host: &Host,
    input: &ByteSnapshot,
    origin: u64,
    arch: Option<&str>,
    anchor: u64,
    start: u64,
    end: u64,
) -> Result<()> {
    let region = host
        .engine
        .file_region(input, start - origin, end - origin, origin)?
        .with_instruction_boundaries(
            arch.context("missing instruction architecture")?,
            anchor - origin,
        )?;
    ensure!(
        region.is_instruction_boundary(start - origin)
            && region.is_instruction_boundary(end - origin),
        "edit {start:#x}..{end:#x} does not span complete instructions from {anchor:#x}"
    );
    Ok(())
}

fn cardinality(host: &Host, options: &RewriteOptions) -> Result<Cardinality> {
    let value = options
        .expect
        .as_deref()
        .unwrap_or(if options.all { "1.." } else { "1" });
    script::cardinality(&host.engine, value)
}

struct Rules<'a> {
    language: &'a crate::args::Language,
    symbol_args: &'a [String],
    host: &'a Host,
    options: &'a RewriteOptions,
    expected: Cardinality,
    base: u64,
    symbols: Symbols,
}

impl Rules<'_> {
    fn range(&self, length: u64) -> Result<std::ops::Range<u64>> {
        let (start, end) =
            files::checked_range(length, self.options.range.offset, self.options.range.length)?;
        Ok(start..end)
    }

    fn width(&self) -> WidthPolicy {
        if self.options.resize {
            WidthPolicy::Flexible
        } else {
            WidthPolicy::Preserve
        }
    }

    fn apply(
        &self,
        rule: CompiledRule,
        count: Option<Cardinality>,
        width: Option<WidthPolicy>,
        input: ByteSnapshot,
        previews: Option<&mut Vec<Preview>>,
    ) -> Result<ByteSnapshot> {
        let label = rule.source().path().display().to_string();
        let range = self.range(input.len())?;
        let engine = &self.host.engine;
        let mut region = engine.region(&input, range.start, range.end, None)?;
        if let Some(anchor) = self.options.code_start {
            region = region.with_instruction_boundaries(
                rule.schema()
                    .assembly_arch()
                    .context("missing instruction architecture")?,
                anchor,
            )?;
        }
        let width = width.unwrap_or(self.width());
        let expected = count.unwrap_or(self.expected);
        let precondition = if self.options.destination.json && previews.is_some() {
            Some(Precondition::for_rule(self, &rule, expected, width)?)
        } else {
            None
        };
        let bindings = self.host.bindings.rule_values();
        let target = self.host.target.clone();
        if matches!(rule.ast().body, RuleBody::Guarded { .. }) {
            let request =
                GuardedRewriteRequest::new(rule, region, expected, width, bindings, target)?;
            let result = engine
                .rewrite_guarded(&request)
                .with_context(|| format!("execute {label}"))?;
            if let Some(previews) = previews {
                let mut preview = Preview::new(
                    label,
                    result.candidates().len(),
                    input.len(),
                    result.output().len(),
                );
                for edit in result.edits() {
                    preview.change(
                        edit.before().range().start(),
                        edit.before().bytes(),
                        edit.after().bytes(),
                        Some(edit.arm_index()),
                    );
                }
                preview.precondition = precondition;
                previews.push(preview);
            }
            Ok(result.output().clone())
        } else {
            let relocated = rule.relocation_program().is_some();
            let request = RewriteRequest::new(rule, region, expected, width, bindings, target)?;
            let result = if relocated {
                engine.rewrite_relocated(&request, self.base, Some(&self.symbols))
            } else {
                engine.rewrite(&request)
            }
            .with_context(|| format!("execute {label}"))?;
            if let Some(previews) = previews {
                let mut preview = Preview::new(
                    label,
                    result.candidates().len(),
                    input.len(),
                    result.output().len(),
                );
                for edit in result.edits() {
                    preview.change(
                        edit.before().range().start(),
                        edit.before().bytes(),
                        edit.after().bytes(),
                        None,
                    );
                }
                preview.precondition = precondition;
                previews.push(preview);
            }
            Ok(result.output().clone())
        }
    }
}

pub fn run(mut args: Run, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    ensure!(
        !args.ordered.is_empty(),
        "supply a script or an inline rule with -e"
    );
    let input = args.files.pop().unwrap_or_else(|| "-".into());
    let stdin_sources = args
        .ordered
        .iter()
        .filter(|stage| matches!(stage, RuleInput::File(path) if files::stdin_path(path)))
        .count();
    ensure!(
        stdin_sources + usize::from(files::stdin_path(&input)) <= 1,
        "stdin can supply the rules or the input bytes only once"
    );
    let host = Host::new(&args.language)?;
    let hints = if args.asm && args.language.arch.is_none() && !args.language.syntax_only {
        crate::assembly::header::probe_file_hints(
            &input,
            args.options.range.offset,
            args.options.range.length,
        )
    } else {
        Vec::new()
    };
    let compiled = script::prepare(
        &host,
        &args.ordered,
        args.asm,
        args.options.code_start.is_some(),
        &hints,
    )?;
    ensure!(
        args.base.is_none() && args.symbols.is_empty() || compiled.has_relocation(),
        "--base and --symbol apply to relocation rules"
    );
    if let Some(sec_name) = &args.options.section {
        let sec = crate::container::resolve_section_for_arch(
            &input,
            sec_name,
            args.language.arch.as_deref(),
        )?;
        args.options.range.offset = Some(sec.offset);
        args.options.range.length = Some(sec.size);
    }
    let mut symbols = Symbols::parse(&args.symbols)?;
    if compiled.has_relocation() {
        symbols = symbols.with_fallback(crate::container::load_symbols(&input));
    }
    let rules = Rules {
        host: &host,
        options: &args.options,
        expected: cardinality(&host, &args.options)?,
        base: args.base.unwrap_or(0),
        symbols,
        language: &args.language,
        symbol_args: &args.symbols,
    };
    pattern::run(&input, &rules, compiled, args.asm, color, out)
        .with_context(|| format!("run on {}", input.display()))
}

pub fn patch(mut args: Patch, color: ColorConfig, out: &mut dyn Write) -> Result<()> {
    if let Some(offset) = args.at {
        offset::patch(&args, offset, color, out)
    } else {
        if let Some(sec_name) = &args.options.section {
            let sec = crate::container::resolve_section_for_arch(
                &args.input,
                sec_name,
                args.language.arch.as_deref(),
            )?;
            args.options.range.offset = Some(sec.offset);
            args.options.range.length = Some(sec.size);
        }
        let host = Host::new(&args.language)?;
        let boundaries = args.options.code_start.is_some();
        let pattern = args.find.as_deref().context("missing match pattern")?;
        let rule = if args.asm {
            let hints = if args.language.arch.is_none() && !args.language.syntax_only {
                crate::assembly::header::probe_file_hints(
                    &args.input,
                    args.options.range.offset,
                    args.options.range.length,
                )
            } else {
                Vec::new()
            };
            let search = Sequence::parse(pattern)?.pattern()?;
            if let Some(native) = &args.emit {
                let rule = format!("{search}\n=>\n{native}");
                match host.assembly_rule_with_hints(language::inline(rule)?, boundaries, &hints) {
                    Ok(compiled) => compiled,
                    Err(native_error) => {
                        // Older commands also used --emit for a bare assembly sequence.
                        let assembled = Sequence::parse(native).and_then(|s| {
                            host.assembly_rule_with_hints(
                                language::inline(format!("{search}\n=>\n{}", s.emission()))?,
                                boundaries,
                                &hints,
                            )
                        });
                        assembled.map_err(|asm_error| {
                            native_error
                                .context(format!("--emit also failed as assembly: {asm_error:#}"))
                        })?
                    }
                }
            } else {
                let replacement = args.replace.as_deref().context("missing replacement")?;
                host.assembly_rule_with_hints(
                    language::inline(format!(
                        "{search}\n=>\n{}",
                        Sequence::parse(replacement)?.emission()
                    ))?,
                    boundaries,
                    &hints,
                )?
            }
        } else {
            let pattern = if args.text {
                language::fragment(pattern.as_bytes())
            } else {
                language::pattern_arg(pattern)?
            };
            let emission = match args.emit {
                Some(text) => text,
                None => language::fragment(&language::bytes_arg(
                    args.replace.as_deref().context("missing replacement")?,
                    args.text,
                )?),
            };
            Programs::One(host.rule(language::inline(format!("{pattern}\n=>\n{emission}"))?)?)
        };
        let rules = Rules {
            host: &host,
            options: &args.options,
            expected: cardinality(&host, &args.options)?,
            base: 0,
            symbols: Symbols::default(),
            language: &args.language,
            symbol_args: &[],
        };
        pattern::write(&args.input, &rules, &rule, color, out)
    }
    .with_context(|| format!("patch {}", args.input.display()))
}
