//! Emission.

use super::{
    AssemblyProgram, BTreeMap, BTreeSet, Deserialize, RelocationArchitecture, RelocationCharge,
    RelocationError, RelocationIntent, RelocationKind, RelocationOriginRule, RelocationRecord,
    RelocationTarget, Serialize, arm64_page_template_registers, assembly, chained_import_field,
    checked_add, emit_macho_chained_form, object_record_field, validate_data_template,
    validate_emitted_page_pairs, validate_object_record, validate_relocation_value,
    x86_rip_relative_destination,
};

/// Complete pure emission result.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelocationEmission {
    pub architecture: RelocationArchitecture,
    /// Digest of the artifact this emission is bound to.
    pub artifact_sha256: String,
    pub emission_base: u64,
    #[serde(with = "crate::model::bytes_hex")]
    pub bytes: Vec<u8>,
    pub labels: BTreeMap<String, u64>,
    pub records: Vec<RelocationRecord>,
    pub charge: RelocationCharge,
    /// Digest over the emission body, computed once the rest is populated.
    pub emission_sha256: String,
}
impl RelocationEmission {
    /// Reconstruct and validate all retained layout and relocation evidence.
    pub fn validate(&self) -> Result<(), RelocationError> {
        let byte_count = u64::try_from(self.bytes.len()).unwrap_or(u64::MAX);
        let label_count = u64::try_from(self.labels.len()).unwrap_or(u64::MAX);
        let record_count = u64::try_from(self.records.len()).unwrap_or(u64::MAX);
        if self.charge.emitted_bytes != byte_count
            || self.charge.labels != label_count
            || self.charge.expressions != record_count
            || self.charge.records != record_count
            || self.labels.values().any(|offset| *offset > byte_count)
        {
            return Err(RelocationError::EvidenceInvalid(
                "retained relocation charge or label evidence differs".into(),
            ));
        }
        let mut prior_statement = None;
        let mut prior_instruction_end = 0_u64;
        for record in &self.records {
            if prior_statement.is_some_and(|prior| record.statement_index <= prior)
                || record.instruction_offset < prior_instruction_end
            {
                return Err(RelocationError::EvidenceInvalid(
                    "retained relocation records are not in canonical order".into(),
                ));
            }
            prior_statement = Some(record.statement_index);
            prior_instruction_end = record
                .instruction_offset
                .checked_add(record.instruction_width)
                .ok_or_else(|| {
                    RelocationError::EvidenceInvalid("instruction range overflows".into())
                })?;
            let start = usize::try_from(record.instruction_offset).map_err(|_| {
                RelocationError::EvidenceInvalid("instruction offset exceeds host".into())
            })?;
            let width = usize::try_from(record.instruction_width).map_err(|_| {
                RelocationError::EvidenceInvalid("instruction width exceeds host".into())
            })?;
            let end = start.checked_add(width).ok_or_else(|| {
                RelocationError::EvidenceInvalid("instruction range overflows".into())
            })?;
            if self.bytes.get(start..end) != Some(record.instruction_bytes.as_slice()) {
                return Err(RelocationError::EvidenceInvalid(
                    "retained instruction bytes differ from emission bytes".into(),
                ));
            }
            if record.field_ranges.is_empty()
                || record.field_ranges.iter().any(|range| {
                    range.byte_start > range.byte_end || range.byte_end > record.instruction_width
                })
                || record.field_ranges != record.kind.field_ranges(record.instruction_width)
                || record.layout.iteration == 0
                || record.layout.candidate_count == 0
                || record.layout.selected_width != record.instruction_width
                || !record.layout.converged
                || !record.layout.shortest_then_lexicographic
            {
                return Err(RelocationError::EvidenceInvalid(
                    "retained relocation field or layout decision is invalid".into(),
                ));
            }
            record.kind.validate_architecture(self.architecture)?;
            if record.selected_form.operand_type != record.kind.operand_type() {
                return Err(RelocationError::EvidenceInvalid(
                    "retained relocation operand type differs from its kind".into(),
                ));
            }
            let candidates = if record.kind == RelocationKind::X86RipRel32 {
                vec![
                    emit_x86_rip_relative_form(
                        &record.selected_form.operand,
                        &record.selected_form.template,
                        record.encoded_displacement,
                    )
                    .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?,
                ]
            } else if record.kind == RelocationKind::MachoChainedPtr64 {
                vec![
                    emit_macho_chained_form(
                        &record.selected_form.operand,
                        &record.selected_form.template,
                        record.encoded_displacement,
                    )
                    .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?,
                ]
            } else if record.kind.is_page_kind() {
                vec![
                    emit_arm64_page_form(
                        record.kind,
                        &record.selected_form.operand,
                        &record.selected_form.template,
                        record.encoded_displacement,
                    )
                    .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?,
                ]
            } else if record.kind.is_data_kind() {
                validate_data_template(
                    record.kind,
                    &record.selected_form.operand,
                    &record.selected_form.template,
                )
                .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?;
                vec![
                    emit_data_form(record.kind, record.encoded_displacement)
                        .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?,
                ]
            } else {
                let (program, width) = compile_relocation_form(
                    self.architecture,
                    record.kind,
                    &record.selected_form.operand,
                    &record.selected_form.template,
                )
                .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?;
                if width != record.instruction_width {
                    return Err(RelocationError::EvidenceInvalid(
                        "retained relocation width differs from its instruction form".into(),
                    ));
                }
                emit_relocation_forms(
                    self.architecture,
                    &program,
                    record.kind,
                    &record.selected_form.operand,
                    width,
                    record.encoded_displacement,
                )
                .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?
            };
            let candidate_count = u64::try_from(candidates.len()).unwrap_or(u64::MAX);
            let selected = candidates.first().ok_or_else(|| {
                RelocationError::EvidenceInvalid(
                    "retained relocation form has no canonical encoding".into(),
                )
            })?;
            if record.layout.candidate_count != candidate_count
                || selected.canonical_form_index != record.selected_form.canonical_index
                || selected.bytes != record.instruction_bytes
            {
                return Err(RelocationError::EvidenceInvalid(
                    "retained canonical relocation form differs".into(),
                ));
            }
            let instruction_address = self
                .emission_base
                .checked_add(record.instruction_offset)
                .ok_or_else(|| {
                    RelocationError::EvidenceInvalid("instruction address overflows".into())
                })?;
            let retained_intent = match &record.target {
                RelocationTarget::External { expression } => Some(expression.intent),
                RelocationTarget::Local { .. } => None,
            };
            let expected_rule = match record.kind {
                RelocationKind::MachoChainedPtr64 => RelocationOriginRule::ChainedImport,
                RelocationKind::X86Rel8
                | RelocationKind::X86Rel32
                | RelocationKind::X86RipRel32 => RelocationOriginRule::NextInstruction,
                RelocationKind::X86Abs32
                | RelocationKind::X86Abs64
                | RelocationKind::DataAbs32Le
                | RelocationKind::DataAbs64Le
                | RelocationKind::DataAbs32Be
                | RelocationKind::DataAbs64Be
                    if retained_intent.is_some_and(RelocationIntent::is_object) =>
                {
                    RelocationOriginRule::ObjectRecord
                }
                RelocationKind::X86Abs32
                | RelocationKind::X86Abs64
                | RelocationKind::DataAbs32Le
                | RelocationKind::DataAbs64Le
                | RelocationKind::DataAbs32Be
                | RelocationKind::DataAbs64Be => RelocationOriginRule::Absolute,
                RelocationKind::Arm64Rel19x4 | RelocationKind::Arm64Rel26x4 => {
                    RelocationOriginRule::InstructionAddress
                }
                RelocationKind::Arm64Page21 => RelocationOriginRule::InstructionPage,
                RelocationKind::Arm64PageOffset12Add | RelocationKind::Arm64PageOffset12Ldr64 => {
                    RelocationOriginRule::TargetPage
                }
            };
            let expected_origin = match expected_rule {
                RelocationOriginRule::Absolute
                | RelocationOriginRule::ObjectRecord
                | RelocationOriginRule::ChainedImport => 0,
                RelocationOriginRule::InstructionAddress => instruction_address,
                RelocationOriginRule::NextInstruction => instruction_address
                    .checked_add(record.instruction_width)
                    .ok_or_else(|| {
                        RelocationError::EvidenceInvalid("relocation origin overflows".into())
                    })?,
                RelocationOriginRule::InstructionPage => instruction_address & !0xfff,
                RelocationOriginRule::TargetPage => record.resolved_target & !0xfff,
            };
            let retained_addend = match &record.target {
                RelocationTarget::External { expression } => expression.addend,
                RelocationTarget::Local { addend, .. } => *addend,
            };
            let expected_displacement = match expected_rule {
                RelocationOriginRule::ChainedImport => Some(
                    chained_import_field(record.resolved_target, retained_addend)
                        .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?,
                ),
                RelocationOriginRule::ObjectRecord => Some(
                    object_record_field(record.object_record.as_ref(), record.resolved_target)
                        .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?,
                ),
                _ if record.kind == RelocationKind::Arm64Page21 => {
                    i128::from(record.resolved_target & !0xfff)
                        .checked_sub(i128::from(record.origin_address))
                }
                _ => i128::from(record.resolved_target)
                    .checked_sub(i128::from(record.origin_address)),
            };
            if record.origin_rule != expected_rule
                || record.origin_address != expected_origin
                || expected_displacement != Some(record.encoded_displacement)
            {
                return Err(RelocationError::EvidenceInvalid(
                    "retained relocation origin or displacement differs".into(),
                ));
            }
            match &record.target {
                RelocationTarget::Local { label, addend } => {
                    let label_offset = self.labels.get(label).ok_or_else(|| {
                        RelocationError::EvidenceInvalid(
                            "retained local relocation label is absent".into(),
                        )
                    })?;
                    let target = checked_target(
                        self.emission_base
                            .checked_add(*label_offset)
                            .ok_or_else(|| {
                                RelocationError::EvidenceInvalid(
                                    "retained local relocation target overflows".into(),
                                )
                            })?,
                        *addend,
                    )?;
                    if record.resolved_target != target
                        || record.resolver.is_some()
                        || record.object_record.is_some()
                    {
                        return Err(RelocationError::EvidenceInvalid(
                            "retained local relocation resolution differs".into(),
                        ));
                    }
                }
                RelocationTarget::External { expression } => {
                    if record.resolver.is_none() {
                        return Err(RelocationError::EvidenceInvalid(
                            "external relocation resolver identity is absent".into(),
                        ));
                    }
                    if !expression.intent.admits_kind(record.kind) {
                        return Err(RelocationError::EvidenceInvalid(
                            "retained relocation intent does not admit its kind".into(),
                        ));
                    }
                    validate_object_record(
                        record.object_record.as_ref(),
                        expression,
                        self.emission_base,
                        record.instruction_offset,
                    )
                    .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?;
                }
            }
        }
        validate_emitted_page_pairs(&self.records)?;
        Ok(())
    }
}

