//! Compare the ANVL scanner with both the frozen lexical cases and the Rust bootstrap.
//! Check byte boundaries, normalized payloads, and completed syntax nodes separately.
#![cfg(feature = "cli")]

#[path = "../examples/support/bootstrap.rs"]
mod bootstrap;
#[path = "support/bootstrap_names.rs"]
mod bootstrap_names;
#[path = "support/bootstrap_program.rs"]
mod bootstrap_program;
#[path = "support/bootstrap_resolve.rs"]
mod bootstrap_resolve;
#[path = "support/bootstrap_types.rs"]
mod bootstrap_types;
#[path = "support/scan_cost.rs"]
mod scan_cost;

use anvl_elaborate::{
    Compilation, CompilationLimits, ModuleSource, compile_modules_for_process_exit_with_workers,
    compile_source_with_admission_and_compilation_limits,
};
use anvl_runtime::{
    AllocationOperation, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome,
    ReferenceCostPolicy::LentOnceV3, RuntimeValue, TargetPointerWidth, ValidatedValue,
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

const LEXER: ModuleSource = ModuleSource {
    path: "lexer",
    bytes: include_bytes!("../../../examples/bootstrap/lexer.anvl"),
};
const PARSER: ModuleSource = ModuleSource {
    path: "parser",
    bytes: include_bytes!("../../../examples/bootstrap/parser.anvl"),
};
const LITERALS: ModuleSource = ModuleSource {
    path: "literals",
    bytes: include_bytes!("../../../examples/bootstrap/literals.anvl"),
};
const NFC: ModuleSource = ModuleSource {
    path: "nfc",
    bytes: include_bytes!("../../../examples/bootstrap/nfc.anvl"),
};
const BUILDER: ModuleSource = ModuleSource {
    path: "string_builder",
    bytes: include_bytes!("../../../library/string_builder.anvl"),
};
const RECOVER: &[u8] = include_bytes!("../../../examples/bootstrap/recover.anvl");
const PLACES: &[u8] = include_bytes!("../../../examples/bootstrap/places.anvl");
const NAMES: &[u8] = include_bytes!("../../../examples/bootstrap/names.anvl");
const VALUES: &[u8] = include_bytes!("../../../examples/bootstrap/values.anvl");

/// Compile from separate files, as `--module` supplies them to the CLI.
fn compile_files(mode: &str) -> Compilation<()> {
    let (main, modules): (&[u8], &[ModuleSource]) = match mode {
        "scan" => (LEXER.bytes, &[BUILDER]),
        "parse" => (PARSER.bytes, &[LEXER, BUILDER]),
        "recover" => (RECOVER, &[PARSER, LEXER, BUILDER]),
        "parse_places" => (PLACES, &[PARSER, LEXER, BUILDER]),
        "values" => (VALUES, &[LEXER, LITERALS, NFC, BUILDER]),
        _ => panic!("unknown mode {mode}"),
    };
    compile_modules_for_process_exit_with_workers(
        main,
        modules,
        TARGET,
        &mut budget(),
        &mut None,
        std::num::NonZeroUsize::MIN,
    )
    .unwrap()
}

fn run<S>(compiled: &Compilation<S>, src: &str, limit: usize) -> String {
    // SSA counts the two tables again in every function that they are lent to.
    run_with_limits(
        compiled,
        src,
        limit,
        MachineLimits::generous()
            .with_transitions(20_000_000)
            .with_value_bytes(2_000_000_000)
            .with_value_elements(500_000_000),
    )
}

fn run_with_limits<S>(
    compiled: &Compilation<S>,
    src: &str,
    limit: usize,
    limits: MachineLimits,
) -> String {
    measure(compiled, src, limit, limits).0
}

#[derive(Debug, Default)]
struct InterpreterCosts {
    transitions: u64,
    requests: usize,
    boxes: usize,
    text_bytes: u64,
}

fn measure<S>(
    compiled: &Compilation<S>,
    src: &str,
    limit: usize,
    limits: MachineLimits,
) -> (String, InterpreterCosts) {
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
    // The tables of tokens and nodes are lent to every function of the parser.
    let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
        .unwrap()
        .with_cost_policy(LentOnceV3)
        .run();
    let transitions = direct.audit().transitions();
    let result = direct.into_semantic_observation();
    let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
        .unwrap()
        .with_cost_policy(LentOnceV3)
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
    let mut costs = InterpreterCosts {
        transitions,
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
                builder_append_owned(inout out, "λ");
                builder_append(inout out, "");
                builder_append(inout out, "ab");
                builder_append_owned(inout out, "cd");
                builder_append(inout out, "🦀");
                i = i + 1_usize;
            };
            assert(builder_byte_len(out) == i * 10_usize);
            if tail > 0_usize { builder_append(inout out, "x"); };
            if tail > 1_usize { builder_append_owned(inout out, "y"); };
            if tail > 2_usize { builder_append(inout out, "z"); };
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
    // Leave room for small changes to these examples. Before batching, requests for
    // scan and values were 331/4366 and 179/2921. Parsing allocates nothing. Its
    // requests come from printing, one for each node but the last.
    for (mode, quickstart, calculator) in [
        ("scan", 220, 2900),
        ("values", 120, 1950),
        ("parse", 210, 3150),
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
#[ignore = "parser growth diagnostic in both interpreters, run in release mode"]
fn parser_cost_growth() {
    let parser = compile(&bootstrap::program("parse"));
    let recovery = compile(&bootstrap::program("recover"));
    // Hand-derived postorder for a nullary function returning an integer literal.
    let literal = concat!(
        "integer_literal\nliteral\nprimary\npostfix\nunary\nmultiplicative\nadditive\n",
        "shift\nbit_and\nbit_xor\nbit_or\ncomparison\nequality\nlogical_and\n",
        "logical_or\nexpression\n",
    );
    let end = "block\nfunction_decl\nitem\n";
    let item = format!("identifier\nidentifier\npath\nprimary_type\ntype\n{literal}{end}");
    let check = |program: &Compilation, mode, src: &str, expected: &str| {
        assert_eq!(bootstrap::reference(mode, src).unwrap(), expected);
        let (out, costs) = measure(program, src, 65_536, whole_source_limits());
        assert_eq!(out, expected);
        costs
    };
    let mut oversized = Vec::new();
    for (case, trivia) in [("plain", ""), ("unicode", "// π\n")] {
        let mut src = String::new();
        let mut nodes = String::new();
        let mut single = Vec::new();
        let mut repeated = Vec::new();
        let mut total = InterpreterCosts::default();
        for n in 1..=32 {
            src.push_str(&format!("{trivia}fn f{n:02}() -> u8 {{ 1_u8 }}\n"));
            nodes.push_str(&item);
            let costs = check(&parser, "parse", &src, &format!("{nodes}source_file"));
            // Fault: parse every complete prefix and keep only the last tree.
            // Each prefix is measured once, including its own startup and EOF.
            total.transitions += costs.transitions;
            total.requests += costs.requests;
            total.boxes += costs.boxes;
            total.text_bytes += costs.text_bytes;
            if matches!(n, 8 | 16 | 32) {
                single.push(costs.transitions);
                repeated.push(total.transitions);
                eprintln!(
                    "{case} functions={n} bytes={} single={costs:?} all_prefixes={total:?}",
                    src.len()
                );
            } else if n != 23 {
                continue;
            }

            // Same source length and token positions after '='. Compare only
            // within recovery mode, including the diagnostic and its output.
            let keyword = if n == 23 { "var" } else { "let" };
            let tree = format!(
                "{nodes}identifier\npattern\n{literal}{keyword}_statement\nstatement\n{end}source_file"
            );
            let [clean, missing] = [("clean", "_"), ("missing", " ")].map(|(label, pattern)| {
                let input = format!("{src}fn g() {{ {keyword} {pattern} = 1_u8; }}");
                let at = src.len() + 15;
                assert_eq!(&input[at..=at], "=");
                let header = if label == "missing" {
                    format!(
                        "P1101 {at} {at} expected underscore found assign {at} {}\n",
                        at + 1
                    )
                } else {
                    String::new()
                };
                let suffix = check(&recovery, "recover", &input, &format!("{header}{tree}"));
                eprintln!(
                    "{case} functions={n} {keyword} suffix={label} bytes={} {suffix:?}",
                    input.len()
                );
                suffix
            });
            // Allow one extra tree for the combined result, plus 512 bytes
            // for formatting the short header. A second tree cannot fit.
            if missing.text_bytes > clean.text_bytes + tree.len() as u64 + 512 {
                oversized.push((case, n, tree.len(), clean.text_bytes, missing.text_bytes));
            }
        }
        for (path, samples, expected) in
            [("single", single, false), ("all_prefixes", repeated, true)]
        {
            // A finite signal, not a complexity bound or a timing threshold.
            assert_eq!(samples.len(), 3);
            let warning = samples.windows(2).all(|w| w[1] > 3 * w[0]);
            eprintln!(
                "{case} path={path} transitions={samples:?} both_doublings_over_3x={warning}"
            );
            assert_eq!(warning, expected, "{case} path={path}");
        }
    }
    assert!(oversized.is_empty(), "excess recovery text: {oversized:?}");
}

#[test]
#[ignore = "large declaration edits in both interpreters, run in release mode"]
fn const_edit_cost_growth() {
    let scan = scanner();
    let recover = compile(&bootstrap::program("recover"));
    // One scalar plus three digits per distinct name. Vary only that scalar.
    for (prefix, width) in [('x', 4), ('π', 5)] {
        let mut previous: Option<Vec<InterpreterCosts>> = None;
        for n in [128, 256, 512] {
            let mut src = (1..=n)
                .map(|i| format!("const {prefix}{i:03}: u8 = 1_u8;"))
                .collect::<Vec<_>>()
                .join("\n");
            let token = format!(
                "token kw_const 5\ntrivia horizontal_whitespace 1\ntoken identifier {width}\n\
                 token colon 1\ntrivia horizontal_whitespace 1\ntoken identifier 2\n\
                 trivia horizontal_whitespace 1\ntoken assign 1\ntrivia horizontal_whitespace 1\n\
                 token integer_literal 4\n"
            );
            let tokens = format!("{token}token semicolon 1\ntrivia line_break 1\n").repeat(n - 1);
            let tree = format!("{}source_file", CONST_ITEM.repeat(n));
            assert_eq!(src.pop(), Some(';'));
            let at = (19 + width) * n - 2;
            assert_eq!(src.len(), at);
            let mut samples = Vec::new();
            for (edit, semi, header) in [
                (
                    "omit",
                    "",
                    format!("P1101 {at} {at} expected semicolon found eof {at} {at}\n"),
                ),
                ("repair", "token semicolon 1\n", String::new()),
            ] {
                if edit == "repair" {
                    src.push(';');
                }
                for (program, mode, expected) in [
                    (&scan, "scan", format!("{tokens}{token}{semi}token eof 0")),
                    (&recover, "recover", format!("{header}{tree}")),
                ] {
                    assert_eq!(bootstrap::reference(mode, &src).unwrap(), expected);
                    let (actual, cost) = measure(program, &src, 65_536, whole_source_limits());
                    assert_eq!(actual.len(), expected.len());
                    assert_eq!(actual, expected);
                    eprintln!(
                        "const {prefix} {n} {edit} {mode} bytes={} {cost:?}",
                        src.len()
                    );
                    samples.push(cost);
                }
            }
            if let Some(prior) = previous {
                assert_eq!(samples.len(), 4);
                for (a, b) in std::iter::zip(prior, &samples) {
                    assert!(
                        b.transitions <= 3 * a.transitions
                            && b.requests <= 3 * a.requests
                            && b.boxes <= 3 * a.boxes
                            && b.text_bytes <= 3 * a.text_bytes,
                        "{prefix} {n}: {a:?} -> {b:?}"
                    );
                }
            }
            previous = Some(samples);
        }
    }
}

#[test]
fn separate_files_match_rust_and_the_joined_program() {
    let source = include_str!("../../../examples/quickstart.anvl");
    let missing = "module main;\nfn main() -> u8 { let  = 1_u8; 2_u8 }\n";
    for (mode, src) in [
        ("scan", source),
        ("values", source),
        ("parse", source),
        ("parse_places", source),
        ("recover", source),
        ("recover", missing),
    ] {
        let output = run(&compile_files(mode), src, 65_536);
        assert_eq!(output, bootstrap::reference(mode, src).unwrap(), "{mode}");
        let joined = run(&compile(&bootstrap::program(mode)), src, 65_536);
        assert_eq!(output, joined, "{mode}");
    }
    assert_eq!(
        run(&compile_files("parse"), missing, 65_536),
        run(&compile(&bootstrap::program("parse")), missing, 65_536)
    );
}

#[test]
#[ignore = "whole-source parses in two interpreters, run in release mode with --include-ignored"]
fn parser_reads_every_file_of_its_own_program() {
    // Each file has its own 65,536-byte input limit, so the program can grow
    // past what one joined source allows.
    // The names come from the same tree as the places before them.
    let compiled = compile_files("parse_places");
    for (name, bytes) in [PARSER, LEXER, BUILDER, LITERALS, NFC]
        .map(|module| (module.path, module.bytes))
        .into_iter()
        .chain([("recover", RECOVER), ("values", VALUES)])
    {
        let src = std::str::from_utf8(bytes).unwrap();
        let expected = bootstrap::reference("parse_places", src)
            .expect("complete Rust parse without recovery");
        let (output, costs) = measure(&compiled, src, 65_536, whole_source_limits());
        assert_eq!(output, expected, "{name}");
        eprintln!(
            "{name}: {} bytes, {} nodes, {costs:?}",
            src.len(),
            output.lines().count()
        );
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
fn unicode_identifier_edges_match_the_rust_scanner() {
    let compiled = scanner();
    let src = "a\u{80} \u{a9}\u{aa}\u{ab} \u{b7}x a\u{b7} \u{300} x\u{300} \u{3b1} \u{10940} x\u{e0100} x\u{e01ef}\u{e01f0} \u{10ffff}".repeat(8);
    let start = std::time::Instant::now();
    let (output, costs) = measure(&compiled, &src, 65536, whole_source_limits());
    eprintln!(
        "Unicode {} bytes: {:?}, {costs:?}",
        src.len(),
        start.elapsed()
    );
    let stream = compare_output(&src, 65536, &output);
    assert!(!stream.diagnostics.is_empty());
    // ASCII x plus either endpoint of the supplementary variation selectors.
    assert_eq!(
        output
            .lines()
            .filter(|s| *s == "token identifier 5")
            .count(),
        16
    );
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
        "0x1_f32 0xE_f64_u32 0b1_f32 0o7_f64 0x_f32 0xf32 2_f64",
        "3_usize+1 3_usize-1_usize 0x3_usize+1 1e+2 1E-3_f64 1_e+2 1__0_usize+1 1.5_usize-2 3usize+1",
        "\"a\\\nb 'a\\\r\nb \"\\\rb '\\\n'",
        "requires_ continued continue0 ifé _\0 /* /* */",
        "340282366920938463463374607431768211455_u128 340282366920938463463374607431768211456",
        include_str!("../../../examples/quickstart.anvl"),
    ] {
        compare(&compiled, src, 65536);
    }
    assert_eq!(run(&compiled, "é", 2), "token identifier 2\ntoken eof 0");
    compare(&compiled, "é", 1);
    compare(&compiled, "é\r", 1);
    // Section 3.1: the last letter of `_usize` starts no exponent.
    assert_eq!(
        run(&compiled, "3_usize+1", 65536),
        "token integer_literal 7\ntoken plus 1\ntoken integer_literal 1\ntoken eof 0"
    );
    // LIT-004: a backslash does not carry a literal past its line.
    assert_eq!(
        run(&compiled, "\"a\\\r\nb", 65536),
        "error L1010 2 3\nerror L1008 0 3\ntoken text_literal 3\n\
         trivia line_break 2\ntoken identifier 1\ntoken eof 0"
    );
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
    assert_eq!(expected.len(), 67); // 30 keywords and 37 punctuation spellings.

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
    assert_eq!(rest.len(), 62);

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
    assert_eq!(values("0x1_f32"), "0 9:16 1f32 -");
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
fn a_tree_is_at_most_256_nodes_deep() {
    let alias = |n| format!("type X={}u8{};", "[".repeat(n), ";1]".repeat(n));
    let tree = |n| {
        format!(
            "identifier\nidentifier\npath\nprimary_type\ntype\n{}type_alias\nitem\nsource_file",
            "integer_literal\narray_type\nprimary_type\ntype\n".repeat(n)
        )
    };
    // The file, the item and the alias are three nodes, `u8` is four, and each bracket adds three:
    // 3 + 4 + 3 * 83 = 256.
    let (fits, exceeds) = (alias(83), alias(84));
    // The innermost bracket is the one before `u8`.
    assert_eq!(&exceeds[90..93], "[u8");
    for mode in ["parse", "recover"] {
        let parser = compile(&bootstrap::program(mode));
        assert_eq!(bootstrap::reference(mode, &fits).unwrap(), tree(83));
        assert_eq!(run(&parser, &fits, 65536), tree(83));
        assert_eq!(run(&parser, &exceeds, 65536), "CLI0001 90 91");
        // 256 types can be open at once. The next one does not fit there.
        assert_eq!(run(&parser, &alias(256), 65536), "error 265");
        assert_eq!(run(&parser, &alias(255), 65536), "CLI0001 261 262");
    }
}

const CONST_ITEM: &str = concat!(
    "identifier\nidentifier\npath\nprimary_type\ntype\ninteger_literal\nliteral\n",
    "primary\npostfix\nunary\nmultiplicative\nadditive\nshift\nbit_and\nbit_xor\n",
    "bit_or\ncomparison\nequality\nlogical_and\nlogical_or\nexpression\nconst_decl\nitem\n",
);

#[test]
fn recover_only_one_const_semicolon_at_eof() {
    let strict = compile(&bootstrap::program("parse"));
    let recovery = compile(&bootstrap::program("recover"));
    let tree = format!("{CONST_ITEM}source_file");
    let declaration = "const x001: u8 = 1_u8";
    for (suffix, at) in [("", 21), ("\r\n", 23), (" /*é*/\r\n", 30)] {
        let missing = format!("{declaration}{suffix}");
        assert_eq!(missing.len(), at);
        let expected = format!("P1101 {at} {at} expected semicolon found eof {at} {at}\n{tree}");
        assert!(bootstrap::reference("parse", &missing).is_none());
        assert_eq!(run(&strict, &missing, 65536), format!("error {at}"));
        assert_eq!(run(&recovery, &missing, 65536), expected);
        assert_eq!(bootstrap::reference("recover", &missing).unwrap(), expected);
        let repaired = format!("{declaration};{suffix}");
        for (mode, compiled) in [("parse", &strict), ("recover", &recovery)] {
            assert_eq!(bootstrap::reference(mode, &repaired).unwrap(), tree);
            assert_eq!(run(compiled, &repaired, 65536), tree);
        }
    }
    for (src, end) in [
        ("const x001: u8 = 1_u8,", 22),
        ("const x001: u8 = 1_u8 const y: u8 = 2_u8;", 27),
        ("type X = u8", 11),
        ("module a", 8),
        ("const x: u8 =", 13),
        ("fn f() { let = 0; } const x: u8 = 1", 35),
    ] {
        assert!(bootstrap::reference("recover", src).is_none(), "{src}");
        assert_eq!(run(&recovery, src, 65536), format!("error {end}"), "{src}");
    }
}

#[test]
fn recover_binding_only_before_assign_and_keep_the_caller() {
    let compiled = compile(&bootstrap::program("recover"));
    let strict = compile(&bootstrap::program("parse"));
    let base = "module main;\n// π\nfn helper() -> u8 {\n    let = 0_u8;\n}\nfn main() -> u8 { helper() }\n";
    for (src, start) in [
        (base.to_owned(), 47),
        (base.replace('\n', "\r\n"), 50),
        (base.replace("let =", "let /*é*/ ="), 54),
        (base.replace("let", "var"), 47),
    ] {
        let end = start + 1;
        assert_eq!(&src[start..end], "=");
        let expected = bootstrap::reference("recover", &src).unwrap();
        let (line, nodes) = expected.split_once('\n').unwrap();
        assert_eq!(
            line,
            format!("P1101 {start} {start} expected underscore found assign {start} {end}")
        );
        assert_eq!(nodes.matches("function_decl\nitem\n").count(), 2);
        assert!(nodes.contains("call_suffix\n") && nodes.ends_with("source_file"));
        assert!(bootstrap::reference("parse", &src).is_none());
        assert_eq!(run(&strict, &src, 65536), format!("error {end}"));
        assert_eq!(run(&compiled, &src, 65536), expected);
    }
    let nested = "fn f(x: Option<Result<u8,u8>>) { let = x; }";
    assert_eq!(
        run(&compiled, nested, 65536),
        bootstrap::reference("recover", nested).unwrap()
    );
    for bad in [
        "fn f() { let",
        "fn f() { let =",
        "fn f() { let = ; }",
        "fn f() { let = 0; var = 1; }",
        "fn f() { let = 0; } fn caller( { }",
        "fn f() { let = 0; } /*",
        "fn f() { let x = ; }",
    ] {
        assert!(bootstrap::reference("recover", bad).is_none(), "{bad}");
        assert!(run(&compiled, bad, 65536).starts_with("error "), "{bad}");
    }
}

#[test]
fn parser_matches_completed_nodes_and_rejects_bad_input() {
    let compiled = compile(&bootstrap::program("parse"));
    let places = compile(&bootstrap::program("parse_places"));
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
        "fn f() { for i in 0..n { a[i] = i; }; for _ in (1)..b.c + 2 { for j in i..9 { }; }; }",
        "fn f() requires a && b; { a * b + c << d & e ^ f | g < h == i && j || k }",
        include_str!("../../../examples/quickstart.anvl"),
    ] {
        let expected = bootstrap::reference("parse", src).expect("Rust must accept fixture");
        assert_eq!(parse(src), expected, "{src}");
        // A blank or a comment belongs to the node after it, and `>>` to two nodes.
        for src in [src.to_owned(), src.replace(' ', "/* é */\n ")] {
            let expected = bootstrap::reference("parse_places", &src).unwrap();
            assert_eq!(run(&places, &src, 65536), expected, "{src}");
        }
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
        "fn f() { for i 0..3 { }; }",
        "fn f() { for i in 9 { }; }",
        "fn f() { for i in 0.. { }; }",
        "fn f() { for (a) in 0..3 { }; }",
        "fn f() { for in 0..3 { }; }",
        "fn f() { let r = 0..3; }",
        "fn f(in: u8) { }",
    ] {
        assert!(
            bootstrap::reference("parse", src).is_none(),
            "invalid fixture: {src}"
        );
        assert!(parse(src).starts_with("error "), "accepted {src}");
    }
    let nested = format!("fn f() {{ {}x{} }}", "(".repeat(40), ")".repeat(40));
    assert_eq!(parse(&nested), "CLI0001 48 49");
}

#[test]
fn the_tables_hold_the_largest_input_and_say_where_a_tree_gets_too_large() {
    let compiled = compile(&bootstrap::program("parse"));
    let parse = |src: &str| run_with_limits(&compiled, src, 65536, whole_source_limits());
    // As many tokens as bytes, the largest number there can be.
    let dense = format!("fn f(){{{}}}", ";".repeat(65_536 - 8));
    assert_eq!(dense.len(), 65_536);
    assert_eq!(parse(&dense), "error 8");
    let comment = format!("//{}", "x".repeat(65_534));
    assert_eq!(parse(&comment), "source_file");
    assert_eq!(parse(&format!("{comment}x")), "error 65537");
    // Each `a;` has 19 nodes, and `f` is the first one: 6,898 of them fit into 131,072, and
    // most of the next one. Its `;` begins behind the 7 + 2 * 6,898 + 1 bytes before it.
    let names = format!("fn f(){{{}}}", "a;".repeat(32_000));
    assert_eq!(parse(&names), "refused 13804 13805 large");
}

/// The compiler does not need a node for every level of operators.
#[test]
fn an_operand_without_an_operator_is_one_node() {
    let source = bootstrap::program("parse");
    let start = source.rfind("fn main(").unwrap();
    let compiled = compile(&format!(
        "{}fn main(src: text) -> text !{{alloc, panic}} {{
            let tokens = scan(src);
            var tree = empty_tree();
            var p = parser(tokens, false, false);
            parse_file(tokens, inout p, inout tree);
            if p.kind == Kind::Error {{ return refusal(tokens, p); }};
            var out = builder_new();
            for i in 0..p.nodes {{
                builder_append_owned(inout out, builder_decimal(u64(tree[i].depth)));
                builder_append_owned(inout out, \" \");
                builder_append_owned(inout out, syntax_line(tree[i].kind));
            }};
            builder_finish(take out)
        }}",
        &source[..start]
    ));
    let parse = |src: &str| run_with_limits(&compiled, src, 65536, whole_source_limits());
    // The depth still counts the others: `a` is in a primary and a postfix, the sign is in a
    // product, and there are 13 around `1`.
    assert_eq!(
        parse("fn f() { -a + (1); }"),
        "1 identifier
1 identifier
2 path
5 path_primary
7 unary
1 integer_literal
15 literal
16 expression
21 tuple_or_group
30 additive
31 expression
32 expression_statement
33 statement
34 block
35 function_decl
36 item
37 source_file
"
    );
}

/// The front end works in its two tables, so only printing needs memory.
#[test]
fn scanning_and_parsing_allocate_nothing() {
    let source = bootstrap::program("parse");
    let start = source.rfind("fn main(").unwrap();
    let compiled = compile(&format!(
        "{}fn main(src: text) -> text !{{alloc, panic}} {{
            let tokens = scan(src);
            var tree = empty_tree();
            var p = parser(tokens, false, true);
            parse_file(tokens, inout p, inout tree);
            if tree[p.nodes - 1].kind == Syntax::SourceFile && p.nodes > 100 {{ \"parsed\" }} else {{ \"\" }}
        }}",
        &source[..start]
    ));
    let src = include_str!("../../../examples/calculator.anvl");
    let (output, costs) = measure(&compiled, src, 65536, whole_source_limits());
    assert_eq!(output, "parsed");
    assert_eq!((costs.requests, costs.boxes, costs.text_bytes), (0, 0, 0));
}

#[test]
fn parser_matches_frozen_grammar_cases() {
    let compiled = compile(&bootstrap::program("parse"));
    let places = compile(&bootstrap::program("parse_places"));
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
            assert_eq!(
                run_with_limits(&places, &src, 65536, whole_source_limits()),
                bootstrap::reference("parse_places", &src).unwrap(),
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
