use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, BinaryOperator, BinderId,
    CallArgument, DefinitionIndex, EXECUTABLE_GRAPH_SCHEMA, EvaluationLimit, ExecutableDefinition,
    ExecutableGraphBuilder, ExecutableNodeFacts, HostResponse, HostTranscriptEntry, Interpreter,
    MachineInput, MachineLimits, Outcome, Parameter, ParameterMode, ResourceAbort, RuntimeValue,
    SemanticOp,
};
use anvl_semantic::{AccessTransition, DigestDescriptor, ValueCategory};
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
fn ordered_fragments_preserve_indexes_and_reject_mixed_or_overlapping_bodies() {
    use anvl_runtime::{GraphError, NodeIndex, TargetPointerWidth};
    let mut serial = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let mut merged = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    for (index, owner) in ['a', 'b'].into_iter().enumerate() {
        let mut fragment =
            ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).node_offset(index as u32);
        let root = fragment
            .add_node(subject(owner), SemanticOp::Literal(RuntimeValue::Unit))
            .unwrap();
        assert_eq!(root, NodeIndex::new(index as u32));
        merged.append_fragment(fragment).unwrap();
        let serial_root = serial
            .add_node(subject(owner), SemanticOp::Literal(RuntimeValue::Unit))
            .unwrap();
        for builder in [&mut serial, &mut merged] {
            builder
                .add_definition(ExecutableDefinition::new(subject(owner), [], serial_root))
                .unwrap();
        }
    }
    assert_eq!(
        merged.finish(DefinitionIndex::new(0)).unwrap(),
        serial.finish(DefinitionIndex::new(0)).unwrap()
    );
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    assert_eq!(
        builder
            .append_fragment(ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).node_offset(1)),
        Err(GraphError::InvalidNodeIndex)
    );
    assert_eq!(
        builder.append_fragment(ExecutableGraphBuilder::new("other-schema")),
        Err(GraphError::InvalidDefinition)
    );
    assert_eq!(
        builder.append_fragment(
            ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
                .target_pointer_width(TargetPointerWidth::W32)
        ),
        Err(GraphError::InvalidDefinition)
    );
    let mut first = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    first
        .add_node(subject('a'), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    builder.append_fragment(first).unwrap();
    let mut duplicate = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).node_offset(1);
    duplicate
        .add_node(subject('a'), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    assert_eq!(
        builder.append_fragment(duplicate),
        Err(GraphError::InvalidDefinition)
    );
}

fn finish(
    builder: ExecutableGraphBuilder,
    entry: DefinitionIndex,
    input: MachineInput,
) -> anvl_runtime::Observation {
    let graph = builder.finish(entry).unwrap();
    Interpreter::new(&graph, input).run()
}

#[test]
fn executable_graph_rejects_historical_definition_owners() {
    for domain in ["definition-v1", "definition-v2", "node-v1"] {
        let owner =
            DigestDescriptor::parse("anvl-digest/1", domain, "sha256", &"a".repeat(64)).unwrap();
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let root = builder
            .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(owner, [], root))
            .unwrap();
        let result = builder.finish(entry);
        if domain == "definition-v2" {
            assert!(result.is_ok());
        } else {
            assert!(
                matches!(result, Err(anvl_runtime::GraphError::InvalidDefinition)),
                "{domain} must not authorize a current executable graph"
            );
            let mut mixed = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
            let current = subject('b');
            let root = mixed
                .add_node(current.clone(), SemanticOp::Literal(RuntimeValue::Unit))
                .unwrap();
            mixed
                .add_node(
                    DigestDescriptor::parse("anvl-digest/1", domain, "sha256", &"c".repeat(64))
                        .unwrap(),
                    SemanticOp::Literal(RuntimeValue::Unit),
                )
                .unwrap();
            let entry = mixed
                .add_definition(ExecutableDefinition::new(current, [], root))
                .unwrap();
            assert!(
                matches!(
                    mixed.finish(entry),
                    Err(anvl_runtime::GraphError::InvalidDefinition)
                ),
                "unreachable {domain} owner must not enter a mixed-domain graph"
            );
        }
    }
}

#[test]
fn repeated_execution_and_larger_limits_preserve_the_result() {
    let owner = subject('1');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let root = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Bool(true)))
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let first = Interpreter::new(
        &graph,
        MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
    )
    .run();
    let second = Interpreter::new(
        &graph,
        MachineInput::new(
            [],
            [],
            [],
            MachineLimits::generous().with_transitions(2_000_000),
        )
        .unwrap(),
    )
    .run();
    // Agreement alone would also accept two identical incomplete/wrong results.
    assert!(first.complete());
    assert_eq!(
        first.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
    assert!(first.host_events().is_empty());
    assert_eq!(first.semantic_observation(), second.semantic_observation());
    assert_eq!(first.audit().transitions(), second.audit().transitions());
}

