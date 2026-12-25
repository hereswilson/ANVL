use std::{hint::black_box, time::Instant};

use anvl_spec::TriviaKind;
use anvl_syntax::{
    ByteSpan, FormatError, FormatLimits, LeafKind, LexLimits, NodeKind, ParseLimits, ReparseError,
    SourceText, SyntaxElement, SyntaxNode, TextEdit, TreeLimits, format, lex, parse, reparse,
};

const MAX_SOURCE: usize = 1 << 20;

fn parse_text(text: &str) -> (SourceText, anvl_syntax::Parsed) {
    parse_with(
        text,
        ParseLimits::new(
            100_000,
            20_000,
            512,
            TreeLimits::new(MAX_SOURCE, 100_000, 1_024),
        ),
    )
}

fn parse_with(text: &str, limits: ParseLimits) -> (SourceText, anvl_syntax::Parsed) {
    let source = SourceText::new(text.as_bytes());
    let lexed = lex(&source, LexLimits::new(MAX_SOURCE)).unwrap();
    let parsed = parse(&source, &lexed, limits).unwrap();
    (source, parsed)
}

fn generous_format_limits() -> FormatLimits {
    FormatLimits::new(100_000, MAX_SOURCE)
}

fn parse_limits() -> ParseLimits {
    ParseLimits::new(
        100_000,
        20_000,
        512,
        TreeLimits::new(MAX_SOURCE, 100_000, 1_024),
    )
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

fn comments(root: &SyntaxNode) -> Vec<String> {
    root.tokens()
        .filter_map(|token| match token.leaf_kind() {
            LeafKind::Trivia(
                TriviaKind::LineComment
                | TriviaKind::BlockComment
                | TriviaKind::DocumentationLineComment
                | TriviaKind::DocumentationBlockComment,
            ) => Some(token.text().replace("\r\n", "\n").replace('\r', "\n")),
            _ => None,
        })
        .collect()
}

#[test]
fn formatter_has_one_canonical_layout_and_is_idempotent() {
    let input = "module demo::core;pub struct Pair<T,>{pub first:T,second:[i32;2],}fn run(read input:Pair<i32>,)->i32!{io,}{let x=1+2*3;return x;}";
    let expected = concat!(
        "module demo::core;\n",
        "pub struct Pair<T,> {\n",
        "    pub first: T,\n",
        "    second: [i32; 2],\n",
        "}\n",
        "fn run(read input: Pair<i32>,) -> i32 !{\n",
        "    io,\n",
        "} {\n",
        "    let x = 1 + 2 * 3;\n",
        "    return x;\n",
        "}\n",
    );
    let (_, parsed) = parse_text(input);
    assert!(parsed.is_build_accepted());

    let formatted = format(&parsed, generous_format_limits()).unwrap();
    assert_eq!(formatted, expected);

    let (_, reparsed) = parse_text(&formatted);
    assert!(reparsed.is_build_accepted());
    assert_eq!(
        syntax_signature(&parsed.root()),
        syntax_signature(&reparsed.root())
    );
    assert_eq!(
        format(&reparsed, generous_format_limits()).unwrap(),
        formatted
    );
}

#[test]
fn formatter_and_reparse_preserve_record_rest() {
    let input = "struct Pair{left:bool,right:bool,}fn f(take value:Pair)->bool{match value{Pair{left:true,..}=>true,Pair{left:false,..}=>false,}}";
    let (_, parsed) = parse_text(input);
    assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
    let formatted = format(&parsed, generous_format_limits()).unwrap();
    assert!(formatted.contains("        ..\n"));
    let (_, reparsed) = parse_text(&formatted);
    assert!(reparsed.is_build_accepted(), "{:?}", reparsed.diagnostics());
    assert_eq!(
        syntax_signature(&parsed.root()),
        syntax_signature(&reparsed.root())
    );
    assert_eq!(
        format(&reparsed, generous_format_limits()).unwrap(),
        formatted
    );

    let offset = input.find("..").unwrap();
    let edited = reparse(
        &SourceText::new(input.as_bytes()),
        &parsed,
        TextEdit::new(
            ByteSpan {
                start: offset,
                end: offset + 2,
            },
            "",
        ),
        LexLimits::new(MAX_SOURCE),
        parse_limits(),
    )
    .unwrap();
    assert!(edited.parsed().is_build_accepted());
    assert_eq!(edited.parsed().root().text(), input.replacen("..", "", 1));
}

#[test]
fn formatter_preserves_comments_and_normalizes_only_their_line_endings() {
    let input = "/*head\r\nline*/const x:i32=1;//tail\r\nfn f(){let/*mid*/x=1;}";
    let expected = concat!(
        "/*head\nline*/\n",
        "const x: i32 = 1;\n",
        "//tail\n",
        "fn f() {\n",
        "    let\n",
        "    /*mid*/\n",
        "    x = 1;\n",
        "}\n",
    );
    let (_, parsed) = parse_text(input);
    assert!(parsed.is_build_accepted());

    let formatted = format(&parsed, generous_format_limits()).unwrap();
    let (_, reparsed) = parse_text(&formatted);
    assert_eq!(formatted, expected);
    assert_eq!(comments(&parsed.root()), comments(&reparsed.root()));
    assert_eq!(
        syntax_signature(&parsed.root()),
        syntax_signature(&reparsed.root())
    );
}

#[test]
fn formatter_keeps_token_boundaries_and_does_not_wrap_long_lines() {
    let long_identifier = "a".repeat(160);
    let input = format!(
        "type Nested=Outer<Inner<i32>>;const {long_identifier}:i32=1- -2;fn f(){{for i in 0 .. n+1{{g(i);}};}}"
    );
    let expected = format!(
        "type Nested = Outer<Inner<i32> >;\nconst {long_identifier}: i32 = 1 - -2;\nfn f() {{\n    for i in 0..n + 1 {{\n        g(i);\n    }};\n}}\n"
    );
    let (_, parsed) = parse_text(&input);
    assert!(parsed.is_build_accepted());

    let formatted = format(&parsed, generous_format_limits()).unwrap();
    assert_eq!(formatted, expected);
    assert!(formatted.lines().any(|line| line.len() > 160));
    let (_, reparsed) = parse_text(&formatted);
    assert_eq!(
        syntax_signature(&parsed.root()),
        syntax_signature(&reparsed.root())
    );
}

#[test]
fn formatter_rejects_non_buildable_trees_and_is_deterministically_bounded() {
    for input in ["const x:i32=1", "const x:i32=_;"] {
        let (_, parsed) = parse_text(input);
        assert!(!parsed.is_build_accepted());
        assert_eq!(
            format(&parsed, generous_format_limits()),
            Err(FormatError::SyntaxRejected)
        );
    }

    let (_, parsed) = parse_text("const x:i32=1;");
    assert_eq!(
        format(&parsed, FormatLimits::new(0, MAX_SOURCE)),
        Err(FormatError::LimitExceeded)
    );
    assert_eq!(
        format(&parsed, FormatLimits::new(100_000, 5)),
        Err(FormatError::LimitExceeded)
    );
    let expected = "const x: i32 = 1;\n";
    assert_eq!(
        format(&parsed, FormatLimits::new(100_000, expected.len())).unwrap(),
        expected
    );
    assert_eq!(
        format(&parsed, FormatLimits::new(100_000, expected.len() - 1)),
        Err(FormatError::LimitExceeded)
    );
}

#[test]
fn formatter_keeps_empty_source_empty() {
    let (_, parsed) = parse_text("");
    assert!(parsed.is_build_accepted());
    assert_eq!(format(&parsed, generous_format_limits()).unwrap(), "");
}

#[test]
fn incremental_reparse_matches_clean_parse_and_reuses_unchanged_items() {
    let old = "const a: i32 = 1;\nconst b: i32 = 2;\nconst c: i32 = 3;\n";
    let (source, parsed) = parse_text(old);
    let start = old.find("= 2").unwrap() + 2;
    let result = reparse(
        &source,
        &parsed,
        TextEdit::new(
            ByteSpan {
                start,
                end: start + 1,
            },
            b"20",
        ),
        LexLimits::new(MAX_SOURCE),
        parse_limits(),
    )
    .unwrap();
    let new_text = old.replacen("= 2", "= 20", 1);
    let (_, clean) = parse_text(&new_text);

    assert_eq!(result.source().text(), Some(new_text.as_str()));
    assert_eq!(result.parsed().diagnostics(), clean.diagnostics());
    assert_eq!(result.parsed().is_complete(), clean.is_complete());
    assert_eq!(result.parsed().recovered(), clean.recovered());
    assert_eq!(
        result.parsed().is_build_accepted(),
        clean.is_build_accepted()
    );
    assert_eq!(
        syntax_signature(&result.parsed().root()),
        syntax_signature(&clean.root())
    );
    assert_eq!(
        full_signature(&result.parsed().root()),
        full_signature(&clean.root())
    );
    assert!(result.reused_nodes() >= 2);
    assert!(result.reused_bytes() >= "const a: i32 = 1;".len());
}

#[test]
fn incremental_reparse_handles_insert_delete_and_recovery_like_a_clean_parse() {
    let scenarios = [
        ("const a:i32=1;const b:i32=2;", 14, 14, b"0".as_slice()),
        ("const a:i32=10;const b:i32=2;", 13, 14, b"".as_slice()),
        ("const a:i32=1;const b:i32=2;", 13, 14, b"".as_slice()),
    ];

    for (old, start, end, replacement) in scenarios {
        let (source, parsed) = parse_text(old);
        let result = reparse(
            &source,
            &parsed,
            TextEdit::new(ByteSpan { start, end }, replacement),
            LexLimits::new(MAX_SOURCE),
            parse_limits(),
        )
        .unwrap();
        let mut expected = old.as_bytes().to_vec();
        expected.splice(start..end, replacement.iter().copied());
        let expected = String::from_utf8(expected).unwrap();
        let (_, clean) = parse_text(&expected);

        assert_eq!(result.source().text(), Some(expected.as_str()));
        assert_eq!(result.parsed().diagnostics(), clean.diagnostics());
        assert_eq!(result.parsed().is_complete(), clean.is_complete());
        assert_eq!(result.parsed().recovered(), clean.recovered());
        assert_eq!(
            result.parsed().is_build_accepted(),
            clean.is_build_accepted()
        );
        assert_eq!(
            syntax_signature(&result.parsed().root()),
            syntax_signature(&clean.root())
        );
        assert_eq!(
            full_signature(&result.parsed().root()),
            full_signature(&clean.root())
        );
        assert!(result.reused_nodes() > 0);
    }
}

#[test]
fn incremental_reparse_rejects_invalid_edits_and_invalid_prior_state() {
    let old = "const café:i32=1;";
    let (source, parsed) = parse_text(old);
    let inside_e_acute = old.find('é').unwrap() + 1;
    assert!(matches!(
        reparse(
            &source,
            &parsed,
            TextEdit::new(
                ByteSpan {
                    start: inside_e_acute,
                    end: inside_e_acute,
                },
                b"x",
            ),
            LexLimits::new(MAX_SOURCE),
            parse_limits(),
        ),
        Err(ReparseError::EditNotScalarBoundary)
    ));
    assert!(matches!(
        reparse(
            &source,
            &parsed,
            TextEdit::new(
                ByteSpan {
                    start: 0,
                    end: old.len() + 1,
                },
                b"",
            ),
            LexLimits::new(MAX_SOURCE),
            parse_limits(),
        ),
        Err(ReparseError::EditOutOfBounds)
    ));
    assert!(matches!(
        reparse(
            &source,
            &parsed,
            TextEdit::new(ByteSpan { start: 0, end: 0 }, [0x80]),
            LexLimits::new(MAX_SOURCE),
            parse_limits(),
        ),
        Err(ReparseError::NewSourceRejected)
    ));

    let tiny = ParseLimits::new(0, 0, 0, TreeLimits::new(MAX_SOURCE, 100_000, 1_024));
    let (source, incomplete) = parse_with(old, tiny);
    assert!(!incomplete.is_complete());
    assert!(matches!(
        reparse(
            &source,
            &incomplete,
            TextEdit::new(ByteSpan { start: 0, end: 0 }, b""),
            LexLimits::new(MAX_SOURCE),
            parse_limits(),
        ),
        Err(ReparseError::PriorIncomplete)
    ));
}

#[test]
fn generated_formatter_property_covers_varied_tokens_and_trivia() {
    for value in 0..128 {
        let separator = if value % 2 == 0 { " " } else { "\r\n" };
        let input = format!(
            "// case {value}\r\nconst{separator}item_{value}{separator}:{separator}i32{separator}={separator}{value}{separator}+{separator}2*3;"
        );
        let (_, parsed) = parse_text(&input);
        assert!(parsed.is_build_accepted(), "case {value}");
        let formatted = format(&parsed, generous_format_limits()).unwrap();
        let (_, reparsed) = parse_text(&formatted);
        assert!(reparsed.is_build_accepted(), "case {value}");
        assert_eq!(
            syntax_signature(&parsed.root()),
            syntax_signature(&reparsed.root()),
            "case {value}"
        );
        assert_eq!(
            format(&reparsed, generous_format_limits()).unwrap(),
            formatted,
            "case {value}"
        );
    }
}

#[test]
fn formatter_round_trip_covers_the_complete_grammar_fixture() {
    let input = include_str!("fixtures/all-syntax.anvl");
    let (_, parsed) = parse_text(input);
    assert!(parsed.is_build_accepted());

    let formatted = format(&parsed, generous_format_limits()).unwrap();
    let (_, reparsed) = parse_text(&formatted);
    assert!(reparsed.is_build_accepted());
    assert_eq!(
        syntax_signature(&parsed.root()),
        syntax_signature(&reparsed.root())
    );
    assert_eq!(comments(&parsed.root()), comments(&reparsed.root()));
    assert_eq!(
        format(&reparsed, generous_format_limits()).unwrap(),
        formatted
    );
}

#[test]
fn generated_utf8_boundary_edits_match_full_clean_trees() {
    let old = concat!(
        "const café: i32 = 1;\n",
        "fn choose(read value: i32) -> i32 {\n",
        "    let next = value + 1;\n",
        "    return next;\n",
        "}\n",
        "const tail: i32 = 3;\n",
    );
    let (source, parsed) = parse_text(old);
    let boundaries = (0..=old.len())
        .filter(|offset| old.is_char_boundary(*offset))
        .collect::<Vec<_>>();
    let replacements: [&[u8]; 6] = [b"", b" ", b"x", b"0", b"\n", b"/*edit*/"];
    let mut state = 0x6a09_e667_f3bc_c909_u64;

    for case in 0..192 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let left = (state as usize) % boundaries.len();
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let width = (state as usize) % 5;
        let right = (left + width).min(boundaries.len() - 1);
        let replacement = replacements[case % replacements.len()];
        let start = boundaries[left];
        let end = boundaries[right];
        let result = reparse(
            &source,
            &parsed,
            TextEdit::new(ByteSpan { start, end }, replacement),
            LexLimits::new(MAX_SOURCE),
            parse_limits(),
        )
        .unwrap();
        let mut expected = old.as_bytes().to_vec();
        expected.splice(start..end, replacement.iter().copied());
        let expected = String::from_utf8(expected).unwrap();
        let (_, clean) = parse_text(&expected);

        assert_eq!(
            result.source().text(),
            Some(expected.as_str()),
            "case {case}"
        );
        assert_eq!(
            result.parsed().diagnostics(),
            clean.diagnostics(),
            "case {case}"
        );
        assert_eq!(
            result.parsed().is_complete(),
            clean.is_complete(),
            "case {case}"
        );
        assert_eq!(
            result.parsed().recovered(),
            clean.recovered(),
            "case {case}"
        );
        assert_eq!(
            result.parsed().is_build_accepted(),
            clean.is_build_accepted(),
            "case {case}"
        );
        assert_eq!(
            full_signature(&result.parsed().root()),
            full_signature(&clean.root()),
            "case {case}"
        );
    }
}

