use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, BinaryOperator, BinderId,
    CallArgument, ContractPhase, ContractProofStatus, EXECUTABLE_GRAPH_SCHEMA, EvaluationLimit,
    ExecutableDefinition, ExecutableGraphBuilder, ExecutableNodeFacts, HostResponse,
    HostTranscriptEntry, IntegerWidth, Interpreter, InvalidInput, MachineInput, MachineLimits,
    PanicPayload, Parameter, ParameterMode, ResourceAbort, RuntimeNominalSubjects, RuntimeValue,
    SemanticOp, TargetPointerWidth,
};
use anvl_semantic::{AccessTransition, DigestDescriptor, ValueCategory};
use anvl_ssa::{
    Block, BlockId, Constant, Edge, EdgeArgument, EdgeId, Function, FunctionSignature, Instruction,
    LoweringError, LoweringParameter, LoweringSignature, Operation, Ownership, PureOperation,
    ResultDef, SsaInterpreter, SsaLimits, SsaType, SwitchCase, Terminator, ValueId,
    VerificationCode, VerificationError, link_program, lower_program, verify,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};

fn subject(byte: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        "definition-v2",
        "sha256",
        &byte.to_string().repeat(64),
    )
    .unwrap()
}

#[test]
fn explicit_return_runs_ensures_with_the_result_binder() {
    let owner = subject('3');
    let result_binder = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let seven = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 7,
            }),
        )
        .unwrap();
    let early_return = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, [], 1),
            SemanticOp::Return(seven),
        )
        .unwrap();
    let returned = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, [], 2),
            SemanticOp::LocalRead {
                binder: result_binder.clone(),
            },
        )
        .unwrap();
    let expected = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, [], 3),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 7,
            }),
        )
        .unwrap();
    let equal = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, [], 4),
            SemanticOp::Binary {
                operator: BinaryOperator::Equal,
                left: returned,
                right: expected,
            },
        )
        .unwrap();
    let ensure = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [Effect::Panic], 5),
            SemanticOp::ContractCheck {
                phase: ContractPhase::Ensures,
                ordinal: 0,
                proof_status: ContractProofStatus::Unknown,
                condition: equal,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(
            ExecutableDefinition::new(owner, [], early_return).contracts(
                [],
                [ensure],
                Some(result_binder),
            ),
        )
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([], ty(PrimitiveType::I32), [Effect::Panic]),
        )],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn host_request_response_and_event_order_agree() {
    let owner = subject('4');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::U64, [Effect::Io], 0),
            SemanticOp::HostCall {
                capability: "clock".into(),
                operation: "now".into(),
                arguments: Box::new([]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], body))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let response = RuntimeValue::Unsigned {
        width: IntegerWidth::W64,
        value: 42,
    };
    let input = MachineInput::new(
        [],
        [],
        [HostTranscriptEntry::new(
            0,
            "clock",
            "now",
            [],
            HostResponse::Value(response),
        )],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([], ty(PrimitiveType::U64), [Effect::Io]),
        )],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn fallible_allocation_success_failure_and_nominal_result_agree() {
    let owner = subject('5');
    let nominals = RuntimeNominalSubjects::new(subject('e'), subject('f'));
    let mut builder =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).runtime_nominals(nominals);
    let value = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let body = builder
        .add_node(
            owner.clone(),
            SemanticOp::Allocate {
                operation: AllocationOperation::TryBox,
                arguments: Box::new([value]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], body))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([], ty(PrimitiveType::Unit), [Effect::Alloc]),
        )],
        limits(),
    )
    .unwrap();
    for response in [AllocationResponse::Success, AllocationResponse::Failure] {
        let input = MachineInput::new(
            [],
            [AllocationTranscriptEntry::new(
                0,
                AllocationOperation::TryBox,
                1,
                response,
            )],
            [],
            MachineLimits::generous(),
        )
        .unwrap();
        let source = Interpreter::new(&graph, input.clone()).run();
        let ssa = SsaInterpreter::new(&program, input).run();
        assert_eq!(source.semantic_observation(), ssa);
    }
}

#[test]
fn text_from_char_requests_utf8_bytes_and_aborts_on_allocation_failure() {
    use anvl_runtime::Outcome;
    let operation = AllocationOperation::TextFromChar;
    for (scalar, text, bytes) in [
        ('\0', "\0", 1),
        ('é', "é", 2),
        ('水', "水", 3),
        ('🦀', "🦀", 4),
    ] {
        let owner = subject('5');
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let value = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::Char, [], 0),
                SemanticOp::Literal(RuntimeValue::Character(scalar)),
            )
            .unwrap();
        let body = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::Text, [Effect::Alloc], 1),
                SemanticOp::Allocate {
                    operation,
                    arguments: Box::new([value]),
                },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(owner, [], body))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let signature = LoweringSignature::new([], ty(PrimitiveType::Text), [Effect::Alloc]);
        let program = lower_program(&graph, [(entry, signature)], limits()).unwrap();
        for (response, expected) in [
            (
                AllocationResponse::Success,
                Outcome::Return(RuntimeValue::Text(text.into())),
            ),
            (
                AllocationResponse::Failure,
                Outcome::ResourceAbort(ResourceAbort::OutOfMemory),
            ),
        ] {
            let input = MachineInput::new(
                [],
                [AllocationTranscriptEntry::new(
                    0, operation, bytes, response,
                )],
                [],
                MachineLimits::generous(),
            )
            .unwrap();
            let source = Interpreter::new(&graph, input.clone()).run();
            let ssa = SsaInterpreter::new(&program, input).run();
            assert_eq!(source.outcome(), Some(&expected));
            assert_eq!(ssa, source.semantic_observation());
        }
    }
}

#[test]
fn text_from_char_verifies_arity_operand_result_and_effect() {
    use PrimitiveType::{Char, Text, U32};
    use anvl_ssa::{VerificationCode, VerificationError};
    let check = |input, arity, output, effects: &[Effect]| {
        let owner = subject('5');
        let input = ty(input);
        let result = ty(output);
        let function = Function::new(
            owner.clone(),
            FunctionSignature::new([input.clone()], result.clone()),
            effects.iter().copied(),
        )
        .blocks([Block::new(
            BlockId::new(0),
            [ResultDef::new(ValueId::new(0), input, Ownership::Copy)],
            [Instruction::new(
                [ResultDef::new(
                    ValueId::new(1),
                    result.clone(),
                    Ownership::Copy,
                )],
                Operation::Allocate {
                    operation: AllocationOperation::TextFromChar,
                    arguments: vec![ValueId::new(0); arity].into_boxed_slice(),
                    result_type: result,
                },
                Some(anvl_runtime::NodeSubject::new(owner, 0)),
                None,
            )],
            Terminator::Return(ValueId::new(1)),
        )]);
        verify(function, limits())
    };
    let alloc = &[Effect::Alloc];
    check(Char, 1, Text, alloc).unwrap();
    for (input, count, result) in [
        (Char, 0, Text),
        (Char, 2, Text),
        (Text, 1, Text),
        (U32, 1, Text),
        (Char, 1, Char),
    ] {
        assert_eq!(
            check(input, count, result, alloc).unwrap_err(),
            VerificationError::Invalid(VerificationCode::Operation)
        );
    }
    assert_eq!(
        check(Char, 1, Text, &[]).unwrap_err(),
        VerificationError::Invalid(VerificationCode::Effect)
    );
}

