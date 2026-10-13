//! Decision0046 literal source-call witnesses. Replay is not live I/O authority.
use anvl_elaborate::{Compilation, CompilationLimits, compile_log_stream_source, compile_source};
use anvl_elaborate::{
    ReplayEngine, SourceExecutionError, replay_log_stream_flush_source, replay_log_stream_source,
};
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

const READ: &[u8] = b"module main; use log_stream::read_chunk as input; use log_stream::ReadResult; fn main(max: u32) -> ReadResult !{io} { input(max) }";
const WRITE: &[u8] = b"module main; use log_stream::write_chunk as put; use log_stream::WriteResult; fn main(channel: u8, bytes: [u8; 4096], used: u32) -> WriteResult !{io} { put(channel, bytes, used) }";

#[test]
fn source_match_projects_data_payload_and_distinguishes_end_and_each_failure() {
    let source = b"module main; use log_stream::read_chunk; use log_stream::ReadResult; use log_stream::IoFailure; fn main() -> u32 !{io, panic} { match read_chunk(3_u32) { ReadResult::Data(used, bytes) => if bytes[0_usize] == 65_u8 { used } else { 9_u32 }, ReadResult::End => 7_u32, other => match other { ReadResult::Failed(reason) => match reason { IoFailure::Interrupted => 11_u32, IoFailure::Unavailable => 12_u32, _ => 13_u32, }, _ => 99_u32, }, } }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        // Obtain identities from the already-qualified direct call, not from
        // the match under test. The contract fixes every ordinal and answer.
        let catalog =
            compile_log_stream_source(READ, target, CompilationLimits::default()).unwrap();
        for (response, expected) in [
            (data(&catalog, 2, padded(b"AB")), 2),
            (data(&catalog, 1, padded(b"Z")), 9),
            (nominal(&catalog, "ReadResult", 1, None), 7),
            (failed(&catalog, "ReadResult", 2, 0), 11),
            (failed(&catalog, "ReadResult", 2, 1), 12),
            (failed(&catalog, "ReadResult", 2, 2), 13),
        ] {
            let entry = HostTranscriptEntry::new(
                0,
                "log-stream-0.1",
                "read_chunk",
                [word(3)],
                HostResponse::Value(response),
            );
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                let output =
                    stream_replay(source, target, vec![], vec![entry.clone()], engine).unwrap();
                let StructurallyValidatedOutput::Complete(value) = output else {
                    panic!("source match stopped")
                };
                let observed = value.into_observation();
                assert_eq!(observed.outcome(), Some(&Outcome::Return(word(expected))));
                assert_eq!(observed.host_events().len(), 1);
            }
        }
    }
}

#[test]
fn source_match_payload_binders_are_arm_local_and_mutation_reaches_the_join() {
    let source = b"module main; use log_stream::write_chunk; use log_stream::WriteResult; fn main() -> u32 !{io, panic} { var answer = 7_u32; match write_chunk(1_u8, [0_u8;4096], 3_u32) { WriteResult::Accepted(n) => { let bonus = 2_u32; answer = n + bonus; }, _ => { answer = 19_u32; }, }; match write_chunk(2_u8, [0_u8;4096], 3_u32) { WriteResult::Accepted(n) => { answer = answer + n; }, _ => {}, }; answer }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let catalog =
            compile_log_stream_source(WRITE, target, CompilationLimits::default()).unwrap();
        for (first, expected) in [
            (nominal(&catalog, "WriteResult", 0, Some(word(1))), 6),
            (failed(&catalog, "WriteResult", 1, 2), 22),
        ] {
            let host = vec![
                HostTranscriptEntry::new(
                    0,
                    "log-stream-0.1",
                    "write_chunk",
                    [byte(1), padded(b""), word(3)],
                    HostResponse::Value(first),
                ),
                HostTranscriptEntry::new(
                    1,
                    "log-stream-0.1",
                    "write_chunk",
                    [byte(2), padded(b""), word(3)],
                    HostResponse::Value(nominal(&catalog, "WriteResult", 0, Some(word(3)))),
                ),
            ];
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                let output = stream_replay(source, target, vec![], host.clone(), engine).unwrap();
                let StructurallyValidatedOutput::Complete(value) = output else {
                    panic!("source match stopped")
                };
                let observed = value.into_observation();
                assert_eq!(observed.outcome(), Some(&Outcome::Return(word(expected))));
                assert_eq!(observed.host_events().len(), 2);
            }
        }
    }
}

