//! Standalone Apache-2.0 diagnostic, digest, match, edit, and plan models for `carve-lang`.

use std::{collections::BTreeMap, fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use thiserror::Error;

#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum DigestError {
    #[error("invalid {kind} `{value}`")]
    Invalid { kind: &'static str, value: String },
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Sha256Digest([u8; 32]);

impl Sha256Digest {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    #[must_use]
    pub fn of(bytes: impl AsRef<[u8]>) -> Self {
        Self(Sha256::digest(bytes.as_ref()).into())
    }

    pub fn from_hex(value: &str) -> Result<Self, DigestError> {
        if value.len() != 64
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(DigestError::Invalid {
                kind: "SHA-256 digest",
                value: value.to_owned(),
            });
        }
        let mut bytes = [0; 32];
        hex::decode_to_slice(value, &mut bytes).map_err(|_| DigestError::Invalid {
            kind: "SHA-256 digest",
            value: value.to_owned(),
        })?;
        Ok(Self(bytes))
    }

    #[must_use]
    pub fn to_hex(self) -> String {
        hex::encode(self.0)
    }
}

impl fmt::Display for Sha256Digest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&hex::encode(self.0))
    }
}

impl FromStr for Sha256Digest {
    type Err = DigestError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::from_hex(value)
    }
}

impl Serialize for Sha256Digest {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Sha256Digest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Self::from_hex(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

pub mod bytes_hex {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&hex::encode_upper(bytes))
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<u8>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        hex::decode(&value).map_err(serde::de::Error::custom)
    }
}

