//! Value model.

use std::{
    fmt,
    ops::{Deref, Range},
    sync::Arc,
};

use super::{
    BTreeMap, Capture, CarveError, EngineCapture, EvalContext, HostType, HostValue,
    TargetFactResult,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BindingValue {
    F32(u32),
    F64(u64),
    Int(i128),
    Bool(bool),
    Bytes(Vec<u8>),
    String(String),
    Path(String),
    Arch(String),
    Format(String),
    Endian(String),
    Enum { enum_type: String, value: String },
}

pub(super) fn add_external(
    counter: &mut u64,
    limit: u64,
    name: &'static str,
    amount: u64,
) -> Result<(), CarveError> {
    let required = counter
        .checked_add(amount)
        .ok_or(CarveError::ResourceLimit {
            name,
            configured: limit,
            required: u64::MAX,
        })?;
    if required > limit {
        return Err(CarveError::ResourceLimit {
            name,
            configured: limit,
            required,
        });
    }
    *counter = required;
    Ok(())
}

/// The values already bound to `names` where an assembly atom appears: a
/// scalar capture (with an atom capture's operand class) local to `prefix`,
/// then one under the full name, then an integer binding.
pub(super) fn assembly_values(
    captures: &BTreeMap<String, EngineCapture>,
    bindings: &BTreeMap<String, BindingValue>,
    prefix: Option<&str>,
    names: &[String],
) -> BTreeMap<String, crate::assembly::HoleValue> {
    let capture_value = |key: &str| {
        let capture = captures.get(key)?;
        Some(crate::assembly::HoleValue {
            value: capture.scalar?,
            class: capture.assembly_type.clone(),
            target: capture.target,
        })
    };
    names
        .iter()
        .filter_map(|name| {
            let local = prefix.and_then(|prefix| capture_value(&format!("{prefix}.{name}")));
            let value =
                local
                    .or_else(|| capture_value(name))
                    .or_else(|| match bindings.get(name) {
                        Some(BindingValue::Int(value)) => Some(crate::assembly::HoleValue {
                            value: *value,
                            class: None,
                            target: None,
                        }),
                        _ => None,
                    })?;
            Some((name.clone(), value))
        })
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum ValueKind {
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
    Variant(Box<HostType>),
    Structural(String),
    List(Box<ValueKind>),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Value {
    Integer(crate::OwnedInteger),
    Null,
    NullPointer(crate::OwnedPointerShape),
    Pointer(crate::OwnedPointer),
    /// An unbound integer token may be contextualized; an owned Int binding may not.
    IntegerLiteral(i128),
    F32(u32),
    F64(u64),
    Int(i128),
    Bool(bool),
    Bytes(crate::host_bytes::ByteValue),
    FileBytes(crate::file_rewrite::FileSpan),
    String(String, bool),
    Path(String),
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
        fields: BTreeMap<String, Value>,
    },
    List {
        element_type: Option<ValueKind>,
        values: ListValues,
    },
    Structural(String),
    Capture(String),
}
/// The visible range of a shared, immutable list. The checked bit records
/// that each element has been converted to its exact owned helper type.
#[derive(Clone)]
pub(super) struct ListValues {
    backing: Arc<Vec<Value>>,
    range: Range<usize>,
    checked: bool,
}

impl ListValues {
    pub(super) fn slice(&self, range: Range<usize>) -> Option<Self> {
        self.get(range.clone())?;
        if range.is_empty() {
            return Some(Self {
                checked: self.checked,
                ..Vec::new().into()
            });
        }
        let start = self.range.start;
        Some(Self {
            backing: Arc::clone(&self.backing),
            range: start + range.start..start + range.end,
            checked: self.checked,
        })
    }

    pub(super) fn is_checked(&self) -> bool {
        self.checked
    }

    pub(super) fn checked(values: Vec<Value>) -> Self {
        Self {
            checked: true,
            ..values.into()
        }
    }

    pub(super) fn into_vec(self) -> Vec<Value> {
        if self.range == (0..self.backing.len()) {
            Arc::unwrap_or_clone(self.backing)
        } else {
            self.to_vec()
        }
    }
}

impl From<Vec<Value>> for ListValues {
    fn from(mut values: Vec<Value>) -> Self {
        let len = values.len();
        values.shrink_to_fit();
        Self {
            backing: Arc::new(values),
            range: 0..len,
            checked: false,
        }
    }
}

impl Deref for ListValues {
    type Target = [Value];

    fn deref(&self) -> &[Value] {
        &self.backing[self.range.clone()]
    }
}

impl fmt::Debug for ListValues {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.iter()).finish()
    }
}

