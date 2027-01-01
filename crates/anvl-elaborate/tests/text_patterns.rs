use anvl_elaborate::{
    CompilationDiagnostic, CompilationLimits, compile_source_with_admission,
    compile_source_with_profile,
};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn run_i64(source: &str, expected: i64) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget)
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
        let input = MachineInput::from_typed(
            vec![],
            [],
            [],
            MachineLimits::generous(),
            compiled.program.nominal_context().unwrap(),
            compiled.program.entry(),
            target,
            &mut budget,
        )
        .unwrap()
        .with_sufficient_resources();
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(reference, ssa, "{source}");
        assert!(reference.complete(), "{source}: {reference:?}");
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(RuntimeValue::Signed {
                width: IntegerWidth::W64,
                value: i128::from(expected),
            })),
            "{source}"
        );
    }
}

fn reject_code(source: &str) -> CompilationDiagnostic {
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
    let mut diagnostic = None;
    let err = compile_source_with_profile(
        source.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget,
        CompilationLimits::ordinary_programs(),
        &mut diagnostic,
    )
    .err()
    .unwrap_or_else(|| panic!("expected rejection: {source}"));
    diagnostic.unwrap_or_else(|| panic!("missing diagnostic for {source}: {err:?}"))
}

#[test]
fn matches_text_literals_directly_including_report_escapes_and_unicode() {
    run_i64(
        include_str!("../../../examples/basics/app_feedback/reports/text_pattern.anvl"),
        12,
    );
    run_i64(
        r#"module main;
        fn classify(word: text) -> i64 !{} {
            match word {
                /* leading comment */ "" => 1,
                "a\nb" => 2,
                "café" => 3,
                "hi\"there" => 4,
                _ => 9,
            }
        }
        fn main() -> i64 !{alloc, panic} {
            let built = text::concat("ca", "fé");
            classify("") * 1000
                + classify("a\nb") * 100
                + classify(built) * 10
                + classify("hi\"there")
                + classify("other") * 10000
        }"#,
        91234,
    );
}

#[test]
fn matches_text_literals_nested_in_aggregates_boxes_guards_and_consuming_match() {
    run_i64(
        r#"module main;
        struct Entry { key: text, value: i64, }
        enum Msg { Empty, Pair(text, i64), Named { tag: text, n: i64, }, }
        fn score(m: Msg) -> i64 !{panic} {
            match m {
                Msg::Pair("add", x) if x > 0 => x + 10,
                Msg::Pair("add", x) => x,
                Msg::Named { tag: "mul", n } => n * 3,
                Msg::Named { tag: "zero", .. } => 0,
                _ => -1,
            }
        }
        fn main() -> i64 !{alloc, panic} {
            let e = Entry { key: text::concat("o", "k"), value: 5 };
            let a = match e {
                Entry { key: "no", value } => value,
                Entry { key: "ok", value } => value + 2,
                Entry { key: _, value } => value * 10,
            };
            let b = score(Msg::Pair(text::concat("a", "dd"), 4));
            let c = score(Msg::Pair("add", -2));
            let d = score(Msg::Named { tag: "mul", n: 6 });
            let held = box(text::concat("he", "llo"));
            let u: i64 = match unbox(held) {
                "hello" => 100,
                _ => 0,
            };
            let owned = text::concat("g", "o");
            let taken = match take owned {
                "go" => 200,
                other => i64::saturating_from(text::byte_len(other)),
            };
            a + b + c + d + u + taken
        }"#,
        7 + 14 - 2 + 18 + 100 + 200,
    );
}

#[test]
fn rejects_non_exhaustive_duplicate_and_refutable_text_patterns() {
    let missing =
        reject_code(r#"module main; fn main(s: text) -> i64 !{} { match s { "a" => 1, } }"#);
    assert_eq!(missing.code, "T3020");

    let duplicate = reject_code(
        r#"module main; fn main(s: text) -> i64 !{} { match s { "a" => 1, "a" => 2, _ => 0, } }"#,
    );
    assert_eq!(duplicate.code, "T3021");

    let refutable_let =
        reject_code(r#"module main; fn main(s: text) -> i64 !{} { let "a" = s; 1 }"#);
    assert_eq!(refutable_let.code, "T3020");
}
