//! Live boundary tests use in-memory callbacks only. Expected values are literal.
use anvl_elaborate::{
    CompilationLimits, LiveBoundaryPhase, SourceExecutionError, SourceLiveOutput,
    execute_log_stream_source,
};
use anvl_resolve::LogStreamOperation;
use anvl_runtime::{
    HostRequest, HostResponse, IntegerWidth, InvalidInput, LiveOutputState, MachineLimits, Outcome,
    OutputValidationError, RuntimeValue, TargetPointerWidth, TypedInputError, TypedOutcome,
};
use anvl_semantic::{
    AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits, CheckedNominalContext,
};
use anvl_type::{CanonicalType, CheckedDeclarationPayload, CheckedDeclarationShape};

const TWO_FLUSHES: &[u8] =
    b"module main; use log_stream::flush; fn main() -> u8 !{io} { flush(1_u8); flush(2_u8); 7_u8 }";
const GRANT: &str = "log-stream-0.1";

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(200_000, 20_000, 128).unwrap())
}
fn byte(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    }
}
fn word(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W32,
        value,
    }
}
fn padded(prefix: &[u8]) -> RuntimeValue {
    let mut bytes = vec![byte(0); 4096];
    for (slot, value) in bytes.iter_mut().zip(prefix) {
        *slot = byte(u128::from(*value));
    }
    RuntimeValue::Array(bytes.into())
}

fn failed(context: &CheckedNominalContext, op: LogStreamOperation, kind: u32) -> HostResponse {
    let failure_ordinal = if op == LogStreamOperation::ReadChunk {
        2
    } else {
        1
    };
    let (_, CanonicalType::Function { result, .. }) = context.log_stream_function(op).unwrap()
    else {
        panic!("function")
    };
    let CanonicalType::Nominal { symbol, .. } = result.as_ref() else {
        panic!("nominal")
    };
    let CheckedDeclarationShape::Enum(variants) = context.declaration(symbol).unwrap().shape()
    else {
        panic!("enum")
    };
    let CheckedDeclarationPayload::Tuple(fields) = &variants[failure_ordinal as usize].1 else {
        panic!("tuple")
    };
    let CanonicalType::Nominal { symbol, .. } = &fields[0] else {
        panic!("failure type")
    };
    response(
        context,
        op,
        failure_ordinal,
        Some(RuntimeValue::Variant {
            definition: context.declaration(symbol).unwrap().subject().clone(),
            variant_ordinal: kind,
            payload: None,
        }),
    )
}

#[allow(clippy::result_large_err)]
fn execute(
    source: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    host: &mut impl FnMut(&HostRequest, &CheckedNominalContext) -> Result<HostResponse, InvalidInput>,
) -> Result<SourceLiveOutput, SourceExecutionError> {
    execute_log_stream_source(
        source,
        target,
        arguments,
        GRANT,
        host,
        CompilationLimits::default(),
        MachineLimits::generous(),
        &mut budget(),
        &mut budget(),
    )
}

fn assert_return(result: &SourceLiveOutput, expected: RuntimeValue, calls: u64) {
    assert!(result.boundary_failure().is_none(), "{result:?}");
    assert_eq!(result.dispatched_calls(), calls);
    assert_eq!(result.output().summary().host_attempts, calls);
    assert_eq!(result.output().summary().host_responses, calls);
    assert!(!result.output().summary().counter_overflow);
    assert!(result.output().metrics().transitions > 0);
    let LiveOutputState::Complete {
        outcome: TypedOutcome::Return(value),
        inout,
    } = result.output().state()
    else {
        panic!("validated return: {result:?}")
    };
    assert_eq!(value.payload(), &expected);
    assert!(inout.is_empty());
}
fn response(
    context: &CheckedNominalContext,
    operation: LogStreamOperation,
    ordinal: u32,
    payload: Option<RuntimeValue>,
) -> HostResponse {
    let (_, CanonicalType::Function { result, .. }) =
        context.log_stream_function(operation).unwrap()
    else {
        panic!("function")
    };
    let CanonicalType::Nominal { symbol, .. } = result.as_ref() else {
        panic!("nominal")
    };
    // Only current nominal identity comes from the context. Ordinals/payloads and
    // expected results are literal approved-contract values, not implementation output.
    HostResponse::Value(RuntimeValue::Variant {
        definition: context.declaration(symbol).unwrap().subject().clone(),
        variant_ordinal: ordinal,
        payload: payload.map(Box::new),
    })
}