/// The ISA operand class of an instruction relocation's field, and the
/// field's range in encoded-displacement terms (minimum, maximum, step).
pub(super) fn relocation_field_range(kind: RelocationKind) -> Option<(i128, i128, i128)> {
    Some(match kind {
        RelocationKind::X86Rel8 => (i128::from(i8::MIN), i128::from(i8::MAX), 1),
        RelocationKind::X86Rel32 => (i128::from(i32::MIN), i128::from(i32::MAX), 1),
        RelocationKind::X86Abs32 => (0, i128::from(u32::MAX), 1),
        RelocationKind::X86Abs64 => (0, i128::from(u64::MAX), 1),
        RelocationKind::Arm64Rel19x4 => (-(1_i128 << 20), (1_i128 << 20) - 4, 4),
        RelocationKind::Arm64Rel26x4 => (-(1_i128 << 27), (1_i128 << 27) - 4, 4),
        _ => return None,
    })
}

fn relocation_operand_class(kind: RelocationKind) -> Option<&'static str> {
    Some(match kind {
        RelocationKind::X86Rel8 | RelocationKind::X86Rel32 => "relative",
        RelocationKind::X86Abs32 => "immediate",
        RelocationKind::X86Abs64 => "displacement",
        RelocationKind::Arm64Rel19x4 | RelocationKind::Arm64Rel26x4 => "label",
        _ => return None,
    })
}

