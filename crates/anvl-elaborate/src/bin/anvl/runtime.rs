//! Host-facing conventions common to the compiler CLI and standalone tools.
use super::display;
use anvl_runtime::{IntegerWidth, MachineLimits, Outcome, RuntimeValue};
use anvl_type::PrimitiveType;
use std::{fs, io::Read, path::Path, process::ExitCode};

pub(super) fn limits() -> MachineLimits {
    MachineLimits::development()
}

pub(super) fn finish(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("anvl: {error}");
            ExitCode::FAILURE
        }
    }
}

pub(super) fn read_input(path: &Path) -> Result<String, String> {
    const MAX: u64 = 64 * 1024;
    let invalid = "input must be a regular file of at most 65536 bytes";
    let metadata = fs::metadata(path).map_err(|e| format!("cannot read input: {e}"))?;
    if !metadata.is_file() || metadata.len() > MAX {
        return Err(invalid.into());
    }
    let file = fs::File::open(path).map_err(|e| format!("cannot open input: {e}"))?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err(invalid.into());
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read input: {e}"))?;
    if bytes.len() as u64 > MAX {
        return Err(invalid.into());
    }
    String::from_utf8(bytes).map_err(|_| "input file must be valid UTF-8".into())
}

pub(super) fn render_outcome(
    observation: &anvl_runtime::SemanticObservation,
    names: &std::collections::BTreeMap<
        anvl_semantic::DigestDescriptor,
        anvl_elaborate::NominalDisplay,
    >,
    instances: &std::collections::BTreeMap<anvl_semantic::DigestDescriptor, Box<str>>,
    unwrap: bool,
) -> Result<String, String> {
    match observation.outcome() {
        Some(Outcome::Return(value)) if unwrap => display::unwrap_result(value, names),
        Some(Outcome::Return(value)) => display::display_value(value, names),
        Some(Outcome::Panic(info)) => {
            if let Some(name) = instances.get(info.definition()) {
                return Err(format!("program panicked: {:?} in {name}", info.payload()));
            }
            Err(format!("program panicked: {:?}", info.payload()))
        }
        Some(Outcome::ResourceAbort(reason)) => {
            Err(format!("program exhausted a resource: {reason:?}"))
        }
        None => Err("execution did not produce a complete outcome".into()),
    }
}

pub(super) fn parse_argument(
    value: &str,
    primitive: PrimitiveType,
) -> Result<RuntimeValue, &'static str> {
    if primitive == PrimitiveType::Text {
        return Ok(RuntimeValue::Text(value.into()));
    }
    if primitive == PrimitiveType::Bool {
        return value
            .parse::<bool>()
            .map(RuntimeValue::Bool)
            .map_err(|_| "argument admission failed: expected true or false");
    }
    let (signed, width) = match primitive {
        PrimitiveType::U8 => (false, IntegerWidth::W8),
        PrimitiveType::U16 => (false, IntegerWidth::W16),
        PrimitiveType::U32 => (false, IntegerWidth::W32),
        PrimitiveType::U64 => (false, IntegerWidth::W64),
        PrimitiveType::U128 => (false, IntegerWidth::W128),
        PrimitiveType::Usize => (false, IntegerWidth::Pointer64),
        PrimitiveType::I8 => (true, IntegerWidth::W8),
        PrimitiveType::I16 => (true, IntegerWidth::W16),
        PrimitiveType::I32 => (true, IntegerWidth::W32),
        PrimitiveType::I64 => (true, IntegerWidth::W64),
        PrimitiveType::I128 => (true, IntegerWidth::W128),
        PrimitiveType::F32 => {
            return Err(
                "argument admission failed: command-line input is unsupported for f32 parameters",
            );
        }
        PrimitiveType::F64 => {
            return Err(
                "argument admission failed: command-line input is unsupported for f64 parameters",
            );
        }
        _ => return Err("argument admission failed: expected a decimal integer, bool or text"),
    };
    let digits = if signed {
        value.strip_prefix('-').unwrap_or(value)
    } else {
        value
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("argument admission failed: expected a decimal integer");
    }
    // Parse the full mathematical value; typed admission below checks the selected width.
    if signed {
        value
            .parse::<i128>()
            .map(|value| RuntimeValue::Signed { width, value })
            .map_err(|_| "argument admission failed: signed integer out of range")
    } else {
        value
            .parse::<u128>()
            .map(|value| RuntimeValue::Unsigned { width, value })
            .map_err(|_| "argument admission failed: unsigned integer out of range")
    }
}

#[cfg(test)]
mod argument_tests {
    use super::*;

    #[test]
    fn decimal_arguments_preserve_all_128_bits_and_signed_minimum() {
        assert_eq!(
            parse_argument(
                "340282366920938463463374607431768211455",
                PrimitiveType::U128
            ),
            Ok(RuntimeValue::Unsigned {
                width: IntegerWidth::W128,
                value: u128::MAX
            })
        );
        assert_eq!(
            parse_argument(
                "-170141183460469231731687303715884105728",
                PrimitiveType::I128
            ),
            Ok(RuntimeValue::Signed {
                width: IntegerWidth::W128,
                value: i128::MIN
            })
        );
        for (text, ty) in [
            ("", PrimitiveType::U32),
            ("+1", PrimitiveType::U32),
            ("-1", PrimitiveType::U32),
            ("12x", PrimitiveType::I32),
            ("-", PrimitiveType::I32),
            ("1", PrimitiveType::Bool),
            (
                "340282366920938463463374607431768211456",
                PrimitiveType::U128,
            ),
            (
                "170141183460469231731687303715884105728",
                PrimitiveType::I128,
            ),
        ] {
            assert!(parse_argument(text, ty).is_err(), "{text} {ty:?}");
        }
    }
}