impl PartialEq for ListValues {
    fn eq(&self, other: &Self) -> bool {
        (Arc::ptr_eq(&self.backing, &other.backing) && self.range == other.range)
            || self.deref() == other.deref()
    }
}

impl Eq for ListValues {}

impl Value {
    pub(super) fn kind(&self, context: &EvalContext<'_>) -> Result<ValueKind, CarveError> {
        Ok(match self {
            Self::Integer(value) => ValueKind::Integer(value.ty),
            Self::Null => {
                return Err(CarveError::Evaluation(
                    "null requires a contextual pointer type".into(),
                ));
            }
            Self::NullPointer(shape) => ValueKind::Pointer(shape.clone()),
            Self::Pointer(value) => ValueKind::Pointer(value.shape.clone()),
            Self::F32(_) => ValueKind::F32,
            Self::F64(_) => ValueKind::F64,
            Self::Int(_) | Self::IntegerLiteral(_) => ValueKind::Int,
            Self::Bool(_) => ValueKind::Bool,
            Self::Bytes(_) | Self::FileBytes(_) => ValueKind::Bytes,
            Self::String(_, _) => ValueKind::String,
            Self::Path(_) => ValueKind::Path,
            Self::Arch(_) => ValueKind::Arch,
            Self::Format(_) => ValueKind::Format,
            Self::Endian(_) => ValueKind::Endian,
            Self::Enum { enum_type, .. } => ValueKind::Enum(enum_type.clone()),
            Self::Variant { value_type, .. } => ValueKind::Variant(value_type.clone()),
            Self::List {
                element_type: Some(element_type),
                ..
            } => ValueKind::List(Box::new(element_type.clone())),
            Self::List {
                element_type: None, ..
            } => {
                return Err(CarveError::Evaluation(
                    "empty List requires an expected element type".into(),
                ));
            }
            Self::Structural(node) => {
                let facts = context.target.ok_or_else(target_unavailable)?;
                let kind = facts
                    .definition()
                    .nodes
                    .iter()
                    .find(|candidate| candidate.id == *node)
                    .map(|candidate| candidate.kind.clone())
                    .ok_or_else(target_unavailable)?;
                ValueKind::Structural(kind)
            }
            Self::Capture(name) => {
                if capture_value(name, context.captures)?.scalar.is_some() {
                    ValueKind::Int
                } else {
                    return Err(CarveError::UnknownCapture(name.clone()));
                }
            }
        })
    }

    pub(super) fn into_int(self) -> Result<i128, CarveError> {
        match self {
            Self::Int(value) | Self::IntegerLiteral(value) => Ok(value),
            Self::Integer(value) => {
                value.validate()?;
                Ok(value.value)
            }
            _ => Err(CarveError::Evaluation("expected Int".into())),
        }
    }

    pub(super) fn into_int_in(self, context: &EvalContext<'_>) -> Result<i128, CarveError> {
        match self {
            Self::Int(value) | Self::IntegerLiteral(value) => Ok(value),
            Self::Capture(name) => capture_value(&name, context.captures)?
                .scalar
                .ok_or(CarveError::UnknownCapture(name)),
            _ => Err(CarveError::Evaluation("expected Int".into())),
        }
    }

    pub(super) fn into_bool(self) -> Result<bool, CarveError> {
        match self {
            Self::Bool(value) => Ok(value),
            _ => Err(CarveError::Evaluation("expected Bool".into())),
        }
    }

