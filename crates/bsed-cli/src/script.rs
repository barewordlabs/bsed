//! The standalone script container. Each stage is source for the native rule compiler.
use anyhow::{Context, Result, bail, ensure};
use bsed_lang::{BsedEngine, Cardinality, CompiledRule, SourceText, WidthPolicy};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Seek, Write},
    path::{Path, PathBuf},
};

use crate::{
    args::{RuleInput, number},
    assembly::{self, Programs},
    files,
    language::Host,
};

pub struct CompiledStep {
    pub rule: Programs<CompiledRule>,
    pub expected: Option<Cardinality>,
    pub width: Option<WidthPolicy>,
    pub line: usize,
}

#[derive(Serialize, Deserialize)]
struct Stage {
    path: PathBuf,
    body: String,
    line: usize,
    header: Option<String>,
}

pub fn cardinality(engine: &BsedEngine, spec: &str) -> Result<Cardinality> {
    let parse = |s| number(s).map(i128::from).map_err(anyhow::Error::msg);
    let (low, high) = if let Some((a, b)) = spec.split_once("..") {
        (parse(a)?, if b.is_empty() { None } else { Some(parse(b)?) })
    } else {
        let count = parse(spec)?;
        (count, Some(count))
    };
    Ok(engine.cardinality(low, high)?)
}

fn directive(line: &str) -> Option<&str> {
    let tail = line.trim().strip_prefix("---")?;
    (tail.is_empty() || tail.starts_with(char::is_whitespace)).then_some(tail.trim())
}

impl Stage {
    fn options(&self, engine: &BsedEngine) -> Result<(Option<Cardinality>, Option<WidthPolicy>)> {
        let mut expected = None;
        let mut width = None;
        for option in self.header.iter().flat_map(|h| h.split_whitespace()) {
            if let Some(count) = option.strip_prefix("expect=") {
                ensure!(expected.is_none(), "duplicate stage expectation");
                expected = Some(cardinality(engine, count)?);
            } else if matches!(option, "preserve" | "resize") {
                ensure!(width.is_none(), "duplicate stage width policy");
                width = Some(if option == "resize" {
                    WidthPolicy::Flexible
                } else {
                    WidthPolicy::Preserve
                });
            } else {
                bail!("unknown stage option '{option}'");
            }
        }
        Ok((expected, width))
    }

    fn compile(
        self,
        host: &Host,
        asm: bool,
        boundaries: bool,
        hints: &[String],
    ) -> Result<CompiledStep> {
        let (expected, width) = self
            .options(&host.engine)
            .with_context(|| format!("{} near line {}", self.path.display(), self.line))?;
        let source = SourceText::new(self.path, self.body.into_bytes())?;
        let rule = if asm {
            host.assembly_script_rule_with_hints(source, boundaries, hints)
        } else {
            host.rule(source).map(Programs::One)
        }
        .with_context(|| format!("stage starting on line {}", self.line))?;
        Ok(CompiledStep {
            rule,
            expected,
            width,
            line: self.line,
        })
    }
}

