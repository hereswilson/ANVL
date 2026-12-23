use anvl_elaborate::{
    CheckedCompilationError, SourceExecutionError, compile_log_stream_source,
    execute_log_stream_source_with_shared as execute,
};
use anvl_elaborate::{
    Compilation, CompilationLimits, ReplayEngine, compile_log_stream_source_with_shared as compile,
    replay_log_stream_source_with_shared as replay,
};
use anvl_resolve::LogStreamOperation;
use anvl_runtime::{
    HostResponse, HostTranscriptEntry, IntegerWidth, MachineLimits, Outcome, RuntimeValue,
    StructurallyValidatedOutput, TargetPointerWidth,
};
use anvl_runtime::{
    InvalidInput, LiveOutputState, ReferenceCostPolicy, TypedInputError, TypedOutcome,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_semantic::{AdmissionError, AdmissionLimit};
use anvl_type::{CanonicalType, CheckedDeclarationPayload, CheckedDeclarationShape};

const APP: &[u8] = b"module main;
    use shared::{DecimalState, decimal_begin, decimal_push};
    use log_stream::{flush, FlushResult};
    fn main() -> u64 !{io, panic} {
        let tens: DecimalState = decimal_push(decimal_begin(), 52_u8, 42_u64);
        let answer = decimal_push(tens, 50_u8, 42_u64);
        if !answer.valid || !answer.seen { return 0_u64; };
        match flush(1_u8) { FlushResult::Done => answer.value, _ => 1_u64, }
    }";

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}

fn answer() -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W64,
        value: 42,
    }
}

fn flush_done(compiled: &Compilation) -> HostTranscriptEntry {
    // Only the nominal type identity comes from the authenticated catalog.
    let context = compiled.semantic.nominal_context().unwrap();
    let (_, CanonicalType::Function { result, .. }) = context
        .log_stream_function(LogStreamOperation::Flush)
        .unwrap()
    else {
        panic!("flush signature")
    };
    let CanonicalType::Nominal { symbol, .. } = result.as_ref() else {
        panic!("flush result")
    };
    HostTranscriptEntry::new(
        0,
        "log-stream-0.1",
        "flush",
        [RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 1,
        }],
        HostResponse::Value(RuntimeValue::Variant {
            definition: context.declaration(symbol).unwrap().subject().clone(),
            variant_ordinal: 0,
            payload: None,
        }),
    )
}

