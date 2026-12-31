//! Rewrite request.

use super::{
    Arc, BTreeMap, BTreeSet, BindingValue, BsedEngine, BsedError, BsedWorkCharge,
    CandidateCoordinates, Cardinality, CompiledPattern, CompiledRule, CompiledRulePlan,
    CoordinateMap, GuardedRewriteError, GuardedWorkCharge, MatchExecution, MatchRecord,
    PatternParameterType, RuleBindingValue, TargetFacts, WidthPolicy,
    match_rule_with_target_compiled, rewrite_guarded_rule_compiled,
    rewrite_rule_with_target_compiled, scan_match_page_with_target_compiled, source_error,
    validate_rule_binding, validate_text,
};

impl BsedEngine {
    /// Zero-allocation-per-match variant of [`Self::rewrite_guarded`] returning
    /// only `(matched_count, output_bytes)` without materializing `Candidate` or
    /// `GuardedRewriteEdit` vectors.
    pub fn rewrite_guarded_bytes(
        &self,
        request: &GuardedRewriteRequest,
    ) -> Result<(usize, Vec<u8>), GuardedRewriteError> {
        self.owns(request.owner)?;
        if request.rule.target_schema.is_some() != request.target.is_some() {
            return Err(source_error(
                "guarded rewrite target facts must be present exactly when the rule has a target schema",
            )
            .into());
        }
        if let (Some(schema), Some(target)) = (&request.rule.target_schema, &request.target) {
            self.owns(target.owner)?;
            if target.schema.identity != schema.identity {
                return Err(source_error("guarded rewrite target schema identity mismatch").into());
            }
        }
        let CompiledRulePlan::Guarded(expressions) = &request.rule.expressions else {
            return Err(source_error("guarded rewrite requires a guarded compiled rule").into());
        };
        let arms = crate::guarded_arms(&request.rule.rule)?;
        let guarded_arms_count = u64::try_from(arms.len()).unwrap_or(u64::MAX);
        if guarded_arms_count > self.inner.limits.guarded_arms {
            return Err(BsedError::ResourceLimit {
                name: "guarded_arms",
                configured: self.inner.limits.guarded_arms,
                required: guarded_arms_count,
            }
            .into());
        }
        let input = request.region.snapshot.bytes();
        let region_start = request.region.range.start as usize;
        let region_end = request.region.range.end as usize;
        let layout = &request.region.layout;
        let region_origin = layout.region_start(region_start);
        let limits = self.inner.limits;
        let mut output = Vec::with_capacity(input.len());
        let mut emit_buf = Vec::new();
        let mut input_end: usize = 0;
        let mut count: u64 = 0;
        let mut prev_end: u64 = 0;
        let mut prev_start: u64 = 0;
        let mut emitted_bytes: u64 = 0;
        let mut output_growth_bytes: u64 = 0;
        let mut guard_evaluations: u64 = 0;
        let mut deferred_err: Option<GuardedRewriteError> = None;

        crate::scan_region_visit_with_target_compiled(
            &request.rule.rule,
            &request.rule.library,
            input,
            region_start,
            region_end,
            region_start,
            None,
            None,
            &request.parameters,
            limits,
            request.target.as_ref(),
            Some(&request.rule.schema),
            &expressions.base,
            layout,
            None,
            |boundary, cursor, captures| {
                let start_u64 = boundary as u64;
                let end_u64 = cursor as u64;
                count += 1;
                if deferred_err.is_some() {
                    return Ok(true);
                }
                if count > 1 && prev_end > start_u64 {
                    deferred_err = Some(
                        BsedError::EditOverlap {
                            first_start: prev_start,
                            first_end: prev_end,
                            second_start: start_u64,
                            second_end: end_u64,
                        }
                        .into(),
                    );
                    return Ok(true);
                }
                let arm_index = match crate::guarded_rewriting::select_arm(
                    start_u64,
                    captures,
                    &request.parameters,
                    region_origin,
                    request.target.as_ref(),
                    Some(&request.rule.schema),
                    expressions,
                    &mut guard_evaluations,
                    limits,
                ) {
                    Ok(idx) => idx,
                    Err(err) => {
                        deferred_err = Some(err);
                        return Ok(true);
                    }
                };
                if u64::try_from(arm_index).is_err() {
                    deferred_err = Some(
                        BsedError::ResourceLimit {
                            name: "items",
                            configured: limits.items,
                            required: u64::MAX,
                        }
                        .into(),
                    );
                    return Ok(true);
                }
                output.extend_from_slice(&input[input_end..boundary]);
                let output_start = output.len() as u64;
                let arm = &arms[arm_index];
                emit_buf.clear();
                let at = match layout.origin.checked_add(output_start) {
                    Some(v) => v,
                    None => {
                        deferred_err = Some(BsedError::Range.into());
                        return Ok(true);
                    }
                };
                if let Err(err) = crate::guarded_rewriting::emit_into(
                    &arm.emission,
                    captures,
                    &request.parameters,
                    region_origin,
                    at,
                    request.target.as_ref(),
                    Some(&request.rule.schema),
                    &expressions.arms[arm_index],
                    &mut emit_buf,
                ) {
                    deferred_err = Some(err.into());
                    return Ok(true);
                }
                let orig_len = cursor - boundary;
                if matches!(request.width_policy, WidthPolicy::Preserve)
                    && emit_buf.len() < orig_len
                    && let Some(arch) = arm.emission.iter().find_map(|item| match item {
                        crate::syntax::Emission::Assembly { architecture, .. } => {
                            Some(architecture.as_str())
                        }
                        _ => None,
                    })
                {
                    match crate::assembly::Architecture::parse(arch)
                        .and_then(|a| crate::assembly::fill(a, orig_len - emit_buf.len()))
                    {
                        Ok(padding) => emit_buf.extend_from_slice(&padding),
                        Err(err) => {
                            deferred_err = Some(BsedError::Evaluation(err.to_string()).into());
                            return Ok(true);
                        }
                    }
                }
                if let Err(err) = crate::add_external(
                    &mut emitted_bytes,
                    limits.emitted_bytes,
                    "emitted_bytes",
                    emit_buf.len() as u64,
                ) {
                    deferred_err = Some(err.into());
                    return Ok(true);
                }
                if matches!(request.width_policy, WidthPolicy::Preserve)
                    && emit_buf.len() != orig_len
                {
                    deferred_err = Some(
                        BsedError::ReplacementSize {
                            start: start_u64,
                            expected: orig_len as u64,
                            actual: emit_buf.len() as u64,
                        }
                        .into(),
                    );
                    return Ok(true);
                }
                if let Err(err) = crate::add_external(
                    &mut output_growth_bytes,
                    limits.output_growth_bytes,
                    "output_growth_bytes",
                    (emit_buf.len() as u64).saturating_sub(orig_len as u64),
                ) {
                    deferred_err = Some(err.into());
                    return Ok(true);
                }
                output.extend_from_slice(&emit_buf);
                input_end = cursor;
                prev_start = start_u64;
                prev_end = end_u64;
                Ok(true)
            },
        )?;
        if !request.expected.admits(count) {
            return Err(self.rewrite_guarded(request).unwrap_err());
        }
        if let Some(err) = deferred_err {
            return Err(err);
        }
        output.extend_from_slice(&input[input_end..]);
        Ok((count as usize, output))
    }