// Both CR and LF terminate a line, including when CRLF straddles a buffer.
// A file containing only CR separators should still need just one stage in RAM.
fn read_line(reader: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<bool> {
    line.clear();
    loop {
        let bytes = reader.fill_buf()?;
        if bytes.is_empty() {
            return Ok(!line.is_empty());
        }
        if let Some(i) = memchr::memchr2(b'\r', b'\n', bytes) {
            line.extend_from_slice(&bytes[..i]);
            let cr = bytes[i] == b'\r';
            reader.consume(i + 1);
            if cr && reader.fill_buf()?.first() == Some(&b'\n') {
                reader.consume(1);
            }
            return Ok(true);
        }
        let n = bytes.len();
        line.extend_from_slice(bytes);
        reader.consume(n);
    }
}

fn visit_source(
    path: &Path,
    mut reader: impl BufRead,
    mut visit: impl FnMut(Stage) -> Result<()>,
) -> Result<Option<String>> {
    let mut line = Vec::new();
    let mut shebang = None;
    let mut stage = Stage {
        path: path.to_owned(),
        line: 1,
        header: None,
        body: String::new(),
    };
    let mut number = 0;
    let mut has_rule = false;
    while read_line(&mut reader, &mut line).with_context(|| format!("read {}", path.display()))? {
        number += 1;
        let text = std::str::from_utf8(&line).context("Bsed source is not valid UTF-8")?;
        if number == 1 {
            ensure!(
                !text.starts_with('\u{feff}'),
                "Bsed source starts with a forbidden byte-order mark"
            );
            if text.starts_with("#!") {
                shebang = Some(text.to_owned());
                stage.line = 2;
                continue;
            }
        }
        if let Some(header) = directive(text) {
            if has_rule {
                visit(stage)?;
                stage = Stage {
                    path: path.to_owned(),
                    body: String::new(),
                    line: number + 1,
                    header: None,
                };
            } else {
                ensure!(
                    stage.header.is_none(),
                    "{} line {number}: empty script stage",
                    path.display()
                );
            }
            stage.line = number + 1;
            stage.header = Some(header.to_owned());
            has_rule = false;
        } else {
            stage.body.push_str(text);
            stage.body.push('\n');
            let trimmed = text.trim_start();
            has_rule |= !trimmed.is_empty() && !trimmed.starts_with("//");
        }
    }
    ensure!(
        has_rule,
        "{} line {}: empty script stage",
        path.display(),
        stage.line
    );
    visit(stage)?;
    Ok(shebang)
}

pub fn check(host: &Host, source: SourceText, asm: bool, boundaries: bool) -> Result<()> {
    visit_source(source.path(), source.text()?.as_bytes(), |stage| {
        stage.compile(host, asm, boundaries, &[]).map(|_| ())
    })?;
    Ok(())
}

// Validate all sources before opening the binary, including scripts on stdin.
// Short scripts compile once. Overflow stages retain their already-read source
// on disk and recompile from those bytes when needed.
const CACHED_STEPS: usize = 4;

#[derive(Default)]
pub struct Prepared {
    head: Vec<CompiledStep>,
    rest: Option<BufWriter<File>>,
    count: usize,
    relocation: bool,
    relocation_arch: Option<&'static str>,
    mixed_relocation_arch: bool,
    hints: Vec<String>,
}

pub fn prepare(
    host: &Host,
    inputs: &[RuleInput],
    asm: bool,
    boundaries: bool,
    hints: &[String],
) -> Result<Prepared> {
    let mut plan = Prepared {
        hints: hints.to_vec(),
        ..Prepared::default()
    };
    let mut accept = |stage: Stage| -> Result<()> {
        let cached = plan.head.len() < CACHED_STEPS;
        if !cached {
            if plan.rest.is_none() {
                plan.rest = Some(BufWriter::new(tempfile::tempfile()?));
            }
            let rest = plan.rest.as_mut().unwrap();
            serde_json::to_writer(&mut *rest, &stage)?;
            rest.write_all(b"\n")?;
        }
        let step = stage.compile(host, asm, boundaries, hints)?;
        if let Some(program) = step.rule.first().relocation_program() {
            plan.relocation = true;
            let arch = crate::container::relocation_arch_name(program.architecture());
            match plan.relocation_arch {
                None if !plan.mixed_relocation_arch => plan.relocation_arch = Some(arch),
                Some(prev) if prev != arch => {
                    plan.relocation_arch = None;
                    plan.mixed_relocation_arch = true;
                }
                _ => {}
            }
        }
        if cached {
            plan.head.push(step);
        }
        plan.count += 1;
        Ok(())
    };
    for input in inputs {
        match input {
            RuleInput::Inline(s) => {
                visit_source(Path::new("<command-line>"), s.as_bytes(), &mut accept)?
            }
            RuleInput::File(path) if files::stdin_path(path) => {
                visit_source(Path::new("<stdin>"), io::stdin().lock(), &mut accept)?
            }
            RuleInput::File(path) => {
                let file = File::open(path).with_context(|| format!("read {}", path.display()))?;
                let logical = path
                    .to_str()
                    .context("source path is not valid UTF-8")?
                    .replace('\\', "/");
                visit_source(Path::new(&logical), BufReader::new(file), &mut accept)?
            }
        };
    }
    Ok(plan)
}

impl Prepared {
    pub fn len(&self) -> usize {
        self.count
    }
    pub fn has_relocation(&self) -> bool {
        self.relocation
    }
    pub fn relocation_arch(&self) -> Option<&'static str> {
        self.relocation_arch
    }

    pub fn visit(
        self,
        host: &Host,
        asm: bool,
        boundaries: bool,
        mut accept: impl FnMut(usize, CompiledStep) -> Result<()>,
    ) -> Result<()> {
        let first = self.head.len();
        for (index, step) in self.head.into_iter().enumerate() {
            accept(index + 1, step)?;
        }
        if let Some(rest) = self.rest {
            let mut file = rest.into_inner().map_err(|e| e.into_error())?;
            file.rewind()?;
            let mut input = BufReader::new(file);
            let mut record = Vec::new();
            for index in first + 1..=self.count {
                record.clear();
                input.read_until(b'\n', &mut record)?;
                let stage: Stage = serde_json::from_slice(&record)?;
                accept(index, stage.compile(host, asm, boundaries, &self.hints)?)?;
            }
        }
        Ok(())
    }
}

pub fn format(
    engine: &BsedEngine,
    source: SourceText,
    asm: bool,
    out: &mut dyn Write,
) -> Result<()> {
    let mut formatted = Vec::new();
    let shebang = visit_source(source.path(), source.text()?.as_bytes(), |stage| {
        stage
            .options(engine)
            .with_context(|| format!("{} near line {}", stage.path.display(), stage.line))?;
        if let Some(header) = stage.header {
            if header.is_empty() {
                writeln!(formatted, "---")?;
            } else {
                writeln!(formatted, "--- {header}")?;
            }
        }
        let source = SourceText::new(stage.path, stage.body.into_bytes())?;
        let text = if asm {
            assembly::format_rule(source)?
        } else {
            engine.format_rule(source)?
        };
        formatted.extend_from_slice(text.bytes());
        if !formatted.ends_with(b"\n") {
            formatted.push(b'\n');
        }
        Ok(())
    })?;
    if let Some(line) = shebang {
        writeln!(out, "{line}")?;
    }
    out.write_all(&formatted)?;
    Ok(())
}
