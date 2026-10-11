//! Decision0046 literal source-call witnesses. Replay is not live I/O authority.
use anvl_elaborate::{Compilation, CompilationLimits, compile_log_stream_source, compile_source};
use anvl_elaborate::{ReplayEngine, SourceExecutionError, replay_log_stream_flush_source};
use anvl_runtime::{
    HostResponse, HostTranscriptEntry, IntegerWidth, Interpreter, MachineInput, MachineLimits,
    Outcome, RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_runtime::{StructurallyValidatedOutput, TypedInputError};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

const FLUSH: &[u8] = b"module main; use log_stream::flush as finish; use log_stream::FlushResult; fn main() -> FlushResult !{io} { finish(1_u8) }";

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}
fn byte(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    }
}
fn nominal(
    compiled: &Compilation,
    name: &str,
    ordinal: u32,
    payload: Option<RuntimeValue>,
) -> RuntimeValue {
    // Only nominal identity comes from compilation; constructor ordinals and
    // payload layout are independently fixed by the approved published types.
    let context = compiled.semantic.nominal_context().unwrap();
    use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
    use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
    let source = SourceText::new(
        include_bytes!("../../../examples/log-analysis/log-stream-0.1/types.anvl").to_vec(),
    );
    let tokens = lex(&source, LexLimits::new(4096)).unwrap();
    let parsed = parse(
        &source,
        &tokens,
        ParseLimits::new(4096, 4096, 128, TreeLimits::new(4096, 4096, 128)),
    )
    .unwrap();
    let resolved = resolve_graph(
        &[ModuleInput::new(
            "pkg:anvl-log-stream-0.1",
            "log_stream",
            &parsed,
        )],
        ResolveLimits::new(1, 16, 0, 4096, 16, 4096),
    )
    .unwrap();
    let symbol = resolved
        .module("pkg:anvl-log-stream-0.1", "log_stream")
        .unwrap()
        .symbol(name)
        .unwrap()
        .id();
    RuntimeValue::Variant {
        definition: context
            .declaration(symbol)
            .expect("published nominal")
            .subject()
            .clone(),
        variant_ordinal: ordinal,
        payload: payload.map(Box::new),
    }
}
fn run(
    compiled: Compilation,
    host: Vec<HostTranscriptEntry>,
) -> [anvl_runtime::SemanticObservation; 2] {
    let mut admission = budget();
    let program = compiled.program.admit(&mut admission).unwrap();
    let context = program.nominal_context().unwrap();
    let input = MachineInput::from_typed(
        vec![],
        [],
        host,
        MachineLimits::generous(),
        context,
        program.entry(),
        program.target_pointer_width(),
        &mut admission,
    )
    .unwrap();
    [
        Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .into_semantic_observation(),
        SsaInterpreter::new_with_admitted_input(&program, input)
            .unwrap()
            .run(),
    ]
}

#[test]
fn aliased_flush_done_and_all_failures_have_literal_results_and_one_exact_event() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for failure in [None, Some(0), Some(1), Some(2)] {
            let compiled =
                compile_log_stream_source(FLUSH, target, CompilationLimits::default()).unwrap();
            assert_eq!(
                compiled.graph.definitions().len(),
                1,
                "bodyless library declarations are not executable definitions"
            );
            let response = match failure {
                None => nominal(&compiled, "FlushResult", 0, None),
                Some(ordinal) => nominal(
                    &compiled,
                    "FlushResult",
                    1,
                    Some(nominal(&compiled, "IoFailure", ordinal, None)),
                ),
            };
            let transcript = HostTranscriptEntry::new(
                0,
                "log-stream-0.1",
                "flush",
                [byte(1)],
                HostResponse::Value(response.clone()),
            );
            for observed in run(compiled, vec![transcript.clone()]) {
                assert!(observed.complete(), "{observed:?}");
                assert_eq!(observed.outcome(), Some(&Outcome::Return(response.clone())));
                assert!(observed.inout_outputs().is_empty());
                assert!(observed.allocation_events().is_empty());
                assert_eq!(observed.host_events().len(), 1);
                assert_eq!(observed.host_events()[0].request(), transcript.request());
                assert_eq!(observed.host_events()[0].response(), &response);
            }
        }
    }
}

#[test]
fn ordinary_same_name_function_stays_an_ordinary_call() {
    let source = b"module main; fn flush(channel: u8) -> u8 !{} { channel } fn main() -> u8 !{} { flush(2_u8) }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source, target, CompilationLimits::default()).unwrap();
        assert!(
            compiled
                .graph
                .nodes()
                .iter()
                .all(|node| !matches!(node.operation(), SemanticOp::HostCall { .. }))
        );
        for observed in run(compiled, vec![]) {
            assert_eq!(observed.outcome(), Some(&Outcome::Return(byte(2))));
            assert!(observed.host_events().is_empty());
        }
    }
}

