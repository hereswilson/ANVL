use std::panic;

use anvl_spec::{TOKEN_KINDS, TokenKind, TriviaKind};
use anvl_syntax::{
    ByteSpan, FloatSuffix, IntegerSuffix, LexLimits, Lexed, LexicalKind, NormalizedValue,
    SourceText, lex,
};

fn lex_text(text: &str) -> Lexed {
    let source = SourceText::new(text.as_bytes());
    lex(&source, LexLimits::new(1024 * 1024)).expect("test source must be lexable")
}

fn token_kinds(lexed: &Lexed) -> Vec<TokenKind> {
    lexed
        .items()
        .iter()
        .filter_map(|item| match item.kind {
            LexicalKind::Token(kind) => Some(kind),
            LexicalKind::Trivia(_) => None,
        })
        .collect()
}

/// Every token with its byte range, ending with `eof`.
fn token_spans(lexed: &Lexed) -> Vec<(TokenKind, usize, usize)> {
    lexed
        .items()
        .iter()
        .filter_map(|item| match item.kind {
            LexicalKind::Token(kind) => Some((kind, item.span.start, item.span.end)),
            LexicalKind::Trivia(_) => None,
        })
        .collect()
}

fn error_spans(lexed: &Lexed) -> Vec<(&'static str, usize, usize)> {
    lexed
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.severity == anvl_syntax::Severity::Error)
        .map(|diagnostic| (diagnostic.code, diagnostic.span.start, diagnostic.span.end))
        .collect()
}

fn assert_reconstructs(source: &SourceText, lexed: &Lexed) {
    let mut cursor = 0;
    for item in lexed.items() {
        if item.kind == LexicalKind::Token(TokenKind::Eof) {
            assert_eq!(
                item.span,
                ByteSpan {
                    start: cursor,
                    end: cursor
                }
            );
            continue;
        }
        assert_eq!(item.span.start, cursor);
        assert!(item.span.end > item.span.start);
        cursor = item.span.end;
    }
    assert_eq!(cursor, source.bytes().len());
    assert!(lexed.items().len() <= source.bytes().len() + 1);
}

#[test]
fn pins_unicode_and_normalizes_identifier_identity() {
    assert_eq!(anvl_spec::UNICODE_VERSION, "17.0.0");
    assert_eq!(unicode_ident::UNICODE_VERSION, (17, 0, 0));
    assert_eq!(unicode_normalization::UNICODE_VERSION, (17, 0, 0));

    let lexed = lex_text("let café = cafe\u{301}; _ _hidden \u{10940}");
    assert_eq!(
        token_kinds(&lexed),
        [
            TokenKind::KwLet,
            TokenKind::Identifier,
            TokenKind::Assign,
            TokenKind::Identifier,
            TokenKind::Semicolon,
            TokenKind::Underscore,
            TokenKind::Identifier,
            TokenKind::Identifier,
            TokenKind::Eof,
        ]
    );
    let identities: Vec<&str> = lexed
        .items()
        .iter()
        .filter_map(|item| match item.value.as_ref() {
            Some(NormalizedValue::Identifier(value)) => Some(value.as_ref()),
            _ => None,
        })
        .collect();
    assert_eq!(identities, ["café", "café", "_hidden", "\u{10940}"]);
}