#[test]
fn compound_float_equality_obeys_nan_and_signed_zero_rules() {
    let owner = subject('2');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let nan_left = RuntimeValue::Tuple(vec![RuntimeValue::Float32(0x7fc0_0001)].into_boxed_slice());
    let nan_right =
        RuntimeValue::Tuple(vec![RuntimeValue::Float32(0x7fc0_0001)].into_boxed_slice());
    let left = builder
        .add_node(owner.clone(), SemanticOp::Literal(nan_left))
        .unwrap();
    let right = builder
        .add_node(owner.clone(), SemanticOp::Literal(nan_right))
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Binary {
                operator: BinaryOperator::Equal,
                left,
                right,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = finish(
        builder,
        entry,
        MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
    );
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(false)))
    );

    let owner = subject('3');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let left = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Float64(0)))
        .unwrap();
    let right = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Float64((-0.0_f64).to_bits())),
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Binary {
                operator: BinaryOperator::Equal,
                left,
                right,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = finish(
        builder,
        entry,
        MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
    );
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}

#[test]
fn each_relevant_limit_has_a_distinct_incomplete_result() {
    let callee_owner = subject('4');
    let entry_owner = subject('5');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let body = builder
        .add_node(
            callee_owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unit),
        )
        .unwrap();
    let callee = builder
        .add_definition(ExecutableDefinition::new(callee_owner, [], body))
        .unwrap();
    let call = builder
        .add_node(
            entry_owner.clone(),
            SemanticOp::Call {
                definition: callee,
                arguments: Box::new([]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(entry_owner, [], call))
        .unwrap();
    let frames = finish(
        builder,
        entry,
        MachineInput::new([], [], [], MachineLimits::generous().with_frames(0)).unwrap(),
    );
    assert_eq!(frames.limit(), Some(EvaluationLimit::Frames));

    let owner = subject('6');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let literal = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Block {
                statements: vec![literal].into_boxed_slice(),
                tail: None,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let continuations = finish(
        builder,
        entry,
        MachineInput::new([], [], [], MachineLimits::generous().with_continuations(0)).unwrap(),
    );
    assert_eq!(continuations.limit(), Some(EvaluationLimit::Continuations));
}

#[test]
fn entry_parameters_obey_the_local_limit_before_host_dispatch() {
    use anvl_runtime::TargetPointerWidth;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let owner = subject('a');
        let read = BinderId::new(owner.clone(), 0, 0);
        let inout = BinderId::new(owner.clone(), 0, 1);
        let mut builder =
            ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
        let effect = builder
            .add_node(
                owner.clone(),
                SemanticOp::HostCall {
                    capability: "test.trace".into(),
                    operation: "emit".into(),
                    arguments: Box::new([]),
                },
            )
            .unwrap();
        let value = builder
            .add_node(
                owner.clone(),
                SemanticOp::LocalRead {
                    binder: inout.clone(),
                },
            )
            .unwrap();
        let body = builder
            .add_node(
                owner.clone(),
                SemanticOp::Block {
                    statements: Box::new([effect]),
                    tail: Some(value),
                },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(
                owner,
                [
                    Parameter::new(read, ParameterMode::Read),
                    Parameter::new(inout, ParameterMode::Inout),
                ],
                body,
            ))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        for cap in [0, 1, 2] {
            let mut calls = 0;
            let result = Interpreter::new(
                &graph,
                MachineInput::new(
                    [RuntimeValue::Bool(false), RuntimeValue::Bool(true)],
                    [],
                    [],
                    MachineLimits::generous().with_locals(cap),
                )
                .unwrap(),
            )
            .run_with_host(&mut |_| {
                calls += 1;
                Ok(HostResponse::Value(RuntimeValue::Unit))
            });
            assert_eq!(result.inout_outputs(), [RuntimeValue::Bool(true)]);
            assert_eq!(result.invalid(), None);
            assert_eq!(calls, usize::from(cap == 2));
            assert_eq!(result.summary().host_attempts, calls as u64);
            if cap == 2 {
                assert!(result.complete());
                assert_eq!(
                    result.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Bool(true)))
                );
                assert_eq!(result.limit(), None);
            } else {
                assert!(!result.complete());
                assert_eq!(result.outcome(), None);
                assert_eq!(result.limit(), Some(&EvaluationLimit::Locals));
                assert_eq!(result.metrics().transitions, 0);
            }
            if target == TargetPointerWidth::W32 {
                let wrong_target = Interpreter::new(
                    &graph,
                    MachineInput::new(
                        [
                            RuntimeValue::Bool(false),
                            RuntimeValue::Unsigned {
                                width: anvl_runtime::IntegerWidth::Pointer64,
                                value: 0,
                            },
                        ],
                        [],
                        [],
                        MachineLimits::generous().with_locals(cap),
                    )
                    .unwrap(),
                )
                .run_with_host(&mut |_| panic!("invalid target cannot dispatch"));
                assert_eq!(
                    wrong_target.invalid(),
                    Some(&anvl_runtime::InvalidInput::TypeMismatch)
                );
                assert_eq!(wrong_target.limit(), None);
            }
        }
    }
}

