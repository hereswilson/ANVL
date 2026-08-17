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
        "definition-v1",
        "sha256",
        &byte.to_string().repeat(64),
    )
    .unwrap()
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
    assert_eq!(first.outcome(), second.outcome());
    assert_eq!(first.host_events(), second.host_events());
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
