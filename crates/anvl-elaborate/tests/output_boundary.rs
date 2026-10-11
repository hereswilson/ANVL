use anvl_elaborate::compile_source;
use anvl_runtime::{
    EvaluationLimit, Outcome, OutputValidationError, RuntimeValue, SemanticObservation,
    StructurallyValidatedOutput, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};

fn budget(nodes: usize) -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(nodes, 100, 100).unwrap())
}

#[test]
fn last_handoff_charge_failure_retains_entire_typed_vector() {
    use anvl_runtime::{MachineInput, MachineLimits, ValidatedValue};
    use anvl_type::{CanonicalType, PrimitiveType};
    let target = TargetPointerWidth::W64;
    let compiled = compile_source(
        b"module main; fn main(x: bool, y: bool) -> bool !{} { x }",
        target,
    )
    .unwrap();
    let context = compiled.semantic.nominal_context().unwrap();
    let values = || {
        [true, false]
            .into_iter()
            .map(|value| {
                ValidatedValue::from_untyped(
                    RuntimeValue::Bool(value),
                    CanonicalType::Primitive(PrimitiveType::Bool),
                    context.clone(),
                    target,
                    &mut budget(100),
                )
                .unwrap()
            })
            .collect()
    };
    let prepare = |values, nodes| {
        MachineInput::from_typed_preserving(
            values,
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            compiled.program.entry(),
            target,
            &mut budget(nodes),
        )
    };
    let minimum = (1..100).find(|n| prepare(values(), *n).is_ok()).unwrap();
    let failure = prepare(values(), minimum - 1).unwrap_err();
    assert!(matches!(
        failure.reason,
        anvl_runtime::TypedInputError::Admission(AdmissionError::Limit(_))
    ));
    assert_eq!(failure.arguments.len(), 2);
    assert_eq!(failure.arguments[0].payload(), &RuntimeValue::Bool(true));
    assert_eq!(failure.arguments[1].payload(), &RuntimeValue::Bool(false));
    // Explicit caller retry of preparation only; no interpreter ran or reran.
    assert!(prepare(failure.arguments, minimum).is_ok());
}

#[test]
fn ssa_origin_requires_admitted_execution_and_keeps_late_error_phase() {
    use anvl_runtime::{MachineInput, MachineLimits};
    use anvl_ssa::{SsaInterpreter, TypedExecutionError};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source(b"module main; fn main() -> bool !{} { true }", target).unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let program = compiled.program.clone().admit(&mut budget(10000)).unwrap();
        let input = || {
            MachineInput::from_typed(
                vec![],
                [],
                [],
                MachineLimits::generous(),
                context.clone(),
                program.entry(),
                target,
                &mut budget(100),
            )
            .unwrap()
        };
        assert!(matches!(
            SsaInterpreter::new(&compiled.program, input()).run_with_typed_output(&mut budget(100)),
            Err(TypedExecutionError::BeforeExecution(_))
        ));
        let output = SsaInterpreter::new(&program, input())
            .run_with_typed_output(&mut budget(100))
            .unwrap();
        let StructurallyValidatedOutput::Complete(typed) = output.into_output() else {
            panic!()
        };
        assert_eq!(
            typed.returned().unwrap().payload(),
            &RuntimeValue::Bool(true)
        );
        let Err(TypedExecutionError::AfterExecution(failure)) =
            SsaInterpreter::new(&program, input()).run_with_typed_output(&mut budget(1))
        else {
            panic!()
        };
        assert_eq!(
            failure.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
    }
}

#[test]
fn typed_output_transfers_to_next_admitted_call_and_rejects_stale_context() {
    use anvl_runtime::{Interpreter, MachineInput, MachineLimits, TypedOutcome};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = b"module main; fn main(x: bool) -> bool !{} { x }";
        let compiled = compile_source(source, target).unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let observation = SemanticObservation::new(
            true,
            Some(Outcome::Return(RuntimeValue::Bool(true))),
            None,
            None,
            [],
            [],
            [],
        );
        let StructurallyValidatedOutput::Complete(typed) = observation
            .validate_structure(
                context.clone(),
                compiled.program.entry(),
                target,
                &mut budget(100),
            )
            .unwrap()
        else {
            panic!()
        };
        let parts = typed.into_parts();
        assert!(
            parts.host_events.is_empty()
                && parts.allocation_events.is_empty()
                && parts.inout.is_empty()
        );
        let TypedOutcome::Return(value) = parts.outcome else {
            panic!()
        };
        let rebuilt = compile_source(source, target).unwrap();
        assert_eq!(
            value.check_reuse(
                &rebuilt.semantic.nominal_context().unwrap(),
                value.root_type(),
                target,
                &mut budget(100)
            ),
            Err(AdmissionError::ContextMismatch)
        );
        let failure = MachineInput::from_typed_preserving(
            vec![value],
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            compiled.program.entry(),
            target,
            &mut budget(1),
        )
        .unwrap_err();
        assert_eq!(failure.arguments.len(), 1);
        assert_eq!(failure.arguments[0].payload(), &RuntimeValue::Bool(true));
        let input = MachineInput::from_typed_preserving(
            failure.arguments,
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            compiled.program.entry(),
            target,
            &mut budget(100),
        )
        .unwrap();
        let result = Interpreter::new_with_admitted_input(&compiled.graph, input)
            .unwrap()
            .run();
        assert_eq!(
            result.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
    }
}