    pub(super) fn into_binding(self) -> Result<BindingValue, CarveError> {
        Ok(match self {
            Self::Integer(value) => {
                value.validate()?;
                BindingValue::Int(value.value)
            }
            Self::F32(value) => BindingValue::F32(value),
            Self::F64(value) => BindingValue::F64(value),
            Self::Int(value) | Self::IntegerLiteral(value) => BindingValue::Int(value),
            Self::Bool(value) => BindingValue::Bool(value),
            Self::Bytes(value) => BindingValue::Bytes(value.to_vec()),
            Self::String(value, _) => BindingValue::String(value),
            Self::Path(value) => BindingValue::Path(value),
            Self::Arch(value) => BindingValue::Arch(value),
            Self::Format(value) => BindingValue::Format(value),
            Self::Endian(value) => BindingValue::Endian(value),
            Self::Enum { enum_type, value } => BindingValue::Enum { enum_type, value },
            Self::Null
            | Self::NullPointer(_)
            | Self::Pointer(_)
            | Self::List { .. }
            | Self::Variant { .. }
            | Self::Structural(_)
            | Self::FileBytes(_)
            | Self::Capture(_) => {
                return Err(CarveError::Evaluation(
                    "Pointer, List and structural values cannot be pattern arguments".into(),
                ));
            }
        })
    }
}

pub(super) fn host_operator(operator: &str) -> Result<&'static str, CarveError> {
    match operator {
        "!" => Ok("!"),
        "-" => Ok("-"),
        "~" => Ok("~"),
        "||" => Ok("||"),
        "&&" => Ok("&&"),
        "|" => Ok("|"),
        "^" => Ok("^"),
        "&" => Ok("&"),
        "==" => Ok("=="),
        "!=" => Ok("!="),
        "<" => Ok("<"),
        "<=" => Ok("<="),
        ">" => Ok(">"),
        ">=" => Ok(">="),
        "in" => Ok("in"),
        "<<" => Ok("<<"),
        ">>" => Ok(">>"),
        "+" => Ok("+"),
        "*" => Ok("*"),
        "/" => Ok("/"),
        "%" => Ok("%"),
        other => Err(CarveError::SourceExpression(format!(
            "unsupported retained host operator `{other}`"
        ))),
    }
}

pub(super) fn resolve_name(name: &str, context: &EvalContext<'_>) -> Result<Value, CarveError> {
    if let Some(value) = context
        .host_locals
        .as_ref()
        .and_then(|locals| locals.get(name))
    {
        return Ok(value.clone());
    }
    if name == "self" {
        return context
            .target
            .map(|facts| Value::Structural(facts.definition().root.clone()))
            .ok_or_else(target_unavailable);
    }
    if let Some(value) = context
        .region_start
        .captures
        .and_then(|c| c.arguments.get(name))
    {
        return Ok(Value::FileBytes(value.clone()));
    }
    if let Some(value) = context.bindings.get(name) {
        return Ok(binding_value(value));
    }
    if context.captures.contains_key(name) {
        return Ok(Value::Capture(name.into()));
    }
    let suffix = format!(".{name}");
    let matches = context
        .captures
        .keys()
        .filter(|candidate| candidate.ends_with(&suffix))
        .collect::<Vec<_>>();
    if let [capture] = matches.as_slice() {
        return Ok(Value::Capture((**capture).clone()));
    }
    if let Some(value) = resolve_declared_constant(name, context)? {
        return Ok(value);
    }
    if ["raw", "macho", "elf", "pe"].contains(&name)
        || context
            .schema
            .is_some_and(|schema| schema.format_extensions().iter().any(|value| value == name))
        || context.target.is_some_and(|target| {
            target
                .schema()
                .definition()
                .format_extensions
                .iter()
                .any(|value| value == name)
        })
    {
        return Ok(Value::Format(name.into()));
    }
    if crate::assembly::CORE_ARCHITECTURES.contains(&name)
        || context
            .schema
            .is_some_and(|schema| schema.arch_extensions().iter().any(|value| value == name))
        || context.target.is_some_and(|target| {
            target
                .schema()
                .definition()
                .arch_extensions
                .iter()
                .any(|value| value == name)
        })
    {
        return Ok(Value::Arch(name.into()));
    }
    if ["little", "big"].contains(&name) {
        return Ok(Value::Endian(name.into()));
    }
    let mut enum_matches = Vec::new();
    if let Some(schema) = context.schema {
        for declaration in schema.enums() {
            if declaration.values.iter().any(|value| value == name) {
                enum_matches.push((declaration.name.clone(), name.to_owned()));
            }
        }
    }
    if let Some(target) = context.target {
        for declaration in &target.schema().definition().enums {
            if declaration.values.iter().any(|value| value == name) {
                enum_matches.push((declaration.name.clone(), name.to_owned()));
            }
        }
    }
    enum_matches.sort();
    enum_matches.dedup();
    if let [(enum_type, value)] = enum_matches.as_slice() {
        return Ok(Value::Enum {
            enum_type: enum_type.clone(),
            value: value.clone(),
        });
    }
    Err(CarveError::UnknownCapture(name.into()))
}