fn word(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W32,
        value,
    }
}
fn padded(prefix: &[u8]) -> RuntimeValue {
    assert!(prefix.len() <= 4096);
    RuntimeValue::Array(
        prefix
            .iter()
            .copied()
            .chain(std::iter::repeat(0))
            .take(4096)
            .map(|v| byte(u128::from(v)))
            .collect(),
    )
}
fn data(compiled: &Compilation, used: u128, bytes: RuntimeValue) -> RuntimeValue {
    nominal(
        compiled,
        "ReadResult",
        0,
        Some(RuntimeValue::Tuple(Box::new([word(used), bytes]))),
    )
}
fn failed(compiled: &Compilation, result: &str, ordinal: u32, error: u32) -> RuntimeValue {
    nominal(
        compiled,
        result,
        ordinal,
        Some(nominal(compiled, "IoFailure", error, None)),
    )
}
#[allow(clippy::result_large_err)]
fn stream_replay(
    source: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    host: Vec<HostTranscriptEntry>,
    engine: ReplayEngine,
) -> Result<StructurallyValidatedOutput, SourceExecutionError> {
    replay_log_stream_source(
        source,
        target,
        arguments,
        host,
        engine,
        CompilationLimits::default(),
        MachineLimits::generous(),
        &mut budget(),
        &mut budget(),
    )
}

#[test]
fn read_replay_has_literal_data_end_and_error_results_with_exact_requests() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(READ, target, CompilationLimits::default()).unwrap();
        let cases = [
            (1, data(&compiled, 1, padded(b"A"))),
            (3, data(&compiled, 2, padded(b"AB"))), // Short data is not EOF.
            (4096, data(&compiled, 4096, padded(&[65; 4096]))),
            (3, nominal(&compiled, "ReadResult", 1, None)),
            (3, failed(&compiled, "ReadResult", 2, 0)),
            (3, failed(&compiled, "ReadResult", 2, 1)),
            (3, failed(&compiled, "ReadResult", 2, 2)),
        ];
        for (max, response) in cases {
            let entry = HostTranscriptEntry::new(
                0,
                "log-stream-0.1",
                "read_chunk",
                [word(max)],
                HostResponse::Value(response.clone()),
            );
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                let result =
                    stream_replay(READ, target, vec![word(max)], vec![entry.clone()], engine)
                        .expect("approved read response must execute through source");
                let StructurallyValidatedOutput::Complete(value) = result else {
                    panic!("read stopped")
                };
                let observed = value.into_observation();
                assert_eq!(observed.outcome(), Some(&Outcome::Return(response.clone())));
                assert_eq!(observed.host_events().len(), 1);
                assert_eq!(observed.host_events()[0].request(), entry.request());
                assert_eq!(observed.host_events()[0].response(), &response);
            }
        }
    }
}

#[test]
fn write_replay_preserves_accepted_prefix_and_all_failure_kinds_on_both_channels() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(WRITE, target, CompilationLimits::default()).unwrap();
        for channel in [1, 2] {
            for (used, response) in [
                (3, nominal(&compiled, "WriteResult", 0, Some(word(1)))),
                (3, nominal(&compiled, "WriteResult", 0, Some(word(3)))),
                (4096, nominal(&compiled, "WriteResult", 0, Some(word(4096)))),
                (3, failed(&compiled, "WriteResult", 1, 0)),
                (3, failed(&compiled, "WriteResult", 1, 1)),
                (3, failed(&compiled, "WriteResult", 1, 2)),
            ] {
                // Nonzero unused output bytes are permitted; only read padding is constrained.
                let arguments = vec![byte(channel), padded(&[90; 4096]), word(used)];
                let entry = HostTranscriptEntry::new(
                    0,
                    "log-stream-0.1",
                    "write_chunk",
                    arguments.clone(),
                    HostResponse::Value(response.clone()),
                );
                for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                    let result = stream_replay(
                        WRITE,
                        target,
                        arguments.clone(),
                        vec![entry.clone()],
                        engine,
                    )
                    .expect("approved write response must execute through source");
                    let StructurallyValidatedOutput::Complete(value) = result else {
                        panic!("write stopped")
                    };
                    let observed = value.into_observation();
                    assert_eq!(observed.outcome(), Some(&Outcome::Return(response.clone())));
                    assert_eq!(observed.host_events().len(), 1);
                    assert_eq!(observed.host_events()[0].request(), entry.request());
                    assert_eq!(observed.host_events()[0].response(), &response);
                }
            }
        }
    }
}