    /// Execute one compiled guarded rewrite against an immutable snapshot.
    pub fn rewrite_guarded(
        &self,
        request: &GuardedRewriteRequest,
    ) -> Result<GuardedRewriteResult, GuardedRewriteError> {
        self.owns(request.owner)?;
        if request.rule.target_schema.is_some() != request.target.is_some() {
            return Err(source_error(
                "guarded rewrite target facts must be present exactly when the rule has a target schema",
            )
            .into());
        }
        if let (Some(schema), Some(target)) = (&request.rule.target_schema, &request.target) {
            self.owns(target.owner)?;
            if target.schema.identity != schema.identity {
                return Err(source_error("guarded rewrite target schema identity mismatch").into());
            }
        }
        let CompiledRulePlan::Guarded(expressions) = &request.rule.expressions else {
            return Err(source_error("guarded rewrite requires a guarded compiled rule").into());
        };
        let execution = crate::guarded_rewriting::rewrite_guarded_rule_in(
            &request.rule.rule,
            &request.rule.library,
            request.region.snapshot.bytes(),
            request.region.range.start as usize,
            request.region.range.end as usize,
            request.expected,
            request.width_policy,
            &request.parameters,
            self.inner.limits,
            request.target.as_ref(),
            Some(&request.rule.schema),
            expressions,
            &request.region.layout,
        )?;
        let changed = !execution.edits.is_empty();
        let candidates = build_candidates(&request.region, &execution.matches)?;
        let mut edits = Vec::with_capacity(execution.edits.len());
        for (index, guarded) in execution.edits.iter().enumerate() {
            let candidate_index = execution
                .matches
                .binary_search_by_key(
                    &(guarded.edit.file_start, guarded.edit.before.len() as u64),
                    |candidate| (candidate.file_offset, candidate.length),
                )
                .ok()
                .ok_or_else(|| source_error("guarded edit has no corresponding candidate"))?;
            let before = request.region.snapshot.slice(ByteRange::new(
                guarded.edit.file_start,
                guarded
                    .edit
                    .file_start
                    .checked_add(guarded.edit.before.len() as u64)
                    .ok_or(BsedError::Range)?,
            )?)?;
            edits.push(GuardedRewriteEdit {
                index: index as u64,
                arm_index: guarded.arm_index,
                candidate_index: candidate_index as u64,
                candidate: candidates[candidate_index].clone(),
                before,
                after: self.snapshot(guarded.edit.after.clone())?,
            });
        }
        Ok(GuardedRewriteResult {
            input: request.region.snapshot.clone(),
            region: request.region.clone(),
            expected: request.expected,
            width_policy: request.width_policy,
            candidates,
            selected_arms: execution.selected_arms,
            edits,
            output: self.snapshot(execution.output)?,
            changed,
            charge: execution.charge,
        })
    }
}

impl BsedEngine {
    pub fn r#match(&self, request: &MatchRequest) -> Result<MatchResult, BsedError> {
        self.owns(request.owner)?;
        let execution = match_rule_with_target_compiled(
            &request.pattern.rule,
            &request.pattern.library,
            request.region.snapshot.bytes(),
            request.region.range.start as usize,
            request.region.range.end as usize,
            request.expected,
            &request.parameters,
            self.inner.limits,
            None,
            None,
            &request.pattern.expressions,
            &request.region.layout,
        )?;
        MatchResult::new(request.region.clone(), request.expected, execution)
    }

    /// Scan a bounded number of starting byte boundaries in the original
    /// region, preserving cross-boundary matches and global candidate IDs.
    pub fn match_page(
        &self,
        request: &MatchRequest,
        first_boundary: Option<u64>,
        max_boundaries: u64,
        max_candidates: u32,
        ordinal: u64,
    ) -> Result<MatchPage, BsedError> {
        self.owns(request.owner)?;
        if max_boundaries == 0 || max_candidates == 0 {
            return Err(BsedError::Range);
        }
        let first = first_boundary.unwrap_or(request.region.range.start);
        let first = usize::try_from(first).map_err(|_| BsedError::Range)?;
        let (execution, next) = scan_match_page_with_target_compiled(
            &request.pattern.rule,
            &request.pattern.library,
            request.region.snapshot.bytes(),
            usize::try_from(request.region.range.start).map_err(|_| BsedError::Range)?,
            usize::try_from(request.region.range.end).map_err(|_| BsedError::Range)?,
            first,
            Some(usize::try_from(max_boundaries).unwrap_or(usize::MAX)),
            Some(max_candidates as usize),
            &request.parameters,
            self.inner.limits,
            None,
            None,
            &request.pattern.expressions,
            &request.region.layout,
            Some(&request.budget),
        )?;
        let scanned_boundaries = execution.charge.scan_bytes;
        let mut candidates = build_candidates(&request.region, &execution.matches)?;
        for candidate in &mut candidates {
            candidate.index = ordinal
                .checked_add(candidate.index)
                .ok_or(BsedError::Range)?;
        }
        Ok(MatchPage {
            candidates,
            next_boundary: next.map(|value| value as u64),
            scanned_boundaries,
        })
    }

    /// Stream matches in `request` directly via borrowed zero-allocation
    /// [`MatchVisit`] views without materializing `Candidate` vectors or
    /// `BTreeMap` capture trees. Returning `Ok(false)` from `on_match` stops
    /// scanning immediately.
    pub fn visit_matches(
        &self,
        request: &MatchRequest,
        mut on_match: impl FnMut(MatchVisit<'_>) -> Result<bool, BsedError>,
    ) -> Result<u64, BsedError> {
        self.owns(request.owner)?;
        let region_start =
            usize::try_from(request.region.range.start).map_err(|_| BsedError::Range)?;
        let region_end = usize::try_from(request.region.range.end).map_err(|_| BsedError::Range)?;
        let bytes = request.region.snapshot.bytes();
        let region_file_start = request
            .region
            .layout
            .region_origin
            .unwrap_or(request.region.layout.origin + request.region.range.start);
        let (charge, _) = crate::scan_region_visit_with_target_compiled(
            &request.pattern.rule,
            &request.pattern.library,
            bytes,
            region_start,
            region_end,
            region_start,
            None,
            None,
            &request.parameters,
            self.inner.limits,
            None,
            None,
            &request.pattern.expressions,
            &request.region.layout,
            Some(&request.budget),
            |boundary, cursor, captures| {
                let visit = MatchVisit {
                    region: &request.region,
                    region_start,
                    start: boundary - region_start,
                    end: cursor - region_start,
                    bytes: &bytes[boundary..cursor],
                    captures,
                    region_file_start,
                };
                on_match(visit)
            },
        )?;
        Ok(charge.scan_bytes)
    }

    /// Capture-free streaming match visitor invoking `on_match(start..end)`
    /// (relative to the region start). Avoids building capture maps when the
    /// caller only needs matched byte spans (`search -c`, plain text, `--disasm`).
    pub fn visit_match_spans(
        &self,
        request: &MatchRequest,
        mut on_match: impl FnMut(std::ops::Range<usize>) -> Result<bool, BsedError>,
    ) -> Result<u64, BsedError> {
        self.owns(request.owner)?;
        let region_start =
            usize::try_from(request.region.range.start).map_err(|_| BsedError::Range)?;
        let region_end = usize::try_from(request.region.range.end).map_err(|_| BsedError::Range)?;
        let bytes = request.region.snapshot.bytes();
        let (charge, _) = crate::scan_region_visit_spans_compiled(
            &request.pattern.rule,
            &request.pattern.library,
            bytes,
            region_start,
            region_end,
            region_start,
            None,
            None,
            &request.parameters,
            self.inner.limits,
            None,
            None,
            &request.pattern.expressions,
            &request.region.layout,
            Some(&request.budget),
            |boundary, cursor| on_match((boundary - region_start)..(cursor - region_start)),
        )?;
        Ok(charge.scan_bytes)
    }
}

