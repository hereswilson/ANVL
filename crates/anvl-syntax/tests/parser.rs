use std::collections::HashSet;

use anvl_spec::{SyntaxKind, TokenKind};
use anvl_syntax::{
    GreenElement, LeafKind, NodeKind, ParseLimits, SourceText, SyntaxNode, TreeLimits, lex, parse,
};

fn parse_text(text: &str) -> anvl_syntax::Parsed {
    parse_with(
        text,
        ParseLimits::new(50_000, 10_000, 256, tree_limits(text)),
    )
}

fn parse_with(text: &str, limits: ParseLimits) -> anvl_syntax::Parsed {
    let source = SourceText::new(text.as_bytes());
    let lexed = lex(&source, anvl_syntax::LexLimits::new(text.len())).unwrap();
    parse(&source, &lexed, limits).unwrap()
}

fn tree_limits(text: &str) -> TreeLimits {
    TreeLimits::new(text.len(), 50_000, 512)
}

#[test]
fn parser_rejects_encoding_errors_even_with_a_separately_accepted_lexical_stream() {
    let warning_only = SourceText::new(b"fn f() {}\r".to_vec());
    let lexed = lex(&warning_only, anvl_syntax::LexLimits::new(10)).unwrap();
    assert!(
        parse(
            &warning_only,
            &lexed,
            ParseLimits::new(100, 100, 16, tree_limits("fn f() {}\r"))
        )
        .unwrap()
        .is_build_accepted()
    );
    let rejected = SourceText::new(b"\xef\xbb\xbf".to_vec());
    let accepted = SourceText::new(b"   ".to_vec());
    let lexed = lex(&accepted, anvl_syntax::LexLimits::new(3)).unwrap();
    assert!(matches!(
        parse(
            &rejected,
            &lexed,
            ParseLimits::new(100, 100, 16, tree_limits("   "))
        ),
        Err(anvl_syntax::ParseError::SourceRejected)
    ));
}

#[test]
fn parser_rejects_fixed_token_spellings_from_a_different_source_without_panicking() {
    let original = "type X = Outer<Inner<i32>>;";
    let source = SourceText::new(original.as_bytes());
    let lexed = lex(&source, anvl_syntax::LexLimits::new(original.len())).unwrap();
    let limits = ParseLimits::new(50_000, 10_000, 256, tree_limits(original));
    assert!(parse(&source, &lexed, limits).unwrap().is_build_accepted());
    for changed in [
        original.replace(">>", "Ã©"),
        original.replace("type", "xxxx"),
    ] {
        let source = SourceText::new(changed.as_bytes());
        assert!(matches!(
            parse(&source, &lexed, limits),
            Err(anvl_syntax::ParseError::InvalidLexicalInput)
        ));
    }
}

fn node_kinds(root: &SyntaxNode) -> HashSet<SyntaxKind> {
    let mut pending = vec![root.clone()];
    let mut kinds = HashSet::new();
    while let Some(node) = pending.pop() {
        if let NodeKind::Syntax(kind) = node.kind() {
            kinds.insert(kind);
        }
        pending.extend(node.children());
    }
    kinds
}

