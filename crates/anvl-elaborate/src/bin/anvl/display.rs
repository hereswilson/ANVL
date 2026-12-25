use std::{collections::BTreeMap, fmt::Write};

use anvl_elaborate::{DisplayPayload, DisplayShape, NominalDisplay};
use anvl_runtime::RuntimeValue;
use anvl_semantic::DigestDescriptor;

// Owner-approved provisional presentation; it is not a language specification.
pub(super) fn display_value(
    value: &RuntimeValue,
    names: &BTreeMap<DigestDescriptor, NominalDisplay>,
) -> Result<String, String> {
    let mut output = String::new();
    render(value, names, false, &mut output)?;
    Ok(output)
}

/// The opt-in shell convention uses the checked variant, never rendered text.
pub(super) fn unwrap_result(
    value: &RuntimeValue,
    names: &BTreeMap<DigestDescriptor, NominalDisplay>,
) -> Result<String, String> {
    let invalid = "--unwrap requires a Result return value";
    let RuntimeValue::Variant {
        definition,
        variant_ordinal,
        payload: Some(payload),
    } = value
    else {
        return Err(invalid.into());
    };
    let info = names.get(definition).ok_or(invalid)?;
    let DisplayShape::Enum(variants) = &info.shape else {
        return Err(invalid.into());
    };
    let variant = variants.get(*variant_ordinal as usize).ok_or(invalid)?;
    match (info.name.as_ref(), variant.name.as_ref()) {
        ("Result", "Ok") => display_value(payload, names),
        ("Result", "Err") => Err(display_value(payload, names)?),
        _ => Err(invalid.into()),
    }
}

pub(super) fn render(
    value: &RuntimeValue,
    names: &BTreeMap<DigestDescriptor, NominalDisplay>,
    nested: bool,
    output: &mut String,
) -> Result<(), String> {
    match value {
        RuntimeValue::Function { .. } => {
            return Err("function result display is not yet supported".into());
        }
        RuntimeValue::Unit => output.push_str("()"),
        RuntimeValue::Bool(value) => write!(output, "{value}").unwrap(),
        RuntimeValue::Signed { value, .. } => write!(output, "{value}").unwrap(),
        RuntimeValue::Unsigned { value, .. } => write!(output, "{value}").unwrap(),
        RuntimeValue::Character(value) if nested => quoted(&value.to_string(), '\'', output),
        RuntimeValue::Character(value) => output.push(*value),
        RuntimeValue::Text(value) if nested => quoted(value, '"', output),
        RuntimeValue::Text(value) => output.push_str(value),
        RuntimeValue::Float32(bits) => {
            let value = f32::from_bits(*bits);
            output.push_str(&float(
                value.is_finite(),
                value.to_string(),
                format!("{value:e}"),
            )?);
        }
        RuntimeValue::Float64(bits) => {
            let value = f64::from_bits(*bits);
            output.push_str(&float(
                value.is_finite(),
                value.to_string(),
                format!("{value:e}"),
            )?);
        }
        RuntimeValue::Array(values) => sequence(values, '[', ']', false, names, output)?,
        RuntimeValue::Tuple(values) => sequence(values, '(', ')', true, names, output)?,
        RuntimeValue::LogicalBox { value, .. } => render(value, names, nested, output)?,
        RuntimeValue::Record { definition, fields } => {
            let info = names
                .get(definition)
                .ok_or("record result has no source display name")?;
            let DisplayShape::Record(field_names) = &info.shape else {
                return Err("record result has incompatible display metadata".into());
            };
            output.push_str(&info.name);
            fields_render(field_names, fields, names, output)?;
        }
        RuntimeValue::Variant {
            definition,
            variant_ordinal,
            payload,
        } => {
            let info = names
                .get(definition)
                .ok_or("enum result has no source display name")?;
            let DisplayShape::Enum(variants) = &info.shape else {
                return Err("enum result has incompatible display metadata".into());
            };
            let variant = variants
                .get(*variant_ordinal as usize)
                .ok_or("enum result has an invalid variant ordinal")?;
            write!(output, "{}::{}", info.name, variant.name).unwrap();
            match (&variant.payload, payload.as_deref()) {
                (DisplayPayload::Unit, None) => {}
                (DisplayPayload::Tuple(1), Some(value)) => {
                    output.push('(');
                    render(value, names, true, output)?;
                    output.push(')');
                }
                (DisplayPayload::Tuple(count), Some(RuntimeValue::Tuple(values)))
                    if *count == values.len() =>
                {
                    sequence(values, '(', ')', false, names, output)?
                }
                (
                    DisplayPayload::Record(field_names),
                    Some(RuntimeValue::Record { fields, .. }),
                ) => fields_render(field_names, fields, names, output)?,
                _ => return Err("enum result has incompatible payload metadata".into()),
            }
        }
    }
    Ok(())
}