#[test]
fn replay_rejects_semantically_impossible_read_and_write_counts_and_read_padding() {
    use anvl_runtime::InvalidInput;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let read = compile_log_stream_source(READ, target, CompilationLimits::default()).unwrap();
        let write = compile_log_stream_source(WRITE, target, CompilationLimits::default()).unwrap();
        let bad = [
            (
                READ,
                vec![word(3)],
                "read_chunk",
                data(&read, 0, padded(b"")),
            ),
            (
                READ,
                vec![word(3)],
                "read_chunk",
                data(&read, 4, padded(b"ABCD")),
            ),
            (
                READ,
                vec![word(4096)],
                "read_chunk",
                data(&read, 4097, padded(b"")),
            ),
            (
                READ,
                vec![word(3)],
                "read_chunk",
                data(&read, 1, padded(b"AB")),
            ),
            (
                WRITE,
                vec![byte(1), padded(b"ABC"), word(3)],
                "write_chunk",
                nominal(&write, "WriteResult", 0, Some(word(0))),
            ),
            (
                WRITE,
                vec![byte(1), padded(b"ABC"), word(3)],
                "write_chunk",
                nominal(&write, "WriteResult", 0, Some(word(4))),
            ),
        ];
        for (source, arguments, operation, response) in bad {
            let entry = HostTranscriptEntry::new(
                0,
                "log-stream-0.1",
                operation,
                arguments.clone(),
                HostResponse::Value(response),
            );
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                assert!(matches!(
                    stream_replay(
                        source,
                        target,
                        arguments.clone(),
                        vec![entry.clone()],
                        engine
                    ),
                    Err(SourceExecutionError::Input(TypedInputError::Invalid(
                        InvalidInput::HostRequestMismatch
                    )))
                ));
            }
        }
    }
}

#[test]
fn replay_validates_discarded_malformed_responses_before_any_execution() {
    let source = b"module main; use log_stream::read_chunk; use log_stream::write_chunk; use log_stream::flush; fn main() -> u8 !{io} { flush(1_u8); read_chunk(3_u32); write_chunk(1_u8, [0_u8;4096], 1_u32); 7_u8 }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source, target, CompilationLimits::default()).unwrap();
        let done = nominal(&compiled, "FlushResult", 0, None);
        let accepted = nominal(&compiled, "WriteResult", 0, Some(word(1)));
        let valid = data(&compiled, 1, padded(b"A"));
        for response in [
            word(7), // Wrong root type.
            nominal(
                &compiled,
                "ReadResult",
                0,
                Some(RuntimeValue::Tuple(Box::new([
                    word(1),
                    RuntimeValue::Array(Box::new([])),
                ]))),
            ),
            nominal(
                &compiled,
                "ReadResult",
                2,
                Some(nominal(&compiled, "IoFailure", 3, None)),
            ),
            accepted.clone(), // Valid shape, wrong nominal operation identity.
        ] {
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
                    "read_chunk",
                    [word(3)],
                    HostResponse::Value(response),
                ),
                HostTranscriptEntry::new(
                    2,
                    "log-stream-0.1",
                    "write_chunk",
                    [byte(1), padded(b""), word(1)],
                    HostResponse::Value(accepted.clone()),
                ),
            ];
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                assert!(matches!(
                    stream_replay(source, target, vec![], host.clone(), engine),
                    Err(SourceExecutionError::Input(TypedInputError::Admission(
                        anvl_semantic::AdmissionError::TypeMismatch
                    )))
                ));
            }
        }
        let host = vec![
            HostTranscriptEntry::new(
                0,
                "log-stream-0.1",
                "flush",
                [byte(1)],
                HostResponse::Value(done),
            ),
            HostTranscriptEntry::new(
                1,
                "log-stream-0.1",
                "read_chunk",
                [word(3)],
                HostResponse::Value(valid),
            ),
            HostTranscriptEntry::new(
                2,
                "log-stream-0.1",
                "write_chunk",
                [byte(1), padded(b""), word(1)],
                HostResponse::Value(accepted),
            ),
        ];
        for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
            let StructurallyValidatedOutput::Complete(output) =
                stream_replay(source, target, vec![], host.clone(), engine).unwrap()
            else {
                panic!("valid discarded responses stopped")
            };
            let observation = output.into_observation();
            assert_eq!(observation.outcome(), Some(&Outcome::Return(byte(7))));
            assert_eq!(observation.host_events().len(), 3);
        }
    }
}