impl BsedEngine {
    /// Zero-allocation-per-match variant of [`Self::rewrite`] returning only
    /// `(matched_count, output_bytes)` without materializing `Candidate` or
    /// `RewriteEdit` vectors.
    pub fn rewrite_bytes(&self, request: &RewriteRequest) -> Result<(usize, Vec<u8>), BsedError> {
        self.owns(request.owner)?;
        if request.rule.target_schema.is_some() != request.target.is_some() {
            return Err(source_error(
                "rewrite target facts must be present exactly when the rule has a target schema",
            ));
        }
        if let (Some(schema), Some(target)) = (&request.rule.target_schema, &request.target) {
            self.owns(target.owner)?;
            if target.schema.identity != schema.identity {
                return Err(source_error("rewrite target schema identity mismatch"));
            }
        }
        let CompiledRulePlan::Emission(expressions) = &request.rule.expressions else {
            return Err(source_error(
                "ordinary rewrite requires an ordinary emission compiled rule",
            ));
        };
        let emission = crate::ordinary_emission(&request.rule.rule)?;
        let input = request.region.snapshot.bytes();
        let region_start = request.region.range.start as usize;
        let region_end = request.region.range.end as usize;
        let layout = &request.region.layout;
        let region_origin = layout.region_start(region_start);
        let limits = self.inner.limits;
        let mut output = Vec::with_capacity(input.len());
        let mut emit_buf = Vec::new();
        let mut input_end: usize = 0;
        let mut count: u64 = 0;
        let mut prev_end: u64 = 0;
        let mut prev_start: u64 = 0;
        let mut emitted_bytes: u64 = 0;
        let mut output_growth_bytes: u64 = 0;
        let mut deferred_err: Option<BsedError> = None;

        crate::scan_region_visit_with_target_compiled(
            &request.rule.rule,
            &request.rule.library,
            input,
            region_start,
            region_end,
            region_start,
            None,
            None,
            &request.parameters,
            limits,
            request.target.as_ref(),
            Some(&request.rule.schema),
            expressions,
            layout,
            None,
            |boundary, cursor, captures| {
                let start_u64 = boundary as u64;
                let end_u64 = cursor as u64;
                count += 1;
                if deferred_err.is_some() {
                    return Ok(true);
                }
                if count > 1 && prev_end > start_u64 {
                    deferred_err = Some(BsedError::EditOverlap {
                        first_start: prev_start,
                        first_end: prev_end,
                        second_start: start_u64,
                        second_end: end_u64,
                    });
                    return Ok(true);
                }
                output.extend_from_slice(&input[input_end..boundary]);
                let output_start = output.len() as u64;
                emit_buf.clear();
                let at = match layout.origin.checked_add(output_start) {
                    Some(v) => v,
                    None => {
                        deferred_err = Some(BsedError::Range);
                        return Ok(true);
                    }
                };
                if let Err(err) = crate::guarded_rewriting::emit_into(
                    emission,
                    captures,
                    &request.parameters,
                    region_origin,
                    at,
                    request.target.as_ref(),
                    Some(&request.rule.schema),
                    expressions,
                    &mut emit_buf,
                ) {
                    deferred_err = Some(err);
                    return Ok(true);
                }
                let orig_len = cursor - boundary;
                if matches!(request.width_policy, WidthPolicy::Preserve)
                    && emit_buf.len() < orig_len
                    && let Some(arch) = emission.iter().find_map(|item| match item {
                        crate::syntax::Emission::Assembly { architecture, .. } => {
                            Some(architecture.as_str())
                        }
                        _ => None,
                    })
                {
                    match crate::assembly::Architecture::parse(arch)
                        .and_then(|a| crate::assembly::fill(a, orig_len - emit_buf.len()))
                    {
                        Ok(padding) => emit_buf.extend_from_slice(&padding),
                        Err(err) => {
                            deferred_err = Some(BsedError::Evaluation(err.to_string()));
                            return Ok(true);
                        }
                    }
                }
                if let Err(err) = crate::add_external(
                    &mut emitted_bytes,
                    limits.emitted_bytes,
                    "emitted_bytes",
                    emit_buf.len() as u64,
                ) {
                    deferred_err = Some(err);
                    return Ok(true);
                }
                if matches!(request.width_policy, WidthPolicy::Preserve)
                    && emit_buf.len() != orig_len
                {
                    deferred_err = Some(BsedError::ReplacementSize {
                        start: start_u64,
                        expected: orig_len as u64,
                        actual: emit_buf.len() as u64,
                    });
                    return Ok(true);
                }
                if let Err(err) = crate::add_external(
                    &mut output_growth_bytes,
                    limits.output_growth_bytes,
                    "output_growth_bytes",
                    (emit_buf.len() as u64).saturating_sub(orig_len as u64),
                ) {
                    deferred_err = Some(err);
                    return Ok(true);
                }
                output.extend_from_slice(&emit_buf);
                input_end = cursor;
                prev_start = start_u64;
                prev_end = end_u64;
                Ok(true)
            },
        )?;
        if !request.expected.admits(count) {
            return Err(self.rewrite(request).unwrap_err());
        }
        if let Some(err) = deferred_err {
            return Err(err);
        }
        output.extend_from_slice(&input[input_end..]);
        Ok((count as usize, output))
    }

    pub fn rewrite(&self, request: &RewriteRequest) -> Result<RewriteResult, BsedError> {
        self.owns(request.owner)?;
        if request.rule.target_schema.is_some() != request.target.is_some() {
            return Err(source_error(
                "rewrite target facts must be present exactly when the rule has a target schema",
            ));
        }
        if let (Some(schema), Some(target)) = (&request.rule.target_schema, &request.target) {
            self.owns(target.owner)?;
            if target.schema.identity != schema.identity {
                return Err(source_error("rewrite target schema identity mismatch"));
            }
        }
        let CompiledRulePlan::Emission(expressions) = &request.rule.expressions else {
            return Err(source_error(
                "ordinary rewrite requires an ordinary emission compiled rule",
            ));
        };
        let execution = rewrite_rule_with_target_compiled(
            &request.rule.rule,
            &request.rule.library,
            request.region.snapshot.bytes(),
            request.region.range.start as usize,
            request.region.range.end as usize,
            request.expected,
            request.width_policy,
            &request.parameters,
            self.inner.limits,
            request.target.as_ref(),
            Some(&request.rule.schema),
            expressions,
            &request.region.layout,
        )?;
        self.rewrite_result(request, execution)
    }