#[test]
fn imported_decimal_replays_one_authenticated_flush() {
    use anvl_elaborate::PreparedLogStreamReplay;
    use anvl_runtime::OutputValidationError;

    let capped = |nodes| AdmissionBudget::new(AdmissionLimits::new(nodes, 10_000, 128).unwrap());
    let exhausted = AdmissionError::Limit(AdmissionLimit::Nodes);
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let prepared = PreparedLogStreamReplay::compile(APP, target, CompilationLimits::default())
            .expect("shared import");
        let flush = flush_done(prepared.compilation());
        let mut observations = Vec::new();
        for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
            let mut input = budget();
            let mut output = budget();
            let result = replay(
                APP,
                target,
                vec![],
                vec![flush.clone()],
                engine,
                CompilationLimits::default(),
                MachineLimits::generous(),
                &mut input,
                &mut output,
            )
            .unwrap();
            let StructurallyValidatedOutput::Complete(cold) = result else {
                panic!("incomplete replay")
            };
            let observed = cold.into_observation();
            assert!(observed.complete());
            assert_eq!(observed.outcome(), Some(&Outcome::Return(answer())));
            assert!(observed.inout_outputs().is_empty());
            assert_eq!(observed.host_events().len(), 1);
            assert_eq!(observed.host_events()[0].request(), flush.request());
            let HostResponse::Value(done) = flush.response();
            assert_eq!(observed.host_events()[0].response(), done);
            let charges = (input.nodes_used(), output.nodes_used());
            assert!(charges.0 > 1 && charges.1 > 1);
            let run = |entry: HostTranscriptEntry, nodes, out_nodes| {
                let mut input = capped(nodes);
                let mut output = capped(out_nodes);
                let result = prepared.replay(
                    vec![],
                    vec![entry],
                    engine,
                    MachineLimits::generous(),
                    &mut input,
                    &mut output,
                );
                (result, (input.nodes_used(), output.nodes_used()))
            };
            let valid = || {
                let (result, used) = run(flush.clone(), charges.0, charges.1);
                let StructurallyValidatedOutput::Complete(result) = result.unwrap() else {
                    panic!("incomplete prepared flush")
                };
                assert_eq!(result.into_observation(), observed);
                assert_eq!(used, charges);
            };
            valid();
            let entry = |ordinal, response| {
                HostTranscriptEntry::new(
                    ordinal,
                    "log-stream-0.1",
                    "flush",
                    flush.request().arguments().to_vec(),
                    HostResponse::Value(response),
                )
            };
            assert!(matches!(
                run(entry(1, done.clone()), charges.0, charges.1),
                (
                    Err(SourceExecutionError::Input(TypedInputError::Invalid(
                        InvalidInput::HostOrdinal
                    ))),
                    (_, 0)
                )
            ));
            assert!(matches!(
                run(flush.clone(), 1, charges.1),
                (Err(SourceExecutionError::Compilation(CheckedCompilationError::Link(
                    anvl_ssa::LoweringError::Admission(reason)
                ))), (1, 0)) if reason == exhausted
            ));
            assert!(matches!(
                run(flush.clone(), charges.0 - 1, charges.1),
                (Err(SourceExecutionError::Input(TypedInputError::Admission(reason))), (used, 0))
                    if reason == exhausted && used == charges.0 - 1
            ));
            let (result, used) = run(flush.clone(), charges.0, charges.1 - 1);
            let Err(SourceExecutionError::Output(failure)) = result else {
                panic!("expected exhausted output validation")
            };
            assert_eq!(failure.reason, OutputValidationError::Admission(exhausted));
            assert_eq!(failure.observation, observed);
            assert_eq!(used, (charges.0, charges.1 - 1));

            let failed = failed_flush(prepared.compilation());
            let (result, _) = run(entry(0, failed.clone()), 100_000, 100_000);
            let StructurallyValidatedOutput::Complete(result) = result.unwrap() else {
                panic!("incomplete failed flush")
            };
            let changed = result.into_observation();
            assert!(changed.complete());
            assert_eq!(
                changed.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W64,
                    value: 1,
                }))
            );
            assert!(changed.inout_outputs().is_empty());
            assert_eq!(changed.host_events().len(), 1);
            assert_eq!(changed.host_events()[0].request(), flush.request());
            assert_eq!(changed.host_events()[0].response(), &failed);
            valid();
            observations.push(observed);
        }
        assert_eq!(observations[0], observations[1]);
    }
}

// Published FlushResult::Failed(IoFailure::Failed). Only identities come from the catalog.
fn failed_flush(compiled: &Compilation) -> RuntimeValue {
    let context = compiled.semantic.nominal_context().unwrap();
    let (_, CanonicalType::Function { result, .. }) = context
        .log_stream_function(LogStreamOperation::Flush)
        .unwrap()
    else {
        panic!("flush signature")
    };
    let CanonicalType::Nominal { symbol, .. } = result.as_ref() else {
        panic!("flush result")
    };
    let declaration = context.declaration(symbol).unwrap();
    let CheckedDeclarationShape::Enum(variants) = declaration.shape() else {
        panic!("flush variants")
    };
    let CheckedDeclarationPayload::Tuple(fields) = &variants[1].1 else {
        panic!("Failed payload")
    };
    let CanonicalType::Nominal { symbol, .. } = &fields[0] else {
        panic!("IoFailure")
    };
    RuntimeValue::Variant {
        definition: declaration.subject().clone(),
        variant_ordinal: 1,
        payload: Some(Box::new(RuntimeValue::Variant {
            definition: context.declaration(symbol).unwrap().subject().clone(),
            variant_ordinal: 2,
            payload: None,
        })),
    }
}