#[test]
fn precedence_and_suffixes_use_the_normative_tiers() {
    let text = "const x: i32 = a || b && c == d != e < f <= g > h >= i | j ^ k & l << m >> n + o - p * q / r % ! - ~ take s().field[0]?;";
    let parsed = parse_text(text);
    assert!(parsed.is_complete());
    assert!(!parsed.recovered());
    assert!(parsed.is_build_accepted());
    assert_eq!(parsed.root().text(), text);

    let expected = [
        (TokenKind::LogicalOr, SyntaxKind::LogicalOr),
        (TokenKind::LogicalAnd, SyntaxKind::LogicalAnd),
        (TokenKind::EqualEqual, SyntaxKind::Equality),
        (TokenKind::BangEqual, SyntaxKind::Equality),
        (TokenKind::Less, SyntaxKind::Comparison),
        (TokenKind::LessEqual, SyntaxKind::Comparison),
        (TokenKind::Greater, SyntaxKind::Comparison),
        (TokenKind::GreaterEqual, SyntaxKind::Comparison),
        (TokenKind::Pipe, SyntaxKind::BitOr),
        (TokenKind::Caret, SyntaxKind::BitXor),
        (TokenKind::Ampersand, SyntaxKind::BitAnd),
        (TokenKind::ShiftLeft, SyntaxKind::Shift),
        (TokenKind::ShiftRight, SyntaxKind::Shift),
        (TokenKind::Plus, SyntaxKind::Additive),
        (TokenKind::Minus, SyntaxKind::Additive),
        (TokenKind::Star, SyntaxKind::Multiplicative),
        (TokenKind::Slash, SyntaxKind::Multiplicative),
        (TokenKind::Percent, SyntaxKind::Multiplicative),
        (TokenKind::Bang, SyntaxKind::Unary),
        (TokenKind::Minus, SyntaxKind::Unary),
        (TokenKind::Tilde, SyntaxKind::Unary),
        (TokenKind::KwTake, SyntaxKind::Unary),
    ];
    let actual = parsed
        .root()
        .tokens()
        .filter_map(|token| match token.leaf_kind() {
            LeafKind::Token(kind) if expected.iter().any(|(candidate, _)| *candidate == kind) => {
                let NodeKind::Syntax(parent) = token.parent().kind() else {
                    panic!("operator token has non-grammar parent")
                };
                Some((kind, parent))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
}

#[test]
fn control_heads_and_nested_generics_follow_context() {
    let heads =
        parse_text("fn f() { if Thing { 1 }; while state { break; }; match value { _ => 0, }; }");
    assert!(!node_kinds(&heads.root()).contains(&SyntaxKind::RecordInitializer));

    let parenthesized = parse_text("fn f() { if (Thing { value: 1 }) { 2 }; }");
    assert!(node_kinds(&parenthesized.root()).contains(&SyntaxKind::RecordInitializer));

    let nested = parse_text("type X = Outer<Inner<i32>>;");
    let greater = nested
        .root()
        .tokens()
        .filter(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Greater))
        .map(|token| token.text().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(greater, [">", ">"]);
    assert!(nested.is_build_accepted());
}

#[test]
fn a_for_loop_names_its_counter_and_both_ends() {
    for head in [
        "i in 0..limit",
        "_ in a.b..c[0] + 1",
        "n in (0)..if c { 1 } else { 2 }",
    ] {
        let parsed = parse_text(&format!("fn f() {{ for {head} {{ }}; }}"));
        assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
        let kinds = node_kinds(&parsed.root());
        assert!(kinds.contains(&SyntaxKind::ForExpression));
        // A brace after the end of the range starts the body.
        assert!(!kinds.contains(&SyntaxKind::RecordInitializer));
    }
    for (text, expected) in [
        ("fn f() { for i 0..3 { }; }", TokenKind::KwIn),
        ("fn f() { for i in 9 { }; }", TokenKind::DotDot),
        ("fn f() { for in 0..3 { }; }", TokenKind::Identifier),
    ] {
        let broken = parse_text(text);
        assert_eq!(broken.root().text(), text);
        assert!(!broken.is_build_accepted());
        let first = &broken.diagnostics()[0];
        assert_eq!((first.code, first.expected), ("P1101", Some(expected)));
    }
    for text in [
        "fn f() { let for = 1; }",
        "fn f() { let in = 1; }",
        "fn f() { for (a, b) in 0..3 { }; }",
        "fn f() { let r = 0..3; }",
        "fn for() { }",
    ] {
        assert!(!parse_text(text).is_build_accepted(), "{text}");
    }
}

#[test]
fn recovery_is_lossless_deterministic_and_build_rejected() {
    let missing = parse_text("fn f() { let x = 1 return x; }");
    assert_eq!(missing.root().text(), "fn f() { let x = 1 return x; }");
    assert_eq!(missing.diagnostics()[0].code, "P1101");
    assert_eq!(
        missing.diagnostics()[0].expected,
        Some(TokenKind::Semicolon)
    );
    assert!(missing.recovered());
    assert!(!missing.is_build_accepted());
    assert!(missing.root().tokens().any(|token| {
        token.leaf_kind() == LeafKind::Missing(TokenKind::Semicolon) && token.text().is_empty()
    }));

    let unexpected = parse_text("fn f() { , return 1; }");
    assert_eq!(unexpected.diagnostics()[0].code, "P1102");
    assert!(unexpected.root().tokens().any(|token| {
        token.leaf_kind() == LeafKind::Skipped(TokenKind::Comma) && token.text() == ","
    }));

    let again = parse_text("fn f() { , return 1; }");
    assert_eq!(unexpected.diagnostics(), again.diagnostics());
}

#[test]
fn an_import_group_names_at_least_one_symbol() {
    for accepted in ["use a::{b};", "use a::{b,};", "use a::b::{c as d, e,};"] {
        assert!(parse_text(accepted).is_build_accepted(), "{accepted}");
    }
    // An accepted empty group used to import `b` from `a`.
    let empty = parse_text("use a::b::{};");
    assert!(!empty.is_build_accepted());
    let [found] = empty.diagnostics() else {
        panic!("{:?}", empty.diagnostics());
    };
    assert_eq!(
        (found.code, found.expected),
        ("P1101", Some(TokenKind::Identifier))
    );
    assert_eq!((found.span.start, found.span.end), (11, 11));
    assert!(!parse_text("use a::{,};").is_build_accepted());
}

#[test]
fn budgets_fall_back_and_typed_holes_are_analysis_only() {
    let text = "fn f() { return 1; }";
    let limited = parse_with(text, ParseLimits::new(1, 2_000, 128, tree_limits(text)));
    assert!(limited.is_lexically_accepted());
    assert!(!limited.is_complete());
    assert_eq!(limited.diagnostics()[0].code, "P1103");
    assert_eq!(limited.root().text(), text);
    assert!(node_kinds(&limited.root()).contains(&SyntaxKind::SourceFile));
    assert!(
        limited
            .root()
            .children()
            .any(|node| node.kind() == NodeKind::Error)
    );

    for limits in [
        ParseLimits::new(10_000, 1, 128, tree_limits(text)),
        ParseLimits::new(10_000, 2_000, 1, tree_limits(text)),
    ] {
        let limited = parse_with(text, limits);
        assert!(!limited.is_complete());
        assert_eq!(limited.diagnostics()[0].code, "P1103");
        assert_eq!(limited.root().text(), text);
    }

    let nested_if = format!(
        "fn f() {{ let x = if a {{ 0 }} {} {{ 1 }}; }}",
        "else if a { 0 } ".repeat(256)
    );
    let limited = parse_with(
        &nested_if,
        ParseLimits::new(100_000, 100_000, 16, tree_limits(&nested_if)),
    );
    assert!(!limited.is_complete());
    assert_eq!(limited.diagnostics()[0].code, "P1103");
    assert_eq!(limited.root().text(), nested_if);

    let hole = parse_text("fn f() { ?name }");
    assert!(hole.is_complete());
    assert!(!hole.recovered());
    assert!(!hole.is_build_accepted());
    assert!(node_kinds(&hole.root()).contains(&SyntaxKind::TypedHole));
}

#[test]
fn generated_inputs_always_progress_and_preserve_text() {
    let alphabet = b"abc012_+-*/%<>=!?()[]{};,:. \n";
    let mut state = 0x243f_6a88_85a3_08d3u64;
    for length in 0..512 {
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            bytes.push(alphabet[state as usize % alphabet.len()]);
        }
        let text = String::from_utf8(bytes).unwrap();
        let first = parse_text(&text);
        let second = parse_text(&text);
        assert_eq!(first.root().text(), text);
        assert_eq!(first.diagnostics(), second.diagnostics());
    }
}

#[test]
fn every_green_leaf_reconstructs_the_source() {
    let parsed = parse_text("fn f(read x: i32) -> i32 { let y = [x, 1,]; y[0] }");
    let mut text = String::new();
    let mut stack = vec![GreenElement::Node(parsed.root().green())];
    while let Some(element) = stack.pop() {
        match element {
            GreenElement::Node(node) => {
                stack.extend(node.children().collect::<Vec<_>>().into_iter().rev())
            }
            GreenElement::Token(token) => text.push_str(token.text()),
        }
    }
    assert_eq!(text, parsed.root().text());
}

#[test]
fn record_rest_is_explicit_final_and_lossless() {
    let valid = parse_text(
        "struct Pair { left: bool, right: bool, } fn f(take value: Pair) { match value { Pair { right: _, left, .. } => (), } }",
    );
    assert!(valid.is_build_accepted(), "{:?}", valid.diagnostics());
    assert_eq!(
        valid.root().text(),
        "struct Pair { left: bool, right: bool, } fn f(take value: Pair) { match value { Pair { right: _, left, .. } => (), } }"
    );
    assert!(node_kinds(&valid.root()).contains(&SyntaxKind::RecordRestPattern));
    assert_eq!(
        valid
            .root()
            .tokens()
            .filter(|token| token.leaf_kind() == LeafKind::Token(TokenKind::DotDot))
            .count(),
        1
    );

    for invalid in [
        "fn f(take value: Pair) { match value { Pair { .., left } => (), } }",
        "fn f(take value: Pair) { match value { Pair { left, .., .. } => (), } }",
    ] {
        let parsed = parse_text(invalid);
        assert!(
            !parsed.is_build_accepted(),
            "fixture unexpectedly accepted: {invalid}"
        );
    }
}

#[test]
fn cached_source_identity_preserves_lossless_bytes_including_bounded_parses() {
    use sha2::{Digest, Sha256};
    for text in [
        "",
        "fn cafÃ©() { 1 }\r\n",
        "fn f( { ???",
        "// trailing\r\nfn f() {}",
    ] {
        for operations in [0, 50_000] {
            let parsed = parse_with(
                text,
                ParseLimits::new(operations, 10_000, 256, tree_limits(text)),
            );
            let expected: [u8; 32] = Sha256::digest(parsed.root().text().as_bytes()).into();
            assert_eq!(parsed.source_identity(), expected);
        }
        let source = SourceText::new(text.as_bytes());
        let lexical = lex(&source, anvl_syntax::LexLimits::new(text.len() / 2)).unwrap();
        let parsed = parse(
            &source,
            &lexical,
            ParseLimits::new(50_000, 10_000, 256, tree_limits(text)),
        )
        .unwrap();
        let expected: [u8; 32] = Sha256::digest(parsed.root().text().as_bytes()).into();
        assert_eq!(parsed.source_identity(), expected);
    }
}

#[test]
fn repeated_tokens_share_storage_without_merging_kinds_or_spans() {
    let text = "fn f(read x: i32) -> i32 { x + x }";
    let parsed = parse_text(text);
    let root = parsed.root().view();
    assert_eq!(root.text(), text);
    assert_eq!(
        root.first_token_text(LeafKind::Token(TokenKind::Identifier)),
        Some("f")
    );
    assert_eq!(
        root.first_token_text(LeafKind::Token(TokenKind::KwFalse)),
        None
    );
    let mut pending = vec![root.green()];
    let mut identifiers = Vec::new();
    while let Some(node) = pending.pop() {
        for element in node.children() {
            match element {
                GreenElement::Node(node) => pending.push(node),
                GreenElement::Token(token) if token.text() == "x" => identifiers.push(token),
                _ => {}
            }
        }
    }
    assert_eq!(identifiers.len(), 3);
    assert!(identifiers[0].shares_with(&identifiers[1]));
    assert!(identifiers[1].shares_with(&identifiers[2]));
    let occurrences = root
        .tokens()
        .filter(|token| token.text() == "x")
        .collect::<Vec<_>>();
    assert!(
        occurrences
            .windows(2)
            .all(|pair| pair[0].text_range() != pair[1].text_range())
    );
}
