//! Decision0046: ANVL owns write retries; replay is bounded evidence, not live I/O.
use anvl_elaborate::{
    Compilation, CompilationLimits, ReplayEngine, compile_log_stream_source,
    replay_log_stream_source,
};
use anvl_resolve::LogStreamOperation;
use anvl_runtime::{
    HostResponse, HostTranscriptEntry, IntegerWidth, MachineLimits, Outcome, RuntimeValue,
    SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_type::{CanonicalType, CheckedDeclarationPayload, CheckedDeclarationShape};

#[path = "../examples/support/admission_alloc.rs"]
mod allocation;

#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

fn source() -> String {
    format!(
        "{}\nfn main(channel: u8, bytes: [u8; 4096], used: usize) -> bool !{{io, panic}} {{ write_all(channel, bytes, used) }}",
        include_str!("../../../examples/log-analysis/stream.anvl"),
    )
}

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(1_000_000, 10_000, 128).unwrap())
}

fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

fn padded(bytes: &[u8]) -> RuntimeValue {
    assert!(bytes.len() <= 4096);
    let mut buffer = vec![unsigned(IntegerWidth::W8, 0); 4096];
    for (slot, byte) in buffer.iter_mut().zip(bytes) {
        *slot = unsigned(IntegerWidth::W8, u128::from(*byte));
    }
    RuntimeValue::Array(buffer.into())
}

fn response(compiled: &Compilation, result: Result<u32, u32>) -> RuntimeValue {
    // Obtain nominal identities only. Accepted=0, Failed=1 and IoFailure's
    // 0/1/2 ordinals and direct single-field payloads are published literals.
    let context = compiled.semantic.nominal_context().unwrap();
    let (_, CanonicalType::Function { result: ty, .. }) = context
        .log_stream_function(LogStreamOperation::WriteChunk)
        .unwrap()
    else {
        panic!("published write signature")
    };
    let CanonicalType::Nominal { symbol, .. } = ty.as_ref() else {
        panic!("published write result")
    };
    let declaration = context.declaration(symbol).unwrap();
    let (ordinal, payload) = match result {
        Ok(accepted) => (0, unsigned(IntegerWidth::W32, u128::from(accepted))),
        Err(kind) => {
            let CheckedDeclarationShape::Enum(variants) = declaration.shape() else {
                panic!("published write variants")
            };
            let CheckedDeclarationPayload::Tuple(fields) = &variants[1].1 else {
                panic!("published failure payload")
            };
            let CanonicalType::Nominal { symbol, .. } = &fields[0] else {
                panic!("published IoFailure identity")
            };
            (
                1,
                RuntimeValue::Variant {
                    definition: context.declaration(symbol).unwrap().subject().clone(),
                    variant_ordinal: kind,
                    payload: None,
                },
            )
        }
    };
    RuntimeValue::Variant {
        definition: declaration.subject().clone(),
        variant_ordinal: ordinal,
        payload: Some(Box::new(payload)),
    }
}

fn write(ordinal: u64, channel: u8, bytes: &[u8], response: RuntimeValue) -> HostTranscriptEntry {
    HostTranscriptEntry::new(
        ordinal,
        "log-stream-0.1",
        "write_chunk",
        [
            unsigned(IntegerWidth::W8, u128::from(channel)),
            padded(bytes),
            unsigned(IntegerWidth::W32, bytes.len() as u128),
        ],
        HostResponse::Value(response),
    )
}

fn run(
    source: &str,
    target: TargetPointerWidth,
    engine: ReplayEngine,
    channel: u8,
    bytes: &[u8],
    host: Vec<HostTranscriptEntry>,
) -> SemanticObservation {
    let observed = observe(
        source,
        target,
        engine,
        channel,
        bytes,
        host,
        MachineLimits::generous(),
    );
    assert!(
        observed.complete(),
        "write_all stopped: invalid={:?}, limit={:?}, events={}",
        observed.invalid(),
        observed.limit(),
        observed.host_events().len()
    );
    observed
}

fn observe(
    source: &str,
    target: TargetPointerWidth,
    engine: ReplayEngine,
    channel: u8,
    bytes: &[u8],
    host: Vec<HostTranscriptEntry>,
    limits: MachineLimits,
) -> SemanticObservation {
    let width = match target {
        TargetPointerWidth::W32 => IntegerWidth::Pointer32,
        TargetPointerWidth::W64 => IntegerWidth::Pointer64,
    };
    // Finite replay/test allowances, not a default change or qualified profile.
    let result = replay_log_stream_source(
        source.as_bytes(),
        target,
        vec![
            unsigned(IntegerWidth::W8, u128::from(channel)),
            padded(bytes),
            unsigned(width, bytes.len() as u128),
        ],
        host,
        engine,
        CompilationLimits::default(),
        limits,
        &mut budget(),
        &mut budget(),
    )
    .unwrap();
    match result {
        StructurallyValidatedOutput::Complete(output) => output.into_observation(),
        StructurallyValidatedOutput::Stopped(observed) => observed,
    }
}

