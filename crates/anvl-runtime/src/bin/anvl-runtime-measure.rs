use std::error::Error;
use std::time::Instant;

use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, BinderId, CallArgument,
    EXECUTABLE_GRAPH_SCHEMA, EvaluationLimit, ExecutableDefinition, ExecutableGraphBuilder,
    HostResponse, HostTranscriptEntry, Interpreter, MachineInput, MachineLimits, Outcome,
    Parameter, ParameterMode, RuntimeNominalSubjects, RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_semantic::DigestDescriptor;

fn subject(byte: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        "definition-v1",
        "sha256",
        &byte.to_string().repeat(64),
    )
    .expect("measurement subjects are fixed valid digests")
}

fn main() -> Result<(), Box<dyn Error>> {
    let callee_owner = subject('a');
    let entry_owner = subject('b');
    let parameter = BinderId::new(callee_owner.clone(), 0, 0);
    let nominals = RuntimeNominalSubjects::new(subject('c'), subject('d'));
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
        .runtime_nominals(nominals)
        .target_pointer_width(TargetPointerWidth::W64);
    let parameter_read = builder.add_node(
        callee_owner.clone(),
        SemanticOp::LocalRead {
            binder: parameter.clone(),
        },
    )?;
    let allocation = builder.add_node(
        callee_owner.clone(),
        SemanticOp::Allocate {
            operation: AllocationOperation::TryBox,
            arguments: [parameter_read].into(),
        },
    )?;
    let callee = builder.add_definition(ExecutableDefinition::new(
        callee_owner,
        [Parameter::new(parameter, ParameterMode::Read)],
        allocation,
    ))?;
    let host = builder.add_node(
        entry_owner.clone(),
        SemanticOp::HostCall {
            capability: "measure.input".into(),
            operation: "next".into(),
            arguments: Box::new([]),
        },
    )?;
    let call = builder.add_node(
        entry_owner.clone(),
        SemanticOp::Call {
            definition: callee,
            arguments: [CallArgument::new(host, ParameterMode::Read, None)].into(),
        },
    )?;
    let entry = builder.add_definition(ExecutableDefinition::new(entry_owner, [], call))?;
    let graph = builder.finish(entry)?;

    let value = RuntimeValue::Unsigned {
        width: anvl_runtime::IntegerWidth::W8,
        value: 7,
    };
    let allocator = AllocationTranscriptEntry::new(
        0,
        AllocationOperation::TryBox,
        1,
        AllocationResponse::Success,
    );
    let host = HostTranscriptEntry::new(0, "measure.input", "next", [], HostResponse::Value(value));
    let iterations = 101_u64;
    let mut elapsed = Vec::with_capacity(iterations as usize);
    let mut observation = None;
    for _ in 0..iterations {
        let input = MachineInput::new(
            [],
            [allocator.clone()],
            [host.clone()],
            MachineLimits::generous(),
        )?;
        let started = Instant::now();
        let current = Interpreter::new(&graph, input).run();
        elapsed.push(started.elapsed().as_nanos());
        if !current.complete() {
            return Err("measurement execution did not complete".into());
        }
        observation = Some(current);
    }
    elapsed.sort_unstable();
    let observation = observation.expect("at least one measurement iteration");
    let audit = observation.audit();

    let panic_owner = subject('e');
    let mut panic_builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let message = panic_builder.add_node(
        panic_owner.clone(),
        SemanticOp::Literal(RuntimeValue::Text("measure".into())),
    )?;
    let panic =
        panic_builder.add_node(panic_owner.clone(), SemanticOp::PanicExplicit { message })?;
    let panic_entry =
        panic_builder.add_definition(ExecutableDefinition::new(panic_owner, [], panic))?;
    let panic_graph = panic_builder.finish(panic_entry)?;
    let panic_observation = Interpreter::new(
        &panic_graph,
        MachineInput::new([], [], [], MachineLimits::generous())?,
    )
    .run();
    let report_limited = Interpreter::new(
        &panic_graph,
        MachineInput::new([], [], [], MachineLimits::generous().with_report_frames(0))?,
    )
    .run();
    let report_frame_limit_covered = matches!(panic_observation.outcome(), Some(Outcome::Panic(_)))
        && report_limited.limit() == Some(EvaluationLimit::ReportFrames);
    println!(
        "{{\"schema\":\"anvl-runtime-measurement/1\",\"timing_scope\":\"direct_interpreter_only\",\"target_pointer_width\":{},\"iterations\":{},\"median_elapsed_ns\":{},\"minimum_elapsed_ns\":{},\"maximum_elapsed_ns\":{},\"definitions\":{},\"nodes\":{},\"transitions\":{},\"maximum_call_frames\":{},\"maximum_continuations\":{},\"maximum_locals\":{},\"heap_objects\":{},\"value_bytes\":{},\"value_elements\":{},\"allocator_requests\":{},\"host_requests\":{},\"trace_events\":{},\"panic_report_frames\":1,\"report_frame_limit_covered\":{}}}",
        graph.target_pointer_width().bits(),
        iterations,
        elapsed[elapsed.len() / 2],
        elapsed[0],
        elapsed[elapsed.len() - 1],
        graph.definitions().len(),
        graph.nodes().len(),
        audit.transitions(),
        audit.maximum_call_frames(),
        audit.maximum_continuations(),
        audit.maximum_locals(),
        audit.heap_objects(),
        audit.value_bytes(),
        audit.value_elements(),
        observation.allocation_events().len(),
        observation.host_events().len(),
        observation.host_events().len(),
        report_frame_limit_covered,
    );
    Ok(())
}