    /// Emit a compiled relocation rule into a flat address space. `base` is
    /// the address of output file offset zero. The caller owns symbol lookup.
    pub fn rewrite_relocated(
        &self,
        request: &RewriteRequest,
        base: u64,
        resolver: Option<&dyn crate::relocation::RelocationResolver>,
    ) -> Result<RewriteResult, BsedError> {
        self.owns(request.owner)?;
        let CompiledRulePlan::Relocation {
            expressions,
            program,
        } = &request.rule.expressions
        else {
            return Err(source_error(
                "relocated rewrite requires a relocation emission",
            ));
        };
        let input = request.region.snapshot.bytes();
        let matches = match_rule_with_target_compiled(
            &request.rule.rule,
            &request.rule.library,
            input,
            request.region.range.start as usize,
            request.region.range.end as usize,
            request.expected,
            &request.parameters,
            self.inner.limits,
            request.target.as_ref(),
            Some(&request.rule.schema),
            expressions,
            &request.region.layout,
        )?;
        let digest = crate::model::Sha256Digest::of(input).to_hex();
        let execution = crate::guarded_rewriting::materialize_matches(
            input,
            matches,
            request.width_policy,
            self.inner.limits,
            |_, offset| {
                let address = base
                    .checked_add(request.region.layout.origin)
                    .and_then(|v| v.checked_add(offset))
                    .ok_or(BsedError::Range)?;
                program
                    .emit(&digest, address, resolver)
                    .map(|emission| emission.bytes)
                    .map_err(|error| BsedError::Relocation {
                        error: Box::new(error),
                        location: None,
                    })
            },
        )?;
        self.rewrite_result(request, execution)
    }

    fn rewrite_result(
        &self,
        request: &RewriteRequest,
        execution: crate::RewriteExecution,
    ) -> Result<RewriteResult, BsedError> {
        let changed = !execution.edits.is_empty();
        let candidates = build_candidates(&request.region, &execution.matches)?;
        let mut edits = Vec::with_capacity(execution.edits.len());
        for (index, edit) in execution.edits.iter().enumerate() {
            let candidate_index = execution
                .matches
                .binary_search_by_key(&(edit.file_start, edit.before.len() as u64), |candidate| {
                    (candidate.file_offset, candidate.length)
                })
                .ok()
                .ok_or_else(|| source_error("rewrite edit has no corresponding candidate"))?;
            let before = request.region.snapshot.slice(ByteRange::new(
                edit.file_start,
                edit.file_start
                    .checked_add(edit.before.len() as u64)
                    .ok_or(BsedError::Range)?,
            )?)?;
            edits.push(RewriteEdit {
                index: index as u64,
                candidate_index: candidate_index as u64,
                candidate: candidates[candidate_index].clone(),
                before,
                after: self.snapshot(edit.after.clone())?,
            });
        }
        let snapshot = if changed {
            self.snapshot(execution.output)?
        } else {
            request.region.snapshot.clone()
        };
        Ok(RewriteResult {
            input: request.region.snapshot.clone(),
            region: request.region.clone(),
            expected: request.expected,
            width_policy: request.width_policy,
            candidates,
            edits,
            output: snapshot,
            changed,
            charge: execution.charge,
        })
    }
}

#[derive(Clone, Debug)]
pub struct ByteSnapshot {
    pub(super) owner: u64,
    pub(super) identity: u64,
    pub(super) bytes: Arc<Vec<u8>>,
}
impl ByteSnapshot {
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    #[must_use]
    pub fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Reclaim the underlying byte buffer if no other snapshot or region holds
    /// a reference to it, allowing streaming callers to reuse allocations.
    pub fn try_into_bytes(self) -> Result<Vec<u8>, Self> {
        match Arc::try_unwrap(self.bytes) {
            Ok(bytes) => Ok(bytes),
            Err(bytes) => Err(Self {
                owner: self.owner,
                identity: self.identity,
                bytes,
            }),
        }
    }

    pub fn slice(&self, range: ByteRange) -> Result<ByteSlice, BsedError> {
        if range.start > range.end || range.end > self.len() {
            return Err(BsedError::Range);
        }
        Ok(ByteSlice {
            snapshot: self.clone(),
            range,
        })
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ByteRange {
    pub(super) start: u64,
    pub(super) end: u64,
}
impl ByteRange {
    pub fn new(start: u64, end: u64) -> Result<Self, BsedError> {
        if start > end {
            return Err(BsedError::Range);
        }
        Ok(Self { start, end })
    }

    #[must_use]
    pub const fn start(self) -> u64 {
        self.start
    }

    #[must_use]
    pub const fn end(self) -> u64 {
        self.end
    }
}
#[derive(Clone, Debug)]
pub struct ByteSlice {
    pub(super) snapshot: ByteSnapshot,
    pub(super) range: ByteRange,
}
impl ByteSlice {
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.snapshot.bytes[self.range.start as usize..self.range.end as usize]
    }

    #[must_use]
    pub const fn snapshot(&self) -> &ByteSnapshot {
        &self.snapshot
    }

    #[must_use]
    pub const fn range(&self) -> ByteRange {
        self.range
    }
}

#[derive(Clone, Debug)]
pub struct ScanRegion {
    pub(super) owner: u64,
    pub(super) snapshot: ByteSnapshot,
    pub(super) range: ByteRange,
    pub(super) coordinates: Option<CoordinateMap>,
    pub(super) layout: crate::pattern_library::ScanLayout,
}
impl ScanRegion {
    /// Override the logical region origin (in original file coordinates) used
    /// for region-relative `.pos`, `.end`, and `.target` coordinates when
    /// streaming a larger logical region across bounded overlapping snapshots.
    pub fn with_region_origin(mut self, region_origin: u64) -> Result<Self, BsedError> {
        let window_start = self
            .layout
            .origin
            .checked_add(self.range.start)
            .ok_or(BsedError::Range)?;
        if region_origin > window_start {
            return Err(BsedError::Range);
        }
        self.layout.region_origin = Some(region_origin);
        Ok(self)
    }

    /// Restrict assembly matching to instruction boundaries decoded linearly from a known start.
    /// The anchor is an offset into this snapshot. A truncated final instruction is excluded.
    pub fn with_instruction_boundaries(
        mut self,
        architecture: &str,
        anchor: u64,
    ) -> Result<Self, BsedError> {
        self.layout.decode_boundaries(
            self.snapshot.bytes(),
            architecture,
            anchor,
            self.range.end,
        )?;
        Ok(self)
    }

    /// Whether linear decoding from the supplied anchor established this snapshot boundary.
    #[must_use]
    pub fn is_instruction_boundary(&self, offset: u64) -> bool {
        usize::try_from(offset).is_ok_and(|at| self.layout.is_instruction_boundary(at))
    }

    #[must_use]
    pub const fn snapshot(&self) -> &ByteSnapshot {
        &self.snapshot
    }

    #[must_use]
    pub const fn range(&self) -> ByteRange {
        self.range
    }

    #[must_use]
    pub const fn coordinates(&self) -> Option<&CoordinateMap> {
        self.coordinates.as_ref()
    }

    /// The closest partial matches a `match_none` rejection of a scan over
    /// this region carries, in report order. Any other error carries none.
    pub fn partial_matches(&self, error: &BsedError) -> Result<Vec<PartialMatch>, BsedError> {
        let BsedError::MatchNone { evidence, .. } = error else {
            return Ok(Vec::new());
        };
        self.owns_evidence(evidence.region_start, evidence.region_end)?;
        evidence
            .partials
            .iter()
            .map(|partial| {
                let start = partial.file_offset;
                let end = start
                    .checked_add(partial.matched_bytes)
                    .ok_or(BsedError::Range)?;
                let actual = if partial.predicate_rejected {
                    None
                } else {
                    let actual_end = partial
                        .actual_offset
                        .checked_add(partial.actual.len() as u64)
                        .ok_or(BsedError::Range)?;
                    Some(
                        self.snapshot
                            .slice(ByteRange::new(partial.actual_offset, actual_end)?)?,
                    )
                };
                Ok(PartialMatch {
                    range: ByteRange::new(start - self.range.start, end - self.range.start)?,
                    matched_atoms: partial.matched_atoms,
                    matched_bytes: partial.matched_bytes,
                    expected: partial.expected.clone(),
                    actual,
                })
            })
            .collect()
    }