fn assert_writes(
    observed: SemanticObservation,
    success: bool,
    expected: &[HostTranscriptEntry],
    committed: &[u8],
) {
    assert!(observed.complete());
    assert_eq!(
        observed.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(success)))
    );
    assert_eq!(observed.invalid(), None);
    assert_eq!(observed.limit(), None);
    assert!(observed.inout_outputs().is_empty());
    assert!(observed.allocation_events().is_empty());
    assert_eq!(observed.host_events().len(), expected.len());
    let mut actual_bytes = Vec::new();
    for (ordinal, (event, expected)) in observed.host_events().iter().zip(expected).enumerate() {
        // Compare the complete padded request, not just its accepted prefix.
        assert!(
            event.request() == expected.request(),
            "wrong request at event {ordinal}"
        );
        let HostResponse::Value(expected_response) = expected.response();
        assert_eq!(event.response(), expected_response);
        if let RuntimeValue::Variant {
            variant_ordinal: 0,
            payload: Some(count),
            ..
        } = event.response()
        {
            let RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: count,
            } = count.as_ref()
            else {
                panic!("Accepted count")
            };
            let RuntimeValue::Array(buffer) = &event.request().arguments()[1] else {
                panic!("write buffer")
            };
            for value in &buffer[..usize::try_from(*count).unwrap()] {
                let RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value,
                } = value
                else {
                    panic!("write byte")
                };
                actual_bytes.push(u8::try_from(*value).unwrap());
            }
        }
    }
    // Independent literal bytes, never reconstructed from the expected transcript.
    assert_eq!(actual_bytes, committed);
}

#[test]
fn partial_write_retries_only_the_unaccepted_suffix_on_each_channel() {
    let source = source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                .unwrap();
        for channel in [1, 2] {
            let host = vec![
                write(0, channel, b"ABCDE", response(&compiled, Ok(2))),
                write(1, channel, b"CDE", response(&compiled, Ok(3))),
            ];
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                assert_writes(
                    run(&source, target, engine, channel, b"ABCDE", host.clone()),
                    true,
                    &host,
                    b"ABCDE",
                );
            }
        }
    }
}

#[test]
fn failure_after_an_accepted_prefix_stops_without_repeating_committed_bytes() {
    let source = source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                .unwrap();
        for kind in [0, 1, 2] {
            let host = vec![
                write(0, 1, b"ABCDE", response(&compiled, Ok(2))),
                write(1, 1, b"CDE", response(&compiled, Err(kind))),
            ];
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                assert_writes(
                    run(&source, target, engine, 1, b"ABCDE", host.clone()),
                    false,
                    &host,
                    b"AB",
                );
            }
        }
    }
}

#[test]
fn every_io_failure_is_terminal_without_an_implicit_retry_or_flush() {
    let source = source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                .unwrap();
        for kind in [0, 1, 2] {
            let host = vec![write(0, 2, b"ABCDE", response(&compiled, Err(kind)))];
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                assert_writes(
                    run(&source, target, engine, 2, b"ABCDE", host.clone()),
                    false,
                    &host,
                    b"",
                );
            }
        }
    }
}

#[test]
fn empty_output_succeeds_without_a_write_or_flush() {
    let source = source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for channel in [1, 2] {
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                assert_writes(
                    run(&source, target, engine, channel, b"", vec![]),
                    true,
                    &[],
                    b"",
                );
            }
        }
    }
}

#[test]
fn full_4096_byte_output_includes_the_final_byte_once() {
    let source = source();
    let mut bytes = vec![b'A'; 4096];
    bytes[4095] = b'Z';
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                .unwrap();
        let host = vec![write(0, 1, &bytes, response(&compiled, Ok(4096)))];
        for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
            let observed = run(&source, target, engine, 1, &bytes, host.clone());
            assert_writes(observed, true, &host, &bytes);
        }
    }
}

#[test]
fn repeated_short_writes_advance_the_remaining_suffix_not_the_original_buffer() {
    let source = source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                .unwrap();
        for channel in [1, 2] {
            let host = vec![
                write(0, channel, b"ABCDEFGHI", response(&compiled, Ok(1))),
                write(1, channel, b"BCDEFGHI", response(&compiled, Ok(3))),
                write(2, channel, b"EFGHI", response(&compiled, Ok(2))),
                write(3, channel, b"GHI", response(&compiled, Ok(3))),
            ];
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                assert_writes(
                    run(&source, target, engine, channel, b"ABCDEFGHI", host.clone()),
                    true,
                    &host,
                    b"ABCDEFGHI",
                );
            }
        }
    }
}

