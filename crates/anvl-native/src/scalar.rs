//! Compiler-private scalar transport, not a public FFI or execution permit.

use anvl_runtime::{IntegerWidth, ParameterMode, RuntimeValue};
use anvl_ssa::{Ownership, SsaType};
use anvl_type::{CanonicalType, PrimitiveType};

use crate::NativeInput;

pub const ABI_VERSION: &str = "anvl-private-native-scalar/1";
pub const DATA_LAYOUT: &str =
    "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScalarKind {
    Unit,
    Bool,
    Unsigned(IntegerWidth),
}

impl ScalarKind {
    pub(crate) fn from_type(ty: &SsaType) -> Result<Self, ScalarError> {
        use PrimitiveType::*;
        Ok(match ty {
            SsaType::Language(CanonicalType::Primitive(primitive)) => match primitive {
                Unit => Self::Unit,
                Bool => Self::Bool,
                U8 => Self::Unsigned(IntegerWidth::W8),
                U16 => Self::Unsigned(IntegerWidth::W16),
                U32 => Self::Unsigned(IntegerWidth::W32),
                U64 => Self::Unsigned(IntegerWidth::W64),
                Usize => Self::Unsigned(IntegerWidth::Pointer64),
                _ => return Err(ScalarError::UnsupportedSignature),
            },
            _ => return Err(ScalarError::UnsupportedSignature),
        })
    }

    fn encode(self, value: &RuntimeValue) -> Result<u64, ScalarError> {
        match (self, value) {
            (Self::Unit, RuntimeValue::Unit) => Ok(0),
            (Self::Bool, RuntimeValue::Bool(value)) => Ok(u64::from(*value)),
            (Self::Unsigned(expected), RuntimeValue::Unsigned { width, value })
                if *width == expected =>
            {
                let word = u64::try_from(*value).map_err(|_| ScalarError::NoncanonicalWord)?;
                if word > maximum(expected)? {
                    return Err(ScalarError::NoncanonicalWord);
                }
                Ok(word)
            }
            _ => Err(ScalarError::TypeMismatch),
        }
    }

    fn decode(self, word: u64) -> Result<RuntimeValue, ScalarError> {
        match self {
            Self::Unit if word == 0 => Ok(RuntimeValue::Unit),
            Self::Bool if word <= 1 => Ok(RuntimeValue::Bool(word == 1)),
            Self::Unsigned(width) if word <= maximum(width)? => Ok(RuntimeValue::Unsigned {
                width,
                value: word.into(),
            }),
            _ => Err(ScalarError::NoncanonicalWord),
        }
    }
}

