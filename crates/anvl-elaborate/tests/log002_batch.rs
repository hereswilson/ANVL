//! Combined capability witnesses, not the LOG-003 parsing application.
use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn source(narrow: &str, wide: &str, bound: usize) -> String {
    format!(
        r#"module main;
struct Scan {{ count: u32, total: u64, bytes: [u8; 4], }}
fn scan(input: [u8; 4]) -> Scan !{{panic}} {{
    var copied = [0_u8, 0_u8, 0_u8, 0_u8];
    var index = 0_usize;
    var count = {narrow}_u32;
    var total = {wide}_u64;
    while index < {bound}_usize {{
        copied[index] = input[index];
        count = count + 1_u32;
        total = total + 1_u64;
        index = index + 1_usize;
    }};
    Scan {{ count, total, bytes: copied }}
}}
fn main() -> bool !{{panic}} {{
    let result = scan([123_u8, 34_u8, 125_u8, 10_u8]);
    let label = "bytes";
    result.count == 4_u32 && result.total == 4294967300_u64 &&
        result.bytes[0_usize] == 123_u8 && result.bytes[3_usize] == 10_u8 && label == "bytes"
}}"#
    )
}

#[test]
fn combined_byte_scan_record_calls_and_failure_controls() {
    // The same source seam must preserve both successful results and terminal
    // arithmetic/bounds failures. Fixture fuel is explicit, not a product default.
    for (narrow, wide, bound, panic) in [
        ("0", "4294967296", 4, None),
        ("4294967295", "4294967296", 4, Some(PanicPayload::Overflow)),
        ("0", "18446744073709551615", 4, Some(PanicPayload::Overflow)),
        ("0", "4294967296", 5, Some(PanicPayload::Bounds)),
    ] {
        let source = source(narrow, wide, bound);
        check_observation(&source, panic);
    }
}

fn check_observation(source: &str, panic: Option<PanicPayload>) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget)
            .unwrap_or_else(|error| panic!("{target:?}: {error:?}\n{source}"));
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
        .unwrap();
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(reference, ssa);
        assert!(reference.complete());
        assert_eq!(reference.invalid(), None);
        assert_eq!(reference.limit(), None);
        if let Some(expected) = &panic {
            assert!(
                matches!(reference.outcome(), Some(Outcome::Panic(info)) if info.payload() == expected)
            );
        } else {
            assert_eq!(
                reference.outcome(),
                Some(&Outcome::Return(RuntimeValue::Bool(true)))
            );
        }
    }
}

#[test]
fn short_circuit_preserves_affine_environment_on_both_edges_and_rhs_panic() {
    for (operator, left, executes_rhs) in [
        ("&&", "false", false),
        ("&&", "true", true),
        ("||", "true", false),
        ("||", "false", true),
    ] {
        for panics in [false, true] {
            let rhs = if panics {
                "1_u8 / 0_u8 == 0_u8"
            } else {
                "label == \"alive\""
            };
            let source = format!(
                r#"module main; fn main() -> bool !{{panic}} {{ let label = "alive"; let tested = {left} {operator} ({rhs}); label == "alive" }}"#
            );
            check_observation(
                &source,
                (executes_rhs && panics).then_some(PanicPayload::DivideByZero),
            );
        }
    }
}

#[test]
fn combined_scan_rejects_malformed_and_read_only_mutations() {
    let valid = source("0", "4294967296", 4);
    for invalid in [
        valid.replace("var copied =", "let copied ="),
        valid.replace("copied[index] = input[index];", "input[index] = 0_u8;"),
        valid.replace("bytes: copied", "bytes: true"),
        valid.replace("index < 4_usize", "index < ;"),
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let mut budget =
                AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
            let error = compile_source_with_admission(invalid.as_bytes(), target, &mut budget)
                .err()
                .expect("invalid source accepted");
            let anvl_elaborate::CheckedCompilationError::Source(error) = error else {
                panic!("expected front-end rejection: {error:?}")
            };
            assert!(
                error.starts_with("program rejected:") || error.starts_with("source rejected:"),
                "{error}"
            );
        }
    }
}

#[test]
fn record_signature_support_executes_public_records_and_keeps_generic_boundary() {
    check_observation(
        "module main; struct Label { value:text, } fn inspect(take value:Label)->bool !{} { true } fn main()->bool !{} { inspect(Label { value:\"owned\" }) }",
        None,
    );
    check_observation(
        "module main; pub struct Row { value:u32, } fn main()->bool !{} { let row=Row { value:7_u32, }; row.value==7_u32 }",
        None,
    );
    for (source, reason) in [(
        "module main; struct Holder<T> { value: T, } fn inspect(value: Holder<u32>) -> bool !{} { true } fn main() -> bool !{} { true }",
        "signature",
    )] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let mut budget =
                AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
            let error = compile_source_with_admission(source.as_bytes(), target, &mut budget)
                .err()
                .expect("unsupported signature accepted");
            let anvl_elaborate::CheckedCompilationError::Source(error) = error else {
                panic!("expected source-subset rejection: {error:?}")
            };
            assert!(
                error.contains(&format!("Unsupported(\"{reason}\")")),
                "{error}"
            );
        }
    }
}