/// The template value of an encoded displacement. Templates measure branch
/// targets from the instruction's first byte; x86 relocations measure them
/// from the next instruction.
/// Absolute fields are unsigned; the x86 template classes are signed, so an
/// address above the signed maximum is its two's-complement field value.
fn relocation_template_value(kind: RelocationKind, width: u64, displacement: i128) -> i128 {
    let wrap = |bits: u32| {
        if displacement >= 1_i128 << (bits - 1) && displacement < 1_i128 << bits {
            displacement - (1_i128 << bits)
        } else {
            displacement
        }
    };
    match kind {
        RelocationKind::X86Rel8 | RelocationKind::X86Rel32 => displacement + i128::from(width),
        RelocationKind::X86Abs32 => wrap(32),
        RelocationKind::X86Abs64 => wrap(64),
        _ => displacement,
    }
}

fn relocation_values(
    architecture: RelocationArchitecture,
    kind: RelocationKind,
    operand: &str,
    value: i128,
) -> Result<BTreeMap<String, assembly::HoleValue>, RelocationError> {
    let class = relocation_operand_class(kind).ok_or_else(|| {
        RelocationError::InvalidStatement(
            "relocation kind has no instruction operand to encode".into(),
        )
    })?;
    Ok(BTreeMap::from([(
        operand.to_owned(),
        assembly::HoleValue {
            value,
            class: Some(assembly::qualified(architecture.assembly(), class)),
            target: None,
        },
    )]))
}

