//! Raw inout close controls: distinct parameters may target the same caller.
use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, BinderId, CallArgument,
    EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder, IntegerWidth,
    Interpreter, MachineInput, MachineLimits, Outcome, Parameter, ParameterMode, ResourceAbort,
    RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_semantic::DigestDescriptor;

fn subject(digit: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        "definition-v2",
        "sha256",
        &digit.to_string().repeat(64),
    )
    .unwrap()
}

fn byte(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    }
}

#[test]
fn consuming_entry_preserves_arity_rejection_and_missing_moved_outputs() {
    use anvl_runtime::InvalidInput;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for moved in [false, true] {
            let owner = subject('7');
            let left = BinderId::new(owner.clone(), 0, 0);
            let right = BinderId::new(owner.clone(), 0, 1);
            let mut builder =
                ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
            let body = builder
                .add_node(
                    owner.clone(),
                    if moved {
                        SemanticOp::Move {
                            binder: left.clone(),
                        }
                    } else {
                        SemanticOp::Literal(byte(9))
                    },
                )
                .unwrap();
            let entry = builder
                .add_definition(ExecutableDefinition::new(
                    owner,
                    [
                        Parameter::new(left, ParameterMode::Inout),
                        Parameter::new(right, ParameterMode::Inout),
                    ],
                    body,
                ))
                .unwrap();
            let graph = builder.finish(entry).unwrap();
            for (arguments, expected) in [
                (vec![], vec![]),
                (vec![byte(3)], vec![byte(3)]),
                (vec![byte(3), byte(7), byte(11)], vec![byte(3), byte(7)]),
            ] {
                let result = Interpreter::new(
                    &graph,
                    MachineInput::new(arguments, [], [], MachineLimits::generous()).unwrap(),
                )
                .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
                .run();
                assert!(!result.complete());
                assert_eq!(result.outcome(), None);
                assert_eq!(result.limit(), None);
                assert_eq!(result.invalid(), Some(&InvalidInput::TypeMismatch));
                assert_eq!(result.inout_outputs(), expected);
                assert_eq!(result.audit().transitions(), 0);
                assert_eq!(result.audit().value_elements(), 0);
                assert_eq!(result.audit().value_bytes(), 0);
            }
            let result = Interpreter::new(
                &graph,
                MachineInput::new([byte(3), byte(7)], [], [], MachineLimits::generous()).unwrap(),
            )
            .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
            .run();
            assert!(result.complete());
            assert_eq!(result.invalid(), None);
            assert_eq!(
                result.outcome(),
                Some(&Outcome::Return(byte(if moved { 3 } else { 9 })))
            );
            assert_eq!(
                result.inout_outputs(),
                if moved {
                    vec![byte(7)]
                } else {
                    vec![byte(3), byte(7)]
                }
            );
            assert_eq!(result.audit().transitions(), 1);
        }
    }
}