#[test]
fn while_loop_zero_one_and_many_iterations_agree() {
    for iterations in [0_u128, 1, 4] {
        let owner = subject('6');
        let limit_binder = BinderId::new(owner.clone(), 0, 0);
        let counter_binder = BinderId::new(owner.clone(), 0, 1);
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let zero = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [], 0),
                SemanticOp::Literal(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: 0,
                }),
            )
            .unwrap();
        let counter_for_condition = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [], 1),
                SemanticOp::LocalRead {
                    binder: counter_binder.clone(),
                },
            )
            .unwrap();
        let limit = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [], 2),
                SemanticOp::LocalRead {
                    binder: limit_binder.clone(),
                },
            )
            .unwrap();
        let condition = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::Bool, [], 3),
                SemanticOp::Binary {
                    operator: BinaryOperator::Less,
                    left: counter_for_condition,
                    right: limit,
                },
            )
            .unwrap();
        let counter_for_add = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [], 4),
                SemanticOp::LocalRead {
                    binder: counter_binder.clone(),
                },
            )
            .unwrap();
        let one = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [], 5),
                SemanticOp::Literal(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: 1,
                }),
            )
            .unwrap();
        let increment = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [Effect::Panic], 6),
                SemanticOp::Binary {
                    operator: BinaryOperator::Add,
                    left: counter_for_add,
                    right: one,
                },
            )
            .unwrap();
        let body = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::Unit, [Effect::Panic], 7),
                SemanticOp::LocalWrite {
                    binder: counter_binder.clone(),
                    value: increment,
                },
            )
            .unwrap();
        let loop_node = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::Unit, [Effect::Panic], 8),
                SemanticOp::While { condition, body },
            )
            .unwrap();
        let final_counter = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [], 9),
                SemanticOp::LocalRead {
                    binder: counter_binder.clone(),
                },
            )
            .unwrap();
        let loop_then_result = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [Effect::Panic], 10),
                SemanticOp::Block {
                    statements: Box::new([loop_node]),
                    tail: Some(final_counter),
                },
            )
            .unwrap();
        let root = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [Effect::Panic], 11),
                SemanticOp::Let {
                    binder: counter_binder,
                    initializer: zero,
                    body: loop_then_result,
                    affine: false,
                },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(
                owner,
                [Parameter::new(limit_binder.clone(), ParameterMode::Read)],
                root,
            ))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let input = MachineInput::new(
            [RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: iterations,
            }],
            [],
            [],
            MachineLimits::generous(),
        )
        .unwrap();
        let source = Interpreter::new(&graph, input.clone()).run();
        let program = lower_program(
            &graph,
            [(
                entry,
                LoweringSignature::new(
                    [LoweringParameter::new(
                        limit_binder,
                        ty(PrimitiveType::U32),
                        Ownership::Copy,
                    )],
                    ty(PrimitiveType::U32),
                    [Effect::Panic],
                ),
            )],
            limits(),
        )
        .unwrap();
        let ssa = SsaInterpreter::new(&program, input).run();
        assert_eq!(source.semantic_observation(), ssa);
    }
}

#[test]
fn target_pointer_width_mismatch_is_rejected_by_both_engines() {
    let owner = subject('7');
    let parameter = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
        .target_pointer_width(TargetPointerWidth::W32);
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Usize, [], 0),
            SemanticOp::LocalRead {
                binder: parameter.clone(),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(
            owner,
            [Parameter::new(parameter.clone(), ParameterMode::Read)],
            body,
        ))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer64,
            value: 1,
        }],
        [],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new(
                [LoweringParameter::new(
                    parameter,
                    ty(PrimitiveType::Usize),
                    Ownership::Copy,
                )],
                ty(PrimitiveType::Usize),
                [],
            ),
        )],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.invalid(), Some(&InvalidInput::TypeMismatch));
    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn transition_limit_is_explicit_and_deterministic() {
    let owner = subject('8');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [], 0),
            SemanticOp::Literal(RuntimeValue::Unit),
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], body))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input =
        MachineInput::new([], [], [], MachineLimits::generous().with_transitions(1)).unwrap();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([], ty(PrimitiveType::Unit), []),
        )],
        limits(),
    )
    .unwrap();
    let first = SsaInterpreter::new(&program, input.clone()).run();
    let second = SsaInterpreter::new(&program, input).run();

    assert_eq!(first, second);
    assert!(!first.complete());
    assert_eq!(first.limit(), Some(EvaluationLimit::Transitions));
}

#[test]
fn infallible_allocation_failure_is_an_immediate_resource_abort() {
    let owner = subject('9');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let value = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let body = builder
        .add_node(
            owner.clone(),
            SemanticOp::Allocate {
                operation: AllocationOperation::Box,
                arguments: Box::new([value]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], body))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [],
        [AllocationTranscriptEntry::new(
            0,
            AllocationOperation::Box,
            1,
            AllocationResponse::Failure,
        )],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([], ty(PrimitiveType::Unit), [Effect::Alloc]),
        )],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(
        source.outcome(),
        Some(&anvl_runtime::Outcome::ResourceAbort(
            ResourceAbort::OutOfMemory
        ))
    );
    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn resource_abort_preserves_committed_entry_inout_state_across_active_call() {
    let callee_owner = subject('8');
    let owner = subject('9');
    let parameter = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let seven = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 7,
            }),
        )
        .unwrap();
    let write = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [], 1),
            SemanticOp::LocalWrite {
                binder: parameter.clone(),
                value: seven,
            },
        )
        .unwrap();
    let value = builder
        .add_node(
            callee_owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unit),
        )
        .unwrap();
    let allocation = builder
        .add_node(
            callee_owner.clone(),
            SemanticOp::Allocate {
                operation: AllocationOperation::Box,
                arguments: Box::new([value]),
            },
        )
        .unwrap();
    let callee = builder
        .add_definition(ExecutableDefinition::new(callee_owner, [], allocation))
        .unwrap();
    let call = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [Effect::Alloc], 3),
            SemanticOp::Call {
                definition: callee,
                arguments: Box::new([]),
            },
        )
        .unwrap();
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [Effect::Alloc], 4),
            SemanticOp::Block {
                statements: Box::new([write]),
                tail: Some(call),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(
            owner,
            [Parameter::new(parameter.clone(), ParameterMode::Inout)],
            body,
        ))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [RuntimeValue::Signed {
            width: IntegerWidth::W32,
            value: 0,
        }],
        [AllocationTranscriptEntry::new(
            0,
            AllocationOperation::Box,
            1,
            AllocationResponse::Failure,
        )],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let program = lower_program(
        &graph,
        [
            (
                callee,
                LoweringSignature::new([], ty(PrimitiveType::Unit), [Effect::Alloc]),
            ),
            (
                entry,
                LoweringSignature::new(
                    [
                        LoweringParameter::new(parameter, ty(PrimitiveType::I32), Ownership::Copy)
                            .with_mode(ParameterMode::Inout),
                    ],
                    ty(PrimitiveType::Unit),
                    [Effect::Alloc],
                ),
            ),
        ],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(
        source.inout_outputs(),
        [RuntimeValue::Signed {
            width: IntegerWidth::W32,
            value: 7,
        }]
    );
    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn nested_byte_array_inout_survives_resource_abort_in_active_leaf() {
    let byte = |value| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    };
    let initial = RuntimeValue::Array([byte(7), byte(8)].into());
    let changed = RuntimeValue::Array([byte(9), byte(8)].into());
    let array_type = CanonicalType::Array {
        element: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
        length: 2,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut builder =
            ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
        let mut previous = None;
        let mut signatures = Vec::new();
        for owner in [subject('1'), subject('2'), subject('3')] {
            let binder = BinderId::new(owner.clone(), 0, 0);
            let body = if let Some(callee) = previous {
                let read = builder
                    .add_typed_node(
                        owner.clone(),
                        typed_facts(array_type.clone(), [], 0),
                        SemanticOp::LocalRead {
                            binder: binder.clone(),
                        },
                    )
                    .unwrap();
                builder
                    .add_typed_node(
                        owner.clone(),
                        facts(PrimitiveType::Unit, [Effect::Alloc], 1),
                        SemanticOp::Call {
                            definition: callee,
                            arguments: Box::new([CallArgument::new(
                                read,
                                ParameterMode::Inout,
                                Some(binder.clone()),
                            )]),
                        },
                    )
                    .unwrap()
            } else {
                let elements = [9, 8].map(|value| {
                    builder
                        .add_typed_node(
                            owner.clone(),
                            facts(PrimitiveType::U8, [], value),
                            SemanticOp::Literal(byte(value.into())),
                        )
                        .unwrap()
                });
                let value = builder
                    .add_typed_node(
                        owner.clone(),
                        typed_facts(array_type.clone(), [], 0),
                        SemanticOp::Array(Box::new(elements)),
                    )
                    .unwrap();
                let write = builder
                    .add_typed_node(
                        owner.clone(),
                        facts(PrimitiveType::Unit, [], 1),
                        SemanticOp::LocalWrite {
                            binder: binder.clone(),
                            value,
                        },
                    )
                    .unwrap();
                let unit = builder
                    .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
                    .unwrap();
                let allocation = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Allocate {
                            operation: AllocationOperation::Box,
                            arguments: Box::new([unit]),
                        },
                    )
                    .unwrap();
                builder
                    .add_typed_node(
                        owner.clone(),
                        facts(PrimitiveType::Unit, [Effect::Alloc], 4),
                        SemanticOp::Block {
                            statements: Box::new([write]),
                            tail: Some(allocation),
                        },
                    )
                    .unwrap()
            };
            let definition = builder
                .add_definition(ExecutableDefinition::new(
                    owner,
                    [Parameter::new(binder.clone(), ParameterMode::Inout)],
                    body,
                ))
                .unwrap();
            signatures.push((
                definition,
                LoweringSignature::new(
                    [LoweringParameter::new(
                        binder,
                        SsaType::Language(array_type.clone()),
                        Ownership::Copy,
                    )
                    .with_mode(ParameterMode::Inout)],
                    ty(PrimitiveType::Unit),
                    [Effect::Alloc],
                ),
            ));
            previous = Some(definition);
        }
        // Low-level allocation fixture, not a claim that source lowers Box yet.
        let graph = builder.finish(previous.unwrap()).unwrap();
        let program = lower_program(&graph, signatures, limits()).unwrap();
        let input = MachineInput::new(
            [initial.clone()],
            [AllocationTranscriptEntry::new(
                0,
                AllocationOperation::Box,
                1,
                AllocationResponse::Failure,
            )],
            [],
            MachineLimits::generous(),
        )
        .unwrap();
        let reference = Interpreter::new(&graph, input.clone())
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new(&program, input).run();
        for output in [&reference, &ssa] {
            assert!(output.complete());
            assert_eq!(
                output.outcome(),
                Some(&anvl_runtime::Outcome::ResourceAbort(
                    ResourceAbort::OutOfMemory
                ))
            );
            assert_eq!(output.inout_outputs(), std::slice::from_ref(&changed));
            assert_eq!(output.allocation_events().len(), 1);
        }
        assert_eq!(reference, ssa);
    }
}