pub(super) fn resolve_declared_constant(
    name: &str,
    context: &EvalContext<'_>,
) -> Result<Option<Value>, CarveError> {
    if ["raw", "macho", "elf", "pe"].contains(&name)
        || context
            .schema
            .is_some_and(|schema| schema.format_extensions().iter().any(|value| value == name))
        || context.target.is_some_and(|target| {
            target
                .schema()
                .definition()
                .format_extensions
                .iter()
                .any(|value| value == name)
        })
    {
        return Ok(Some(Value::Format(name.into())));
    }
    if crate::assembly::CORE_ARCHITECTURES.contains(&name)
        || context
            .schema
            .is_some_and(|schema| schema.arch_extensions().iter().any(|value| value == name))
        || context.target.is_some_and(|target| {
            target
                .schema()
                .definition()
                .arch_extensions
                .iter()
                .any(|value| value == name)
        })
    {
        return Ok(Some(Value::Arch(name.into())));
    }
    if ["little", "big"].contains(&name) {
        return Ok(Some(Value::Endian(name.into())));
    }
    let mut enum_matches = Vec::new();
    if let Some(schema) = context.schema {
        for declaration in schema.enums() {
            if declaration.values.iter().any(|value| value == name) {
                enum_matches.push((declaration.name.clone(), name.to_owned()));
            }
        }
    }
    if let Some(target) = context.target {
        for declaration in &target.schema().definition().enums {
            if declaration.values.iter().any(|value| value == name) {
                enum_matches.push((declaration.name.clone(), name.to_owned()));
            }
        }
    }
    enum_matches.sort();
    enum_matches.dedup();
    match enum_matches.as_slice() {
        [] => Ok(None),
        [(enum_type, value)] => Ok(Some(Value::Enum {
            enum_type: enum_type.clone(),
            value: value.clone(),
        })),
        _ => Err(CarveError::Evaluation(format!(
            "qualified value `{name}` is ambiguous"
        ))),
    }
}

pub(super) fn binding_value(value: &BindingValue) -> Value {
    match value {
        BindingValue::F32(value) => Value::F32(*value),
        BindingValue::F64(value) => Value::F64(*value),
        BindingValue::Int(value) => Value::Int(*value),
        BindingValue::Bool(value) => Value::Bool(*value),
        BindingValue::Bytes(value) => Value::Bytes(value.clone().into()),
        BindingValue::String(value) => Value::String(value.clone(), false),
        BindingValue::Path(value) => Value::Path(value.clone()),
        BindingValue::Arch(value) => Value::Arch(value.clone()),
        BindingValue::Format(value) => Value::Format(value.clone()),
        BindingValue::Endian(value) => Value::Endian(value.clone()),
        BindingValue::Enum { enum_type, value } => Value::Enum {
            enum_type: enum_type.clone(),
            value: value.clone(),
        },
    }
}