fn sequence(
    values: &[RuntimeValue],
    open: char,
    close: char,
    singleton_comma: bool,
    names: &BTreeMap<DigestDescriptor, NominalDisplay>,
    output: &mut String,
) -> Result<(), String> {
    output.push(open);
    for (index, value) in values.iter().enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        render(value, names, true, output)?;
    }
    if singleton_comma && values.len() == 1 {
        output.push(',');
    }
    output.push(close);
    Ok(())
}

fn fields_render(
    field_names: &[Box<str>],
    values: &[RuntimeValue],
    names: &BTreeMap<DigestDescriptor, NominalDisplay>,
    output: &mut String,
) -> Result<(), String> {
    if field_names.len() != values.len() {
        return Err("record result has incompatible field metadata".into());
    }
    if values.is_empty() {
        output.push_str(" {}");
        return Ok(());
    }
    output.push_str(" { ");
    for (index, (name, value)) in field_names.iter().zip(values).enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        write!(output, "{name}: ").unwrap();
        render(value, names, true, output)?;
    }
    output.push_str(" }");
    Ok(())
}

fn quoted(value: &str, quote: char, output: &mut String) {
    output.push(quote);
    for character in value.chars() {
        match character {
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\0' => output.push_str("\\0"),
            character if character == quote => {
                output.push('\\');
                output.push(character);
            }
            character
                if character.is_control()
                    || matches!(character, '\u{2028}' | '\u{2029}' | '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') =>
            {
                write!(output, "\\u{{{:x}}}", u32::from(character)).unwrap()
            }
            character => output.push(character),
        }
    }
    output.push(quote);
}

