//! Kinds.

use super::{
    Deserialize, Diagnostic, DiagnosticCode, DiagnosticSubject, Error, RelocationFieldRange,
    Serialize, assembly,
};

/// Architecture selected before relocation program compilation.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelocationArchitecture {
    X86_64,
    Arm64,
}
impl RelocationArchitecture {
    pub(super) fn assembly(self) -> assembly::Architecture {
        match self {
            Self::X86_64 => assembly::Architecture::X86_64,
            Self::Arm64 => assembly::Architecture::ARM64,
        }
    }
}

/// Closed format-neutral relocation kinds admitted by this implementation.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelocationKind {
    X86Rel8,
    X86Rel32,
    X86RipRel32,
    X86Abs32,
    X86Abs64,
    DataAbs32Le,
    DataAbs64Le,
    DataAbs32Be,
    DataAbs64Be,
    Arm64Rel19x4,
    Arm64Rel26x4,
    Arm64Page21,
    Arm64PageOffset12Add,
    Arm64PageOffset12Ldr64,
    MachoChainedPtr64,
}
impl RelocationKind {
    pub(super) const fn is_page_kind(self) -> bool {
        matches!(
            self,
            Self::Arm64Page21 | Self::Arm64PageOffset12Add | Self::Arm64PageOffset12Ldr64
        )
    }

    /// Data fields whose bytes are emitted directly rather than assembled.
    pub(super) const fn is_data_kind(self) -> bool {
        matches!(
            self,
            Self::DataAbs32Le | Self::DataAbs64Le | Self::DataAbs32Be | Self::DataAbs64Be
        )
    }

    pub(super) fn operand_type(self) -> &'static str {
        match self {
            Self::X86Rel8 => "Rel8",
            Self::X86Rel32 => "Rel32",
            Self::X86RipRel32 => "RipRel32",
            Self::X86Abs32 => "u32",
            Self::X86Abs64 => "Abs64Mem",
            Self::DataAbs32Le => "DataAbs32Le",
            Self::DataAbs64Le => "DataAbs64Le",
            Self::DataAbs32Be => "DataAbs32Be",
            Self::DataAbs64Be => "DataAbs64Be",
            Self::Arm64Rel19x4 => "Rel19x4",
            Self::Arm64Rel26x4 => "Rel26x4",
            Self::Arm64Page21 => "Page21",
            Self::Arm64PageOffset12Add => "PageOffset12Add",
            Self::Arm64PageOffset12Ldr64 => "PageOffset12Ldr64",
            Self::MachoChainedPtr64 => "ChainedPtr64",
        }
    }

    pub(super) fn validate_architecture(
        self,
        architecture: RelocationArchitecture,
    ) -> Result<(), RelocationError> {
        if matches!(
            (architecture, self),
            (
                RelocationArchitecture::X86_64,
                Self::X86Rel8
                    | Self::X86Rel32
                    | Self::X86RipRel32
                    | Self::X86Abs32
                    | Self::X86Abs64
                    | Self::DataAbs32Le
                    | Self::DataAbs64Le
                    | Self::DataAbs32Be
                    | Self::DataAbs64Be
            ) | (
                RelocationArchitecture::Arm64,
                Self::Arm64Rel19x4
                    | Self::Arm64Rel26x4
                    | Self::Arm64Page21
                    | Self::Arm64PageOffset12Add
                    | Self::Arm64PageOffset12Ldr64
                    | Self::MachoChainedPtr64
                    | Self::DataAbs32Le
                    | Self::DataAbs64Le
                    | Self::DataAbs32Be
                    | Self::DataAbs64Be
            )
        ) {
            Ok(())
        } else {
            Err(RelocationError::UnsupportedKind {
                architecture,
                kind: self,
            })
        }
    }

    pub(super) fn field_ranges(self, instruction_width: u64) -> Vec<RelocationFieldRange> {
        match self {
            Self::X86Rel8 => vec![RelocationFieldRange {
                byte_start: instruction_width - 1,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 8,
            }],
            Self::X86Rel32 => vec![RelocationFieldRange {
                byte_start: instruction_width - 4,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 32,
            }],
            Self::X86RipRel32 => vec![RelocationFieldRange {
                byte_start: instruction_width - 4,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 32,
            }],
            Self::X86Abs32 => vec![RelocationFieldRange {
                byte_start: instruction_width - 4,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 32,
            }],
            Self::X86Abs64 => vec![RelocationFieldRange {
                byte_start: instruction_width - 8,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 64,
            }],
            Self::DataAbs32Le => vec![RelocationFieldRange {
                byte_start: 0,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 32,
            }],
            Self::DataAbs64Le => vec![RelocationFieldRange {
                byte_start: 0,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 64,
            }],
            Self::DataAbs32Be => vec![RelocationFieldRange {
                byte_start: 0,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 32,
            }],
            Self::DataAbs64Be => vec![RelocationFieldRange {
                byte_start: 0,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 64,
            }],
            Self::Arm64Rel19x4 => vec![RelocationFieldRange {
                byte_start: 0,
                byte_end: instruction_width,
                bit_start: 5,
                bit_width: 19,
            }],
            Self::Arm64Rel26x4 => vec![RelocationFieldRange {
                byte_start: 0,
                byte_end: instruction_width,
                bit_start: 0,
                bit_width: 26,
            }],
            Self::Arm64Page21 => vec![
                RelocationFieldRange {
                    byte_start: 0,
                    byte_end: instruction_width,
                    bit_start: 29,
                    bit_width: 2,
                },
                RelocationFieldRange {
                    byte_start: 0,
                    byte_end: instruction_width,
                    bit_start: 5,
                    bit_width: 19,
                },
            ],
            Self::Arm64PageOffset12Add | Self::Arm64PageOffset12Ldr64 => {
                vec![RelocationFieldRange {
                    byte_start: 0,
                    byte_end: instruction_width,
                    bit_start: 10,
                    bit_width: 12,
                }]
            }
            Self::MachoChainedPtr64 => vec![
                RelocationFieldRange {
                    byte_start: 0,
                    byte_end: instruction_width,
                    bit_start: 0,
                    bit_width: 24,
                },
                RelocationFieldRange {
                    byte_start: 0,
                    byte_end: instruction_width,
                    bit_start: 24,
                    bit_width: 8,
                },
            ],
        }
    }
}

