use anvl_runtime::{
    AllocError, AllocationOperation, AllocationResponse, AllocationTranscriptEntry, BinderId,
    EXECUTABLE_GRAPH_SCHEMA, EvaluationLimit, ExecutableDefinition, ExecutableGraphBuilder,
    HostResponse, HostTranscriptEntry, Interpreter, MachineInput, MachineLimits, NodeSubject,
    Outcome, PanicPayload, RuntimeNominalSubjects, RuntimeValue, SemanticOp,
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

fn runtime_nominals() -> RuntimeNominalSubjects {
    RuntimeNominalSubjects::new(subject('e'), subject('f'))
}

#[test]
fn evaluates_strict_order_with_exact_host_transcript() {
    let owner = subject('a');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let first = builder
        .add_node(
            owner.clone(),
            SemanticOp::HostCall {
                capability: "test.trace".into(),
                operation: "emit".into(),
                arguments: vec![].into_boxed_slice(),
            },
        )
        .unwrap();
    let second = builder
        .add_node(
            owner.clone(),
            SemanticOp::HostCall {
                capability: "test.trace".into(),
                operation: "emit".into(),
                arguments: vec![].into_boxed_slice(),
            },
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Block {
                statements: vec![first].into_boxed_slice(),
                tail: Some(second),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [],
        [],
        [
            HostTranscriptEntry::new(
                0,
                "test.trace",
                "emit",
                [],
                HostResponse::Value(RuntimeValue::Text("A".into())),
            ),
            HostTranscriptEntry::new(
                1,
                "test.trace",
                "emit",
                [],
                HostResponse::Value(RuntimeValue::Text("B".into())),
            ),
        ],
        MachineLimits::generous(),
    )
    .unwrap();

    let observation = Interpreter::new(&graph, input).run();
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Text("B".into())))
    );
    assert_eq!(
        observation
            .host_events()
            .iter()
            .map(|event| event.response().clone())
            .collect::<Vec<_>>(),
        vec![
            RuntimeValue::Text("A".into()),
            RuntimeValue::Text("B".into())
        ]
    );
}

#[test]
fn panic_unwinds_affine_bindings_in_reverse_completion_order() {
    let owner = subject('b');
    let outer = BinderId::new(owner.clone(), 0, 0);
    let inner = BinderId::new(owner.clone(), 1, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let outer_value = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Text("outer".into())),
        )
        .unwrap();
    let inner_value = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Text("inner".into())),
        )
        .unwrap();
    let panic = builder
        .add_node(
            owner.clone(),
            SemanticOp::Panic(PanicPayload::AssertionFailed),
        )
        .unwrap();
    let inner_let = builder
        .add_node(
            owner.clone(),
            SemanticOp::Let {
                binder: inner.clone(),
                initializer: inner_value,
                body: panic,
                affine: true,
            },
        )
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Let {
                binder: outer.clone(),
                initializer: outer_value,
                body: inner_let,
                affine: true,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let observation = Interpreter::new(
        &graph,
        MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
    )
    .run();

    assert!(matches!(observation.outcome(), Some(Outcome::Panic(_))));
    assert_eq!(observation.audit().drops(), &[inner, outer]);
}

#[test]
fn allocation_failures_preserve_the_semantic_boundary() {
    let owner = subject('c');
    let subjects = runtime_nominals();
    let mut builder =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).runtime_nominals(subjects.clone());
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
    let graph = builder.finish(entry).unwrap();
    let input = MachineInput::new(
        [],
        [AllocationTranscriptEntry::new(
            0,
            AllocationOperation::TryBox,
            1,
            AllocationResponse::Failure,
        )],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let observation = Interpreter::new(&graph, input).run();

    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::allocation_result(
            &subjects,
            Err(AllocError::OutOfMemory),
        )))
    );
    assert_eq!(observation.allocation_events().len(), 1);
}

#[test]
fn deterministic_limits_are_incomplete_not_language_results() {
    let owner = subject('d');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let root = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(entry).unwrap();
    let limits = MachineLimits::generous().with_transitions(0);
    let observation =
        Interpreter::new(&graph, MachineInput::new([], [], [], limits).unwrap()).run();

    assert_eq!(observation.outcome(), None);
    assert_eq!(observation.limit(), Some(EvaluationLimit::Transitions));
    assert!(!observation.complete());
}

#[test]
fn panic_drops_only_completed_affine_aggregate_fields_in_reverse_order() {
    let owner = subject('5');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let first = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Text("first".into())),
        )
        .unwrap();
    let second = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Text("second".into())),
        )
        .unwrap();
    let message = builder
        .add_node(
            owner.clone(),
            SemanticOp::Literal(RuntimeValue::Text("stop".into())),
        )
        .unwrap();
    let panic = builder
        .add_node(owner.clone(), SemanticOp::PanicExplicit { message })
        .unwrap();
    let body = builder
        .add_node(
            owner.clone(),
            SemanticOp::Array([first, second, panic].into()),
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner.clone(), [], body))
        .unwrap();
    let graph = builder.finish(entry).unwrap();

    let observation = Interpreter::new(
        &graph,
        MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
    )
    .run();

    assert_eq!(
        observation.audit().temporary_drops(),
        &[
            NodeSubject::new(owner.clone(), 1),
            NodeSubject::new(owner, 0),
        ]
    );
}
