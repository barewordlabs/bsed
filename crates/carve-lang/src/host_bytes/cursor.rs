//! Owned immutable cursors over a finite captured byte window.
use super::{ByteValue, HostBuiltin, charge, little};
use crate::{CarveError, HostType, value_model::Value};
use std::{cell::Cell, collections::BTreeMap};

const CURSOR_LIMIT: usize = 128 * 1024;

/// Closed record types used by the pure byte cursor operations.
pub fn owned_byte_type(name: &str) -> Option<HostType> {
    let fields = match name {
        "ByteCursor" => vec![
            ("data".into(), HostType::Bytes),
            ("base".into(), HostType::Int),
            ("position".into(), HostType::Int),
        ],
        "CursorWord" => vec![
            ("cursor".into(), owned_byte_type("ByteCursor")?),
            ("value".into(), HostType::Int),
            ("file_offset".into(), HostType::Int),
        ],
        _ => return None,
    };
    Some(HostType::Variant {
        name: name.into(),
        variants: BTreeMap::from([("record".into(), fields)]),
    })
}

fn record(name: &str, fields: BTreeMap<String, Value>) -> Value {
    Value::Variant {
        value_type: Box::new(owned_byte_type(name).expect("registered byte record")),
        variant: "record".into(),
        fields,
    }
}

fn result(name: &str, payload: Result<Value, String>) -> Value {
    let value_type = HostType::Variant {
        name: "Result".into(),
        variants: BTreeMap::from([
            (
                "ok".into(),
                vec![(
                    "value".into(),
                    owned_byte_type(name).expect("registered byte record"),
                )],
            ),
            ("err".into(), vec![("error".into(), HostType::String)]),
        ]),
    };
    let (variant, label, value) = match payload {
        Ok(value) => ("ok", "value", value),
        Err(error) => ("err", "error", Value::String(error, false)),
    };
    Value::Variant {
        value_type: Box::new(value_type),
        variant: variant.into(),
        fields: BTreeMap::from([(label.into(), value)]),
    }
}

fn cursor(data: ByteValue, base: u64, position: usize) -> Value {
    record(
        "ByteCursor",
        BTreeMap::from([
            ("data".into(), Value::Bytes(data)),
            ("base".into(), Value::Int(i128::from(base))),
            ("position".into(), Value::Int(position as i128)),
        ]),
    )
}

pub(super) fn open(hex: Value, base: Value, fuel: &Cell<usize>) -> Result<Value, CarveError> {
    let Value::String(hex, _) = hex else {
        return Err(CarveError::Evaluation(
            "cursor_open expects captured hex text".into(),
        ));
    };
    let base = base.into_int()?;
    charge(fuel, hex.len().min(CURSOR_LIMIT * 2))?;
    let output = (|| -> Result<Value, String> {
        let base = u64::try_from(base).map_err(|_| "cursor base is outside UInt64".to_owned())?;
        if hex.len() > CURSOR_LIMIT * 2 || hex.len() % 2 != 0 {
            return Err("cursor window must contain at most 128 KiB of whole bytes".into());
        }
        base.checked_add((hex.len() / 2) as u64)
            .ok_or_else(|| "cursor window exceeds UInt64".to_owned())?;
        let mut decoded = Vec::with_capacity(hex.len() / 2);
        for pair in hex.as_bytes().as_chunks::<2>().0 {
            let digit = |value| {
                (value as char)
                    .to_digit(16)
                    .map(|value| value as u8)
                    .ok_or_else(|| "cursor window contains an invalid hex digit".to_owned())
            };
            decoded.push(digit(pair[0])? * 16 + digit(pair[1])?);
        }
        Ok(cursor(decoded.into(), base, 0))
    })();
    Ok(result("ByteCursor", output))
}

pub(super) fn read(
    cursor_value: Value,
    width: Value,
    order: Value,
    field: Value,
    fuel: &Cell<usize>,
) -> Result<Value, CarveError> {
    let Value::Variant {
        value_type,
        variant,
        mut fields,
    } = cursor_value
    else {
        return Err(CarveError::Evaluation(
            "cursor_read expects a ByteCursor".into(),
        ));
    };
    if Some(value_type.as_ref()) != owned_byte_type("ByteCursor").as_ref() || variant != "record" {
        return Err(CarveError::Evaluation(
            "cursor_read expects a ByteCursor".into(),
        ));
    }
    let field = match field {
        Value::String(field, _) if !field.is_empty() => field,
        _ => {
            return Err(CarveError::Evaluation(
                "cursor_read requires a layout field name".into(),
            ));
        }
    };
    let order = little(order)?;
    let width_value = width.into_int()?;
    let Some(Value::Bytes(data)) = fields.remove("data") else {
        return Err(CarveError::Evaluation("byte cursor has no data".into()));
    };
    let Some(Value::Int(base)) = fields.remove("base") else {
        return Err(CarveError::Evaluation("byte cursor has no origin".into()));
    };
    let Some(Value::Int(position)) = fields.remove("position") else {
        return Err(CarveError::Evaluation("byte cursor has no position".into()));
    };
    let Ok(base) = u64::try_from(base) else {
        return Err(CarveError::Evaluation(
            "byte cursor origin is invalid".into(),
        ));
    };
    let Ok(position) = usize::try_from(position) else {
        return Err(CarveError::Evaluation(
            "byte cursor position is invalid".into(),
        ));
    };
    let location = base
        .checked_add(position as u64)
        .ok_or_else(|| CarveError::Evaluation("byte cursor position overflows".into()))?;
    let span = (|| -> Result<(usize, usize), String> {
        let fault = |reason| format!("field {field:?} at file offset 0x{location:x}: {reason}");
        let width = usize::try_from(width_value)
            .ok()
            .filter(|width| (1..=8).contains(width))
            .ok_or_else(|| fault("integer width must be between one and eight bytes"))?;
        let end = position
            .checked_add(width)
            .filter(|end| *end <= data.len())
            .ok_or_else(|| fault("field exceeds the captured window"))?;
        Ok((width, end))
    })();
    let (width, end) = match span {
        Ok(span) => span,
        Err(error) => return Ok(result("CursorWord", Err(error))),
    };
    let value = HostBuiltin::Read.evaluate(
        vec![
            Value::Bytes(data.clone()),
            Value::Int(position as i128),
            Value::Int(width as i128),
            Value::Endian(if order { "little" } else { "big" }.into()),
        ],
        fuel,
    )?;
    Ok(result(
        "CursorWord",
        Ok(record(
            "CursorWord",
            BTreeMap::from([
                ("cursor".into(), cursor(data, base, end)),
                ("value".into(), value),
                ("file_offset".into(), Value::Int(i128::from(location))),
            ]),
        )),
    ))
}