/// Closed cartridge-owned external relocation intent.
///
/// These variants identify a format-owned direct resolution contract; they do
/// not encode format or ABI policy. The already-selected cartridge remains
/// responsible for admitting the container and resolving the symbol.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelocationIntent {
    ElfDirect,
    MachoDirect,
    PeDirect,
    Absolute,
    ElfPage,
    MachoPage,
    PePage,
    PeIat,
    ElfGot,
    ElfPlt,
    MachoStub,
    MachoChainedFixup,
    MachoAuthenticatedPointer,
    MachoAuthenticatedBranch,
    PeImageRelative,
    PeBaseRelocation,
    ElfObject,
    MachoObject,
    CoffObject,
}
impl RelocationIntent {
    /// Return the frozen authored namespace spelling for this typed intent.
    pub const fn namespace(self) -> &'static str {
        match self {
            Self::ElfDirect => "elf",
            Self::MachoDirect => "macho",
            Self::PeDirect => "pe",
            Self::Absolute => "absolute",
            Self::ElfPage => "elf_page",
            Self::MachoPage => "macho_page",
            Self::PePage => "pe_page",
            Self::PeIat => "pe_iat",
            Self::ElfGot => "elf_got",
            Self::ElfPlt => "elf_plt",
            Self::MachoStub => "macho_stub",
            Self::MachoChainedFixup => "macho_chained_fixup",
            Self::MachoAuthenticatedPointer => "macho_auth_pointer",
            Self::MachoAuthenticatedBranch => "macho_auth_branch",
            Self::PeImageRelative => "pe_image_relative",
            Self::PeBaseRelocation => "pe_base_relocation",
            Self::ElfObject => "elf_object",
            Self::MachoObject => "macho_object",
            Self::CoffObject => "coff_object",
        }
    }

    /// Admit one frozen authored namespace spelling as a typed intent.
    pub fn from_namespace(namespace: &str) -> Result<Self, RelocationError> {
        match namespace {
            "elf" => Ok(Self::ElfDirect),
            "macho" => Ok(Self::MachoDirect),
            "pe" => Ok(Self::PeDirect),
            "absolute" => Ok(Self::Absolute),
            "elf_page" => Ok(Self::ElfPage),
            "macho_page" => Ok(Self::MachoPage),
            "pe_page" => Ok(Self::PePage),
            "pe_iat" => Ok(Self::PeIat),
            "elf_got" => Ok(Self::ElfGot),
            "elf_plt" => Ok(Self::ElfPlt),
            "macho_stub" => Ok(Self::MachoStub),
            "macho_chained_fixup" => Ok(Self::MachoChainedFixup),
            "macho_auth_pointer" => Ok(Self::MachoAuthenticatedPointer),
            "macho_auth_branch" => Ok(Self::MachoAuthenticatedBranch),
            "pe_image_relative" => Ok(Self::PeImageRelative),
            "pe_base_relocation" => Ok(Self::PeBaseRelocation),
            "elf_object" => Ok(Self::ElfObject),
            "macho_object" => Ok(Self::MachoObject),
            "coff_object" => Ok(Self::CoffObject),
            _ => Err(RelocationError::UnsupportedIntent(namespace.into())),
        }
    }

    /// True when this intent resolves inside a relocatable object container and
    /// therefore requires one cartridge-emitted object relocation record.
    pub const fn is_object(self) -> bool {
        matches!(self, Self::ElfObject | Self::MachoObject | Self::CoffObject)
    }

    /// Format-neutral kinds this intent admits before cartridge selection.
    ///
    /// The already-selected leaf still owns container, ABI, and symbol policy;
    /// this table only forbids an authored kind that no leaf could honor.
    pub(super) fn admits_kind(self, kind: RelocationKind) -> bool {
        use RelocationKind as K;
        match self {
            Self::ElfDirect | Self::MachoDirect | Self::PeDirect => matches!(
                kind,
                K::X86Rel8 | K::X86Rel32 | K::Arm64Rel19x4 | K::Arm64Rel26x4
            ),
            Self::Absolute => matches!(
                kind,
                K::X86Abs32
                    | K::X86Abs64
                    | K::DataAbs32Le
                    | K::DataAbs64Le
                    | K::DataAbs32Be
                    | K::DataAbs64Be
            ),
            Self::ElfPage | Self::MachoPage | Self::PePage => matches!(
                kind,
                K::Arm64Page21 | K::Arm64PageOffset12Add | K::Arm64PageOffset12Ldr64
            ),
            Self::PeIat => matches!(
                kind,
                K::X86RipRel32
                    | K::Arm64Page21
                    | K::Arm64PageOffset12Add
                    | K::Arm64PageOffset12Ldr64
            ),
            Self::ElfGot => matches!(
                kind,
                K::X86RipRel32 | K::Arm64Page21 | K::Arm64PageOffset12Ldr64
            ),
            Self::ElfPlt | Self::MachoStub | Self::MachoAuthenticatedBranch => {
                matches!(kind, K::X86Rel32 | K::Arm64Rel26x4)
            }
            Self::MachoChainedFixup | Self::MachoAuthenticatedPointer => {
                matches!(kind, K::MachoChainedPtr64)
            }
            Self::PeImageRelative => matches!(kind, K::DataAbs32Le),
            Self::PeBaseRelocation => matches!(kind, K::DataAbs64Le),
            Self::ElfObject => matches!(
                kind,
                K::DataAbs32Le | K::DataAbs64Le | K::DataAbs32Be | K::DataAbs64Be
            ),
            Self::MachoObject | Self::CoffObject => {
                matches!(kind, K::DataAbs32Le | K::DataAbs64Le)
            }
        }
    }
}

