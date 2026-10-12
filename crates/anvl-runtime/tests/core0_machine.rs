use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, BinaryOperator, BinderId,
    CallArgument, CheckedPattern, ContractPhase, ContractProofStatus, DefinitionIndex,
    EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder, GraphError,
    HostResponse, HostTranscriptEntry, IntegerWidth, Interpreter, InvalidInput, MachineInput,
    MachineLimits, MatchArm, Outcome, PanicPayload, Parameter, ParameterMode, PropagationFamily,
    RuntimeNominalSubjects, RuntimeValue, SemanticOp, ShortCircuitOperator,
};
use anvl_semantic::DigestDescriptor;

fn subject(byte: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        "definition-v2",
        "sha256",
        &byte.to_string().repeat(64),
    )
    .unwrap()
}

fn run(
    builder: ExecutableGraphBuilder,
    entry: DefinitionIndex,
    allocator: impl IntoIterator<Item = AllocationTranscriptEntry>,
    host: impl IntoIterator<Item = HostTranscriptEntry>,
) -> anvl_runtime::Observation {
    let graph = builder.finish(entry).unwrap();
    Interpreter::new(
        &graph,
        MachineInput::new([], allocator, host, MachineLimits::generous()).unwrap(),
    )
    .run()
}

#[test]
fn checked_integer_overflow_is_structured_panic() {
    let owner = subject('1');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let left = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W8,
                value: 127,
            }),
        )
        .unwrap();
    let right = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W8,
                value: 1,
            }),
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Binary {
                operator: BinaryOperator::Add,
                left,
                right,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    let Some(Outcome::Panic(info)) = observation.outcome() else {
        panic!("expected overflow panic: {observation:?}");
    };
    assert_eq!(info.payload(), &PanicPayload::Overflow);
}

#[test]
fn integer_division_remainder_and_shift_rules_are_exact() {
    fn evaluate(operator: BinaryOperator, left: RuntimeValue, right: RuntimeValue) -> Outcome {
        let owner = subject('e');
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let left = builder
            .add_node(owner.clone(), SemanticOp::Literal(left))
            .unwrap();
        let right = builder
            .add_node(owner.clone(), SemanticOp::Literal(right))
            .unwrap();
        let root = builder
            .add_node(
                owner.clone(),
                SemanticOp::Binary {
                    operator,
                    left,
                    right,
                },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(owner, [], root))
            .unwrap();
        run(builder, entry, [], []).outcome().unwrap().clone()
    }

    let signed = |value| RuntimeValue::Signed {
        width: IntegerWidth::W8,
        value,
    };
    let unsigned = |value| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    };
    assert_eq!(
        evaluate(BinaryOperator::Divide, signed(-7), signed(3)),
        Outcome::Return(signed(-2))
    );
    assert_eq!(
        evaluate(BinaryOperator::Remainder, signed(-7), signed(3)),
        Outcome::Return(signed(-1))
    );
    assert_eq!(
        evaluate(BinaryOperator::ShiftRight, signed(-4), signed(1)),
        Outcome::Return(signed(-2))
    );
    assert_eq!(
        evaluate(BinaryOperator::ShiftLeft, unsigned(1), unsigned(7)),
        Outcome::Return(unsigned(128))
    );

    for (operator, left, right, expected) in [
        (
            BinaryOperator::Divide,
            signed(1),
            signed(0),
            PanicPayload::DivideByZero,
        ),
        (
            BinaryOperator::Divide,
            signed(-128),
            signed(-1),
            PanicPayload::Overflow,
        ),
        (
            BinaryOperator::ShiftLeft,
            unsigned(1),
            unsigned(8),
            PanicPayload::InvalidShift,
        ),
        (
            BinaryOperator::ShiftRight,
            signed(1),
            signed(-1),
            PanicPayload::InvalidShift,
        ),
    ] {
        let Outcome::Panic(info) = evaluate(operator, left, right) else {
            panic!("expected integer panic")
        };
        assert_eq!(info.payload(), &expected);
    }
}

#[test]
fn short_circuit_does_not_consume_the_unselected_effect() {
    let owner = subject('2');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let left = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let right = builder
        .add_node(
            owner.clone(),
            SemanticOp::HostCall {
                capability: "test.trace".into(),
                operation: "bool".into(),
                arguments: Box::new([]),
            },
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::ShortCircuit {
                operator: ShortCircuitOperator::And,
                left,
                right,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(false)))
    );
    assert!(observation.host_events().is_empty());
}