pub(super) fn value_for_host_type(
    value: &Value,
    expected: &HostType,
    context: &EvalContext<'_>,
) -> Result<HostValue, CarveError> {
    Ok(match (value, expected) {
        (Value::IntegerLiteral(value), HostType::Integer(ty)) => {
            HostValue::Integer(ty.value(*value)?)
        }
        (Value::Integer(value), HostType::Integer(ty)) if &value.ty == ty => {
            value.validate()?;
            HostValue::Integer(*value)
        }
        (Value::Null, HostType::Pointer(shape)) => {
            shape.validate()?;
            HostValue::NullPointer(shape.clone())
        }
        (Value::NullPointer(actual), HostType::Pointer(shape)) if actual == shape => {
            shape.validate()?;
            HostValue::NullPointer(shape.clone())
        }
        (Value::Pointer(value), HostType::Pointer(shape)) if &value.shape == shape => {
            value.validate()?;
            HostValue::Pointer(value.clone())
        }
        (Value::F32(value), HostType::F32) => HostValue::F32(*value),
        (Value::F64(value), HostType::F64) => HostValue::F64(*value),
        (Value::Bool(value), HostType::Bool) => HostValue::Bool(*value),
        (Value::IntegerLiteral(value), HostType::F32) => crate::integer_literal_float(*value, 32)?,
        (Value::IntegerLiteral(value), HostType::F64) => crate::integer_literal_float(*value, 64)?,
        (Value::Int(value) | Value::IntegerLiteral(value), HostType::Int) => HostValue::Int(*value),
        (Value::Capture(name), HostType::Int) => HostValue::Int(
            capture_value(name, context.captures)?
                .scalar
                .ok_or_else(|| CarveError::UnknownCapture(name.clone()))?,
        ),
        (Value::String(value, _), HostType::String) => HostValue::String(value.clone()),
        (Value::String(value, true), HostType::Path) => HostValue::Path(value.clone()),
        (Value::Path(value), HostType::Path) => HostValue::Path(value.clone()),
        (Value::Bytes(value), HostType::Bytes) => HostValue::Bytes(value.to_vec()),
        (Value::Arch(value), HostType::Arch) => HostValue::Arch(value.clone()),
        (Value::Format(value), HostType::Format) => HostValue::Format(value.clone()),
        (Value::Endian(value), HostType::Endian) => HostValue::Endian(value.clone()),
        (
            Value::List {
                values,
                element_type: actual,
            },
            HostType::List(element_type),
        ) => {
            if let Some(actual) = actual
                && *actual != host_type_kind(element_type)?
            {
                return Err(CarveError::Evaluation(
                    "List has the wrong exact element type".into(),
                ));
            }
            HostValue::List {
                element_type: element_type.as_ref().clone(),
                values: values
                    .iter()
                    .map(|value| value_for_host_type(value, element_type, context))
                    .collect::<Result<Vec<_>, _>>()?,
            }
        }
        (Value::Enum { enum_type, value }, HostType::Enum(expected_type))
            if enum_type == expected_type =>
        {
            HostValue::Enum {
                enum_type: enum_type.clone(),
                value: value.clone(),
            }
        }
        (
            Value::Variant {
                value_type,
                variant,
                fields,
            },
            HostType::Variant { variants, .. },
        ) if value_type.as_ref() == expected => {
            let declared = variants
                .get(variant)
                .ok_or_else(|| CarveError::Evaluation("unknown owned variant".into()))?;
            if declared.len() != fields.len() {
                return Err(CarveError::Evaluation(
                    "owned variant has the wrong field count".into(),
                ));
            }
            HostValue::Variant {
                value_type: value_type.clone(),
                variant: variant.clone(),
                fields: declared
                    .iter()
                    .map(|(name, ty)| {
                        let value = fields.get(name).ok_or_else(|| {
                            CarveError::Evaluation(format!("missing owned variant field {name}"))
                        })?;
                        Ok((name.clone(), value_for_host_type(value, ty, context)?))
                    })
                    .collect::<Result<_, CarveError>>()?,
            }
        }
        _ => {
            return Err(CarveError::Evaluation(
                "locator argument has the wrong exact type".into(),
            ));
        }
    })
}

