//! File-backed execution of a single compiled rule. All matching coordinates
//! refer to the original input. Emission advances a separate output cursor.
use std::{collections::BTreeMap, fs::File, io, ops::Range};

use super::{CompiledRulePlan, RuleBindingValue, TargetFacts};
use crate::{
    BindingValue, BsedError, BsedWorkCharge, CandidateEvidence, Cardinality, CompiledRule,
    GuardedRewriteError, MatchNoneEvidence, Runtime, State, WidthPolicy, add_external,
    guarded_rewriting::{emit_into, select_arm},
    pattern_library::ScanLayout,
    scan_filter::StartFilter,
    syntax::{Atom, Emission, Repetition, RuleBody},
};

mod boundaries;
mod input;
mod states;
pub(crate) use boundaries::Boundaries;
pub(crate) use input::{FileCaptures, FileInput, FileSpan, read_error};
pub(crate) use states::{Priority, States};

/// One consecutive piece of the rewritten file. Input ranges are logical
/// offsets relative to the supplied file origin; byte slices live for the callback.
pub enum RewritePiece<'a> {
    Input(Range<u64>),
    Bytes(&'a [u8]),
    /// Repeated consecutive fixed replacements.
    Repeat(&'a [u8], u64),
}

/// A completed emission in this stage's input and output coordinates. A batch
/// groups adjacent matches of uniform input width and uniform output width.
pub struct RewriteBatch {
    pub input: Range<u64>,
    pub output: Range<u64>,
    pub count: u64,
    pub arm: Option<u64>,
}

/// Parameters of a file rewrite. The receiver of its pieces must stage them
/// until the entire scan and its cardinality and overlap checks succeed.
pub struct FileRewrite<'a> {
    pub rule: &'a CompiledRule,
    pub expected: Cardinality,
    pub width: WidthPolicy,
    pub parameters: &'a BTreeMap<String, RuleBindingValue>,
    pub target: Option<&'a TargetFacts>,
    pub code_start: Option<u64>,
    pub resolver: Option<&'a dyn crate::relocation::RelocationResolver>,
}

