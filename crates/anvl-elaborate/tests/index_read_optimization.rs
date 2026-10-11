use anvl_elaborate::compile_source;
use anvl_runtime::{
    EvaluationLimit, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload,
    ReferenceCostPolicy, RuntimeValue, TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;

#[test]
fn indexed_reads_keep_snapshots_and_evaluation_order() {
    let sources = [
        // Side-effecting index must observe the pre-call base snapshot.
        (
            "module main; fn alter(inout bytes: [u8; 2]) -> usize !{panic} { bytes[0_usize] = 9_u8; 0_usize } fn main() -> u8 !{panic} { var bytes = [7_u8, 8_u8]; let old = bytes[alter(inout bytes)]; old * 10_u8 + bytes[0_usize] }",
            Ok(79),
        ),
        // A cached base must see element writes, whole-root replacement and
        // scalar-index updates, without changing snapshots of older values.
        (
            "module main; fn main() -> u8 !{panic} { var bytes = [1_u8, 2_u8]; let first = bytes[0_usize]; bytes[0_usize] = 3_u8; let second = bytes[0_usize]; bytes = [5_u8, 7_u8]; let i = 1_usize; first + second + bytes[i] }",
            Ok(11),
        ),
        // Nested-scope exit leaves the outer array intact after another base read.
        (
            "module main; fn main() -> u8 !{panic} { let bytes = [7_u8, 8_u8]; let first = bytes[0_usize]; let inner = if true { let bytes_1 = [2_u8, 3_u8]; bytes_1[0_usize] } else { 0_u8 }; first + inner + bytes[1_usize] }",
            Ok(17),
        ),
        // Recursion reuses definition-local binders and restores caller values.
        (
            "module main; fn peek(bytes: [u8; 2], depth: u8) -> u8 !{panic} { let first = bytes[0_usize]; if depth == 0_u8 { first } else { let child = peek([3_u8, 4_u8], 0_u8); first + child + bytes[1_usize] } } fn main() -> u8 !{panic} { peek([7_u8, 8_u8], 1_u8) }",
            Ok(18),
        ),
        // Local index, constant index and nested projection.
        (
            "module main; fn main() -> u8 !{panic} { let rows = [[7_u8, 8_u8], [9_u8, 10_u8]]; let i = 0_usize; rows[i][1_usize] }",
            Ok(8),
        ),
        (
            "module main; fn main() -> u8 !{panic} { let bytes = [7_u8, 8_u8]; let i = 2_usize; bytes[i] }",
            Err(PanicPayload::Bounds),
        ),
        (
            "module main; fn fail() -> usize !{panic} { 1_usize / 0_usize } fn main() -> u8 !{panic} { let bytes = [7_u8, 8_u8]; bytes[fail()] }",
            Err(PanicPayload::DivideByZero),
        ),
    ];
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (source, expected) in &sources {
            let compiled = compile_source(source.as_bytes(), target)
                .unwrap_or_else(|error| panic!("{source}: {error}"));
            let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
            for policy in [
                ReferenceCostPolicy::Legacy,
                ReferenceCostPolicy::BorrowedIndexV1,
            ] {
                let direct = Interpreter::new(&compiled.graph, input.clone())
                    .with_cost_policy(policy)
                    .run();
                assert_eq!(
                    direct.semantic_observation(),
                    SsaInterpreter::new(&compiled.program, input.clone()).run()
                );
                assert!(direct.complete());
                match expected {
                    Ok(expected) => assert!(
                        matches!(direct.outcome(), Some(Outcome::Return(RuntimeValue::Unsigned { value, .. })) if value == expected)
                    ),
                    Err(expected) => assert!(
                        matches!(direct.outcome(), Some(Outcome::Panic(info)) if info.payload() == expected)
                    ),
                }
            }
        }
    }
}