#[test]
fn duplicate_caller_targets_keep_the_last_available_update() {
    // Distinct parameter binders are required even in raw graphs. Source
    // admission need not allow either duplicate actuals or moving an inout.
    for (moved, expected, elements, bytes, transitions) in [
        ([false, false], 22, 9, 6, 9),
        ([true, false], 22, 8, 5, 8),
        ([false, true], 11, 8, 5, 8),
        ([true, true], 3, 7, 4, 7),
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let caller = subject('a');
            let callee = subject('b');
            let actual = BinderId::new(caller.clone(), 0, 0);
            let parameters = [
                BinderId::new(callee.clone(), 0, 0),
                BinderId::new(callee.clone(), 0, 1),
            ];
            let mut builder =
                ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
            let mut statements = Vec::new();
            for ((parameter, moved), replacement) in parameters.iter().zip(moved).zip([11, 22]) {
                let operation = if moved {
                    SemanticOp::Move {
                        binder: parameter.clone(),
                    }
                } else {
                    let value = builder
                        .add_node(callee.clone(), SemanticOp::Literal(byte(replacement)))
                        .unwrap();
                    SemanticOp::LocalWrite {
                        binder: parameter.clone(),
                        value,
                    }
                };
                statements.push(builder.add_node(callee.clone(), operation).unwrap());
            }
            let unit = builder
                .add_node(callee.clone(), SemanticOp::Literal(RuntimeValue::Unit))
                .unwrap();
            let body = builder
                .add_node(
                    callee.clone(),
                    SemanticOp::Block {
                        statements: statements.into_boxed_slice(),
                        tail: Some(unit),
                    },
                )
                .unwrap();
            let function = builder
                .add_definition(ExecutableDefinition::new(
                    callee,
                    parameters.map(|binder| Parameter::new(binder, ParameterMode::Inout)),
                    body,
                ))
                .unwrap();
            let captured = builder
                .add_node(
                    caller.clone(),
                    SemanticOp::LocalRead {
                        binder: actual.clone(),
                    },
                )
                .unwrap();
            let call = builder
                .add_node(
                    caller.clone(),
                    SemanticOp::Call {
                        definition: function,
                        arguments: vec![
                            CallArgument::new(captured, ParameterMode::Inout, Some(actual.clone())),
                            CallArgument::new(captured, ParameterMode::Inout, Some(actual.clone())),
                        ]
                        .into(),
                    },
                )
                .unwrap();
            let entry = builder
                .add_definition(ExecutableDefinition::new(
                    caller,
                    [Parameter::new(actual, ParameterMode::Inout)],
                    call,
                ))
                .unwrap();
            let graph = builder.finish(entry).unwrap();
            let observed = Interpreter::new(
                &graph,
                MachineInput::new([byte(3)], [], [], MachineLimits::generous()).unwrap(),
            )
            .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
            .run();

            assert!(observed.complete(), "{target:?} {moved:?}: {observed:?}");
            assert_eq!(
                observed.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unit))
            );
            assert_eq!(observed.inout_outputs(), &[byte(expected)]);
            assert_eq!(observed.invalid(), None);
            assert_eq!(observed.limit(), None);
            assert!(observed.host_events().is_empty());
            assert!(observed.allocation_events().is_empty());
            assert!(observed.audit().drops().is_empty());
            assert!(observed.audit().temporary_drops().is_empty());
            assert_eq!(observed.audit().heap_objects(), 0);
            // Two argument reads, one or two charges per statement, the unit
            // tail, and two unit-valued call completions; close adds no charge.
            assert_eq!(
                (
                    observed.audit().value_elements(),
                    observed.audit().value_bytes(),
                    observed.audit().transitions(),
                ),
                (elements, bytes, transitions)
            );
            assert_eq!(observed.audit().maximum_locals(), 3);
            assert_eq!(observed.audit().maximum_call_frames(), 1);
        }
    }
}

