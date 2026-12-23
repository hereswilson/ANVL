//! Source-owned replay and experimental live admission. No OS containment here.
use crate::{
    CheckedCompilationError, CompilationLimits, SourceExecutionError, compile_log_stream_source,
};
use anvl_resolve::LogStreamOperation;
use anvl_runtime::{
    HostRequest, HostResponse, HostTranscriptEntry, IntegerWidth, Interpreter, InvalidInput,
    MachineInput, MachineLimits, ReferenceCostPolicy, RuntimeValue, SemanticOp,
    StructurallyValidatedOutput, TargetPointerWidth, TypedInputError, ValidatedValue,
};
use anvl_semantic::{
    AdmissionBudget, AdmissionError, AdmissionLimit, CheckedNominalContext, DigestDescriptor,
};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;
use std::sync::Arc;

enum StreamSources {
    Original,
    WithShared,
    WithSharedBuffers,
}

impl StreamSources {
    #[allow(clippy::result_large_err)]
    fn compile(
        self,
        bytes: &[u8],
        target: TargetPointerWidth,
        limits: CompilationLimits,
    ) -> Result<crate::Compilation, SourceExecutionError> {
        match self {
            Self::Original => compile_log_stream_source(bytes, target, limits),
            Self::WithShared | Self::WithSharedBuffers => {
                crate::compile_log_stream_source_with_shared(bytes, target, limits)
            }
        }
        .map_err(|error| SourceExecutionError::Compilation(CheckedCompilationError::Source(error)))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LiveBoundaryPhase {
    Request,
    Host,
    Response,
}

#[derive(Debug)]
pub struct LiveBoundaryFailure {
    pub ordinal: u64,
    pub phase: LiveBoundaryPhase,
    pub reason: SourceExecutionError,
}

/// Only fresh source execution mints this envelope. Failure after a callback is
/// not pre-execution rejection and does not authorize rollback or automatic retry.
#[derive(Debug)]
pub struct SourceLiveOutput {
    output: anvl_runtime::LiveValidatedOutput,
    dispatched_calls: u64,
    boundary_failure: Option<LiveBoundaryFailure>,
}
impl SourceLiveOutput {
    pub fn output(&self) -> &anvl_runtime::LiveValidatedOutput {
        &self.output
    }
    pub fn dispatched_calls(&self) -> u64 {
        self.dispatched_calls
    }
    pub fn boundary_failure(&self) -> Option<&LiveBoundaryFailure> {
        self.boundary_failure.as_ref()
    }
}

/// Experimental in-memory-capable source boundary. The callback's trusted owner
/// supplies the exact grant; this function does not establish OS containment.
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn execute_log_stream_source(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    grant: &str,
    host: &mut impl FnMut(&HostRequest, &CheckedNominalContext) -> Result<HostResponse, InvalidInput>,
    compilation_limits: CompilationLimits,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
) -> Result<SourceLiveOutput, SourceExecutionError> {
    execute_log_stream_source_with_cost_policy(
        bytes,
        target,
        arguments,
        grant,
        host,
        compilation_limits,
        limits,
        admission,
        output_budget,
        ReferenceCostPolicy::Legacy,
    )
}

/// Explicit reference-only qualification policy; identical source/grant/typed
/// admission and callback validation. Not a stable profile or an SSA selector.
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn execute_log_stream_source_with_cost_policy(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    grant: &str,
    host: &mut impl FnMut(&HostRequest, &CheckedNominalContext) -> Result<HostResponse, InvalidInput>,
    compilation_limits: CompilationLimits,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
    cost_policy: ReferenceCostPolicy,
) -> Result<SourceLiveOutput, SourceExecutionError> {
    execute_source(
        bytes,
        target,
        arguments,
        grant,
        host,
        compilation_limits,
        limits,
        admission,
        output_budget,
        cost_policy,
        StreamSources::Original,
    )
}

/// Same grant and admission contract, with the fixed shared source.
#[doc(hidden)]
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn execute_log_stream_source_with_shared(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    grant: &str,
    host: &mut impl FnMut(&HostRequest, &CheckedNominalContext) -> Result<HostResponse, InvalidInput>,
    compilation_limits: CompilationLimits,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
    cost_policy: ReferenceCostPolicy,
) -> Result<SourceLiveOutput, SourceExecutionError> {
    execute_source(
        bytes,
        target,
        arguments,
        grant,
        host,
        compilation_limits,
        limits,
        admission,
        output_budget,
        cost_policy,
        StreamSources::WithShared,
    )
}

/// Shared live controller only. Charge each checked stream byte once, including padding.
#[doc(hidden)]
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn execute_log_stream_source_with_shared_buffers(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    grant: &str,
    host: &mut impl FnMut(&HostRequest, &CheckedNominalContext) -> Result<HostResponse, InvalidInput>,
    compilation_limits: CompilationLimits,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
    cost_policy: ReferenceCostPolicy,
) -> Result<SourceLiveOutput, SourceExecutionError> {
    execute_source(
        bytes,
        target,
        arguments,
        grant,
        host,
        compilation_limits,
        limits,
        admission,
        output_budget,
        cost_policy,
        StreamSources::WithSharedBuffers,
    )
}

#[allow(clippy::too_many_arguments, clippy::result_large_err)]
fn execute_source(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    grant: &str,
    host: &mut impl FnMut(&HostRequest, &CheckedNominalContext) -> Result<HostResponse, InvalidInput>,
    compilation_limits: CompilationLimits,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
    cost_policy: ReferenceCostPolicy,
    sources: StreamSources,
) -> Result<SourceLiveOutput, SourceExecutionError> {
    if grant != "log-stream-0.1" {
        return Err(request_mismatch());
    }
    let fixed_buffers = matches!(sources, StreamSources::WithSharedBuffers);
    let compiled = sources.compile(bytes, target, compilation_limits)?;
    validate_operations(&compiled, false)?;
    let program = compiled
        .program
        .admit(admission)
        .map_err(|error| SourceExecutionError::Compilation(CheckedCompilationError::Link(error)))?;
    let context = program
        .nominal_context()
        .ok_or(SourceExecutionError::Binding(
            AdmissionError::ContextMismatch,
        ))?;
    let values = admit_arguments(arguments, &context, program.entry(), target, admission)?;
    let input = MachineInput::from_typed(
        values,
        [],
        [],
        limits,
        context.clone(),
        program.entry(),
        target,
        admission,
    )
    .map_err(SourceExecutionError::Input)?;
    let interpreter = Interpreter::new_with_admitted_input(&compiled.graph, input)
        .map_err(SourceExecutionError::Binding)?
        .with_cost_policy(cost_policy);
    let mut dispatched_calls = 0_u64;
    let mut boundary_failure = None;
    let observation = interpreter.run_with_host(&mut |request| {
        let mut phase = LiveBoundaryPhase::Request;
        let attempt = (|| {
            admission.charge(1, false).map_err(input_error)?;
            if request.ordinal() != dispatched_calls {
                return Err(SourceExecutionError::Input(TypedInputError::Invalid(
                    InvalidInput::HostOrdinal,
                )));
            }
            let (operation, result_type, extent) =
                validate_request(request, &context, target, admission, false, fixed_buffers)?;
            // Count actual dispatch only after admission and before invoking host code.
            dispatched_calls = dispatched_calls.checked_add(1).ok_or_else(|| {
                input_error(AdmissionError::Limit(AdmissionLimit::CounterOverflow))
            })?;
            phase = LiveBoundaryPhase::Host;
            let response = host(request, &context)
                .map_err(|error| SourceExecutionError::Input(TypedInputError::Invalid(error)))?;
            phase = LiveBoundaryPhase::Response;
            let HostResponse::Value(value) = &response;
            let buffer_end = if fixed_buffers && operation == LogStreamOperation::ReadChunk {
                let (subject, _) = context
                    .log_stream_function(operation)
                    .ok_or_else(request_mismatch)?;
                ValidatedValue::validate_stream_buffer(value, subject, &context, target, admission)
                    .map_err(input_error)?
            } else {
                ValidatedValue::validate_untyped(value, result_type, &context, target, admission)
                    .map_err(input_error)?;
                None
            };
            validate_response_extent(operation, value, extent, admission, buffer_end)?;
            Ok(response)
        })();
        attempt.map_err(|reason| {
            let invalid = match &reason {
                SourceExecutionError::Input(TypedInputError::Invalid(invalid)) => invalid.clone(),
                _ => InvalidInput::HostRequestMismatch,
            };
            boundary_failure = Some(LiveBoundaryFailure {
                ordinal: request.ordinal(),
                phase,
                reason,
            });
            invalid
        })
    });
    Ok(SourceLiveOutput {
        output: observation.validate_structure(context, program.entry(), target, output_budget),
        dispatched_calls,
        boundary_failure,
    })
}

#[derive(Clone, Copy, Debug)]
pub enum ReplayEngine {
    Reference,
    Ssa,
}

/// Contract-qualified read/write/flush replay; not a live host grant.
/// All supplied requests/responses and entry arguments are admitted before execution.
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn replay_log_stream_source(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    host: Vec<HostTranscriptEntry>,
    engine: ReplayEngine,
    compilation_limits: CompilationLimits,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
) -> Result<StructurallyValidatedOutput, SourceExecutionError> {
    replay_source(
        bytes,
        target,
        arguments,
        host,
        engine,
        compilation_limits,
        limits,
        admission,
        output_budget,
        false,
        StreamSources::Original,
    )
}

/// Sealed preparation for execution-only tests of the shared LOG controller.
/// Every replay still admits its own program, inputs, transcript and output.
#[doc(hidden)]
pub struct PreparedLogStreamReplay {
    target: TargetPointerWidth,
    compiled: crate::Compilation,
}

impl PreparedLogStreamReplay {
    #[allow(clippy::result_large_err)]
    pub fn compile(
        bytes: &[u8],
        target: TargetPointerWidth,
        limits: CompilationLimits,
    ) -> Result<Self, SourceExecutionError> {
        let compiled = StreamSources::WithShared.compile(bytes, target, limits)?;
        Ok(Self { target, compiled })
    }

    /// Allows construction of the matching transcript without substituting the program.
    pub fn compilation(&self) -> &crate::Compilation {
        &self.compiled
    }

    #[allow(clippy::too_many_arguments, clippy::result_large_err)]
    pub fn replay(
        &self,
        arguments: Vec<RuntimeValue>,
        host: Vec<HostTranscriptEntry>,
        engine: ReplayEngine,
        limits: MachineLimits,
        admission: &mut AdmissionBudget,
        output_budget: &mut AdmissionBudget,
    ) -> Result<StructurallyValidatedOutput, SourceExecutionError> {
        validate_operations(&self.compiled, false)?;
        replay_compiled(
            &self.compiled.graph,
            self.compiled.program.clone(),
            self.target,
            arguments,
            host,
            engine,
            limits,
            admission,
            output_budget,
            false,
        )
    }
}

/// Same transcript validation, with the fixed shared source.
#[doc(hidden)]
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn replay_log_stream_source_with_shared(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    host: Vec<HostTranscriptEntry>,
    engine: ReplayEngine,
    compilation_limits: CompilationLimits,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
) -> Result<StructurallyValidatedOutput, SourceExecutionError> {
    replay_source(
        bytes,
        target,
        arguments,
        host,
        engine,
        compilation_limits,
        limits,
        admission,
        output_budget,
        false,
        StreamSources::WithShared,
    )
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
    replay_source(
        bytes,
        target,
        vec![],
        host,
        engine,
        compilation_limits,
        limits,
        admission,
        output_budget,
        true,
        StreamSources::Original,
    )
}

#[allow(clippy::too_many_arguments, clippy::result_large_err)]
fn replay_source(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    host: Vec<HostTranscriptEntry>,
    engine: ReplayEngine,
    compilation_limits: CompilationLimits,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
    flush_only: bool,
    sources: StreamSources,
) -> Result<StructurallyValidatedOutput, SourceExecutionError> {
    let compiled = sources.compile(bytes, target, compilation_limits)?;
    validate_operations(&compiled, flush_only)?;
    replay_compiled(
        &compiled.graph,
        compiled.program,
        target,
        arguments,
        host,
        engine,
        limits,
        admission,
        output_budget,
        flush_only,
    )
}

#[allow(clippy::too_many_arguments, clippy::result_large_err)]
fn replay_compiled(
    graph: &anvl_runtime::ExecutableGraph,
    program: anvl_ssa::VerifiedProgram,
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    host: Vec<HostTranscriptEntry>,
    engine: ReplayEngine,
    limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
    flush_only: bool,
) -> Result<StructurallyValidatedOutput, SourceExecutionError> {
    let program = program
        .admit(admission)
        .map_err(|error| SourceExecutionError::Compilation(CheckedCompilationError::Link(error)))?;
    let context = program
        .nominal_context()
        .ok_or(SourceExecutionError::Binding(
            AdmissionError::ContextMismatch,
        ))?;
    let values = admit_arguments(arguments, &context, program.entry(), target, admission)?;
    for (ordinal, entry) in host.iter().enumerate() {
        admission.charge(1, false).map_err(input_error)?;
        let request = entry.request();
        if request.ordinal() != ordinal as u64 {
            return Err(SourceExecutionError::Input(TypedInputError::Invalid(
                InvalidInput::HostOrdinal,
            )));
        }
        let (operation, result, extent) =
            validate_request(request, &context, target, admission, flush_only, false)?;
        let HostResponse::Value(value) = entry.response();
        // Preflight the WHOLE transcript before either engine can emit an event.
        // Return-only validation misses discarded malformed intermediate values.
        ValidatedValue::validate_untyped(value, result, &context, target, admission)
            .map_err(input_error)?;
        validate_response_extent(operation, value, extent, admission, None)?;
    }
    let input = MachineInput::from_typed(
        values,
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
        ReplayEngine::Reference => Interpreter::new_with_admitted_input(graph, input)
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

fn input_error(error: AdmissionError) -> SourceExecutionError {
    SourceExecutionError::Input(TypedInputError::Admission(error))
}

#[allow(clippy::result_large_err)]
fn validate_operations(
    compiled: &crate::Compilation,
    flush_only: bool,
) -> Result<(), SourceExecutionError> {
    // Preserve the historical flush-only witness even in unreachable source.
    if compiled.graph.nodes().iter().any(|node| {
        matches!(node.operation(), SemanticOp::HostCall { capability, operation, .. }
            if capability.as_ref() != "log-stream-0.1"
                || operation_identity(operation).is_none()
                || (flush_only && operation.as_ref() != "flush"))
    }) {
        return Err(request_mismatch());
    }
    Ok(())
}

#[allow(clippy::result_large_err)]
fn admit_arguments(
    arguments: Vec<RuntimeValue>,
    context: &Arc<CheckedNominalContext>,
    subject: &DigestDescriptor,
    target: TargetPointerWidth,
    admission: &mut AdmissionBudget,
) -> Result<Vec<ValidatedValue>, SourceExecutionError> {
    let Some(CanonicalType::Function { parameters, .. }) = context.function_type(subject) else {
        return Err(SourceExecutionError::Binding(
            AdmissionError::ContextMismatch,
        ));
    };
    if arguments.len() != parameters.len() {
        return Err(input_error(AdmissionError::TypeMismatch));
    }
    let mut values = Vec::new();
    for (value, parameter) in arguments.into_iter().zip(parameters) {
        context
            .validate_closed_type(&parameter.ty, u16::from(target.bits()), admission)
            .map_err(input_error)?;
        let value = ValidatedValue::from_untyped(
            value,
            parameter.ty.clone(),
            context.clone(),
            target,
            admission,
        )
        .map_err(input_error)?;
        admission.charge(1, false).map_err(input_error)?;
        values.push(value);
    }
    Ok(values)
}

#[allow(clippy::result_large_err)]
fn validate_request<'a>(
    request: &HostRequest,
    context: &'a CheckedNominalContext,
    target: TargetPointerWidth,
    admission: &mut AdmissionBudget,
    flush_only: bool,
    fixed_buffers: bool,
) -> Result<(LogStreamOperation, &'a CanonicalType, u128), SourceExecutionError> {
    let operation = operation_identity(request.operation()).ok_or_else(request_mismatch)?;
    if request.capability() != "log-stream-0.1"
        || (flush_only && operation != LogStreamOperation::Flush)
    {
        return Err(request_mismatch());
    }
    let Some((
        subject,
        CanonicalType::Function {
            parameters, result, ..
        },
    )) = context.log_stream_function(operation)
    else {
        return Err(SourceExecutionError::Binding(
            AdmissionError::ContextMismatch,
        ));
    };
    let extent = request_extent(operation, request.arguments()).ok_or_else(request_mismatch)?;
    if request.arguments().len() != parameters.len() {
        return Err(request_mismatch());
    }
    for (index, (argument, parameter)) in request.arguments().iter().zip(parameters).enumerate() {
        if fixed_buffers && operation == LogStreamOperation::WriteChunk && index == 1 {
            // The unused write tail is checked as bytes but need not be zero.
            ValidatedValue::validate_stream_buffer(argument, subject, context, target, admission)
                .map_err(input_error)?;
        } else {
            ValidatedValue::validate_untyped(argument, &parameter.ty, context, target, admission)
                .map_err(input_error)?;
        }
    }
    Ok((operation, result, extent))
}

fn operation_identity(name: &str) -> Option<LogStreamOperation> {
    match name {
        "read_chunk" => Some(LogStreamOperation::ReadChunk),
        "write_chunk" => Some(LogStreamOperation::WriteChunk),
        "flush" => Some(LogStreamOperation::Flush),
        _ => None,
    }
}

fn request_mismatch() -> SourceExecutionError {
    SourceExecutionError::Input(TypedInputError::Invalid(InvalidInput::HostRequestMismatch))
}

fn request_extent(operation: LogStreamOperation, arguments: &[RuntimeValue]) -> Option<u128> {
    match (operation, arguments) {
        (
            LogStreamOperation::ReadChunk,
            [
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value,
                },
            ],
        ) if (1..=4096).contains(value) => Some(*value),
        (
            LogStreamOperation::WriteChunk,
            [
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 1 | 2,
                },
                RuntimeValue::Array(_),
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value,
                },
            ],
        ) if (1..=4096).contains(value) => Some(*value),
        (
            LogStreamOperation::Flush,
            [
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 1 | 2,
                },
            ],
        ) => Some(0),
        _ => None,
    }
}

