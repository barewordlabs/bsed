//! Program.

use super::{
    AssemblyProgram, BTreeMap, BTreeSet, Deserialize, Digest, RelocationArchitecture,
    RelocationEmission, RelocationError, RelocationIntent, RelocationKind, Serialize, Sha256,
    assembly, checked_target, compile_relocation_form, emit_arm64_page_form, emit_data_form,
    emit_relocation_forms, emit_x86_rip_relative_form, relocation_field_range, require_limit,
};

/// Relocatable-object container that owns one emitted relocation record.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelocationObjectContainer {
    Elf,
    Macho,
    Coff,
}
impl RelocationObjectContainer {
    pub(super) const fn intent(self) -> RelocationIntent {
        match self {
            Self::Elf => RelocationIntent::ElfObject,
            Self::Macho => RelocationIntent::MachoObject,
            Self::Coff => RelocationIntent::CoffObject,
        }
    }
}
/// One cartridge-emitted relocatable-object relocation record.
///
/// Carve never chooses a section, symbol index, or relocation type; the
/// selected leaf owns that vocabulary and returns it as evidence. Carve owns
/// only the encoded field value the record describes.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct RelocationObjectRecord {
    pub container: RelocationObjectContainer,
    /// Container-owned section that holds the emitted field.
    pub section: String,
    /// Offset of the emitted field inside `section`, owned by the leaf.
    pub section_offset: u64,
    /// Object-file coordinate of the emitted field. Carve reconstructs this
    /// from the emission base and instruction offset and rejects any other
    /// value, so a record can never describe a field it does not cover.
    pub field_offset: u64,
    pub symbol: String,
    pub symbol_index: u64,
    pub relocation_type: u64,
    pub relocation_type_name: String,
    /// `Some` when the container stores the addend inside the record and the
    /// emitted field must therefore be zero; `None` when the addend is stored
    /// in the emitted field itself.
    pub explicit_addend: Option<i64>,
}

/// Opaque format/ABI-owned external target expression.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct RelocationExpression {
    pub intent: RelocationIntent,
    pub symbol: String,
    pub addend: i64,
}
/// One local or external target.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RelocationTarget {
    Local { label: String, addend: i64 },
    External { expression: RelocationExpression },
}
/// Authored relocation-aware assembly statement.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "statement", rename_all = "snake_case")]
pub enum RelocationStatement {
    Label {
        name: String,
    },
    Instruction {
        text: String,
    },
    Relocation {
        template: String,
        operand: String,
        kind: RelocationKind,
        target: RelocationTarget,
    },
}

/// Closed resource bounds for compilation and emission. The defaults follow
/// the program itself; an explicit caller bound is honored as given.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelocationLimits {
    pub statements: u64,
    pub labels: u64,
    pub symbols: u64,
    pub expressions: u64,
    pub resolver_calls: u64,
    pub records: u64,
    pub emitted_bytes: u64,
}
impl Default for RelocationLimits {
    fn default() -> Self {
        Self {
            statements: u64::MAX,
            labels: u64::MAX,
            symbols: u64::MAX,
            expressions: u64::MAX,
            resolver_calls: u64::MAX,
            records: u64::MAX,
            emitted_bytes: u64::MAX,
        }
    }
}
impl RelocationLimits {
    pub(super) fn validate(self) -> Result<Self, RelocationError> {
        for (name, configured) in [
            ("statements", self.statements),
            ("labels", self.labels),
            ("symbols", self.symbols),
            ("expressions", self.expressions),
            ("resolver_calls", self.resolver_calls),
            ("records", self.records),
            ("emitted_bytes", self.emitted_bytes),
        ] {
            if configured == 0 {
                return Err(RelocationError::Limit {
                    name,
                    configured,
                    required: 1,
                });
            }
        }
        Ok(self)
    }
}

/// Stable resolver identity expected on every returned resolution.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct RelocationResolverIdentity {
    pub id: String,
    pub version: String,
}
/// Complete external-resolution request.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelocationRequest {
    pub architecture: RelocationArchitecture,
    pub kind: RelocationKind,
    /// Digest of the artifact the emission is bound to.
    pub artifact_sha256: String,
    pub emission_base: u64,
    pub instruction_offset: u64,
    pub instruction_width: u64,
    pub expression: RelocationExpression,
}
/// Resolver-owned target coordinate and optional object relocation record.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ResolvedRelocation {
    pub resolver: RelocationResolverIdentity,
    pub target: u64,
    /// Digest of the evidence the resolver used to reach this target.
    pub evidence_sha256: String,
    /// Present exactly when the request used a relocatable-object intent.
    #[serde(default)]
    pub object_record: Option<RelocationObjectRecord>,
}
/// Object-safe, read-only external symbol resolver.
pub trait RelocationResolver {
    fn identity(&self) -> RelocationResolverIdentity;
    fn resolve(&self, request: &RelocationRequest) -> Result<ResolvedRelocation, String>;
}

/// Architectural origin used to calculate an encoded displacement.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelocationOriginRule {
    Absolute,
    InstructionAddress,
    NextInstruction,
    InstructionPage,
    TargetPage,
    /// Field value declared by one relocatable-object relocation record.
    ObjectRecord,
    /// Packed Mach-O chained-import field; the coordinate is an import
    /// ordinal rather than an address.
    ChainedImport,
}
/// Exact encoded field inside one selected instruction.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelocationFieldRange {
    pub byte_start: u64,
    pub byte_end: u64,
    pub bit_start: u8,
    pub bit_width: u8,
}
/// Canonical assembly form selected for one relocation instruction.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelocationInstructionForm {
    pub canonical_index: u64,
    pub template: String,
    pub operand: String,
    pub operand_type: String,
}
/// Deterministic layout choice retained for one relocation instruction.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelocationLayoutDecision {
    pub iteration: u64,
    pub candidate_count: u64,
    pub selected_width: u64,
    pub converged: bool,
    pub shortest_then_lexicographic: bool,
}