#[test]
fn calls_and_returns_use_explicit_frames() {
    let callee_owner = subject('3');
    let entry_owner = subject('4');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let seven = builder
        .add_node(
            callee_owner.clone(),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W64,
                value: 7,
            }),
        )
        .unwrap();
    let returned = builder
        .add_node(callee_owner.clone(), SemanticOp::Return(seven))
        .unwrap();
    let callee = builder
        .add_definition(ExecutableDefinition::new(callee_owner, [], returned))
        .unwrap();
    let call = builder
        .add_node(
            entry_owner.clone(),
            SemanticOp::Call {
                definition: callee,
                arguments: Box::<[CallArgument]>::default(),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(entry_owner, [], call))
        .unwrap();
    let observation = run(builder, entry, [], []);

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Signed {
            width: IntegerWidth::W64,
            value: 7,
        }))
    );
}

#[test]
fn record_fields_and_variant_patterns_use_declaration_ordinals() {
    let owner = subject('5');
    let record = subject('6');
    let variant = subject('7');
    let binder = BinderId::new(owner.clone(), 1, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let one = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 1,
            }),
        )
        .unwrap();
    let two = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 2,
            }),
        )
        .unwrap();
    let made_record = builder
        .add_node(
            owner.clone(),
            SemanticOp::ConstructRecord {
                definition: record,
                field_count: 2,
                fields_in_evaluation_order: vec![(1, two), (0, one)].into_boxed_slice(),
            },
        )
        .unwrap();
    let projected = builder
        .add_node(
            owner.clone(),
            SemanticOp::ProjectField {
                base: made_record,
                field_ordinal: 1,
            },
        )
        .unwrap();
    let made_variant = builder
        .add_node(
            owner.clone(),
            SemanticOp::ConstructVariant {
                definition: variant.clone(),
                variant_ordinal: 3,
                payload: Some(projected),
            },
        )
        .unwrap();
    let read = builder
        .add_node(
            owner.clone(),
            SemanticOp::LocalRead {
                binder: binder.clone(),
            },
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Match {
                scrutinee: made_variant,
                arms: vec![MatchArm::new(
                    CheckedPattern::Variant {
                        definition: variant,
                        variant_ordinal: 3,
                        payload: Some(Box::new(CheckedPattern::Bind(binder))),
                    },
                    None,
                    read,
                )]
                .into_boxed_slice(),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 2,
        }))
    );
}

#[test]
fn arithmetic_nan_is_positive_canonical() {
    let owner = subject('8');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let positive_infinity = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Float64(f64::INFINITY.to_bits())),
        )
        .unwrap();
    let negative_infinity = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Float64(f64::NEG_INFINITY.to_bits())),
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Binary {
                operator: BinaryOperator::Add,
                left: positive_infinity,
                right: negative_infinity,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Float64(
            0x7ff8_0000_0000_0000
        )))
    );
}