#[test]
fn host_trace_and_request_limits_are_distinct() {
    let owner = subject('7');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::HostCall {
                capability: "test.trace".into(),
                operation: "emit".into(),
                arguments: Box::new([]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let transcript = || {
        [HostTranscriptEntry::new(
            0,
            "test.trace",
            "emit",
            [],
            HostResponse::Value(RuntimeValue::Unit),
        )]
    };
    let request_limit = Interpreter::new(
        &graph,
        MachineInput::new(
            [],
            [],
            transcript(),
            MachineLimits::generous().with_host_requests(0),
        )
        .unwrap(),
    )
    .run();
    assert_eq!(request_limit.limit(), Some(EvaluationLimit::HostRequests));
    let trace_limit = Interpreter::new(
        &graph,
        MachineInput::new(
            [],
            [],
            transcript(),
            MachineLimits::generous().with_trace_events(0),
        )
        .unwrap(),
    )
    .run();
    assert_eq!(trace_limit.limit(), Some(EvaluationLimit::TraceEvents));
}

#[test]
fn resource_abort_makes_no_cleanup_promise() {
    let owner = subject('8');
    let binder = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let owned = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Text("live".into())),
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
                arguments: vec![unit].into_boxed_slice(),
            },
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Let {
                binder,
                initializer: owned,
                body: allocation,
                affine: true,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let observation = finish(
        builder,
        entry,
        MachineInput::new(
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
        .unwrap(),
    );
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::ResourceAbort(ResourceAbort::OutOfMemory))
    );
    assert!(observation.audit().drops().is_empty());
}

#[test]
fn entry_inout_is_returned_as_an_explicit_observation() {
    let owner = subject('9');
    let binder = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let replacement = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Bool(true)))
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::LocalWrite {
                binder: binder.clone(),
                value: replacement,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(
            owner,
            [Parameter::new(binder, ParameterMode::Inout)],
            root,
        ))
        .unwrap();
    let observation = finish(
        builder,
        entry,
        MachineInput::new(
            [RuntimeValue::Bool(false)],
            [],
            [],
            MachineLimits::generous(),
        )
        .unwrap(),
    );
    assert_eq!(observation.inout_outputs(), [RuntimeValue::Bool(true)]);
}

#[test]
fn typed_source_facts_are_retained_but_do_not_change_execution() {
    let owner = subject('a');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = ExecutableNodeFacts::new(
        CanonicalType::Primitive(PrimitiveType::Bool),
        [Effect::Panic],
        ValueCategory::Value,
        AccessTransition::Read,
        7,
    );
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts.clone(),
            SemanticOp::Literal(RuntimeValue::Bool(true)),
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    assert_eq!(graph.nodes()[0].facts(), &facts);
    let observation = Interpreter::new(
        &graph,
        MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
    )
    .run();
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}

#[test]
fn call_modes_are_checked_before_execution() {
    let callee_owner = subject('b');
    let entry_owner = subject('c');
    let parameter = BinderId::new(callee_owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let body = builder
        .add_node(
            callee_owner.clone(),
            SemanticOp::Literal(RuntimeValue::Unit),
        )
        .unwrap();
    let callee = builder
        .add_definition(ExecutableDefinition::new(
            callee_owner,
            [Parameter::new(parameter, ParameterMode::Read)],
            body,
        ))
        .unwrap();
    let value = builder
        .add_node(entry_owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let call = builder
        .add_node(
            entry_owner.clone(),
            SemanticOp::Call {
                definition: callee,
                arguments: vec![CallArgument::new(value, ParameterMode::Take, None)]
                    .into_boxed_slice(),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(entry_owner, [], call))
        .unwrap();
    assert_eq!(
        builder.finish(entry),
        Err(anvl_runtime::GraphError::InvalidCall)
    );
}