/// One emitted relocation record.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelocationRecord {
    pub statement_index: u64,
    pub instruction_offset: u64,
    pub instruction_width: u64,
    pub kind: RelocationKind,
    pub target: RelocationTarget,
    pub resolved_target: u64,
    pub encoded_displacement: i128,
    pub selected_form: RelocationInstructionForm,
    #[serde(with = "crate::model::bytes_hex")]
    pub instruction_bytes: Vec<u8>,
    pub field_ranges: Vec<RelocationFieldRange>,
    pub origin_rule: RelocationOriginRule,
    pub origin_address: u64,
    pub layout: RelocationLayoutDecision,
    pub resolver: Option<RelocationResolverIdentity>,
    /// Present exactly when an external resolver supplied this record.
    pub evidence_sha256: Option<String>,
    /// Present exactly when this record used a relocatable-object intent.
    #[serde(default)]
    pub object_record: Option<RelocationObjectRecord>,
}
/// Exact work charged by one successful emission.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelocationCharge {
    pub statements: u64,
    pub labels: u64,
    pub symbols: u64,
    pub expressions: u64,
    pub resolver_calls: u64,
    pub records: u64,
    pub emitted_bytes: u64,
}

#[derive(Clone, Debug)]
pub(super) enum CompiledStatement {
    Label {
        name: String,
    },
    Instruction {
        bytes: Vec<u8>,
    },
    Relocation {
        template: String,
        operand: String,
        kind: RelocationKind,
        target: RelocationTarget,
        program: Option<AssemblyProgram>,
        width: u64,
    },
}

/// Compile-before-emission relocation program.
#[derive(Clone, Debug)]
pub struct RelocationEmissionProgram {
    pub(super) architecture: RelocationArchitecture,
    pub(super) statements: Vec<CompiledStatement>,
    pub(super) labels: BTreeMap<String, u64>,
    pub(super) limits: RelocationLimits,
    pub(super) compiled_bytes: u64,
    pub(super) symbol_count: u64,
}
impl RelocationEmissionProgram {
    /// Architecture fixed when this program was compiled.
    #[must_use]
    pub const fn architecture(&self) -> RelocationArchitecture {
        self.architecture
    }

    /// Compile and lay out one bounded statement sequence.
    pub fn compile(
        architecture: RelocationArchitecture,
        statements: &[RelocationStatement],
        limits: RelocationLimits,
    ) -> Result<Self, RelocationError> {
        let limits = limits.validate()?;
        let statement_count = u64::try_from(statements.len()).unwrap_or(u64::MAX);
        require_limit("statements", limits.statements, statement_count)?;
        let expression_count = u64::try_from(
            statements
                .iter()
                .filter(|statement| matches!(statement, RelocationStatement::Relocation { .. }))
                .count(),
        )
        .unwrap_or(u64::MAX);
        require_limit("expressions", limits.expressions, expression_count)?;
        require_limit("records", limits.records, expression_count)?;
        if statements.is_empty() {
            return Err(RelocationError::InvalidStatement(
                "relocation program may not be empty".into(),
            ));
        }

        let mut compiled = Vec::with_capacity(statements.len());
        let mut labels = BTreeMap::new();
        let mut offset = 0_u64;
        let mut symbols = BTreeSet::new();
        for statement in statements {
            match statement {
                RelocationStatement::Label { name } => {
                    validate_identifier(name, "label")?;
                    if labels.insert(name.clone(), offset).is_some() {
                        return Err(RelocationError::DuplicateLabel(name.clone()));
                    }
                    require_limit(
                        "labels",
                        limits.labels,
                        u64::try_from(labels.len()).unwrap_or(u64::MAX),
                    )?;
                    compiled.push(CompiledStatement::Label { name: name.clone() });
                }
                RelocationStatement::Instruction { text } => {
                    let bytes = assembly::assemble(architecture.assembly(), text)
                        .map_err(|error| RelocationError::Assembly(error.to_string()))?
                        .into_iter()
                        .next()
                        .ok_or_else(|| {
                            RelocationError::Assembly(
                                "instruction has no canonical encoding".into(),
                            )
                        })?;
                    offset = checked_add(offset, bytes.len() as u64, "emitted byte layout")?;
                    require_limit("emitted_bytes", limits.emitted_bytes, offset)?;
                    compiled.push(CompiledStatement::Instruction { bytes });
                }
                RelocationStatement::Relocation {
                    template,
                    operand,
                    kind,
                    target,
                } => {
                    validate_identifier(operand, "relocation operand")?;
                    kind.validate_architecture(architecture)?;
                    validate_target(target)?;
                    if let RelocationTarget::External { expression } = target {
                        if !expression.intent.admits_kind(*kind) {
                            return Err(RelocationError::UnsupportedIntent(
                                expression.intent.namespace().into(),
                            ));
                        }
                        if expression.intent == RelocationIntent::MachoChainedFixup
                            || expression.intent == RelocationIntent::MachoAuthenticatedPointer
                        {
                            validate_chained_addend(expression.addend)?;
                        }
                        symbols.insert((expression.intent, expression.symbol.clone()));
                        require_limit(
                            "symbols",
                            limits.symbols,
                            u64::try_from(symbols.len()).unwrap_or(u64::MAX),
                        )?;
                    }
                    let (program, width) = match kind {
                        RelocationKind::DataAbs32Le
                        | RelocationKind::DataAbs64Le
                        | RelocationKind::DataAbs32Be
                        | RelocationKind::DataAbs64Be => {
                            validate_data_template(*kind, operand, template)?;
                            (
                                None,
                                if matches!(
                                    kind,
                                    RelocationKind::DataAbs32Le | RelocationKind::DataAbs32Be
                                ) {
                                    4
                                } else {
                                    8
                                },
                            )
                        }
                        RelocationKind::Arm64Page21
                        | RelocationKind::Arm64PageOffset12Add
                        | RelocationKind::Arm64PageOffset12Ldr64 => {
                            validate_arm64_page_template(*kind, operand, template)?;
                            (None, 4)
                        }
                        RelocationKind::MachoChainedPtr64 => {
                            validate_macho_chained_template(operand, template)?;
                            if !matches!(target, RelocationTarget::External { .. }) {
                                return Err(RelocationError::InvalidStatement(
                                    "Mach-O chained fixup requires one external import expression"
                                        .into(),
                                ));
                            }
                            (None, 8)
                        }
                        RelocationKind::X86RipRel32 => {
                            validate_x86_rip_relative_template(operand, template)?;
                            (None, 7)
                        }
                        _ => {
                            let (program, width) =
                                compile_relocation_form(architecture, *kind, operand, template)?;
                            (Some(program), width)
                        }
                    };
                    offset = checked_add(offset, width, "emitted byte layout")?;
                    require_limit("emitted_bytes", limits.emitted_bytes, offset)?;
                    compiled.push(CompiledStatement::Relocation {
                        template: template.clone(),
                        operand: operand.clone(),
                        kind: *kind,
                        target: target.clone(),
                        program,
                        width,
                    });
                }
            }
        }

        for statement in &compiled {
            if let CompiledStatement::Relocation {
                target: RelocationTarget::Local { label, .. },
                ..
            } = statement
                && !labels.contains_key(label)
            {
                return Err(RelocationError::UnknownLabel(label.clone()));
            }
        }
        validate_compiled_page_pairs(&compiled)?;

        Ok(Self {
            architecture,
            statements: compiled,
            labels,
            limits,
            compiled_bytes: offset,
            symbol_count: u64::try_from(symbols.len()).unwrap_or(u64::MAX),
        })
    }

