#![forbid(unsafe_code)]

use std::{env, process};

use anvl_spec::{SyntaxKind, TokenKind};
use anvl_syntax::{
    LeafKind, LexLimits, NodeKind, ParseLimits, SourceText, SyntaxElement, SyntaxNode, TreeLimits,
    lex, parse,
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
    let mut input = None;
    let mut values = [None; 6];
    while let Some(argument) = arguments.next() {
        let slot = match argument.as_str() {
            "--hex" if input.is_none() => {
                input = Some(decode_hex(
                    &arguments.next().ok_or("--hex requires a value")?,
                )?);
                continue;
            }
            "--max-source-bytes" => 0,
            "--max-operations" => 1,
            "--max-nodes" => 2,
            "--max-depth" => 3,
            "--max-tree-elements" => 4,
            "--max-tree-depth" => 5,
            _ => return Err(format!("unexpected argument: {argument}")),
        };
        if values[slot].is_some() {
            return Err(format!("duplicate argument: {argument}"));
        }
        values[slot] = Some(
            arguments
                .next()
                .ok_or_else(|| format!("{argument} requires a value"))?
                .parse::<usize>()
                .map_err(|_| format!("{argument} requires a non-negative integer"))?,
        );
    }
    let [
        Some(max_source_bytes),
        Some(max_operations),
        Some(max_nodes),
        Some(max_depth),
        Some(max_tree_elements),
        Some(max_tree_depth),
    ] = values
    else {
        return Err("missing parser limit".into());
    };
    let bytes = input.ok_or("missing --hex")?;
    let source = SourceText::new(bytes);
    let lexed =
        lex(&source, LexLimits::new(max_source_bytes)).map_err(|error| error.to_string())?;
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            max_operations,
            max_nodes,
            max_depth,
            TreeLimits::new(max_source_bytes, max_tree_elements, max_tree_depth),
        ),
    )
    .map_err(|error| error.to_string())?;
    let root = parsed.root();
    let mut report = Report::default();
    visit(&root, &mut report);
    let diagnostics = parsed
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            format!(
                "{{\"code\":\"{}\",\"start\":{},\"end\":{},\"expected\":{},\"found\":{}}}",
                diagnostic.code,
                diagnostic.span.start,
                diagnostic.span.end,
                optional_kind(diagnostic.expected),
                optional_kind(diagnostic.found)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        "{{\"bytes_hex\":\"{}\",\"root_text_hex\":\"{}\",\"complete\":{},\"recovered\":{},\"build_accepted\":{},\"diagnostics\":[{diagnostics}],\"nodes\":[{}],\"leaves\":[{}],\"operators\":[{}]}}",
        encode_hex(source.bytes()),
        encode_hex(root.text().as_bytes()),
        parsed.is_complete(),
        parsed.recovered(),
        parsed.is_build_accepted(),
        report.nodes.join(","),
        report.leaves.join(","),
        report.operators.join(",")
    ))
}

#[derive(Default)]
struct Report {
    nodes: Vec<String>,
    leaves: Vec<String>,
    operators: Vec<String>,
}

fn visit(node: &SyntaxNode, report: &mut Report) {
    let node_name = match node.kind() {
        NodeKind::Syntax(kind) => kind.as_str(),
        NodeKind::Error => "error",
    };
    report.nodes.push(json_string(node_name));
    for element in node.children_with_tokens() {
        match element {
            SyntaxElement::Node(child) => visit(&child, report),
            SyntaxElement::Token(token) => {
                let (kind, name) = match token.leaf_kind() {
                    LeafKind::Token(kind) => ("token", kind.as_str()),
                    LeafKind::Trivia(kind) => ("trivia", kind.as_str()),
                    LeafKind::Missing(kind) => ("missing", kind.as_str()),
                    LeafKind::Skipped(kind) => ("skipped", kind.as_str()),
                };
                report.leaves.push(format!(
                    "{{\"kind\":\"{kind}\",\"name\":\"{name}\",\"text_hex\":\"{}\"}}",
                    encode_hex(token.text().as_bytes())
                ));
                if let (LeafKind::Token(token_kind), NodeKind::Syntax(parent)) =
                    (token.leaf_kind(), token.parent().kind())
                    && is_operator_parent(parent)
                    && is_operator(token_kind)
                {
                    report.operators.push(format!(
                        "{{\"name\":\"{}\",\"parent\":\"{}\"}}",
                        token_kind.as_str(),
                        parent.as_str()
                    ));
                }
            }
        }
    }
}

fn is_operator_parent(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::LogicalOr
            | SyntaxKind::LogicalAnd
            | SyntaxKind::Equality
            | SyntaxKind::Comparison
            | SyntaxKind::BitOr
            | SyntaxKind::BitXor
            | SyntaxKind::BitAnd
            | SyntaxKind::Shift
            | SyntaxKind::Additive
            | SyntaxKind::Multiplicative
            | SyntaxKind::Unary
    )
}

fn is_operator(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::LogicalOr
            | TokenKind::LogicalAnd
            | TokenKind::EqualEqual
            | TokenKind::BangEqual
            | TokenKind::Less
            | TokenKind::LessEqual
            | TokenKind::Greater
            | TokenKind::GreaterEqual
            | TokenKind::Pipe
            | TokenKind::Caret
            | TokenKind::Ampersand
            | TokenKind::ShiftLeft
            | TokenKind::ShiftRight
            | TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash
            | TokenKind::Percent
            | TokenKind::Bang
            | TokenKind::Tilde
            | TokenKind::KwTake
    )
}

fn optional_kind(kind: Option<TokenKind>) -> String {
    kind.map_or_else(|| "null".to_owned(), |kind| json_string(kind.as_str()))
}

fn json_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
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