#[test]
fn pure_route_and_pure_caller_do_not_gain_io() {
    assert!(compile_source(FLUSH, TargetPointerWidth::W64).is_err());
    let pure = String::from_utf8(FLUSH.to_vec())
        .unwrap()
        .replace("!{io}", "!{}");
    let error = compile_log_stream_source(
        pure.as_bytes(),
        TargetPointerWidth::W64,
        CompilationLimits::default(),
    )
    .err()
    .unwrap();
    assert!(
        error.contains("E5001"),
        "must reject the missing effect, not setup: {error}"
    );
}

// Retain the adapter's by-value diagnostic evidence without a test-only allocation.
#[allow(clippy::result_large_err)]
fn replay(
    source: &[u8],
    target: TargetPointerWidth,
    engine: ReplayEngine,
    host: Vec<HostTranscriptEntry>,
) -> Result<StructurallyValidatedOutput, SourceExecutionError> {
    replay_log_stream_flush_source(
        source,
        target,
        host,
        engine,
        CompilationLimits::default(),
        MachineLimits::generous(),
        &mut budget(),
        &mut budget(),
    )
}

#[test]
fn discarded_malformed_first_response_rejects_before_replay_not_just_at_return() {
    let source = b"module main; use log_stream::flush as finish; fn main() -> u8 !{io} { finish(1_u8); finish(2_u8); 7_u8 }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source, target, CompilationLimits::default()).unwrap();
        let done = nominal(&compiled, "FlushResult", 0, None);
        let malformed = [
            byte(7),
            nominal(
                &compiled,
                "WriteResult",
                0,
                Some(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: 1,
                }),
            ),
            nominal(&compiled, "FlushResult", 2, None),
            nominal(&compiled, "FlushResult", 0, Some(byte(1))),
            nominal(&compiled, "FlushResult", 1, None),
            nominal(&compiled, "FlushResult", 1, Some(byte(1))),
            nominal(
                &compiled,
                "FlushResult",
                1,
                Some(nominal(&compiled, "IoFailure", 3, None)),
            ),
            nominal(
                &compiled,
                "FlushResult",
                1,
                Some(RuntimeValue::Tuple(
                    vec![nominal(&compiled, "IoFailure", 0, None)].into(),
                )),
            ),
        ];
        for bad in malformed {
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                let result = replay(
                    source,
                    target,
                    engine,
                    vec![
                        HostTranscriptEntry::new(
                            0,
                            "log-stream-0.1",
                            "flush",
                            [byte(1)],
                            HostResponse::Value(bad.clone()),
                        ),
                        HostTranscriptEntry::new(
                            1,
                            "log-stream-0.1",
                            "flush",
                            [byte(2)],
                            HostResponse::Value(done.clone()),
                        ),
                    ],
                );
                assert!(
                    matches!(
                        result,
                        Err(SourceExecutionError::Input(TypedInputError::Admission(
                            anvl_semantic::AdmissionError::TypeMismatch
                        )))
                    ),
                    "must fail type admission before either host event: {result:?}"
                );
            }
        }
    }
}

#[test]
fn source_owned_replay_admits_both_channels_and_all_literal_results() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for channel in [1, 2] {
            let source = String::from_utf8(FLUSH.to_vec())
                .unwrap()
                .replace("1_u8", &format!("{channel}_u8"));
            let compiled =
                compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                    .unwrap();
            for failure in [None, Some(0), Some(1), Some(2)] {
                let value = match failure {
                    None => nominal(&compiled, "FlushResult", 0, None),
                    Some(ordinal) => nominal(
                        &compiled,
                        "FlushResult",
                        1,
                        Some(nominal(&compiled, "IoFailure", ordinal, None)),
                    ),
                };
                let entry = HostTranscriptEntry::new(
                    0,
                    "log-stream-0.1",
                    "flush",
                    [byte(channel)],
                    HostResponse::Value(value.clone()),
                );
                for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                    let StructurallyValidatedOutput::Complete(output) =
                        replay(source.as_bytes(), target, engine, vec![entry.clone()]).unwrap()
                    else {
                        panic!("expected completion")
                    };
                    let observed = output.into_observation();
                    assert_eq!(observed.outcome(), Some(&Outcome::Return(value.clone())));
                    assert_eq!(observed.host_events().len(), 1);
                    assert_eq!(observed.host_events()[0].request(), entry.request());
                    assert_eq!(observed.host_events()[0].response(), &value);
                    assert!(observed.allocation_events().is_empty());
                    assert!(observed.inout_outputs().is_empty());
                }
            }
        }
    }
}