#[test]
fn admitted_source_dispatches_each_current_request_once() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut count = 0;
        let result = execute_log_stream_source(
            TWO_FLUSHES,
            target,
            vec![],
            GRANT,
            &mut |request, context| {
                assert_eq!(request.ordinal(), count);
                count += 1;
                assert_eq!(request.arguments(), &[byte(u128::from(count))]);
                assert_eq!(request.capability(), GRANT);
                assert_eq!(request.operation(), "flush");
                Ok(response(context, LogStreamOperation::Flush, 0, None))
            },
            CompilationLimits::default(),
            MachineLimits::generous(),
            &mut budget(),
            &mut budget(),
        )
        .unwrap();
        assert_eq!(count, 2);
        assert_eq!(result.dispatched_calls(), 2);
        assert!(result.boundary_failure().is_none());
        let LiveOutputState::Complete {
            outcome: TypedOutcome::Return(value),
            inout,
        } = result.output().state()
        else {
            panic!("validated return required: {result:?}")
        };
        assert_eq!(value.payload(), &byte(7));
        assert!(inout.is_empty());
        assert_eq!(result.output().summary().host_attempts, 2);
        assert_eq!(result.output().summary().host_responses, 2);
    }
}

#[test]
fn missing_or_inexact_grant_never_dispatches() {
    for grant in ["", "log-stream", "log-stream-0.1*", "LOG-STREAM-0.1"] {
        let result = execute_log_stream_source(
            TWO_FLUSHES,
            TargetPointerWidth::W64,
            vec![],
            grant,
            &mut |_, _| panic!("grant rejection precedes effects"),
            CompilationLimits::default(),
            MachineLimits::generous(),
            &mut budget(),
            &mut budget(),
        );
        assert!(result.is_err());
    }
}

#[test]
fn discarded_malformed_response_stops_before_a_second_effect() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut count = 0;
        let result = execute_log_stream_source(
            TWO_FLUSHES,
            target,
            vec![],
            GRANT,
            &mut |_, _| {
                count += 1;
                Ok(HostResponse::Value(RuntimeValue::Unit))
            },
            CompilationLimits::default(),
            MachineLimits::generous(),
            &mut budget(),
            &mut budget(),
        )
        .unwrap();
        assert_eq!(count, 1);
        assert_eq!(result.dispatched_calls(), 1);
        let failure = result.boundary_failure().expect("post-dispatch failure");
        assert_eq!(failure.phase, LiveBoundaryPhase::Response);
        assert_eq!(failure.ordinal, 0);
        assert_eq!(result.output().summary().host_attempts, 1);
        assert_eq!(result.output().summary().host_responses, 0);
        assert!(matches!(
            result.output().state(),
            LiveOutputState::Stopped { .. }
        ));
    }
}

#[test]
fn exhausted_output_budget_preserves_effects_and_original_return_without_retry() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut output_budget = AdmissionBudget::new(AdmissionLimits::new(1, 1, 128).unwrap());
        output_budget.charge(1, false).unwrap();
        let mut count = 0;
        let result = execute_log_stream_source(
            TWO_FLUSHES,
            target,
            vec![],
            GRANT,
            &mut |_, context| {
                count += 1;
                Ok(response(context, LogStreamOperation::Flush, 0, None))
            },
            CompilationLimits::default(),
            MachineLimits::generous(),
            &mut budget(),
            &mut output_budget,
        )
        .unwrap();
        assert_eq!(count, 2);
        assert_eq!(result.dispatched_calls(), 2);
        assert!(result.boundary_failure().is_none());
        assert_eq!(result.output().summary().host_responses, 2);
        let LiveOutputState::Rejected {
            complete,
            outcome,
            reason,
            ..
        } = result.output().state()
        else {
            panic!("rejected output required")
        };
        assert!(*complete);
        assert_eq!(outcome, &Some(Outcome::Return(byte(7))));
        assert_eq!(
            reason,
            &OutputValidationError::Admission(AdmissionError::Limit(AdmissionLimit::Nodes))
        );
        assert!(result.output().metrics().transitions > 0);
    }
}