#[test]
fn replay_rejects_bad_request_domains_channels_sizes_ordinals_and_entry_arguments() {
    use anvl_runtime::InvalidInput;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let read = compile_log_stream_source(READ, target, CompilationLimits::default()).unwrap();
        let write = compile_log_stream_source(WRITE, target, CompilationLimits::default()).unwrap();
        let end = nominal(&read, "ReadResult", 1, None);
        let accepted = nominal(&write, "WriteResult", 0, Some(word(1)));
        for (source, arguments, response, operation) in [
            (READ, vec![word(0)], end.clone(), "read_chunk"),
            (READ, vec![word(4097)], end.clone(), "read_chunk"),
            (
                WRITE,
                vec![byte(0), padded(b"A"), word(1)],
                accepted.clone(),
                "write_chunk",
            ),
            (
                WRITE,
                vec![byte(3), padded(b"A"), word(1)],
                accepted.clone(),
                "write_chunk",
            ),
            (
                WRITE,
                vec![byte(1), padded(b"A"), word(0)],
                accepted.clone(),
                "write_chunk",
            ),
            (
                WRITE,
                vec![byte(1), padded(b"A"), word(4097)],
                accepted,
                "write_chunk",
            ),
        ] {
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                let entry = HostTranscriptEntry::new(
                    0,
                    "log-stream-0.1",
                    operation,
                    arguments.clone(),
                    HostResponse::Value(response.clone()),
                );
                assert!(matches!(
                    stream_replay(source, target, arguments.clone(), vec![entry], engine),
                    Err(SourceExecutionError::Input(TypedInputError::Invalid(
                        InvalidInput::HostRequestMismatch
                    )))
                ));
            }
        }
        for (ordinal, capability, operation, expected) in [
            (0, "other", "read_chunk", InvalidInput::HostRequestMismatch),
            (
                0,
                "log-stream-0.1",
                "READ_CHUNK",
                InvalidInput::HostRequestMismatch,
            ),
            (1, "log-stream-0.1", "read_chunk", InvalidInput::HostOrdinal),
        ] {
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                let entry = HostTranscriptEntry::new(
                    ordinal,
                    capability,
                    operation,
                    [word(3)],
                    HostResponse::Value(end.clone()),
                );
                assert!(
                    matches!(stream_replay(READ,target,vec![word(3)],vec![entry],engine),
                    Err(SourceExecutionError::Input(TypedInputError::Invalid(found))) if found==expected)
                );
            }
        }
        for arguments in [vec![], vec![byte(3)], vec![word(3), word(3)]] {
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                let entry = HostTranscriptEntry::new(
                    0,
                    "log-stream-0.1",
                    "read_chunk",
                    [word(3)],
                    HostResponse::Value(end.clone()),
                );
                assert!(matches!(
                    stream_replay(READ, target, arguments.clone(), vec![entry], engine),
                    Err(SourceExecutionError::Input(TypedInputError::Admission(
                        anvl_semantic::AdmissionError::TypeMismatch
                    )))
                ));
            }
        }
    }
}

