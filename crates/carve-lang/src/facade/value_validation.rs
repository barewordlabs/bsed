//! Value validation.

use super::{
    AdmissionCharge, BTreeMap, BTreeSet, BindingValue, CarveError, CarveLimits, Path, RuleSchema,
    TargetFactResult, TargetSchemaDefinition, source_error,
};

pub(super) fn validate_name(value: &str, subject: &str) -> Result<(), CarveError> {
    if value.is_empty() || value.contains('\0') {
        return Err(source_error(format!(
            "{subject} must be nonempty and NUL-free"
        )));
    }
    Ok(())
}
pub(super) const RESERVED_IDENTIFIERS: &[&str] = &[
    "import",
    "as",
    "pattern",
    "transform",
    "patch",
    "live",
    "entry",
    "require",
    "matches",
    "allow",
    "analysis",
    "invalidation",
    "write",
    "expect",
    "carve",
    "edit",
    "when",
    "verify",
    "where",
    "in",
    "true",
    "false",
    "null",
    "test",
    "run",
    "ready",
    "changes",
    "output",
    "error",
    "Binary",
    "Image",
    "Process",
    "Bool",
    "Int",
    "String",
    "Path",
    "Bytes",
    "Arch",
    "Format",
    "Endian",
    "Region",
    "ImageView",
    "ModuleView",
    "List",
    "u8",
    "i8",
    "u16le",
    "i16le",
    "u16be",
    "i16be",
    "u32le",
    "i32le",
    "u32be",
    "i32be",
    "u64le",
    "i64le",
    "u64be",
    "i64be",
    "ascii",
    "asciiz",
    "utf8",
    "utf8z",
    "utf16le",
    "utf16be",
    "self",
];
pub(super) fn validate_identifier(value: &str, subject: &str) -> Result<(), CarveError> {
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return Err(source_error(format!("{subject} is empty")));
    };
    if !(first == b'_' || first.is_ascii_alphabetic())
        || !bytes.all(|byte| byte == b'_' || byte.is_ascii_alphanumeric())
        || RESERVED_IDENTIFIERS.contains(&value)
    {
        return Err(source_error(format!(
            "{subject} `{value}` is not a valid identifier"
        )));
    }
    Ok(())
}
pub(super) fn validate_qualified_name(value: &str, subject: &str) -> Result<(), CarveError> {
    if value.is_empty() {
        return Err(source_error(format!("{subject} is empty")));
    }
    for part in value.split('.') {
        validate_identifier(part, subject)?;
    }
    Ok(())
}
pub(super) fn validate_text(
    value: &str,
    limit: u64,
    subject: &str,
    nonempty: bool,
) -> Result<(), CarveError> {
    if (nonempty && value.is_empty()) || value.contains('\0') {
        return Err(source_error(format!(
            "{subject} must be nonempty and NUL-free"
        )));
    }
    if value.len() as u64 > limit {
        return Err(CarveError::ResourceLimit {
            name: "text_bytes",
            configured: limit,
            required: value.len() as u64,
        });
    }
    Ok(())
}
pub(super) fn ensure_unique<'a>(
    values: impl IntoIterator<Item = &'a str>,
    subject: &str,
) -> Result<(), CarveError> {
    let mut seen = BTreeSet::new();
    for value in values {
        validate_name(value, subject)?;
        if !seen.insert(value) {
            return Err(source_error(format!("duplicate {subject} `{value}`")));
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleBindingType {
    Bool,
    Int,
    String,
    Path,
    Bytes,
    Arch,
    Format,
    Endian,
    Enum(String),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleBindingValue {
    Bool(bool),
    Int(i128),
    String(String),
    Path(String),
    Bytes(Vec<u8>),
    Arch(String),
    Format(String),
    Endian(String),
    Enum { enum_type: String, value: String },
}
impl RuleBindingValue {
    pub(super) fn as_matcher_binding(&self) -> BindingValue {
        match self {
            Self::Bool(value) => BindingValue::Bool(*value),
            Self::Int(value) => BindingValue::Int(*value),
            Self::String(value) => BindingValue::String(value.clone()),
            Self::Path(value) => BindingValue::Path(value.clone()),
            Self::Bytes(value) => BindingValue::Bytes(value.clone()),
            Self::Arch(value) => BindingValue::Arch(value.clone()),
            Self::Format(value) => BindingValue::Format(value.clone()),
            Self::Endian(value) => BindingValue::Endian(value.clone()),
            Self::Enum { enum_type, value } => BindingValue::Enum {
                enum_type: enum_type.clone(),
                value: value.clone(),
            },
        }
    }
}
pub(super) const CORE_FORMATS: &[&str] = &["raw", "macho", "elf", "pe"];
pub(super) const CORE_ARCHES: &[&str] = crate::assembly::CORE_ARCHITECTURES;
pub(super) const CORE_ENDIANS: &[&str] = &["little", "big"];
pub(super) fn validate_rule_binding(
    schema: &RuleSchema,
    target: Option<&TargetSchemaDefinition>,
    expected: &RuleBindingType,
    value: &RuleBindingValue,
    limits: CarveLimits,
) -> Result<(), CarveError> {
    if matches!(value, RuleBindingValue::Int(value) if *value == i128::MIN) {
        return Err(source_error("Int is outside the Carve v1 checked range"));
    }
    let exact = matches!(
        (expected, value),
        (RuleBindingType::Bool, RuleBindingValue::Bool(_))
            | (RuleBindingType::Int, RuleBindingValue::Int(_))
            | (RuleBindingType::String, RuleBindingValue::String(_))
            | (RuleBindingType::Path, RuleBindingValue::Path(_))
            | (RuleBindingType::Bytes, RuleBindingValue::Bytes(_))
            | (RuleBindingType::Arch, RuleBindingValue::Arch(_))
            | (RuleBindingType::Format, RuleBindingValue::Format(_))
            | (RuleBindingType::Endian, RuleBindingValue::Endian(_))
    );
    if !exact {
        match (expected, value) {
            (RuleBindingType::Enum(expected_type), RuleBindingValue::Enum { enum_type, value })
                if expected_type == enum_type =>
            {
                let declaration = schema
                    .enums
                    .iter()
                    .find(|item| &item.name == enum_type)
                    .ok_or_else(|| source_error("rule binding names an unknown enum"))?;
                if !declaration.values.contains(value) {
                    return Err(source_error("rule binding has an unknown enum value"));
                }
            }
            _ => return Err(source_error("rule binding value has the wrong exact type")),
        }
    }
    match value {
        RuleBindingValue::String(value)
        | RuleBindingValue::Path(value)
        | RuleBindingValue::Arch(value)
        | RuleBindingValue::Format(value)
        | RuleBindingValue::Endian(value) => {
            validate_text(value, limits.text_bytes, "rule binding text", false)?;
        }
        RuleBindingValue::Enum { enum_type, value } => {
            validate_qualified_name(enum_type, "rule binding enum type")?;
            validate_qualified_name(value, "rule binding enum value")?;
            validate_text(enum_type, limits.text_bytes, "rule binding enum type", true)?;
            validate_text(value, limits.text_bytes, "rule binding enum value", true)?;
        }
        _ => {}
    }
    match value {
        RuleBindingValue::Format(value)
            if !CORE_FORMATS.contains(&value.as_str())
                && !schema.format_extensions.contains(value)
                && !target.is_some_and(|schema| schema.format_extensions.contains(value)) =>
        {
            Err(source_error("rule binding has an unknown Format value"))
        }
        RuleBindingValue::Arch(value)
            if !CORE_ARCHES.contains(&value.as_str())
                && !schema.arch_extensions.contains(value)
                && !target.is_some_and(|schema| schema.arch_extensions.contains(value)) =>
        {
            Err(source_error("rule binding has an unknown Arch value"))
        }
        RuleBindingValue::Endian(value) if !CORE_ENDIANS.contains(&value.as_str()) => {
            Err(source_error("rule binding has an unknown Endian value"))
        }
        _ => Ok(()),
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Deserialize)]
pub enum HostType {
    Integer(crate::IntegerType),
    Pointer(crate::OwnedPointerShape),
    F32,
    F64,
    Bool,
    Int,
    String,
    Path,
    Bytes,
    Arch,
    Format,
    Endian,
    Enum(String),
    /// Closed owned algebraic data. Fields carry their complete physical-free
    /// host types; this is distinct from a target structural-node reference.
    Variant {
        name: String,
        variants: BTreeMap<String, Vec<(String, HostType)>>,
    },
    Structural(String),
    List(Box<HostType>),
    /// Scoped variable in the type of a retained pure function.
    TypeParameter(String),
}
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Deserialize)]
pub enum HostValue {
    Integer(crate::OwnedInteger),
    Pointer(crate::OwnedPointer),
    NullPointer(crate::OwnedPointerShape),
    /// Exact IEEE binary32 bits, including NaN payload and signed zero.
    F32(u32),
    /// Exact IEEE binary64 bits, including NaN payload and signed zero.
    F64(u64),
    Bool(bool),
    Int(i128),
    String(String),
    Path(String),
    Bytes(Vec<u8>),
    Arch(String),
    Format(String),
    Endian(String),
    Enum {
        enum_type: String,
        value: String,
    },
    Variant {
        value_type: Box<HostType>,
        variant: String,
        fields: BTreeMap<String, HostValue>,
    },
    List {
        element_type: HostType,
        values: Vec<HostValue>,
    },
    Structural(String),
}

pub(super) fn host_value_has_exact_type(expected: &HostType, actual: &HostValue) -> bool {
    matches!(
        (expected, actual),
        (HostType::F32, HostValue::F32(_))
            | (HostType::F64, HostValue::F64(_))
            | (HostType::Bool, HostValue::Bool(_))
            | (HostType::Int, HostValue::Int(_))
            | (HostType::String, HostValue::String(_))
            | (HostType::Path, HostValue::Path(_))
            | (HostType::Bytes, HostValue::Bytes(_))
            | (HostType::Arch, HostValue::Arch(_))
            | (HostType::Format, HostValue::Format(_))
            | (HostType::Endian, HostValue::Endian(_))
            | (HostType::List(_), HostValue::List { .. })
            | (HostType::Structural(_), HostValue::Structural(_))
    ) || matches!((expected, actual), (HostType::Integer(ty), HostValue::Integer(value)) if ty == &value.ty)
        || matches!((expected, actual), (HostType::Pointer(shape), HostValue::Pointer(value)) if shape == &value.shape)
        || matches!((expected, actual), (HostType::Pointer(shape), HostValue::NullPointer(actual)) if shape == actual)
        || matches!((expected, actual), (HostType::Variant { .. }, HostValue::Variant { value_type, .. }) if expected == value_type.as_ref())
        || matches!(
            (expected, actual),
            (HostType::Enum(expected), HostValue::Enum { enum_type, .. }) if expected == enum_type
        )
}
pub(super) fn validate_fact_result(
    result: &TargetFactResult,
    expected: &HostType,
    schema: &TargetSchemaDefinition,
    node_types: &BTreeMap<&str, &str>,
    admission: &mut AdmissionCharge,
    edges: &mut BTreeSet<String>,
) -> Result<(), CarveError> {
    match result {
        TargetFactResult::Unavailable { reason } => validate_text(
            reason,
            admission.limits.text_bytes,
            "target fact unavailable reason",
            true,
        ),
        TargetFactResult::Value(value) => {
            validate_host_value(value, expected, schema, node_types, admission, edges)
        }
    }
}
pub(super) fn validate_host_value(
    value: &HostValue,
    expected: &HostType,
    schema: &TargetSchemaDefinition,
    node_types: &BTreeMap<&str, &str>,
    admission: &mut AdmissionCharge,
    edges: &mut BTreeSet<String>,
) -> Result<(), CarveError> {
    if !host_value_has_exact_type(expected, value) {
        return Err(source_error(
            "target fact value has the wrong exact HostType",
        ));
    }
    match (expected, value) {
        (HostType::Integer(_), HostValue::Integer(value)) => value.validate()?,
        (HostType::Pointer(_), HostValue::Pointer(value)) => value.validate()?,
        (HostType::Pointer(_), HostValue::NullPointer(shape)) => shape.validate()?,
        (HostType::Int, HostValue::Int(value)) if *value == i128::MIN => {
            return Err(source_error("Int is outside the Carve v1 checked range"));
        }
        (HostType::String, HostValue::String(value)) | (HostType::Path, HostValue::Path(value)) => {
            validate_text(
                value,
                admission.limits.text_bytes,
                "target fact text",
                false,
            )?;
        }
        (HostType::Bytes, HostValue::Bytes(value)) => admission.input_bytes(value.len())?,
        (HostType::Arch, HostValue::Arch(value)) => {
            validate_text(value, admission.limits.text_bytes, "target fact Arch", true)?;
            if !CORE_ARCHES.contains(&value.as_str()) && !schema.arch_extensions.contains(value) {
                return Err(source_error("target fact has an unknown Arch value"));
            }
        }
        (HostType::Format, HostValue::Format(value)) => {
            validate_text(
                value,
                admission.limits.text_bytes,
                "target fact Format",
                true,
            )?;
            if !CORE_FORMATS.contains(&value.as_str()) && !schema.format_extensions.contains(value)
            {
                return Err(source_error("target fact has an unknown Format value"));
            }
        }
        (HostType::Endian, HostValue::Endian(value)) => {
            validate_text(
                value,
                admission.limits.text_bytes,
                "target fact Endian",
                true,
            )?;
            if !CORE_ENDIANS.contains(&value.as_str()) {
                return Err(source_error("target fact has an unknown Endian value"));
            }
        }
        (HostType::Enum(expected_type), HostValue::Enum { enum_type, value }) => {
            let declaration = schema
                .enums
                .iter()
                .find(|item| &item.name == expected_type && &item.name == enum_type)
                .ok_or_else(|| source_error("target fact names an unknown enum type"))?;
            if !declaration.values.contains(value) {
                return Err(source_error("target fact has an unknown enum value"));
            }
        }
        (HostType::Structural(expected_type), HostValue::Structural(node)) => {
            validate_text(
                node,
                admission.limits.text_bytes,
                "target fact structural node",
                true,
            )?;
            let actual_type = node_types
                .get(node.as_str())
                .ok_or_else(|| source_error("target fact refers to an unknown node"))?;
            if *actual_type != expected_type.as_str() {
                return Err(source_error(
                    "target fact structural node has the wrong declared type",
                ));
            }
            edges.insert(node.clone());
        }
        (
            HostType::List(expected_element),
            HostValue::List {
                element_type,
                values,
            },
        ) => {
            if element_type != expected_element.as_ref()
                || matches!(element_type, HostType::List(_))
            {
                return Err(source_error("target fact List element type is invalid"));
            }
            admission.items(values.len())?;
            for value in values {
                validate_host_value(value, element_type, schema, node_types, admission, edges)?;
            }
        }
        _ => {}
    }
    Ok(())
}