#[test]
fn missing_effect_or_wrong_entry_type_fails_before_execution() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let pure = std::str::from_utf8(TWO_FLUSHES)
            .unwrap()
            .replace("!{io}", "!{}");
        let result = execute(pure.as_bytes(), target, vec![], &mut |_, _| {
            panic!("no effect grant")
        });
        let Err(SourceExecutionError::Compilation(error)) = result else {
            panic!("compile failure")
        };
        assert!(format!("{error:?}").contains("E5001"));
        let source = b"module main; use log_stream::flush; fn main(channel: u8) -> u8 !{io} { flush(channel); 7_u8 }";
        for args in [vec![], vec![word(1)], vec![byte(1), byte(2)]] {
            assert!(matches!(
                execute(source, target, args, &mut |_, _| panic!("bad entry")),
                Err(SourceExecutionError::Input(TypedInputError::Admission(
                    AdmissionError::TypeMismatch
                )))
            ));
        }
    }
}

#[test]
fn invalid_requests_count_an_attempt_but_never_dispatch() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for expression in [
            "flush(0_u8)",
            "flush(3_u8)",
            "read_chunk(0_u32)",
            "read_chunk(4097_u32)",
            "write_chunk(0_u8, [0_u8;4096], 1_u32)",
            "write_chunk(3_u8, [0_u8;4096], 1_u32)",
            "write_chunk(1_u8, [0_u8;4096], 0_u32)",
            "write_chunk(2_u8, [0_u8;4096], 4097_u32)",
        ] {
            let source = format!(
                "module main; use log_stream::flush; use log_stream::read_chunk; use log_stream::write_chunk; fn main() -> u8 !{{io}} {{ {expression}; flush(1_u8); 7_u8 }}"
            );
            let result = execute(source.as_bytes(), target, vec![], &mut |_, _| {
                panic!("invalid request reached host: {expression}")
            })
            .unwrap();
            assert_eq!(result.dispatched_calls(), 0, "{expression}");
            assert_eq!(result.output().summary().host_attempts, 1);
            assert_eq!(result.output().summary().host_responses, 0);
            assert!(result.output().metrics().transitions > 0);
            let failure = result.boundary_failure().unwrap();
            assert_eq!(failure.ordinal, 0);
            assert_eq!(failure.phase, LiveBoundaryPhase::Request);
            assert!(matches!(
                failure.reason,
                SourceExecutionError::Input(TypedInputError::Invalid(
                    InvalidInput::HostRequestMismatch
                ))
            ));
            assert!(matches!(
                result.output().state(),
                LiveOutputState::Stopped {
                    invalid: Some(InvalidInput::HostRequestMismatch),
                    ..
                }
            ));
        }
    }
}