#[test]
#[allow(clippy::result_large_err)]
fn read_padding_has_cumulative_fuel_and_exact_one_below_admission_boundaries() {
    use anvl_semantic::{AdmissionError, AdmissionLimit};
    let source = b"module main; use log_stream::read_chunk; fn main() -> u8 !{io} { read_chunk(4096_u32); read_chunk(4096_u32); 7_u8 }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let catalog =
            compile_log_stream_source(READ, target, CompilationLimits::default()).unwrap();
        let host = |used| {
            (0..2)
                .map(|ordinal| {
                    HostTranscriptEntry::new(
                        ordinal,
                        "log-stream-0.1",
                        "read_chunk",
                        [word(4096)],
                        HostResponse::Value(data(&catalog, used, padded(b""))),
                    )
                })
                .collect::<Vec<_>>()
        };
        for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
            let execute = |used, admission: &mut AdmissionBudget| {
                replay_log_stream_source(
                    source,
                    target,
                    vec![],
                    host(used),
                    engine,
                    CompilationLimits::default(),
                    MachineLimits::generous(),
                    admission,
                    &mut budget(),
                )
            };
            let mut costs = Vec::new();
            for used in [4096, 1] {
                let mut shared = budget();
                let StructurallyValidatedOutput::Complete(output) =
                    execute(used, &mut shared).unwrap()
                else {
                    panic!("valid read sequence stopped")
                };
                let observed = output.into_observation();
                assert_eq!(observed.outcome(), Some(&Outcome::Return(byte(7))));
                assert_eq!(observed.host_events().len(), 2);
                let mut unused = 0;
                while shared.charge(1, false).is_ok() {
                    unused += 1;
                }
                costs.push(100_000 - unused);
            }
            // Same types/shape/transcript length; two reads each inspect 4095
            // additional padding bytes. This expectation is not copied charge math.
            assert_eq!(costs[1] - costs[0], 8190);
            let exact = costs[1];
            assert!(matches!(
                execute(
                    1,
                    &mut AdmissionBudget::new(AdmissionLimits::new(exact, 10_000, 128).unwrap())
                ),
                Ok(StructurallyValidatedOutput::Complete(_))
            ));
            assert!(matches!(
                execute(
                    1,
                    &mut AdmissionBudget::new(
                        AdmissionLimits::new(exact - 1, 10_000, 128).unwrap()
                    )
                ),
                Err(SourceExecutionError::Input(TypedInputError::Admission(
                    AdmissionError::Limit(AdmissionLimit::Nodes)
                )))
            ));
        }
    }
}

#[test]
fn source_match_rejects_escaping_binders_and_unqualified_pattern_routes() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let escaped = b"module main; use log_stream::write_chunk; use log_stream::WriteResult; fn main() -> u32 !{io} { match write_chunk(1_u8, [0_u8;4096], 1_u32) { WriteResult::Accepted(n) => n, _ => 0_u32, }; n }";
        let error = compile_log_stream_source(escaped, target, CompilationLimits::default())
            .err()
            .unwrap();
        assert!(error.contains("N2001"), "{error}");
        for (flag, expected) in [(true, 1), (false, 0)] {
            let guarded = format!(
                "module main; use log_stream::write_chunk; use log_stream::WriteResult; fn main() -> u32 !{{io}} {{ match write_chunk(1_u8, [0_u8;4096], 1_u32) {{ WriteResult::Accepted(n) if {flag} => n, _ => 0_u32, }} }}"
            );
            let compiled =
                compile_log_stream_source(guarded.as_bytes(), target, CompilationLimits::default())
                    .unwrap();
            let transcript = HostTranscriptEntry::new(
                0,
                "log-stream-0.1",
                "write_chunk",
                [byte(1), padded(b"\0"), word(1)],
                HostResponse::Value(nominal(&compiled, "WriteResult", 0, Some(word(1)))),
            );
            let observed = run(compiled, vec![transcript.clone()]);
            assert_eq!(observed[0], observed[1]);
            for observation in observed {
                assert!(observation.complete());
                assert_eq!(
                    observation.outcome(),
                    Some(&Outcome::Return(word(expected)))
                );
                assert_eq!(observation.host_events().len(), 1);
                assert_eq!(observation.host_events()[0].request(), transcript.request());
            }
        }
        let unqualified = b"module main; enum Item { None, Some(u8), } fn main()->u8 !{} { match Item::None { None=>1_u8, Item::Some(n)=>n, } }";
        let error = compile_source(unqualified, target).err().unwrap();
        assert!(error.contains("T3021"), "{error}");
        for (flag, expected) in [(true, 1), (false, 2)] {
            let literal = format!(
                "module main; fn choose(value: bool) -> u8 !{{}} {{ match value {{ true => 1_u8, _ => 2_u8, }} }} fn main()->u8 !{{}} {{ choose({flag}) }}"
            );
            for observation in run(compile_source(literal.as_bytes(), target).unwrap(), vec![]) {
                assert_eq!(
                    observation.outcome(),
                    Some(&Outcome::Return(byte(expected)))
                );
            }
        }
    }
}