#[test]
fn recognizes_every_registered_spelling_and_longest_punctuation() {
    let expected: Vec<TokenKind> = TOKEN_KINDS
        .iter()
        .copied()
        .filter(|kind| kind.spelling().is_some())
        .collect();
    let source = expected
        .iter()
        .map(|kind| kind.spelling().unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    let actual: Vec<TokenKind> = token_kinds(&lex_text(&source))
        .into_iter()
        .filter(|kind| *kind != TokenKind::Eof)
        .collect();
    assert_eq!(actual, expected);

    assert_eq!(
        token_kinds(&lex_text(":: -> => || && == != <= >= << >>")),
        [
            TokenKind::PathSeparator,
            TokenKind::ThinArrow,
            TokenKind::FatArrow,
            TokenKind::LogicalOr,
            TokenKind::LogicalAnd,
            TokenKind::EqualEqual,
            TokenKind::BangEqual,
            TokenKind::LessEqual,
            TokenKind::GreaterEqual,
            TokenKind::ShiftLeft,
            TokenKind::ShiftRight,
            TokenKind::Eof,
        ]
    );
}

#[test]
fn preserves_nested_comments_documentation_and_line_break_trivia() {
    let text = "/// doc\r\n/** outer /* inner */ end */ // tail\n//// plain";
    let source = SourceText::new(text.as_bytes());
    let lexed = lex(&source, LexLimits::new(text.len())).unwrap();
    let trivia: Vec<TriviaKind> = lexed
        .items()
        .iter()
        .filter_map(|item| match item.kind {
            LexicalKind::Trivia(kind) => Some(kind),
            LexicalKind::Token(_) => None,
        })
        .collect();
    assert_eq!(
        trivia,
        [
            TriviaKind::DocumentationLineComment,
            TriviaKind::LineBreak,
            TriviaKind::DocumentationBlockComment,
            TriviaKind::HorizontalWhitespace,
            TriviaKind::LineComment,
            TriviaKind::LineBreak,
            TriviaKind::LineComment,
        ]
    );
    assert!(lexed.diagnostics().is_empty());
    assert_reconstructs(&source, &lexed);
}

#[test]
fn decodes_and_normalizes_valid_literals() {
    let lexed = lex_text(r#"0xff_u8 0x1_F32 1_000 1.25e+2_f64 '\u{1F600}' "a\n\u{E9}""#);
    let values: Vec<&NormalizedValue> = lexed
        .items()
        .iter()
        .filter_map(|item| item.value.as_ref())
        .collect();
    assert_eq!(
        values,
        [
            &NormalizedValue::Integer {
                radix: 16,
                digits: "ff".into(),
                suffix: Some(IntegerSuffix::U8),
            },
            // Hexadecimal digits, not a float suffix.
            &NormalizedValue::Integer {
                radix: 16,
                digits: "1f32".into(),
                suffix: None,
            },
            &NormalizedValue::Integer {
                radix: 10,
                digits: "1000".into(),
                suffix: None,
            },
            &NormalizedValue::Float {
                spelling: "1.25e+2".into(),
                suffix: Some(FloatSuffix::F64),
            },
            &NormalizedValue::Character('😀'),
            &NormalizedValue::Text("a\né".into()),
        ]
    );
}

#[test]
fn reports_each_malformed_family_without_losing_bytes() {
    let cases = [
        ("@", "L1005"),
        ("/*", "L1006"),
        ("0b102", "L1007"),
        ("\"oops", "L1008"),
        ("'x", "L1009"),
        ("\"\\q\"", "L1010"),
        ("''", "L1011"),
        ("256_u8", "L1012"),
        ("\u{202e}", "L1002"),
    ];
    for (text, code) in cases {
        let source = SourceText::new(text.as_bytes());
        let lexed = lex(&source, LexLimits::new(text.len())).unwrap();
        assert!(
            lexed
                .diagnostics()
                .iter()
                .any(|diagnostic| diagnostic.code == code),
            "{text:?} did not report {code}"
        );
        assert_reconstructs(&source, &lexed);
    }

    let allowed = lex_text("\"\u{202e}\" // \u{202e}\n");
    assert!(!allowed.diagnostics().iter().any(|d| d.code == "L1002"));
}

#[test]
fn enforces_the_declared_byte_limit_losslessly() {
    let source = SourceText::new("let answer".as_bytes());
    let lexed = lex(&source, LexLimits::new(3)).unwrap();
    assert!(!lexed.is_complete());
    assert_eq!(token_kinds(&lexed), [TokenKind::Error, TokenKind::Eof]);
    assert_eq!(lexed.diagnostics()[0].code, "L1013");
    assert_reconstructs(&source, &lexed);
}

#[test]
fn malformed_recovery_stays_on_scalar_boundaries_and_respects_radix_operators() {
    let text = "\"\\é\" 0xE+2 0x1.2";
    let source = SourceText::new(text.as_bytes());
    let lexed = lex(&source, LexLimits::new(text.len())).unwrap();
    assert_eq!(
        token_kinds(&lexed),
        [
            TokenKind::TextLiteral,
            TokenKind::IntegerLiteral,
            TokenKind::Plus,
            TokenKind::IntegerLiteral,
            TokenKind::IntegerLiteral,
            TokenKind::Dot,
            TokenKind::IntegerLiteral,
            TokenKind::Eof,
        ]
    );
    assert_eq!(lexed.diagnostics()[0].code, "L1010");
    assert_reconstructs(&source, &lexed);
}

#[test]
fn a_sign_after_a_usize_suffix_is_an_operator() {
    use TokenKind::{Eof, FloatLiteral, IntegerLiteral, Minus, Plus};
    // Section 3.1: `3_usize` is a complete integer. Its last letter starts no exponent.
    for (text, sign) in [("3_usize+1", Plus), ("3_usize-1", Minus)] {
        let lexed = lex_text(text);
        assert_eq!(
            token_spans(&lexed),
            [
                (IntegerLiteral, 0, 7),
                (sign, 7, 8),
                (IntegerLiteral, 8, 9),
                (Eof, 9, 9)
            ],
            "{text}"
        );
        assert!(lexed.diagnostics().is_empty(), "{text}");
    }
    // An exponent keeps its sign, and so does a malformed one (LIT-003).
    for (text, errors) in [
        ("1e+2", &[][..]),
        ("1_0E-3_f64", &[]),
        ("1_e+2", &[("L1007", 0, 5)]),
    ] {
        let lexed = lex_text(text);
        assert_eq!(
            token_spans(&lexed),
            [(FloatLiteral, 0, text.len()), (Eof, text.len(), text.len())]
        );
        assert_eq!(error_spans(&lexed), errors, "{text}");
    }
}

#[test]
fn a_backslash_does_not_carry_a_literal_onto_the_next_line() {
    // LIT-004: the literal ends before the line break and is unterminated.
    // With nothing left to escape, its backslash is an invalid escape too.
    for (quote, kind, code) in [
        ('"', TokenKind::TextLiteral, "L1008"),
        ('\'', TokenKind::CharacterLiteral, "L1009"),
    ] {
        for line_break in ["\n", "\r\n", "\r"] {
            let source = SourceText::new(format!("{quote}a\\{line_break}b").into_bytes());
            let lexed = lex(&source, LexLimits::new(source.bytes().len())).unwrap();
            let next = 3 + line_break.len();
            assert_eq!(
                token_spans(&lexed),
                [
                    (kind, 0, 3),
                    (TokenKind::Identifier, next, next + 1),
                    (TokenKind::Eof, next + 1, next + 1),
                ],
                "{source:?}"
            );
            assert_eq!(error_spans(&lexed), [(code, 0, 3), ("L1010", 2, 3)]);
            assert_reconstructs(&source, &lexed);
        }
    }
}

#[test]
fn covers_literal_grammar_and_numeric_boundaries() {
    let valid = [
        "0",
        "0B1_0_i8",
        "0O7_u16",
        "0Xff_u128",
        "0x1_f32",
        "0xE_f64_u32",
        "127_i8",
        "255_u8",
        "170141183460469231731687303715884105727_i128",
        "340282366920938463463374607431768211455_u128",
        "340282366920938463463374607431768211455_usize",
        "1.0",
        "1e2",
        "1_0.2_5E-3_f32",
        r#""\\\"\'\n\r\t\0\u{10FFFF}""#,
        r#"'\\'"#,
        r#"'\''"#,
        r#"'\u{10FFFF}'"#,
    ];
    for text in valid {
        let lexed = lex_text(text);
        assert!(
            !lexed
                .diagnostics()
                .iter()
                .any(|diagnostic| diagnostic.severity == anvl_syntax::Severity::Error),
            "valid literal {text:?} was rejected: {:?}",
            lexed.diagnostics()
        );
    }

    let invalid = [
        ("0b", "L1007"),
        ("0b2", "L1007"),
        ("0o8", "L1007"),
        ("0xg", "L1007"),
        ("1_", "L1007"),
        ("1__0", "L1007"),
        ("1e", "L1007"),
        ("1e+", "L1007"),
        ("1_f32", "L1007"),
        ("0b1_f32", "L1007"),
        ("0o7_f64", "L1007"),
        ("1.0_i32", "L1007"),
        ("128_i8", "L1012"),
        ("256_u8", "L1012"),
        ("170141183460469231731687303715884105728_i128", "L1012"),
        ("340282366920938463463374607431768211456_u128", "L1012"),
        (r#""\u{}""#, "L1010"),
        (r#""\u{D800}""#, "L1010"),
        (r#""\u{110000}""#, "L1010"),
        (r#""\u{1234567}""#, "L1010"),
        ("'ab'", "L1011"),
    ];
    for (text, code) in invalid {
        let lexed = lex_text(text);
        assert!(
            lexed
                .diagnostics()
                .iter()
                .any(|diagnostic| diagnostic.code == code),
            "invalid literal {text:?} did not report {code}: {:?}",
            lexed.diagnostics()
        );
    }
}

#[test]
fn bounded_raw_bytes_never_panic_and_valid_sources_are_deterministic() {
    let mut state = 0x6a09_e667_f3bc_c909_u64;
    for case in 0..4096 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let length = (state as usize) & 0xff;
        let mut bytes = Vec::with_capacity(length);
        for index in 0..length {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let byte = if case % 4 == 0 {
                const VALID_ASCII: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789_ \t\n/*\"'\\+-";
                VALID_ASCII[(state as usize + index) % VALID_ASCII.len()]
            } else {
                state as u8
            };
            bytes.push(byte);
        }

        panic::catch_unwind(|| {
            let source = SourceText::new(bytes.clone());
            assert_eq!(source.bytes(), bytes);
            if source.is_accepted() {
                let first = lex(&source, LexLimits::new(512)).unwrap();
                let second = lex(&source, LexLimits::new(512)).unwrap();
                assert_eq!(first, second);
                assert_reconstructs(&source, &first);
            }
        })
        .unwrap_or_else(|_| panic!("raw-byte case {case} panicked"));
    }
}