    /// Emit exact bytes and relocation records at one base address.
    pub fn emit(
        &self,
        artifact_sha256: &str,
        emission_base: u64,
        resolver: Option<&dyn RelocationResolver>,
    ) -> Result<RelocationEmission, RelocationError> {
        validate_digest(artifact_sha256)?;
        let expected_resolver = resolver.map(RelocationResolver::identity);
        if let Some(identity) = &expected_resolver {
            validate_identity(identity)?;
        }
        let mut bytes = Vec::with_capacity(self.compiled_bytes as usize);
        let mut records = Vec::new();
        let mut resolved_expressions = BTreeMap::<RelocationExpression, ResolvedRelocation>::new();
        let mut charge = RelocationCharge {
            statements: u64::try_from(self.statements.len()).unwrap_or(u64::MAX),
            labels: u64::try_from(self.labels.len()).unwrap_or(u64::MAX),
            symbols: self.symbol_count,
            expressions: self
                .statements
                .iter()
                .filter(|statement| matches!(statement, CompiledStatement::Relocation { .. }))
                .count()
                .try_into()
                .unwrap_or(u64::MAX),
            records: 0,
            ..RelocationCharge::default()
        };

        for (statement_index, statement) in self.statements.iter().enumerate() {
            match statement {
                CompiledStatement::Label { name } => {
                    debug_assert_eq!(self.labels.get(name).copied(), Some(bytes.len() as u64));
                }
                CompiledStatement::Instruction { bytes: instruction } => {
                    bytes.extend_from_slice(instruction);
                }
                CompiledStatement::Relocation {
                    template,
                    operand,
                    kind,
                    target,
                    program,
                    width,
                } => {
                    let instruction_offset = bytes.len() as u64;
                    let (resolved_target, resolver_identity, evidence_sha256, object_record) =
                        match target {
                            RelocationTarget::Local { label, addend } => {
                                let label_offset = *self
                                    .labels
                                    .get(label)
                                    .ok_or_else(|| RelocationError::UnknownLabel(label.clone()))?;
                                (
                                    checked_target(
                                        checked_add(
                                            emission_base,
                                            label_offset,
                                            "local label address",
                                        )?,
                                        *addend,
                                    )?,
                                    None,
                                    None,
                                    None,
                                )
                            }
                            RelocationTarget::External { expression } => {
                                if matches!(
                                    kind,
                                    RelocationKind::Arm64PageOffset12Add
                                        | RelocationKind::Arm64PageOffset12Ldr64
                                ) {
                                    let resolution =
                                        resolved_expressions.get(expression).ok_or_else(|| {
                                            RelocationError::InvalidStatement(
                                            "AArch64 page offset has no preceding page resolution"
                                                .into(),
                                        )
                                        })?;
                                    (
                                        checked_target(resolution.target, expression.addend)?,
                                        Some(resolution.resolver.clone()),
                                        Some(resolution.evidence_sha256.clone()),
                                        resolution.object_record.clone(),
                                    )
                                } else {
                                    let resolver =
                                        resolver.ok_or_else(|| RelocationError::Unresolved {
                                            intent: expression.intent,
                                            symbol: expression.symbol.clone(),
                                            message: "no relocation resolver was supplied".into(),
                                        })?;
                                    charge.resolver_calls =
                                        checked_add(charge.resolver_calls, 1, "resolver calls")?;
                                    require_limit(
                                        "resolver_calls",
                                        self.limits.resolver_calls,
                                        charge.resolver_calls,
                                    )?;
                                    let request = RelocationRequest {
                                        architecture: self.architecture,
                                        kind: *kind,
                                        artifact_sha256: artifact_sha256.to_owned(),
                                        emission_base,
                                        instruction_offset,
                                        instruction_width: *width,
                                        expression: expression.clone(),
                                    };
                                    let resolution =
                                        resolver.resolve(&request).map_err(|message| {
                                            RelocationError::Unresolved {
                                                intent: expression.intent,
                                                symbol: expression.symbol.clone(),
                                                message,
                                            }
                                        })?;
                                    if Some(&resolution.resolver) != expected_resolver.as_ref() {
                                        return Err(RelocationError::ResolverIdentityMismatch);
                                    }
                                    validate_object_record(
                                        resolution.object_record.as_ref(),
                                        expression,
                                        emission_base,
                                        instruction_offset,
                                    )?;
                                    if let Some(previous) = resolved_expressions.get(expression)
                                        && previous != &resolution
                                    {
                                        return Err(RelocationError::InconsistentResolution {
                                            intent: expression.intent,
                                            symbol: expression.symbol.clone(),
                                        });
                                    }
                                    resolved_expressions
                                        .insert(expression.clone(), resolution.clone());
                                    let coordinate = if *kind == RelocationKind::MachoChainedPtr64 {
                                        resolution.target
                                    } else {
                                        checked_target(resolution.target, expression.addend)?
                                    };
                                    (
                                        coordinate,
                                        Some(resolution.resolver),
                                        Some(resolution.evidence_sha256),
                                        resolution.object_record,
                                    )
                                }
                            }
                        };
                    let instruction_address =
                        checked_add(emission_base, instruction_offset, "instruction address")?;
                    let external_intent = match target {
                        RelocationTarget::External { expression } => Some(expression.intent),
                        RelocationTarget::Local { .. } => None,
                    };
                    let (origin_rule, origin) = match kind {
                        RelocationKind::MachoChainedPtr64 => {
                            (RelocationOriginRule::ChainedImport, 0)
                        }
                        RelocationKind::X86Rel8
                        | RelocationKind::X86Rel32
                        | RelocationKind::X86RipRel32 => (
                            RelocationOriginRule::NextInstruction,
                            checked_add(instruction_address, *width, "x86 next instruction")?,
                        ),
                        RelocationKind::X86Abs32
                        | RelocationKind::X86Abs64
                        | RelocationKind::DataAbs32Le
                        | RelocationKind::DataAbs64Le
                        | RelocationKind::DataAbs32Be
                        | RelocationKind::DataAbs64Be
                            if external_intent.is_some_and(RelocationIntent::is_object) =>
                        {
                            (RelocationOriginRule::ObjectRecord, 0)
                        }
                        RelocationKind::X86Abs32
                        | RelocationKind::X86Abs64
                        | RelocationKind::DataAbs32Le
                        | RelocationKind::DataAbs64Le
                        | RelocationKind::DataAbs32Be
                        | RelocationKind::DataAbs64Be => (RelocationOriginRule::Absolute, 0),
                        RelocationKind::Arm64Rel19x4 | RelocationKind::Arm64Rel26x4 => (
                            RelocationOriginRule::InstructionAddress,
                            instruction_address,
                        ),
                        RelocationKind::Arm64Page21 => (
                            RelocationOriginRule::InstructionPage,
                            instruction_address & !0xfff,
                        ),
                        RelocationKind::Arm64PageOffset12Add
                        | RelocationKind::Arm64PageOffset12Ldr64 => {
                            (RelocationOriginRule::TargetPage, resolved_target & !0xfff)
                        }
                    };
                    let authored_addend = match target {
                        RelocationTarget::External { expression } => expression.addend,
                        RelocationTarget::Local { addend, .. } => *addend,
                    };
                    let displacement = match origin_rule {
                        RelocationOriginRule::ChainedImport => {
                            Some(chained_import_field(resolved_target, authored_addend)?)
                        }
                        RelocationOriginRule::ObjectRecord => Some(object_record_field(
                            object_record.as_ref(),
                            resolved_target,
                        )?),
                        _ if *kind == RelocationKind::Arm64Page21 => {
                            i128::from(resolved_target & !0xfff).checked_sub(i128::from(origin))
                        }
                        _ => i128::from(resolved_target).checked_sub(i128::from(origin)),
                    }
                    .ok_or(RelocationError::Overflow {
                        kind: *kind,
                        value: i128::MIN,
                    })?;
                    validate_relocation_value(self.architecture, *kind, displacement).map_err(
                        |()| {
                            if matches!(
                                kind,
                                RelocationKind::Arm64Rel19x4 | RelocationKind::Arm64Rel26x4
                            ) && displacement % 4 != 0
                                || matches!(kind, RelocationKind::Arm64PageOffset12Ldr64)
                                    && displacement % 8 != 0
                            {
                                RelocationError::Alignment {
                                    kind: *kind,
                                    value: displacement,
                                }
                            } else {
                                RelocationError::Overflow {
                                    kind: *kind,
                                    value: displacement,
                                }
                            }
                        },
                    )?;
                    let candidates = if *kind == RelocationKind::X86RipRel32 {
                        vec![emit_x86_rip_relative_form(operand, template, displacement)?]
                    } else if *kind == RelocationKind::MachoChainedPtr64 {
                        vec![emit_macho_chained_form(operand, template, displacement)?]
                    } else if kind.is_page_kind() {
                        vec![emit_arm64_page_form(
                            *kind,
                            operand,
                            template,
                            displacement,
                        )?]
                    } else if let Some(program) = program {
                        emit_relocation_forms(
                            self.architecture,
                            program,
                            *kind,
                            operand,
                            *width,
                            displacement,
                        )?
                    } else {
                        vec![emit_data_form(*kind, displacement)?]
                    };
                    let candidate_count = u64::try_from(candidates.len()).unwrap_or(u64::MAX);
                    let selected = candidates
                        .into_iter()
                        .find(|candidate| candidate.bytes.len() as u64 == *width)
                        .ok_or(RelocationError::LayoutChanged)?;
                    bytes.extend_from_slice(&selected.bytes);
                    records.push(RelocationRecord {
                        statement_index: u64::try_from(statement_index).unwrap_or(u64::MAX),
                        instruction_offset,
                        instruction_width: *width,
                        kind: *kind,
                        target: target.clone(),
                        resolved_target,
                        encoded_displacement: displacement,
                        selected_form: RelocationInstructionForm {
                            canonical_index: selected.canonical_form_index,
                            template: template.clone(),
                            operand: operand.clone(),
                            operand_type: kind.operand_type().into(),
                        },
                        instruction_bytes: selected.bytes,
                        field_ranges: kind.field_ranges(*width),
                        origin_rule,
                        origin_address: origin,
                        layout: RelocationLayoutDecision {
                            iteration: 1,
                            candidate_count,
                            selected_width: *width,
                            converged: true,
                            shortest_then_lexicographic: true,
                        },
                        resolver: resolver_identity,
                        evidence_sha256,
                        object_record,
                    });
                    charge.records = checked_add(charge.records, 1, "relocation records")?;
                    require_limit("records", self.limits.records, charge.records)?;
                }
            }
        }
        charge.emitted_bytes = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        require_limit(
            "emitted_bytes",
            self.limits.emitted_bytes,
            charge.emitted_bytes,
        )?;
        if charge.emitted_bytes != self.compiled_bytes {
            return Err(RelocationError::LayoutChanged);
        }
        let mut emission = RelocationEmission {
            architecture: self.architecture,
            artifact_sha256: artifact_sha256.to_owned(),
            emission_base,
            bytes,
            labels: self.labels.clone(),
            records,
            charge,
            emission_sha256: String::new(),
        };
        emission.emission_sha256 = relocation_emission_digest(&emission)?;
        Ok(emission)
    }
}