#[test]
fn actual_engine_returns_and_panics_survive_structural_typing() {
    use anvl_runtime::{IntegerWidth, Interpreter, MachineInput, MachineLimits};
    use anvl_ssa::SsaInterpreter;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for divisor in [0, 1] {
            let source = format!(
                "module main; fn main(inout x: u8) -> u8 !{{panic}} {{ x = 7_u8; 1_u8 / {divisor}_u8 }}"
            );
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let input = MachineInput::new(
                [RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 0,
                }],
                [],
                [],
                MachineLimits::generous(),
            )
            .unwrap();
            let reference = Interpreter::new(&compiled.graph, input.clone())
                .run()
                .into_semantic_observation();
            let ssa = SsaInterpreter::new(&compiled.program, input).run();
            assert_eq!(reference, ssa);
            for original in [reference, ssa] {
                assert_eq!(
                    matches!(original.outcome(), Some(Outcome::Panic(_))),
                    divisor == 0
                );
                let StructurallyValidatedOutput::Complete(typed) = original
                    .clone()
                    .validate_structure(
                        compiled.semantic.nominal_context().unwrap().clone(),
                        compiled.program.entry(),
                        target,
                        &mut budget(100),
                    )
                    .unwrap()
                else {
                    panic!()
                };
                assert_eq!(typed.returned().is_some(), divisor == 1);
                assert_eq!(
                    typed.inout()[0].payload(),
                    &RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: 7
                    }
                );
                assert_eq!(typed.into_observation(), original);
            }
        }
    }
}

#[test]
fn output_header_matrix_target_precedence_and_exact_shared_budget() {
    use anvl_runtime::InvalidInput;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; fn main(inout x: bool) -> bool !{} { x }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let mut headers = 0;
        let panic_program = compile_source(
            b"module main; fn main() -> u8 !{panic} { 1_u8 / 0_u8 }",
            target,
        )
        .unwrap();
        let panic = anvl_runtime::Interpreter::new(
            &panic_program.graph,
            anvl_runtime::MachineInput::new([], [], [], anvl_runtime::MachineLimits::generous())
                .unwrap(),
        )
        .run()
        .into_semantic_observation()
        .outcome()
        .unwrap()
        .clone();
        assert!(matches!(panic, Outcome::Panic(_)));
        for complete in [false, true] {
            for outcome in [
                None,
                Some(Outcome::Return(RuntimeValue::Bool(true))),
                Some(panic.clone()),
                Some(Outcome::ResourceAbort(
                    anvl_runtime::ResourceAbort::OutOfMemory,
                )),
            ] {
                for limit in [false, true] {
                    for invalid in [false, true] {
                        let original = SemanticObservation::new(
                            complete,
                            outcome.clone(),
                            limit.then_some(EvaluationLimit::Transitions),
                            invalid.then_some(InvalidInput::ValueDepth),
                            [],
                            [],
                            [RuntimeValue::Bool(false)],
                        );
                        headers += 1;
                        let expected = (complete && outcome.is_some() && !limit && !invalid)
                            || (!complete && outcome.is_none() && limit != invalid);
                        let result = original.clone().validate_structure(
                            context.clone(),
                            compiled.program.entry(),
                            target,
                            &mut budget(100),
                        );
                        assert_eq!(result.is_ok(), expected);
                        if let Err(failure) = result {
                            assert_eq!(failure.observation, original);
                        }
                        let failure = original
                            .validate_structure(
                                context.clone(),
                                compiled.program.entry(),
                                if target == TargetPointerWidth::W32 {
                                    TargetPointerWidth::W64
                                } else {
                                    TargetPointerWidth::W32
                                },
                                &mut budget(1),
                            )
                            .unwrap_err();
                        assert_eq!(
                            failure.reason,
                            OutputValidationError::Admission(AdmissionError::ContextMismatch)
                        );
                    }
                }
            }
        }
        assert_eq!(headers, 32);
        let minimum = (1..100)
            .find(|nodes| {
                raw(true)
                    .validate_structure(
                        context.clone(),
                        compiled.program.entry(),
                        target,
                        &mut budget(*nodes),
                    )
                    .is_ok()
            })
            .unwrap();
        assert!(minimum > 1);
        let mut shared = budget(minimum);
        raw(true)
            .validate_structure(
                context.clone(),
                compiled.program.entry(),
                target,
                &mut shared,
            )
            .unwrap();
        assert!(
            raw(true)
                .validate_structure(
                    context.clone(),
                    compiled.program.entry(),
                    target,
                    &mut shared
                )
                .is_err()
        );
        let original = raw(true);
        let failure = original
            .clone()
            .validate_structure(
                context.clone(),
                compiled.program.entry(),
                target,
                &mut budget(minimum - 1),
            )
            .unwrap_err();
        assert_eq!(failure.observation, original);
        assert!(matches!(
            failure.reason,
            OutputValidationError::Admission(AdmissionError::Limit(_))
        ));
    }
}
fn raw(complete: bool) -> SemanticObservation {
    SemanticObservation::new(
        complete,
        complete.then_some(Outcome::Return(RuntimeValue::Bool(true))),
        (!complete).then_some(EvaluationLimit::Transitions),
        None,
        [],
        [],
        [RuntimeValue::Bool(false)],
    )
}

