//! Compare the ANVL scanner with both the frozen lexical cases and the Rust bootstrap.
//! Value normalization is a later phase. This checks the lossless stream and diagnostic spans.
#![cfg(feature = "cli")]

use anvl_elaborate::{
    Compilation, CompilationLimits, compile_source_with_admission_and_compilation_limits,
};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth, ValidatedValue,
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
    // Leave the file entry usable with --input. The test entry also exercises smaller byte limits.
    let src = include_str!("../../../examples/bootstrap/lexer.anvl").replacen(
        "fn main(",
        "fn file_entry(",
        1,
    );
    let program = [
        &src,
        "fn main(src: text, limit: usize) -> text !{alloc, panic} {
            if limit == 65536_usize { file_entry(src) } else { lex(src, limit) }
        }",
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
    stream.to_string()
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

#[test]
#[ignore = "whole-source scan in two interpreters, run in release mode with --include-ignored"]
fn scanner_reads_its_own_source() {
    let src = include_str!("../../../examples/bootstrap/lexer.anvl");
    // The interpreters charge cumulative bytes across repeated uses of the input and output.
    let limits = MachineLimits::generous()
        .with_transitions(1_000_000_000)
        .with_value_bytes(usize::try_from(256_000_000_000_u64).unwrap_or(usize::MAX))
        .with_value_elements(1_000_000_000)
        .with_allocator_requests(2_000_000)
        .with_heap_objects(1_000_000)
        .with_trace_events(1_000_000);
    let output = run_with_limits(&scanner(), src, 65536, limits);
    assert!(compare_output(src, 65536, &output).diagnostics.is_empty());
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
        let hex = fixture["input_hex"].as_str().unwrap();
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let src = String::from_utf8(bytes).unwrap();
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
fn scanner_recognizes_every_registered_spelling() {
    let compiled = scanner();
    let spellings = anvl_spec::TOKEN_KINDS
        .iter()
        .filter_map(|k| k.spelling())
        .collect::<Vec<_>>();
    for chunk in spellings.chunks(12) {
        compare(&compiled, &chunk.join(" "), 65536);
    }
}