#[test]
fn indexed_read_cache_does_not_change_normal_or_panic_copyback() {
    use anvl_runtime::IntegerWidth;
    let byte = |value| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    };
    let array = || RuntimeValue::Array(vec![byte(7), byte(8)].into());
    for panic in [false, true] {
        let tail = if panic { "1_u8 / 0_u8" } else { "seen" };
        let source = format!(
            "module main; fn alter(inout values: [u8; 2]) -> u8 !{{panic}} {{ let seen = values[0_usize]; values[0_usize] = 9_u8; {tail} }} fn main(inout bytes: [u8; 2]) -> u8 !{{panic}} {{ let before = bytes[0_usize]; alter(inout bytes); before * 10_u8 + bytes[0_usize] }}"
        );
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let input = MachineInput::new([array()], [], [], MachineLimits::generous()).unwrap();
            for policy in [
                ReferenceCostPolicy::Legacy,
                ReferenceCostPolicy::BorrowedIndexV1,
            ] {
                let direct = Interpreter::new(&compiled.graph, input.clone())
                    .with_cost_policy(policy)
                    .run();
                let observation = direct.semantic_observation();
                assert_eq!(
                    observation,
                    SsaInterpreter::new(&compiled.program, input.clone()).run()
                );
                assert!(observation.complete());
                assert_eq!(
                    observation.inout_outputs(),
                    [RuntimeValue::Array(vec![byte(9), byte(8)].into())]
                );
                if panic {
                    assert!(
                        matches!(observation.outcome(), Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::DivideByZero)
                    );
                } else {
                    assert_eq!(observation.outcome(), Some(&Outcome::Return(byte(79))));
                }
            }
        }
    }
}

#[test]
fn indexed_reads_keep_exact_logical_accounting_and_limits() {
    // Frozen before optimization: direct local read still logically evaluates
    // the entire base even when the implementation avoids its physical copy.
    let source = b"module main; fn main() -> u8 !{panic} { let bytes = [7_u8, 8_u8]; let i = 0_usize; bytes[i] }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source, target).unwrap();
        let run = |limits| {
            Interpreter::new(
                &compiled.graph,
                MachineInput::new([], [], [], limits).unwrap(),
            )
            .with_cost_policy(ReferenceCostPolicy::Legacy)
            .run()
        };
        let baseline = run(MachineLimits::generous());
        let audit = baseline.audit();
        assert_eq!(
            (
                audit.transitions(),
                audit.value_elements(),
                audit.maximum_continuations()
            ),
            (9, 14, 4)
        );
        assert_eq!(
            audit.value_bytes(),
            if target == TargetPointerWidth::W32 {
                18
            } else {
                26
            }
        );
        eprintln!("accounting {target:?}: {audit:?}");
        assert!(baseline.complete());
        for (limits, expected) in [
            (
                MachineLimits::generous().with_value_elements(audit.value_elements() - 1),
                EvaluationLimit::ValueElements,
            ),
            (
                MachineLimits::generous().with_value_bytes(audit.value_bytes() - 1),
                EvaluationLimit::ValueBytes,
            ),
            (
                MachineLimits::generous().with_transitions(audit.transitions() - 1),
                EvaluationLimit::Transitions,
            ),
            (
                MachineLimits::generous().with_continuations(1),
                EvaluationLimit::Continuations,
            ),
            (
                MachineLimits::generous().with_value_depth(1),
                EvaluationLimit::ValueDepth,
            ),
        ] {
            let output = run(limits);
            assert_eq!(output.limit(), Some(expected));
            assert!(!output.complete());
        }
        let exact = run(MachineLimits::generous()
            .with_value_elements(audit.value_elements())
            .with_value_bytes(audit.value_bytes())
            .with_transitions(audit.transitions()));
        assert_eq!(baseline, exact);
    }
}