#[test]
fn live_shared_decimal_checks_grant_and_admission_before_dispatch() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile(APP, target, CompilationLimits::default()).unwrap();
        let flush = flush_done(&compiled);
        let mut calls = 0;
        #[expect(
            clippy::result_large_err,
            reason = "match the exact execution errors in this test"
        )]
        let mut run = |grant: &str, admission: &mut AdmissionBudget| {
            execute(
                APP,
                target,
                vec![],
                grant,
                &mut |request, _| {
                    calls += 1;
                    assert_eq!(request, flush.request());
                    Ok(flush.response().clone())
                },
                CompilationLimits::default(),
                MachineLimits::generous(),
                admission,
                &mut budget(),
                ReferenceCostPolicy::ElementChargeV2,
            )
        };
        assert!(matches!(
            run("log-stream-0.2", &mut budget()),
            Err(SourceExecutionError::Input(TypedInputError::Invalid(
                InvalidInput::HostRequestMismatch
            )))
        ));
        let mut tiny = AdmissionBudget::new(AdmissionLimits::new(1, 10_000, 128).unwrap());
        assert!(matches!(
            run("log-stream-0.1", &mut tiny),
            Err(SourceExecutionError::Compilation(
                CheckedCompilationError::Link(anvl_ssa::LoweringError::Admission(
                    AdmissionError::Limit(AdmissionLimit::Nodes)
                ))
            ))
        ));
        let live = run("log-stream-0.1", &mut budget()).unwrap();
        assert_eq!(calls, 1);
        assert_eq!(live.dispatched_calls(), 1);
        assert!(live.boundary_failure().is_none());
        let LiveOutputState::Complete {
            outcome: TypedOutcome::Return(value),
            inout,
        } = live.output().state()
        else {
            panic!("expected admitted return")
        };
        assert!(inout.is_empty());
        assert_eq!(value.payload(), &answer());
    }
}

#[test]
fn shared_sources_are_explicit_and_charged_together() {
    const SHARED: &[u8] = include_bytes!("../../../examples/log-analysis/shared/shared.anvl");
    let target = TargetPointerWidth::W64;
    let limits = CompilationLimits::default();
    let unresolved = "source name resolution rejected the program";
    assert_eq!(
        compile_log_stream_source(APP, target, limits)
            .err()
            .as_deref(),
        Some(unresolved)
    );
    assert_eq!(
        compile(
            b"module main; use other::decimal_push; fn main() -> u8 !{} { 0_u8 }",
            target,
            limits
        )
        .err()
        .as_deref(),
        Some(unresolved)
    );
    assert_eq!(
        compile(
            b"module main; use shared::decimal_begin as main;",
            target,
            limits
        )
        .err()
        .as_deref(),
        Some("program must define fn main")
    );
    let exact = APP.len() + SHARED.len();
    let sized = |max_source_bytes| CompilationLimits {
        max_source_bytes,
        ..limits
    };
    compile(APP, target, sized(exact)).expect("aggregate source boundary");
    assert_eq!(
        compile(APP, target, sized(exact - 1)).err(),
        Some(format!("main and shared exceed {} source bytes", exact - 1))
    );
    // Resolve also charges package IDs and module paths (11+13+33),
    // the authenticated types (300) and their catalog (1068).
    let total = exact + 11 + 13 + 33 + 300 + 1068;
    let resolved = |max_resolution_input_bytes| CompilationLimits {
        max_resolution_input_bytes,
        ..limits
    };
    compile(APP, target, resolved(total)).expect("full resolution boundary");
    assert_eq!(
        compile(APP, target, resolved(total - 1)).err().as_deref(),
        Some("LimitExceeded(InputBytes)")
    );
    // Four catalog enums, three operations, seven shared items and main.
    let declarations = |max_declarations| CompilationLimits {
        max_declarations,
        ..limits
    };
    let expanded = compile(APP, target, declarations(15)).expect("all declarations fit");
    assert_eq!(expanded.graph.definitions().len(), 6);
    for limit in [14, 13, 12] {
        assert_eq!(
            compile(APP, target, declarations(limit)).err().as_deref(),
            Some("LimitExceeded(Declarations)")
        );
    }

    // The original authenticated route still fits seven catalog items plus six local ones.
    let original = b"module main;
        struct Left { x: u8, }
        struct Right { x: u8, }
        fn first() -> u8 !{} { 42_u8 }
        fn second() -> u8 !{} { first() }
        fn third() -> u8 !{} { second() }
        fn main() -> u8 !{} { third() }";
    let prior = compile_log_stream_source(original, target, declarations(13))
        .expect("original declaration boundary");
    assert_eq!(prior.graph.definitions().len(), 4);
    assert_eq!(
        compile_log_stream_source(original, target, declarations(12))
            .err()
            .as_deref(),
        Some("LimitExceeded(Declarations)")
    );
}