#[test]
fn explicit_callee_return_commits_inout_and_resumes_the_caller() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let caller = subject('c');
        let callee = subject('d');
        let actual = BinderId::new(caller.clone(), 0, 0);
        let parameter = BinderId::new(callee.clone(), 0, 0);
        let mut builder =
            ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
        let mut writes = Vec::new();
        for replacement in [17, 99] {
            let value = builder
                .add_node(callee.clone(), SemanticOp::Literal(byte(replacement)))
                .unwrap();
            writes.push(
                builder
                    .add_node(
                        callee.clone(),
                        SemanticOp::LocalWrite {
                            binder: parameter.clone(),
                            value,
                        },
                    )
                    .unwrap(),
            );
        }
        let returned_value = builder
            .add_node(callee.clone(), SemanticOp::Literal(byte(5)))
            .unwrap();
        let returned = builder
            .add_node(callee.clone(), SemanticOp::Return(returned_value))
            .unwrap();
        let body = builder
            .add_node(
                callee.clone(),
                SemanticOp::Block {
                    statements: vec![writes[0], returned, writes[1]].into(),
                    tail: None,
                },
            )
            .unwrap();
        let function = builder
            .add_definition(ExecutableDefinition::new(
                callee,
                [Parameter::new(parameter, ParameterMode::Inout)],
                body,
            ))
            .unwrap();
        let captured = builder
            .add_node(
                caller.clone(),
                SemanticOp::LocalRead {
                    binder: actual.clone(),
                },
            )
            .unwrap();
        let call = builder
            .add_node(
                caller.clone(),
                SemanticOp::Call {
                    definition: function,
                    arguments: vec![CallArgument::new(
                        captured,
                        ParameterMode::Inout,
                        Some(actual.clone()),
                    )]
                    .into(),
                },
            )
            .unwrap();
        let resumed = builder
            .add_node(caller.clone(), SemanticOp::Literal(byte(42)))
            .unwrap();
        let root = builder
            .add_node(
                caller.clone(),
                SemanticOp::Block {
                    statements: vec![call].into(),
                    tail: Some(resumed),
                },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(
                caller,
                [Parameter::new(actual, ParameterMode::Inout)],
                root,
            ))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let observed = Interpreter::new(
            &graph,
            MachineInput::new([byte(3)], [], [], MachineLimits::generous()).unwrap(),
        )
        .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
        .run();

        assert!(observed.complete(), "{target:?}: {observed:?}");
        // Returning 5 belongs to the callee; the caller still evaluates 42.
        assert_eq!(observed.outcome(), Some(&Outcome::Return(byte(42))));
        assert_eq!(observed.inout_outputs(), &[byte(17)]);
        assert_eq!(observed.invalid(), None);
        assert_eq!(observed.limit(), None);
        assert!(observed.host_events().is_empty());
        assert!(observed.allocation_events().is_empty());
        assert!(observed.audit().drops().is_empty());
        assert!(observed.audit().temporary_drops().is_empty());
        assert_eq!(observed.audit().heap_objects(), 0);
        // Argument 3, literal/write 17, literal/completion 5, and literal/
        // completion 42: seven byte-shaped charges, nine entered nodes.
        assert_eq!(
            (
                observed.audit().value_elements(),
                observed.audit().value_bytes(),
                observed.audit().transitions(),
            ),
            (7, 7, 9)
        );
        assert_eq!(observed.audit().maximum_locals(), 2);
        assert_eq!(observed.audit().maximum_call_frames(), 1);
    }
}

#[test]
fn nested_resource_abort_commits_inout_without_ordinary_unwind() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut builder =
            ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
        let mut nested = None;
        // Build the inner function, its caller, then the entry. Both inout
        // values must cross two close_call boundaries before observation.
        for (owner, later_value) in [(subject('e'), 0), (subject('f'), 99), (subject('1'), 88)] {
            let parameters = [
                BinderId::new(owner.clone(), 0, 0),
                BinderId::new(owner.clone(), 0, 1),
            ];
            let root = if let Some(definition) = nested {
                let mut arguments = Vec::new();
                for binder in &parameters {
                    let captured = builder
                        .add_node(
                            owner.clone(),
                            SemanticOp::LocalRead {
                                binder: binder.clone(),
                            },
                        )
                        .unwrap();
                    arguments.push(CallArgument::new(
                        captured,
                        ParameterMode::Inout,
                        Some(binder.clone()),
                    ));
                }
                let call = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Call {
                            definition,
                            arguments: arguments.into(),
                        },
                    )
                    .unwrap();
                let later = builder
                    .add_node(owner.clone(), SemanticOp::Literal(byte(later_value)))
                    .unwrap();
                let later_write = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::LocalWrite {
                            binder: parameters[0].clone(),
                            value: later,
                        },
                    )
                    .unwrap();
                builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Block {
                            statements: vec![call, later_write].into(),
                            tail: None,
                        },
                    )
                    .unwrap()
            } else {
                let mut statements = Vec::new();
                for (binder, replacement) in parameters.iter().zip([17, 22]) {
                    let value = builder
                        .add_node(owner.clone(), SemanticOp::Literal(byte(replacement)))
                        .unwrap();
                    statements.push(
                        builder
                            .add_node(
                                owner.clone(),
                                SemanticOp::LocalWrite {
                                    binder: binder.clone(),
                                    value,
                                },
                            )
                            .unwrap(),
                    );
                }
                let unit = builder
                    .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
                    .unwrap();
                let abort = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Allocate {
                            operation: AllocationOperation::Box,
                            arguments: vec![unit].into(),
                        },
                    )
                    .unwrap();
                let body = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Block {
                            statements: statements.into(),
                            tail: Some(abort),
                        },
                    )
                    .unwrap();
                let live = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Literal(RuntimeValue::Text("live".into())),
                    )
                    .unwrap();
                builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Let {
                            binder: BinderId::new(owner.clone(), 1, 0),
                            initializer: live,
                            body,
                            affine: true,
                        },
                    )
                    .unwrap()
            };
            nested = Some(
                builder
                    .add_definition(ExecutableDefinition::new(
                        owner,
                        parameters.map(|binder| Parameter::new(binder, ParameterMode::Inout)),
                        root,
                    ))
                    .unwrap(),
            );
        }
        let graph = builder.finish(nested.unwrap()).unwrap();
        let failure = AllocationTranscriptEntry::new(
            0,
            AllocationOperation::Box,
            1,
            AllocationResponse::Failure,
        );
        let observed = Interpreter::new(
            &graph,
            MachineInput::new(
                [byte(3), byte(4)],
                [failure.clone()],
                [],
                MachineLimits::generous(),
            )
            .unwrap(),
        )
        .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
        .run();

        assert!(observed.complete(), "{target:?}: {observed:?}");
        assert_eq!(
            observed.outcome(),
            Some(&Outcome::ResourceAbort(ResourceAbort::OutOfMemory))
        );
        assert_eq!(observed.inout_outputs(), &[byte(17), byte(22)]);
        assert_eq!(observed.allocation_events(), &[failure]);
        assert_eq!(observed.invalid(), None);
        assert_eq!(observed.limit(), None);
        assert!(observed.host_events().is_empty());
        // A live affine text binding makes an ordinary unwind observable.
        assert!(observed.audit().drops().is_empty());
        assert!(observed.audit().temporary_drops().is_empty());
        assert_eq!(observed.audit().heap_objects(), 0);
        // Four byte argument reads, two literal/write pairs, unit allocation
        // input, and four-byte live text; no call completion charges on abort.
        assert_eq!(
            (
                observed.audit().value_elements(),
                observed.audit().value_bytes(),
                observed.audit().transitions(),
            ),
            (10, 12, 17)
        );
        assert_eq!(observed.audit().maximum_locals(), 7);
        assert_eq!(observed.audit().maximum_call_frames(), 2);
    }
}