#[test]
fn borrowed_index_policy_has_independent_exact_costs_and_limits() {
    let source = b"module main; fn main() -> u8 !{panic} { let bytes = [7_u8, 8_u8]; let i = 0_usize; bytes[i] }";
    for (target, bytes) in [(TargetPointerWidth::W32, 16), (TargetPointerWidth::W64, 24)] {
        let compiled = compile_source(source, target).unwrap();
        let run = |limits| {
            Interpreter::new(
                &compiled.graph,
                MachineInput::new([], [], [], limits).unwrap(),
            )
            .with_cost_policy(ReferenceCostPolicy::BorrowedIndexV1)
            .run()
        };
        let exact = MachineLimits::generous()
            .with_value_elements(12)
            .with_value_bytes(bytes)
            .with_transitions(9);
        let result = run(exact);
        assert!(result.complete(), "{result:?}");
        assert_eq!(
            result.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 7
            }))
        );
        // Hand-derived from the frozen legacy oracle: replace only the base's
        // 3-element/2-byte charge by 1 element/0 bytes. No measured self-oracle.
        assert_eq!(
            (
                result.audit().transitions(),
                result.audit().value_elements(),
                result.audit().value_bytes(),
                result.audit().maximum_continuations()
            ),
            (9, 12, bytes, 4)
        );
        for (limits, expected) in [
            (
                exact.with_value_elements(11),
                EvaluationLimit::ValueElements,
            ),
            (
                exact.with_value_bytes(bytes - 1),
                EvaluationLimit::ValueBytes,
            ),
            (exact.with_transitions(8), EvaluationLimit::Transitions),
            (exact.with_value_depth(1), EvaluationLimit::ValueDepth),
        ] {
            let result = run(limits);
            assert!(!result.complete());
            assert_eq!(result.limit(), Some(expected));
        }
    }
}

#[test]
fn borrowed_index_marginal_cost_does_not_depend_on_capacity() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut marginal = None;
        for capacity in [16, 256, 4096, 65536] {
            let mut counts = Vec::new();
            for reads in [1, 3] {
                let expression = vec!["bytes[0_usize]"; reads].join(" + ");
                let source = format!(
                    "module main; fn main(bytes: [u8; {capacity}]) -> u8 !{{panic}} {{ {expression} }}"
                );
                let compiled = compile_source(source.as_bytes(), target).unwrap();
                let input = MachineInput::new(
                    [RuntimeValue::Array(
                        vec![
                            RuntimeValue::Unsigned {
                                width: IntegerWidth::W8,
                                value: 7
                            };
                            capacity
                        ]
                        .into(),
                    )],
                    [],
                    [],
                    MachineLimits::generous(),
                )
                .unwrap();
                let result = Interpreter::new(&compiled.graph, input.clone())
                    .with_cost_policy(ReferenceCostPolicy::BorrowedIndexV1)
                    .run();
                assert!(result.complete());
                assert_eq!(
                    result.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: 7 * reads as u128
                    }))
                );
                assert_eq!(
                    result.semantic_observation(),
                    SsaInterpreter::new(&compiled.program, input).run()
                );
                counts.push((
                    result.audit().value_elements(),
                    result.audit().value_bytes(),
                ));
            }
            let difference = (counts[1].0 - counts[0].0, counts[1].1 - counts[0].1);
            assert_eq!(
                *marginal.get_or_insert(difference),
                difference,
                "capacity {capacity}"
            );
        }
    }
}

#[test]
fn borrowed_index_keeps_input_depth_admission_and_aggregate_selection_charges() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source =
            b"module main; fn main(rows: [[u8; 2]; 1]) -> [u8; 2] !{panic} { rows[0_usize] }";
        let compiled = compile_source(source, target).unwrap();
        let run = |limits| {
            let row = RuntimeValue::Array(
                vec![
                    RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: 7
                    };
                    2
                ]
                .into(),
            );
            MachineInput::new([RuntimeValue::Array(vec![row].into())], [], [], limits).map(
                |input| {
                    Interpreter::new(&compiled.graph, input)
                        .with_cost_policy(ReferenceCostPolicy::BorrowedIndexV1)
                        .run()
                },
            )
        };
        assert_eq!(
            run(MachineLimits::generous().with_value_depth(2)).unwrap_err(),
            anvl_runtime::InvalidInput::ValueDepth
        );
        // Root access + index + 3-element selected array + 3-element return.
        let result = run(MachineLimits::generous().with_value_elements(8)).unwrap();
        assert!(result.complete(), "{result:?}");
        assert_eq!(result.audit().value_elements(), 8);
        assert_eq!(
            run(MachineLimits::generous().with_value_elements(7))
                .unwrap()
                .limit(),
            Some(EvaluationLimit::ValueElements)
        );
    }
}

