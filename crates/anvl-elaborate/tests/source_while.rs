use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(body: &str, expected: Option<u8>) {
    let source = format!("module main; fn main() -> u8 !{{panic}} {{ {body} }}");
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget).unwrap();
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
        let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(direct, ssa, "{body}");
        assert!(direct.complete());
        assert_eq!(direct.invalid(), None);
        assert_eq!(direct.limit(), None);
        if let Some(value) = expected {
            assert_eq!(
                direct.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: value.into(),
                }))
            );
        } else {
            assert!(matches!(direct.outcome(), Some(Outcome::Panic(info))
                if info.payload() == &PanicPayload::Overflow));
        }
    }
}

#[test]
fn while_zero_iterations_skips_body_and_accepts_empty_body() {
    check(
        "var n = 9_u8; while false { n = 255_u8 + 1_u8; }; n",
        Some(9),
    );
    check("while false {}; 7_u8", Some(7));
}

#[test]
fn while_rechecks_condition_and_carries_mutation() {
    check("var n = 0_u8; while n < 3_u8 { n = n + 1_u8; }; n", Some(3));
    check("var n = 0_u8; while n < 1_u8 { n = n + 1_u8; }; n", Some(1));
}

#[test]
fn nested_while_preserves_outer_state_and_reinitializes_locals() {
    check(
        "var n = 0_u8; var total = 0_u8; while n < 3_u8 { var inner = 0_u8; while inner < 2_u8 { total = total + 1_u8; inner = inner + 1_u8; }; n = n + 1_u8; }; total",
        Some(6),
    );
}

#[test]
fn while_preserves_checked_arithmetic_failure() {
    check("var n = 254_u8; while n > 0_u8 { n = n + 1_u8; }; n", None);
}

#[test]
fn invalid_while_is_rejected_by_existing_frontend() {
    for body in [
        "while 1_u8 {}; 0_u8",
        "let n = 0_u8; while n < 1_u8 { n = 1_u8; }; n",
        "while false { 1_u8 }; 0_u8",
    ] {
        let source = format!("module main; fn main() -> u8 !{{panic}} {{ {body} }}");
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .expect("invalid source accepted");
        assert!(error.starts_with("program rejected:"), "{body}: {error}");
    }
}

#[test]
fn loop_local_cannot_escape_checked_pipeline() {
    let source =
        b"module main; fn main() -> u8 !{panic} { while false { let hidden = 1_u8; }; hidden }";
    let error = compile_source(source, TargetPointerWidth::W64)
        .err()
        .unwrap();
    assert!(error.starts_with("program rejected:"), "{error}");
    assert!(error.contains("N2001"), "{error}");
}
