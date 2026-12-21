//! Compare the ANVL scanner with both the frozen lexical cases and the Rust bootstrap.
//! Check byte boundaries, normalized payloads, and completed syntax nodes separately.
#![cfg(feature = "cli")]

#[path = "../examples/support/bootstrap.rs"]
mod bootstrap;

use anvl_elaborate::{
    Compilation, CompilationLimits, compile_source_with_admission_and_compilation_limits,
};
use anvl_runtime::{
    AllocationOperation, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome,
    RuntimeValue, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_syntax::{LexLimits, LexicalKind, SourceText, lex};
use anvl_type::CanonicalType;
use std::path::Path;

const TARGET: TargetPointerWidth = TargetPointerWidth::W64;

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap())
}

fn scanner() -> Compilation {
    // A second argument exercises smaller byte limits without changing the file entry.
    let mut src = bootstrap::program("scan").replacen("fn main(", "fn file_entry(", 1);
    src.push_str(
        "\nfn main(src: text, limit: usize) -> text !{alloc, panic} {
            if limit == 65536_usize { file_entry(src) } else { lex(src, limit) }
        }",
    );
    compile(&src)
}

fn compile(src: &str) -> Compilation {
    let program = [
        src,
        include_str!("../../../library/vec.anvl"),
        include_str!("../../../library/map.anvl"),
        include_str!("../../../library/string_builder.anvl"),
    ]
    .join("\n");
    compile_source_with_admission_and_compilation_limits(
        program.as_bytes(),
        TARGET,
        &mut budget(),
        CompilationLimits::ordinary_programs(),
    )
    .unwrap()
}

fn run(compiled: &Compilation, src: &str, limit: usize) -> String {
    run_with_limits(
        compiled,
        src,
        limit,
        MachineLimits::generous()
            .with_transitions(20_000_000)
            .with_value_bytes(512_000_000)
            .with_value_elements(20_000_000),
    )
}

fn run_with_limits(
    compiled: &Compilation,
    src: &str,
    limit: usize,
    limits: MachineLimits,
) -> String {
    measure(compiled, src, limit, limits).0
}

#[derive(Debug)]
struct Allocations {
    requests: usize,
    boxes: usize,
    text_bytes: u64,
}

fn measure(
    compiled: &Compilation,
    src: &str,
    limit: usize,
    limits: MachineLimits,
) -> (String, Allocations) {
    let ctx = compiled.program.nominal_context().unwrap();
    let entry = compiled.program.entry();
    let CanonicalType::Function { parameters, .. } = ctx.function_type(entry).unwrap() else {
        panic!()
    };
    let mut budget = budget();
    let args = [
        RuntimeValue::Text(src.into()),
        RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer64,
            value: limit as u128,
        },
    ]
    .into_iter()
    .zip(parameters)
    .map(|(value, param)| {
        ValidatedValue::from_untyped(value, param.ty.clone(), ctx.clone(), TARGET, &mut budget)
            .unwrap()
    })
    .collect();
    let input = MachineInput::from_typed(args, [], [], limits, ctx, entry, TARGET, &mut budget)
        .unwrap()
        .with_sufficient_resources();
    let result = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
        .unwrap()
        .run()
        .semantic_observation();
    let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
        .unwrap()
        .run();
    assert_eq!(result, ssa, "{src:?}");
    assert!(result.complete(), "{src:?}: {result:?}");
    let Some(Outcome::Return(RuntimeValue::Text(stream))) = result.outcome() else {
        panic!(
            "unexpected scanner result for {src:?}: {:?}",
            result.outcome()
        );
    };
    // Language-level requests, independent of the backing host allocator.
    let mut costs = Allocations {
        requests: result.allocation_events().len(),
        boxes: 0,
        text_bytes: 0,
    };
    for event in result.allocation_events() {
        let request = event.request();
        match request.operation() {
            AllocationOperation::Box | AllocationOperation::TryBox => costs.boxes += 1,
            _ => costs.text_bytes += request.logical_extent(),
        }
    }
    (stream.to_string(), costs)
}

