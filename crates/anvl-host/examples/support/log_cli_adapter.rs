//! Private source/transport composition. Callers own containment and admission.
#![forbid(unsafe_code)]

use anvl_elaborate::{
    CompilationLimits, SourceExecutionError, SourceLiveOutput,
    execute_log_stream_source_with_cost_policy, execute_log_stream_source_with_shared,
    execute_log_stream_source_with_shared_buffers,
};
use anvl_host::log_stream::{
    CHUNK_BYTES, FlushResult, IoFailure, ReadResult, Transport, WriteResult,
};
use anvl_resolve::LogStreamOperation;
use anvl_runtime::{
    HostRequest, HostResponse, IntegerWidth, InvalidInput, MachineLimits, ReferenceCostPolicy,
    RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, CheckedNominalContext};
use anvl_type::{CanonicalType, CheckedDeclarationPayload, CheckedDeclarationShape};
use std::io::{Read, Write};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdapterFailure {
    OutputByteLimit,
    ProtocolViolation,
}

#[derive(Debug)]
pub struct AdapterEvidence {
    pub source: Result<SourceLiveOutput, SourceExecutionError>,
    pub stdout_bytes: u64,
    pub stderr_bytes: u64,
    pub stdout_flushed: bool,
    pub failure: Option<AdapterFailure>,
}

#[allow(clippy::too_many_arguments, dead_code)] // Also included by opt-in qualification workers.
pub fn execute_source<R: Read, O: Write, E: Write>(
    source: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    input: R,
    stdout: O,
    stderr: E,
    output_byte_ceiling: u64,
    compilation_limits: CompilationLimits,
    machine_limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
) -> AdapterEvidence {
    execute_source_with_cost_policy(
        source,
        target,
        arguments,
        input,
        stdout,
        stderr,
        output_byte_ceiling,
        compilation_limits,
        machine_limits,
        admission,
        output_budget,
        ReferenceCostPolicy::Legacy,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn execute_source_with_cost_policy<R: Read, O: Write, E: Write>(
    source: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    input: R,
    stdout: O,
    stderr: E,
    output_byte_ceiling: u64,
    compilation_limits: CompilationLimits,
    machine_limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
    cost_policy: ReferenceCostPolicy,
) -> AdapterEvidence {
    execute_controller(
        false,
        source,
        target,
        arguments,
        input,
        stdout,
        stderr,
        output_byte_ceiling,
        compilation_limits,
        machine_limits,
        admission,
        output_budget,
        cost_policy,
    )
}

// The shared route admits only the compiler's embedded shared module.
#[allow(clippy::too_many_arguments)]
pub fn execute_controller<R: Read, O: Write, E: Write>(
    with_shared: bool,
    source: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    input: R,
    stdout: O,
    stderr: E,
    output_byte_ceiling: u64,
    compilation_limits: CompilationLimits,
    machine_limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
    cost_policy: ReferenceCostPolicy,
) -> AdapterEvidence {
    execute_controller_with_mode(
        if with_shared {
            Controller::Shared
        } else {
            Controller::Original
        },
        source,
        target,
        arguments,
        input,
        stdout,
        stderr,
        output_byte_ceiling,
        compilation_limits,
        machine_limits,
        admission,
        output_budget,
        cost_policy,
    )
}

#[derive(Clone, Copy)]
pub enum Controller {
    Original,
    Shared,
    #[allow(dead_code)] // Opt-in only. The worker still uses the original route.
    SharedBuffers,
}

#[allow(clippy::too_many_arguments)]
pub fn execute_controller_with_mode<R: Read, O: Write, E: Write>(
    mode: Controller,
    source: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    input: R,
    stdout: O,
    stderr: E,
    output_byte_ceiling: u64,
    compilation_limits: CompilationLimits,
    machine_limits: MachineLimits,
    admission: &mut AdmissionBudget,
    output_budget: &mut AdmissionBudget,
    cost_policy: ReferenceCostPolicy,
) -> AdapterEvidence {
    let mut transport = Transport::new(input, stdout, stderr);
    let (mut stdout_bytes, mut stderr_bytes) = (0_u64, 0_u64);
    let mut stdout_flushed = false;
    let mut failure = None;
    let execute = match mode {
        Controller::Original => execute_log_stream_source_with_cost_policy,
        Controller::Shared => execute_log_stream_source_with_shared,
        Controller::SharedBuffers => execute_log_stream_source_with_shared_buffers,
    };
    let source = execute(
        source,
        target,
        arguments,
        "log-stream-0.1",
        &mut |request: &HostRequest, context: &CheckedNominalContext| {
            // Source execution already authenticates and validates every request.
            // Defensive conversion failures below must still fail closed.
            let result = (|| match (request.operation(), request.arguments()) {
                (
                    "read_chunk",
                    [
                        RuntimeValue::Unsigned {
                            width: IntegerWidth::W32,
                            value: max,
                        },
                    ],
                ) => {
                    let max = u32::try_from(*max).map_err(|_| mismatch())?;
                    match transport.read_chunk(max).map_err(|_| mismatch())? {
                        ReadResult::Data { used, bytes } => response(
                            context,
                            LogStreamOperation::ReadChunk,
                            0,
                            Some(RuntimeValue::Tuple(
                                vec![
                                    word(used),
                                    RuntimeValue::Array(bytes.into_iter().map(byte).collect()),
                                ]
                                .into(),
                            )),
                        ),
                        ReadResult::End => {
                            response(context, LogStreamOperation::ReadChunk, 1, None)
                        }
                        ReadResult::Failed(kind) => {
                            failed(context, LogStreamOperation::ReadChunk, kind)
                        }
                    }
                }
                (
                    "write_chunk",
                    [
                        RuntimeValue::Unsigned {
                            width: IntegerWidth::W8,
                            value: channel,
                        },
                        RuntimeValue::Array(values),
                        RuntimeValue::Unsigned {
                            width: IntegerWidth::W32,
                            value: used,
                        },
                    ],
                ) => {
                    let channel = u8::try_from(*channel).map_err(|_| mismatch())?;
                    let used = u32::try_from(*used).map_err(|_| mismatch())?;
                    if values.len() != CHUNK_BYTES {
                        return Err(mismatch());
                    }
                    // Private containment-budget evidence, not an ANVL I/O error.
                    // Accepted totals never exceed the explicit shared ceiling.
                    let remaining = output_byte_ceiling - stdout_bytes - stderr_bytes;
                    if remaining == 0 {
                        failure = Some(AdapterFailure::OutputByteLimit);
                        return Err(mismatch());
                    }
                    let offered = u64::from(used).min(remaining) as u32;
                    // Admission checked all 4096 bytes. Only the offered prefix reaches Write.
                    let prefix = values.get(..offered as usize).ok_or_else(mismatch)?;
                    let mut bytes = [0; CHUNK_BYTES];
                    for (slot, value) in bytes.iter_mut().zip(prefix) {
                        let RuntimeValue::Unsigned {
                            width: IntegerWidth::W8,
                            value,
                        } = value
                        else {
                            return Err(mismatch());
                        };
                        *slot = u8::try_from(*value).map_err(|_| mismatch())?;
                    }
                    match transport
                        .write_chunk(channel, &bytes, offered)
                        .map_err(|_| mismatch())?
                    {
                        WriteResult::Accepted(accepted) => {
                            if channel == 1 {
                                stdout_bytes += u64::from(accepted);
                                stdout_flushed = false;
                            } else {
                                stderr_bytes += u64::from(accepted);
                            }
                            // A discarded partial response must not hide a cap stop.
                            // The prefix is committed but no response/return is forged.
                            if offered < used && u64::from(accepted) == remaining {
                                failure = Some(AdapterFailure::OutputByteLimit);
                                return Err(mismatch());
                            }
                            response(
                                context,
                                LogStreamOperation::WriteChunk,
                                0,
                                Some(word(accepted)),
                            )
                        }
                        WriteResult::Failed(kind) => {
                            failed(context, LogStreamOperation::WriteChunk, kind)
                        }
                    }
                }
                (
                    "flush",
                    [
                        RuntimeValue::Unsigned {
                            width: IntegerWidth::W8,
                            value: channel,
                        },
                    ],
                ) => {
                    let channel = u8::try_from(*channel).map_err(|_| mismatch())?;
                    let flushed = transport.flush(channel).map_err(|_| mismatch())?;
                    if channel == 1 {
                        stdout_flushed = flushed == FlushResult::Done;
                    }
                    match flushed {
                        FlushResult::Done => response(context, LogStreamOperation::Flush, 0, None),
                        FlushResult::Failed(kind) => {
                            failed(context, LogStreamOperation::Flush, kind)
                        }
                    }
                }
                _ => Err(mismatch()),
            })();
            if result.is_err() && failure.is_none() {
                failure = Some(AdapterFailure::ProtocolViolation);
            }
            result
        },
        compilation_limits,
        machine_limits,
        admission,
        output_budget,
        cost_policy,
    );
    AdapterEvidence {
        source,
        stdout_bytes,
        stderr_bytes,
        stdout_flushed,
        failure,
    }
}

fn mismatch() -> InvalidInput {
    InvalidInput::HostRequestMismatch
}

fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: u128::from(value),
    }
}
fn word(value: u32) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W32,
        value: u128::from(value),
    }
}