pub(super) fn relocation_emission_digest(
    emission: &RelocationEmission,
) -> Result<String, RelocationError> {
    #[derive(Serialize)]
    struct Body<'a> {
        architecture: RelocationArchitecture,
        artifact_sha256: &'a str,
        emission_base: u64,
        #[serde(with = "crate::model::bytes_hex")]
        bytes: &'a [u8],
        labels: &'a BTreeMap<String, u64>,
        records: &'a [RelocationRecord],
        charge: RelocationCharge,
    }

    let encoded = serde_json::to_vec(&Body {
        architecture: emission.architecture,
        artifact_sha256: &emission.artifact_sha256,
        emission_base: emission.emission_base,
        bytes: &emission.bytes,
        labels: &emission.labels,
        records: &emission.records,
        charge: emission.charge,
    })
    .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?;
    let length = u64::try_from(encoded.len())
        .map_err(|_| RelocationError::EvidenceInvalid("emission evidence exceeds UInt64".into()))?;
    let mut hasher = Sha256::new();
    hasher.update(b"splice-relocation-emission\0");
    hasher.update(length.to_be_bytes());
    hasher.update(encoded);
    Ok(format!("sha256:{}", hex::encode(hasher.finalize())))
}
pub(super) fn validate_digest(value: &str) -> Result<(), RelocationError> {
    let digest = value.strip_prefix("sha256:").unwrap_or(value);
    if digest.len() == 64
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        Ok(())
    } else {
        Err(RelocationError::InvalidDigest(value.to_owned()))
    }
}

