//! Share the exact ANVL source and Rust comparison format between tests and native runs.
use anvl_syntax::{
    LexLimits, LexicalKind, NodeKind, NormalizedValue, ParseLimits, SourceText, SyntaxNode,
    TreeLimits, lex, parse,
};
use std::{fmt::Write, fs, path::Path};

pub fn program(mode: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/bootstrap");
    let read = |name| fs::read_to_string(root.join(name)).unwrap();
    let scanner = read("lexer.anvl");
    let fragments: &[&str] = match mode {
        "scan" => return scanner,
        "values" => &["nfc.anvl", "literals.anvl", "values.anvl"],
        "parse" => &["parser.anvl"],
        _ => panic!("expected scan, values or parse"),
    };
    let mut source = scanner.replacen("fn main(", "fn scanner_main(", 1);
    for part in fragments {
        source.push('\n');
        source.push_str(&read(part));
    }
    writeln!(
        source,
        "\nfn main(src: text) -> text !{{alloc, panic}} {{ {mode}(src) }}"
    )
    .unwrap();
    source
}

fn postorder(node: &SyntaxNode, out: &mut String) {
    for child in node.children() {
        postorder(&child, out);
    }
    let NodeKind::Syntax(kind) = node.kind() else {
        panic!("unexpected error node in accepted parse");
    };
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(kind.as_str());
}

// Native comparisons cover accepted source. Recovery and diagnostic order
// are checked independently in the integration tests.
pub fn reference(mode: &str, input: &str) -> Option<String> {
    let source = SourceText::new(input.as_bytes());
    let lexed = lex(&source, LexLimits::new(65536)).ok()?;
    let mut out = String::new();
    match mode {
        "parse" => {
            let limits = ParseLimits::new(
                2_000_000,
                500_000,
                256,
                TreeLimits::new(input.len(), 1_000_000, 512),
            );
            let parsed = parse(&source, &lexed, limits).unwrap();
            // Typed holes have a syntax node even though the compiler
            // refuses to build a program that still contains one.
            if !parsed.is_complete() || !parsed.is_lexically_accepted() || parsed.recovered() {
                return None;
            }
            postorder(&parsed.root(), &mut out);
        }
        "values" => {
            for item in lexed.items() {
                let start = item.span.start;
                let Some(value) = &item.value else { continue };
                let payload = match value {
                    NormalizedValue::Identifier(name) if input[start..item.span.end].is_ascii() => {
                        assert_eq!(&input[start..item.span.end], &**name);
                        write!(out, "{start} {};", name.len()).unwrap();
                        continue;
                    }
                    NormalizedValue::Text(s)
                        if !s.is_empty() && input[start + 1..item.span.end - 1] == **s =>
                    {
                        write!(out, "{start} {};", s.len()).unwrap();
                        continue;
                    }
                    NormalizedValue::Identifier(s) | NormalizedValue::Text(s) => s.to_string(),
                    NormalizedValue::Character(c) => c.to_string(),
                    NormalizedValue::Integer {
                        radix,
                        digits,
                        suffix,
                    } => format!("{radix} {digits} {}", suffix.map_or("-", |s| s.as_str())),
                    NormalizedValue::Float { spelling, suffix } => {
                        format!("{spelling} {}", suffix.map_or("-", |s| s.as_str()))
                    }
                };
                write!(out, "{start} {}:{payload}", payload.len()).unwrap();
            }
        }
        "scan" => {
            if !lexed.diagnostics().is_empty() {
                return None;
            }
            for item in lexed.items() {
                let (kind, name) = match item.kind {
                    LexicalKind::Token(t) => ("token", t.as_str()),
                    LexicalKind::Trivia(t) => ("trivia", t.as_str()),
                };
                if !out.is_empty() {
                    out.push('\n');
                }
                write!(out, "{kind} {name} {}", item.span.end - item.span.start).unwrap();
            }
        }
        _ => panic!("expected scan, values or parse"),
    }
    Some(out)
}