pub(super) fn fact_value(result: &TargetFactResult) -> Result<Value, CarveError> {
    match result {
        TargetFactResult::Value(value) => host_value(value),
        TargetFactResult::Unavailable { reason } => Err(CarveError::Evaluation(format!(
            "target fact is unavailable: {reason}"
        ))),
    }
}
pub(super) fn host_value(value: &HostValue) -> Result<Value, CarveError> {
    Ok(match value {
        HostValue::Integer(value) => {
            value.validate()?;
            Value::Integer(*value)
        }
        HostValue::Pointer(value) => {
            value.validate()?;
            Value::Pointer(value.clone())
        }
        HostValue::NullPointer(shape) => {
            shape.validate()?;
            Value::NullPointer(shape.clone())
        }
        HostValue::Bool(value) => Value::Bool(*value),
        HostValue::F32(value) => Value::F32(*value),
        HostValue::F64(value) => Value::F64(*value),
        HostValue::Int(value) => Value::Int(*value),
        HostValue::String(value) => Value::String(value.clone(), false),
        HostValue::Path(value) => Value::Path(value.clone()),
        HostValue::Bytes(value) => Value::Bytes(value.clone().into()),
        HostValue::Arch(value) => Value::Arch(value.clone()),
        HostValue::Format(value) => Value::Format(value.clone()),
        HostValue::Endian(value) => Value::Endian(value.clone()),
        HostValue::Enum { enum_type, value } => Value::Enum {
            enum_type: enum_type.clone(),
            value: value.clone(),
        },
        HostValue::Variant {
            value_type,
            variant,
            fields,
        } => {
            let value = Value::Variant {
                value_type: value_type.clone(),
                variant: variant.clone(),
                fields: fields
                    .iter()
                    .map(|(name, value)| Ok((name.clone(), host_value(value)?)))
                    .collect::<Result<_, CarveError>>()?,
            };
            // Public embeddings can supply owned values directly. Validate
            // the complete payload before member access or scope substitution
            // can expose one apparently well-typed field from a malformed one.
            let captures = BTreeMap::new();
            let bindings = BTreeMap::new();
            let context = EvalContext {
                captures: &captures,
                bindings: &bindings,
                region_start: Default::default(),
                target: None,
                schema: None,
                host_functions: None,
                host_fuel: None,
                host_depth: 0,
                host_locals: None,
                host_type_arguments: None,
            };
            value_for_host_type(&value, value_type, &context)?;
            value
        }
        HostValue::List {
            element_type,
            values,
        } => Value::List {
            element_type: Some(host_type_kind(element_type)?),
            values: values
                .iter()
                .map(host_value)
                .collect::<Result<Vec<_>, _>>()?
                .into(),
        },
        HostValue::Structural(node) => Value::Structural(node.clone()),
    })
}
pub(super) fn host_type_kind(value: &HostType) -> Result<ValueKind, CarveError> {
    Ok(match value {
        HostType::Integer(ty) => ValueKind::Integer(*ty),
        HostType::Pointer(shape) => ValueKind::Pointer(shape.clone()),
        HostType::Bool => ValueKind::Bool,
        HostType::F32 => ValueKind::F32,
        HostType::F64 => ValueKind::F64,
        HostType::Int => ValueKind::Int,
        HostType::String => ValueKind::String,
        HostType::Path => ValueKind::Path,
        HostType::Bytes => ValueKind::Bytes,
        HostType::Arch => ValueKind::Arch,
        HostType::Format => ValueKind::Format,
        HostType::Endian => ValueKind::Endian,
        HostType::Enum(name) => ValueKind::Enum(name.clone()),
        HostType::Variant { .. } => ValueKind::Variant(Box::new(value.clone())),
        HostType::Structural(name) => ValueKind::Structural(name.clone()),
        HostType::List(element) => ValueKind::List(Box::new(host_type_kind(element)?)),
        HostType::TypeParameter(name) => {
            return Err(CarveError::Evaluation(format!(
                "unbound host type parameter {name}"
            )));
        }
    })
}