pub(super) fn validate_target(target: &RelocationTarget) -> Result<(), RelocationError> {
    match target {
        RelocationTarget::Local { label, .. } => validate_identifier(label, "label"),
        RelocationTarget::External { expression } => {
            if expression.symbol.is_empty() || expression.symbol.contains('\0') {
                return Err(RelocationError::InvalidIdentifier {
                    subject: "symbol",
                    value: expression.symbol.clone(),
                });
            }
            Ok(())
        }
    }
}
pub(super) fn validate_identifier(
    value: &str,
    subject: &'static str,
) -> Result<(), RelocationError> {
    let mut bytes = value.bytes();
    let valid_first = bytes
        .next()
        .is_some_and(|byte| byte == b'_' || byte.is_ascii_alphabetic());
    if !valid_first || !bytes.all(|byte| byte == b'_' || byte.is_ascii_alphanumeric()) {
        return Err(RelocationError::InvalidIdentifier {
            subject,
            value: value.to_owned(),
        });
    }
    Ok(())
}
pub(super) fn validate_identity(
    identity: &RelocationResolverIdentity,
) -> Result<(), RelocationError> {
    if identity.id.is_empty()
        || !identity.id.bytes().all(|byte| {
            byte == b'.' || byte == b'_' || byte == b'-' || byte.is_ascii_alphanumeric()
        })
        || !identity
            .id
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
    {
        return Err(RelocationError::InvalidIdentifier {
            subject: "resolver",
            value: identity.id.clone(),
        });
    }
    if identity.version.is_empty() || identity.version.contains('\0') {
        return Err(RelocationError::InvalidIdentifier {
            subject: "resolver version",
            value: identity.version.clone(),
        });
    }
    Ok(())
}
pub(super) fn checked_add(left: u64, right: u64, subject: &str) -> Result<u64, RelocationError> {
    left.checked_add(right)
        .ok_or_else(|| RelocationError::InvalidStatement(format!("{subject} overflows UInt64")))
}