pub(crate) fn maximum(width: IntegerWidth) -> Result<u64, ScalarError> {
    Ok(match width {
        IntegerWidth::W8 => 255,
        IntegerWidth::W16 => 65535,
        IntegerWidth::W32 => 4294967295,
        IntegerWidth::W64 | IntegerWidth::Pointer64 => u64::MAX,
        _ => return Err(ScalarError::UnsupportedSignature),
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScalarError {
    UnsupportedSignature,
    ArgumentCount,
    TypeMismatch,
    NoncanonicalWord,
    InvalidResult,
}

#[cfg(test)]
mod tests {
    use super::*;
    use anvl_ssa::SsaType;
    use anvl_type::{CanonicalType, PrimitiveType};

    #[test]
    fn u16_transport_bounds_are_literal_not_source_support_evidence() {
        // Current source elaboration does not support u16 signatures. This is
        // a codec/type-mapping check only, not ANVL source/native execution.
        let kind = ScalarKind::from_type(&SsaType::Language(CanonicalType::Primitive(
            PrimitiveType::U16,
        )))
        .unwrap();
        assert_eq!(kind, ScalarKind::Unsigned(IntegerWidth::W16));
        assert_eq!(
            kind.encode(&RuntimeValue::Unsigned {
                width: IntegerWidth::W16,
                value: 65535
            }),
            Ok(65535)
        );
        assert_eq!(
            kind.decode(65535),
            Ok(RuntimeValue::Unsigned {
                width: IntegerWidth::W16,
                value: 65535
            })
        );
        assert_eq!(
            kind.encode(&RuntimeValue::Unsigned {
                width: IntegerWidth::W16,
                value: 65536
            }),
            Err(ScalarError::NoncanonicalWord)
        );
        assert_eq!(kind.decode(65536), Err(ScalarError::NoncanonicalWord));
    }

    #[test]
    fn unsupported_primitive_and_internal_types_are_rejected() {
        for primitive in [
            PrimitiveType::I8,
            PrimitiveType::I16,
            PrimitiveType::I32,
            PrimitiveType::I64,
            PrimitiveType::I128,
            PrimitiveType::U128,
            PrimitiveType::F32,
            PrimitiveType::F64,
            PrimitiveType::Char,
            PrimitiveType::Text,
            PrimitiveType::Never,
        ] {
            assert_eq!(
                ScalarKind::from_type(&SsaType::Language(CanonicalType::Primitive(primitive))),
                Err(ScalarError::UnsupportedSignature)
            );
        }
        assert_eq!(
            ScalarKind::from_type(&SsaType::PanicInfo),
            Err(ScalarError::UnsupportedSignature)
        );
        assert_eq!(
            ScalarKind::from_type(&SsaType::AccessToken),
            Err(ScalarError::UnsupportedSignature)
        );
    }
}

#[derive(Debug, PartialEq)]
pub enum ScalarObservation {
    Return(RuntimeValue),
    /// Transport index only; resolving full PanicInfo requires artifact binding.
    PanicIndex(u64),
    InvalidInvocation,
}

#[derive(Debug)]
pub struct ScalarContract<'a> {
    input: &'a NativeInput,
    parameters: Box<[ScalarKind]>,
    result: ScalarKind,
}

impl<'a> ScalarContract<'a> {
    pub fn admit(input: &'a NativeInput) -> Result<Self, ScalarError> {
        let function = input
            .program()
            .functions()
            .iter()
            .find(|function| function.function().subject() == input.program().entry())
            .ok_or(ScalarError::UnsupportedSignature)?;
        let signature = function.function().signature();
        if signature.parameters().len() > 3
            || signature.parameter_modes().len() != signature.parameters().len()
            || signature.parameter_ownerships().len() != signature.parameters().len()
            || signature
                .parameter_modes()
                .iter()
                .any(|mode| *mode != ParameterMode::Read)
            || signature
                .parameter_ownerships()
                .iter()
                .any(|ownership| *ownership != Ownership::Copy)
        {
            return Err(ScalarError::UnsupportedSignature);
        }
        let parameters = signature
            .parameters()
            .iter()
            .map(ScalarKind::from_type)
            .collect::<Result<Box<[_]>, _>>()?;
        let result = ScalarKind::from_type(signature.result())?;
        Ok(Self {
            input,
            parameters,
            result,
        })
    }

    pub fn input(&self) -> &NativeInput {
        self.input
    }

    pub fn parameters(&self) -> &[ScalarKind] {
        &self.parameters
    }

    pub const fn result(&self) -> ScalarKind {
        self.result
    }

    pub fn encode_arguments(&self, arguments: &[RuntimeValue]) -> Result<[u64; 3], ScalarError> {
        if arguments.len() != self.parameters.len() {
            return Err(ScalarError::ArgumentCount);
        }
        let mut words = [0; 3];
        for (index, (kind, value)) in self.parameters.iter().zip(arguments).enumerate() {
            words[index] = kind.encode(value)?;
        }
        Ok(words)
    }

    pub fn decode_arguments(&self, words: [u64; 3]) -> Result<Vec<RuntimeValue>, ScalarError> {
        if words[self.parameters.len()..].iter().any(|word| *word != 0) {
            return Err(ScalarError::NoncanonicalWord);
        }
        self.parameters
            .iter()
            .zip(words)
            .map(|(kind, word)| kind.decode(word))
            .collect()
    }

    /// Parse transport only. `panic_slots` is a bound, not source/artifact proof;
    /// the emitter-owned artifact must bind and resolve PanicIndex separately.
    pub fn decode_output(
        &self,
        words: [u64; 3],
        panic_slots: u64,
    ) -> Result<ScalarObservation, ScalarError> {
        if words[2] != 0 {
            return Err(ScalarError::InvalidResult);
        }
        match words[0] {
            0 => self.result.decode(words[1]).map(ScalarObservation::Return),
            1 if words[1] < panic_slots => Ok(ScalarObservation::PanicIndex(words[1])),
            2 if words[1] == 0 => Ok(ScalarObservation::InvalidInvocation),
            _ => Err(ScalarError::InvalidResult),
        }
    }
}