#[test]
fn nested_inout_updates_propagate_through_panic_unwind() {
    let inner_owner = subject('a');
    let outer_owner = subject('b');
    let entry_owner = subject('c');
    let inner_binder = BinderId::new(inner_owner.clone(), 0, 0);
    let outer_binder = BinderId::new(outer_owner.clone(), 0, 0);
    let entry_binder = BinderId::new(entry_owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let two = builder
        .add_typed_node(
            inner_owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 2,
            }),
        )
        .unwrap();
    let write = builder
        .add_typed_node(
            inner_owner.clone(),
            facts(PrimitiveType::Unit, [], 1),
            SemanticOp::LocalWrite {
                binder: inner_binder.clone(),
                value: two,
            },
        )
        .unwrap();
    let maximum = builder
        .add_typed_node(
            inner_owner.clone(),
            facts(PrimitiveType::I32, [], 2),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: i32::MAX.into(),
            }),
        )
        .unwrap();
    let overflow = builder
        .add_typed_node(
            inner_owner.clone(),
            facts(PrimitiveType::I32, [Effect::Panic], 3),
            SemanticOp::Binary {
                operator: BinaryOperator::Add,
                left: maximum,
                right: two,
            },
        )
        .unwrap();
    let inner_body = builder
        .add_typed_node(
            inner_owner.clone(),
            facts(PrimitiveType::I32, [Effect::Panic], 4),
            SemanticOp::Block {
                statements: Box::new([write]),
                tail: Some(overflow),
            },
        )
        .unwrap();
    let inner = builder
        .add_definition(ExecutableDefinition::new(
            inner_owner,
            [Parameter::new(inner_binder.clone(), ParameterMode::Inout)],
            inner_body,
        ))
        .unwrap();
    let outer_read = builder
        .add_typed_node(
            outer_owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::LocalRead {
                binder: outer_binder.clone(),
            },
        )
        .unwrap();
    let outer_body = builder
        .add_typed_node(
            outer_owner.clone(),
            facts(PrimitiveType::I32, [Effect::Panic], 1),
            SemanticOp::Call {
                definition: inner,
                arguments: Box::new([CallArgument::new(
                    outer_read,
                    ParameterMode::Inout,
                    Some(outer_binder.clone()),
                )]),
            },
        )
        .unwrap();
    let outer = builder
        .add_definition(ExecutableDefinition::new(
            outer_owner,
            [Parameter::new(outer_binder.clone(), ParameterMode::Inout)],
            outer_body,
        ))
        .unwrap();
    let entry_read = builder
        .add_typed_node(
            entry_owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::LocalRead {
                binder: entry_binder.clone(),
            },
        )
        .unwrap();
    let entry_body = builder
        .add_typed_node(
            entry_owner.clone(),
            facts(PrimitiveType::I32, [Effect::Panic], 1),
            SemanticOp::Call {
                definition: outer,
                arguments: Box::new([CallArgument::new(
                    entry_read,
                    ParameterMode::Inout,
                    Some(entry_binder.clone()),
                )]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(
            entry_owner,
            [Parameter::new(entry_binder.clone(), ParameterMode::Inout)],
            entry_body,
        ))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [RuntimeValue::Signed {
            width: IntegerWidth::W32,
            value: 0,
        }],
        [],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let signature = |binder| {
        LoweringSignature::new(
            [
                LoweringParameter::new(binder, ty(PrimitiveType::I32), Ownership::Copy)
                    .with_mode(ParameterMode::Inout),
            ],
            ty(PrimitiveType::I32),
            [Effect::Panic],
        )
    };
    let program = lower_program(
        &graph,
        [
            (inner, signature(inner_binder)),
            (outer, signature(outer_binder)),
            (entry, signature(entry_binder)),
        ],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn nonpanicking_inout_call_returns_result_and_updated_place() {
    let callee_owner = subject('d');
    let entry_owner = subject('e');
    let callee_binder = BinderId::new(callee_owner.clone(), 0, 0);
    let entry_binder = BinderId::new(entry_owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let nine = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 9,
            }),
        )
        .unwrap();
    let write = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::Unit, [], 1),
            SemanticOp::LocalWrite {
                binder: callee_binder.clone(),
                value: nine,
            },
        )
        .unwrap();
    let read = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::I32, [], 2),
            SemanticOp::LocalRead {
                binder: callee_binder.clone(),
            },
        )
        .unwrap();
    let callee_body = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::I32, [], 3),
            SemanticOp::Block {
                statements: Box::new([write]),
                tail: Some(read),
            },
        )
        .unwrap();
    let callee = builder
        .add_definition(ExecutableDefinition::new(
            callee_owner,
            [Parameter::new(callee_binder.clone(), ParameterMode::Inout)],
            callee_body,
        ))
        .unwrap();
    let entry_read = builder
        .add_typed_node(
            entry_owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::LocalRead {
                binder: entry_binder.clone(),
            },
        )
        .unwrap();
    let entry_body = builder
        .add_typed_node(
            entry_owner.clone(),
            facts(PrimitiveType::I32, [], 1),
            SemanticOp::Call {
                definition: callee,
                arguments: Box::new([CallArgument::new(
                    entry_read,
                    ParameterMode::Inout,
                    Some(entry_binder.clone()),
                )]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(
            entry_owner,
            [Parameter::new(entry_binder.clone(), ParameterMode::Inout)],
            entry_body,
        ))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [RuntimeValue::Signed {
            width: IntegerWidth::W32,
            value: 0,
        }],
        [],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let signature = |binder| {
        LoweringSignature::new(
            [
                LoweringParameter::new(binder, ty(PrimitiveType::I32), Ownership::Copy)
                    .with_mode(ParameterMode::Inout),
            ],
            ty(PrimitiveType::I32),
            [],
        )
    };
    let program = lower_program(
        &graph,
        [
            (callee, signature(callee_binder)),
            (entry, signature(entry_binder)),
        ],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn failing_ensure_observes_final_inout_state() {
    let owner = subject('f');
    let parameter = BinderId::new(owner.clone(), 0, 0);
    let result_binder = BinderId::new(owner.clone(), 0, 1);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let five = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 5,
            }),
        )
        .unwrap();
    let write = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [], 1),
            SemanticOp::LocalWrite {
                binder: parameter.clone(),
                value: five,
            },
        )
        .unwrap();
    let seven = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, [], 2),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 7,
            }),
        )
        .unwrap();
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, [], 3),
            SemanticOp::Block {
                statements: Box::new([write]),
                tail: Some(seven),
            },
        )
        .unwrap();
    let false_condition = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, [], 4),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let ensure = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [Effect::Panic], 5),
            SemanticOp::ContractCheck {
                phase: ContractPhase::Ensures,
                ordinal: 0,
                proof_status: ContractProofStatus::Unknown,
                condition: false_condition,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(
            ExecutableDefinition::new(
                owner,
                [Parameter::new(parameter.clone(), ParameterMode::Inout)],
                body,
            )
            .contracts([], [ensure], Some(result_binder)),
        )
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [RuntimeValue::Signed {
            width: IntegerWidth::W32,
            value: 0,
        }],
        [],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new(
                [
                    LoweringParameter::new(parameter, ty(PrimitiveType::I32), Ownership::Copy)
                        .with_mode(ParameterMode::Inout),
                ],
                ty(PrimitiveType::I32),
                [Effect::Panic],
            ),
        )],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn requires_execute_in_declared_ordinal_order() {
    let owner = subject('0');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let first_false = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, [], 0),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let first = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [Effect::Panic], 1),
            SemanticOp::ContractCheck {
                phase: ContractPhase::Requires,
                ordinal: 0,
                proof_status: ContractProofStatus::Unknown,
                condition: first_false,
            },
        )
        .unwrap();
    let second_false = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, [], 2),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let second = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [Effect::Panic], 3),
            SemanticOp::ContractCheck {
                phase: ContractPhase::Requires,
                ordinal: 1,
                proof_status: ContractProofStatus::Unknown,
                condition: second_false,
            },
        )
        .unwrap();
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [], 4),
            SemanticOp::Literal(RuntimeValue::Unit),
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], body).contracts(
            [first, second],
            [],
            None,
        ))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([], ty(PrimitiveType::Unit), [Effect::Panic]),
        )],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn direct_ssa_switch_executes_cases_and_default() {
    let owner = subject('1');
    let unsigned = ty(PrimitiveType::U32);
    let integer = ty(PrimitiveType::I32);
    let function = Function::new(
        owner.clone(),
        FunctionSignature::new([unsigned.clone()], integer.clone()),
        [],
    )
    .blocks([
        Block::new(
            BlockId::new(0),
            [ssa_value(0, unsigned)],
            [
                Instruction::new(
                    [ssa_value(1, integer.clone())],
                    Operation::Constant(Constant::Signed {
                        width: 32,
                        value: 10,
                    }),
                    None,
                    None,
                ),
                Instruction::new(
                    [ssa_value(2, integer.clone())],
                    Operation::Constant(Constant::Signed {
                        width: 32,
                        value: 20,
                    }),
                    None,
                    None,
                ),
                Instruction::new(
                    [ssa_value(3, integer.clone())],
                    Operation::Constant(Constant::Signed {
                        width: 32,
                        value: 30,
                    }),
                    None,
                    None,
                ),
            ],
            Terminator::Switch {
                scrutinee: ValueId::new(0),
                cases: Box::new([
                    SwitchCase {
                        value: 0,
                        edge: Edge::new(EdgeId::new(0), BlockId::new(1), []),
                    },
                    SwitchCase {
                        value: 1,
                        edge: Edge::new(EdgeId::new(1), BlockId::new(2), []),
                    },
                ]),
                default: Edge::new(EdgeId::new(2), BlockId::new(3), []),
            },
        ),
        Block::new(BlockId::new(1), [], [], Terminator::Return(ValueId::new(1))),
        Block::new(BlockId::new(2), [], [], Terminator::Return(ValueId::new(2))),
        Block::new(BlockId::new(3), [], [], Terminator::Return(ValueId::new(3))),
    ]);
    let verified = verify(function, limits()).unwrap();
    let program = link_program(owner, TargetPointerWidth::W64, None, [verified]).unwrap();
    for (input, expected) in [(0, 10), (1, 20), (7, 30)] {
        let input = MachineInput::new(
            [RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: input,
            }],
            [],
            [],
            MachineLimits::generous(),
        )
        .unwrap();
        let observed = SsaInterpreter::new(&program, input).run();
        assert_eq!(
            observed.outcome(),
            Some(&anvl_runtime::Outcome::Return(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: expected,
            }))
        );
    }
}