pub(super) fn validate_data_template(
    kind: RelocationKind,
    operand: &str,
    template: &str,
) -> Result<(), RelocationError> {
    let prefix = match kind {
        RelocationKind::DataAbs32Le => "u32le",
        RelocationKind::DataAbs64Le => "u64le",
        RelocationKind::DataAbs32Be => "u32be",
        RelocationKind::DataAbs64Be => "u64be",
        _ => {
            return Err(RelocationError::InvalidStatement(
                "relocation data template requires a data relocation kind".into(),
            ));
        }
    };
    let expected = format!("{prefix} ${operand}");
    if template.trim() == expected {
        Ok(())
    } else {
        Err(RelocationError::InvalidStatement(format!(
            "relocation data template must be exactly `{expected}`"
        )))
    }
}

pub(super) fn x86_rip_relative_destination(
    operand: &str,
    template: &str,
) -> Result<u8, RelocationError> {
    let normalized: String = template
        .chars()
        .filter(|character| !character.is_ascii_whitespace())
        .collect();
    let hole = format!("${operand}");
    let (destination, address) = normalized
        .strip_prefix("mov")
        .and_then(|body| body.split_once(','))
        .ok_or_else(|| {
            RelocationError::InvalidStatement(
                "x86-64 RIP-relative relocation must be `mov r64, [rip + $OPERAND]`".into(),
            )
        })?;
    if address != format!("[rip+{hole}]") {
        return Err(RelocationError::InvalidStatement(format!(
            "x86-64 RIP-relative relocation must use `${operand}` as its displacement"
        )));
    }
    const REGISTERS: [&str; 16] = [
        "rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12",
        "r13", "r14", "r15",
    ];
    REGISTERS
        .iter()
        .position(|register| *register == destination)
        .and_then(|index| u8::try_from(index).ok())
        .ok_or_else(|| {
            RelocationError::InvalidStatement(
                "x86-64 RIP-relative relocation requires a 64-bit GPR destination".into(),
            )
        })
}
pub(super) fn validate_x86_rip_relative_template(
    operand: &str,
    template: &str,
) -> Result<(), RelocationError> {
    x86_rip_relative_destination(operand, template).map(|_| ())
}

pub(super) fn normalized_page_template(template: &str) -> String {
    template
        .chars()
        .filter(|character| !character.is_ascii_whitespace())
        .collect()
}
pub(super) fn parse_arm64_x_register(value: &str) -> Option<u8> {
    value
        .strip_prefix('x')?
        .parse::<u8>()
        .ok()
        .filter(|register| *register <= 30)
}
pub(super) fn arm64_page_template_registers(
    kind: RelocationKind,
    operand: &str,
    template: &str,
) -> Result<(u8, u8), RelocationError> {
    let template = normalized_page_template(template);
    let hole = format!("${operand}");
    match kind {
        RelocationKind::Arm64Page21 => {
            let (destination, immediate) = template
                .strip_prefix("adrp")
                .and_then(|body| body.split_once(','))
                .ok_or_else(|| {
                    RelocationError::InvalidStatement(
                        "AArch64 page relocation must be `adrp xN, $OPERAND`".into(),
                    )
                })?;
            let destination = parse_arm64_x_register(destination).ok_or_else(|| {
                RelocationError::InvalidStatement(
                    "AArch64 page relocation requires destination x0 through x30".into(),
                )
            })?;
            if immediate != hole {
                return Err(RelocationError::InvalidStatement(format!(
                    "AArch64 page relocation must use `${operand}` as its immediate"
                )));
            }
            Ok((destination, destination))
        }
        RelocationKind::Arm64PageOffset12Add => {
            let operands = template
                .strip_prefix("add")
                .map(|body| body.split(',').collect::<Vec<_>>())
                .filter(|parts| parts.len() == 3)
                .ok_or_else(|| {
                    RelocationError::InvalidStatement(
                        "AArch64 page add relocation must be `add xN, xN, $OPERAND`".into(),
                    )
                })?;
            let destination = parse_arm64_x_register(operands[0]).ok_or_else(|| {
                RelocationError::InvalidStatement(
                    "AArch64 page add relocation requires destination x0 through x30".into(),
                )
            })?;
            let base = parse_arm64_x_register(operands[1]).ok_or_else(|| {
                RelocationError::InvalidStatement(
                    "AArch64 page add relocation requires base x0 through x30".into(),
                )
            })?;
            if destination != base || operands[2] != hole {
                return Err(RelocationError::InvalidStatement(format!(
                    "AArch64 page add relocation must be `add xN, xN, ${operand}`"
                )));
            }
            Ok((base, destination))
        }
        RelocationKind::Arm64PageOffset12Ldr64 => {
            let (destination, base, immediate) = template
                .strip_prefix("ldr")
                .and_then(|body| body.split_once(",["))
                .and_then(|(destination, address)| {
                    address
                        .strip_suffix(']')
                        .and_then(|address| address.split_once(','))
                        .map(|(base, immediate)| (destination, base, immediate))
                })
                .ok_or_else(|| {
                    RelocationError::InvalidStatement(
                        "AArch64 page load relocation must be `ldr xN, [xM, $OPERAND]`".into(),
                    )
                })?;
            let destination = parse_arm64_x_register(destination).ok_or_else(|| {
                RelocationError::InvalidStatement(
                    "AArch64 page load relocation requires destination x0 through x30".into(),
                )
            })?;
            let base = parse_arm64_x_register(base).ok_or_else(|| {
                RelocationError::InvalidStatement(
                    "AArch64 page load relocation requires base x0 through x30".into(),
                )
            })?;
            if immediate != hole {
                return Err(RelocationError::InvalidStatement(format!(
                    "AArch64 page load relocation must use `${operand}` as its offset"
                )));
            }
            Ok((base, destination))
        }
        _ => Err(RelocationError::InvalidStatement(
            "AArch64 page template requires a page relocation kind".into(),
        )),
    }
}
pub(super) fn validate_arm64_page_template(
    kind: RelocationKind,
    operand: &str,
    template: &str,
) -> Result<(), RelocationError> {
    arm64_page_template_registers(kind, operand, template).map(|_| ())
}