fn float(finite: bool, mut decimal: String, scientific: String) -> Result<String, String> {
    if !finite {
        return Ok(decimal);
    }
    if !decimal.contains(['.', 'e', 'E']) {
        decimal.push_str(".0");
    }
    Ok(if scientific.len() < decimal.len() {
        scientific
    } else {
        decimal
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anvl_elaborate::VariantDisplay;
    use anvl_runtime::IntegerWidth;

    fn subject(character: char) -> DigestDescriptor {
        DigestDescriptor::parse(
            "anvl-digest/1",
            "definition-v2",
            "sha256",
            &character.to_string().repeat(64),
        )
        .unwrap()
    }
    fn unsigned(value: u128) -> RuntimeValue {
        RuntimeValue::Unsigned {
            width: IntegerWidth::W32,
            value,
        }
    }

    #[test]
    fn provisional_literals_cover_escaping_nesting_boxes_and_full_arrays() {
        let definition = subject('a');
        let names = BTreeMap::from([(
            definition.clone(),
            NominalDisplay {
                name: "Message".into(),
                shape: DisplayShape::Record(vec!["text".into(), "mark".into()].into()),
            },
        )]);
        let record = RuntimeValue::Record {
            definition,
            fields: vec![
                RuntimeValue::Text("a\"b\nc\\\0\r\t\u{7f}".into()),
                RuntimeValue::Character('\''),
            ]
            .into(),
        };
        assert_eq!(
            display_value(&record, &names).unwrap(),
            "Message { text: \"a\\\"b\\nc\\\\\\0\\r\\t\\u{7f}\", mark: '\\'' }"
        );
        assert_eq!(
            display_value(&RuntimeValue::Text("a\"b\nc".into()), &names).unwrap(),
            "a\"b\nc"
        );
        assert_eq!(
            display_value(&RuntimeValue::Character('a'), &names).unwrap(),
            "a"
        );
        assert_eq!(
            display_value(
                &RuntimeValue::Tuple(vec![unsigned(1), unsigned(2)].into()),
                &names
            )
            .unwrap(),
            "(1, 2)"
        );
        assert_eq!(
            display_value(&RuntimeValue::Tuple(vec![unsigned(1)].into()), &names).unwrap(),
            "(1,)"
        );
        assert_eq!(display_value(&RuntimeValue::Unit, &names).unwrap(), "()");
        assert_eq!(
            display_value(&RuntimeValue::Array(Box::new([])), &names).unwrap(),
            "[]"
        );
        let boxed = RuntimeValue::LogicalBox {
            allocation_ordinal: 42,
            value: anvl_runtime::Boxed::new(RuntimeValue::Array(
                vec![
                    unsigned(1),
                    RuntimeValue::Signed {
                        width: IntegerWidth::W32,
                        value: -3,
                    },
                ]
                .into(),
            )),
        };
        assert_eq!(display_value(&boxed, &names).unwrap(), "[1, -3]");
        let mut values = vec![unsigned(7); 1000];
        values[999] = unsigned(9);
        assert_eq!(
            display_value(&RuntimeValue::Array(values.into()), &names).unwrap(),
            format!("[{}9]", "7, ".repeat(999))
        );
    }

    #[test]
    fn compiled_prelude_variants_have_qualified_display_names() {
        for target in [
            anvl_runtime::TargetPointerWidth::W32,
            anvl_runtime::TargetPointerWidth::W64,
        ] {
            let compiled = anvl_elaborate::compile_source(
                b"module main; struct Witness { option:Option<u32>, result:Result<u32,bool>, } fn main()->u8 !{} { 0_u8 }",
                target,
            )
            .unwrap();
            let context = compiled.semantic.nominal_context().unwrap();
            for (name, ordinal, payload, expected) in [
                ("Option", 0, Some(unsigned(3)), "Option::Some(3)"),
                ("Option", 1, None, "Option::None"),
                (
                    "Result",
                    1,
                    Some(RuntimeValue::Bool(false)),
                    "Result::Err(false)",
                ),
            ] {
                let value = RuntimeValue::Variant {
                    definition: context.builtin_subject(name).unwrap().clone(),
                    variant_ordinal: ordinal,
                    payload: payload.map(Box::new),
                };
                assert_eq!(
                    display_value(&value, &compiled.display_names).unwrap(),
                    expected
                );
            }
        }
    }

    #[test]
    fn provisional_variants_use_qualified_names_and_payload_shape() {
        let definition = subject('b');
        let names = BTreeMap::from([(
            definition.clone(),
            NominalDisplay {
                name: "Option".into(),
                shape: DisplayShape::Enum(
                    vec![
                        VariantDisplay {
                            name: "Some".into(),
                            payload: DisplayPayload::Tuple(1),
                        },
                        VariantDisplay {
                            name: "None".into(),
                            payload: DisplayPayload::Unit,
                        },
                    ]
                    .into(),
                ),
            },
        )]);
        let some = |value| RuntimeValue::Variant {
            definition: definition.clone(),
            variant_ordinal: 0,
            payload: Some(Box::new(value)),
        };
        assert_eq!(
            display_value(&some(unsigned(3)), &names).unwrap(),
            "Option::Some(3)"
        );
        assert_eq!(
            display_value(
                &some(RuntimeValue::Tuple(vec![unsigned(1), unsigned(2)].into())),
                &names
            )
            .unwrap(),
            "Option::Some((1, 2))"
        );
        assert_eq!(
            display_value(
                &RuntimeValue::Variant {
                    definition,
                    variant_ordinal: 1,
                    payload: None
                },
                &names
            )
            .unwrap(),
            "Option::None"
        );
    }

    #[test]
    fn nonfinite_floats_use_approved_spellings() {
        for value in [
            RuntimeValue::Float32(0x7fc0_0000),
            RuntimeValue::Float64(0x7ff8_0000_0000_0000),
        ] {
            assert_eq!(display_value(&value, &BTreeMap::new()).unwrap(), "NaN");
        }
        for (value, expected) in [
            (RuntimeValue::Float32(0x7f80_0000), "inf"),
            (RuntimeValue::Float32(0xff80_0000), "-inf"),
            (RuntimeValue::Float64(0x7ff0_0000_0000_0000), "inf"),
            (RuntimeValue::Float64(0xfff0_0000_0000_0000), "-inf"),
        ] {
            assert_eq!(display_value(&value, &BTreeMap::new()).unwrap(), expected);
        }
    }

    #[test]
    fn provisional_floats_are_short_and_round_trip_with_fraction_or_exponent() {
        let names = BTreeMap::new();
        for (bits, expected) in [(0x40400000, "3.0"), (0x80000000, "-0.0"), (1, "1e-45")] {
            let rendered = display_value(&RuntimeValue::Float32(bits), &names).unwrap();
            assert_eq!(rendered, expected);
            assert_eq!(rendered.parse::<f32>().unwrap().to_bits(), bits);
        }
        for (bits, expected) in [
            (0x4008000000000000, "3.0"),
            (0xbff8000000000000, "-1.5"),
            (1, "5e-324"),
        ] {
            let rendered = display_value(&RuntimeValue::Float64(bits), &names).unwrap();
            assert_eq!(rendered, expected);
            assert_eq!(rendered.parse::<f64>().unwrap().to_bits(), bits);
        }
    }
}