#[test]
fn block_arguments_bind_in_parallel_on_both_diamond_paths() {
    let owner = subject('2');
    let integer = ty(PrimitiveType::I32);
    let boolean = ty(PrimitiveType::Bool);
    let tuple = SsaType::Language(CanonicalType::Tuple(Box::new([
        CanonicalType::Primitive(PrimitiveType::I32),
        CanonicalType::Primitive(PrimitiveType::I32),
    ])));
    let function = Function::new(
        owner.clone(),
        FunctionSignature::new(
            [integer.clone(), integer.clone(), boolean.clone()],
            tuple.clone(),
        ),
        [],
    )
    .blocks([
        Block::new(
            BlockId::new(0),
            [
                ssa_value(0, integer.clone()),
                ssa_value(1, integer.clone()),
                ssa_value(2, boolean),
            ],
            [],
            Terminator::Branch {
                condition: ValueId::new(2),
                then_edge: Edge::new(
                    EdgeId::new(0),
                    BlockId::new(1),
                    [
                        EdgeArgument::Value(ValueId::new(0)),
                        EdgeArgument::Value(ValueId::new(1)),
                    ],
                ),
                else_edge: Edge::new(
                    EdgeId::new(1),
                    BlockId::new(1),
                    [
                        EdgeArgument::Value(ValueId::new(1)),
                        EdgeArgument::Value(ValueId::new(0)),
                    ],
                ),
            },
        ),
        Block::new(
            BlockId::new(1),
            [ssa_value(3, integer.clone()), ssa_value(4, integer)],
            [Instruction::new(
                [ssa_value(5, tuple.clone())],
                Operation::Pure {
                    operation: PureOperation::Tuple,
                    arguments: Box::new([ValueId::new(3), ValueId::new(4)]),
                    result_type: tuple,
                },
                None,
                None,
            )],
            Terminator::Return(ValueId::new(5)),
        ),
    ]);
    let verified = verify(function, limits()).unwrap();
    let program = link_program(owner, TargetPointerWidth::W64, None, [verified]).unwrap();
    for (condition, expected) in [(true, [1, 2]), (false, [2, 1])] {
        let input = MachineInput::new(
            [
                RuntimeValue::Signed {
                    width: IntegerWidth::W32,
                    value: 1,
                },
                RuntimeValue::Signed {
                    width: IntegerWidth::W32,
                    value: 2,
                },
                RuntimeValue::Bool(condition),
            ],
            [],
            [],
            MachineLimits::generous(),
        )
        .unwrap();
        let observed = SsaInterpreter::new(&program, input).run();
        assert_eq!(
            observed.outcome(),
            Some(&anvl_runtime::Outcome::Return(RuntimeValue::Tuple(
                expected
                    .into_iter()
                    .map(|value| RuntimeValue::Signed {
                        width: IntegerWidth::W32,
                        value,
                    })
                    .collect()
            )))
        );
    }
}

#[test]
fn checked_array_index_agrees_on_success_and_bounds_panic() {
    for index_value in [0_u128, 2] {
        let owner = subject('3');
        let index_binder = BinderId::new(owner.clone(), 0, 0);
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let first = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::I32, [], 0),
                SemanticOp::Literal(RuntimeValue::Signed {
                    width: IntegerWidth::W32,
                    value: 11,
                }),
            )
            .unwrap();
        let second = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::I32, [], 1),
                SemanticOp::Literal(RuntimeValue::Signed {
                    width: IntegerWidth::W32,
                    value: 22,
                }),
            )
            .unwrap();
        let array_type = CanonicalType::Array {
            element: Box::new(CanonicalType::Primitive(PrimitiveType::I32)),
            length: 2,
        };
        let array = builder
            .add_typed_node(
                owner.clone(),
                typed_facts(array_type, [], 2),
                SemanticOp::Array(Box::new([first, second])),
            )
            .unwrap();
        let index = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U32, [], 3),
                SemanticOp::LocalRead {
                    binder: index_binder.clone(),
                },
            )
            .unwrap();
        let body = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::I32, [Effect::Panic], 4),
                SemanticOp::Index { base: array, index },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(
                owner,
                [Parameter::new(index_binder.clone(), ParameterMode::Read)],
                body,
            ))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let input = MachineInput::new(
            [RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: index_value,
            }],
            [],
            [],
            MachineLimits::generous(),
        )
        .unwrap();
        let source = Interpreter::new(&graph, input.clone()).run();
        let program = lower_program(
            &graph,
            [(
                entry,
                LoweringSignature::new(
                    [LoweringParameter::new(
                        index_binder,
                        ty(PrimitiveType::U32),
                        Ownership::Copy,
                    )],
                    ty(PrimitiveType::I32),
                    [Effect::Panic],
                ),
            )],
            limits(),
        )
        .unwrap();
        let ssa = SsaInterpreter::new(&program, input).run();
        assert_eq!(source.semantic_observation(), ssa);
    }
}

