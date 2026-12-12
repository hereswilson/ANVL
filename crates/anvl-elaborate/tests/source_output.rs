use anvl_elaborate::{SourceExecutionError, execute_source_reference};
use anvl_runtime::{
    IntegerWidth, MachineLimits, Outcome, RuntimeValue, StructurallyValidatedOutput,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};

fn budget(nodes: usize) -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(nodes, 10_000, 128).unwrap())
}

#[test]
fn prepared_reference_rechecks_each_input_and_budget_after_failures() {
    use anvl_elaborate::{CheckedCompilationError, CompilationLimits, PreparedSourceReference};
    use anvl_runtime::{OutputValidationError, TypedInputError};
    use anvl_semantic::{AdmissionError, AdmissionLimit};

    let source = b"module main; fn main(inout x: u8) -> u8 !{panic} { x = x + 1_u8; x }";
    let byte = |value| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    };
    let exhausted = AdmissionError::Limit(AdmissionLimit::Nodes);
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let prepared =
            PreparedSourceReference::compile(source, target, CompilationLimits::default()).unwrap();
        let limits = MachineLimits::generous();
        let check = |arg, expected| {
            let result = prepared
                .execute(
                    vec![byte(arg)],
                    limits,
                    &mut budget(100_000),
                    &mut budget(100_000),
                )
                .unwrap();
            assert_eq!(result.target(), target);
            let StructurallyValidatedOutput::Complete(typed) = result.into_output() else {
                panic!("expected a complete increment")
            };
            let observation = typed.into_observation();
            assert_eq!(
                observation.outcome(),
                Some(&Outcome::Return(byte(expected)))
            );
            assert_eq!(observation.inout_outputs(), [byte(expected)]);
        };
        check(3, 4);
        let reject = |arg, input, output| {
            prepared
                .execute(vec![arg], limits, &mut budget(input), &mut budget(output))
                .unwrap_err()
        };
        assert!(matches!(
            reject(byte(5), 1, 100_000),
            SourceExecutionError::Compilation(CheckedCompilationError::Link(
                anvl_ssa::LoweringError::Admission(reason)
            )) if reason == exhausted
        ));
        assert!(matches!(
            reject(RuntimeValue::Bool(true), 100_000, 100_000),
            SourceExecutionError::Input(TypedInputError::Admission(AdmissionError::TypeMismatch))
        ));
        let SourceExecutionError::Output(failure) = reject(byte(7), 100_000, 1) else {
            panic!("expected late output failure")
        };
        assert_eq!(failure.reason, OutputValidationError::Admission(exhausted));
        assert_eq!(failure.observation.inout_outputs(), [byte(8)]);
        check(40, 41);
    }
}

#[test]
fn typed_source_entry_parameters_cannot_bypass_the_local_limit() {
    let source = b"module main; fn main(unused: bool, inout value: bool) -> bool !{} { value }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for cap in [0, 1, 2] {
            let result = execute_source_reference(
                source,
                target,
                vec![RuntimeValue::Bool(false), RuntimeValue::Bool(true)],
                MachineLimits::generous().with_locals(cap),
                &mut budget(100_000),
                &mut budget(100_000),
            )
            .unwrap()
            .into_output();
            match (cap, result) {
                (2, StructurallyValidatedOutput::Complete(output)) => {
                    let observation = output.into_observation();
                    assert_eq!(
                        observation.outcome(),
                        Some(&Outcome::Return(RuntimeValue::Bool(true)))
                    );
                    assert_eq!(observation.inout_outputs(), [RuntimeValue::Bool(true)]);
                }
                (0 | 1, StructurallyValidatedOutput::Stopped(observation)) => {
                    assert_eq!(
                        observation.limit(),
                        Some(anvl_runtime::EvaluationLimit::Locals)
                    );
                    assert_eq!(observation.outcome(), None);
                    assert_eq!(observation.invalid(), None);
                    assert_eq!(observation.inout_outputs(), [RuntimeValue::Bool(true)]);
                }
                (_, result) => panic!("wrong entry-limit phase: {result:?}"),
            }
        }
    }
}

#[test]
fn source_owned_reference_output_preserves_return_and_panic() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (source, expected) in [
            ("module main; fn main() -> u8 !{} { 42_u8 }", Some(42)),
            (
                "module main; fn main() -> u8 !{panic} { 255_u8 + 1_u8 }",
                None,
            ),
        ] {
            let output = execute_source_reference(
                source.as_bytes(),
                target,
                vec![],
                MachineLimits::generous(),
                &mut budget(100_000),
                &mut budget(100_000),
            )
            .unwrap();
            assert_eq!(output.target(), target);
            assert_eq!(
                output.context().target_pointer_width(),
                u16::from(target.bits())
            );
            assert!(output.context().function_type(output.entry()).is_some());
            let StructurallyValidatedOutput::Complete(typed) = output.into_output() else {
                panic!("complete source execution")
            };
            let observation = typed.into_observation();
            match expected {
                Some(value) => assert_eq!(
                    observation.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value
                    }))
                ),
                None => assert!(matches!(observation.outcome(), Some(Outcome::Panic(_)))),
            }
            assert!(observation.host_events().is_empty());
            assert!(observation.allocation_events().is_empty());
        }
    }
}

#[test]
fn source_compile_input_and_output_failures_keep_phase_distinct() {
    let source = b"module main; fn main(inout value: u8) -> u8 !{} { value = 42_u8; value }";
    let value = || {
        vec![RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 1,
        }]
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        assert!(matches!(
            execute_source_reference(
                b"not source",
                target,
                vec![],
                MachineLimits::generous(),
                &mut budget(100_000),
                &mut budget(100_000)
            ),
            Err(SourceExecutionError::Compilation(_))
        ));
        assert!(matches!(
            execute_source_reference(
                source,
                target,
                value(),
                MachineLimits::generous(),
                &mut budget(1),
                &mut budget(100_000)
            ),
            Err(SourceExecutionError::Compilation(_))
        ));
        assert!(matches!(
            execute_source_reference(
                source,
                target,
                vec![RuntimeValue::Bool(true)],
                MachineLimits::generous(),
                &mut budget(100_000),
                &mut budget(100_000)
            ),
            Err(SourceExecutionError::Input(_))
        ));
        let success = execute_source_reference(
            source,
            target,
            value(),
            MachineLimits::generous(),
            &mut budget(100_000),
            &mut budget(100_000),
        )
        .unwrap();
        let StructurallyValidatedOutput::Complete(success) = success.into_output() else {
            panic!()
        };
        let expected = success.into_observation();
        let Err(SourceExecutionError::Output(failure)) = execute_source_reference(
            source,
            target,
            value(),
            MachineLimits::generous(),
            &mut budget(100_000),
            &mut budget(1),
        ) else {
            panic!("expected late output failure")
        };
        assert_eq!(failure.observation, expected);
        assert_eq!(
            failure.observation.inout_outputs(),
            &[RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 42
            }]
        );
    }
}