pub(super) fn precedence(operator: &str) -> u8 {
    match operator {
        "||" => 1,
        "&&" => 2,
        "|" => 3,
        "^" => 4,
        "&" => 5,
        "==" | "!=" => 6,
        "<" | "<=" | ">" | ">=" | "in" => 7,
        "<<" | ">>" => 8,
        "+" | "-" => 9,
        "*" | "/" | "%" => 10,
        _ => 0,
    }
}
pub(super) fn apply_operator(
    operator: &str,
    left: Value,
    right: Value,
    context: &EvalContext<'_>,
) -> Result<Value, CarveError> {
    if operator != "in"
        && let Value::Integer(typed) = &left
    {
        let right = match &right {
            Value::Integer(value) => *value,
            Value::IntegerLiteral(value) => typed.ty.value(*value)?,
            _ => {
                return Err(CarveError::Evaluation(
                    "owned integer operands require the same signedness and width".into(),
                ));
            }
        };
        return host_value(&typed.binary(operator, right)?);
    }
    if operator != "in"
        && let Value::Integer(typed) = &right
    {
        let left = match &left {
            Value::IntegerLiteral(value) => typed.ty.value(*value)?,
            _ => {
                return Err(CarveError::Evaluation(
                    "owned integer operands require the same signedness and width".into(),
                ));
            }
        };
        return host_value(&left.binary(operator, *typed)?);
    }
    if matches!(operator, "==" | "!=") {
        let null_pointer_equal = match (&left, &right) {
            (Value::Null, Value::Pointer(value)) | (Value::Pointer(value), Value::Null) => {
                Some(value.address == 0)
            }
            (Value::Null, Value::NullPointer(_)) | (Value::NullPointer(_), Value::Null) => {
                Some(true)
            }
            _ => None,
        };
        if let Some(equal) = null_pointer_equal {
            return Ok(Value::Bool(if operator == "==" { equal } else { !equal }));
        }
    }
    if matches!(&left, Value::F32(_) | Value::F64(_))
        || matches!(&right, Value::F32(_) | Value::F64(_))
    {
        let bits = if matches!(&left, Value::F32(_)) || matches!(&right, Value::F32(_)) {
            32
        } else {
            64
        };
        let owned = |value: &Value| -> Result<HostValue, CarveError> {
            Ok(match value {
                Value::F32(bits) => HostValue::F32(*bits),
                Value::F64(bits) => HostValue::F64(*bits),
                Value::IntegerLiteral(value) => crate::integer_literal_float(*value, bits)?,
                _ => {
                    return Err(CarveError::Evaluation(
                        "floating operands must have the same exact width".into(),
                    ));
                }
            })
        };
        return host_value(&crate::evaluate_float_binary(
            operator,
            &owned(&left)?,
            &owned(&right)?,
        )?);
    }
    match operator {
        "==" | "!=" => {
            let left = materialize_value(left, context)?;
            let right = materialize_value(right, context)?;
            let left_kind = left.kind(context)?;
            let right_kind = right.kind(context)?;
            if left_kind != right_kind
                || matches!(left_kind, ValueKind::List(_) | ValueKind::Structural(_))
            {
                return Err(CarveError::Evaluation(
                    "equality requires equal scalar types or Bytes".into(),
                ));
            }
            if let (Some(fuel), Value::Bytes(left), Value::Bytes(right)) =
                (context.host_fuel, &left, &right)
                && left.len() == right.len()
            {
                crate::host_bytes::charge(fuel, left.len())?;
            }
            let equal = values_equal(&left, &right)?;
            Ok(Value::Bool(if operator == "==" { equal } else { !equal }))
        }
        "<" | "<=" | ">" | ">=" => {
            let l = left.into_int_in(context)?;
            let r = right.into_int_in(context)?;
            Ok(Value::Bool(match operator {
                "<" => l < r,
                "<=" => l <= r,
                ">" => l > r,
                ">=" => l >= r,
                _ => {
                    return Err(CarveError::Evaluation(format!(
                        "unknown comparison operator `{operator}`"
                    )));
                }
            }))
        }
        "in" => {
            let left = materialize_value(left, context)?;
            let Value::List {
                element_type,
                values,
            } = right
            else {
                return Err(CarveError::Evaluation(
                    "right operand of `in` must be List".into(),
                ));
            };
            let left_kind = left.kind(context)?;
            if let Some(element_type) = element_type
                && element_type != left_kind
            {
                return Err(CarveError::Evaluation(
                    "`in` operands have different element types".into(),
                ));
            }
            if matches!(left_kind, ValueKind::List(_) | ValueKind::Structural(_)) {
                return Err(CarveError::Evaluation(
                    "opaque structural and List values are not comparable".into(),
                ));
            }
            for value in values.iter() {
                if values_equal(&left, value)? {
                    return Ok(Value::Bool(true));
                }
            }
            Ok(Value::Bool(false))
        }
        "+" | "-" | "*" | "/" | "%" | "<<" | ">>" | "&" | "^" | "|" => {
            let literals = matches!(
                (&left, &right),
                (Value::IntegerLiteral(_), Value::IntegerLiteral(_))
            );
            let value = checked(
                left.into_int_in(context)?,
                right.into_int_in(context)?,
                operator,
            )?;
            Ok(if literals {
                Value::IntegerLiteral(value)
            } else {
                Value::Int(value)
            })
        }
        _ => Err(CarveError::Evaluation(format!(
            "unsupported operator `{operator}`"
        ))),
    }
}