#[test]
fn host_request_mismatch_is_invalid_not_agreement() {
    let owner = subject('4');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, [Effect::Io], 0),
            SemanticOp::HostCall {
                capability: "expected".into(),
                operation: "emit".into(),
                arguments: Box::new([]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], body))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [],
        [],
        [HostTranscriptEntry::new(
            0,
            "wrong",
            "emit",
            [],
            HostResponse::Value(RuntimeValue::Unit),
        )],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([], ty(PrimitiveType::Unit), [Effect::Io]),
        )],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.invalid(), Some(&InvalidInput::HostRequestMismatch));
    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn host_response_target_mismatch_is_invalid_not_a_value_limit() {
    let owner = subject('4');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
        .target_pointer_width(TargetPointerWidth::W32);
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Usize, [Effect::Io], 0),
            SemanticOp::HostCall {
                capability: "clock".into(),
                operation: "ticks".into(),
                arguments: Box::new([]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], body))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [],
        [],
        [HostTranscriptEntry::new(
            0,
            "clock",
            "ticks",
            [],
            HostResponse::Value(RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value: 42,
            }),
        )],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([], ty(PrimitiveType::Usize), [Effect::Io]),
        )],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.invalid(), Some(&InvalidInput::TypeMismatch));
    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn alpha_rename_dead_pure_let_and_branch_shape_are_metamorphic() {
    let direct = constant_shape_observations('5', 0);
    let renamed = constant_shape_observations('6', 0);
    let dead_let = constant_shape_observations('7', 1);
    let branch = constant_shape_observations('8', 2);

    assert!(direct.0.complete());
    assert_eq!(
        direct.0.outcome(),
        Some(&anvl_runtime::Outcome::Return(RuntimeValue::Signed {
            width: IntegerWidth::W32,
            value: 7,
        }))
    );
    for pair in [&direct, &renamed, &dead_let, &branch] {
        assert_eq!(pair.0, pair.1);
    }
    assert_eq!(direct.0, renamed.0);
    assert_eq!(direct.0, dead_let.0);
    assert_eq!(direct.0, branch.0);
}

#[test]
fn frame_and_value_limits_are_explicit_and_deterministic() {
    let caller_subject = subject('9');
    let callee_subject = subject('a');
    let unit = ty(PrimitiveType::Unit);
    let callee = Function::new(
        callee_subject.clone(),
        FunctionSignature::new([], unit.clone()),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [],
        [Instruction::new(
            [ssa_value(0, unit.clone())],
            Operation::Constant(Constant::Unit),
            None,
            None,
        )],
        Terminator::Return(ValueId::new(0)),
    )]);
    let caller = Function::new(
        caller_subject.clone(),
        FunctionSignature::new([], unit.clone()),
        [],
    )
    .source_subjects_unverified([anvl_runtime::NodeSubject::new(caller_subject.clone(), 0)])
    .blocks([Block::new(
        BlockId::new(0),
        [],
        [Instruction::new(
            [ssa_value(0, unit)],
            Operation::Call {
                callee: callee_subject,
                arguments: Box::new([]),
                argument_modes: Box::new([]),
                access_tokens: Box::new([]),
                result_type: ty(PrimitiveType::Unit),
                effects: Box::new([]),
            },
            Some(anvl_runtime::NodeSubject::new(caller_subject.clone(), 0)),
            None,
        )],
        Terminator::Return(ValueId::new(0)),
    )]);
    let program = link_program(
        caller_subject,
        TargetPointerWidth::W64,
        None,
        [
            verify(caller, limits()).unwrap(),
            verify(callee, limits()).unwrap(),
        ],
    )
    .unwrap();
    let frame_limited = SsaInterpreter::new(
        &program,
        MachineInput::new([], [], [], MachineLimits::generous().with_frames(1)).unwrap(),
    )
    .run();
    assert_eq!(frame_limited.limit(), Some(EvaluationLimit::Frames));

    let text_subject = subject('b');
    let text = ty(PrimitiveType::Text);
    let function = Function::new(
        text_subject.clone(),
        FunctionSignature::new([], text.clone()),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [],
        [Instruction::new(
            [ssa_value(0, text)],
            Operation::Constant(Constant::Text("abc".into())),
            None,
            None,
        )],
        Terminator::Return(ValueId::new(0)),
    )]);
    let program = link_program(
        text_subject,
        TargetPointerWidth::W64,
        None,
        [verify(function, limits()).unwrap()],
    )
    .unwrap();
    let value_limited = SsaInterpreter::new(
        &program,
        MachineInput::new([], [], [], MachineLimits::generous().with_value_bytes(2)).unwrap(),
    )
    .run();
    assert_eq!(value_limited.limit(), Some(EvaluationLimit::ValueBytes));
}

#[test]
fn read_and_take_calls_agree_for_affine_text() {
    // A callee can hand on text that it took, but only a copy of text it read.
    for (mode, copied) in [
        (ParameterMode::Read, false),
        (ParameterMode::Read, true),
        (ParameterMode::Take, false),
    ] {
        let effects = copied.then_some(Effect::Alloc);
        let (callee_owner, entry_owner) = if mode == ParameterMode::Read {
            (subject('c'), subject('d'))
        } else {
            (subject('e'), subject('f'))
        };
        let callee_binder = BinderId::new(callee_owner.clone(), 0, 0);
        let local_binder = BinderId::new(entry_owner.clone(), 0, 0);
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let mut callee_body = builder
            .add_typed_node(
                callee_owner.clone(),
                facts(PrimitiveType::Text, [], 0),
                SemanticOp::LocalRead {
                    binder: callee_binder.clone(),
                },
            )
            .unwrap();
        if copied {
            callee_body = builder
                .add_typed_node(
                    callee_owner.clone(),
                    facts(PrimitiveType::Text, effects, 1),
                    SemanticOp::Allocate {
                        operation: AllocationOperation::TextClone,
                        arguments: Box::new([callee_body]),
                    },
                )
                .unwrap();
        }
        let callee = builder
            .add_definition(ExecutableDefinition::new(
                callee_owner,
                [Parameter::new(callee_binder.clone(), mode)],
                callee_body,
            ))
            .unwrap();
        let text = builder
            .add_typed_node(
                entry_owner.clone(),
                facts(PrimitiveType::Text, [], 0),
                SemanticOp::Literal(RuntimeValue::Text("anvl".into())),
            )
            .unwrap();
        let read = builder
            .add_typed_node(
                entry_owner.clone(),
                facts(PrimitiveType::Text, [], 1),
                SemanticOp::LocalRead {
                    binder: local_binder.clone(),
                },
            )
            .unwrap();
        let call = builder
            .add_typed_node(
                entry_owner.clone(),
                facts(PrimitiveType::Text, effects, 2),
                SemanticOp::Call {
                    definition: callee,
                    arguments: Box::new([CallArgument::new(
                        read,
                        mode,
                        (mode == ParameterMode::Take).then(|| local_binder.clone()),
                    )]),
                },
            )
            .unwrap();
        let root = builder
            .add_typed_node(
                entry_owner.clone(),
                facts(PrimitiveType::Text, effects, 3),
                SemanticOp::Let {
                    binder: local_binder,
                    initializer: text,
                    body: call,
                    affine: true,
                },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(entry_owner, [], root))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        let source = Interpreter::new(&graph, input.clone()).run();
        let program = lower_program(
            &graph,
            [
                (
                    callee,
                    LoweringSignature::new(
                        [LoweringParameter::new(
                            callee_binder,
                            ty(PrimitiveType::Text),
                            Ownership::Affine,
                        )
                        .with_mode(mode)],
                        ty(PrimitiveType::Text),
                        effects,
                    ),
                ),
                (
                    entry,
                    LoweringSignature::new([], ty(PrimitiveType::Text), effects),
                ),
            ],
            limits(),
        );
        if mode == ParameterMode::Read && !copied {
            let access = VerificationError::Invalid(VerificationCode::Access);
            assert_eq!(program.unwrap_err(), LoweringError::Verification(access));
            continue;
        }
        let program = program.unwrap_or_else(|error| panic!("{mode:?} lowering failed: {error:?}"));
        let ssa = SsaInterpreter::new(&program, input).run();
        assert_eq!(source.semantic_observation(), ssa);
    }
}