#[test]
#[ignore = "manual release-mode performance baseline"]
fn measure_stage0_syntax_baseline() {
    const SAMPLES: usize = 9;
    const ITERATIONS: usize = 200;
    let old = include_str!("fixtures/all-syntax.anvl");
    let (source, parsed) = parse_text(old);
    let start = old.find("mutable: i32 = 0").unwrap() + "mutable: i32 = ".len();
    let edit = || {
        TextEdit::new(
            ByteSpan {
                start,
                end: start + 1,
            },
            b"10",
        )
    };
    let mut new_bytes = old.as_bytes().to_vec();
    new_bytes.splice(start..start + 1, b"10".iter().copied());
    let new_text = String::from_utf8(new_bytes).unwrap();
    let mut clean_samples = Vec::with_capacity(SAMPLES);
    let mut reparse_samples = Vec::with_capacity(SAMPLES);
    let mut format_samples = Vec::with_capacity(SAMPLES);

    for _ in 0..SAMPLES {
        let started = Instant::now();
        for _ in 0..ITERATIONS {
            let (_, clean) = parse_text(black_box(&new_text));
            black_box(clean.root().id());
        }
        clean_samples.push(started.elapsed().as_nanos() / ITERATIONS as u128);

        let started = Instant::now();
        for _ in 0..ITERATIONS {
            let result = reparse(
                black_box(&source),
                black_box(&parsed),
                edit(),
                LexLimits::new(MAX_SOURCE),
                parse_limits(),
            )
            .unwrap();
            black_box(result.parsed().root().id());
        }
        reparse_samples.push(started.elapsed().as_nanos() / ITERATIONS as u128);

        let started = Instant::now();
        for _ in 0..ITERATIONS {
            black_box(format(black_box(&parsed), generous_format_limits()).unwrap());
        }
        format_samples.push(started.elapsed().as_nanos() / ITERATIONS as u128);
    }

    clean_samples.sort_unstable();
    reparse_samples.sort_unstable();
    format_samples.sort_unstable();
    let reuse = reparse(
        &source,
        &parsed,
        edit(),
        LexLimits::new(MAX_SOURCE),
        parse_limits(),
    )
    .unwrap();
    println!(
        "{{\"source_bytes\":{},\"formatted_bytes\":{},\"samples\":{SAMPLES},\"iterations_per_sample\":{ITERATIONS},\"clean_parse_ns_median\":{},\"reparse_ns_median\":{},\"format_ns_median\":{},\"reused_nodes\":{},\"reused_bytes\":{}}}",
        old.len(),
        format(&parsed, generous_format_limits()).unwrap().len(),
        clean_samples[SAMPLES / 2],
        reparse_samples[SAMPLES / 2],
        format_samples[SAMPLES / 2],
        reuse.reused_nodes(),
        reuse.reused_bytes(),
    );
}