pub(super) fn validate_compiled_page_pairs(
    statements: &[CompiledStatement],
) -> Result<(), RelocationError> {
    for (index, statement) in statements.iter().enumerate() {
        let CompiledStatement::Relocation {
            template,
            operand,
            kind,
            target,
            ..
        } = statement
        else {
            continue;
        };
        match kind {
            RelocationKind::Arm64Page21 => {
                let Some(CompiledStatement::Relocation {
                    template: offset_template,
                    operand: offset_operand,
                    kind:
                        offset_kind @ (RelocationKind::Arm64PageOffset12Add
                        | RelocationKind::Arm64PageOffset12Ldr64),
                    target: offset_target,
                    ..
                }) = statements.get(index + 1)
                else {
                    return Err(RelocationError::InvalidStatement(
                        "AArch64 page relocation must be followed immediately by one page offset"
                            .into(),
                    ));
                };
                if !matches!(target, RelocationTarget::External { .. }) || target != offset_target {
                    return Err(RelocationError::InvalidStatement(
                        "AArch64 page pair must reference one identical external expression".into(),
                    ));
                }
                let (page_register, _) = arm64_page_template_registers(*kind, operand, template)?;
                let (offset_base, _) =
                    arm64_page_template_registers(*offset_kind, offset_operand, offset_template)?;
                if page_register != offset_base {
                    return Err(RelocationError::InvalidStatement(
                        "AArch64 page pair must use the ADRP destination as its offset base".into(),
                    ));
                }
            }
            RelocationKind::Arm64PageOffset12Add | RelocationKind::Arm64PageOffset12Ldr64
                if !matches!(
                    index.checked_sub(1).and_then(|prior| statements.get(prior)),
                    Some(CompiledStatement::Relocation {
                        kind: RelocationKind::Arm64Page21,
                        ..
                    })
                ) =>
            {
                return Err(RelocationError::InvalidStatement(
                    "AArch64 page offset must immediately follow a page relocation".into(),
                ));
            }
            RelocationKind::Arm64PageOffset12Add | RelocationKind::Arm64PageOffset12Ldr64 => {}
            _ => {}
        }
    }
    Ok(())
}
pub(super) fn validate_emitted_page_pairs(
    records: &[RelocationRecord],
) -> Result<(), RelocationError> {
    for (index, record) in records.iter().enumerate() {
        match record.kind {
            RelocationKind::Arm64Page21 => {
                let Some(offset) = records.get(index + 1).filter(|offset| {
                    matches!(
                        offset.kind,
                        RelocationKind::Arm64PageOffset12Add
                            | RelocationKind::Arm64PageOffset12Ldr64
                    )
                }) else {
                    return Err(RelocationError::EvidenceInvalid(
                        "retained AArch64 page pair is incomplete".into(),
                    ));
                };
                let expected_offset = record
                    .instruction_offset
                    .checked_add(record.instruction_width)
                    .ok_or_else(|| {
                        RelocationError::EvidenceInvalid(
                            "retained AArch64 page pair range overflows".into(),
                        )
                    })?;
                if offset.statement_index != record.statement_index + 1
                    || offset.instruction_offset != expected_offset
                    || offset.target != record.target
                    || offset.resolved_target != record.resolved_target
                    || offset.resolver != record.resolver
                {
                    return Err(RelocationError::EvidenceInvalid(
                        "retained AArch64 page pair does not share one adjacent resolution".into(),
                    ));
                }
                let (page_register, _) = arm64_page_template_registers(
                    record.kind,
                    &record.selected_form.operand,
                    &record.selected_form.template,
                )
                .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?;
                let (offset_base, _) = arm64_page_template_registers(
                    offset.kind,
                    &offset.selected_form.operand,
                    &offset.selected_form.template,
                )
                .map_err(|error| RelocationError::EvidenceInvalid(error.to_string()))?;
                if page_register != offset_base {
                    return Err(RelocationError::EvidenceInvalid(
                        "retained AArch64 page pair register binding differs".into(),
                    ));
                }
            }
            RelocationKind::Arm64PageOffset12Add | RelocationKind::Arm64PageOffset12Ldr64
                if !matches!(
                    index.checked_sub(1).and_then(|prior| records.get(prior)),
                    Some(RelocationRecord {
                        kind: RelocationKind::Arm64Page21,
                        ..
                    })
                ) =>
            {
                return Err(RelocationError::EvidenceInvalid(
                    "retained AArch64 page offset has no page relocation".into(),
                ));
            }
            RelocationKind::Arm64PageOffset12Add | RelocationKind::Arm64PageOffset12Ldr64 => {}
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn validate_relocation_value(
    _architecture: RelocationArchitecture,
    kind: RelocationKind,
    value: i128,
) -> Result<(), ()> {
    match kind {
        RelocationKind::X86RipRel32
            if (i128::from(i32::MIN)..=i128::from(i32::MAX)).contains(&value) =>
        {
            Ok(())
        }
        RelocationKind::X86RipRel32 => Err(()),
        RelocationKind::DataAbs32Le | RelocationKind::DataAbs32Be
            if (0..=i128::from(u32::MAX)).contains(&value) =>
        {
            Ok(())
        }
        RelocationKind::DataAbs64Le | RelocationKind::DataAbs64Be
            if (0..=i128::from(u64::MAX)).contains(&value) =>
        {
            Ok(())
        }
        RelocationKind::DataAbs32Le
        | RelocationKind::DataAbs64Le
        | RelocationKind::DataAbs32Be
        | RelocationKind::DataAbs64Be => Err(()),
        RelocationKind::MachoChainedPtr64 if (0..=i128::from(u32::MAX)).contains(&value) => Ok(()),
        RelocationKind::MachoChainedPtr64 => Err(()),
        RelocationKind::Arm64Page21
            if value % 4096 == 0 && (-(1_i128 << 32)..=(1_i128 << 32) - 4096).contains(&value) =>
        {
            Ok(())
        }
        RelocationKind::Arm64PageOffset12Add if (0..=4095).contains(&value) => Ok(()),
        RelocationKind::Arm64PageOffset12Ldr64 if value % 8 == 0 && (0..=4088).contains(&value) => {
            Ok(())
        }
        RelocationKind::Arm64Page21
        | RelocationKind::Arm64PageOffset12Add
        | RelocationKind::Arm64PageOffset12Ldr64 => Err(()),
        _ => relocation_field_range(kind)
            .filter(|(minimum, maximum, step)| {
                (*minimum..=*maximum).contains(&value) && (value - minimum) % step == 0
            })
            .map(|_| ())
            .ok_or(()),
    }
}

pub(super) const CHAINED_ORDINAL_LIMIT: u64 = 1 << 24;
pub(super) const CHAINED_ADDEND_LIMIT: i64 = 256;
pub(super) fn validate_chained_addend(addend: i64) -> Result<(), RelocationError> {
    if (0..CHAINED_ADDEND_LIMIT).contains(&addend) {
        Ok(())
    } else {
        Err(RelocationError::Overflow {
            kind: RelocationKind::MachoChainedPtr64,
            value: i128::from(addend),
        })
    }
}
/// Pack one Mach-O chained-import field from its ordinal and inline addend.
///
/// The returned value is the low 32 bits of a `DYLD_CHAINED_PTR_64` bind
/// pointer: ordinal in bits 0..24 and addend in bits 24..32.
pub(super) fn chained_import_field(ordinal: u64, addend: i64) -> Result<i128, RelocationError> {
    validate_chained_addend(addend)?;
    if ordinal >= CHAINED_ORDINAL_LIMIT {
        return Err(RelocationError::Overflow {
            kind: RelocationKind::MachoChainedPtr64,
            value: i128::from(ordinal),
        });
    }
    Ok(i128::from(ordinal) | (i128::from(addend) << 24))
}

/// Field value declared by one relocatable-object relocation record.
///
/// A container that stores its addend inside the record leaves the emitted
/// field zero; every other container encodes the resolved coordinate.
pub(super) fn object_record_field(
    record: Option<&RelocationObjectRecord>,
    resolved_target: u64,
) -> Result<i128, RelocationError> {
    let record = record.ok_or_else(|| {
        RelocationError::InvalidStatement(
            "relocatable-object relocation has no emitted object record".into(),
        )
    })?;
    if record.explicit_addend.is_some() {
        Ok(0)
    } else {
        Ok(i128::from(resolved_target))
    }
}
/// Check one cartridge-returned object record against its exact request.
pub(super) fn validate_object_record(
    record: Option<&RelocationObjectRecord>,
    expression: &RelocationExpression,
    emission_base: u64,
    instruction_offset: u64,
) -> Result<(), RelocationError> {
    match (expression.intent.is_object(), record) {
        (false, None) | (true, Some(_)) => {}
        (false, Some(_)) => {
            return Err(RelocationError::InvalidStatement(
                "non-object relocation returned an object relocation record".into(),
            ));
        }
        (true, None) => {
            return Err(RelocationError::InvalidStatement(
                "relocatable-object relocation has no emitted object record".into(),
            ));
        }
    }
    let Some(record) = record else {
        return Ok(());
    };
    if record.container.intent() != expression.intent {
        return Err(RelocationError::UnsupportedIntent(
            record.container.intent().namespace().into(),
        ));
    }
    if record.symbol != expression.symbol {
        return Err(RelocationError::InvalidIdentifier {
            subject: "object record symbol",
            value: record.symbol.clone(),
        });
    }
    if record.section.is_empty()
        || record.section.contains('\0')
        || record.relocation_type_name.is_empty()
        || record.relocation_type_name.contains('\0')
    {
        return Err(RelocationError::InvalidIdentifier {
            subject: "object record section",
            value: record.section.clone(),
        });
    }
    if record
        .explicit_addend
        .is_some_and(|addend| addend != expression.addend)
    {
        return Err(RelocationError::InvalidStatement(
            "object relocation record addend differs from the authored addend".into(),
        ));
    }
    let expected_offset = checked_add(
        emission_base,
        instruction_offset,
        "object relocation record offset",
    )?;
    if record.field_offset != expected_offset {
        return Err(RelocationError::InvalidStatement(
            "object relocation record offset differs from its emitted field".into(),
        ));
    }
    Ok(())
}

pub(super) fn validate_macho_chained_template(
    operand: &str,
    template: &str,
) -> Result<(), RelocationError> {
    let expected = format!("chained_ptr64 ${operand}");
    if template.trim() == expected {
        Ok(())
    } else {
        Err(RelocationError::InvalidStatement(format!(
            "Mach-O chained fixup template must be exactly `{expected}`"
        )))
    }
}
pub(super) fn emit_macho_chained_form(
    operand: &str,
    template: &str,
    value: i128,
) -> Result<assembly::EmittedAssemblyForm, RelocationError> {
    let kind = RelocationKind::MachoChainedPtr64;
    validate_macho_chained_template(operand, template)?;
    validate_relocation_value(RelocationArchitecture::Arm64, kind, value)
        .map_err(|()| RelocationError::Overflow { kind, value })?;
    let word = (1_u64 << 63) | u64::from(value as u32);
    Ok(assembly::EmittedAssemblyForm {
        canonical_form_index: 0,
        bytes: word.to_le_bytes().to_vec(),
    })
}