#[test]
fn match_transfers_outer_affine_text_to_exclusive_arms() {
    use anvl_runtime::{CheckedPattern, MatchArm, Outcome};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for guard_value in [None, Some(false), Some(true)] {
            for reuse in [false, true] {
                for condition in [false, true] {
                    let owner = subject('a');
                    let binder = BinderId::new(owner.clone(), 0, 0);
                    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
                        .target_pointer_width(target);
                    let text = builder
                        .add_typed_node(
                            owner.clone(),
                            facts(PrimitiveType::Text, [], 0),
                            SemanticOp::Literal(RuntimeValue::Text("owned".into())),
                        )
                        .unwrap();
                    let scrutinee = builder
                        .add_typed_node(
                            owner.clone(),
                            facts(PrimitiveType::Bool, [], 1),
                            SemanticOp::Literal(RuntimeValue::Bool(condition)),
                        )
                        .unwrap();
                    let first = builder
                        .add_typed_node(
                            owner.clone(),
                            facts(PrimitiveType::Text, [], 2),
                            SemanticOp::Move {
                                binder: binder.clone(),
                            },
                        )
                        .unwrap();
                    let second = builder
                        .add_typed_node(
                            owner.clone(),
                            facts(PrimitiveType::Text, [], 3),
                            SemanticOp::Move {
                                binder: binder.clone(),
                            },
                        )
                        .unwrap();
                    let guard = guard_value.map(|value| {
                        let read = builder
                            .add_typed_node(
                                owner.clone(),
                                facts(PrimitiveType::Text, [], 9),
                                SemanticOp::LocalRead {
                                    binder: binder.clone(),
                                },
                            )
                            .unwrap();
                        let comparison = builder
                            .add_typed_node(
                                owner.clone(),
                                facts(PrimitiveType::Text, [], 10),
                                SemanticOp::Literal(RuntimeValue::Text(
                                    if value { "owned" } else { "different" }.into(),
                                )),
                            )
                            .unwrap();
                        builder
                            .add_typed_node(
                                owner.clone(),
                                facts(PrimitiveType::Bool, [], 6),
                                SemanticOp::Binary {
                                    operator: BinaryOperator::Equal,
                                    left: read,
                                    right: comparison,
                                },
                            )
                            .unwrap()
                    });
                    let matched = builder
                        .add_typed_node(
                            owner.clone(),
                            facts(PrimitiveType::Text, [], 4),
                            SemanticOp::Match {
                                scrutinee,
                                arms: Box::new([
                                    MatchArm::new(
                                        CheckedPattern::Literal(RuntimeValue::Bool(true)),
                                        guard,
                                        first,
                                    ),
                                    MatchArm::new(CheckedPattern::Wildcard, None, second),
                                ]),
                            },
                        )
                        .unwrap();
                    let matched = if reuse {
                        let again = builder
                            .add_typed_node(
                                owner.clone(),
                                facts(PrimitiveType::Text, [], 7),
                                SemanticOp::Move {
                                    binder: binder.clone(),
                                },
                            )
                            .unwrap();
                        builder
                            .add_typed_node(
                                owner.clone(),
                                facts(PrimitiveType::Text, [], 8),
                                SemanticOp::Block {
                                    statements: Box::new([matched]),
                                    tail: Some(again),
                                },
                            )
                            .unwrap()
                    } else {
                        matched
                    };
                    let root = builder
                        .add_typed_node(
                            owner.clone(),
                            facts(PrimitiveType::Text, [], 5),
                            SemanticOp::Let {
                                binder,
                                initializer: text,
                                body: matched,
                                affine: true,
                            },
                        )
                        .unwrap();
                    let entry = builder
                        .add_definition(ExecutableDefinition::new(owner, [], root))
                        .unwrap();
                    let graph = builder.finish(entry).unwrap();
                    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
                    let expected = Interpreter::new(&graph, input.clone())
                        .run()
                        .semantic_observation();
                    let program = lower_program(
                        &graph,
                        [(
                            entry,
                            LoweringSignature::new([], ty(PrimitiveType::Text), []),
                        )],
                        limits(),
                    );
                    if reuse {
                        assert!(!expected.complete());
                        assert!(program.is_err(), "reusing moved text must not lower");
                        continue;
                    }
                    assert!(expected.complete());
                    assert_eq!(
                        expected.outcome(),
                        Some(&Outcome::Return(RuntimeValue::Text("owned".into())))
                    );
                    let program = program.unwrap();
                    assert_eq!(SsaInterpreter::new(&program, input).run(), expected);
                }
            }
        }
    }
}

#[test]
fn pending_inout_reservation_survives_match_argument() {
    pending_reservation_graph(false);
}

#[test]
fn pending_inout_reservation_survives_result_propagation_argument() {
    pending_reservation_graph(true);
}

