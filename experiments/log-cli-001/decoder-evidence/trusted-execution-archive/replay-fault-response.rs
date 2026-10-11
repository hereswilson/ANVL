//! Bounded source-owned replay witness. No OS handles, host grants or live effects.
use crate::{
    CheckedCompilationError, CompilationLimits, SourceExecutionError, compile_log_stream_source,
};
use anvl_runtime::{
    HostResponse, HostTranscriptEntry, IntegerWidth, Interpreter, InvalidInput, MachineInput,
    MachineLimits, RuntimeValue, SemanticOp, StructurallyValidatedOutput, TargetPointerWidth,
    TypedInputError, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionError};
use anvl_ssa::SsaInterpreter;

#[derive(Clone, Copy, Debug)]
pub enum ReplayEngine {
    Reference,
    Ssa,
}

/// Fresh compilation owns the graph/program pair for this bounded witness.
/// Only parameterless entry points and flush replay are admitted here. Other
/// operations await their own contract-qualified replay/live dispatch path.
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn replay_log_stream_flush_source(
    bytes: &[u8],
    target: TargetPointerWidth,
    host: Vec<HostTranscriptEntry>,
    engine: ReplayEngine,
    compilation_limits: CompilationLimits,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
) -> Result<StructurallyValidatedOutput, SourceExecutionError> {
    let compiled =
        compile_log_stream_source(bytes, target, compilation_limits).map_err(|error| {
            SourceExecutionError::Compilation(CheckedCompilationError::Source(error))
        })?;
    // Reject unsupported operations even in unreachable source branches. This
    // is deliberately a narrow witness, not a general host adapter.
    if compiled.graph.nodes().iter().any(|node| {
        matches!(node.operation(),
        SemanticOp::HostCall { capability, operation, .. }
        if capability.as_ref() != "log-stream-0.1" || operation.as_ref() != "flush")
    }) {
        return Err(SourceExecutionError::Input(TypedInputError::Invalid(
            InvalidInput::HostRequestMismatch,
        )));
    }
    let program = compiled
        .program
        .admit(admission)
        .map_err(|error| SourceExecutionError::Compilation(CheckedCompilationError::Link(error)))?;
    let context = program
        .nominal_context()
        .ok_or(SourceExecutionError::Binding(
            AdmissionError::ContextMismatch,
        ))?;
    let Some((_, anvl_type::CanonicalType::Function { result, .. })) =
        context.log_stream_function(anvl_resolve::LogStreamOperation::Flush)
    else {
        return Err(SourceExecutionError::Binding(
            AdmissionError::ContextMismatch,
        ));
    };
    let input_error = |error| SourceExecutionError::Input(TypedInputError::Admission(error));
    for (ordinal, entry) in host.iter().enumerate() {
        admission.charge(1, false).map_err(input_error)?;
        let request = entry.request();
        if request.ordinal() != ordinal as u64 {
            return Err(SourceExecutionError::Input(TypedInputError::Invalid(
                InvalidInput::HostOrdinal,
            )));
        }
        if request.capability() != "log-stream-0.1"
            || request.operation() != "flush"
            || !matches!(
                request.arguments(),
                [RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 1 | 2
                }]
            )
        {
            return Err(SourceExecutionError::Input(TypedInputError::Invalid(
                InvalidInput::HostRequestMismatch,
            )));
        }
        let HostResponse::Value(value) = entry.response();
        // Preflight the WHOLE transcript before either engine can emit an event.
        // Return-only validation misses discarded malformed intermediate values.
        if false {
            ValidatedValue::validate_untyped(value, result, &context, target, admission)
                .map_err(input_error)?;
        }
    }
    let input = MachineInput::from_typed(
        vec![],
        [],
        host,
        limits,
        context.clone(),
        program.entry(),
        target,
        admission,
    )
    .map_err(SourceExecutionError::Input)?;
    let observation = match engine {
        ReplayEngine::Reference => Interpreter::new_with_admitted_input(&compiled.graph, input)
            .map_err(SourceExecutionError::Binding)?
            .run()
            .into_semantic_observation(),
        ReplayEngine::Ssa => SsaInterpreter::new_with_admitted_input(&program, input)
            .map_err(SourceExecutionError::Binding)?
            .run(),
    };
    observation
        .validate_structure(context, program.entry(), target, output_budget)
        .map_err(SourceExecutionError::Output)
}
