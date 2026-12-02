//! Checked owned machine integers, independent of physical ABI classification.
use crate::{CarveError, HostValue};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Deserialize)]
pub struct IntegerType {
    pub signed: bool,
    pub bits: u8,
}
impl IntegerType {
    pub fn validate(self) -> Result<(), CarveError> {
        if matches!(self.bits, 8 | 16 | 32 | 64) {
            Ok(())
        } else {
            Err(invalid("unsupported owned integer width"))
        }
    }
    pub fn value(self, value: i128) -> Result<OwnedInteger, CarveError> {
        self.validate()?;
        let (minimum, maximum) = if self.signed {
            (
                -(1_i128 << (self.bits - 1)),
                (1_i128 << (self.bits - 1)) - 1,
            )
        } else {
            (0, (1_i128 << self.bits) - 1)
        };
        if value < minimum || value > maximum {
            return Err(invalid(
                "owned integer arithmetic exceeds its declared width",
            ));
        }
        Ok(OwnedInteger { ty: self, value })
    }
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Deserialize)]
pub struct OwnedInteger {
    pub ty: IntegerType,
    pub value: i128,
}
impl OwnedInteger {
    pub fn validate(self) -> Result<(), CarveError> {
        self.ty.value(self.value).map(|_| ())
    }
    pub fn unary(self, operator: &str) -> Result<Self, CarveError> {
        self.validate()?;
        self.ty.value(match operator {
            "-" => self
                .value
                .checked_neg()
                .ok_or_else(|| invalid("owned integer negation overflows"))?,
            "~" if !self.ty.signed => !self.value & ((1_i128 << self.ty.bits) - 1),
            "~" => !self.value,
            _ => return Err(invalid("operator does not admit an owned integer")),
        })
    }
    pub fn binary(self, operator: &str, right: Self) -> Result<HostValue, CarveError> {
        self.validate()?;
        right.validate()?;
        if self.ty != right.ty {
            return Err(invalid(
                "owned integer operands require the same signedness and width",
            ));
        }
        let a = self.value;
        let b = right.value;
        Ok(match operator {
            "==" => HostValue::Bool(a == b),
            "!=" => HostValue::Bool(a != b),
            "<" => HostValue::Bool(a < b),
            "<=" => HostValue::Bool(a <= b),
            ">" => HostValue::Bool(a > b),
            ">=" => HostValue::Bool(a >= b),
            _ => {
                if self.ty.signed
                    && matches!(operator, "/" | "%")
                    && a == -(1_i128 << (self.ty.bits - 1))
                    && b == -1
                {
                    return Err(invalid(
                        "owned integer division overflows its declared width",
                    ));
                }
                if matches!(operator, "<<" | ">>") && (b < 0 || b >= i128::from(self.ty.bits)) {
                    return Err(invalid("owned integer shift exceeds its declared width"));
                }
                HostValue::Integer(
                    self.ty
                        .value(crate::value_model::checked(a, b, operator)?)?,
                )
            }
        })
    }
}
fn invalid(message: &str) -> CarveError {
    CarveError::Evaluation(message.into())
}
