//! LR12/LR17 existing-behavior checks and Decision 0048 shift migration.
//! Literal expectations are independent of the two engines and their agreement.
use anvl_elaborate::{compile_source, compile_source_with_admission, execute_source_reference};
use anvl_runtime::{
    IntegerWidth, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}

fn byte(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    }
}

fn complete(output: StructurallyValidatedOutput) -> SemanticObservation {
    let StructurallyValidatedOutput::Complete(typed) = output else {
        panic!("expected a complete language outcome, not abort/incomplete")
    };
    let observation = typed.into_observation();
    assert!(observation.complete());
    assert!(observation.invalid().is_none());
    assert!(observation.limit().is_none());
    // This source adapter has no host or allocation transcript interface.
    assert!(observation.host_events().is_empty());
    assert!(observation.allocation_events().is_empty());
    observation
}

fn observe(source: &str, arguments: &[RuntimeValue]) -> Vec<SemanticObservation> {
    let mut observations = Vec::new();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let reference = execute_source_reference(
            source.as_bytes(),
            target,
            arguments.to_vec(),
            MachineLimits::generous(),
            &mut budget(),
            &mut budget(),
        )
        .unwrap();
        let reference = complete(reference.into_output());
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("expected function entry")
        };
        assert_eq!(arguments.len(), parameters.len());
        let values = arguments
            .iter()
            .zip(parameters)
            .map(|(value, parameter)| {
                ValidatedValue::from_untyped(
                    value.clone(),
                    parameter.ty.clone(),
                    context.clone(),
                    target,
                    &mut budget(),
                )
                .unwrap()
            })
            .collect();
        let input = MachineInput::from_typed(
            values,
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            compiled.program.entry(),
            target,
            &mut budget(),
        )
        .unwrap();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run_with_typed_output(&mut budget())
            .unwrap();
        let ssa = complete(ssa.into_output());
        assert_eq!(reference, ssa, "engine disagreement at {target:?}");
        observations.extend([reference, ssa]);
    }
    observations
}

#[test]
fn shifts_execute_fixed_width_bits_with_mixed_count_types() {
    for (expression, expected) in [
        ("128_u8 << 1_u64", 0),
        ("255_u8 << 1_u32", 254),
        ("128_u8 >> 7_u8", 1),
        ("1_u8 << (1 + 1)", 4),
    ] {
        let source = format!("module main; fn main() -> u8 !{{panic}} {{ {expression} }}");
        for observation in observe(&source, &[]) {
            assert_eq!(
                observation.outcome(),
                Some(&Outcome::Return(byte(expected))),
                "{expression}"
            );
        }
    }
}

#[test]
fn invalid_shift_count_keeps_left_to_right_side_effects() {
    let source = "module main;
fn left(inout n: u8) -> u8 !{panic} { n = n * 2_u8; 128_u8 }
fn right(inout n: u8) -> u64 !{panic} { n = n + 1_u8; 4294967296_u64 }
fn main(inout n: u8) -> u8 !{panic} { left(inout n) << right(inout n) }";
    for observation in observe(source, &[byte(10)]) {
        // Left then right is 21; reversing the operands would produce 22.
        assert_eq!(observation.inout_outputs(), [byte(21)]);
        assert!(
            matches!(observation.outcome(), Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::InvalidShift)
        );
    }
}

const CALL: &str = "module main;
fn earlier(inout x: u8) -> u8 !{panic} { x = x + 2_u8; x }
fn callee(a: u8, b: u8, inout entered: bool) -> u8 !{} { entered = true; 99_u8 }
fn main(inout value: u8, inout entered: bool) -> u8 !{panic} {
    callee(earlier(inout value), 1_u8 / 0_u8, inout entered)
}";

#[test]
fn argument_failure_keeps_earlier_updates_without_entering_callee() {
    for observation in observe(CALL, &[byte(10), RuntimeValue::Bool(false)]) {
        assert_eq!(
            observation.inout_outputs(),
            [byte(12), RuntimeValue::Bool(false)]
        );
        assert!(matches!(observation.outcome(), Some(Outcome::Panic(info))
            if info.payload() == &PanicPayload::DivideByZero));
    }
}

#[test]
fn successful_preparation_enters_callee() {
    let source = CALL.replace("1_u8 / 0_u8", "2_u8");
    for observation in observe(&source, &[byte(10), RuntimeValue::Bool(false)]) {
        assert_eq!(
            observation.inout_outputs(),
            [byte(12), RuntimeValue::Bool(true)]
        );
        assert_eq!(observation.outcome(), Some(&Outcome::Return(byte(99))));
    }
}

#[test]
#[ignore = "LR12 open execution gap: indexed inout places are unsupported; run explicitly to reproduce"]
fn place_preparation_failure_keeps_earlier_updates_without_entering_callee() {
    let source = "module main;
fn earlier(inout x: u8) -> u8 !{panic} { x = x + 2_u8; x }
fn callee(a: u8, inout slot: u8, inout entered: bool) -> u8 !{} {
    entered = true; slot = 99_u8; slot
}
fn main(inout value: u8, inout entered: bool) -> u8 !{panic} {
    var items = [4_u8, 5_u8];
    callee(earlier(inout value), inout items[2_usize], inout entered)
}";
    for observation in observe(source, &[byte(10), RuntimeValue::Bool(false)]) {
        assert_eq!(
            observation.inout_outputs(),
            [byte(12), RuntimeValue::Bool(false)]
        );
        assert!(matches!(observation.outcome(), Some(Outcome::Panic(info))
            if info.payload() == &PanicPayload::Bounds));
    }
}