#[test]
fn output_text_ownership_and_resource_abort_recovery() {
    let target = TargetPointerWidth::W64;
    let compiled =
        compile_source(b"module main; fn main() -> text !{} { \"hello\" }", target).unwrap();
    let original = SemanticObservation::new(
        true,
        Some(Outcome::Return(RuntimeValue::Text("owned".into()))),
        None,
        None,
        [],
        [],
        [],
    );
    let Some(Outcome::Return(RuntimeValue::Text(text))) = original.outcome() else {
        panic!()
    };
    let pointer = text.as_ptr();
    let StructurallyValidatedOutput::Complete(typed) = original
        .validate_structure(
            compiled.semantic.nominal_context().unwrap().clone(),
            compiled.program.entry(),
            target,
            &mut budget(100),
        )
        .unwrap()
    else {
        panic!()
    };
    let RuntimeValue::Text(text) = typed.returned().unwrap().payload() else {
        panic!()
    };
    assert_eq!(text.as_ptr(), pointer);
    let recovered = typed.into_observation();
    let Some(Outcome::Return(RuntimeValue::Text(text))) = recovered.outcome() else {
        panic!()
    };
    assert_eq!(text.as_ptr(), pointer);
    let abort = SemanticObservation::new(
        true,
        Some(Outcome::ResourceAbort(
            anvl_runtime::ResourceAbort::OutOfMemory,
        )),
        None,
        None,
        [],
        [],
        [],
    );
    let StructurallyValidatedOutput::Complete(typed) = abort
        .clone()
        .validate_structure(
            compiled.semantic.nominal_context().unwrap().clone(),
            compiled.program.entry(),
            target,
            &mut budget(1),
        )
        .unwrap()
    else {
        panic!()
    };
    assert!(typed.returned().is_none());
    assert_eq!(typed.into_observation(), abort);
}

#[test]
fn output_structure_preserves_success_stops_and_late_errors() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; fn main(inout x: bool) -> bool !{} { x }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let original = raw(true);
        let StructurallyValidatedOutput::Complete(typed) = original
            .clone()
            .validate_structure(
                context.clone(),
                compiled.program.entry(),
                target,
                &mut budget(100),
            )
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(
            typed.returned().unwrap().payload(),
            &RuntimeValue::Bool(true)
        );
        assert_eq!(typed.inout()[0].payload(), &RuntimeValue::Bool(false));
        assert_eq!(typed.into_observation(), original);
        let stopped = raw(false);
        let StructurallyValidatedOutput::Stopped(recovered) = stopped
            .clone()
            .validate_structure(
                context.clone(),
                compiled.program.entry(),
                target,
                &mut budget(1),
            )
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(recovered, stopped);
        let malformed = SemanticObservation::new(
            true,
            Some(Outcome::Return(RuntimeValue::Bool(true))),
            None,
            None,
            [],
            [],
            [RuntimeValue::Unit],
        );
        let failure = malformed
            .clone()
            .validate_structure(
                context.clone(),
                compiled.program.entry(),
                target,
                &mut budget(100),
            )
            .unwrap_err();
        assert_eq!(
            failure.reason,
            OutputValidationError::Admission(AdmissionError::TypeMismatch)
        );
        assert_eq!(failure.observation, malformed);
        let failure = original
            .clone()
            .validate_structure(context, compiled.program.entry(), target, &mut budget(1))
            .unwrap_err();
        assert!(matches!(
            failure.reason,
            OutputValidationError::Admission(AdmissionError::Limit(_))
        ));
        assert_eq!(failure.observation, original);
    }
}