#[test]
fn short_read_end_and_closed_errors_reach_anvl_branches() {
    let source = b"module main; use log_stream::read_chunk; use log_stream::ReadResult; use log_stream::IoFailure; fn main() -> u32 !{io, panic} { match read_chunk(3_u32) { ReadResult::Data(used, bytes) => if bytes[0_usize] == 65_u8 { used } else { 9_u32 }, ReadResult::End => 7_u32, other => match other { ReadResult::Failed(reason) => match reason { IoFailure::Interrupted => 11_u32, IoFailure::Unavailable => 12_u32, _ => 13_u32, }, _ => 99_u32, }, } }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (case, expected) in [(0, 2), (1, 9), (2, 7), (3, 11), (4, 12), (5, 13)] {
            let result = execute(source, target, vec![], &mut |request, context| {
                assert_eq!(request.operation(), "read_chunk");
                assert_eq!(request.arguments(), &[word(3)]);
                Ok(match case {
                    0 => response(
                        context,
                        LogStreamOperation::ReadChunk,
                        0,
                        Some(RuntimeValue::Tuple(vec![word(2), padded(b"AB")].into())),
                    ),
                    1 => response(
                        context,
                        LogStreamOperation::ReadChunk,
                        0,
                        Some(RuntimeValue::Tuple(vec![word(1), padded(b"Z")].into())),
                    ),
                    2 => response(context, LogStreamOperation::ReadChunk, 1, None),
                    _ => failed(context, LogStreamOperation::ReadChunk, case - 3),
                })
            })
            .unwrap();
            assert_return(&result, word(expected), 1);
        }
    }
}

#[test]
fn write_and_flush_closed_errors_are_values_not_host_retries() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (op, result_type, call) in [
            (
                LogStreamOperation::WriteChunk,
                "WriteResult",
                "write_chunk(2_u8, [0_u8;4096], 3_u32)",
            ),
            (LogStreamOperation::Flush, "FlushResult", "flush(2_u8)"),
        ] {
            let source = format!(
                "module main; use log_stream::write_chunk; use log_stream::flush; use log_stream::{result_type}; use log_stream::IoFailure; fn main() -> u8 !{{io}} {{ match {call} {{ {result_type}::Failed(kind) => match kind {{ IoFailure::Interrupted => 11_u8, IoFailure::Unavailable => 12_u8, _ => 13_u8, }}, _ => 7_u8, }} }}"
            );
            for kind in 0..3 {
                let mut calls = 0;
                let result = execute(source.as_bytes(), target, vec![], &mut |_, context| {
                    calls += 1;
                    Ok(failed(context, op, kind))
                })
                .unwrap();
                assert_eq!(calls, 1);
                assert_return(&result, byte(u128::from(11 + kind)), 1);
            }
        }
    }
}

#[test]
fn impossible_read_and_write_responses_stop_before_later_effect() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for op in [
            LogStreamOperation::ReadChunk,
            LogStreamOperation::WriteChunk,
        ] {
            let call = if op == LogStreamOperation::ReadChunk {
                "read_chunk(3_u32)"
            } else {
                "write_chunk(1_u8, [0_u8;4096], 3_u32)"
            };
            let source = format!(
                "module main; use log_stream::read_chunk; use log_stream::write_chunk; use log_stream::flush; fn main() -> u8 !{{io}} {{ {call}; flush(1_u8); 7_u8 }}"
            );
            for case in 0..6 {
                let mut calls = 0;
                let result = execute(source.as_bytes(), target, vec![], &mut |_, context| {
                    calls += 1;
                    assert_eq!(calls, 1, "malformed response allowed another effect");
                    Ok(if case == 4 {
                        response(context, LogStreamOperation::Flush, 0, None)
                    } else if case == 5 {
                        response(context, op, 99, None)
                    } else if op == LogStreamOperation::ReadChunk {
                        let used = [0, 4, 1, 1][case];
                        let bytes = match case {
                            2 => padded(b"AB"),
                            3 => RuntimeValue::Array(vec![byte(65); 3].into()),
                            _ => padded(b"A"),
                        };
                        response(
                            context,
                            op,
                            0,
                            Some(RuntimeValue::Tuple(vec![word(used), bytes].into())),
                        )
                    } else {
                        response(
                            context,
                            op,
                            0,
                            match case {
                                0 => Some(word(0)),
                                1 => Some(word(4)),
                                2 => Some(byte(1)),
                                _ => None,
                            },
                        )
                    })
                })
                .unwrap();
                assert_eq!(calls, 1);
                assert_eq!(result.dispatched_calls(), 1);
                assert_eq!(result.output().summary().host_attempts, 1);
                assert_eq!(result.output().summary().host_responses, 0);
                assert_eq!(
                    result.boundary_failure().unwrap().phase,
                    LiveBoundaryPhase::Response
                );
                assert!(matches!(
                    result.output().state(),
                    LiveOutputState::Stopped { .. }
                ));
            }
        }
    }
}

