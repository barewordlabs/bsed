use anyhow::{Context, Result, bail, ensure};
use bsed_lang::{
    BindingValue, PatternParameterSchema, PatternParameterType, RuleBindingType, RuleBindingValue,
    RuleParameterSchema, TargetEnumSchema,
};
use std::collections::BTreeMap;

use crate::{args::Language, language::bytes_arg};

#[derive(Default)]
pub struct Bindings {
    pub enums: Vec<TargetEnumSchema>,
    values: BTreeMap<String, (RuleBindingType, RuleBindingValue)>,
    assembly_types: BTreeMap<String, String>,
}

impl Bindings {
    pub fn parse(options: &Language) -> Result<Self> {
        let mut result = Self::default();
        for definition in &options.enums {
            let (name, values) = definition
                .split_once('=')
                .context("expected --enum Type=value1,value2")?;
            result.enums.push(TargetEnumSchema {
                name: name.into(),
                values: values.split(',').map(String::from).collect(),
            });
        }
        for binding in &options.bindings {
            let (parameter, raw) = binding
                .split_once('=')
                .context("expected --bind name[:Type]=value")?;
            let (name, kind) = parameter.split_once(':').unwrap_or((parameter, "Int"));
            use RuleBindingType as T;
            use RuleBindingValue as V;
            let pair = match kind {
                kind if kind == "Int" || kind.starts_with("asm.") => {
                    if let Some(class) = kind.strip_prefix("asm.") {
                        result.assembly_types.insert(name.into(), class.into());
                    }
                    let (negative, rest) = if let Some(s) = raw.strip_prefix('-') {
                        (true, s)
                    } else if let Some(s) = raw.strip_prefix('+') {
                        (false, s)
                    } else {
                        (false, raw)
                    };
                    let digits = rest.replace('_', "");
                    ensure!(
                        !digits.is_empty() && !digits.starts_with(['-', '+']),
                        "invalid Int binding '{raw}'"
                    );
                    let magnitude: u128 = if let Some(hex) = digits
                        .strip_prefix("0x")
                        .or_else(|| digits.strip_prefix("0X"))
                    {
                        u128::from_str_radix(hex, 16)
                            .with_context(|| format!("invalid Int binding '{raw}'"))?
                    } else {
                        digits
                            .parse()
                            .with_context(|| format!("invalid Int binding '{raw}'"))?
                    };
                    let signed = if negative && magnitude == 1u128 << 127 {
                        i128::MIN
                    } else {
                        let v = i128::try_from(magnitude)
                            .with_context(|| format!("Int binding '{raw}' out of range"))?;
                        if negative {
                            v.checked_neg()
                                .with_context(|| format!("Int binding '{raw}' out of range"))?
                        } else {
                            v
                        }
                    };
                    (T::Int, V::Int(signed))
                }
                "Bool" => (T::Bool, V::Bool(raw.parse()?)),
                "Bytes" => (T::Bytes, V::Bytes(bytes_arg(raw, false)?)),
                "String" => (T::String, V::String(raw.into())),
                "Path" => (T::Path, V::Path(raw.into())),
                "Format" => (T::Format, V::Format(raw.into())),
                "Arch" => (T::Arch, V::Arch(raw.into())),
                "Endian" => (T::Endian, V::Endian(raw.into())),
                name if result.enums.iter().any(|e| e.name == name) => (
                    T::Enum(name.into()),
                    V::Enum {
                        enum_type: name.into(),
                        value: raw.into(),
                    },
                ),
                _ => bail!("unknown binding type '{kind}'"),
            };
            ensure!(
                result.values.insert(name.into(), pair).is_none(),
                "duplicate binding '{name}'"
            );
        }
        Ok(result)
    }

    pub fn has_assembly_parameters(&self) -> bool {
        !self.assembly_types.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn rule_schema(&self) -> Vec<RuleParameterSchema> {
        self.values
            .iter()
            .map(|(name, (kind, _))| RuleParameterSchema {
                name: name.clone(),
                kind: kind.clone(),
            })
            .collect()
    }

    pub fn rule_values(&self) -> BTreeMap<String, RuleBindingValue> {
        self.values
            .iter()
            .map(|(name, (_, value))| (name.clone(), value.clone()))
            .collect()
    }

    pub fn pattern_schema(&self) -> Result<Vec<PatternParameterSchema>> {
        ensure!(
            self.enums.is_empty(),
            "enum declarations apply to rewrite rules"
        );
        self.values
            .iter()
            .map(|(name, (kind, _))| {
                let kind = match kind {
                    RuleBindingType::Int => self
                        .assembly_types
                        .get(name)
                        .map_or(PatternParameterType::Int, |class| {
                            PatternParameterType::Assembly(class.clone())
                        }),
                    RuleBindingType::Bool => PatternParameterType::Bool,
                    RuleBindingType::Bytes => PatternParameterType::Bytes,
                    _ => bail!("pattern binding '{name}' must be Int, Bool, or Bytes"),
                };
                Ok(PatternParameterSchema {
                    name: name.clone(),
                    kind,
                })
            })
            .collect()
    }

    pub fn pattern_values(&self) -> Result<BTreeMap<String, BindingValue>> {
        self.values
            .iter()
            .map(|(name, (_, value))| {
                let value = match value {
                    RuleBindingValue::Int(v) => BindingValue::Int(*v),
                    RuleBindingValue::Bool(v) => BindingValue::Bool(*v),
                    RuleBindingValue::Bytes(v) => BindingValue::Bytes(v.clone()),
                    _ => bail!("pattern binding '{name}' must be Int, Bool, or Bytes"),
                };
                Ok((name.clone(), value))
            })
            .collect()
    }
}