    /// The bounded candidate list a `cardinality_mismatch` rejection of a scan
    /// over this region carries. Any other error carries none.
    pub fn rejected_candidates(&self, error: &BsedError) -> Result<Vec<Candidate>, BsedError> {
        let BsedError::CardinalityMismatch { evidence, .. } = error else {
            return Ok(Vec::new());
        };
        self.owns_evidence(evidence.region_start, evidence.region_end)?;
        build_candidates(self, &evidence.candidates)
    }

    fn owns_evidence(&self, start: u64, end: u64) -> Result<(), BsedError> {
        if start == self.range.start && end == self.range.end {
            Ok(())
        } else {
            Err(source_error(
                "rejection evidence belongs to a different ScanRegion",
            ))
        }
    }
}

#[derive(Debug, Default)]
struct ScanBudgetInner {
    cumulative_backtrack: std::sync::atomic::AtomicU64,
    monotonic_scan_bytes: std::sync::atomic::AtomicU64,
    scan_split_rem: std::sync::atomic::AtomicU64,
}

/// Shared cumulative backtracking and scan-amplification budget carried across
/// paged (`match_page`) and chunked scans so periodic-match inputs cannot reset
/// ReDoS limits.
#[derive(Clone, Debug, Default)]
pub struct ScanBudget(Arc<ScanBudgetInner>);

impl ScanBudget {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn load(&self) -> u64 {
        self.0
            .cumulative_backtrack
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    pub(crate) fn store(&self, value: u64) {
        self.0
            .cumulative_backtrack
            .store(value, std::sync::atomic::Ordering::Relaxed);
    }

    pub(crate) fn load_scan_state(&self) -> (u64, u64) {
        (
            self.0
                .monotonic_scan_bytes
                .load(std::sync::atomic::Ordering::Relaxed),
            self.0
                .scan_split_rem
                .load(std::sync::atomic::Ordering::Relaxed),
        )
    }

    pub(crate) fn store_scan_state(&self, monotonic_bytes: u64, split_rem: u64) {
        self.0
            .monotonic_scan_bytes
            .store(monotonic_bytes, std::sync::atomic::Ordering::Relaxed);
        self.0
            .scan_split_rem
            .store(split_rem, std::sync::atomic::Ordering::Relaxed);
    }
}

#[derive(Clone, Debug)]
pub struct MatchRequest {
    pub(super) owner: u64,
    pub(super) pattern: CompiledPattern,
    pub(super) region: ScanRegion,
    pub(super) expected: Cardinality,
    pub(super) parameters: BTreeMap<String, BindingValue>,
    pub(super) budget: ScanBudget,
}
impl CompiledPattern {
    /// Check supplied parameter values without requiring an input binary.
    pub fn validate_bindings(
        &self,
        parameters: &BTreeMap<String, BindingValue>,
    ) -> Result<(), BsedError> {
        let expected_names = self
            .schema
            .parameters
            .iter()
            .map(|value| value.name.as_str())
            .collect::<BTreeSet<_>>();
        let actual_names = parameters
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        if expected_names != actual_names {
            return Err(source_error(
                "match parameters do not exactly match the schema",
            ));
        }
        if parameters.len() as u64 > self.limits.items {
            return Err(BsedError::ResourceLimit {
                name: "items",
                configured: self.limits.items,
                required: parameters.len() as u64,
            });
        }
        let mut input_bytes = 0_u64;
        for parameter in &self.schema.parameters {
            let value = parameters
                .get(&parameter.name)
                .ok_or_else(|| source_error("match parameter is missing"))?;
            let valid = matches!(
                (&parameter.kind, value),
                (
                    PatternParameterType::Int | PatternParameterType::Assembly(_),
                    BindingValue::Int(_)
                ) | (PatternParameterType::Bool, BindingValue::Bool(_))
                    | (PatternParameterType::Bytes, BindingValue::Bytes(_))
            );
            if !valid {
                return Err(source_error(format!(
                    "match parameter `{}` has the wrong type",
                    parameter.name
                )));
            }
            if matches!(value, BindingValue::Int(value) if *value == i128::MIN) {
                return Err(source_error("Int is outside the Bsed v1 checked range"));
            }
            if let (PatternParameterType::Assembly(kind), BindingValue::Int(value)) =
                (&parameter.kind, value)
            {
                let architecture =
                    self.schema.assembly_arch.as_deref().ok_or_else(|| {
                        source_error("assembly parameter requires an architecture")
                    })?;
                crate::assembly::validate_value(
                    crate::assembly::Architecture::parse(architecture)
                        .map_err(|error| source_error(error.to_string()))?,
                    kind,
                    *value,
                )
                .map_err(|error| source_error(error.to_string()))?;
            }
            validate_text(
                &parameter.name,
                self.limits.text_bytes,
                "match parameter name",
                true,
            )?;
            if let BindingValue::Bytes(bytes) = value {
                input_bytes = input_bytes.checked_add(bytes.len() as u64).ok_or(
                    BsedError::ResourceLimit {
                        name: "input_bytes",
                        configured: self.limits.input_bytes,
                        required: u64::MAX,
                    },
                )?;
            }
        }
        if input_bytes > self.limits.input_bytes {
            return Err(BsedError::ResourceLimit {
                name: "input_bytes",
                configured: self.limits.input_bytes,
                required: input_bytes,
            });
        }
        Ok(())
    }
}

impl MatchRequest {
    pub fn new(
        pattern: CompiledPattern,
        region: ScanRegion,
        expected: Cardinality,
        parameters: BTreeMap<String, BindingValue>,
    ) -> Result<Self, BsedError> {
        let owner = pattern.owner;
        if region.owner != owner || expected.owner() != owner {
            return Err(BsedError::ForeignEngine);
        }
        pattern.validate_bindings(&parameters)?;
        Ok(Self {
            owner,
            pattern,
            region,
            expected,
            parameters,
            budget: ScanBudget::new(),
        })
    }