#[test]
fn replay_rejects_invalid_request_identity_channel_arity_and_ordinal() {
    use anvl_runtime::InvalidInput;
    let target = TargetPointerWidth::W64;
    let compiled = compile_log_stream_source(FLUSH, target, CompilationLimits::default()).unwrap();
    let done = nominal(&compiled, "FlushResult", 0, None);
    for (ordinal, capability, operation, args, expected) in [
        (
            0,
            "forged",
            "flush",
            vec![byte(1)],
            InvalidInput::HostRequestMismatch,
        ),
        (
            0,
            "log-stream-0.1",
            "write_chunk",
            vec![byte(1)],
            InvalidInput::HostRequestMismatch,
        ),
        (
            0,
            "log-stream-0.1",
            "finish",
            vec![byte(1)],
            InvalidInput::HostRequestMismatch,
        ),
        (
            0,
            "log-stream-0.1",
            "flush",
            vec![byte(0)],
            InvalidInput::HostRequestMismatch,
        ),
        (
            0,
            "log-stream-0.1",
            "flush",
            vec![byte(3)],
            InvalidInput::HostRequestMismatch,
        ),
        (
            0,
            "log-stream-0.1",
            "flush",
            vec![byte(256)],
            InvalidInput::HostRequestMismatch,
        ),
        (
            0,
            "log-stream-0.1",
            "flush",
            vec![],
            InvalidInput::HostRequestMismatch,
        ),
        (
            0,
            "log-stream-0.1",
            "flush",
            vec![byte(1), byte(2)],
            InvalidInput::HostRequestMismatch,
        ),
        (
            0,
            "log-stream-0.1",
            "flush",
            vec![RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: 1,
            }],
            InvalidInput::HostRequestMismatch,
        ),
        (
            1,
            "log-stream-0.1",
            "flush",
            vec![byte(1)],
            InvalidInput::HostOrdinal,
        ),
    ] {
        for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
            let result = replay(
                FLUSH,
                target,
                engine,
                vec![HostTranscriptEntry::new(
                    ordinal,
                    capability,
                    operation,
                    args.clone(),
                    HostResponse::Value(done.clone()),
                )],
            );
            assert!(
                matches!(result, Err(SourceExecutionError::Input(TypedInputError::Invalid(ref actual))) if *actual == expected),
                "{result:?}"
            );
        }
    }
    // Matching the source's invalid request cannot legitimize channel zero.
    let zero = String::from_utf8(FLUSH.to_vec())
        .unwrap()
        .replace("1_u8", "0_u8");
    for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
        assert!(matches!(
            replay(
                zero.as_bytes(),
                target,
                engine,
                vec![HostTranscriptEntry::new(
                    0,
                    "log-stream-0.1",
                    "flush",
                    [byte(0)],
                    HostResponse::Value(done.clone())
                )]
            ),
            Err(SourceExecutionError::Input(TypedInputError::Invalid(
                InvalidInput::HostRequestMismatch
            )))
        ));
    }
}

#[test]
fn replay_stops_on_missing_extra_or_source_mismatched_requests() {
    use anvl_runtime::InvalidInput;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(FLUSH, target, CompilationLimits::default()).unwrap();
        let done = nominal(&compiled, "FlushResult", 0, None);
        let entry = |ordinal, channel| {
            HostTranscriptEntry::new(
                ordinal,
                "log-stream-0.1",
                "flush",
                [byte(channel)],
                HostResponse::Value(done.clone()),
            )
        };
        for (host, expected, events) in [
            (vec![], InvalidInput::MissingHostResponse, 0),
            (vec![entry(0, 2)], InvalidInput::HostRequestMismatch, 0),
            (
                vec![entry(0, 1), entry(1, 1)],
                InvalidInput::ExtraHostResponse,
                1,
            ),
        ] {
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                let StructurallyValidatedOutput::Stopped(observed) =
                    replay(FLUSH, target, engine, host.clone()).unwrap()
                else {
                    panic!("must stop")
                };
                assert_eq!(observed.invalid(), Some(&expected));
                assert!(!observed.complete());
                assert_eq!(observed.host_events().len(), events);
                assert!(observed.outcome().is_none());
            }
        }
    }
}