#[test]
fn accepted_prefix_survives_later_host_or_response_failure() {
    let source = b"module main; use log_stream::flush; fn main() -> u8 !{io} { flush(1_u8); flush(2_u8); flush(1_u8); flush(2_u8); 7_u8 }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for phase in [LiveBoundaryPhase::Host, LiveBoundaryPhase::Response] {
            let mut calls = 0;
            let result = execute(source, target, vec![], &mut |request, context| {
                assert_eq!(request.ordinal(), calls);
                calls += 1;
                match calls {
                    1 | 2 => Ok(response(context, LogStreamOperation::Flush, 0, None)),
                    3 if phase == LiveBoundaryPhase::Host => Err(InvalidInput::MissingHostResponse),
                    3 => Ok(HostResponse::Value(RuntimeValue::Unit)),
                    _ => panic!("no retry"),
                }
            })
            .unwrap();
            assert_eq!(calls, 3);
            assert_eq!(result.dispatched_calls(), 3);
            assert_eq!(result.output().summary().host_attempts, 3);
            assert_eq!(result.output().summary().host_responses, 2);
            let failure = result.boundary_failure().unwrap();
            assert_eq!(failure.phase, phase);
            assert_eq!(failure.ordinal, 2);
            assert!(matches!(
                result.output().state(),
                LiveOutputState::Stopped { .. }
            ));
        }
    }
}

#[test]
fn partial_write_suffix_and_flush_are_controlled_by_anvl() {
    let source = b"module main; use log_stream::write_chunk; use log_stream::flush; use log_stream::WriteResult; fn main() -> u32 !{io, panic} { var bytes = [0_u8;4096]; bytes[0_usize] = 65_u8; bytes[1_usize] = 66_u8; bytes[2_usize] = 67_u8; match write_chunk(1_u8, bytes, 3_u32) { WriteResult::Accepted(n) => if n == 1_u32 { bytes[0_usize] = bytes[1_usize]; bytes[1_usize] = bytes[2_usize]; match write_chunk(1_u8, bytes, 2_u32) { WriteResult::Accepted(m) => { flush(1_u8); n + m }, _ => 99_u32, } } else { 98_u32 }, _ => 97_u32, } }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut committed = Vec::new();
        let result = execute(
            source,
            target,
            vec![],
            &mut |request, context| match request.ordinal() {
                0 | 1 => {
                    assert_eq!(request.operation(), "write_chunk");
                    let [channel, RuntimeValue::Array(bytes), used] = request.arguments() else {
                        panic!("write")
                    };
                    assert_eq!(channel, &byte(1));
                    let (prefix, accepted) = if request.ordinal() == 0 {
                        (b"ABC".as_slice(), 1)
                    } else {
                        (b"BC".as_slice(), 2)
                    };
                    assert_eq!(used, &word(prefix.len() as u128));
                    assert_eq!(
                        &bytes[..prefix.len()],
                        prefix
                            .iter()
                            .map(|v| byte(u128::from(*v)))
                            .collect::<Vec<_>>()
                    );
                    committed.extend_from_slice(&prefix[..accepted]);
                    Ok(response(
                        context,
                        LogStreamOperation::WriteChunk,
                        0,
                        Some(word(accepted as u128)),
                    ))
                }
                2 => {
                    assert_eq!(request.operation(), "flush");
                    assert_eq!(request.arguments(), &[byte(1)]);
                    Ok(response(context, LogStreamOperation::Flush, 0, None))
                }
                _ => panic!("no hidden calls"),
            },
        )
        .unwrap();
        assert_eq!(committed, b"ABC");
        assert_return(&result, word(3), 3);
    }
}