/// Compile one instruction relocation and choose its width: the shortest
/// form whose operand field holds exactly the kind's range.
pub(super) fn compile_relocation_form(
    architecture: RelocationArchitecture,
    kind: RelocationKind,
    operand: &str,
    template: &str,
) -> Result<(AssemblyProgram, u64), RelocationError> {
    let (minimum, maximum, step) = relocation_field_range(kind).ok_or_else(|| {
        RelocationError::InvalidStatement(
            "relocation kind has no instruction operand to encode".into(),
        )
    })?;
    let class = relocation_operand_class(kind).unwrap_or_default();
    let available = BTreeMap::from([(
        operand.to_owned(),
        assembly::StaticType::from_spec(
            architecture.assembly(),
            &assembly::qualified(architecture.assembly(), class),
            "the relocation target",
        ),
    )]);
    let program = assembly::compile(architecture.assembly(), template, &available, true)
        .map_err(|error| RelocationError::Assembly(error.to_string()))?
        .program;
    if !program.hole_names().iter().any(|name| name == operand) {
        return Err(RelocationError::InvalidStatement(
            "relocation instruction template has no typed target operand".into(),
        ));
    }
    let widths = |value: i128| -> BTreeSet<u64> {
        relocation_values(architecture, kind, operand, value)
            .ok()
            .and_then(|values| assembly::emit_program_forms(&program, &values, None).ok())
            .map(|forms| forms.iter().map(|form| form.bytes.len() as u64).collect())
            .unwrap_or_default()
    };
    for width in widths(0) {
        let holds = |displacement: i128| {
            widths(relocation_template_value(kind, width, displacement)).contains(&width)
        };
        let middle = minimum + (maximum - minimum) / 2 / step * step;
        if [minimum, middle, middle + step, maximum]
            .into_iter()
            .all(&holds)
            && !(holds(minimum - step) && holds(maximum + step))
        {
            return Ok((program, width));
        }
    }
    Err(RelocationError::Assembly(format!(
        "`{template}` has no form whose `${operand}` field is exactly {kind:?}"
    )))
}

/// Every encoding of one instruction relocation at its compiled width.
pub(super) fn emit_relocation_forms(
    architecture: RelocationArchitecture,
    program: &AssemblyProgram,
    kind: RelocationKind,
    operand: &str,
    width: u64,
    displacement: i128,
) -> Result<Vec<assembly::EmittedAssemblyForm>, RelocationError> {
    let values = relocation_values(
        architecture,
        kind,
        operand,
        relocation_template_value(kind, width, displacement),
    )?;
    Ok(assembly::emit_program_forms(program, &values, None)
        .map_err(|error| RelocationError::Assembly(error.to_string()))?
        .into_iter()
        .filter(|form| form.bytes.len() as u64 == width)
        .collect())
}