pub(super) fn materialize_value(
    value: Value,
    context: &EvalContext<'_>,
) -> Result<Value, CarveError> {
    match value {
        Value::Capture(name) => capture_value(&name, context.captures)?
            .scalar
            .map(Value::Int)
            .ok_or(CarveError::UnknownCapture(name)),
        value => Ok(value),
    }
}
pub(super) fn values_equal(left: &Value, right: &Value) -> Result<bool, CarveError> {
    Ok(match (left, right) {
        (Value::Integer(left), Value::Integer(right)) => left == right,
        (Value::Pointer(left), Value::Pointer(right)) => left == right,
        (Value::NullPointer(left), Value::NullPointer(right)) => left == right,
        (Value::Pointer(value), Value::NullPointer(shape))
        | (Value::NullPointer(shape), Value::Pointer(value)) => {
            &value.shape == shape && value.address == 0
        }
        (Value::F32(left), Value::F32(right)) => f32::from_bits(*left) == f32::from_bits(*right),
        (Value::F64(left), Value::F64(right)) => f64::from_bits(*left) == f64::from_bits(*right),
        (
            Value::Int(left) | Value::IntegerLiteral(left),
            Value::Int(right) | Value::IntegerLiteral(right),
        ) => left == right,
        (Value::Bool(left), Value::Bool(right)) => left == right,
        (Value::FileBytes(a), Value::FileBytes(b)) => a.equals_span(b)?,
        (Value::FileBytes(a), Value::Bytes(b)) | (Value::Bytes(b), Value::FileBytes(a)) => {
            b.equals_span(a)?
        }
        (Value::Bytes(left), Value::Bytes(right)) => left == right,
        (Value::String(left, _), Value::String(right, _)) => left == right,
        (Value::Path(left), Value::Path(right)) => left == right,
        (Value::Arch(left), Value::Arch(right)) => left == right,
        (Value::Format(left), Value::Format(right)) => left == right,
        (Value::Endian(left), Value::Endian(right)) => left == right,
        (
            Value::Enum {
                enum_type: left_type,
                value: left,
            },
            Value::Enum {
                enum_type: right_type,
                value: right,
            },
        ) => left_type == right_type && left == right,
        (
            Value::Variant {
                value_type: left_type,
                variant: left_variant,
                fields: left,
            },
            Value::Variant {
                value_type: right_type,
                variant: right_variant,
                fields: right,
            },
        ) => {
            if left_type != right_type || left_variant != right_variant || left.len() != right.len()
            {
                return Ok(false);
            }
            for (name, value) in left {
                let Some(other) = right.get(name) else {
                    return Ok(false);
                };
                if !values_equal(value, other)? {
                    return Ok(false);
                }
            }
            true
        }
        _ => false,
    })
}

pub(super) fn checked(left: i128, right: i128, operator: &str) -> Result<i128, CarveError> {
    if left == i128::MIN || right == i128::MIN {
        return Err(arithmetic_failure(operator));
    }
    let value = match operator {
        "+" => left.checked_add(right),
        "-" => left.checked_sub(right),
        "*" => left.checked_mul(right),
        "/" => left.checked_div(right),
        "%" => left.checked_rem(right),
        "<<" => u32::try_from(right).ok().and_then(|shift| {
            if left == 0 {
                Some(0)
            } else if shift >= 127 {
                None
            } else {
                1_i128
                    .checked_shl(shift)
                    .and_then(|factor| left.checked_mul(factor))
            }
        }),
        ">>" => u32::try_from(right).ok().map(|shift| {
            if shift >= 127 {
                if left < 0 { -1 } else { 0 }
            } else {
                left >> shift
            }
        }),
        "&" => Some(left & right),
        "^" => Some(left ^ right),
        "|" => Some(left | right),
        _ => None,
    };
    value
        .filter(|value| *value != i128::MIN)
        .ok_or_else(|| arithmetic_failure(operator))
}
pub(super) fn arithmetic_failure(operator: &str) -> CarveError {
    CarveError::Evaluation(format!("arithmetic failure for `{operator}`"))
}
pub(super) fn target_unavailable() -> CarveError {
    CarveError::Evaluation("target fact or locator invocation is unavailable".into())
}

pub(super) fn capture_value<'a>(
    name: &str,
    captures: &'a BTreeMap<String, EngineCapture>,
) -> Result<&'a EngineCapture, CarveError> {
    if let Some(capture) = captures.get(name) {
        return Ok(capture);
    }
    let suffix = format!(".{name}");
    let mut matching = captures
        .iter()
        .filter_map(|(key, capture)| key.ends_with(&suffix).then_some(capture));
    let first = matching.next();
    match (first, matching.next()) {
        (Some(capture), None) => Ok(capture),
        _ => Err(CarveError::UnknownCapture(name.into())),
    }
}