/// Typed relocation rejection.
#[derive(Clone, Debug, Eq, PartialEq, Error)]
pub enum RelocationError {
    #[error("invalid relocation source: {0}")]
    Syntax(String),
    #[error("invalid relocation statement: {0}")]
    InvalidStatement(String),
    #[error("invalid relocation {subject} identifier `{value}`")]
    InvalidIdentifier {
        subject: &'static str,
        value: String,
    },
    #[error("duplicate assembly label `{0}`")]
    DuplicateLabel(String),
    #[error("unknown assembly label `{0}`")]
    UnknownLabel(String),
    #[error("relocation kind {kind:?} is unsupported for {architecture:?}")]
    UnsupportedKind {
        architecture: RelocationArchitecture,
        kind: RelocationKind,
    },
    #[error("external relocation intent `{0}` is unsupported")]
    UnsupportedIntent(String),
    #[error("assembly relocation failed: {0}")]
    Assembly(String),
    #[error("relocation `{intent:?}:{symbol}` is unresolved: {message}")]
    Unresolved {
        intent: RelocationIntent,
        symbol: String,
        message: String,
    },
    #[error("relocation resolver identity differs from its declared identity")]
    ResolverIdentityMismatch,
    #[error("relocation resolver returned inconsistent results for `{intent:?}:{symbol}`")]
    InconsistentResolution {
        intent: RelocationIntent,
        symbol: String,
    },
    #[error("relocation {kind:?} target is not aligned: displacement {value}")]
    Alignment { kind: RelocationKind, value: i128 },
    #[error("relocation {kind:?} overflows its field: displacement {value}")]
    Overflow { kind: RelocationKind, value: i128 },
    #[error("relocation layout changed after target resolution")]
    LayoutChanged,
    #[error("relocation evidence is invalid: {0}")]
    EvidenceInvalid(String),
    #[error("invalid SHA-256 identity `{0}`")]
    InvalidDigest(String),
    #[error("relocation limit `{name}` exceeded: configured {configured}, required {required}")]
    Limit {
        name: &'static str,
        configured: u64,
        required: u64,
    },
}
impl RelocationError {
    /// Project a relocation failure without parsing its display text.
    #[must_use]
    pub fn diagnostic(&self) -> Diagnostic {
        let (code, kind, target) = match self {
            Self::DuplicateLabel(label) => (
                DiagnosticCode::AssemblyLabelDuplicate,
                "assembly_label",
                serde_json::json!({"label": label}),
            ),
            Self::UnknownLabel(label) => (
                DiagnosticCode::AssemblyLabelUnknown,
                "assembly_label",
                serde_json::json!({"label": label}),
            ),
            Self::UnsupportedKind { architecture, kind } => (
                DiagnosticCode::RelocationKindUnsupported,
                "relocation",
                serde_json::json!({"architecture": architecture, "kind": kind}),
            ),
            Self::UnsupportedIntent(intent) => (
                DiagnosticCode::RelocationKindUnsupported,
                "relocation",
                serde_json::json!({"intent": intent}),
            ),
            Self::Unresolved { intent, symbol, .. }
            | Self::InconsistentResolution { intent, symbol } => (
                DiagnosticCode::RelocationUnresolved,
                "relocation",
                serde_json::json!({"intent": intent, "symbol": symbol}),
            ),
            Self::ResolverIdentityMismatch => (
                DiagnosticCode::RelocationIdentityMismatch,
                "relocation_resolver",
                serde_json::json!({"identity": "declared"}),
            ),
            Self::Alignment { kind, value } => (
                DiagnosticCode::RelocationAlignment,
                "relocation",
                serde_json::json!({"kind": kind, "displacement": value.to_string()}),
            ),
            Self::Overflow { kind, value } => (
                DiagnosticCode::RelocationOverflow,
                "relocation",
                serde_json::json!({"kind": kind, "displacement": value.to_string()}),
            ),
            Self::Limit {
                name,
                configured,
                required,
            } => {
                let mut diagnostic =
                    Diagnostic::error(DiagnosticCode::RelocationLimit, self.to_string());
                diagnostic.subject = Some(DiagnosticSubject {
                    kind: "limit".into(),
                    display: (*name).into(),
                    reference: Some(serde_json::json!({"name": name})),
                    target: None,
                    region: None,
                    locator: None,
                    integrity: None,
                });
                diagnostic.expected =
                    Some(serde_json::json!({"type": "UInt64", "value": configured}));
                diagnostic.actual = Some(serde_json::json!({"type": "UInt64", "value": required}));
                return diagnostic;
            }
            Self::Syntax(_)
            | Self::InvalidStatement(_)
            | Self::InvalidIdentifier { .. }
            | Self::Assembly(_)
            | Self::InvalidDigest(_)
            | Self::LayoutChanged
            | Self::EvidenceInvalid(_) => {
                return Diagnostic::error(DiagnosticCode::SourceInvalid, self.to_string());
            }
        };
        let mut diagnostic = Diagnostic::error(code, self.to_string());
        diagnostic.subject = Some(DiagnosticSubject {
            kind: kind.into(),
            display: self.to_string(),
            reference: Some(target),
            target: None,
            region: None,
            locator: None,
            integrity: None,
        });
        diagnostic
    }
}