#[test]
fn after_entry_panic_keeps_completed_updates_and_skips_later_work() {
    let source = "module main;
fn callee(inout x: u8, inout entered: bool) -> u8 !{panic} {
    entered = true; x = x + 2_u8; 1_u8 / 0_u8
}
fn main(inout value: u8, inout entered: bool) -> u8 !{panic} {
    callee(inout value, inout entered); value = 99_u8; value
}";
    for observation in observe(source, &[byte(10), RuntimeValue::Bool(false)]) {
        assert_eq!(
            observation.inout_outputs(),
            [byte(12), RuntimeValue::Bool(true)]
        );
        assert!(matches!(observation.outcome(), Some(Outcome::Panic(info))
            if info.payload() == &PanicPayload::DivideByZero));
    }
}

#[test]
fn omitted_and_explicit_unit_signatures_return_unit_with_the_same_updates() {
    let omitted = "module main;
fn touch(inout x: u8) !{} { x = 42_u8; }
fn main(inout value: u8) !{} { touch(inout value) }";
    let explicit = omitted.replace(") !{}", ") -> unit !{}");
    let implicit_observations = observe(omitted, &[byte(7)]);
    let explicit_observations = observe(&explicit, &[byte(7)]);
    for observation in implicit_observations.iter().chain(&explicit_observations) {
        assert_eq!(
            observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unit))
        );
        assert_eq!(observation.inout_outputs(), [byte(42)]);
    }
    assert_eq!(implicit_observations, explicit_observations);
}

#[test]
fn unit_results_preserve_empty_statement_and_branch_bodies() {
    for annotation in ["", " -> unit"] {
        for body in ["", "42_u8;", "if true {} else {}", "if false {} else {}"] {
            let source = format!("module main; fn main(){annotation} !{{}} {{ {body} }}");
            for observation in observe(&source, &[]) {
                assert_eq!(
                    observation.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Unit)),
                    "{source}"
                );
                assert!(observation.inout_outputs().is_empty());
            }
        }
    }
}

#[test]
fn unit_calls_keep_ordered_updates_and_stop_after_panic() {
    for annotation in ["", " -> unit"] {
        let prefix = format!(
            "module main;
fn twice(inout x: u8){annotation} !{{panic}} {{ x = x * 2_u8; }}
fn then_one(inout x: u8){annotation} !{{panic}} {{ x = x + 1_u8; }}"
        );
        for (tail, expected, panics) in [("", 21, false), ("1_u8 / 0_u8; value = 99_u8;", 21, true)]
        {
            let source = format!(
                "{prefix}
fn main(inout value: u8){annotation} !{{panic}} {{
    twice(inout value); then_one(inout value); {tail}
}}"
            );
            for observation in observe(&source, &[byte(10)]) {
                // Reversed calls yield 22, skipped calls yield 10/11/20, and
                // running past the panic yields 99. Neither engine is the oracle.
                assert_eq!(observation.inout_outputs(), [byte(expected)]);
                if panics {
                    assert!(matches!(observation.outcome(), Some(Outcome::Panic(info))
                        if info.payload() == &PanicPayload::DivideByZero));
                } else {
                    assert_eq!(
                        observation.outcome(),
                        Some(&Outcome::Return(RuntimeValue::Unit))
                    );
                }
            }
        }
    }
}

#[test]
fn omitted_and_explicit_unit_signatures_have_checked_unit_results() {
    use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
    use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
    use anvl_type::{
        CheckMode, ConstConfig, PatternConfig, PrimitiveType, TypeLimits, check_modules,
    };

    // This isolates the checker contract; separate tests exercise execution.
    for target in [32, 64] {
        for annotation in ["", " -> unit"] {
            let source = SourceText::new(
                format!("module main; fn main(){annotation} !{{}} {{}}").into_bytes(),
            );
            let lexed = lex(&source, LexLimits::new(1024)).unwrap();
            let parsed = parse(
                &source,
                &lexed,
                ParseLimits::new(1024, 1024, 64, TreeLimits::new(1024, 1024, 64)),
            )
            .unwrap();
            assert!(parsed.is_build_accepted());
            let inputs = [ModuleInput::new("pkg:clarification", "main", &parsed)];
            let resolved =
                resolve_graph(&inputs, ResolveLimits::new(1, 64, 0, 1024, 64, 1024)).unwrap();
            assert!(resolved.is_build_accepted());
            let checked = check_modules(
                &inputs,
                &resolved,
                TypeLimits::new(64, 1024, 64, 256, 64, 1024, 1024).unwrap(),
                CheckMode::Build,
                ConstConfig::core0(target).unwrap(),
                PatternConfig::core0(),
            )
            .unwrap();
            assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
            let main = resolved.modules()[0].symbol("main").unwrap();
            assert_eq!(
                checked.declaration(main.id()).unwrap().ty(),
                Some(&CanonicalType::Function {
                    parameters: Box::new([]),
                    result: Box::new(CanonicalType::Primitive(PrimitiveType::Unit)),
                    effects: Box::new([]),
                })
            );
        }
    }
}

#[test]
fn omission_neither_infers_nor_discards_a_nonunit_return_value() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for source in [
            "module main; fn main() !{} { 42_u8 }",
            "module main; fn main() -> unit !{} { 42_u8 }",
            "module main; fn nothing() !{} {} fn main() -> u8 !{} { nothing() }",
        ] {
            let error = compile_source(source.as_bytes(), target)
                .err()
                .expect("nonunit body/use must fail type checking");
            assert!(
                error.starts_with("program rejected:"),
                "wrong phase: {error}"
            );
            assert!(error.contains("T3001"), "missing type mismatch: {error}");
        }
    }
    for observation in observe("module main; fn main() -> u8 !{} { 42_u8 }", &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(byte(42))));
    }
}