    /// Share a cumulative backtracking budget across multiple chunked requests.
    #[must_use]
    pub fn with_budget(mut self, budget: ScanBudget) -> Self {
        self.budget = budget;
        self
    }
}

#[derive(Clone, Debug)]
pub struct RewriteRequest {
    pub(super) owner: u64,
    pub(super) rule: CompiledRule,
    pub(super) region: ScanRegion,
    pub(super) expected: Cardinality,
    pub(super) width_policy: WidthPolicy,
    pub(super) parameters: BTreeMap<String, BindingValue>,
    pub(super) target: Option<TargetFacts>,
}
/// Immutable execution request for a compiled guarded rule.
#[derive(Clone, Debug)]
pub struct GuardedRewriteRequest {
    pub(super) owner: u64,
    pub(super) rule: CompiledRule,
    pub(super) region: ScanRegion,
    pub(super) expected: Cardinality,
    pub(super) width_policy: WidthPolicy,
    pub(super) parameters: BTreeMap<String, BindingValue>,
    pub(super) target: Option<TargetFacts>,
}
impl CompiledRule {
    /// Validate typed values and their target schema before selecting any input bytes.
    pub fn validate_bindings(
        &self,
        parameters: &BTreeMap<String, RuleBindingValue>,
        target: Option<&TargetFacts>,
    ) -> Result<(), BsedError> {
        if target.is_some_and(|value| value.owner != self.owner) {
            return Err(BsedError::ForeignEngine);
        }
        if self.target_schema.is_some() != target.is_some() {
            return Err(source_error(
                "rewrite target facts must be present exactly when the rule has a target schema",
            ));
        }
        if let (Some(expected), Some(actual)) = (&self.target_schema, target)
            && expected.identity != actual.schema.identity
        {
            return Err(source_error("rewrite target schema identity mismatch"));
        }
        let expected_names = self
            .schema
            .parameters
            .iter()
            .map(|value| value.name.as_str())
            .collect::<BTreeSet<_>>();
        let actual_names = parameters
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        if expected_names != actual_names {
            return Err(source_error(
                "rewrite parameters do not exactly match the schema",
            ));
        }
        let inherited_items = target.map_or(0, |value| value.admitted_items);
        let request_items = inherited_items.checked_add(parameters.len() as u64).ok_or(
            BsedError::ResourceLimit {
                name: "items",
                configured: self.limits.items,
                required: u64::MAX,
            },
        )?;
        if request_items > self.limits.items {
            return Err(BsedError::ResourceLimit {
                name: "items",
                configured: self.limits.items,
                required: request_items,
            });
        }
        let mut input_bytes = target.map_or(0, |value| value.admitted_input_bytes);
        for parameter in &self.schema.parameters {
            let value = parameters
                .get(&parameter.name)
                .ok_or_else(|| source_error("rewrite parameter is missing"))?;
            validate_rule_binding(
                &self.schema,
                self.target_schema.as_ref().map(|schema| &schema.definition),
                &parameter.kind,
                value,
                self.limits,
            )?;
            if let RuleBindingValue::Bytes(bytes) = value {
                input_bytes = input_bytes.checked_add(bytes.len() as u64).ok_or(
                    BsedError::ResourceLimit {
                        name: "input_bytes",
                        configured: self.limits.input_bytes,
                        required: u64::MAX,
                    },
                )?;
            }
        }
        if input_bytes > self.limits.input_bytes {
            return Err(BsedError::ResourceLimit {
                name: "input_bytes",
                configured: self.limits.input_bytes,
                required: input_bytes,
            });
        }
        Ok(())
    }
}

impl GuardedRewriteRequest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rule: CompiledRule,
        region: ScanRegion,
        expected: Cardinality,
        width_policy: WidthPolicy,
        parameters: BTreeMap<String, RuleBindingValue>,
        target: Option<TargetFacts>,
    ) -> Result<Self, BsedError> {
        let owner = rule.owner;
        if region.owner != owner || expected.owner() != owner {
            return Err(BsedError::ForeignEngine);
        }
        rule.validate_bindings(&parameters, target.as_ref())?;
        let matcher_parameters = parameters
            .into_iter()
            .map(|(name, value)| (name, value.as_matcher_binding()))
            .collect();
        Ok(Self {
            owner,
            rule,
            region,
            expected,
            width_policy,
            parameters: matcher_parameters,
            target,
        })
    }
}
impl RewriteRequest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rule: CompiledRule,
        region: ScanRegion,
        expected: Cardinality,
        width_policy: WidthPolicy,
        parameters: BTreeMap<String, RuleBindingValue>,
        target: Option<TargetFacts>,
    ) -> Result<Self, BsedError> {
        let owner = rule.owner;
        if region.owner != owner || expected.owner() != owner {
            return Err(BsedError::ForeignEngine);
        }
        rule.validate_bindings(&parameters, target.as_ref())?;
        let matcher_parameters = parameters
            .into_iter()
            .map(|(name, value)| (name, value.as_matcher_binding()))
            .collect();
        Ok(Self {
            owner,
            rule,
            region,
            expected,
            width_policy,
            parameters: matcher_parameters,
            target,
        })
    }
}

#[derive(Clone, Debug)]
pub struct MatchResult {
    pub(super) snapshot: ByteSnapshot,
    pub(super) region: ScanRegion,
    pub(super) expected: Cardinality,
    pub(super) candidates: Vec<Candidate>,
    pub(super) charge: BsedWorkCharge,
}

/// One bounded pattern scan window. `next_boundary` is an absolute byte
/// position in the same immutable region; it advances even for empty pages.
#[derive(Clone, Debug)]
pub struct MatchPage {
    candidates: Vec<Candidate>,
    next_boundary: Option<u64>,
    scanned_boundaries: u64,
}
impl MatchPage {
    #[must_use]
    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }
    /// Consume a page and move its captures into a streaming consumer.
    #[must_use]
    pub fn into_candidates(self) -> Vec<Candidate> {
        self.candidates
    }
    #[must_use]
    pub const fn next_boundary(&self) -> Option<u64> {
        self.next_boundary
    }
    #[must_use]
    pub const fn scanned_boundaries(&self) -> u64 {
        self.scanned_boundaries
    }
}
impl MatchResult {
    pub(super) fn new(
        region: ScanRegion,
        expected: Cardinality,
        execution: MatchExecution,
    ) -> Result<Self, BsedError> {
        let candidates = build_candidates(&region, &execution.matches)?;
        Ok(Self {
            snapshot: region.snapshot.clone(),
            region,
            expected,
            candidates,
            charge: execution.charge,
        })
    }

    #[must_use]
    pub const fn snapshot(&self) -> &ByteSnapshot {
        &self.snapshot
    }

    #[must_use]
    pub fn region(&self) -> &ScanRegion {
        &self.region
    }

    #[must_use]
    pub const fn expected(&self) -> Cardinality {
        self.expected
    }

    #[must_use]
    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    #[must_use]
    pub const fn charge(&self) -> BsedWorkCharge {
        self.charge
    }
}

#[derive(Clone, Debug)]
pub struct RewriteResult {
    pub(super) input: ByteSnapshot,
    pub(super) region: ScanRegion,
    pub(super) expected: Cardinality,
    pub(super) width_policy: WidthPolicy,
    pub(super) candidates: Vec<Candidate>,
    pub(super) edits: Vec<RewriteEdit>,
    pub(super) output: ByteSnapshot,
    pub(super) changed: bool,
    pub(super) charge: BsedWorkCharge,
}
/// One immutable guarded rewrite result.
#[derive(Clone, Debug)]
pub struct GuardedRewriteResult {
    pub(super) input: ByteSnapshot,
    pub(super) region: ScanRegion,
    pub(super) expected: Cardinality,
    pub(super) width_policy: WidthPolicy,
    pub(super) candidates: Vec<Candidate>,
    pub(super) selected_arms: Vec<u64>,
    pub(super) edits: Vec<GuardedRewriteEdit>,
    pub(super) output: ByteSnapshot,
    pub(super) changed: bool,
    pub(super) charge: GuardedWorkCharge,
}
impl GuardedRewriteResult {
    #[must_use]
    pub const fn input(&self) -> &ByteSnapshot {
        &self.input
    }

    #[must_use]
    pub const fn region(&self) -> &ScanRegion {
        &self.region
    }

    #[must_use]
    pub const fn expected(&self) -> Cardinality {
        self.expected
    }

    #[must_use]
    pub const fn width_policy(&self) -> WidthPolicy {
        self.width_policy
    }

    #[must_use]
    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    #[must_use]
    pub fn selected_arms(&self) -> &[u64] {
        &self.selected_arms
    }

    #[must_use]
    pub fn edits(&self) -> &[GuardedRewriteEdit] {
        &self.edits
    }

    #[must_use]
    pub const fn output(&self) -> &ByteSnapshot {
        &self.output
    }

    #[must_use]
    pub const fn changed(&self) -> bool {
        self.changed
    }

