//! Share the exact ANVL source and Rust comparison format between tests and native runs.
use anvl_spec::{SyntaxKind, TokenKind};
use anvl_syntax::{
    LeafKind, LexLimits, LexicalKind, NodeKind, NormalizedValue, ParseLimits, SourceText,
    SyntaxNode, TreeLimits, lex, parse,
};
use std::{fmt::Write, fs, path::Path};

/// Join the modules into one source, because `anvl build` still takes one file.
/// Each import is one line, and `--std` supplies the string builder.
pub fn program(mode: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/bootstrap");
    let read = |name| {
        fs::read_to_string(root.join(name))
            .unwrap()
            .split_inclusive('\n')
            .filter(|line| !line.starts_with("use "))
            .collect::<String>()
    };
    let scanner = read("lexer.anvl");
    let fragments: &[&str] = match mode {
        "scan" => return scanner,
        "values" => &["nfc.anvl", "literals.anvl", "values.anvl"],
        "parse" | "recover" | "parse_places" => &["parser.anvl"],
        _ => panic!("expected scan, values, parse, parse_places or recover"),
    };
    let mut source = scanner.replacen("fn main(", "fn scanner_main(", 1);
    for part in fragments {
        source.push('\n');
        source.push_str(&read(part).replacen("fn main(", "fn module_main(", 1));
    }
    writeln!(
        source,
        "\nfn main(src: text) -> text !{{alloc, panic}} {{ {mode}(src) }}"
    )
    .unwrap();
    source
}

fn postorder(node: &SyntaxNode, places: bool, out: &mut String) {
    for child in node.children() {
        postorder(&child, places, out);
    }
    let NodeKind::Syntax(kind) = node.kind() else {
        panic!("unexpected error node in accepted parse");
    };
    if !out.is_empty() {
        out.push('\n');
    }
    if places {
        let range = node.text_range();
        write!(out, "{} {} ", range.start, range.end).unwrap();
    }
    out.push_str(kind.as_str());
}

// Only project one insertion in the supported context, not an arbitrary
// recovered tree with a similar first diagnostic.
fn insertion_diagnostic(
    parsed: &anvl_syntax::Parsed,
    lexed: &anvl_syntax::Lexed,
) -> Option<String> {
    let [d] = parsed.diagnostics() else {
        return None;
    };
    if d.code != "P1101" || d.span.start != d.span.end {
        return None;
    }
    let (expected, found_kind) = (d.expected?, d.found?);
    let missing = parsed
        .root()
        .tokens()
        .find(|t| t.leaf_kind() == LeafKind::Missing(expected))?;
    match (expected, found_kind) {
        (TokenKind::Underscore, TokenKind::Assign)
            if matches!(
                missing.parent().parent()?.kind(),
                NodeKind::Syntax(SyntaxKind::LetStatement | SyntaxKind::VarStatement)
            ) => {}
        (TokenKind::Semicolon, TokenKind::Eof)
            if missing.parent().kind() == NodeKind::Syntax(SyntaxKind::ConstDecl) => {}
        _ => return None,
    }
    let found = lexed
        .items()
        .iter()
        .find(|t| t.span.start == d.span.start && t.kind == LexicalKind::Token(found_kind))?;
    Some(format!(
        "{} {} {} expected {} found {} {} {}",
        d.code,
        d.span.start,
        d.span.end,
        expected.as_str(),
        found_kind.as_str(),
        found.span.start,
        found.span.end
    ))
}

pub fn reference(mode: &str, input: &str) -> Option<String> {
    let source = SourceText::new(input.as_bytes());
    let lexed = lex(&source, LexLimits::new(65536)).ok()?;
    let mut out = String::new();
    match mode {
        "parse" | "recover" | "parse_places" => {
            let limits = ParseLimits::new(
                2_000_000,
                500_000,
                256,
                TreeLimits::new(input.len(), 1_000_000, 512),
            );
            let parsed = parse(&source, &lexed, limits).unwrap();
            // Typed holes have a syntax node even though the compiler
            // refuses to build a program that still contains one.
            if !parsed.is_complete() || !parsed.is_lexically_accepted() {
                return None;
            }
            if parsed.recovered() {
                if mode != "recover" {
                    return None;
                }
                out = insertion_diagnostic(&parsed, &lexed)?;
            }
            postorder(&parsed.root(), mode == "parse_places", &mut out);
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
        _ => panic!("expected scan, values, parse, parse_places or recover"),
    }
    Some(out)
}