pub(super) fn emit_x86_rip_relative_form(
    operand: &str,
    template: &str,
    value: i128,
) -> Result<assembly::EmittedAssemblyForm, RelocationError> {
    let kind = RelocationKind::X86RipRel32;
    validate_relocation_value(RelocationArchitecture::X86_64, kind, value)
        .map_err(|()| RelocationError::Overflow { kind, value })?;
    let destination = x86_rip_relative_destination(operand, template)?;
    let rex = 0x48 | if destination >= 8 { 0x04 } else { 0 };
    let modrm = 0x05 | ((destination & 0x07) << 3);
    let mut bytes = vec![rex, 0x8b, modrm];
    bytes.extend_from_slice(&(value as i32).to_le_bytes());
    Ok(assembly::EmittedAssemblyForm {
        canonical_form_index: 0,
        bytes,
    })
}
pub(super) fn emit_arm64_page_form(
    kind: RelocationKind,
    operand: &str,
    template: &str,
    value: i128,
) -> Result<assembly::EmittedAssemblyForm, RelocationError> {
    validate_relocation_value(RelocationArchitecture::Arm64, kind, value).map_err(|()| {
        if matches!(kind, RelocationKind::Arm64PageOffset12Ldr64) && value % 8 != 0 {
            RelocationError::Alignment { kind, value }
        } else {
            RelocationError::Overflow { kind, value }
        }
    })?;
    let (base, destination) = arm64_page_template_registers(kind, operand, template)?;
    let word = match kind {
        RelocationKind::Arm64Page21 => {
            let pages = value / 4096;
            let encoded = (pages & ((1_i128 << 21) - 1)) as u32;
            let immlo = encoded & 0b11;
            let immhi = (encoded >> 2) & 0x7ffff;
            0x9000_0000 | (immlo << 29) | (immhi << 5) | u32::from(destination)
        }
        RelocationKind::Arm64PageOffset12Add => {
            0x9100_0000 | ((value as u32) << 10) | (u32::from(base) << 5) | u32::from(destination)
        }
        RelocationKind::Arm64PageOffset12Ldr64 => {
            0xf940_0000
                | (((value as u32) / 8) << 10)
                | (u32::from(base) << 5)
                | u32::from(destination)
        }
        _ => {
            return Err(RelocationError::InvalidStatement(
                "AArch64 page emission requires a page relocation kind".into(),
            ));
        }
    };
    Ok(assembly::EmittedAssemblyForm {
        canonical_form_index: 0,
        bytes: word.to_le_bytes().to_vec(),
    })
}

pub(super) fn emit_data_form(
    kind: RelocationKind,
    value: i128,
) -> Result<assembly::EmittedAssemblyForm, RelocationError> {
    validate_relocation_value(RelocationArchitecture::X86_64, kind, value)
        .map_err(|()| RelocationError::Overflow { kind, value })?;
    let bytes = match kind {
        RelocationKind::DataAbs32Le => (value as u32).to_le_bytes().to_vec(),
        RelocationKind::DataAbs64Le => (value as u64).to_le_bytes().to_vec(),
        RelocationKind::DataAbs32Be => (value as u32).to_be_bytes().to_vec(),
        RelocationKind::DataAbs64Be => (value as u64).to_be_bytes().to_vec(),
        _ => {
            return Err(RelocationError::InvalidStatement(
                "data emission requires a data relocation kind".into(),
            ));
        }
    };
    Ok(assembly::EmittedAssemblyForm {
        canonical_form_index: 0,
        bytes,
    })
}
pub(super) fn checked_target(target: u64, addend: i64) -> Result<u64, RelocationError> {
    if addend >= 0 {
        target
            .checked_add(addend as u64)
            .ok_or(RelocationError::InvalidStatement(
                "relocation target plus addend overflows UInt64".into(),
            ))
    } else {
        target
            .checked_sub(addend.unsigned_abs())
            .ok_or(RelocationError::InvalidStatement(
                "relocation target plus addend is negative".into(),
            ))
    }
}
pub(super) fn require_limit(
    name: &'static str,
    configured: u64,
    required: u64,
) -> Result<(), RelocationError> {
    if required > configured {
        Err(RelocationError::Limit {
            name,
            configured,
            required,
        })
    } else {
        Ok(())
    }
}