#[test]
fn builder_allocation_budget() {
    let compiled = compile(
        r#"module main;
        fn main(src: text, tail: usize) -> text !{alloc, panic} {
            var out = builder_new();
            var i = 0_usize;
            while i < text::byte_len(src) {
                out = builder_append_owned(take out, "λ");
                out = builder_append(take out, "");
                out = builder_append(take out, "ab");
                out = builder_append_owned(take out, "cd");
                out = builder_append(take out, "🦀");
                i = i + 1_usize;
            };
            assert(builder_byte_len(out) == i * 10_usize);
            if tail > 0_usize { out = builder_append(take out, "x"); };
            if tail > 1_usize { out = builder_append_owned(take out, "y"); };
            if tail > 2_usize { out = builder_append(take out, "z"); };
            assert(builder_byte_len(out) == i * 10_usize + tail);
            builder_finish(take out)
        }"#,
    );
    // Finish with each possible combination of the two pending slots.
    for n in [0, 1, 3, 7] {
        for tail in 0..=3 {
            let expected = "λabcd🦀".repeat(n) + &"xyz"[..tail];
            assert_eq!(run(&compiled, &"x".repeat(n), tail), expected);
        }
    }
    let (output, costs) = measure(&compiled, &"x".repeat(16), 0, whole_source_limits());
    assert_eq!(output, "λabcd🦀".repeat(16));
    // 64 nonempty fragments. No clones for the borrowed second halves,
    // at most one box per four fragments, six levels of balanced joins.
    assert!(
        costs.boxes <= 16 && costs.requests <= 79 && costs.text_bytes <= 960,
        "{costs:?}"
    );
}

#[test]
fn short_token_records_avoid_intermediate_allocations() {
    let compiled = scanner();
    let src = "x ".repeat(64);
    let (output, costs) = measure(&compiled, &src, 65536, whole_source_limits());
    let records = "token identifier 1\ntrivia horizontal_whitespace 1\n".repeat(64);
    assert_eq!(output, format!("{records}token eof 0"));
    // 128 joins including EOF, no boxed chunks. Seven full levels plus EOF.
    assert!(
        costs.boxes == 0 && costs.requests <= 128 && costs.text_bytes <= 25_611,
        "{costs:?}"
    );
}

