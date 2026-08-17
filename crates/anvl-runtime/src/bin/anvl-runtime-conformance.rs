#![forbid(unsafe_code)]

use anvl_runtime::{
    AllocError, AllocationOperation, AllocationResponse, AllocationTranscriptEntry, BinaryOperator,
    EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder, HostResponse,
    HostTranscriptEntry, IntegerWidth, Interpreter, MachineInput, MachineLimits, Observation,
    Outcome, PanicPayload, RuntimeNominalSubjects, RuntimeValue, SemanticOp, ShortCircuitOperator,
};
use anvl_semantic::DigestDescriptor;

fn subject(byte: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        "definition-v1",
        "sha256",
        &byte.to_string().repeat(64),
    )
    .expect("fixture subject")
}

fn run(
    builder: ExecutableGraphBuilder,
    entry: anvl_runtime::DefinitionIndex,
    allocator: impl IntoIterator<Item = AllocationTranscriptEntry>,
    host: impl IntoIterator<Item = HostTranscriptEntry>,
    limits: MachineLimits,
) -> Observation {
    let graph = builder.finish(entry).expect("valid fixture graph");
    Interpreter::new(
        &graph,
        MachineInput::new([], allocator, host, limits).expect("valid fixture input"),
    )
    .run()
}

fn literal_binary(
    owner: DigestDescriptor,
    left: RuntimeValue,
    operator: BinaryOperator,
    right: RuntimeValue,
) -> (ExecutableGraphBuilder, anvl_runtime::DefinitionIndex) {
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
    (builder, entry)
}

fn scenarios() -> Vec<(&'static str, Observation)> {
    let mut output = Vec::new();

    let (builder, entry) = literal_binary(
        subject('1'),
        RuntimeValue::Signed {
            width: IntegerWidth::W8,
            value: 1,
        },
        BinaryOperator::Add,
        RuntimeValue::Signed {
            width: IntegerWidth::W8,
            value: 2,
        },
    );
    output.push((
        "checked_add",
        run(builder, entry, [], [], MachineLimits::generous()),
    ));

    let (builder, entry) = literal_binary(
        subject('2'),
        RuntimeValue::Signed {
            width: IntegerWidth::W8,
            value: 127,
        },
        BinaryOperator::Add,
        RuntimeValue::Signed {
            width: IntegerWidth::W8,
            value: 1,
        },
    );
    output.push((
        "overflow",
        run(builder, entry, [], [], MachineLimits::generous()),
    ));

    let owner = subject('3');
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
    output.push((
        "short_circuit",
        run(builder, entry, [], [], MachineLimits::generous()),
    ));

    let owner = subject('4');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let first = builder
        .add_node(
            owner.clone(),
            SemanticOp::HostCall {
                capability: "test.trace".into(),
                operation: "emit".into(),
                arguments: Box::new([]),
            },
        )
        .unwrap();
    let second = builder
        .add_node(
            owner.clone(),
            SemanticOp::HostCall {
                capability: "test.trace".into(),
                operation: "emit".into(),
                arguments: Box::new([]),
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
    output.push((
        "host_order",
        run(
            builder,
            entry,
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
        ),
    ));

    let owner = subject('5');
    let runtime_subjects = RuntimeNominalSubjects::new(subject('6'), subject('7'));
    let mut builder =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).runtime_nominals(runtime_subjects);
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
    output.push((
        "fallible_oom",
        run(
            builder,
            entry,
            [AllocationTranscriptEntry::new(
                0,
                AllocationOperation::TryBox,
                1,
                AllocationResponse::Failure,
            )],
            [],
            MachineLimits::generous(),
        ),
    ));

    let owner = subject('8');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let value = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Allocate {
                operation: AllocationOperation::Box,
                arguments: vec![value].into_boxed_slice(),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    output.push((
        "infallible_oom",
        run(
            builder,
            entry,
            [AllocationTranscriptEntry::new(
                0,
                AllocationOperation::Box,
                1,
                AllocationResponse::Failure,
            )],
            [],
            MachineLimits::generous(),
        ),
    ));

    let owner = subject('9');
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let root = builder
        .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    output.push((
        "transition_limit",
        run(
            builder,
            entry,
            [],
            [],
            MachineLimits::generous().with_transitions(0),
        ),
    ));

    let (builder, entry) = literal_binary(
        subject('a'),
        RuntimeValue::Float64(f64::INFINITY.to_bits()),
        BinaryOperator::Add,
        RuntimeValue::Float64(f64::NEG_INFINITY.to_bits()),
    );
    output.push((
        "canonical_nan",
        run(builder, entry, [], [], MachineLimits::generous()),
    ));
    output
}

fn value_text(value: &RuntimeValue) -> String {
    match value {
        RuntimeValue::Unit => "unit".into(),
        RuntimeValue::Bool(value) => format!("bool:{value}"),
        RuntimeValue::Signed { width, value } => format!("i{}:{value}", width.bits()),
        RuntimeValue::Float64(bits) => format!("f64:{bits:016x}"),
        RuntimeValue::Text(value) => format!("text:{value}"),
        RuntimeValue::Variant {
            variant_ordinal: 1,
            payload: Some(payload),
            ..
        } => match payload.as_ref() {
            RuntimeValue::Variant {
                variant_ordinal: 0, ..
            } => format!("result_err:{:?}", AllocError::OutOfMemory),
            RuntimeValue::Variant {
                variant_ordinal: 1, ..
            } => format!("result_err:{:?}", AllocError::CapacityOverflow),
            _ => "result_err:unknown".into(),
        },
        other => format!("{other:?}"),
    }
}

fn observation_text(observation: &Observation) -> (String, String) {
    if let Some(limit) = observation.limit() {
        return ("incomplete".into(), format!("limit:{limit:?}"));
    }
    if let Some(invalid) = observation.invalid() {
        return ("invalid".into(), format!("invalid:{invalid:?}"));
    }
    let outcome = match observation.outcome().expect("complete outcome") {
        Outcome::Return(value) => format!("return:{}", value_text(value)),
        Outcome::Panic(info) => match info.payload() {
            PanicPayload::ContractViolation { phase, ordinal } => {
                format!("panic:ContractViolation:{phase:?}:{ordinal}")
            }
            payload => format!("panic:{payload:?}"),
        },
        Outcome::ResourceAbort(abort) => format!("resource_abort:{abort:?}"),
    };
    ("completed".into(), outcome)
}

fn json_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn main() {
    let rows = scenarios()
        .into_iter()
        .map(|(id, observation)| {
            let (status, outcome) = observation_text(&observation);
            let events = observation
                .host_events()
                .iter()
                .map(|event| json_string(&value_text(event.response())))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"id\":{},\"status\":{},\"outcome\":{},\"host_events\":[{}],\"allocation_events\":{},\"drops\":{},\"transitions\":{}}}",
                json_string(id),
                json_string(&status),
                json_string(&outcome),
                events,
                observation.allocation_events().len(),
                observation.audit().drops().len(),
                observation.audit().transitions(),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    println!("{{\"schema\":\"anvl-runtime-conformance-results/1\",\"cases\":[{rows}]}}");
}
