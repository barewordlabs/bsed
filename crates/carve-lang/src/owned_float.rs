//! Width-preserving IEEE host scalars. Identity uses bits; language comparisons
//! use IEEE numeric equality, including unordered NaNs and equal signed zeros.
use crate::{CarveError, HostValue};

/// Length of one explicit-width decimal literal (`1.25f32`, `2e-3f64`).
/// The sign belongs to the retained unary expression, never to this token.
pub fn float_literal_prefix_len(source: &str) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut end = 0;
    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
        end += 1;
    }
    if end == 0 {
        return None;
    }
    if bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
        end += 1;
        while bytes.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        end += 1;
        if matches!(bytes.get(end), Some(b'+' | b'-')) {
            end += 1;
        }
        let digits = end;
        while bytes.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        if digits == end {
            return None;
        }
    }
    if !source[end..].starts_with("f32") && !source[end..].starts_with("f64") {
        return None;
    }
    end += 3;
    if bytes
        .get(end)
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
    {
        return None;
    }
    Some(end)
}

/// Parse only a retained literal token. Decimal overflow rejects; nonfinite
/// native values remain representable by their exact bits in [`HostValue`].
pub fn parse_host_float_literal(source: &str) -> Result<HostValue, CarveError> {
    if float_literal_prefix_len(source) != Some(source.len()) {
        return Err(CarveError::Evaluation(
            "expected an explicit-width float literal".into(),
        ));
    }
    let number = &source[..source.len() - 3];
    if source.ends_with("f32") {
        let value: f32 = number.parse().map_err(|_| invalid())?;
        if !value.is_finite() {
            return Err(invalid());
        }
        Ok(HostValue::F32(value.to_bits()))
    } else {
        let value: f64 = number.parse().map_err(|_| invalid())?;
        if !value.is_finite() {
            return Err(invalid());
        }
        Ok(HostValue::F64(value.to_bits()))
    }
}
fn invalid() -> CarveError {
    CarveError::Evaluation("float literal exceeds its declared width".into())
}

/// Evaluate same-width IEEE arithmetic/comparison. No integer coercion or
/// implicit width conversion is admitted. Arithmetic follows IEEE rounding,
/// infinities and NaNs; passing a value through never canonicalizes its bits.
pub fn evaluate_float_binary(
    operator: &str,
    left: &HostValue,
    right: &HostValue,
) -> Result<HostValue, CarveError> {
    macro_rules! apply {
        ($left:expr, $right:expr, $float:ident, $variant:ident) => {{
            let left = $float::from_bits($left);
            let right = $float::from_bits($right);
            match operator {
                "+" => HostValue::$variant((left + right).to_bits()),
                "-" => HostValue::$variant((left - right).to_bits()),
                "*" => HostValue::$variant((left * right).to_bits()),
                "/" => HostValue::$variant((left / right).to_bits()),
                "%" => HostValue::$variant((left % right).to_bits()),
                "==" => HostValue::Bool(left == right),
                "!=" => HostValue::Bool(left != right),
                "<" => HostValue::Bool(left < right),
                "<=" => HostValue::Bool(left <= right),
                ">" => HostValue::Bool(left > right),
                ">=" => HostValue::Bool(left >= right),
                _ => {
                    return Err(CarveError::Evaluation(
                        "operator does not admit floating values".into(),
                    ));
                }
            }
        }};
    }
    Ok(match (left, right) {
        (HostValue::F32(left), HostValue::F32(right)) => apply!(*left, *right, f32, F32),
        (HostValue::F64(left), HostValue::F64(right)) => apply!(*left, *right, f64, F64),
        _ => {
            return Err(CarveError::Evaluation(
                "floating operands must have the same exact width".into(),
            ));
        }
    })
}

/// Preserve the language's existing contextual integer-literal rule: conversion
/// is permitted only when the integer is exactly representable at this width.
pub fn integer_literal_float(value: i128, bits: u16) -> Result<HostValue, CarveError> {
    let precision = match bits {
        32 => 24,
        64 => 53,
        _ => return Err(invalid()),
    };
    let magnitude = value.unsigned_abs();
    if magnitude != 0
        && u128::BITS - magnitude.leading_zeros() - magnitude.trailing_zeros() > precision
    {
        return Err(invalid());
    }
    Ok(if bits == 32 {
        HostValue::F32((value as f32).to_bits())
    } else {
        HostValue::F64((value as f64).to_bits())
    })
}
