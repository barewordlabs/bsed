//! Instantiate first-order host function type variables from owned arguments.
use crate::value_model::ValueKind;
use crate::{CarveError, HostType};
use std::collections::BTreeMap;

pub(super) fn is_generic(ty: &HostType) -> bool {
    match ty {
        HostType::TypeParameter(_) => true,
        HostType::List(element) => is_generic(element),
        HostType::Variant { variants, .. } => {
            variants.values().flatten().any(|(_, ty)| is_generic(ty))
        }
        _ => false,
    }
}

fn host_type(actual: ValueKind) -> HostType {
    match actual {
        ValueKind::Int => HostType::Int,
        ValueKind::Integer(kind) => HostType::Integer(kind),
        ValueKind::Pointer(shape) => HostType::Pointer(shape),
        ValueKind::F32 => HostType::F32,
        ValueKind::F64 => HostType::F64,
        ValueKind::Bool => HostType::Bool,
        ValueKind::String => HostType::String,
        ValueKind::Path => HostType::Path,
        ValueKind::Bytes => HostType::Bytes,
        ValueKind::Arch => HostType::Arch,
        ValueKind::Format => HostType::Format,
        ValueKind::Endian => HostType::Endian,
        ValueKind::Enum(name) => HostType::Enum(name),
        ValueKind::Variant(ty) => *ty,
        ValueKind::Structural(name) => HostType::Structural(name),
        ValueKind::List(element) => HostType::List(Box::new(host_type(*element))),
    }
}

pub(super) fn bind(
    expected: &HostType,
    actual: ValueKind,
    arguments: &mut BTreeMap<String, HostType>,
) -> Result<(), CarveError> {
    fn unify(
        expected: &HostType,
        actual: &HostType,
        arguments: &mut BTreeMap<String, HostType>,
    ) -> bool {
        match (expected, actual) {
            (HostType::TypeParameter(name), _) => match arguments.get(name) {
                Some(previous) => previous == actual,
                None => {
                    arguments.insert(name.clone(), actual.clone());
                    true
                }
            },
            (HostType::List(left), HostType::List(right)) => unify(left, right, arguments),
            (
                HostType::Variant {
                    name: left,
                    variants,
                },
                HostType::Variant {
                    name: right,
                    variants: actual,
                },
            ) if left == right && variants.len() == actual.len() => {
                variants.iter().all(|(name, fields)| {
                    actual.get(name).is_some_and(|actual| {
                        fields.len() == actual.len()
                            && fields
                                .iter()
                                .zip(actual)
                                .all(|((name, left), (field, right))| {
                                    name == field && unify(left, right, arguments)
                                })
                    })
                })
            }
            _ => expected == actual,
        }
    }
    if !unify(expected, &host_type(actual), arguments) {
        return Err(CarveError::Evaluation(
            "incompatible pure function type arguments".into(),
        ));
    }
    Ok(())
}

pub(super) fn specialize(
    expected: &HostType,
    arguments: &BTreeMap<String, HostType>,
) -> Result<HostType, CarveError> {
    Ok(match expected {
        HostType::TypeParameter(name) => arguments.get(name).cloned().ok_or_else(|| {
            CarveError::Evaluation(format!("unbound pure function type parameter {name}"))
        })?,
        HostType::List(element) => HostType::List(Box::new(specialize(element, arguments)?)),
        HostType::Variant { name, variants } => HostType::Variant {
            name: name.clone(),
            variants: variants
                .iter()
                .map(|(name, fields)| {
                    let fields = fields
                        .iter()
                        .map(|(field, ty)| Ok((field.clone(), specialize(ty, arguments)?)))
                        .collect::<Result<_, CarveError>>()?;
                    Ok((name.clone(), fields))
                })
                .collect::<Result<_, CarveError>>()?,
        },
        _ => expected.clone(),
    })
}