    #[must_use]
    pub const fn charge(&self) -> GuardedWorkCharge {
        self.charge
    }
}
impl RewriteResult {
    #[must_use]
    pub const fn input(&self) -> &ByteSnapshot {
        &self.input
    }

    #[must_use]
    pub const fn region(&self) -> &ScanRegion {
        &self.region
    }

    #[must_use]
    pub const fn expected(&self) -> Cardinality {
        self.expected
    }

    #[must_use]
    pub const fn width_policy(&self) -> WidthPolicy {
        self.width_policy
    }

    #[must_use]
    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    #[must_use]
    pub fn edits(&self) -> &[RewriteEdit] {
        &self.edits
    }

    #[must_use]
    pub const fn output(&self) -> &ByteSnapshot {
        &self.output
    }

    #[must_use]
    pub const fn changed(&self) -> bool {
        self.changed
    }

    #[must_use]
    pub const fn charge(&self) -> BsedWorkCharge {
        self.charge
    }
}

#[derive(Clone, Debug)]
pub struct Capture {
    pub(super) bytes: ByteSlice,
    pub(super) range: ByteRange,
    pub(super) count: Option<u64>,
    pub(super) value: Option<i128>,
    pub(super) assembly_type: Option<String>,
    pub(super) file_target: Option<i128>,
    pub(super) file_origin: u64,
    pub(super) region_file_start: u64,
    pub(super) coordinates: CandidateCoordinates,
    pub(super) fields: BTreeMap<String, Capture>,
}
impl Capture {
    #[must_use]
    pub const fn bytes(&self) -> &ByteSlice {
        &self.bytes
    }

    #[must_use]
    pub const fn range(&self) -> ByteRange {
        self.range
    }

    #[must_use]
    pub const fn count(&self) -> Option<u64> {
        self.count
    }

    #[must_use]
    pub const fn value(&self) -> Option<i128> {
        self.value
    }

    /// The operand class of an assembly atom capture, qualified by its
    /// architecture (`arm64.gpr64`).
    #[must_use]
    pub fn assembly_type(&self) -> Option<&str> {
        self.assembly_type.as_deref()
    }

    /// For a position-dependent assembly operand, the place it reaches, in
    /// the same region coordinates as [`Capture::range`].
    #[must_use]
    pub const fn target(&self) -> Option<u64> {
        match self.signed_target() {
            Some(target) if target >= 0 && target <= u64::MAX as i128 => Some(target as u64),
            _ => None,
        }
    }

    /// Signed region-relative target of a position-dependent assembly operand
    /// (negative when reaching before the start of the scanned region).
    #[must_use]
    pub const fn signed_target(&self) -> Option<i128> {
        match self.file_target {
            Some(target) => Some(target - self.region_file_start as i128),
            None => None,
        }
    }

    /// The assembly operand's target in input snapshot coordinates, including
    /// targets before the start of the selected scan region.
    #[must_use]
    pub const fn snapshot_target(&self) -> Option<u64> {
        match self.file_target {
            Some(target) => {
                let rel = target - self.file_origin as i128;
                if rel >= 0 && rel <= u64::MAX as i128 {
                    Some(rel as u64)
                } else {
                    None
                }
            }
            None => None,
        }
    }

    /// Absolute file target, including targets before a bounded snapshot.
    #[must_use]
    pub const fn file_target(&self) -> Option<u64> {
        match self.file_target {
            Some(target) if target >= 0 && target <= u64::MAX as i128 => Some(target as u64),
            _ => None,
        }
    }

    /// Signed absolute file target of a position-dependent assembly operand,
    /// preserving negative targets when a backward displacement reaches before
    /// file offset 0.
    #[must_use]
    pub const fn signed_file_target(&self) -> Option<i128> {
        self.file_target
    }

    /// An assembly atom capture as the disassembler spells it (`x8`, `ne`,
    /// `.+8`).
    #[must_use]
    pub fn assembly_text(&self) -> Option<String> {
        let value = self.value?;
        let text = crate::assembly::capture_spelling(self.assembly_type.as_deref()?, value)?;
        // A position-dependent operand spells as its target, `.+N` from the
        // instruction's first byte, whatever its class prints.
        Some(if self.file_target.is_some() && !text.starts_with('.') {
            let sign = if value < 0 { '-' } else { '+' };
            format!(".{sign}{:#x}", value.unsigned_abs())
        } else {
            text
        })
    }

    #[must_use]
    pub const fn coordinates(&self) -> CandidateCoordinates {
        self.coordinates
    }

    #[must_use]
    pub const fn fields(&self) -> &BTreeMap<String, Capture> {
        &self.fields
    }
}

/// Zero-allocation borrowed view of one capture inside a [`MatchVisit`].
#[derive(Clone, Copy, Debug)]
pub struct CaptureVisit<'a> {
    name: &'a str,
    offset: usize,
    bytes: &'a [u8],
    scalar: Option<i128>,
    count: Option<u64>,
    assembly_type: Option<&'a str>,
    file_target: Option<i128>,
    region_file_start: u64,
}

impl<'a> CaptureVisit<'a> {
    #[must_use]
    pub const fn name(&self) -> &'a str {
        self.name
    }

    #[must_use]
    pub const fn range(&self) -> std::ops::Range<usize> {
        self.offset..self.offset + self.bytes.len()
    }

    #[must_use]
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    #[must_use]
    pub const fn value(&self) -> Option<i128> {
        self.scalar
    }

    #[must_use]
    pub const fn count(&self) -> Option<u64> {
        self.count
    }

    #[must_use]
    pub const fn assembly_type(&self) -> Option<&'a str> {
        self.assembly_type
    }

    #[must_use]
    pub const fn signed_file_target(&self) -> Option<i128> {
        self.file_target
    }

    #[must_use]
    pub const fn signed_target(&self) -> Option<i128> {
        match self.file_target {
            Some(target) => Some(target - self.region_file_start as i128),
            None => None,
        }
    }

    /// Format this capture's assembly spelling (`x1`, `.+0x8`) into `out`
    /// without heap allocation. Returns `false` when not an assembly capture.
    pub fn write_assembly_text(&self, out: &mut String) -> bool {
        let (Some(value), Some(assembly_type)) = (self.scalar, self.assembly_type) else {
            return false;
        };
        crate::assembly::write_capture_spelling(assembly_type, value, self.file_target, out)
    }
}

/// Zero-allocation borrowed view of one match streamed by
/// [`BsedEngine::visit_matches`].
pub struct MatchVisit<'a> {
    region: &'a ScanRegion,
    region_start: usize,
    start: usize,
    end: usize,
    bytes: &'a [u8],
    captures: &'a crate::CaptureMap,
    region_file_start: u64,
}

impl<'a> MatchVisit<'a> {
    #[must_use]
    pub const fn range(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }

    #[must_use]
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Look up the region-relative byte span of a named (or dotted) capture
    /// without allocating.
    #[must_use]
    pub fn capture_range(&self, path: &str) -> Option<std::ops::Range<usize>> {
        let cap = self.captures.get(path)?;
        let view = cap.view();
        let start = usize::try_from(view.offset)
            .ok()?
            .checked_sub(self.region_start)?;
        let end = start.checked_add(view.bytes.len())?;
        Some(start..end)
    }

    #[must_use]
    pub fn has_nested_captures(&self) -> bool {
        self.captures.has_nested()
    }

