//! Execute sequential rules against immutable file-backed stages. Only the last
//! stage can publish a destination. Architecture hints belong to the original input.
use std::{
    io::{self, Seek, Write},
    ops::Range,
    path::Path,
};

use anyhow::{Context, Result};
use bsed_lang::{Cardinality, CompiledRule, FileRewrite, RewriteBatch, WidthPolicy};

use super::{
    EditFile, Precondition, PreviewDisasm, Rules,
    report::{MatchLog, Reports},
    source::{Source, with_prepared_source},
    stage::{Backing, Stage},
};
use crate::{
    args::Destination,
    assembly::{Programs, header},
    color::ColorConfig,
    files,
    input::WindowInput,
    script::Prepared,
};

pub(super) fn write(
    path: &Path,
    prepared: Option<files::PreparedInput>,
    editing: Option<EditFile>,
    rules: &Rules<'_>,
    programs: &Programs<CompiledRule>,
    color: ColorConfig,
    out: &mut dyn Write,
) -> Result<()> {
    with_prepared_source(
        path,
        prepared,
        editing,
        &rules.options.destination,
        |source, edit| {
            Pipeline::new(rules, source, edit, color)?.step(programs, None, None, Some(out))
        },
    )
}

pub(super) fn run(
    path: &Path,
    prepared: Option<files::PreparedInput>,
    editing: Option<EditFile>,
    rules: &Rules<'_>,
    steps: Prepared,
    asm: bool,
    color: ColorConfig,
    out: &mut dyn Write,
) -> Result<()> {
    with_prepared_source(
        path,
        prepared,
        editing,
        &rules.options.destination,
        |source, edit| {
            let mut pipeline = Pipeline::new(rules, source, edit, color)?;
            let last = steps.len();
            let mut destination = Some(out);
            steps.visit(
                rules.host,
                asm,
                rules.options.code_start.is_some(),
                |index, step| {
                    let dest = if index == last {
                        destination.take()
                    } else {
                        None
                    };
                    pipeline
                        .step(&step.rule, step.expected, step.width, dest)
                        .with_context(|| {
                            format!("execute {}", step.rule.first().source().path().display())
                        })
                        .with_context(|| format!("step {index} (source line {})", step.line))
                },
            )
        },
    )
}

struct Pipeline<'a> {
    rules: &'a Rules<'a>,
    original: &'a Source,
    edit: Option<&'a EditFile>,
    current: Option<Source>,
    hints: Option<Vec<String>>,
    report: Option<Reports>,
    disasm: Option<PreviewDisasm>,
    number: usize,
}

impl<'a> Pipeline<'a> {
    fn new(
        rules: &'a Rules<'a>,
        original: &'a Source,
        edit: Option<&'a EditFile>,
        color: ColorConfig,
    ) -> Result<Self> {
        let dest = &rules.options.destination;
        let is_preview = !dest.in_place && dest.output.is_none();
        let report = is_preview
            .then(|| Reports::new(dest.json, color.stdout()))
            .transpose()?;
        let disasm = (is_preview && dest.disasm)
            .then(|| PreviewDisasm::for_source(original, rules.language.arch.as_deref(), None));
        Ok(Self {
            rules,
            original,
            edit,
            current: None,
            hints: None,
            report,
            disasm,
            number: 0,
        })
    }