#[test]
fn full_buffer_partial_write_preserves_the_single_last_byte() {
    let source = source();
    let mut bytes = vec![b'A'; 4096];
    bytes[4095] = b'Z';
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                .unwrap();
        let host = vec![
            write(0, 1, &bytes, response(&compiled, Ok(4095))),
            write(1, 1, b"Z", response(&compiled, Ok(1))),
        ];
        for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
            assert_writes(
                run(&source, target, engine, 1, &bytes, host.clone()),
                true,
                &host,
                &bytes,
            );
        }
    }
}

#[test]
fn one_byte_acceptance_retries_long_suffix_with_explicit_reference_test_allowance() {
    let source = source();
    let mut bytes = vec![b'A'; 4096];
    bytes[4095] = b'Z';
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                .unwrap();
        let host = vec![
            write(0, 1, &bytes, response(&compiled, Ok(1))),
            write(1, 1, &bytes[1..], response(&compiled, Ok(4095))),
        ];
        for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
            // The retained default-budget red is not hidden: the reference
            // cumulatively charges value elements; SSA charges live values.
            // This diagnostic32M allowance is not a default/product profile.
            let limits = match engine {
                ReplayEngine::Reference => {
                    MachineLimits::generous().with_value_elements(32_000_000)
                }
                ReplayEngine::Ssa => MachineLimits::generous(),
            };
            assert_writes(
                observe(&source, target, engine, 1, &bytes, host.clone(), limits),
                true,
                &host,
                &bytes,
            );
        }
    }
}

#[test]
fn reference_default_long_suffix_budget_stops_before_the_second_write() {
    let source = source();
    let mut bytes = vec![b'A'; 4096];
    bytes[4095] = b'Z';
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                .unwrap();
        let host = vec![
            write(0, 1, &bytes, response(&compiled, Ok(1))),
            write(1, 1, &bytes[1..], response(&compiled, Ok(4095))),
        ];
        let observed = observe(
            &source,
            target,
            ReplayEngine::Reference,
            1,
            &bytes,
            host.clone(),
            MachineLimits::generous(),
        );
        assert!(!observed.complete());
        assert_eq!(observed.invalid(), None);
        assert_eq!(
            observed.limit(),
            Some(anvl_runtime::EvaluationLimit::ValueElements)
        );
        assert_eq!(observed.host_events().len(), 1);
        assert_eq!(observed.host_events()[0].request(), host[0].request());
    }
}

#[test]
#[ignore = "isolated long-suffix budget/allocation investigation; not a production profile"]
fn measure_long_suffix_replay_profiles() {
    allocation::self_check();
    let source = source();
    let mut bytes = vec![b'A'; 4096];
    bytes[4095] = b'Z';
    println!("target,engine,element_limit,status,events,ns,requested_bytes,peak_delta_bytes");
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, CompilationLimits::default())
                .unwrap();
        let host = vec![
            write(0, 1, &bytes, response(&compiled, Ok(1))),
            write(1, 1, &bytes[1..], response(&compiled, Ok(4095))),
        ];
        let width = if target == TargetPointerWidth::W32 {
            IntegerWidth::Pointer32
        } else {
            IntegerWidth::Pointer64
        };
        for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
            for elements in [1_000_000, 8_000_000, 32_000_000] {
                // Whole replay API including compilation/admission and argument
                // preparation. Instrumented requested heap, not execution-only/RSS.
                let base = allocation::reset();
                let started = std::time::Instant::now();
                let result = replay_log_stream_source(
                    source.as_bytes(),
                    target,
                    vec![
                        unsigned(IntegerWidth::W8, 1),
                        padded(&bytes),
                        unsigned(width, 4096),
                    ],
                    host.clone(),
                    engine,
                    CompilationLimits::default(),
                    MachineLimits::generous().with_value_elements(elements),
                    &mut budget(),
                    &mut budget(),
                )
                .unwrap();
                let nanos = started.elapsed().as_nanos();
                let memory = allocation::requests_and_peak(base);
                // Exercise the shared counter's consuming-operation path, not
                // signed subtraction of live allocations freed during replay.
                let _live = allocation::live();
                let observed = match result {
                    StructurallyValidatedOutput::Complete(output) => output.into_observation(),
                    StructurallyValidatedOutput::Stopped(observed) => observed,
                };
                println!(
                    "{target:?},{engine:?},{elements},{:?},{},{nanos},{},{}",
                    observed.limit(),
                    observed.host_events().len(),
                    memory[0],
                    memory[1]
                );
                assert_eq!(observed.invalid(), None);
                if observed.complete() {
                    assert_writes(observed, true, &host, &bytes);
                } else {
                    assert!(observed.limit().is_some());
                    assert_ne!(
                        elements, 32_000_000,
                        "diagnostic ceiling still insufficient"
                    );
                }
            }
        }
    }
}