#[test]
fn exact_transcripts_reject_mismatch_and_extra_entries() {
    let owner = subject('9');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
        .runtime_nominals(RuntimeNominalSubjects::new(subject('e'), subject('f')));
    let value = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Allocate {
                operation: AllocationOperation::TryBox,
                arguments: vec![value].into_boxed_slice(),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let mismatch = run(
        builder,
        entry,
        [AllocationTranscriptEntry::new(
            0,
            AllocationOperation::TryTextClone,
            0,
            AllocationResponse::Failure,
        )],
        [],
    );
    assert_eq!(
        mismatch.invalid(),
        Some(&InvalidInput::AllocatorRequestMismatch)
    );

    let owner = subject('a');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let root = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let extra = run(
        builder,
        entry,
        [],
        [HostTranscriptEntry::new(
            0,
            "test.trace",
            "unused",
            [],
            HostResponse::Value(RuntimeValue::Unit),
        )],
    );
    assert_eq!(extra.invalid(), Some(&InvalidInput::ExtraHostResponse));
}

#[test]
fn executable_graph_rejects_unknown_schema_and_expression_cycles() {
    let owner = subject('b');
    let mut current = ExecutableGraphBuilder::new("anvl-tsg-exec/0.3");
    let root = current
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let entry = current
        .add_definition(ExecutableDefinition::new(owner.clone(), [], root))
        .unwrap();
    assert_eq!(
        run(current, entry, [], []).outcome(),
        Some(&Outcome::Return(RuntimeValue::Unit))
    );
    for schema in ["anvl-tsg-exec/0.2", "anvl-tsg-exec/999"] {
        let mut unknown = ExecutableGraphBuilder::new(schema);
        let root = unknown
            .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
            .unwrap();
        let entry = unknown
            .add_definition(ExecutableDefinition::new(owner.clone(), [], root))
            .unwrap();
        assert_eq!(unknown.finish(entry), Err(GraphError::UnknownSchema));
    }

    let mut cyclic = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let root = cyclic
        .add_node(
            owner.clone(),
            SemanticOp::Block {
                statements: vec![anvl_runtime::NodeIndex::new(0)].into_boxed_slice(),
                tail: None,
            },
        )
        .unwrap();
    let entry = cyclic
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    assert_eq!(cyclic.finish(entry), Err(GraphError::ExpressionCycle));
}

#[test]
fn loops_break_without_using_the_rust_call_stack() {
    let owner = subject('c');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let answer = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: 42,
            }),
        )
        .unwrap();
    let break_node = builder
        .add_node(owner.clone(), SemanticOp::Break(Some(answer)))
        .unwrap();
    let root = builder
        .add_node(owner.clone(), SemanticOp::Loop { body: break_node })
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W32,
            value: 42,
        }))
    );
}

#[test]
fn move_prevents_a_second_read_and_avoids_a_second_drop() {
    let owner = subject('d');
    let binder = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let value = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Text("owned".into())),
        )
        .unwrap();
    let moved = builder
        .add_node(
            owner.clone(),
            SemanticOp::Move {
                binder: binder.clone(),
            },
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Let {
                binder: binder.clone(),
                initializer: value,
                body: moved,
                affine: true,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Text("owned".into())))
    );
    assert!(observation.audit().drops().is_empty());
}

#[test]
fn contracts_execute_even_when_statically_discharged() {
    let owner = subject('e');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let condition = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::ContractCheck {
                phase: ContractPhase::Ensures,
                ordinal: 2,
                proof_status: ContractProofStatus::Discharged,
                condition,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    let Some(Outcome::Panic(info)) = observation.outcome() else {
        panic!("expected contract panic: {observation:?}");
    };
    assert_eq!(
        info.payload(),
        &PanicPayload::ContractViolation {
            phase: ContractPhase::Ensures,
            ordinal: 2,
        }
    );
}

#[test]
fn definition_contracts_wrap_the_body_and_can_read_the_result() {
    let owner = subject('9');
    let result = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let required = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Bool(true)))
        .unwrap();
    let requires = builder
        .add_node(
            owner.clone(),
            SemanticOp::ContractCheck {
                phase: ContractPhase::Requires,
                ordinal: 0,
                proof_status: ContractProofStatus::Discharged,
                condition: required,
            },
        )
        .unwrap();
    let body = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 7,
            }),
        )
        .unwrap();
    let read_result = builder
        .add_node(
            owner.clone(),
            SemanticOp::LocalRead {
                binder: result.clone(),
            },
        )
        .unwrap();
    let expected = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 7,
            }),
        )
        .unwrap();
    let equal = builder
        .add_node(
            owner.clone(),
            SemanticOp::Binary {
                operator: BinaryOperator::Equal,
                left: read_result,
                right: expected,
            },
        )
        .unwrap();
    let ensures = builder
        .add_node(
            owner.clone(),
            SemanticOp::ContractCheck {
                phase: ContractPhase::Ensures,
                ordinal: 0,
                proof_status: ContractProofStatus::Unknown,
                condition: equal,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], body).contracts(
            [requires],
            [ensures],
            Some(result),
        ))
        .unwrap();

    let observation = run(builder, entry, [], []);

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7,
        }))
    );
}