    /// Visit captures in sorted key order without heap allocation.
    pub fn for_each_capture(&self, mut f: impl FnMut(CaptureVisit<'_>)) {
        let region_start = self.region_start;
        let region_file_start = self.region_file_start;
        self.captures.for_each_sorted(|name, view| {
            let offset = usize::try_from(view.offset)
                .ok()
                .and_then(|o| o.checked_sub(region_start))
                .unwrap_or(0);
            f(CaptureVisit {
                name,
                offset,
                bytes: view.bytes,
                scalar: view.scalar,
                count: view.count,
                assembly_type: view.assembly_type,
                file_target: view.target,
                region_file_start,
            });
        });
    }

    /// Materialize the nested [`Capture`] tree (only needed when callers want
    /// structured nested capture fields for dotted keys).
    pub fn materialize_captures(&self) -> Result<BTreeMap<String, Capture>, BsedError> {
        let engine_map = self.captures.clone().into_engine_map();
        engine_map
            .iter()
            .filter(|(name, _)| !name.contains('.'))
            .map(|(name, capture)| {
                Ok((
                    name.clone(),
                    build_capture(self.region, name, capture, &engine_map)?,
                ))
            })
            .collect()
    }
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub(super) index: u64,
    pub(super) range: ByteRange,
    pub(super) bytes: ByteSlice,
    pub(super) coordinates: CandidateCoordinates,
    pub(super) captures: BTreeMap<String, Capture>,
}
impl Candidate {
    #[must_use]
    pub const fn index(&self) -> u64 {
        self.index
    }

    #[must_use]
    pub const fn range(&self) -> ByteRange {
        self.range
    }

    #[must_use]
    pub const fn bytes(&self) -> &ByteSlice {
        &self.bytes
    }

    #[must_use]
    pub const fn coordinates(&self) -> CandidateCoordinates {
        self.coordinates
    }

    #[must_use]
    pub const fn captures(&self) -> &BTreeMap<String, Capture> {
        &self.captures
    }
}

#[derive(Clone, Debug)]
pub struct RewriteEdit {
    pub(super) index: u64,
    pub(super) candidate_index: u64,
    pub(super) candidate: Candidate,
    pub(super) before: ByteSlice,
    pub(super) after: ByteSnapshot,
}
/// One edit retaining the selected guarded arm.
#[derive(Clone, Debug)]
pub struct GuardedRewriteEdit {
    pub(super) index: u64,
    pub(super) arm_index: u64,
    pub(super) candidate_index: u64,
    pub(super) candidate: Candidate,
    pub(super) before: ByteSlice,
    pub(super) after: ByteSnapshot,
}
impl GuardedRewriteEdit {
    #[must_use]
    pub const fn index(&self) -> u64 {
        self.index
    }

    #[must_use]
    pub const fn arm_index(&self) -> u64 {
        self.arm_index
    }

    #[must_use]
    pub const fn candidate_index(&self) -> u64 {
        self.candidate_index
    }

    #[must_use]
    pub const fn candidate(&self) -> &Candidate {
        &self.candidate
    }

    #[must_use]
    pub const fn before(&self) -> &ByteSlice {
        &self.before
    }

    #[must_use]
    pub const fn after(&self) -> &ByteSnapshot {
        &self.after
    }
}
impl RewriteEdit {
    #[must_use]
    pub const fn index(&self) -> u64 {
        self.index
    }

    #[must_use]
    pub const fn candidate_index(&self) -> u64 {
        self.candidate_index
    }

    #[must_use]
    pub const fn candidate(&self) -> &Candidate {
        &self.candidate
    }

    #[must_use]
    pub const fn before(&self) -> &ByteSlice {
        &self.before
    }

    #[must_use]
    pub const fn after(&self) -> &ByteSnapshot {
        &self.after
    }
}

#[derive(Clone, Debug)]
pub struct PartialMatch {
    pub(super) range: ByteRange,
    pub(super) matched_atoms: u64,
    pub(super) matched_bytes: u64,
    pub(super) expected: String,
    pub(super) actual: Option<ByteSlice>,
}
impl PartialMatch {
    #[must_use]
    pub const fn range(&self) -> ByteRange {
        self.range
    }

    #[must_use]
    pub const fn matched_atoms(&self) -> u64 {
        self.matched_atoms
    }

    #[must_use]
    pub const fn matched_bytes(&self) -> u64 {
        self.matched_bytes
    }

    #[must_use]
    pub fn expected(&self) -> &str {
        &self.expected
    }

    #[must_use]
    pub const fn actual(&self) -> Option<&ByteSlice> {
        self.actual.as_ref()
    }
}

pub(super) fn build_candidates(
    region: &ScanRegion,
    records: &[MatchRecord],
) -> Result<Vec<Candidate>, BsedError> {
    records
        .iter()
        .enumerate()
        .map(|(index, record)| {
            let absolute_end = record
                .file_offset
                .checked_add(record.length)
                .ok_or(BsedError::Range)?;
            if record.file_offset < region.range.start || absolute_end > region.range.end {
                return Err(source_error(
                    "matcher returned a candidate outside its ScanRegion",
                ));
            }
            let absolute = ByteRange::new(record.file_offset, absolute_end)?;
            let relative = ByteRange::new(
                record.file_offset - region.range.start,
                absolute_end - region.range.start,
            )?;
            let captures = record
                .captures
                .iter()
                .filter(|(name, _)| !name.contains('.'))
                .map(|(name, capture)| {
                    Ok((
                        name.clone(),
                        build_capture(region, name, capture, &record.captures)?,
                    ))
                })
                .collect::<Result<BTreeMap<_, _>, BsedError>>()?;
            Ok(Candidate {
                index: index as u64,
                range: relative,
                bytes: region.snapshot.slice(absolute)?,
                coordinates: region
                    .coordinates
                    .as_ref()
                    .map_or_else(CandidateCoordinates::default, |map| map.project(absolute)),
                captures,
            })
        })
        .collect()
}
pub(super) fn build_capture(
    region: &ScanRegion,
    name: &str,
    capture: &crate::model::EngineCapture,
    all: &BTreeMap<String, crate::model::EngineCapture>,
) -> Result<Capture, BsedError> {
    let absolute_end = capture
        .offset
        .checked_add(capture.bytes.len() as u64)
        .ok_or(BsedError::Range)?;
    if capture.offset < region.range.start || absolute_end > region.range.end {
        return Err(source_error(
            "matcher returned a capture outside its ScanRegion",
        ));
    }
    let absolute = ByteRange::new(capture.offset, absolute_end)?;
    let prefix = format!("{name}.");
    let fields = all
        .iter()
        .filter_map(|(child_name, child)| {
            let field_name = child_name.strip_prefix(&prefix)?;
            (!field_name.contains('.')).then_some((field_name, child_name, child))
        })
        .map(|(field_name, child_name, child)| {
            Ok((
                field_name.to_owned(),
                build_capture(region, child_name, child, all)?,
            ))
        })
        .collect::<Result<BTreeMap<_, _>, BsedError>>()?;
    Ok(Capture {
        bytes: region.snapshot.slice(absolute)?,
        range: ByteRange::new(
            capture.offset - region.range.start,
            absolute_end - region.range.start,
        )?,
        count: capture.count,
        value: capture.scalar,
        assembly_type: capture.assembly_type.clone(),
        file_target: capture.target,
        file_origin: region.layout.origin,
        region_file_start: region
            .layout
            .region_origin
            .unwrap_or(region.layout.origin + region.range.start),
        coordinates: region
            .coordinates
            .as_ref()
            .map_or_else(CandidateCoordinates::default, |map| map.project(absolute)),
        fields,
    })
}