// Type/nominal validation has already succeeded; these dependent constraints
// are not expressible by the published ordinary record/variant types alone.
#[allow(clippy::result_large_err)]
fn validate_response_extent(
    operation: LogStreamOperation,
    value: &RuntimeValue,
    extent: u128,
    admission: &mut AdmissionBudget,
    buffer_end: Option<usize>,
) -> Result<(), SourceExecutionError> {
    match (operation, value) {
        (
            LogStreamOperation::ReadChunk,
            RuntimeValue::Variant {
                variant_ordinal: 0,
                payload: Some(payload),
                ..
            },
        ) => {
            let RuntimeValue::Tuple(fields) = payload.as_ref() else {
                return Err(request_mismatch());
            };
            let [
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: used,
                },
                RuntimeValue::Array(bytes),
            ] = fields.as_ref()
            else {
                return Err(request_mismatch());
            };
            if *used == 0 || *used > extent {
                return Err(request_mismatch());
            }
            if let Some(end) = buffer_end {
                return if end as u128 <= *used {
                    Ok(())
                } else {
                    Err(request_mismatch())
                };
            }
            // used <= request max <=4096 and structural validation proved length4096.
            for byte in &bytes[*used as usize..] {
                admission.charge(1, false).map_err(|error| {
                    SourceExecutionError::Input(TypedInputError::Admission(error))
                })?;
                if !matches!(
                    byte,
                    RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: 0
                    }
                ) {
                    return Err(request_mismatch());
                }
            }
        }
        (
            LogStreamOperation::WriteChunk,
            RuntimeValue::Variant {
                variant_ordinal: 0,
                payload: Some(payload),
                ..
            },
        ) => {
            let RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: accepted,
            } = payload.as_ref()
            else {
                return Err(request_mismatch());
            };
            if *accepted == 0 || *accepted > extent {
                return Err(request_mismatch());
            }
        }
        _ => {}
    }
    Ok(())
}