#[test]
fn admission_budget_is_cumulative_across_live_calls() {
    let source = b"module main; use log_stream::flush; fn main(count: u32) -> u32 !{io, panic} { var i = 0_u32; while i < count { flush(1_u8); i = i + 1_u32; }; i }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for count in [1, 1000] {
            let mut calls = 0;
            let result = execute_log_stream_source(
                source,
                target,
                vec![word(count)],
                GRANT,
                &mut |_, context| {
                    calls += 1;
                    Ok(response(context, LogStreamOperation::Flush, 0, None))
                },
                CompilationLimits::default(),
                MachineLimits::generous(),
                &mut AdmissionBudget::new(AdmissionLimits::new(1500, 1500, 128).unwrap()),
                &mut budget(),
            )
            .unwrap();
            if count == 1 {
                assert_return(&result, word(1), 1);
            } else {
                assert!(
                    calls > 0 && calls < 1000,
                    "fuel must stop a proper prefix: {result:?}"
                );
                assert_eq!(result.dispatched_calls(), calls);
                let failure = result
                    .boundary_failure()
                    .expect("cumulative fuel stops live execution");
                assert!(matches!(
                    failure.reason,
                    SourceExecutionError::Input(TypedInputError::Admission(AdmissionError::Limit(
                        AdmissionLimit::Nodes
                    )))
                ));
                assert!(matches!(
                    result.output().state(),
                    LiveOutputState::Stopped { .. }
                ));
            }
        }
    }
}

#[test]
fn request_and_response_fuel_failures_preserve_distinct_effect_counts() {
    // Measure only the pre-request and pre-response admission prefixes using
    // no-effect controls; no duplicated charge formula or repeated search.
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut prefixes = Vec::new();
        for host_limit in [0, 2] {
            let mut admission =
                AdmissionBudget::new(AdmissionLimits::new(1500, 1500, 128).unwrap());
            let result = execute_log_stream_source(
                TWO_FLUSHES,
                target,
                vec![],
                GRANT,
                &mut |_, _| Err(InvalidInput::MissingHostResponse),
                CompilationLimits::default(),
                MachineLimits::generous().with_host_requests(host_limit),
                &mut admission,
                &mut budget(),
            )
            .unwrap();
            assert_eq!(result.dispatched_calls(), u64::from(host_limit != 0));
            let mut remaining = 0;
            while admission.charge(1, false).is_ok() {
                remaining += 1;
            }
            prefixes.push(1500 - remaining);
        }
        assert!(prefixes[0] > 0 && prefixes[1] > prefixes[0]);
        for (nodes, phase, expected_calls) in [
            (prefixes[0], LiveBoundaryPhase::Request, 0),
            (prefixes[1], LiveBoundaryPhase::Response, 1),
        ] {
            let mut calls = 0;
            let result = execute_log_stream_source(
                TWO_FLUSHES,
                target,
                vec![],
                GRANT,
                &mut |_, context| {
                    calls += 1;
                    Ok(response(context, LogStreamOperation::Flush, 0, None))
                },
                CompilationLimits::default(),
                MachineLimits::generous(),
                &mut AdmissionBudget::new(AdmissionLimits::new(nodes, 1500, 128).unwrap()),
                &mut budget(),
            )
            .unwrap();
            assert_eq!(calls, expected_calls);
            assert_eq!(result.dispatched_calls(), expected_calls);
            assert_eq!(result.output().summary().host_attempts, 1);
            assert_eq!(result.output().summary().host_responses, 0);
            let failure = result.boundary_failure().unwrap();
            assert_eq!(failure.phase, phase);
            assert_eq!(failure.ordinal, 0);
            assert!(matches!(
                failure.reason,
                SourceExecutionError::Input(TypedInputError::Admission(AdmissionError::Limit(
                    AdmissionLimit::Nodes
                )))
            ));
            assert!(matches!(
                result.output().state(),
                LiveOutputState::Stopped { .. }
            ));
        }
    }
}