#[test]
#[ignore = "whole-source allocation profile in two interpreters, run in release mode"]
fn frontend_allocation_budgets() {
    // Leave room for small changes to these examples. Before batching,
    // requests were 331/4366, 179/2921 and 237/3671 respectively.
    for (mode, quickstart, calculator) in [
        ("scan", 220, 2900),
        ("values", 120, 1950),
        ("parse", 160, 2450),
    ] {
        let compiled = compile(&bootstrap::program(mode));
        for (name, src, ceiling) in [
            (
                "quickstart",
                include_str!("../../../examples/quickstart.anvl"),
                quickstart,
            ),
            (
                "calculator",
                include_str!("../../../examples/calculator.anvl"),
                calculator,
            ),
        ] {
            let (output, costs) = measure(&compiled, src, 65536, whole_source_limits());
            assert_eq!(output, bootstrap::reference(mode, src).unwrap());
            eprintln!("{mode} {name} {costs:?}");
            assert!(costs.requests <= ceiling, "{mode} {name} {costs:?}");
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Stream {
    items: Vec<String>,
    diagnostics: Vec<String>,
}

fn compare(compiled: &Compilation, src: &str, limit: usize) -> Stream {
    compare_output(src, limit, &run(compiled, src, limit))
}

fn compare_output(src: &str, limit: usize, output: &str) -> Stream {
    let mut actual = Stream {
        items: Vec::new(),
        diagnostics: Vec::new(),
    };
    let mut position = 0_usize;
    for line in output.lines() {
        let parts: Vec<_> = line.split(' ').collect();
        match parts.as_slice() {
            ["error" | "warning", _, start, end] => {
                let range = start.parse::<usize>().unwrap()..end.parse::<usize>().unwrap();
                assert!(src.get(range).is_some(), "invalid UTF-8 span {line}");
                actual.diagnostics.push(line.to_owned());
            }
            [kind @ ("token" | "trivia"), name, width] => {
                let end = position.checked_add(width.parse().unwrap()).unwrap();
                assert!(
                    src.get(position..end).is_some(),
                    "invalid UTF-8 span {line}"
                );
                assert_eq!(position == end, *name == "eof");
                actual.items.push(format!("{kind} {name} {position} {end}"));
                position = end;
            }
            _ => panic!("unexpected record {line:?}"),
        }
    }
    assert_eq!(position, src.len());
    assert!(actual.items.len() <= src.len() + 1);
    assert_eq!(
        actual.items.last().unwrap(),
        &format!("token eof {position} {position}")
    );
    // Diagnostics may be discovered inside an unterminated literal before its outer error.
    actual.diagnostics.sort();
    let source = SourceText::new(src.as_bytes());
    let rust = lex(&source, LexLimits::new(limit)).unwrap();
    let items = rust
        .items()
        .iter()
        .map(|item| {
            let (kind, name) = match item.kind {
                LexicalKind::Token(t) => ("token", t.as_str()),
                LexicalKind::Trivia(t) => ("trivia", t.as_str()),
            };
            format!("{kind} {name} {} {}", item.span.start, item.span.end)
        })
        .collect();
    let mut diagnostics: Vec<_> = rust
        .diagnostics()
        .iter()
        .map(|d| {
            format!(
                "{} {} {} {}",
                d.severity.as_str(),
                d.code,
                d.span.start,
                d.span.end
            )
        })
        .collect();
    diagnostics.sort();
    assert_eq!(actual, Stream { items, diagnostics }, "{src:?}");
    actual
}

fn whole_source_limits() -> MachineLimits {
    // The interpreters charge cumulative bytes across repeated uses of the input and output.
    MachineLimits::generous()
        .with_transitions(1_000_000_000)
        .with_value_bytes(usize::try_from(256_000_000_000_u64).unwrap_or(usize::MAX))
        .with_value_elements(1_000_000_000)
        .with_allocator_requests(2_000_000)
        .with_heap_objects(1_000_000)
        .with_trace_events(1_000_000)
}

#[test]
#[ignore = "whole-source scan in two interpreters, run in release mode with --include-ignored"]
fn scanner_reads_its_own_source() {
    let src = include_str!("../../../examples/bootstrap/lexer.anvl");
    let output = run_with_limits(&scanner(), src, 65536, whole_source_limits());
    assert!(compare_output(src, 65536, &output).diagnostics.is_empty());
}

#[test]
#[ignore = "whole-source parses in two interpreters, run in release mode with --include-ignored"]
fn parser_reads_its_own_source_and_the_lexer() {
    let compiled = compile(&bootstrap::program("parse"));
    for src in [
        include_str!("../../../examples/bootstrap/parser.anvl"),
        include_str!("../../../examples/bootstrap/lexer.anvl"),
    ] {
        let expected = bootstrap::reference("parse", src).unwrap();
        let output = run_with_limits(&compiled, src, 65536, whole_source_limits());
        assert_eq!(output, expected);
    }
}

fn fixture_input(fixture: &serde_json::Value) -> String {
    let hex = fixture["input_hex"].as_str().unwrap();
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn scanner_matches_frozen_spans_names_and_diagnostics() {
    let compiled = scanner();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/cases/lexer");
    let mut count = 0;
    for entry in fixtures.read_dir().unwrap() {
        let path = entry.unwrap().path();
        if !path.extension().is_some_and(|ext| ext == "json") {
            continue;
        }
        let fixture: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let src = fixture_input(&fixture);
        let limit = fixture["max_source_bytes"].as_u64().unwrap() as usize;
        let actual = compare(&compiled, &src, limit);
        let expected = &fixture["expected"];
        let records = |field: &str, kind: &str, name: &str| {
            expected[field]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    format!(
                        "{} {} {} {}",
                        v[kind].as_str().unwrap(),
                        v[name].as_str().unwrap(),
                        v["start"],
                        v["end"]
                    )
                })
                .collect::<Vec<_>>()
        };
        let mut diagnostics = records("diagnostics", "severity", "code");
        diagnostics.sort();
        assert_eq!(
            actual,
            Stream {
                items: records("items", "kind", "name"),
                diagnostics
            },
            "{path:?}"
        );
        assert_eq!(
            !actual
                .diagnostics
                .iter()
                .any(|row| row.starts_with("error L1013 ")),
            expected["complete"].as_bool().unwrap()
        );
        count += 1;
    }
    assert!(count >= 9);
}

#[test]
fn recovery_limits_and_unicode_boundaries_match_the_rust_lexer() {
    let compiled = scanner();
    for src in [
        "",
        "\0x",
        "/**/ /***/ ///\r////\r\n/*\r/*🌻*/ */",
        "é\u{301} _1 _ _\u{301} \u{10940} \u{e01ef} \u{10ffff}",
        "\u{aa}\u{ab}x\u{e01ef}\u{e01f0}",
        "'🐈' '\\u{D800}' '\\u{10FFFF}' '\\u{110000}' \"\\q\\u{a\\\" ",
        "\u{61c}\u{200e}\u{202e}\u{2069} \"\u{200f}\" // \u{2067}",
        "0XAb_Cd 1..3 1.2e-3_f64 1e+ 1__2 0b2 255_u8 256_u8 1_usize 1_f32",
        "0b1e1 0o1E7 0x1e+2 0xFF_f32 0xFF_F32 127_i8 128_i8",
        "requires_ continued continue0 ifé _\0 /* /* */",
        "340282366920938463463374607431768211455_u128 340282366920938463463374607431768211456",
        include_str!("../../../examples/quickstart.anvl"),
    ] {
        compare(&compiled, src, 65536);
    }
    assert_eq!(run(&compiled, "é", 2), "token identifier 2\ntoken eof 0");
    compare(&compiled, "é", 1);
    compare(&compiled, "é\r", 1);
    assert_eq!(run(&compiled, "\u{feff}x", 10), "error L1003 0 3");
    assert_eq!(
        run(&compiled, "\u{feff}\r", 10),
        "error L1003 0 3\nwarning L1004 3 4"
    );
}

#[test]
fn scan_report_preserves_partial_groups_and_diagnostic_order() {
    let compiled = scanner();
    // One record per byte. EOF can be the first leaf or straddle a power of two.
    for n in [0, 1, 2, 3, 4, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
        let expected = "token comma 1\n".repeat(n) + "token eof 0";
        assert_eq!(run(&compiled, &",".repeat(n), 65536), expected);
    }
    // Source warnings precede all items. Item errors immediately precede
    // their own record. Ranges and widths count original UTF-8 bytes.
    assert_eq!(
        run(&compiled, "é,\r\n@,\r", 8),
        "warning L1004 7 8\ntoken identifier 2\ntoken comma 1\ntrivia line_break 2\n\
         error L1005 5 6\ntoken error 1\ntoken comma 1\ntrivia line_break 1\ntoken eof 0"
    );
    assert_eq!(
        run(&compiled, "\"\\q\\z\r\nx", 8),
        "error L1010 1 3\nerror L1010 3 5\nerror L1008 0 5\ntoken text_literal 5\n\
         trivia line_break 2\ntoken identifier 1\ntoken eof 0"
    );
}

#[test]
fn scanner_recognizes_every_registered_spelling() {
    // Check the registry against the lexical contract before running either scanner.
    let lexical: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/lexical.json")).unwrap();
    let mut expected = std::collections::BTreeMap::new();
    for token in lexical["tokens"].as_array().unwrap() {
        if let Some(word) = token["spelling"].as_str() {
            let name = token["kind"].as_str().unwrap();
            assert!(expected.insert(word, name).is_none(), "duplicate {word}");
        }
    }
    assert_eq!(expected.len(), 65); // 28 keywords and 37 punctuation spellings.

    let sample = ["fn", "_", "::", "..", "?"];
    let mut rest = Vec::new();
    for kind in anvl_spec::TOKEN_KINDS {
        if let Some(word) = kind.spelling() {
            assert_eq!(expected.remove(word), Some(kind.as_str()), "{word}");
            if !sample.contains(&word) {
                rest.push(word);
            }
        }
    }
    assert!(expected.is_empty(), "missing spellings: {expected:?}");
    assert_eq!(rest.len(), 60);

    // Use the five-spelling batch for a literal check independent of Rust lexing.
    let compiled = scanner();
    let src = sample.join(" ");
    let report = run(&compiled, &src, 65536);
    assert_eq!(
        report,
        "token kw_fn 2\ntrivia horizontal_whitespace 1\ntoken underscore 1\n\
         trivia horizontal_whitespace 1\ntoken path_separator 2\ntrivia horizontal_whitespace 1\n\
         token dot_dot 2\ntrivia horizontal_whitespace 1\ntoken question 1\ntoken eof 0"
    );
    compare_output(&src, 65536, &report);
    for chunk in rest.chunks(12) {
        compare(&compiled, &chunk.join(" "), 65536);
    }
}

#[test]
fn normalized_values_preserve_byte_offsets_and_skip_invalid_tokens() {
    let compiled = compile(&bootstrap::program("values"));
    let values = |src| run(&compiled, src, 65536);
    // ASCII identities refer to their source span. Everything else has a
    // byte count and raw payload, including embedded newlines and NUL.
    assert_eq!(values("let x = e\u{301}"), "4 1;8 2:é");
    assert_eq!(values(r#""é" "\u{e9}""#), "0 2;5 2:é");
    assert_eq!(values("0xFF_u8"), "0 8:16 ff u8");
    assert_eq!(values("0x1_f 0_usize"), "0 7:16 1f -6 10:10 0 usize");
    assert_eq!(values("1_0.0E-2_f64"), "0 11:10.0e-2 f64");
    assert_eq!(values(r#""\0\n:" "" '#'"#), "0 3:\0\n:8 0:11 1:#");
    assert_eq!(values(r#""\q" 128_i8 ok"#), "12 2;");
    assert_eq!(values("A\u{30a}\u{301}"), "0 2:Ǻ");
    assert_eq!(values("\u{958}"), "0 6:\u{915}\u{93c}");
    assert_eq!(values("\u{1100}\u{1161}\u{11a8}"), "0 3:각");
    assert_eq!(values("a\u{305}\u{301}"), "0 5:a\u{305}\u{301}");
    for src in [
        "é e\u{301} élève K _foo _ _1 \u{105d2}\u{307} α\u{301}\u{323}",
        "Å Ångström \u{212b} A\u{30a} \u{ac00}\u{11a8} 가나",
        r#""e\u{301}" '\u{1F600}' 'x' "\t\"\'\\\r\0" /*ignored*/"#,
        r#"0b10_01_u16 0o777_usize 0xA_FF 0x0_F32 001 1.02 1E+4_f32"#,
        "1__2 0x 256_u8 127_i8 128_i8 1e+ 1_f32 3.14_i32 '\0' '' 'ab'",
        "1_i8 2_i16 3_i32 4_i64 5_i128 6_u8 7_u16 8_u32 9_u64 0_u128 1_usize",
        "a ab abc abcd abcde abcdef abcdefg abcdefgh abcdefghi abcdefghij abcdefghijk abcdefghijkl abcdefghijklm",
        "340282366920938463463374607431768211455_u128 340282366920938463463374607431768211456",
        "/* abc */ foo \"unterminated",
        include_str!("../../../examples/quickstart.anvl"),
    ] {
        assert_eq!(
            values(src),
            bootstrap::reference("values", src).unwrap(),
            "{src:?}"
        );
    }
}

#[test]
fn parser_matches_completed_nodes_and_rejects_bad_input() {
    let compiled = compile(&bootstrap::program("parse"));
    let parse = |src| run(&compiled, src, 65536);
    assert_eq!(parse(""), "source_file");
    assert_eq!(
        parse("module a;"),
        "identifier\npath\nmodule_decl\nsource_file"
    );
    assert_eq!(parse("module é"), "error 9");
    assert_eq!(parse("/*"), "error 2");
    for src in [
        "module app; use util::numbers; pub fn sum(a: u32, b: u32) -> u32 !{panic} { a + b * 2_u32 }",
        "struct A<T> { x: Option<Result<T, u8>>, } enum E { A, B(u8), }",
        "fn f(v: Option<u8>) -> u8 { match v { Option::Some(x) => x, Option::None => 0_u8, } }",
        "fn f() { var a = [0_u8; 3_usize]; a[1_usize] = 1_u8; }",
        "use a::{b, c as d,}; fn f(x: a::X) { a::b(x.y, c()); a::X { field: x } }",
        "fn f() requires a && b; { a * b + c << d & e ^ f | g < h == i && j || k }",
        include_str!("../../../examples/quickstart.anvl"),
    ] {
        let expected = bootstrap::reference("parse", src).expect("Rust must accept fixture");
        assert_eq!(parse(src), expected, "{src}");
    }
    for src in [
        "module ;",
        "fn () {}",
        "fn f(a: u8 {}",
        "fn f() { let x = ; }",
        "fn f() { 1 + }",
        "fn f() { 256_u8 }",
        "fn f() { '\\q' }",
        "fn f() {} use after;",
        "fn f() {} /*",
        "fn f() { a[0 }",
    ] {
        assert!(
            bootstrap::reference("parse", src).is_none(),
            "invalid fixture: {src}"
        );
        assert!(parse(src).starts_with("error "), "accepted {src}");
    }
    let nested = format!("fn f() {{ {}x{} }}", "(".repeat(40), ")".repeat(40));
    assert!(parse(&nested).starts_with("error "));
}

#[test]
fn parser_matches_frozen_grammar_cases() {
    let compiled = compile(&bootstrap::program("parse"));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/cases/parser");
    let mut checked = 0;
    for entry in fixtures.read_dir().unwrap() {
        let path = entry.unwrap().path();
        if !path.extension().is_some_and(|ext| ext == "json") {
            continue;
        }
        // This one deliberately exhausts Rust's operation budget on valid syntax.
        if path.file_stem().unwrap() == "budget" {
            continue;
        }
        let fixture: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let src = fixture_input(&fixture);
        let expected = &fixture["expected"];
        let result = run_with_limits(&compiled, &src, 65536, whole_source_limits());
        assert_eq!(expected["complete"], true);
        if !expected["recovered"].as_bool().unwrap() {
            assert_eq!(
                !result.lines().any(|line| line == "typed_hole"),
                expected["build_accepted"].as_bool().unwrap(),
                "{path:?}"
            );
            assert_eq!(
                result,
                bootstrap::reference("parse", &src).unwrap(),
                "{path:?}"
            );
            for (field, required) in [("required_nodes", true), ("forbidden_nodes", false)] {
                for kind in expected[field].as_array().unwrap() {
                    assert_eq!(
                        result.lines().any(|line| line == kind.as_str().unwrap()),
                        required,
                        "{path:?}: {kind}"
                    );
                }
            }
        } else {
            assert!(result.starts_with("error "), "{path:?}: {result}");
        }
        checked += 1;
    }
    assert!(checked >= 9);
}