#[test]
fn inout_aggregate_snapshots_preserve_early_values_and_raw_copyback_places() {
    for (case, mismatched_place, later_mode, keep_later) in [
        ("matched", false, ParameterMode::Read, false),
        ("mismatched", true, ParameterMode::Read, true),
        ("duplicate", false, ParameterMode::Inout, true),
    ] {
        for replace in [false, true] {
            for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
                let caller = subject('2');
                let callee = subject('3');
                let actual = BinderId::new(caller.clone(), 0, 0);
                let other = BinderId::new(caller.clone(), 0, 1);
                let first = BinderId::new(callee.clone(), 0, 0);
                let later = BinderId::new(callee.clone(), 0, 1);
                let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
                    .target_pointer_width(target);
                let first_read = builder
                    .add_node(
                        callee.clone(),
                        SemanticOp::LocalRead {
                            binder: first.clone(),
                        },
                    )
                    .unwrap();
                let later_read = builder
                    .add_node(
                        callee.clone(),
                        SemanticOp::LocalRead {
                            binder: later.clone(),
                        },
                    )
                    .unwrap();
                let body = builder
                    .add_node(
                        callee.clone(),
                        SemanticOp::Tuple(vec![first_read, later_read].into()),
                    )
                    .unwrap();
                let function = builder
                    .add_definition(ExecutableDefinition::new(
                        callee,
                        [
                            Parameter::new(first, ParameterMode::Inout),
                            Parameter::new(later, later_mode),
                        ],
                        body,
                    ))
                    .unwrap();
                let captured = builder
                    .add_node(
                        caller.clone(),
                        SemanticOp::LocalRead {
                            binder: actual.clone(),
                        },
                    )
                    .unwrap();
                let mutation = if replace {
                    let replacement = builder
                        .add_node(
                            caller.clone(),
                            SemanticOp::Literal(RuntimeValue::Array(vec![byte(7), byte(8)].into())),
                        )
                        .unwrap();
                    SemanticOp::LocalWrite {
                        binder: actual.clone(),
                        value: replacement,
                    }
                } else {
                    let replacement = builder
                        .add_node(caller.clone(), SemanticOp::Literal(byte(7)))
                        .unwrap();
                    let index = builder
                        .add_node(
                            caller.clone(),
                            SemanticOp::Literal(RuntimeValue::Unsigned {
                                width: match target {
                                    TargetPointerWidth::W32 => IntegerWidth::Pointer32,
                                    TargetPointerWidth::W64 => IntegerWidth::Pointer64,
                                },
                                value: 0,
                            }),
                        )
                        .unwrap();
                    SemanticOp::IndexWrite {
                        binder: actual.clone(),
                        value: replacement,
                        index,
                    }
                };
                let mutation = builder.add_node(caller.clone(), mutation).unwrap();
                let changed_read = builder
                    .add_node(
                        caller.clone(),
                        SemanticOp::LocalRead {
                            binder: actual.clone(),
                        },
                    )
                    .unwrap();
                let changed_argument = builder
                    .add_node(
                        caller.clone(),
                        SemanticOp::Block {
                            statements: vec![mutation].into(),
                            tail: Some(changed_read),
                        },
                    )
                    .unwrap();
                let call = builder
                    .add_node(
                        caller.clone(),
                        SemanticOp::Call {
                            definition: function,
                            arguments: vec![
                                CallArgument::new(
                                    captured,
                                    ParameterMode::Inout,
                                    Some(if mismatched_place {
                                        other.clone()
                                    } else {
                                        actual.clone()
                                    }),
                                ),
                                CallArgument::new(
                                    changed_argument,
                                    later_mode,
                                    (later_mode == ParameterMode::Inout).then(|| actual.clone()),
                                ),
                            ]
                            .into(),
                        },
                    )
                    .unwrap();
                let entry = builder
                    .add_definition(ExecutableDefinition::new(
                        caller,
                        [
                            Parameter::new(actual, ParameterMode::Inout),
                            Parameter::new(other, ParameterMode::Inout),
                        ],
                        call,
                    ))
                    .unwrap();
                let graph = builder.finish(entry).unwrap();
                let original = RuntimeValue::Array(vec![byte(1), byte(2)].into());
                let untouched = RuntimeValue::Array(vec![byte(9), byte(9)].into());
                let changed = RuntimeValue::Array(if replace {
                    vec![byte(7), byte(8)].into()
                } else {
                    vec![byte(7), byte(2)].into()
                });
                let observed = Interpreter::new(
                    &graph,
                    MachineInput::new(
                        [original.clone(), untouched.clone()],
                        [],
                        [],
                        MachineLimits::generous(),
                    )
                    .unwrap(),
                )
                .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
                .run();

                assert!(
                    observed.complete(),
                    "{case} {replace} {target:?}: {observed:?}"
                );
                assert_eq!(
                    observed.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Tuple(
                        vec![original.clone(), changed.clone()].into()
                    )))
                );
                // Matching places restore the captured value; raw mismatch
                // copies A's captured value to B. Duplicate A targets commit
                // the later parameter last, not the earlier snapshot.
                assert_eq!(
                    observed.inout_outputs(),
                    &[
                        if keep_later {
                            changed
                        } else {
                            original.clone()
                        },
                        if mismatched_place {
                            original
                        } else {
                            untouched
                        },
                    ]
                );
                assert_eq!(observed.invalid(), None);
                assert_eq!(observed.limit(), None);
                assert!(observed.host_events().is_empty());
                assert!(observed.allocation_events().is_empty());
                assert!(observed.audit().drops().is_empty());
                assert!(observed.audit().temporary_drops().is_empty());
                // Four array reads and three tuple evaluations cost 33
                // elements/20 bytes. Replacement adds two array charges;
                // indexed mutation adds byte, pointer, and unit charges.
                let expected_charges = match (replace, target) {
                    (true, _) => (39, 24, 9),
                    (false, TargetPointerWidth::W32) => (36, 25, 10),
                    (false, TargetPointerWidth::W64) => (36, 29, 10),
                };
                assert_eq!(
                    (
                        observed.audit().value_elements(),
                        observed.audit().value_bytes(),
                        observed.audit().transitions(),
                    ),
                    expected_charges
                );
            }
        }
    }
}