fn response(
    context: &CheckedNominalContext,
    operation: LogStreamOperation,
    ordinal: u32,
    payload: Option<RuntimeValue>,
) -> Result<HostResponse, InvalidInput> {
    let Some((_, CanonicalType::Function { result, .. })) = context.log_stream_function(operation)
    else {
        return Err(mismatch());
    };
    let CanonicalType::Nominal { symbol, .. } = result.as_ref() else {
        return Err(mismatch());
    };
    let declaration = context.declaration(symbol).ok_or_else(mismatch)?;
    Ok(HostResponse::Value(RuntimeValue::Variant {
        definition: declaration.subject().clone(),
        variant_ordinal: ordinal,
        payload: payload.map(Box::new),
    }))
}

fn failed(
    context: &CheckedNominalContext,
    operation: LogStreamOperation,
    failure: IoFailure,
) -> Result<HostResponse, InvalidInput> {
    let ordinal = if operation == LogStreamOperation::ReadChunk {
        2
    } else {
        1
    };
    let Some((_, CanonicalType::Function { result, .. })) = context.log_stream_function(operation)
    else {
        return Err(mismatch());
    };
    let CanonicalType::Nominal { symbol, .. } = result.as_ref() else {
        return Err(mismatch());
    };
    let declaration = context.declaration(symbol).ok_or_else(mismatch)?;
    let CheckedDeclarationShape::Enum(variants) = declaration.shape() else {
        return Err(mismatch());
    };
    let Some((_, CheckedDeclarationPayload::Tuple(fields))) = variants.get(ordinal as usize) else {
        return Err(mismatch());
    };
    let [CanonicalType::Nominal { symbol, .. }] = fields.as_ref() else {
        return Err(mismatch());
    };
    let kind = match failure {
        IoFailure::Interrupted => 0,
        IoFailure::Unavailable => 1,
        IoFailure::Failed => 2,
    };
    response(
        context,
        operation,
        ordinal,
        Some(RuntimeValue::Variant {
            definition: context
                .declaration(symbol)
                .ok_or_else(mismatch)?
                .subject()
                .clone(),
            variant_ordinal: kind,
            payload: None,
        }),
    )
}