// Low-level Copy fixtures, not evidence of source match/propagation or
// closed nominal admission. Both cases share only the put/caller scaffolding.
fn pending_reservation_graph(propagate: bool) {
    use anvl_runtime::{CheckedPattern, MatchArm, Outcome, PropagationFamily};
    let byte = |value: u8| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: value.into(),
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let callee_owner = subject('b');
        let owner = subject('c');
        let result_definition = subject('d');
        let result_type = if propagate {
            CanonicalType::Nominal {
                symbol: "PendingResult".into(),
                arguments: Box::new([]),
            }
        } else {
            CanonicalType::Primitive(PrimitiveType::U8)
        };
        let effects: &[Effect] = if propagate { &[] } else { &[Effect::Panic] };
        let callee_slot = BinderId::new(callee_owner.clone(), 0, 0);
        let callee_value = BinderId::new(callee_owner.clone(), 0, 1);
        let slot = BinderId::new(owner.clone(), 0, 0);
        let input = BinderId::new(owner.clone(), 0, 1);
        let flag = BinderId::new(owner.clone(), 0, 2);
        let guard = BinderId::new(owner.clone(), 0, 3);
        let mut builder =
            ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
        let value = builder
            .add_typed_node(
                callee_owner.clone(),
                facts(PrimitiveType::U8, [], 0),
                SemanticOp::LocalRead {
                    binder: callee_value.clone(),
                },
            )
            .unwrap();
        let write = builder
            .add_typed_node(
                callee_owner.clone(),
                facts(PrimitiveType::Unit, [], 1),
                SemanticOp::LocalWrite {
                    binder: callee_slot.clone(),
                    value,
                },
            )
            .unwrap();
        let returned = if propagate {
            builder
                .add_typed_node(
                    callee_owner.clone(),
                    typed_facts(result_type.clone(), [], 2),
                    SemanticOp::ConstructVariant {
                        definition: result_definition.clone(),
                        variant_ordinal: 0,
                        payload: Some(value),
                    },
                )
                .unwrap()
        } else {
            value
        };
        let body = builder
            .add_typed_node(
                callee_owner.clone(),
                typed_facts(result_type.clone(), [], 3),
                SemanticOp::Block {
                    statements: Box::new([write]),
                    tail: Some(returned),
                },
            )
            .unwrap();
        let callee = builder
            .add_definition(ExecutableDefinition::new(
                callee_owner,
                [
                    Parameter::new(callee_slot.clone(), ParameterMode::Inout),
                    Parameter::new(callee_value.clone(), ParameterMode::Read),
                ],
                body,
            ))
            .unwrap();
        let slot_read = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U8, [], 0),
                SemanticOp::LocalRead {
                    binder: slot.clone(),
                },
            )
            .unwrap();
        let input_read = builder
            .add_typed_node(
                owner.clone(),
                typed_facts(result_type.clone(), [], 1),
                SemanticOp::LocalRead {
                    binder: input.clone(),
                },
            )
            .unwrap();
        let later = if propagate {
            builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::U8, [], 2),
                    SemanticOp::Propagate {
                        family: PropagationFamily::Result {
                            definition: result_definition.clone(),
                            success_ordinal: 0,
                            failure_ordinal: 1,
                        },
                        operand: input_read,
                    },
                )
                .unwrap()
        } else {
            let flag_read = builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::Bool, [], 2),
                    SemanticOp::LocalRead {
                        binder: flag.clone(),
                    },
                )
                .unwrap();
            let guard_read = builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::Bool, [], 3),
                    SemanticOp::LocalRead {
                        binder: guard.clone(),
                    },
                )
                .unwrap();
            let one = builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::U8, [], 4),
                    SemanticOp::Literal(byte(1)),
                )
                .unwrap();
            let incremented = builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::U8, [Effect::Panic], 5),
                    SemanticOp::Binary {
                        operator: BinaryOperator::Add,
                        left: input_read,
                        right: one,
                    },
                )
                .unwrap();
            let fallback = builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::U8, [], 6),
                    SemanticOp::Literal(byte(43)),
                )
                .unwrap();
            builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::U8, [Effect::Panic], 7),
                    SemanticOp::Match {
                        scrutinee: flag_read,
                        arms: Box::new([
                            MatchArm::new(
                                CheckedPattern::Literal(RuntimeValue::Bool(true)),
                                Some(guard_read),
                                incremented,
                            ),
                            MatchArm::new(CheckedPattern::Wildcard, None, fallback),
                        ]),
                    },
                )
                .unwrap()
        };
        let call = builder
            .add_typed_node(
                owner.clone(),
                // Call effects describe the callee; the later argument's checked
                // arithmetic is separate and covered by the entry signature.
                typed_facts(result_type.clone(), [], 8),
                SemanticOp::Call {
                    definition: callee,
                    arguments: Box::new([
                        CallArgument::new(slot_read, ParameterMode::Inout, Some(slot.clone())),
                        CallArgument::new(later, ParameterMode::Read, None),
                    ]),
                },
            )
            .unwrap();
        let mut parameters = vec![
            Parameter::new(slot.clone(), ParameterMode::Inout),
            Parameter::new(input.clone(), ParameterMode::Read),
        ];
        let mut lowering_parameters = vec![
            LoweringParameter::new(slot, ty(PrimitiveType::U8), Ownership::Copy)
                .with_mode(ParameterMode::Inout),
            LoweringParameter::new(
                input,
                SsaType::Language(result_type.clone()),
                Ownership::Copy,
            ),
        ];
        if !propagate {
            for binder in [flag, guard] {
                parameters.push(Parameter::new(binder.clone(), ParameterMode::Read));
                lowering_parameters.push(LoweringParameter::new(
                    binder,
                    ty(PrimitiveType::Bool),
                    Ownership::Copy,
                ));
            }
        }
        let entry = builder
            .add_definition(ExecutableDefinition::new(owner, parameters, call))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let program = lower_program(
            &graph,
            [
                (
                    callee,
                    LoweringSignature::new(
                        [
                            LoweringParameter::new(
                                callee_slot,
                                ty(PrimitiveType::U8),
                                Ownership::Copy,
                            )
                            .with_mode(ParameterMode::Inout),
                            LoweringParameter::new(
                                callee_value,
                                ty(PrimitiveType::U8),
                                Ownership::Copy,
                            ),
                        ],
                        SsaType::Language(result_type.clone()),
                        [],
                    ),
                ),
                (
                    entry,
                    LoweringSignature::new(
                        lowering_parameters,
                        SsaType::Language(result_type),
                        effects.iter().copied(),
                    ),
                ),
            ],
            limits(),
        )
        .unwrap();
        let cases = if propagate {
            [(0, 42, 42), (1, 9, 7)]
                .into_iter()
                .map(|(ordinal, payload, slot)| {
                    let result = RuntimeValue::Variant {
                        definition: result_definition.clone(),
                        variant_ordinal: ordinal,
                        payload: Some(Box::new(byte(payload))),
                    };
                    (vec![byte(7), result.clone()], slot, Some(result))
                })
                .collect::<Vec<_>>()
        } else {
            [
                (false, true, 255, Some(43)),
                (true, false, 255, Some(43)),
                (true, true, 41, Some(42)),
                (true, true, 255, None),
            ]
            .into_iter()
            .map(|(flag, guard, input, returned)| {
                (
                    vec![
                        byte(7),
                        byte(input),
                        RuntimeValue::Bool(flag),
                        RuntimeValue::Bool(guard),
                    ],
                    returned.unwrap_or(7),
                    returned.map(byte),
                )
            })
            .collect::<Vec<_>>()
        };
        for (arguments, expected_slot, returned) in cases {
            let input = MachineInput::new(arguments, [], [], MachineLimits::generous()).unwrap();
            let reference = Interpreter::new(&graph, input.clone())
                .run()
                .semantic_observation();
            let ssa = SsaInterpreter::new(&program, input).run();
            for output in [&reference, &ssa] {
                assert!(output.complete());
                assert_eq!(output.invalid(), None);
                assert_eq!(output.limit(), None);
                assert_eq!(output.inout_outputs(), [byte(expected_slot)]);
                if let Some(value) = &returned {
                    assert_eq!(output.outcome(), Some(&Outcome::Return(value.clone())));
                } else {
                    assert!(matches!(output.outcome(),
                        Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::Overflow));
                }
            }
            assert_eq!(reference, ssa);
        }
    }
}

fn facts(
    primitive: PrimitiveType,
    effects: impl IntoIterator<Item = Effect>,
    ordinal: u32,
) -> ExecutableNodeFacts {
    ExecutableNodeFacts::new(
        CanonicalType::Primitive(primitive),
        effects,
        ValueCategory::Value,
        AccessTransition::None,
        ordinal,
    )
}

fn typed_facts(
    canonical_type: CanonicalType,
    effects: impl IntoIterator<Item = Effect>,
    ordinal: u32,
) -> ExecutableNodeFacts {
    ExecutableNodeFacts::new(
        canonical_type,
        effects,
        ValueCategory::Value,
        AccessTransition::None,
        ordinal,
    )
}

fn ty(primitive: PrimitiveType) -> SsaType {
    SsaType::Language(CanonicalType::Primitive(primitive))
}

#[test]
fn wide_literal_accounting_and_liveness_use_linear_work_and_storage() {
    const LENGTH: u32 = 1_200;
    let owner = subject('a');
    let byte = ty(PrimitiveType::U8);
    let array = SsaType::Language(CanonicalType::Array {
        element: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
        length: u64::from(LENGTH),
    });
    let mut instructions = (0..LENGTH)
        .map(|id| {
            Instruction::new(
                [ResultDef::new(
                    ValueId::new(id),
                    byte.clone(),
                    Ownership::Copy,
                )],
                Operation::Constant(Constant::Unsigned { width: 8, value: 7 }),
                None,
                None,
            )
        })
        .collect::<Vec<_>>();
    instructions.push(Instruction::new(
        [ResultDef::new(
            ValueId::new(LENGTH),
            array.clone(),
            Ownership::Copy,
        )],
        Operation::Pure {
            operation: PureOperation::Array,
            arguments: (0..LENGTH).map(ValueId::new).collect(),
            result_type: array.clone(),
        },
        None,
        None,
    ));
    let function =
        Function::new(owner.clone(), FunctionSignature::new([], array), []).blocks([Block::new(
            BlockId::new(0),
            [],
            instructions,
            Terminator::Return(ValueId::new(LENGTH)),
        )]);
    let verified = verify(
        function,
        SsaLimits::new(16, 16, 2_000, 2_000, 16, 16, 2_000, 100_000, 2_000, 16).unwrap(),
    )
    .unwrap();
    let program = link_program(owner, TargetPointerWidth::W64, None, [verified]).unwrap();
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let (result, audit) = SsaInterpreter::new(&program, input)
        .with_cost_policy(anvl_runtime::ReferenceCostPolicy::ElementChargeV2)
        .run_with_audit();
    assert_eq!(
        result.outcome(),
        Some(&anvl_runtime::Outcome::Return(RuntimeValue::Array(
            vec![
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 7
                };
                LENGTH as usize
            ]
            .into()
        )))
    );
    let bound = u64::from(LENGTH) * 16;
    eprintln!("{LENGTH}-element literal: {audit:?}");
    assert!(audit.accounting_value_visits <= bound, "{audit:?}");
    assert!(audit.retirement_value_visits <= bound, "{audit:?}");
    assert!(audit.liveness_entries <= bound as usize, "{audit:?}");
}

