//! Decision0046 literal source-call witnesses. Replay is not live I/O authority.
use anvl_elaborate::{Compilation, CompilationLimits, compile_log_stream_source, compile_source};
use anvl_runtime::{
    HostResponse, HostTranscriptEntry, IntegerWidth, Interpreter, MachineInput, MachineLimits,
    Outcome, RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_elaborate::{ReplayEngine, SourceExecutionError, replay_log_stream_flush_source};
use anvl_runtime::{StructurallyValidatedOutput, TypedInputError};

const FLUSH: &[u8] = b"module main; use log_stream::flush as finish; use log_stream::FlushResult; fn main() -> FlushResult !{io} { finish(1_u8) }";

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}
fn byte(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width: IntegerWidth::W8, value }
}
fn nominal(compiled: &Compilation, name: &str, ordinal: u32, payload: Option<RuntimeValue>) -> RuntimeValue {
    // Only nominal identity comes from compilation; constructor ordinals and
    // payload layout are independently fixed by the approved published types.
    let context = compiled.semantic.nominal_context().unwrap();
    use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
    use anvl_syntax::{SourceText, LexLimits, ParseLimits, TreeLimits, lex, parse};
    let source = SourceText::new(include_bytes!("../../../examples/log-analysis/log-stream-0.1/types.anvl").to_vec());
    let tokens = lex(&source, LexLimits::new(4096)).unwrap();
    let parsed = parse(&source, &tokens, ParseLimits::new(4096,4096,128,TreeLimits::new(4096,4096,128))).unwrap();
    let resolved = resolve_graph(&[ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &parsed)], ResolveLimits::new(1,16,0,4096,16,4096)).unwrap();
    let symbol = resolved.module("pkg:anvl-log-stream-0.1", "log_stream").unwrap().symbol(name).unwrap().id();
    RuntimeValue::Variant {
        definition: context.declaration(symbol).expect("published nominal").subject().clone(),
        variant_ordinal: ordinal,
        payload: payload.map(Box::new),
    }
}
fn run(compiled: Compilation, host: Vec<HostTranscriptEntry>) -> [anvl_runtime::SemanticObservation; 2] {
    let mut admission = budget();
    let program = compiled.program.admit(&mut admission).unwrap();
    let context = program.nominal_context().unwrap();
    let input = MachineInput::from_typed(vec![], [], host, MachineLimits::generous(), context,
        program.entry(), program.target_pointer_width(), &mut admission).unwrap();
    [
        Interpreter::new_with_admitted_input(&compiled.graph, input.clone()).unwrap().run().into_semantic_observation(),
        SsaInterpreter::new_with_admitted_input(&program, input).unwrap().run(),
    ]
}

#[test]
fn aliased_flush_done_and_all_failures_have_literal_results_and_one_exact_event() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for failure in [None, Some(0), Some(1), Some(2)] {
            let compiled = compile_log_stream_source(FLUSH, target, CompilationLimits::default()).unwrap();
            assert_eq!(compiled.graph.definitions().len(), 1, "bodyless library declarations are not executable definitions");
            let response = match failure {
                None => nominal(&compiled, "FlushResult", 0, None),
                Some(ordinal) => nominal(&compiled, "FlushResult", 1,
                    Some(nominal(&compiled, "IoFailure", ordinal, None))),
            };
            let transcript = HostTranscriptEntry::new(0, "log-stream-0.1", "flush", [byte(1)], HostResponse::Value(response.clone()));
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
        let compiled = compile_log_stream_source(source, target, CompilationLimits::default()).unwrap();
        assert!(compiled.graph.nodes().iter().all(|node| !matches!(node.operation(), SemanticOp::HostCall { .. })));
        for observed in run(compiled, vec![]) {
            assert_eq!(observed.outcome(), Some(&Outcome::Return(byte(2))));
            assert!(observed.host_events().is_empty());
        }
    }
}

#[test]
fn pure_route_and_pure_caller_do_not_gain_io() {
    assert!(compile_source(FLUSH, TargetPointerWidth::W64).is_err());
    let pure = String::from_utf8(FLUSH.to_vec()).unwrap().replace("!{io}", "!{}");
    let error = compile_log_stream_source(pure.as_bytes(), TargetPointerWidth::W64, CompilationLimits::default()).err().unwrap();
    assert!(error.contains("E5001"), "must reject the missing effect, not setup: {error}");
}

fn replay(source: &[u8], target: TargetPointerWidth, engine: ReplayEngine, host: Vec<HostTranscriptEntry>) -> Result<StructurallyValidatedOutput, SourceExecutionError> {
    replay_log_stream_flush_source(source, target, host, engine, CompilationLimits::default(), MachineLimits::generous(), &mut budget(), &mut budget())
}

#[test]
fn discarded_malformed_first_response_rejects_before_replay_not_just_at_return() {
    let source = b"module main; use log_stream::flush as finish; fn main() -> u8 !{io} { finish(1_u8); finish(2_u8); 7_u8 }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_log_stream_source(source, target, CompilationLimits::default()).unwrap();
        let done = nominal(&compiled, "FlushResult", 0, None);
        let malformed = [
            byte(7),
            nominal(&compiled, "WriteResult", 0, Some(RuntimeValue::Unsigned { width: IntegerWidth::W32, value: 1 })),
            nominal(&compiled, "FlushResult", 2, None),
            nominal(&compiled, "FlushResult", 0, Some(byte(1))),
            nominal(&compiled, "FlushResult", 1, None),
            nominal(&compiled, "FlushResult", 1, Some(byte(1))),
            nominal(&compiled, "FlushResult", 1, Some(nominal(&compiled, "IoFailure", 3, None))),
            nominal(&compiled, "FlushResult", 1, Some(RuntimeValue::Tuple(vec![nominal(&compiled, "IoFailure", 0, None)].into()))),
        ];
        for bad in malformed {
            for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
                let result = replay(source, target, engine, vec![
                    HostTranscriptEntry::new(0, "log-stream-0.1", "flush", [byte(1)], HostResponse::Value(bad.clone())),
                    HostTranscriptEntry::new(1, "log-stream-0.1", "flush", [byte(2)], HostResponse::Value(done.clone())),
                ]);
                assert!(matches!(result, Err(SourceExecutionError::Input(TypedInputError::Admission(_)))), "must fail admission before either host event: {result:?}");
            }
        }
    }
}