#[test]
fn live_output_preserves_inout_on_success_late_validation_failure_and_panic() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (tail, output_nodes) in [("11_u8", 1000), ("11_u8", 2), ("1_u8 / 0_u8", 1000)] {
            let source = format!(
                "module main; use log_stream::flush; fn main(inout x: u8, inout y: u8) -> u8 !{{io, panic}} {{ x = 7_u8; y = 9_u8; flush(1_u8); {tail} }}"
            );
            let mut calls = 0;
            let result = execute_log_stream_source(
                source.as_bytes(),
                target,
                vec![byte(0), byte(0)],
                GRANT,
                &mut |_, context| {
                    calls += 1;
                    Ok(response(context, LogStreamOperation::Flush, 0, None))
                },
                CompilationLimits::default(),
                MachineLimits::generous(),
                &mut budget(),
                &mut AdmissionBudget::new(AdmissionLimits::new(output_nodes, 1000, 128).unwrap()),
            )
            .unwrap();
            assert_eq!(calls, 1);
            assert_eq!(result.dispatched_calls(), 1);
            assert!(result.boundary_failure().is_none());
            assert_eq!(result.output().summary().host_attempts, 1);
            assert_eq!(result.output().summary().host_responses, 1);
            assert!(result.output().metrics().transitions > 0);
            if output_nodes == 2 {
                let LiveOutputState::Rejected {
                    reason,
                    complete,
                    outcome,
                    inout,
                    limit,
                    invalid,
                } = result.output().state()
                else {
                    panic!("late failure: {result:?}")
                };
                assert_eq!(
                    reason,
                    &OutputValidationError::Admission(AdmissionError::Limit(AdmissionLimit::Nodes))
                );
                assert!(*complete);
                assert_eq!(outcome, &Some(Outcome::Return(byte(11))));
                assert_eq!(inout.as_ref(), &[byte(7), byte(9)]);
                assert!(limit.is_none() && invalid.is_none());
            } else {
                let LiveOutputState::Complete { outcome, inout } = result.output().state() else {
                    panic!("complete: {result:?}")
                };
                assert_eq!(inout.len(), 2);
                assert_eq!(inout[0].payload(), &byte(7));
                assert_eq!(inout[1].payload(), &byte(9));
                if tail == "11_u8" {
                    let TypedOutcome::Return(value) = outcome else {
                        panic!("return")
                    };
                    assert_eq!(value.payload(), &byte(11));
                } else {
                    assert!(matches!(outcome, TypedOutcome::Panic(_)));
                }
            }
        }
    }
}

