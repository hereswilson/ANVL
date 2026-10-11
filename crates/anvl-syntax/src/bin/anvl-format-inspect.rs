#![forbid(unsafe_code)]

use std::{env, process};

use anvl_syntax::{
    FormatLimits, LeafKind, LexLimits, NodeKind, ParseLimits, Parsed, SourceText, SyntaxElement,
    SyntaxNode, TreeLimits, format, lex, parse,
};

const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;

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
    let mut max_operations = None;
    let mut max_output_bytes = None;
    while let Some(argument) = arguments.next() {
        let value = arguments
            .next()
            .ok_or_else(|| format!("{argument} requires a value"))?;
        match argument.as_str() {
            "--hex" if input.is_none() => input = Some(decode_hex(&value)?),
            "--max-operations" if max_operations.is_none() => {
                max_operations = Some(parse_usize(&argument, &value)?)
            }
            "--max-output-bytes" if max_output_bytes.is_none() => {
                max_output_bytes = Some(parse_usize(&argument, &value)?)
            }
            _ => return Err(format!("unexpected or duplicate argument: {argument}")),
        }
    }
    let input = input.ok_or("missing --hex")?;
    let limits = FormatLimits::new(
        max_operations.ok_or("missing --max-operations")?,
        max_output_bytes.ok_or("missing --max-output-bytes")?,
    );
    let parsed = parse_bytes(&input)?;

    match format(&parsed, limits) {
        Ok(output) => {
            let reparsed = parse_bytes(output.as_bytes())?;
            let syntax_equivalent = syntax_signature(&parsed.root())
                == syntax_signature(&reparsed.root())
                && reparsed.is_build_accepted();
            let idempotent = format(&reparsed, limits).is_ok_and(|again| again == output);
            Ok(format!(
                "{{\"outcome\":\"formatted\",\"output_hex\":\"{}\",\"idempotent\":{idempotent},\"syntax_equivalent\":{syntax_equivalent}}}",
                encode_hex(output.as_bytes())
            ))
        }
        Err(error) => Ok(format!(
            "{{\"outcome\":\"{}\",\"output_hex\":null,\"idempotent\":null,\"syntax_equivalent\":null}}",
            error.as_str()
        )),
    }
}

fn parse_bytes(bytes: &[u8]) -> Result<Parsed, String> {
    let source = SourceText::new(bytes);
    let lexed =
        lex(&source, LexLimits::new(MAX_SOURCE_BYTES)).map_err(|error| error.to_string())?;
    parse(
        &source,
        &lexed,
        ParseLimits::new(
            2_000_000,
            500_000,
            2_048,
            TreeLimits::new(MAX_SOURCE_BYTES, 4_000_000, 4_096),
        ),
    )
    .map_err(|error| error.to_string())
}

fn syntax_signature(root: &SyntaxNode) -> Vec<String> {
    fn visit(node: &SyntaxNode, output: &mut Vec<String>) {
        let kind = match node.kind() {
            NodeKind::Syntax(kind) => kind.as_str(),
            NodeKind::Error => "error",
        };
        output.push(format!("node:{kind}"));
        for element in node.children_with_tokens() {
            match element {
                SyntaxElement::Node(child) => visit(&child, output),
                SyntaxElement::Token(token) => {
                    if let LeafKind::Token(kind) = token.leaf_kind() {
                        output.push(format!("token:{}:{}", kind.as_str(), token.text()));
                    }
                }
            }
        }
    }

    let mut output = Vec::new();
    visit(root, &mut output);
    output
}

fn parse_usize(argument: &str, value: &str) -> Result<usize, String> {
    value
        .parse()
        .map_err(|_| format!("{argument} requires a non-negative integer"))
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