    fn step(
        &mut self,
        programs: &Programs<CompiledRule>,
        count: Option<Cardinality>,
        width: Option<WidthPolicy>,
        final_output: Option<&mut dyn Write>,
    ) -> Result<()> {
        self.number += 1;
        let rules = self.rules;
        let input = self.current.as_ref().unwrap_or(self.original);
        let range = rules.range(input.len)?;
        let rule = match programs {
            Programs::One(rule) => rule,
            Programs::Ambiguous(_) => {
                if self.hints.is_none() {
                    let original = self.original;
                    let original_range = rules.range(original.len)?;
                    let mut reader =
                        WindowInput::seekable(&original.file, original.origin, original.len)?;
                    self.hints = Some(
                        header::probe_range(&mut reader, original.len, &original_range)?
                            .names(original_range),
                    );
                }
                programs.select(self.hints.as_deref().unwrap())?
            }
        };
        let params = rules.host.bindings.rule_values();
        let step_symbols = if let Some(prog) = rule.relocation_program()
            && rules.language.arch.is_none()
        {
            let step_arch = crate::container::relocation_arch_name(prog.architecture());
            if rules.fallback_arch.as_deref() != Some(step_arch) {
                let view = files::PreparedInput::from_file(
                    self.original.file.try_clone()?,
                    self.original.origin,
                    self.original.len,
                );
                let fallback = crate::container::load_symbols_input(&view, Some(step_arch));
                Some(crate::symbols::Symbols::parse(rules.symbol_args)?.with_fallback(fallback))
            } else {
                None
            }
        } else {
            None
        };
        let resolver = step_symbols.as_ref().unwrap_or(&rules.symbols);
        let request = FileRewrite {
            rule,
            expected: count.unwrap_or(rules.expected),
            width: width.unwrap_or(rules.width()),
            parameters: &params,
            target: rules.host.target.as_ref(),
            code_start: rules.options.code_start,
            resolver: Some(resolver),
        };
        let execution = Execution {
            request,
            input,
            range,
            base: rules.base,
        };
        if let Some(report) = &mut self.report {
            let mut log = MatchLog::new()?;
            let (matches, next) =
                execution.stage(input, Backing::Private, |batch| log.push(batch))?;
            let output = next.as_ref().unwrap_or(input);
            let precondition = if rules.options.destination.json {
                Some(Precondition::for_rule(
                    rules,
                    rule,
                    execution.request.expected,
                    execution.request.width,
                )?)
            } else {
                None
            };
            let step_disasm = self
                .disasm
                .as_ref()
                .map(|d| d.with_fallback_arch(rule.schema().assembly_arch()));
            report.append(
                self.number,
                rule.source().path(),
                matches,
                log,
                input,
                output,
                precondition.as_ref(),
                step_disasm.as_ref(),
            )?;
            if let Some(out) = final_output {
                self.original.recheck()?;
                return report.publish(out);
            }
            if let Some(next) = next {
                self.current = Some(next);
            }
        } else if let Some(out) = final_output {
            return execution.publish(self.original, self.edit, &rules.options.destination, out);
        } else {
            let (_, next) = execution.stage(input, Backing::Private, |_| Ok(()))?;
            if let Some(next) = next {
                self.current = Some(next);
            }
        }
        self.original.recheck()
    }
}

struct Execution<'a> {
    request: FileRewrite<'a>,
    input: &'a Source,
    range: Range<u64>,
    base: u64,
}

impl Execution<'_> {
    fn stage(
        &self,
        baseline: &Source,
        dest: Backing<'_>,
        matched: impl FnMut(RewriteBatch) -> io::Result<()>,
    ) -> Result<(u64, Option<Source>)> {
        let mut stage = Stage::new(self.input, baseline, dest);
        let matches = self.request.write_observed(
            self.input.file.try_clone()?,
            self.input.origin,
            self.input.len,
            self.range.clone(),
            self.base,
            |piece| stage.piece(piece),
            matched,
        )?;
        Ok((matches, stage.finish()?))
    }

    fn publish(
        &self,
        original: &Source,
        edit: Option<&EditFile>,
        dest: &Destination,
        out: &mut dyn Write,
    ) -> Result<()> {
        if let Some(edit) = edit {
            self.stage(original, Backing::Original(edit), |_| Ok(()))?;
        } else {
            let path = dest
                .output
                .as_deref()
                .context("missing rewrite destination")?;
            if files::stdin_path(path) {
                let mut file = tempfile::tempfile()?;
                self.stage(self.input, Backing::Output(&file), |_| Ok(()))?;
                original.recheck()?;
                file.rewind()?;
                io::copy(&mut file, out)?;
            } else {
                files::named_output_checked(
                    path,
                    original.permissions.clone(),
                    |file, _| {
                        self.stage(self.input, Backing::Output(file), |_| Ok(()))?;
                        Ok(true)
                    },
                    || original.recheck(),
                )?;
            }
        }
        Ok(())
    }
}
