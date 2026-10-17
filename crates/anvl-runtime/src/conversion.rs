use super::*;
use anvl_type::{
    ConversionPolicy, ConversionResult, NumericValue, conversion_can_fail, conversion_is_valid,
    conversion_result_type, convert_numeric,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NumericConversion {
    pub source: PrimitiveType,
    pub target: PrimitiveType,
    pub policy: ConversionPolicy,
    pub option_definition: Option<DigestDescriptor>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConversionError {
    Invalid,
    Overflow,
}

impl NumericConversion {
    pub fn result_type(&self) -> CanonicalType {
        conversion_result_type(self.target, self.policy)
    }

    pub fn can_fail(&self) -> bool {
        self.source != PrimitiveType::Never
            && conversion_can_fail(self.source, self.target, self.policy)
    }

    pub fn matches_types(&self, source: &CanonicalType, result: &CanonicalType) -> bool {
        let valid = if self.source == PrimitiveType::Never {
            [
                PrimitiveType::I8,
                PrimitiveType::U8,
                PrimitiveType::F64,
                PrimitiveType::Char,
            ]
            .into_iter()
            .any(|source| conversion_is_valid(source, self.target, self.policy))
        } else {
            conversion_is_valid(self.source, self.target, self.policy)
        };
        valid
            && *source == CanonicalType::Primitive(self.source)
            && *result == self.result_type()
            && (self.policy == ConversionPolicy::Checked) == self.option_definition.is_some()
    }

    pub fn matches_context(&self, context: Option<&CheckedNominalContext>) -> bool {
        if self.policy != ConversionPolicy::Checked {
            return self.option_definition.is_none();
        }
        let CanonicalType::Nominal { symbol, .. } = self.result_type() else {
            return false;
        };
        context
            .and_then(|context| context.declaration(&symbol))
            .is_some_and(|declaration| {
                self.option_definition.as_ref() == Some(declaration.subject())
            })
    }

    pub fn evaluate(
        &self,
        value: RuntimeValue,
        target: TargetPointerWidth,
    ) -> Result<RuntimeValue, ConversionError> {
        let (source, value) = source_value(value, target).ok_or(ConversionError::Invalid)?;
        if source != self.source
            || !conversion_is_valid(source, self.target, self.policy)
            || (self.policy == ConversionPolicy::Checked) != self.option_definition.is_some()
        {
            return Err(ConversionError::Invalid);
        }
        let result = convert_numeric(value, self.target, self.policy, u16::from(target.bits()))
            .ok_or(ConversionError::Invalid)?;
        if result == ConversionResult::Overflow {
            return Err(ConversionError::Overflow);
        }
        let value = match result {
            ConversionResult::Value(value) => Some(runtime_value(value, self.target, target)?),
            ConversionResult::None => None,
            ConversionResult::Overflow => unreachable!(),
        };
        if self.policy == ConversionPolicy::Checked {
            Ok(RuntimeValue::Variant {
                definition: self
                    .option_definition
                    .clone()
                    .ok_or(ConversionError::Invalid)?,
                variant_ordinal: if value.is_some() { 0 } else { 1 },
                payload: value.map(Box::new),
            })
        } else {
            value.ok_or(ConversionError::Invalid)
        }
    }
}

fn source_value(
    value: RuntimeValue,
    target: TargetPointerWidth,
) -> Option<(PrimitiveType, NumericValue)> {
    use IntegerWidth::*;
    Some(match value {
        RuntimeValue::Signed { width, value } if signed_fits(width, value) => {
            let source = match width {
                W8 => PrimitiveType::I8,
                W16 => PrimitiveType::I16,
                W32 => PrimitiveType::I32,
                W64 => PrimitiveType::I64,
                W128 => PrimitiveType::I128,
                _ => return None,
            };
            (source, NumericValue::Signed(value))
        }
        RuntimeValue::Unsigned { width, value } if unsigned_fits(width, value) => {
            let source = match width {
                W8 => PrimitiveType::U8,
                W16 => PrimitiveType::U16,
                W32 => PrimitiveType::U32,
                W64 => PrimitiveType::U64,
                W128 => PrimitiveType::U128,
                Pointer32 if target == TargetPointerWidth::W32 => PrimitiveType::Usize,
                Pointer64 if target == TargetPointerWidth::W64 => PrimitiveType::Usize,
                _ => return None,
            };
            (source, NumericValue::Unsigned(value))
        }
        RuntimeValue::Float32(bits) => (PrimitiveType::F32, NumericValue::F32(bits)),
        RuntimeValue::Float64(bits) => (PrimitiveType::F64, NumericValue::F64(bits)),
        RuntimeValue::Character(value) => (PrimitiveType::Char, NumericValue::Character(value)),
        _ => return None,
    })
}

pub fn runtime_value(
    value: NumericValue,
    ty: PrimitiveType,
    target: TargetPointerWidth,
) -> Result<RuntimeValue, ConversionError> {
    let width = match ty {
        PrimitiveType::I8 | PrimitiveType::U8 => Some(IntegerWidth::W8),
        PrimitiveType::I16 | PrimitiveType::U16 => Some(IntegerWidth::W16),
        PrimitiveType::I32 | PrimitiveType::U32 => Some(IntegerWidth::W32),
        PrimitiveType::I64 | PrimitiveType::U64 => Some(IntegerWidth::W64),
        PrimitiveType::I128 | PrimitiveType::U128 => Some(IntegerWidth::W128),
        PrimitiveType::Usize => Some(if target == TargetPointerWidth::W32 {
            IntegerWidth::Pointer32
        } else {
            IntegerWidth::Pointer64
        }),
        _ => None,
    };
    let value = match value {
        NumericValue::Signed(value) => RuntimeValue::Signed {
            width: width.ok_or(ConversionError::Invalid)?,
            value,
        },
        NumericValue::Unsigned(value) => RuntimeValue::Unsigned {
            width: width.ok_or(ConversionError::Invalid)?,
            value,
        },
        NumericValue::F32(bits) => RuntimeValue::Float32(bits),
        NumericValue::F64(bits) => RuntimeValue::Float64(bits),
        NumericValue::Character(value) => RuntimeValue::Character(value),
    };
    if source_value(value.clone(), target).is_some_and(|(actual, _)| actual == ty) {
        Ok(value)
    } else {
        Err(ConversionError::Invalid)
    }
}
