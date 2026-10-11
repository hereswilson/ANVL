#![forbid(unsafe_code)]

use std::{env, process};

use anvl_syntax::{LexLimits, LexicalKind, NormalizedValue, SourceText, lex};

fn main() {
    match inspect(env::args().skip(1)) {
        Ok(output) => println!("{output}"),
        Err(error) => {
            eprintln!("{error}");
            process::exit(2);
        }
    }
}

fn inspect(arguments: impl Iterator<Item = String>) -> Result<String, String> {
    let mut arguments = arguments;
    let mut input = None;
    let mut max_source_bytes = None;
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--hex" if input.is_none() => {
                input = Some(decode_hex(
                    &arguments.next().ok_or("--hex requires a value")?,
                )?);
            }
            "--max-source-bytes" if max_source_bytes.is_none() => {
                max_source_bytes = Some(
                    arguments
                        .next()
                        .ok_or("--max-source-bytes requires a value")?
                        .parse::<usize>()
                        .map_err(|_| "--max-source-bytes requires a non-negative integer")?,
                );
            }
            _ => return Err(format!("unexpected argument: {argument}")),
        }
    }

    let source = SourceText::new(input.ok_or("missing --hex")?);
    let lexed = lex(
        &source,
        LexLimits::new(max_source_bytes.ok_or("missing --max-source-bytes")?),
    )
    .map_err(|error| error.to_string())?;
    let diagnostics = lexed
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            format!(
                "{{\"code\":\"{}\",\"severity\":\"{}\",\"start\":{},\"end\":{}}}",
                diagnostic.code,
                diagnostic.severity.as_str(),
                diagnostic.span.start,
                diagnostic.span.end
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let items = lexed
        .items()
        .iter()
        .map(|item| {
            let (kind, name) = match item.kind {
                LexicalKind::Token(kind) => ("token", kind.as_str()),
                LexicalKind::Trivia(kind) => ("trivia", kind.as_str()),
            };
            let normalized = item
                .value
                .as_ref()
                .map(normalized_value)
                .map_or_else(|| "null".to_owned(), |value| json_string(&value));
            format!(
                "{{\"kind\":\"{kind}\",\"name\":\"{name}\",\"start\":{},\"end\":{},\"normalized\":{normalized}}}",
                item.span.start, item.span.end
            )
        })
        .collect::<Vec<_>>()
        .join(",");

    Ok(format!(
        "{{\"complete\":{},\"bytes_hex\":\"{}\",\"diagnostics\":[{diagnostics}],\"items\":[{items}]}}",
        lexed.is_complete(),
        encode_hex(source.bytes())
    ))
}

fn normalized_value(value: &NormalizedValue) -> String {
    match value {
        NormalizedValue::Identifier(value) => format!("identifier:{value}"),
        NormalizedValue::Integer {
            radix,
            digits,
            suffix,
        } => format!(
            "integer:{radix}:{digits}:{}",
            suffix.map_or("-", |suffix| suffix.as_str())
        ),
        NormalizedValue::Float { spelling, suffix } => format!(
            "float:{spelling}:{}",
            suffix.map_or("-", |suffix| suffix.as_str())
        ),
        NormalizedValue::Character(value) => format!("character:U+{:04X}", *value as u32),
        NormalizedValue::Text(value) => format!("text-utf8:{}", encode_hex(value.as_bytes())),
    }
}

fn json_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

fn decode_hex(value: &str) -> Result<Vec<u8>, String> {
    if !value.len().is_multiple_of(2) {
        return Err("hex input must contain complete bytes".into());
    }
    value
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let digit = |byte: u8| match byte {
                b'0'..=b'9' => Ok(byte - b'0'),
                b'a'..=b'f' => Ok(byte - b'a' + 10),
                _ => Err("hex input must use lowercase hexadecimal".to_owned()),
            };
            Ok((digit(pair[0])? << 4) | digit(pair[1])?)
        })
        .collect()
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}