#[test]
fn replay_is_narrow_and_budgets_are_not_reset_per_response() {
    use anvl_runtime::InvalidInput;
    let source = b"module main; use log_stream::read_chunk; use log_stream::ReadResult; fn unused() -> ReadResult !{io} { read_chunk(1_u32) } fn main() -> u8 !{} { 1_u8 }";
    for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
        assert!(matches!(
            replay(source, TargetPointerWidth::W64, engine, vec![]),
            Err(SourceExecutionError::Input(TypedInputError::Invalid(
                InvalidInput::HostRequestMismatch
            )))
        ));
        let parameterized = b"module main; fn main(value: u8) -> u8 !{} { value }";
        assert!(matches!(
            replay(parameterized, TargetPointerWidth::W64, engine, vec![]),
            Err(SourceExecutionError::Input(TypedInputError::Admission(
                anvl_semantic::AdmissionError::TypeMismatch
            )))
        ));
    }
    let source = b"module main; use log_stream::flush; fn main() -> u8 !{io} { flush(1_u8); flush(2_u8); 7_u8 }";
    let compiled = compile_log_stream_source(
        source,
        TargetPointerWidth::W64,
        CompilationLimits::default(),
    )
    .unwrap();
    let done = nominal(&compiled, "FlushResult", 0, None);
    // Find the actual admission boundary, then prove one less is rejected. The
    // independent output oracle is 7 and two events, not a copy of charge math.
    let host = vec![
        HostTranscriptEntry::new(
            0,
            "log-stream-0.1",
            "flush",
            [byte(1)],
            HostResponse::Value(done.clone()),
        ),
        HostTranscriptEntry::new(
            1,
            "log-stream-0.1",
            "flush",
            [byte(2)],
            HostResponse::Value(done),
        ),
    ];
    for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
        let StructurallyValidatedOutput::Complete(output) =
            replay(source, TargetPointerWidth::W64, engine, host.clone()).unwrap()
        else {
            panic!("valid discarded responses must complete")
        };
        let observed = output.into_observation();
        assert_eq!(observed.outcome(), Some(&Outcome::Return(byte(7))));
        assert_eq!(observed.host_events().len(), 2);
    }
    let mut first = None;
    for nodes in 1..1000 {
        let result = replay_log_stream_flush_source(
            source,
            TargetPointerWidth::W64,
            host.clone(),
            ReplayEngine::Reference,
            CompilationLimits::default(),
            MachineLimits::generous(),
            &mut AdmissionBudget::new(AdmissionLimits::new(nodes, 1000, 128).unwrap()),
            &mut budget(),
        );
        if let Ok(StructurallyValidatedOutput::Complete(output)) = result {
            let observed = output.into_observation();
            assert_eq!(observed.outcome(), Some(&Outcome::Return(byte(7))));
            assert_eq!(observed.host_events().len(), 2);
            first = Some(nodes);
            break;
        }
    }
    let exact = first.expect("bounded admission witness");
    assert!(exact > 1);
    let result = replay_log_stream_flush_source(
        source,
        TargetPointerWidth::W64,
        host,
        ReplayEngine::Ssa,
        CompilationLimits::default(),
        MachineLimits::generous(),
        &mut AdmissionBudget::new(AdmissionLimits::new(exact - 1, 1000, 128).unwrap()),
        &mut budget(),
    );
    assert!(
        matches!(
            result,
            Err(SourceExecutionError::Input(TypedInputError::Admission(
                anvl_semantic::AdmissionError::Limit(_)
            )))
        ),
        "{result:?}"
    );
}

#[test]
fn compilation_lowers_all_three_authenticated_aliases_without_library_bodies() {
    let source = b"module main; use log_stream::read_chunk as input; use log_stream::write_chunk as output; use log_stream::flush as finish; use log_stream::ReadResult; use log_stream::WriteResult; use log_stream::FlushResult; fn probe_read() -> ReadResult !{io} { input(1_u32) } fn probe_write(bytes: [u8; 4096]) -> WriteResult !{io} { output(2_u8, bytes, 1_u32) } fn main() -> FlushResult !{io} { finish(1_u8) }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source, target, CompilationLimits::default()).unwrap();
        assert_eq!(compiled.graph.definitions().len(), 3);
        let calls: Vec<_> = compiled
            .graph
            .nodes()
            .iter()
            .filter_map(|node| {
                if let SemanticOp::HostCall {
                    capability,
                    operation,
                    arguments,
                } = node.operation()
                {
                    Some((capability.as_ref(), operation.as_ref(), arguments.len()))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            calls,
            vec![
                ("log-stream-0.1", "read_chunk", 1),
                ("log-stream-0.1", "write_chunk", 3),
                ("log-stream-0.1", "flush", 1)
            ]
        );
        compiled.program.admit(&mut budget()).unwrap();
    }
}