impl FileRewrite<'_> {
    pub fn write(
        &self,
        file: File,
        origin: u64,
        length: u64,
        range: Range<u64>,
        output: impl FnMut(RewritePiece<'_>) -> io::Result<()>,
    ) -> Result<(), GuardedRewriteError> {
        self.write_observed(file, origin, length, range, 0, output, |_| Ok(()))
            .map(|_| ())
    }

    /// Report source and replacement ranges as soon as they have been emitted.
    /// Both callbacks are provisional until the complete rule succeeds.
    pub fn write_observed(
        &self,
        file: File,
        origin: u64,
        length: u64,
        range: Range<u64>,
        relocation_base: u64,
        mut output: impl FnMut(RewritePiece<'_>) -> io::Result<()>,
        mut matched: impl FnMut(RewriteBatch) -> io::Result<()>,
    ) -> Result<u64, GuardedRewriteError> {
        let compiled = self.rule;
        if compiled.owner != self.expected.owner() {
            return Err(BsedError::ForeignEngine.into());
        }
        compiled.validate_bindings(self.parameters, self.target)?;
        if range.end > length || range.start > range.end || origin.checked_add(length).is_none() {
            return Err(BsedError::Range.into());
        }
        let len = usize::try_from(length).map_err(|_| BsedError::Range)?;
        let input = FileInput::new(file, origin, len);
        let range = range.start as usize..range.end as usize;
        let layout = ScanLayout::default();
        let rule = &compiled.rule;
        let expressions = match &compiled.expressions {
            CompiledRulePlan::Emission(plan)
            | CompiledRulePlan::Relocation {
                expressions: plan, ..
            } => plan,
            CompiledRulePlan::Guarded(plan) => &plan.base,
        };
        let bindings: BTreeMap<String, BindingValue> = self
            .parameters
            .iter()
            .map(|(k, v)| (k.clone(), v.as_matcher_binding()))
            .collect();
        let proportional_steps = compiled.limits.matcher_steps == crate::PROPORTIONAL_LIMIT;
        let limits = compiled.limits.resolved_for(
            range.len() as u64,
            crate::scan_filter::pattern_weight(&rule.pattern, &compiled.library, range.len()),
        );
        for (name, required, configured) in [
            ("input_bytes", length, limits.input_bytes),
            ("scan_bytes", range.len() as u64, limits.scan_bytes),
        ] {
            if required > configured {
                return Err(BsedError::ResourceLimit {
                    name,
                    required,
                    configured,
                }
                .into());
            }
        }
        if let RuleBody::Guarded { arms } = &rule.body
            && arms.len() as u64 > limits.guarded_arms
        {
            return Err(BsedError::ResourceLimit {
                name: "guarded_arms",
                required: arms.len() as u64,
                configured: limits.guarded_arms,
            }
            .into());
        }
        let boundaries = self
            .code_start
            .map(|anchor| {
                let arch = compiled.schema.assembly_arch().ok_or_else(|| {
                    BsedError::Evaluation("missing instruction architecture".into())
                })?;
                Boundaries::build(&input, arch, anchor, range.clone())
            })
            .transpose()?;
        let mut runtime = Runtime {
            layout: &layout,
            library: &compiled.library,
            expressions,
            file: Some(&input),
            input: &[],
            boundary_file: boundaries.as_ref(),
            region_start: range.start,
            region_end: range.end,
            limits,
            charge: BsedWorkCharge::default(),
            boundary_branches: 0,
            boundary_branch_limit: if proportional_steps {
                crate::pattern_library::DEFAULT_BOUNDARY_BRANCH_LIMIT
            } else {
                limits.matcher_steps
            },
            cumulative_backtrack: 0,
            cumulative_backtrack_limit: if proportional_steps {
                crate::pattern_library::DEFAULT_CUMULATIVE_BACKTRACK_LIMIT
            } else {
                limits.matcher_steps
            },
            repeat_depth: 0,
            active_range_depth: 0,
            in_assertion: 0,
            range_splits: 0,
            boundary_alt_overlaps: 0,
            scan_step_rem: 0,
            scan_split_rem: 0,
            monotonic_scan_bytes: 0,
            monotonic_scan_allowance: ((range.end.saturating_sub(range.start)) as u64)
                .max(65_536)
                .saturating_mul(4),
            run_cache: Default::default(),
            search_cache: Default::default(),
            follow_cache: Default::default(),
            target: self.target,
            schema: Some(&compiled.schema),
        };
        let mut scan = Starts::new(&input, &rule.pattern, &compiled.library, range.clone());
        let (mut previous, mut output_end, mut count) = (0..0u64, 0u64, 0u64);
        let (mut overlap, mut emission_error, mut digest) = (None, None, None);
        let mut guard_evaluations = 0;
        let mut emit_buf = Vec::new();
        let alignment = crate::pattern_library::start_alignment(&rule.pattern);
        let fixed = match rule.pattern.alternatives.as_slice() {
            [seq] if rule.predicate.is_none() => match seq.as_slice() {
                [term] if term.capture.is_none() && term.repetition == Repetition::Once => {
                    match &term.atom {
                        Atom::Bytes(atoms) => Some(atoms.as_slice()),
                        _ => None,
                    }
                }
                _ => None,
            },
            _ => None,
        };
        let repeated = match (&rule.body, fixed, self.code_start) {
            (RuleBody::Emission { emission }, Some([atom]), None) => match emission.as_slice() {
                [Emission::Bytes(bytes)] => Some((*atom, bytes.as_slice())),
                [] => Some((*atom, &[][..])),
                _ => None,
            },
            _ => None,
        };
        let single_asm_prog = match rule.pattern.alternatives.as_slice() {
            [seq] if rule.predicate.is_none() && bindings.is_empty() => match seq.as_slice() {
                [term] if term.capture.is_none() && term.repetition == Repetition::Once => {
                    match &term.atom {
                        Atom::Assembly {
                            program: Some(program),
                            ..
                        } => Some(program),
                        _ => None,
                    }
                }
                _ => None,
            },
            _ => None,
        };
        let single_asm = single_asm_prog.and_then(|p| p.compiled_fast().ok());
        let direct_asm_rw = match (single_asm_prog, &rule.body, &compiled.expressions) {
            (Some(match_prog), RuleBody::Emission { emission }, CompiledRulePlan::Emission(_)) => {
                match emission.as_slice() {
                    [
                        Emission::Assembly {
                            program: Some(emit_prog),
                            ..
                        },
                    ] => match_prog.compiled_direct_rewrite(emit_prog),
                    _ => None,
                }
            }
            _ => None,
        };
        let filter_disabled = crate::scan_filter::disabled();
        let mut fast_bound = Vec::new();
        let mut fast_state = State::at(0);
        while let Some(at) = scan.next()? {
            if !at.is_multiple_of(alignment) || !runtime.admits(at)? {
                continue;
            }
            let owned_state;
            let (state_ref, amount);
            let mut direct_emitted = false;
            if let Some(atoms) = fixed {
                if atoms.len() > range.end - at
                    || !input.bytes(at, atoms.len(), |b| {
                        crate::match_bytes(atoms, b, 0, b.len())
                    })?
                {
                    continue;
                }
                let amt = if let Some((atom, _)) = repeated {
                    scan.run(at, atom)?
                } else {
                    1
                };
                runtime.add("matcher_steps", amt.saturating_mul(2))?;
                runtime.add("candidates", amt)?;
                runtime.add("items", amt)?;
                owned_state = Some(State::at(at + atoms.len()));
                state_ref = owned_state.as_ref().unwrap();
                amount = amt;
            } else if let Some(fast) = &single_asm {
                let avail = (range.end - at).min(64);
                if avail == 0 {
                    continue;
                }
                let width = if let Some(direct) = &direct_asm_rw {
                    input.bytes(at, avail, |b| {
                        crate::assembly::count_attempt();
                        if !filter_disabled && !fast.could_match(b) {
                            return None;
                        }
                        crate::assembly::count_template_match();
                        let w = direct.match_raw(b, &mut fast_bound)?;
                        emit_buf.clear();
                        if direct.try_emit_direct(&fast_bound, &mut emit_buf).is_some()
                            && (self.width != WidthPolicy::Preserve || emit_buf.len() == w)
                        {
                            direct_emitted = true;
                            return Some(w);
                        }
                        // Fallback: populate captures for general class conversion / NOP fill / error path.
                        fast.match_into_captures(
                            b,
                            0,
                            b.len(),
                            at as u64,
                            at as u64,
                            &mut fast_bound,
                            &mut fast_state.captures,
                        )
                    })?
                } else {
                    input.bytes(at, avail, |b| {
                        crate::assembly::count_attempt();
                        if !filter_disabled && !fast.could_match(b) {
                            return None;
                        }
                        crate::assembly::count_template_match();
                        fast.match_into_captures(
                            b,
                            0,
                            b.len(),
                            at as u64,
                            at as u64,
                            &mut fast_bound,
                            &mut fast_state.captures,
                        )
                    })?
                };
                let Some(width) = width else {
                    continue;
                };
                let match_end = at + width;
                if !runtime.admits(match_end)? {
                    continue;
                }
                let n_caps = if direct_emitted {
                    direct_asm_rw.as_ref().unwrap().match_hole_count() as u64
                } else {
                    fast_state.captures.len() as u64
                };
                if n_caps > 0 {
                    runtime.add("capture_bytes", (width as u64).saturating_mul(n_caps))?;
                    runtime.add("items", n_caps)?;
                }
                runtime.add("candidates", 1)?;
                runtime.add("items", 1)?;
                fast_state.cursor = match_end;
                state_ref = &fast_state;
                amount = 1;
            } else {
                input.histories.reset();
                let Some(s) = runtime.candidate(rule, at, &bindings)? else {
                    continue;
                };
                owned_state = Some(s);
                state_ref = owned_state.as_ref().unwrap();
                amount = 1;
            }
            let state = state_ref;
            count = count.checked_add(amount).ok_or(BsedError::Range)?;
            let end = (state.cursor as u64)
                .checked_add(amount - 1)
                .ok_or(BsedError::Range)?;
            let candidate = at as u64..end;
            if candidate.start < previous.end && overlap.is_none() {
                overlap = Some(BsedError::EditOverlap {
                    first_start: previous.start,
                    first_end: previous.end,
                    second_start: candidate.start,
                    second_end: candidate.end,
                });
            }
            if overlap.is_none() && emission_error.is_none() {
                let result = (|| {
                    let output_start = output_end
                        .checked_add(candidate.start - previous.end)
                        .ok_or(BsedError::Range)?;
                    if previous.end < candidate.start {
                        output(RewritePiece::Input(previous.end..candidate.start))
                            .map_err(read_error)?;
                    }
                    let (after, arm) = if direct_emitted {
                        let original = candidate.end - candidate.start;
                        let n = emit_buf.len() as u64;
                        add_external(
                            &mut runtime.charge.emitted_bytes,
                            limits.emitted_bytes,
                            "emitted_bytes",
                            n,
                        )?;
                        add_external(
                            &mut runtime.charge.output_growth_bytes,
                            limits.output_growth_bytes,
                            "output_growth_bytes",
                            n.saturating_sub(original),
                        )?;
                        output(RewritePiece::Bytes(&emit_buf)).map_err(read_error)?;
                        (n, None)
                    } else if let Some((_, bytes)) = repeated {
                        let width = bytes.len() as u64;
                        if self.width == WidthPolicy::Preserve && width != 1 {
                            return Err(BsedError::ReplacementSize {
                                start: at as u64,
                                expected: 1,
                                actual: width,
                            }
                            .into());
                        }
                        let n = width.checked_mul(amount).ok_or(BsedError::Range)?;
                        add_external(
                            &mut runtime.charge.emitted_bytes,
                            limits.emitted_bytes,
                            "emitted_bytes",
                            n,
                        )?;
                        add_external(
                            &mut runtime.charge.output_growth_bytes,
                            limits.output_growth_bytes,
                            "output_growth_bytes",
                            n.saturating_sub(amount),
                        )?;
                        output(RewritePiece::Repeat(bytes, amount)).map_err(read_error)?;
                        (n, None)
                    } else {
                        self.emit_candidate(
                            state,
                            candidate.clone(),
                            output_start,
                            relocation_base,
                            &mut runtime,
                            &bindings,
                            &input,
                            &mut digest,
                            &mut guard_evaluations,
                            &mut emit_buf,
                            &mut output,
                        )?
                    };
                    output_end = output_start.checked_add(after).ok_or(BsedError::Range)?;
                    matched(RewriteBatch {
                        input: candidate.clone(),
                        output: output_start..output_end,
                        count: amount,
                        arm,
                    })
                    .map_err(read_error)?;
                    Ok(())
                })();
                if let Err(err) = result {
                    // Abort immediately on fatal file/output I/O errors (e.g. ENOSPC)
                    // rather than scanning the rest of the file and masking them behind
                    // CardinalityMismatch.
                    if matches!(
                        &err,
                        GuardedRewriteError::Core(BsedError::Evaluation(msg))
                            if msg.starts_with("file rewrite I/O:")
                    ) {
                        return Err(err);
                    }
                    emission_error = Some(err);
                }
            }
            previous = candidate;
        }
        if !self.expected.admits(count) {
            let minimum = self.expected.minimum();
            let maximum = self.expected.maximum();
            return Err(if count == 0 {
                BsedError::MatchNone {
                    minimum,
                    maximum,
                    evidence: Box::new(MatchNoneEvidence {
                        region_start: range.start as u64,
                        region_end: range.end as u64,
                        partials: vec![],
                        first_terms: vec![],
                        scanned_boundaries: 0,
                        total_boundaries: (range.len() as u64).saturating_add(1),
                        nearest_fixed_run: None,
                    }),
                }
            } else {
                BsedError::CardinalityMismatch {
                    minimum,
                    maximum,
                    actual: count,
                    evidence: Box::new(CandidateEvidence {
                        region_start: range.start as u64,
                        region_end: range.end as u64,
                        total: count,
                        ..Default::default()
                    }),
                }
            }
            .into());
        }
        if let Some(e) = overlap {
            return Err(e.into());
        }
        if let Some(e) = emission_error {
            return Err(e);
        }
        output_end
            .checked_add(length - previous.end)
            .ok_or(BsedError::Range)?;
        if previous.end < length {
            output(RewritePiece::Input(previous.end..length)).map_err(read_error)?;
        }
        Ok(count)
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_candidate(
        &self,
        state: &State,
        candidate: Range<u64>,
        at: u64,
        relocation_base: u64,
        runtime: &mut Runtime<'_>,
        bindings: &BTreeMap<String, BindingValue>,
        input: &FileInput,
        digest: &mut Option<String>,
        guard_evaluations: &mut u64,
        emit_buf: &mut Vec<u8>,
        output: &mut impl FnMut(RewritePiece<'_>) -> io::Result<()>,
    ) -> Result<(u64, Option<u64>), GuardedRewriteError> {
        let rule = self.rule;
        let region = runtime.region_for(state);
        let original = candidate.end - candidate.start;
        let mut n = 0u64;
        let mut emission = None;
        let mut arm = None;
        match (&rule.rule.body, &rule.expressions) {
            (RuleBody::Emission { emission: items }, CompiledRulePlan::Emission(plan)) => {
                emission = Some((items, plan))
            }
            (RuleBody::Guarded { arms }, CompiledRulePlan::Guarded(plan)) => {
                let index = select_arm(
                    candidate.start,
                    &state.captures,
                    bindings,
                    region,
                    self.target,
                    Some(&rule.schema),
                    plan,
                    guard_evaluations,
                    runtime.limits,
                )?;
                arm = Some(index as u64);
                emission = Some((&arms[index].emission, &plan.arms[index]));
            }
            (_, CompiledRulePlan::Relocation { program, .. }) => {
                if digest.is_none() {
                    use sha2::{Digest, Sha256};
                    let mut hasher = Sha256::new();
                    use std::io::Read;
                    let mut reader = input.reader(0..input.len);
                    let mut chunk = vec![0; input::BLOCK];
                    loop {
                        let n = reader.read(&mut chunk).map_err(read_error)?;
                        if n == 0 {
                            break;
                        }
                        hasher.update(&chunk[..n]);
                    }
                    *digest = Some(hex::encode(hasher.finalize()));
                }
                let relocated = program
                    .emit(
                        digest.as_ref().unwrap(),
                        relocation_base.checked_add(at).ok_or(BsedError::Range)?,
                        self.resolver,
                    )
                    .map_err(|e| BsedError::Relocation {
                        error: Box::new(e),
                        location: None,
                    })?;
                n = relocated.bytes.len() as u64;
                output(RewritePiece::Bytes(&relocated.bytes)).map_err(read_error)?;
            }
            _ => return Err(BsedError::Range.into()),
        }
        if let Some((items, plan)) = emission {
            for item in items {
                let length = if let Emission::Capture(name) = item
                    && let Some(span) = state
                        .file_captures
                        .bytes
                        .get(name.strip_suffix(".bytes").unwrap_or(name))
                {
                    let start = span.at - input.origin;
                    output(RewritePiece::Input(start..start + span.len as u64))
                        .map_err(read_error)?;
                    span.len as u64
                } else if let Emission::Bytes(bytes) = item {
                    output(RewritePiece::Bytes(bytes)).map_err(read_error)?;
                    bytes.len() as u64
                } else {
                    emit_buf.clear();
                    emit_into(
                        std::slice::from_ref(item),
                        &state.captures,
                        bindings,
                        region,
                        relocation_base
                            .checked_add(at)
                            .and_then(|v| v.checked_add(n))
                            .ok_or(BsedError::Range)?,
                        self.target,
                        Some(&rule.schema),
                        plan,
                        emit_buf,
                    )?;
                    output(RewritePiece::Bytes(emit_buf)).map_err(read_error)?;
                    emit_buf.len() as u64
                };
                n = n.checked_add(length).ok_or(BsedError::Range)?;
            }
            if self.width == WidthPolicy::Preserve
                && n < original
                && let Some(arch) = items.iter().find_map(|item| match item {
                    Emission::Assembly { architecture, .. } => Some(architecture),
                    _ => None,
                })
            {
                // A multiple of both A64's 4 bytes and x86's longest canonical NOP.
                const FILL_BLOCK: usize = 36 * 1024;
                let remaining = original - n;
                let block =
                    crate::canonical_nop_fill(arch, remaining.min(FILL_BLOCK as u64) as usize)?;
                let mut left = remaining;
                while left >= block.len() as u64 {
                    output(RewritePiece::Bytes(&block)).map_err(read_error)?;
                    left -= block.len() as u64;
                }
                if left > 0 {
                    output(RewritePiece::Bytes(&crate::canonical_nop_fill(
                        arch,
                        left as usize,
                    )?))
                    .map_err(read_error)?;
                }
                n = original;
            }
        }
        add_external(
            &mut runtime.charge.emitted_bytes,
            runtime.limits.emitted_bytes,
            "emitted_bytes",
            n,
        )?;
        add_external(
            &mut runtime.charge.output_growth_bytes,
            runtime.limits.output_growth_bytes,
            "output_growth_bytes",
            n.saturating_sub(original),
        )?;
        if self.width == WidthPolicy::Preserve && n != original {
            return Err(BsedError::ReplacementSize {
                start: candidate.start,
                expected: original,
                actual: n,
            }
            .into());
        }
        Ok((n, arm))
    }
}

struct Starts<'a> {
    input: &'a FileInput,
    filter: StartFilter,
    cursor: usize,
    end: usize,
    extent: Range<usize>,
    halo: Option<usize>,
    anchored: bool,
    done: bool,
    allocated: Range<usize>,
}
impl<'a> Starts<'a> {
    fn new(
        input: &'a FileInput,
        pattern: &crate::syntax::Pattern,
        library: &crate::PatternLibrary,
        range: Range<usize>,
    ) -> Self {
        let filter = StartFilter::of(pattern, library);
        let halo = if filter.first_in_block(&[0]).is_none() {
            Some(0)
        } else {
            pattern
                .alternatives
                .iter()
                .map(|seq| {
                    let first = seq.first()?;
                    if first.repetition != Repetition::Once {
                        return None;
                    }
                    match &first.atom {
                        Atom::Bytes(atoms) => atoms.iter().position(|a| !a.matches(0)),
                        Atom::Assembly {
                            program: Some(p), ..
                        } if !p.could_match(&[0; 64], 0) => Some(63),
                        _ => None,
                    }
                })
                .collect::<Option<Vec<_>>>()
                .and_then(|halos| halos.into_iter().max())
        };
        let anchored = pattern.alternatives.iter().all(|s| {
            s.first().is_some_and(|t| {
                matches!(t.atom, Atom::AnchorStart) && matches!(t.repetition, Repetition::Once)
            })
        });
        Self {
            input,
            filter,
            cursor: range.start,
            end: range.end,
            extent: 0..0,
            halo,
            anchored,
            done: false,
            allocated: 0..0,
        }
    }
    // Consecutive matches of one byte are disjoint and can share one emission.
    fn run(&mut self, at: usize, atom: crate::syntax::ByteAtom) -> Result<u64, BsedError> {
        let end = if atom.matches(0) {
            if at >= self.allocated.end {
                self.allocated = self
                    .input
                    .extent(at..self.end)?
                    .unwrap_or(self.end..self.end);
            }
            if at < self.allocated.start {
                self.allocated.start
            } else {
                self.allocated
                    .end
                    .min(at.saturating_add(input::BLOCK - at % input::BLOCK))
            }
        } else {
            self.end
                .min(at.saturating_add(input::BLOCK - at % input::BLOCK))
        };
        self.cursor = if at < self.allocated.start && atom.matches(0) {
            end
        } else {
            at + self.input.bytes(at, end - at, |b| {
                b.iter().position(|v| !atom.matches(*v)).unwrap_or(b.len())
            })?
        };
        Ok((self.cursor - at) as u64)
    }
    fn next(&mut self) -> Result<Option<usize>, BsedError> {
        if self.done {
            return Ok(None);
        }
        if self.anchored {
            self.done = true;
            return Ok(Some(self.cursor));
        }
        while self.cursor < self.end {
            if self.cursor >= self.extent.end {
                self.extent = if let Some(halo) = self.halo {
                    let Some(r) = self.input.extent(self.cursor..self.end)? else {
                        self.cursor = self.end;
                        break;
                    };
                    self.cursor = self.cursor.max(r.start.saturating_sub(halo));
                    self.cursor..r.end
                } else {
                    self.cursor..self.end
                };
            }
            // Use stable page boundaries so repeated small hits reuse the cached page.
            let n = (self.extent.end - self.cursor).min(input::BLOCK - self.cursor % input::BLOCK);
            let next = self
                .input
                .bytes(self.cursor, n, |b| self.filter.first_in_block(b))?;
            if let Some(delta) = next {
                self.cursor += delta + 1;
                return Ok(Some(self.cursor - 1));
            }
            self.cursor += n;
        }
        self.done = true;
        Ok(self.filter.accepts_eof().then_some(self.end))
    }
}