#[test]
fn borrowed_index_policy_keeps_bulk_repetition_and_unselected_target_validation() {
    for source in [
        "module main; fn main() -> [u8; 0] { [7_u8; 0] }",
        "module main; fn main() -> [u8; 1] { [7_u8; 1] }",
        "module main; fn main() -> [[u8; 2]; 3] { [[7_u8; 2]; 3] }",
        "module main; fn main() -> [(); 10] { [(); 10] }",
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            for limits in [
                MachineLimits::generous(),
                MachineLimits::generous().with_value_elements(1),
            ] {
                let run = |policy| {
                    Interpreter::new(
                        &compiled.graph,
                        MachineInput::new([], [], [], limits).unwrap(),
                    )
                    .with_cost_policy(policy)
                    .run()
                };
                assert_eq!(
                    run(ReferenceCostPolicy::Legacy),
                    run(ReferenceCostPolicy::BorrowedIndexV1)
                );
            }
        }
    }
    let source = b"module main; fn main(bytes: [usize; 2]) -> usize !{panic} { bytes[0_usize] }";
    let compiled = compile_source(source, TargetPointerWidth::W32).unwrap();
    let input = MachineInput::new(
        [RuntimeValue::Array(
            vec![
                RuntimeValue::Unsigned {
                    width: IntegerWidth::Pointer32,
                    value: 7,
                },
                RuntimeValue::Unsigned {
                    width: IntegerWidth::Pointer64,
                    value: 8,
                },
            ]
            .into(),
        )],
        [],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let result = Interpreter::new(&compiled.graph, input)
        .with_cost_policy(ReferenceCostPolicy::BorrowedIndexV1)
        .run();
    assert_eq!(
        result.invalid(),
        Some(&anvl_runtime::InvalidInput::TypeMismatch)
    );
    assert!(!result.complete());
}

#[test]
fn explicit_cost_policy_reaches_the_typed_live_source_boundary() {
    use anvl_runtime::{LiveOutputState, TypedOutcome};
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};
    let source = b"module main; fn main() -> u8 !{panic} { let bytes = [7_u8, 8_u8]; let i = 0_usize; bytes[i] }";
    for (target, bytes) in [(TargetPointerWidth::W32, 16), (TargetPointerWidth::W64, 24)] {
        let budget = || AdmissionBudget::new(AdmissionLimits::new(1_000_000, 10_000, 128).unwrap());
        let result = anvl_elaborate::execute_log_stream_source_with_cost_policy(
            source,
            target,
            vec![],
            "log-stream-0.1",
            &mut |_, _| panic!("no host call expected"),
            anvl_elaborate::CompilationLimits::default(),
            MachineLimits::generous()
                .with_value_elements(12)
                .with_value_bytes(bytes)
                .with_transitions(9),
            &mut budget(),
            &mut budget(),
            ReferenceCostPolicy::BorrowedIndexV1,
        )
        .unwrap();
        assert!(result.boundary_failure().is_none());
        assert_eq!(result.dispatched_calls(), 0);
        let LiveOutputState::Complete {
            outcome: TypedOutcome::Return(value),
            ..
        } = result.output().state()
        else {
            panic!("{result:?}")
        };
        assert_eq!(
            value.payload(),
            &RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 7
            }
        );
        assert_eq!(result.output().metrics().value_elements, 12);
    }
}
