#![forbid(unsafe_code)]

use std::{env, process};

use anvl_syntax::SourceText;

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
    let mut offsets = Vec::new();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--hex" if input.is_none() => {
                input = Some(decode_hex(
                    &arguments.next().ok_or("--hex requires a value")?,
                )?);
            }
            "--position" => offsets.push(
                arguments
                    .next()
                    .ok_or("--position requires a value")?
                    .parse::<usize>()
                    .map_err(|_| "--position requires a non-negative integer")?,
            ),
            _ => return Err(format!("unexpected argument: {argument}")),
        }
    }

    let source = SourceText::new(input.ok_or("missing --hex")?);
    let diagnostics = source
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
    let positions = offsets
        .into_iter()
        .map(|offset| match source.position(offset) {
            Ok(position) => {
                let human = position.human();
                format!(
                    "{{\"offset\":{offset},\"line\":{},\"column\":{},\"human_line\":{},\"human_column\":{}}}",
                    position.line, position.column, human.line, human.column
                )
            }
            Err(error) => format!(
                "{{\"offset\":{offset},\"error\":\"{}\"}}",
                error.as_str()
            ),
        })
        .collect::<Vec<_>>()
        .join(",");

    Ok(format!(
        "{{\"accepted\":{},\"bytes_hex\":\"{}\",\"diagnostics\":[{diagnostics}],\"positions\":[{positions}]}}",
        source.is_accepted(),
        encode_hex(source.bytes())
    ))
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