#[test]
fn private_shared_buffers_charge_each_byte_once_and_validate_before_padding() {
    use anvl_elaborate::{
        execute_log_stream_source_with_shared, execute_log_stream_source_with_shared_buffers,
    };
    use anvl_runtime::ReferenceCostPolicy::{ElementChargeV2, Legacy};

    const SOURCE: &[u8] = b"module main;
        use log_stream::{read_chunk, write_chunk, flush};
        fn main() -> u8 !{io} {
            read_chunk(1_u32);
            write_chunk(1_u8, [7_u8;4096], 1_u32);
            flush(1_u8);
            7_u8
        }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let run = |fixed: bool, policy, nodes, fault: &str| {
            let execute = if fixed {
                execute_log_stream_source_with_shared_buffers
            } else {
                execute_log_stream_source_with_shared
            };
            let mut input = AdmissionBudget::new(AdmissionLimits::new(nodes, 10_000, 128).unwrap());
            let mut calls = 0;
            let live = execute(
                SOURCE,
                target,
                vec![],
                GRANT,
                &mut |request: &HostRequest, ctx: &CheckedNominalContext| {
                    assert_eq!(request.ordinal(), calls);
                    calls += 1;
                    Ok(match request.operation() {
                        "read_chunk" => {
                            if fault == "prefix" {
                                return Err(InvalidInput::MissingHostResponse);
                            }
                            if fault == "nominal" {
                                return Ok(response(ctx, LogStreamOperation::Flush, 0, None));
                            }
                            let mut bytes = vec![byte(0); 4096];
                            bytes[0] = byte(255);
                            match fault {
                                "tail" => bytes[4095] = byte(1),
                                "width" => bytes[4095] = word(0),
                                "range" => bytes[0] = byte(256),
                                "short" => bytes.truncate(4095),
                                "oversize" => bytes.push(byte(0)),
                                "both" => {
                                    bytes[1] = byte(1);
                                    bytes[4095] = word(0);
                                }
                                _ => {}
                            }
                            let used = match fault {
                                "zero" => word(0),
                                "long" => word(2),
                                "count" => byte(1),
                                _ => word(1),
                            };
                            response(
                                ctx,
                                LogStreamOperation::ReadChunk,
                                0,
                                Some(RuntimeValue::Tuple(
                                    vec![used, RuntimeValue::Array(bytes.into())].into(),
                                )),
                            )
                        }
                        "write_chunk" => {
                            assert_eq!(fault, "");
                            response(ctx, LogStreamOperation::WriteChunk, 0, Some(word(1)))
                        }
                        "flush" => response(ctx, LogStreamOperation::Flush, 0, None),
                        _ => panic!("unexpected request"),
                    })
                },
                CompilationLimits::default(),
                MachineLimits::generous(),
                &mut input,
                &mut budget(),
                policy,
            )
            .unwrap();
            assert_eq!(live.dispatched_calls(), calls);
            (live, input.nodes_used())
        };
        // Observe only the link + first request prefix, independent of both buffers.
        let (failed, prefix) = run(false, Legacy, 200_000, "prefix");
        assert_eq!(failed.dispatched_calls(), 1);
        assert_eq!(
            failed.boundary_failure().unwrap().phase,
            LiveBoundaryPhase::Host
        );
        // The write uses only byte 0. Its other 4095 bytes are deliberately nonzero.
        let (read, write) = (4104, 4108);
        for policy in [Legacy, ElementChargeV2] {
            for (fixed, total) in [(false, 12_295 + 8204 + 5), (true, read + write + 5)] {
                let (ok, used) = run(fixed, policy, prefix + total, "");
                assert_return(&ok, byte(7), 3);
                assert_eq!(used, prefix + total);
            }
        }
        for (remaining, ordinal, phase, dispatched) in [
            (read - 1, 0, LiveBoundaryPhase::Response, 1),
            (read + write - 5, 1, LiveBoundaryPhase::Request, 1),
            (read + write - 1, 1, LiveBoundaryPhase::Response, 2),
            (read + write + 4, 2, LiveBoundaryPhase::Response, 3),
        ] {
            let (live, consumed) = run(true, ElementChargeV2, prefix + remaining, "");
            assert_eq!(consumed, prefix + remaining);
            let failure = live.boundary_failure().unwrap();
            assert_eq!((failure.ordinal, failure.phase), (ordinal, phase));
            assert!(matches!(
                failure.reason,
                SourceExecutionError::Input(TypedInputError::Admission(AdmissionError::Limit(
                    AdmissionLimit::Nodes
                )))
            ));
            assert_eq!(live.dispatched_calls(), dispatched);
            assert_eq!(live.output().summary().host_attempts, ordinal + 1);
            assert_eq!(live.output().summary().host_responses, ordinal);
        }
        for fault in [
            "tail", "oversize", "width", "range", "short", "zero", "long", "count", "nominal",
            "both",
        ] {
            let (live, _) = run(true, ElementChargeV2, 200_000, fault);
            let failure = live.boundary_failure().unwrap();
            assert_eq!(
                (failure.ordinal, failure.phase),
                (0, LiveBoundaryPhase::Response)
            );
            assert_eq!(live.dispatched_calls(), 1);
            assert_eq!(live.output().summary().host_responses, 0);
            let expected = match fault {
                "tail" | "zero" | "long" => {
                    TypedInputError::Invalid(InvalidInput::HostRequestMismatch)
                }
                _ => TypedInputError::Admission(AdmissionError::TypeMismatch),
            };
            assert!(
                matches!(&failure.reason, SourceExecutionError::Input(err) if *err == expected),
                "{fault}: {failure:?}"
            );
        }
    }
}