pub mod option_bytes_hex {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(bytes: &Option<Vec<u8>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match bytes {
            Some(bytes) => serializer.serialize_some(&hex::encode_upper(bytes)),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Vec<u8>>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<String>::deserialize(deserializer)?
            .map(|value| hex::decode(&value).map_err(serde::de::Error::custom))
            .transpose()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DiagnosticCode {
    SourceInvalid,
    FormatMismatch,
    TargetUnsupported,
    TargetAmbiguous,
    TargetMismatch,
    LocatorNotFound,
    LocatorAmbiguous,
    MatchNone,
    CardinalityMismatch,
    ReplacementSize,
    EditOverlap,
    IntegrityUnresolved,
    IntegrityInvalidated,
    OutputInvalid,
    TargetChanged,
    DestinationExists,
    PublishFailed,
    LiveChanged,
    LivePartial,
    TargetGone,
    UndoUnavailable,
    UndoConflict,
    ResourceLimit,
    ReviewDeclined,
    ReviewFailed,
    WeakLocator,
    CleanupFailed,
    DurabilityUnconfirmed,
    UndoPending,
    AnalysisInputMismatch,
    AnalysisResultUnavailable,
    AnalysisAssertionInvalid,
    FindingLimit,
    RewriteArmAbsent,
    RewriteArmAmbiguous,
    AssemblyLabelDuplicate,
    AssemblyLabelUnknown,
    RelocationKindUnsupported,
    RelocationUnresolved,
    RelocationIdentityMismatch,
    RelocationAlignment,
    RelocationOverflow,
    RelocationLimit,
}

impl DiagnosticCode {
    #[must_use]
    pub fn from_stable_str(value: &str) -> Option<Self> {
        Some(match value {
            "source_invalid" => Self::SourceInvalid,
            "format_mismatch" => Self::FormatMismatch,
            "target_unsupported" => Self::TargetUnsupported,
            "target_ambiguous" => Self::TargetAmbiguous,
            "target_mismatch" => Self::TargetMismatch,
            "locator_not_found" => Self::LocatorNotFound,
            "locator_ambiguous" => Self::LocatorAmbiguous,
            "match_none" => Self::MatchNone,
            "cardinality_mismatch" => Self::CardinalityMismatch,
            "replacement_size" => Self::ReplacementSize,
            "edit_overlap" => Self::EditOverlap,
            "integrity_unresolved" => Self::IntegrityUnresolved,
            "integrity_invalidated" => Self::IntegrityInvalidated,
            "output_invalid" => Self::OutputInvalid,
            "target_changed" => Self::TargetChanged,
            "destination_exists" => Self::DestinationExists,
            "publish_failed" => Self::PublishFailed,
            "live_changed" => Self::LiveChanged,
            "live_partial" => Self::LivePartial,
            "target_gone" => Self::TargetGone,
            "undo_unavailable" => Self::UndoUnavailable,
            "undo_conflict" => Self::UndoConflict,
            "resource_limit" => Self::ResourceLimit,
            "review_declined" => Self::ReviewDeclined,
            "review_failed" => Self::ReviewFailed,
            "weak_locator" => Self::WeakLocator,
            "cleanup_failed" => Self::CleanupFailed,
            "durability_unconfirmed" => Self::DurabilityUnconfirmed,
            "undo_pending" => Self::UndoPending,
            "analysis_input_mismatch" => Self::AnalysisInputMismatch,
            "analysis_result_unavailable" => Self::AnalysisResultUnavailable,
            "analysis_assertion_invalid" => Self::AnalysisAssertionInvalid,
            "finding_limit" => Self::FindingLimit,
            "rewrite_arm_absent" => Self::RewriteArmAbsent,
            "rewrite_arm_ambiguous" => Self::RewriteArmAmbiguous,
            "assembly_label_duplicate" => Self::AssemblyLabelDuplicate,
            "assembly_label_unknown" => Self::AssemblyLabelUnknown,
            "relocation_kind_unsupported" => Self::RelocationKindUnsupported,
            "relocation_unresolved" => Self::RelocationUnresolved,
            "relocation_identity_mismatch" => Self::RelocationIdentityMismatch,
            "relocation_alignment" => Self::RelocationAlignment,
            "relocation_overflow" => Self::RelocationOverflow,
            "relocation_limit" => Self::RelocationLimit,
            _ => return None,
        })
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::SourceInvalid => "source_invalid",
            Self::FormatMismatch => "format_mismatch",
            Self::TargetUnsupported => "target_unsupported",
            Self::TargetAmbiguous => "target_ambiguous",
            Self::TargetMismatch => "target_mismatch",
            Self::LocatorNotFound => "locator_not_found",
            Self::LocatorAmbiguous => "locator_ambiguous",
            Self::MatchNone => "match_none",
            Self::CardinalityMismatch => "cardinality_mismatch",
            Self::ReplacementSize => "replacement_size",
            Self::EditOverlap => "edit_overlap",
            Self::IntegrityUnresolved => "integrity_unresolved",
            Self::IntegrityInvalidated => "integrity_invalidated",
            Self::OutputInvalid => "output_invalid",
            Self::TargetChanged => "target_changed",
            Self::DestinationExists => "destination_exists",
            Self::PublishFailed => "publish_failed",
            Self::LiveChanged => "live_changed",
            Self::LivePartial => "live_partial",
            Self::TargetGone => "target_gone",
            Self::UndoUnavailable => "undo_unavailable",
            Self::UndoConflict => "undo_conflict",
            Self::ResourceLimit => "resource_limit",
            Self::ReviewDeclined => "review_declined",
            Self::ReviewFailed => "review_failed",
            Self::WeakLocator => "weak_locator",
            Self::CleanupFailed => "cleanup_failed",
            Self::DurabilityUnconfirmed => "durability_unconfirmed",
            Self::UndoPending => "undo_pending",
            Self::AnalysisInputMismatch => "analysis_input_mismatch",
            Self::AnalysisResultUnavailable => "analysis_result_unavailable",
            Self::AnalysisAssertionInvalid => "analysis_assertion_invalid",
            Self::FindingLimit => "finding_limit",
            Self::RewriteArmAbsent => "rewrite_arm_absent",
            Self::RewriteArmAmbiguous => "rewrite_arm_ambiguous",
            Self::AssemblyLabelDuplicate => "assembly_label_duplicate",
            Self::AssemblyLabelUnknown => "assembly_label_unknown",
            Self::RelocationKindUnsupported => "relocation_kind_unsupported",
            Self::RelocationUnresolved => "relocation_unresolved",
            Self::RelocationIdentityMismatch => "relocation_identity_mismatch",
            Self::RelocationAlignment => "relocation_alignment",
            Self::RelocationOverflow => "relocation_overflow",
            Self::RelocationLimit => "relocation_limit",
        }
    }

    #[must_use]
    pub const fn severity(&self) -> Severity {
        match self {
            Self::WeakLocator | Self::CleanupFailed | Self::DurabilityUnconfirmed => {
                Severity::Warning
            }
            _ => Severity::Error,
        }
    }

    const fn subject_kind(&self) -> Option<&'static str> {
        match self {
            Self::FormatMismatch
            | Self::TargetUnsupported
            | Self::TargetAmbiguous
            | Self::TargetMismatch => Some("target"),
            Self::LocatorNotFound | Self::LocatorAmbiguous | Self::WeakLocator => Some("locator"),
            Self::MatchNone | Self::CardinalityMismatch => Some("pattern"),
            Self::ReplacementSize | Self::EditOverlap => Some("edit"),
            Self::IntegrityUnresolved | Self::IntegrityInvalidated => Some("integrity"),
            Self::ResourceLimit | Self::FindingLimit => Some("limit"),
            Self::RewriteArmAbsent | Self::RewriteArmAmbiguous => Some("rewrite"),
            Self::AssemblyLabelDuplicate | Self::AssemblyLabelUnknown => Some("label"),
            Self::RelocationKindUnsupported
            | Self::RelocationUnresolved
            | Self::RelocationIdentityMismatch
            | Self::RelocationAlignment
            | Self::RelocationOverflow
            | Self::RelocationLimit => Some("relocation"),
            _ => None,
        }
    }

    const fn requires_expected(&self) -> bool {
        matches!(
            self,
            Self::FormatMismatch
                | Self::TargetMismatch
                | Self::CardinalityMismatch
                | Self::ReplacementSize
                | Self::IntegrityInvalidated
                | Self::TargetChanged
        )
    }

    const fn requires_actual(&self) -> bool {
        matches!(
            self,
            Self::FormatMismatch
                | Self::TargetMismatch
                | Self::CardinalityMismatch
                | Self::ReplacementSize
                | Self::IntegrityInvalidated
                | Self::TargetChanged
        )
    }
}

impl PartialEq<str> for DiagnosticCode {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for DiagnosticCode {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl Serialize for DiagnosticCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for DiagnosticCode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::from_stable_str(&value)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown diagnostic code `{value}`")))
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DiagnosticComponent {
    pub kind: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail_code: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DiagnosticSubject {
    pub kind: String,
    pub display: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locator: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integrity: Option<Value>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Action {
    pub kind: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub argv: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub severity: Severity,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<DiagnosticComponent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<DiagnosticSubject>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actual: Option<Value>,
    #[serde(default)]
    pub candidates: Vec<Value>,
    #[serde(default)]
    pub closest: Vec<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
    #[serde(default)]
    pub causes: Vec<Diagnostic>,
    #[serde(default)]
    pub actions: Vec<Action>,
}

fn unspecified_report_value() -> Value {
    serde_json::json!({"type":"String", "value":"unspecified"})
}

impl Diagnostic {
    #[must_use]
    pub fn resource_limit(name: &str, configured: u64, required: u64) -> Self {
        let configured = configured.to_string();
        let required = required.to_string();
        let mut diagnostic = Self::error(
            DiagnosticCode::ResourceLimit,
            format!(
                "resource limit `{name}` is {configured}, but the operation requires {required}"
            ),
        );
        diagnostic.subject = Some(DiagnosticSubject {
            kind: "limit".into(),
            display: name.into(),
            reference: None,
            target: None,
            region: None,
            locator: None,
            integrity: None,
        });
        diagnostic.expected = Some(serde_json::json!({"type":"Int", "decimal":configured}));
        diagnostic.actual = Some(serde_json::json!({"type":"Int", "decimal":required}));
        diagnostic
    }

    #[must_use]
    pub fn error(code: DiagnosticCode, summary: impl Into<String>) -> Self {
        let summary = summary.into();
        let subject_kind = code.subject_kind();
        let source = matches!(
            code,
            DiagnosticCode::IntegrityInvalidated | DiagnosticCode::WeakLocator
        )
        .then(|| {
            serde_json::json!({
                "path":"<unknown>",
                "start":{"line":1,"column":1,"byte":0},
                "end":{"line":1,"column":1,"byte":0}
            })
        });
        Self {
            severity: code.severity(),
            detail_code: matches!(
                code,
                DiagnosticCode::ReviewDeclined | DiagnosticCode::ReviewFailed
            )
            .then(|| "unspecified".to_owned()),
            source,
            subject: subject_kind.map(|kind| DiagnosticSubject {
                kind: kind.into(),
                display: summary.clone(),
                reference: None,
                target: None,
                region: None,
                locator: None,
                integrity: None,
            }),
            expected: code.requires_expected().then(unspecified_report_value),
            actual: code.requires_actual().then(unspecified_report_value),
            code,
            summary,
            component: None,
            candidates: Vec::new(),
            closest: Vec::new(),
            detail: None,
            statement: None,
            causes: Vec::new(),
            actions: Vec::new(),
        }
    }
}

const REPORT_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

#[must_use]
pub fn report_int_value(value: u128) -> Value {
    serde_json::json!({"type":"Int", "decimal": value.to_string()})
}

#[must_use]
pub fn report_cardinality_value(minimum: u128, maximum: Option<u128>) -> Value {
    serde_json::json!({
        "type":"Record",
        "fields": {
            "minimum": report_int_value(minimum),
            "maximum": maximum.map_or_else(|| serde_json::json!({"type":"Null"}), report_int_value),
        }
    })
}

#[must_use]
pub fn report_region_value(
    file_start: u64,
    file_end: u64,
    va_start: Option<u64>,
    rva_start: Option<u64>,
) -> Value {
    let length = file_end.saturating_sub(file_start);
    let range = |start: u64| {
        serde_json::json!({
            "start": format!("{start:#x}"),
            "end": format!("{:#x}", start.saturating_add(length)),
        })
    };
    let mut value = serde_json::json!({"file": range(file_start)});
    if let Some(va) = va_start {
        value["va"] = range(va);
    }
    if let Some(rva) = rva_start {
        value["rva"] = range(rva);
    }
    if length <= REPORT_SAFE_INTEGER {
        value["length"] = serde_json::json!(length);
    } else {
        value["length_decimal"] = serde_json::json!(length.to_string());
    }
    value
}

#[must_use]
pub fn report_byte_summary(bytes: &[u8]) -> Value {
    report_byte_preview(bytes, usize::MAX)
}

#[must_use]
pub fn report_byte_preview(bytes: &[u8], preview: usize) -> Value {
    let mut value = serde_json::json!({
        "sha256": format!("sha256:{}", hex::encode(Sha256::digest(bytes))),
        "length": bytes.len(),
    });
    if bytes.len() <= preview {
        value["hex"] = serde_json::json!(hex::encode(bytes));
        return value;
    }
    let prefix = preview.div_ceil(2);
    let suffix = preview / 2;
    value["prefix_hex"] = serde_json::json!(hex::encode(&bytes[..prefix]));
    value["suffix_hex"] = serde_json::json!(hex::encode(&bytes[bytes.len() - suffix..]));
    value["omitted_length"] = serde_json::json!(bytes.len() - prefix - suffix);
    value
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Edit {
    pub file_start: u64,
    #[serde(with = "bytes_hex")]
    pub before: Vec<u8>,
    #[serde(with = "bytes_hex")]
    pub after: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EngineCapture {
    pub offset: u64,
    #[serde(with = "bytes_hex")]
    pub bytes: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scalar: Option<i128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assembly_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MatchRecord {
    pub file_offset: u64,
    pub length: u64,
    #[serde(default)]
    pub captures: BTreeMap<String, EngineCapture>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    Ready,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub status: PlanStatus,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub matches: Vec<MatchRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<Edit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "option_bytes_hex")]
    pub output: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<Diagnostic>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extensions: BTreeMap<String, Value>,
}