#[test]
fn dead_call_results_retire_when_the_caller_resumes() {
    let owner = subject('a');
    let callee_owner = subject('b');
    let byte = ty(PrimitiveType::U8);
    let constant = |id, value| {
        Instruction::new(
            [ResultDef::new(
                ValueId::new(id),
                byte.clone(),
                Ownership::Copy,
            )],
            Operation::Constant(Constant::Unsigned { width: 8, value }),
            None,
            None,
        )
    };
    let callee = Function::new(
        callee_owner.clone(),
        FunctionSignature::new([], byte.clone()),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [],
        [constant(0, 3)],
        Terminator::Return(ValueId::new(0)),
    )]);
    let caller =
        Function::new(owner.clone(), FunctionSignature::new([], byte.clone()), []).blocks([
            Block::new(
                BlockId::new(0),
                [],
                [
                    Instruction::new(
                        [ResultDef::new(
                            ValueId::new(0),
                            byte.clone(),
                            Ownership::Copy,
                        )],
                        Operation::Call {
                            callee: callee_owner,
                            arguments: Box::new([]),
                            argument_modes: Box::new([]),
                            access_tokens: Box::new([]),
                            result_type: byte.clone(),
                            effects: Box::new([]),
                        },
                        Some(anvl_runtime::NodeSubject::new(owner.clone(), 0)),
                        None,
                    ),
                    constant(1, 7),
                    constant(2, 8),
                ],
                Terminator::Return(ValueId::new(2)),
            ),
        ]);
    let program = link_program(
        owner,
        TargetPointerWidth::W64,
        None,
        [
            verify(caller, limits()).unwrap(),
            verify(callee, limits()).unwrap(),
        ],
    )
    .unwrap();
    let input = MachineInput::new([], [], [], MachineLimits::generous().with_locals(1)).unwrap();
    let result = SsaInterpreter::new(&program, input)
        .with_cost_policy(anvl_runtime::ReferenceCostPolicy::ElementChargeV2)
        .run();
    assert_eq!(
        result.outcome(),
        Some(&anvl_runtime::Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 8
        })),
        "{result:?}"
    );
}

fn limits() -> SsaLimits {
    SsaLimits::new(256, 256, 512, 1024, 512, 1024, 1024, 65_536, 1024, 32).unwrap()
}

fn ssa_value(id: u32, ty: SsaType) -> ResultDef {
    ResultDef::new(ValueId::new(id), ty, Ownership::Copy)
}

fn constant_shape_observations(
    owner_byte: char,
    shape: u8,
) -> (
    anvl_runtime::SemanticObservation,
    anvl_runtime::SemanticObservation,
) {
    let owner = subject(owner_byte);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let seven = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 7,
            }),
        )
        .unwrap();
    let body = match shape {
        0 => seven,
        1 => {
            let ignored = builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::I32, [], 1),
                    SemanticOp::Literal(RuntimeValue::Signed {
                        width: IntegerWidth::W32,
                        value: 99,
                    }),
                )
                .unwrap();
            builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::I32, [], 2),
                    SemanticOp::Let {
                        binder: BinderId::new(owner.clone(), 0, 0),
                        initializer: ignored,
                        body: seven,
                        affine: false,
                    },
                )
                .unwrap()
        }
        2 => {
            let condition = builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::Bool, [], 1),
                    SemanticOp::Literal(RuntimeValue::Bool(true)),
                )
                .unwrap();
            builder
                .add_typed_node(
                    owner.clone(),
                    facts(PrimitiveType::I32, [], 2),
                    SemanticOp::If {
                        condition,
                        then_node: seven,
                        else_node: seven,
                    },
                )
                .unwrap()
        }
        _ => unreachable!(),
    };
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], body))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let source = Interpreter::new(&graph, input.clone())
        .run()
        .semantic_observation();
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([], ty(PrimitiveType::I32), []),
        )],
        limits(),
    )
    .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();
    (source, ssa)
}

#[test]
fn source_and_ssa_agree_when_inout_mutates_before_panic() {
    let callee_owner = subject('2');
    let entry_owner = subject('1');
    let callee_binder = BinderId::new(callee_owner.clone(), 0, 0);
    let entry_binder = BinderId::new(entry_owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);

    let one = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::I32, [], 0),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 1,
            }),
        )
        .unwrap();
    let write = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::Unit, [], 1),
            SemanticOp::LocalWrite {
                binder: callee_binder.clone(),
                value: one,
            },
        )
        .unwrap();
    let maximum = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::I32, [], 2),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: i32::MAX.into(),
            }),
        )
        .unwrap();
    let overflow = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::I32, [Effect::Panic], 3),
            SemanticOp::Binary {
                operator: BinaryOperator::Add,
                left: maximum,
                right: one,
            },
        )
        .unwrap();
    let callee_body = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::I32, [Effect::Panic], 4),
            SemanticOp::Block {
                statements: Box::new([write]),
                tail: Some(overflow),
            },
        )
        .unwrap();
    let callee = builder
        .add_definition(ExecutableDefinition::new(
            callee_owner,
            [Parameter::new(callee_binder.clone(), ParameterMode::Inout)],
            callee_body,
        ))
        .unwrap();

    let entry_read = builder
        .add_typed_node(
            entry_owner.clone(),
            facts(PrimitiveType::I32, [], 5),
            SemanticOp::LocalRead {
                binder: entry_binder.clone(),
            },
        )
        .unwrap();
    let entry_body = builder
        .add_typed_node(
            entry_owner.clone(),
            facts(PrimitiveType::I32, [Effect::Panic], 6),
            SemanticOp::Call {
                definition: callee,
                arguments: Box::new([CallArgument::new(
                    entry_read,
                    ParameterMode::Inout,
                    Some(entry_binder.clone()),
                )]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(
            entry_owner,
            [Parameter::new(entry_binder.clone(), ParameterMode::Inout)],
            entry_body,
        ))
        .unwrap();
    let graph = builder.finish(entry).unwrap();

    let input = MachineInput::new(
        [RuntimeValue::Signed {
            width: IntegerWidth::W32,
            value: 0,
        }],
        [],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let source = Interpreter::new(&graph, input.clone()).run();
    assert_eq!(
        source.inout_outputs(),
        [RuntimeValue::Signed {
            width: IntegerWidth::W32,
            value: 1,
        }]
    );
    let Some(anvl_runtime::Outcome::Panic(info)) = source.outcome() else {
        panic!("expected source panic: {source:?}");
    };
    assert_eq!(info.payload(), &PanicPayload::Overflow);

    let program =
        lower_program(
            &graph,
            [
                (
                    callee,
                    LoweringSignature::new(
                        [LoweringParameter::new(
                            callee_binder,
                            ty(PrimitiveType::I32),
                            Ownership::Copy,
                        )
                        .with_mode(ParameterMode::Inout)],
                        ty(PrimitiveType::I32),
                        [Effect::Panic],
                    ),
                ),
                (
                    entry,
                    LoweringSignature::new(
                        [LoweringParameter::new(
                            entry_binder,
                            ty(PrimitiveType::I32),
                            Ownership::Copy,
                        )
                        .with_mode(ParameterMode::Inout)],
                        ty(PrimitiveType::I32),
                        [Effect::Panic],
                    ),
                ),
            ],
            limits(),
        )
        .unwrap();
    let ssa = SsaInterpreter::new(&program, input).run();

    assert_eq!(source.semantic_observation(), ssa);
}

#[test]
fn a_refutable_final_arm_is_tested_and_missing_matches_fail_closed() {
    use anvl_runtime::{CheckedPattern, MatchArm, Outcome};
    for flag in [true, false] {
        let owner = subject('a');
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let value = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::Bool, [], 0),
                SemanticOp::Literal(RuntimeValue::Bool(flag)),
            )
            .unwrap();
        let seven = RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7,
        };
        let answer = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U8, [], 1),
                SemanticOp::Literal(seven.clone()),
            )
            .unwrap();
        let body = builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::U8, [], 2),
                SemanticOp::Match {
                    scrutinee: value,
                    arms: Box::new([MatchArm::new(
                        CheckedPattern::Literal(RuntimeValue::Bool(true)),
                        None,
                        answer,
                    )]),
                },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(owner, [], body))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let program = lower_program(
            &graph,
            [(
                entry,
                LoweringSignature::new(
                    [],
                    SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8)),
                    [],
                ),
            )],
            limits(),
        )
        .unwrap();
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        let reference = Interpreter::new(&graph, input.clone())
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new(&program, input).run();
        assert_eq!(reference, ssa);
        if flag {
            assert_eq!(ssa.outcome(), Some(&Outcome::Return(seven)));
        } else {
            assert_eq!(ssa.invalid(), Some(&InvalidInput::TypeMismatch));
        }
    }
}
