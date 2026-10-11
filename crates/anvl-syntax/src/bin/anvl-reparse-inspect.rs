#![forbid(unsafe_code)]

use std::{env, process};

use anvl_syntax::{
    ByteSpan, LeafKind, LexLimits, NodeKind, ParseLimits, Parsed, ReparseError, SourceText,
    SyntaxElement, SyntaxNode, TextEdit, TreeLimits, lex, parse, reparse,
};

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
    let mut old_input = None;
    let mut replacement = None;
    let mut values = [None; 8];
    while let Some(argument) = arguments.next() {
        let value = arguments
            .next()
            .ok_or_else(|| format!("{argument} requires a value"))?;
        match argument.as_str() {
            "--old-hex" if old_input.is_none() => old_input = Some(decode_hex(&value)?),
            "--replacement-hex" if replacement.is_none() => replacement = Some(decode_hex(&value)?),
            _ => {
                let slot = match argument.as_str() {
                    "--start" => 0,
                    "--end" => 1,
                    "--max-source-bytes" => 2,
                    "--max-operations" => 3,
                    "--max-nodes" => 4,
                    "--max-depth" => 5,
                    "--max-tree-elements" => 6,
                    "--max-tree-depth" => 7,
                    _ => return Err(format!("unexpected argument: {argument}")),
                };
                if values[slot].is_some() {
                    return Err(format!("duplicate argument: {argument}"));
                }
                values[slot] = Some(parse_usize(&argument, &value)?);
            }
        }
    }
    let [
        Some(start),
        Some(end),
        Some(max_source_bytes),
        Some(max_operations),
        Some(max_nodes),
        Some(max_depth),
        Some(max_tree_elements),
        Some(max_tree_depth),
    ] = values
    else {
        return Err("missing edit or parser limit".into());
    };
    let old_input = old_input.ok_or("missing --old-hex")?;
    let replacement = replacement.ok_or("missing --replacement-hex")?;
    let source = SourceText::new(old_input);
    let limits = ParseLimits::new(
        max_operations,
        max_nodes,
        max_depth,
        TreeLimits::new(max_source_bytes, max_tree_elements, max_tree_depth),
    );
    let lexed = match lex(&source, LexLimits::new(max_source_bytes)) {
        Ok(lexed) => lexed,
        Err(_) => return Ok(error_report(ReparseError::OldSourceRejected)),
    };
    let parsed = match parse(&source, &lexed, limits) {
        Ok(parsed) => parsed,
        Err(_) => return Ok(error_report(ReparseError::ParseError)),
    };
    let result = match reparse(
        &source,
        &parsed,
        TextEdit::new(ByteSpan { start, end }, replacement),
        LexLimits::new(max_source_bytes),
        limits,
    ) {
        Ok(result) => result,
        Err(error) => return Ok(error_report(error)),
    };

    let clean = clean_parse(result.source(), max_source_bytes, limits)?;
    let incremental = result.parsed();
    let clean_equivalent = incremental.diagnostics() == clean.diagnostics()
        && incremental.is_complete() == clean.is_complete()
        && incremental.recovered() == clean.recovered()
        && incremental.is_build_accepted() == clean.is_build_accepted()
        && incremental.root().text() == clean.root().text()
        && full_signature(&incremental.root()) == full_signature(&clean.root());
    Ok(format!(
        "{{\"outcome\":\"reparsed\",\"new_input_hex\":\"{}\",\"clean_equivalent\":{clean_equivalent},\"complete\":{},\"recovered\":{},\"build_accepted\":{},\"min_reused_nodes\":{},\"min_reused_bytes\":{}}}",
        encode_hex(result.source().bytes()),
        incremental.is_complete(),
        incremental.recovered(),
        incremental.is_build_accepted(),
        result.reused_nodes(),
        result.reused_bytes()
    ))
}

fn clean_parse(
    source: &SourceText,
    max_source_bytes: usize,
    limits: ParseLimits,
) -> Result<Parsed, String> {
    let lexed = lex(source, LexLimits::new(max_source_bytes)).map_err(|error| error.to_string())?;
    parse(source, &lexed, limits).map_err(|error| error.to_string())
}

fn full_signature(root: &SyntaxNode) -> Vec<String> {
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
                    let kind = match token.leaf_kind() {
                        LeafKind::Token(kind) => format!("token:{}", kind.as_str()),
                        LeafKind::Trivia(kind) => format!("trivia:{}", kind.as_str()),
                        LeafKind::Missing(kind) => format!("missing:{}", kind.as_str()),
                        LeafKind::Skipped(kind) => format!("skipped:{}", kind.as_str()),
                    };
                    output.push(format!("{kind}:{}", token.text()));
                }
            }
        }
    }

    let mut output = Vec::new();
    visit(root, &mut output);
    output
}

fn error_report(error: ReparseError) -> String {
    format!(
        "{{\"outcome\":\"{}\",\"new_input_hex\":null,\"clean_equivalent\":null,\"complete\":null,\"recovered\":null,\"build_accepted\":null,\"min_reused_nodes\":null,\"min_reused_bytes\":null}}",
        error.as_str()
    )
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