#[test]
fn propagation_returns_failure_and_unwraps_success() {
    let owner = subject('f');
    let result_definition = subject('0');
    let error = RuntimeValue::Variant {
        definition: result_definition.clone(),
        variant_ordinal: 1,
        payload: Some(Box::new(RuntimeValue::Text("error".into()))),
    };
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let operand = builder
        .add_node(owner.clone(), SemanticOp::Literal(error.clone()))
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Propagate {
                family: PropagationFamily::Result {
                    definition: result_definition,
                    success_ordinal: 0,
                    failure_ordinal: 1,
                },
                operand,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    assert_eq!(observation.outcome(), Some(&Outcome::Return(error)));
}

#[test]
fn call_arguments_bind_parameters_by_mode() {
    let callee_owner = subject('a');
    let entry_owner = subject('b');
    let parameter = BinderId::new(callee_owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let body = builder
        .add_node(
            callee_owner.clone(),
            SemanticOp::LocalRead {
                binder: parameter.clone(),
            },
        )
        .unwrap();
    let callee = builder
        .add_definition(ExecutableDefinition::new(
            callee_owner,
            [Parameter::new(parameter, ParameterMode::Read)],
            body,
        ))
        .unwrap();
    let argument = builder
        .add_node(
            entry_owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W16,
                value: 9,
            }),
        )
        .unwrap();
    let call = builder
        .add_node(
            entry_owner.clone(),
            SemanticOp::Call {
                definition: callee,
                arguments: vec![CallArgument::new(argument, ParameterMode::Read, None)]
                    .into_boxed_slice(),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(entry_owner, [], call))
        .unwrap();
    let observation = run(builder, entry, [], []);

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W16,
            value: 9,
        }))
    );
}

#[test]
fn checked_index_reports_bounds_without_host_panic() {
    let owner = subject('c');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let array = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Array(
                vec![RuntimeValue::Unit].into_boxed_slice(),
            )),
        )
        .unwrap();
    let index = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value: 1,
            }),
        )
        .unwrap();
    let root = builder
        .add_node(owner.clone(), SemanticOp::Index { base: array, index })
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    let Some(Outcome::Panic(info)) = observation.outcome() else {
        panic!("expected bounds panic: {observation:?}");
    };
    assert_eq!(info.payload(), &PanicPayload::Bounds);
}

#[test]
fn false_match_guard_skips_its_body_and_selects_the_next_arm() {
    let owner = subject('d');
    let first = BinderId::new(owner.clone(), 1, 0);
    let second = BinderId::new(owner.clone(), 2, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let scrutinee = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Bool(true)))
        .unwrap();
    let guard = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let unreachable_body = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let selected_body = builder
        .add_node(
            owner.clone(),
            SemanticOp::LocalRead {
                binder: second.clone(),
            },
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Match {
                scrutinee,
                arms: vec![
                    MatchArm::new(CheckedPattern::Bind(first), Some(guard), unreachable_body),
                    MatchArm::new(CheckedPattern::Bind(second), None, selected_body),
                ]
                .into_boxed_slice(),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = run(builder, entry, [], []);

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}

#[test]
fn text_queries_require_their_declared_index_shape() {
    use anvl_runtime::TextQuery;
    for (operation, has_index, accepted) in [
        (
            TextQuery::ScalarAt {
                definition: subject('b'),
            },
            false,
            false,
        ),
        (TextQuery::ByteLen, true, false),
        (
            TextQuery::ScalarAt {
                definition: subject('b'),
            },
            true,
            true,
        ),
    ] {
        let owner = subject('a');
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let text = builder
            .add_node(
                owner.clone(),
                SemanticOp::Literal(RuntimeValue::Text("aé".into())),
            )
            .unwrap();
        let index = has_index.then(|| {
            builder
                .add_node(
                    owner.clone(),
                    SemanticOp::Literal(RuntimeValue::Unsigned {
                        width: IntegerWidth::Pointer64,
                        value: 1,
                    }),
                )
                .unwrap()
        });
        let body = builder
            .add_node(
                owner.clone(),
                SemanticOp::TextQuery {
                    operation,
                    text,
                    index,
                },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(owner, [], body))
            .unwrap();
        if accepted {
            let observation = run(builder, entry, [], []);
            assert_eq!(
                observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Variant {
                    definition: subject('b'),
                    variant_ordinal: 0,
                    payload: Some(Box::new(RuntimeValue::Character('é')))
                }))
            );
        } else {
            assert_eq!(
                builder.finish(entry).err(),
                Some(GraphError::InvalidOperation)
            );
        }
    }
}
