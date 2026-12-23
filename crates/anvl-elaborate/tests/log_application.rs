//! Real source controller through bounded replay; not live CLI qualification.
use anvl_elaborate::{
    Compilation, CompilationLimits, ElaborationLimits, PreparedLogStreamReplay, ReplayEngine,
    compile_log_stream_source, compile_log_stream_source_with_shared, replay_log_stream_source,
    replay_log_stream_source_with_shared,
};
use anvl_resolve::LogStreamOperation;
use anvl_runtime::{
    HostResponse, HostTranscriptEntry, IntegerWidth, MachineLimits, Outcome, RuntimeValue,
    StructurallyValidatedOutput, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use anvl_type::{CanonicalType, CheckedDeclarationPayload, CheckedDeclarationShape};
use std::time::Instant;

#[path = "support/application_widths.rs"]
mod application_widths;

#[path = "../examples/support/admission_alloc.rs"]
mod allocation;

#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

fn source() -> String {
    source_with_entry(
        "run_log(false,65536_usize,32_usize,256_usize,4096_usize,0_u8,[0_u8;256],0_usize,false)",
    )
}

#[path = "../../../examples/log-analysis/controller_source.rs"]
mod controller;

fn source_with_entry(entry: &str) -> String {
    format!(
        "{}\nfn main() -> u8 !{{io, panic}} {{ {entry} }}",
        controller::controller_source().unwrap(),
    )
}

fn compilation_limits() -> CompilationLimits {
    // Existing whole-kernel diagnostic profile; shared defaults unchanged.
    CompilationLimits {
        max_source_bytes: 131_072,
        max_declarations: 128,
        max_resolution_input_bytes: 131_072,
        type_check: anvl_type::TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 262_144)
            .unwrap(),
        semantic: SemanticLimits::new(
            128, 8192, 8192, 131_072, 8192, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512,
            524_288,
        )
        .unwrap(),
        elaboration: ElaborationLimits::new(64, 8192, 128),
        ..CompilationLimits::default()
    }
}

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(16_000_000, 10_000, 128).unwrap())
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

// Literal operations, response ordinals, output and counts come from the
// Decision0046 contract, not from the controller or another engine's output.
enum Step<'a> {
    Read(Option<&'a [u8]>),
    ReadFailed(u32),
    Write(u8, &'a [u8], u32),
    WriteFailed(u8, &'a [u8], u32),
    Flush(u8),
    FlushFailed(u8, u32),
}

fn failure(compiled: &Compilation, kind: u32) -> RuntimeValue {
    let context = compiled.semantic.nominal_context().unwrap();
    let (_, CanonicalType::Function { result, .. }) = context
        .log_stream_function(LogStreamOperation::ReadChunk)
        .unwrap()
    else {
        panic!("read signature")
    };
    let CanonicalType::Nominal { symbol, .. } = result.as_ref() else {
        panic!("read result")
    };
    let CheckedDeclarationShape::Enum(variants) = context.declaration(symbol).unwrap().shape()
    else {
        panic!("read variants")
    };
    let CheckedDeclarationPayload::Tuple(fields) = &variants[2].1 else {
        panic!("Failed payload")
    };
    let CanonicalType::Nominal { symbol, .. } = &fields[0] else {
        panic!("IoFailure")
    };
    RuntimeValue::Variant {
        definition: context.declaration(symbol).unwrap().subject().clone(),
        variant_ordinal: kind,
        payload: None,
    }
}

fn transcript(compiled: &Compilation, steps: &[Step<'_>]) -> Vec<HostTranscriptEntry> {
    let context = compiled.semantic.nominal_context().unwrap();
    steps
        .iter()
        .enumerate()
        .map(|(ordinal, step)| {
            let (operation, name, arguments, variant_ordinal, payload) = match step {
                Step::Read(bytes) => (
                    LogStreamOperation::ReadChunk,
                    "read_chunk",
                    vec![unsigned(IntegerWidth::W32, 4096)],
                    if bytes.is_some() { 0 } else { 1 },
                    bytes.map(|bytes| {
                        RuntimeValue::Tuple(
                            vec![
                                unsigned(IntegerWidth::W32, bytes.len() as u128),
                                padded(bytes),
                            ]
                            .into(),
                        )
                    }),
                ),
                Step::ReadFailed(kind) => (
                    LogStreamOperation::ReadChunk,
                    "read_chunk",
                    vec![unsigned(IntegerWidth::W32, 4096)],
                    2,
                    Some(failure(compiled, *kind)),
                ),
                Step::Write(channel, bytes, accepted) => (
                    LogStreamOperation::WriteChunk,
                    "write_chunk",
                    vec![
                        unsigned(IntegerWidth::W8, u128::from(*channel)),
                        padded(bytes),
                        unsigned(IntegerWidth::W32, bytes.len() as u128),
                    ],
                    0,
                    Some(unsigned(IntegerWidth::W32, u128::from(*accepted))),
                ),
                Step::WriteFailed(channel, bytes, kind) => (
                    LogStreamOperation::WriteChunk,
                    "write_chunk",
                    vec![
                        unsigned(IntegerWidth::W8, u128::from(*channel)),
                        padded(bytes),
                        unsigned(IntegerWidth::W32, bytes.len() as u128),
                    ],
                    1,
                    Some(failure(compiled, *kind)),
                ),
                Step::Flush(channel) => (
                    LogStreamOperation::Flush,
                    "flush",
                    vec![unsigned(IntegerWidth::W8, u128::from(*channel))],
                    0,
                    None,
                ),
                Step::FlushFailed(channel, kind) => (
                    LogStreamOperation::Flush,
                    "flush",
                    vec![unsigned(IntegerWidth::W8, u128::from(*channel))],
                    1,
                    Some(failure(compiled, *kind)),
                ),
            };
            let (_, CanonicalType::Function { result, .. }) =
                context.log_stream_function(operation).unwrap()
            else {
                panic!("published host signature")
            };
            let CanonicalType::Nominal { symbol, .. } = result.as_ref() else {
                panic!("published result")
            };
            HostTranscriptEntry::new(
                ordinal as u64,
                "log-stream-0.1",
                name,
                arguments,
                HostResponse::Value(RuntimeValue::Variant {
                    definition: context.declaration(symbol).unwrap().subject().clone(),
                    variant_ordinal,
                    payload: payload.map(Box::new),
                }),
            )
        })
        .collect()
}

enum ReplayCase {
    Controller,
    Warmup,
    MeasuredController,
    SeededIndex,
}

fn check(source: &str, steps: &[Step<'_>], code: u8, stdout: &[u8], stderr: &[u8]) {
    check_case(source, steps, code, stdout, stderr, ReplayCase::Controller);
}

fn check_case(
    source: &str,
    steps: &[Step<'_>],
    code: u8,
    stdout: &[u8],
    stderr: &[u8],
    case: ReplayCase,
) {
    // The isolated index witnesses extract declarations with no shared imports.
    let compile = match case {
        ReplayCase::SeededIndex => compile_log_stream_source,
        _ => compile_log_stream_source_with_shared,
    };
    let replay = match case {
        ReplayCase::SeededIndex => replay_log_stream_source,
        _ => replay_log_stream_source_with_shared,
    };
    let measured = matches!(case, ReplayCase::MeasuredController);
    let (targets, engines) = application_widths::replays(matches!(case, ReplayCase::Controller));
    for &target in targets {
        let base = if measured { allocation::reset() } else { 0 };
        let started = Instant::now();
        let prepared = matches!(case, ReplayCase::Controller).then(|| {
            PreparedLogStreamReplay::compile(source.as_bytes(), target, compilation_limits())
                .unwrap()
        });
        let cold_compiled;
        let compiled = if let Some(prepared) = &prepared {
            prepared.compilation()
        } else {
            cold_compiled = compile(source.as_bytes(), target, compilation_limits()).unwrap();
            &cold_compiled
        };
        if measured {
            let ns = started.elapsed().as_nanos();
            let memory = allocation::requests_and_peak(base);
            println!(
                "MEASURE,{target:?},compile,{ns},{},{},source_bytes={},shared_source_bytes={},semantic_nodes={},executable_nodes={},ssa_instructions={}",
                memory[0],
                memory[1],
                source.len(),
                include_bytes!("../../../examples/log-analysis/shared/shared.anvl").len(),
                compiled.semantic.nodes().len(),
                compiled.graph.nodes().len(),
                compiled
                    .program
                    .functions()
                    .iter()
                    .flat_map(|f| f.function().blocks_ref())
                    .map(|b| b.instructions().len())
                    .sum::<usize>()
            );
        }
        let host = transcript(compiled, steps);
        for &engine in engines {
            // Reuse the prior three-line composition diagnostic allowances.
            // Reference counts cumulative elements; SSA counts live elements.
            // This does NOT qualify a stable application resource profile.
            let elements = match engine {
                ReplayEngine::Reference => 256_000_000,
                ReplayEngine::Ssa => 32_000_000,
            };
            let base = if measured { allocation::reset() } else { 0 };
            let started = Instant::now();
            let limits = MachineLimits::generous()
                .with_value_elements(elements)
                .with_value_bytes(1_073_741_824);
            let result = if let Some(prepared) = &prepared {
                prepared.replay(
                    vec![],
                    host.clone(),
                    engine,
                    limits,
                    &mut budget(),
                    &mut budget(),
                )
            } else {
                replay(
                    source.as_bytes(),
                    target,
                    vec![],
                    host.clone(),
                    engine,
                    compilation_limits(),
                    limits,
                    &mut budget(),
                    &mut budget(),
                )
            }
            .unwrap();
            if measured {
                let ns = started.elapsed().as_nanos();
                let memory = allocation::requests_and_peak(base);
                println!(
                    "MEASURE,{target:?},{engine:?}_compile_admit_replay_validate,{ns},{},{},live_delta={}",
                    memory[0],
                    memory[1],
                    allocation::live() as i128 - base as i128
                );
            }
            let observed = match result {
                StructurallyValidatedOutput::Complete(output) => output.into_observation(),
                StructurallyValidatedOutput::Stopped(output) => output,
            };
            assert!(
                observed.complete(),
                "{target:?}/{engine:?}: invalid={:?}, limit={:?}, events={}",
                observed.invalid(),
                observed.limit(),
                observed.host_events().len()
            );
            assert_eq!(
                observed.outcome(),
                Some(&Outcome::Return(unsigned(
                    IntegerWidth::W8,
                    u128::from(code)
                )))
            );
            assert!(observed.inout_outputs().is_empty());
            assert!(observed.allocation_events().is_empty());
            assert_eq!(observed.host_events().len(), steps.len());
            let mut committed = [Vec::new(), Vec::new()];
            for (event, expected) in observed.host_events().iter().zip(&host) {
                assert!(
                    event.request() == expected.request(),
                    "complete request differs"
                );
                let HostResponse::Value(response) = expected.response();
                assert_eq!(event.response(), response);
                if event.request().operation() == "write_chunk" {
                    let RuntimeValue::Unsigned { value: channel, .. } =
                        &event.request().arguments()[0]
                    else {
                        panic!("channel")
                    };
                    let RuntimeValue::Array(bytes) = &event.request().arguments()[1] else {
                        panic!("buffer")
                    };
                    let RuntimeValue::Variant {
                        variant_ordinal: 0,
                        payload: Some(count),
                        ..
                    } = event.response()
                    else {
                        continue;
                    };
                    let RuntimeValue::Unsigned { value: count, .. } = count.as_ref() else {
                        panic!("accepted")
                    };
                    for byte in &bytes[..usize::try_from(*count).unwrap()] {
                        let RuntimeValue::Unsigned { value, .. } = byte else {
                            panic!("byte")
                        };
                        committed[usize::try_from(*channel).unwrap() - 1]
                            .push(u8::try_from(*value).unwrap());
                    }
                }
            }
            // Independent complete byte literals, not reconstructed expected events.
            assert_eq!(committed[0], stdout);
            assert_eq!(committed[1], stderr);
        }
    }
}

#[test]
fn empty_input_requires_read_report_and_flush() {
    check(
        &source(),
        &[
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[]}\n",
        b"",
    );
}

#[test]
fn element_charging_flushes_thirty_records_without_rereading_the_group_table() {
    // One chunk, one group. A redundant render after the closing bytes used
    // to exhaust the worker's element allowance before the mandatory flush.
    let input = b"{\"service\":\"api\",\"level\":\"info\",\"duration_ms\":1}\n".repeat(30);
    let row = br#"{"service":"api","count":30,"duration_sum_ms":30,"duration_max_ms":1}"#;
    check_element_charged_run(
        0,
        &[
            Step::Read(Some(&input)),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 69),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
    );
}

#[test]
fn ordinary_records_fit_without_rescanning_unrelated_keys() {
    // The same bounded profile used to stop before the end of this one chunk.
    let input = b"{\"service\":\"api\",\"level\":\"info\",\"duration_ms\":1}\n".repeat(48);
    let row = br#"{"service":"api","count":48,"duration_sum_ms":48,"duration_max_ms":1}"#;
    check_element_charged_run(
        0,
        &[
            Step::Read(Some(&input)),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 69),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
    );
}

#[test]
fn full_length_service_names_group_across_raw_and_escaped_spellings() {
    check_full_service(&"a".repeat(256), &format!("{}\\u0061", "a".repeat(255)));
    check_full_service(&"é".repeat(128), &format!("{}\\u00e9", "é".repeat(127)));
}

fn check_full_service(name: &str, alternative: &str) {
    let input = format!("{{\"service\":\"{name}\",\"level\":\"info\",\"duration_ms\":1}}\n");
    let escaped = input.replacen(name, alternative, 1);
    let data = input.repeat(7) + &escaped;
    let row =
        format!(r#"{{"service":"{name}","count":8,"duration_sum_ms":8,"duration_max_ms":1}}"#);
    check_element_charged_run(
        0,
        &[
            Step::Read(Some(data.as_bytes())),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row.as_bytes(), 320),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
    );
}

#[test]
fn element_charging_accepts_a_full_chunk_with_an_ordinary_json_string() {
    let mut input = br#"{"service":"api","level":"info","duration_ms":1,"ignored":""#.to_vec();
    input.resize(4094, b'x');
    input.extend_from_slice(b"\"}");
    let row = br#"{"service":"api","count":1,"duration_sum_ms":1,"duration_max_ms":1}"#;
    check_element_charged_run(
        0,
        &[
            Step::Read(Some(&input)),
            Step::Read(Some(b"\n")),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 67),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
    );

    // Escape the closing quote. Ignoring a field must not skip its validation.
    input[4093] = b'\\';
    check_element_charged_run(
        2,
        &[
            Step::Read(Some(&input)),
            Step::Read(Some(b"\n")),
            Step::Write(2, b"anvl-log: json line=1\n", 22),
            Step::Flush(2),
        ],
    );
}

#[test]
fn development_counts_128_records_across_a_chunk_boundary() {
    let input = b"{\"service\":\"api\",\"level\":\"info\",\"duration_ms\":1}\n".repeat(128);
    let row = br#"{"service":"api","count":128,"duration_sum_ms":128,"duration_max_ms":1}"#;
    check_element_charged_with_limits(
        0,
        &[
            Step::Read(Some(&input[..4096])),
            Step::Read(Some(&input[4096..])),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 71),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        MachineLimits::development(),
    );
}

fn check_element_charged_run(exit: u8, steps: &[Step<'_>]) {
    check_element_charged_with_limits(
        exit,
        steps,
        MachineLimits::generous()
            .with_value_elements(256_000_000)
            .with_value_bytes(1_073_741_824),
    );
}

fn check_element_charged_with_limits(exit: u8, steps: &[Step<'_>], limits: MachineLimits) {
    use anvl_runtime::{LiveOutputState, ReferenceCostPolicy, TypedOutcome};

    let source = source();
    let target = TargetPointerWidth::W64;
    let compiled =
        compile_log_stream_source_with_shared(source.as_bytes(), target, compilation_limits())
            .unwrap();
    let mut expected = transcript(&compiled, steps).into_iter();
    let result = anvl_elaborate::execute_log_stream_source_with_shared(
        source.as_bytes(),
        target,
        vec![],
        "log-stream-0.1",
        &mut |request, _| {
            let step = expected.next().expect("unexpected host call");
            assert_eq!(request, step.request());
            Ok(step.response().clone())
        },
        compilation_limits(),
        limits,
        &mut budget(),
        &mut budget(),
        ReferenceCostPolicy::ElementChargeV2,
    )
    .unwrap();
    assert!(result.boundary_failure().is_none());
    let LiveOutputState::Complete {
        outcome: TypedOutcome::Return(value),
        ..
    } = result.output().state()
    else {
        panic!("report did not complete: {:?}", result.output().state());
    };
    assert_eq!(value.payload(), &unsigned(IntegerWidth::W8, exit.into()));
    assert!(expected.next().is_none(), "missing output or flush");
}

#[test]
fn shared_duration_and_quoted_service_keep_json_and_table_bytes_distinct() {
    // Whitespace before the digit forces the full record parser.
    let input = br#"{"service":"a\u0000\t\u007f\u00e9\ud83c\udf3f","level":"info","duration_ms": 4294967295}
"#;
    let row = b"{\"service\":\"a\\u0000\\t\x7f\xc3\xa9\xf0\x9f\x8c\xbf\",\"count\":1,\"duration_sum_ms\":4294967295,\"duration_max_ms\":4294967295}";
    check(
        &source(),
        &[
            Step::Read(Some(input)),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 98),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[{\"service\":\"a\\u0000\\t\x7f\xc3\xa9\xf0\x9f\x8c\xbf\",\"count\":1,\"duration_sum_ms\":4294967295,\"duration_max_ms\":4294967295}]}\n",
        b"",
    );
    check(
        &source_with_entry(
            "run_log(true,65536_usize,32_usize,256_usize,4096_usize,0_u8,[0_u8;256],0_usize,false)",
        ),
        &[
            Step::Read(Some(input)),
            Step::Read(None),
            Step::Write(1, b"service\tcount\tduration_sum_ms\tduration_max_ms\n", 46),
            Step::Write(
                1,
                b"\"a\\u0000\\t\\u007f\\u00e9\\ud83c\\udf3f\"\t1\t4294967295\t4294967295\n",
                60,
            ),
            Step::Flush(1),
        ],
        0,
        b"service\tcount\tduration_sum_ms\tduration_max_ms\n\
          \"a\\u0000\\t\\u007f\\u00e9\\ud83c\\udf3f\"\t1\t4294967295\t4294967295\n",
        b"",
    );
}

#[test]
fn shared_duration_rejects_one_above_u32_before_filtering() {
    check(
        &source_with_entry(
            "run_log(false,65536_usize,32_usize,256_usize,4096_usize,3_u8,[0_u8;256],0_usize,false)",
        ),
        &[
            Step::Read(Some(
                b"{\"service\":\"x\",\"level\":\"info\",\"duration_ms\": 4294967296}\n",
            )),
            Step::Write(2, b"anvl-log: record line=1\n", 24),
            Step::Flush(2),
        ],
        2,
        b"",
        b"anvl-log: record line=1\n",
    );
}

#[test]
fn maximum_durations_sum_in_u64_across_split_reads_and_writes() {
    let row =
        br#"{"service":"api","count":2,"duration_sum_ms":8589934590,"duration_max_ms":4294967295}"#;
    check(
        &source(),
        &[
            Step::Read(Some(br#"{"service":"api","level":"info","duration_ms":42949"#)),
            Step::Read(Some(b"67295}\n{\"service\":\"api\",\"level\":\"info\",\"duration_ms\":4294967295}\n")),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 50),
            Step::Write(1, br#"34590,"duration_max_ms":4294967295}"#, 35),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[{\"service\":\"api\",\"count\":2,\"duration_sum_ms\":8589934590,\"duration_max_ms\":4294967295}]}\n",
        b"",
    );
}

#[test]
fn compact_rows_retry_only_the_unaccepted_batch_suffix() {
    let input = b"{\"service\":\"c\",\"level\":\"warn\",\"duration_ms\":12}\n\
                  {\"service\":\"a\",\"level\":\"info\",\"duration_ms\":2}\n\
                  {\"service\":\"b\",\"level\":\"error\",\"duration_ms\":0}\n";
    let first = br#"{"service":"a","count":1,"duration_sum_ms":2,"duration_max_ms":2}"#;
    let batch = br#",{"service":"b","count":1,"duration_sum_ms":0,"duration_max_ms":0},{"service":"c","count":1,"duration_sum_ms":12,"duration_max_ms":12}"#;
    // Accept the entire second row and the opening comma and brace of the third.
    let suffix = br#""service":"c","count":1,"duration_sum_ms":12,"duration_max_ms":12}"#;
    check(
        &source(),
        &[
            Step::Read(Some(input)),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, first, 65),
            Step::Write(1, batch, 68),
            Step::Write(1, suffix, 66),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[{\"service\":\"a\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2},\
          {\"service\":\"b\",\"count\":1,\"duration_sum_ms\":0,\"duration_max_ms\":0},\
          {\"service\":\"c\",\"count\":1,\"duration_sum_ms\":12,\"duration_max_ms\":12}]}\n",
        b"",
    );
    check(
        &source(),
        &[
            Step::Read(Some(input)),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, first, 65),
            Step::Write(1, batch, 68),
            Step::WriteFailed(1, suffix, 2),
            Step::Write(2, b"anvl-log: io line=3\n", 20),
            Step::Flush(2),
        ],
        4,
        b"{\"groups\":[{\"service\":\"a\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2},\
          {\"service\":\"b\",\"count\":1,\"duration_sum_ms\":0,\"duration_max_ms\":0},{",
        b"anvl-log: io line=3\n",
    );
}

#[test]
fn duration_whitespace_preserves_digits_framing_and_line_limits() {
    let program = source_with_entry(
        "run_log(false,50_usize,32_usize,256_usize,4096_usize,0_u8,[0_u8;256],0_usize,false)",
    );
    // The first body is exactly 50 bytes. Split the next two rows inside
    // whitespace and between CR and LF, respectively.
    let first = b"{\"service\":\"a\",\"level\":\"debug\",\"duration_ms\":12 \t}\n\
                  {\"service\":\"a\",\"level\":\"warn\",\"duration_ms\":3\t";
    let second = b" }\n{\"service\":\"a\",\"level\":\"info\",\"duration_ms\":0 \t}\r";
    let row = br#"{"service":"a","count":3,"duration_sum_ms":15,"duration_max_ms":12}"#;
    check(
        &program,
        &[
            Step::Read(Some(first)),
            Step::Read(Some(second)),
            Step::Read(Some(b"\n")),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 67),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[{\"service\":\"a\",\"count\":3,\"duration_sum_ms\":15,\"duration_max_ms\":12}]}\n",
        b"",
    );

    // Moving the 2 past the whitespace keeps the length but breaks JSON.
    check(
        &program,
        &[
            Step::Read(Some(
                b"{\"service\":\"a\",\"level\":\"debug\",\"duration_ms\":1 \t2}\n",
            )),
            Step::Write(2, b"anvl-log: json line=1\n", 22),
            Step::Flush(2),
        ],
        2,
        b"",
        b"anvl-log: json line=1\n",
    );

    // One more space inside the object exceeds the 50-byte limit.
    check(
        &program,
        &[
            Step::Read(Some(
                b"{\"service\":\"a\",\"level\":\"debug\",\"duration_ms\":12 \t }\n",
            )),
            Step::Write(2, b"anvl-log: line_limit line=1\n", 28),
            Step::Flush(2),
        ],
        5,
        b"",
        b"anvl-log: line_limit line=1\n",
    );
}

#[test]
fn pending_cr_prevents_compact_record_from_starting_a_new_line() {
    check(
        &source(),
        &[
            Step::Read(Some(b"\r")),
            Step::Read(Some(
                b"{\"service\":\"a\",\"level\":\"debug\",\"duration_ms\":2}\n",
            )),
            Step::Write(2, b"anvl-log: framing line=1\n", 25),
            Step::Flush(2),
        ],
        2,
        b"",
        b"anvl-log: framing line=1\n",
    );
}

#[test]
fn short_reads_crlf_and_final_unterminated_record_produce_one_sorted_report() {
    sorted_report_source(&source(), ReplayCase::Controller);
}

fn sorted_report_source(source: &str, case: ReplayCase) {
    check_case(source, &[
        Step::Read(Some(b"{\"service\":\"z\",\"level\":\"info\",\"duration_ms\":7}\r")),
        Step::Read(Some(b"\n{\"service\":\"a\",\"level\":\"warn\",\"duration_ms\":2}")),
        Step::Read(None),
        Step::Write(1, b"{\"groups\":[", 11),
        Step::Write(1, b"{\"service\":\"a\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2}", 65),
        Step::Write(1, b",{\"service\":\"z\",\"count\":1,\"duration_sum_ms\":7,\"duration_max_ms\":7}", 66),
        Step::Write(1, b"]}\n", 3),
        Step::Flush(1),
    ], 0, b"{\"groups\":[{\"service\":\"a\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2},{\"service\":\"z\",\"count\":1,\"duration_sum_ms\":7,\"duration_max_ms\":7}]}\n", b"", case);
}

#[test]
#[ignore = "isolated diagnostic measurement; one test thread; not live CLI or RSS"]
fn measure_complete_two_record_controller_replay() {
    allocation::self_check();
    // One warm-up plus one measured observation per engine/width. This finds
    // scale problems, not statistical performance or a stable resource profile.
    sorted_report_source(&source(), ReplayCase::Warmup);
    sorted_report_source(&source(), ReplayCase::MeasuredController);
}

#[test]
#[ignore = "isolated terminal-call allocation discriminator; not live CLI or RSS"]
fn measure_extra_terminal_render_controller_replay() {
    allocation::self_check();
    let original = source();
    let marker = "            let flushed = match flush(1_u8)";
    assert_eq!(original.matches(marker).count(), 1);
    let extra = "            let extra = render_batch(groups, order, used, inout output, inout report, human);\n            if extra.status != 0_u8 || extra.used != 0_usize { let failed = 1_u8 / 0_u8; };\n";
    let variant = original.replacen(marker, &format!("{extra}{marker}"), 1);
    // Literal transcript/output/exit and diagnostic budgets remain identical.
    // Terminal rendering must return no bytes; it may still copy call arguments.
    sorted_report_source(&variant, ReplayCase::Warmup);
    sorted_report_source(&variant, ReplayCase::MeasuredController);
}

#[test]
fn invalid_second_line_stops_before_more_reads_or_any_summary() {
    check(
        &source(),
        &[
            Step::Read(Some(
                b"{\"service\":\"a\",\"level\":\"info\",\"duration_ms\":2}\nnot json\n",
            )),
            Step::Write(2, b"anvl-log: json line=2\n", 22),
            Step::Flush(2),
        ],
        2,
        b"",
        b"anvl-log: json line=2\n",
    );
}

#[test]
fn read_failure_before_input_reports_zero_and_after_a_prefix_emits_no_summary() {
    check(
        &source(),
        &[
            Step::ReadFailed(0),
            Step::Write(2, b"anvl-log: io line=0\n", 20),
            Step::Flush(2),
        ],
        4,
        b"",
        b"anvl-log: io line=0\n",
    );
    check(
        &source(),
        &[
            Step::Read(Some(
                b"{\"service\":\"a\",\"level\":\"info\",\"duration_ms\":2}\n",
            )),
            Step::ReadFailed(1),
            Step::Write(2, b"anvl-log: io line=1\n", 20),
            Step::Flush(2),
        ],
        4,
        b"",
        b"anvl-log: io line=1\n",
    );
}

#[test]
fn short_report_writes_are_not_repeated_and_flush_failure_is_not_success() {
    check(
        &source(),
        &[
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 2),
            Step::Write(1, b"groups\":[", 9),
            Step::Write(1, b"]}\n", 3),
            Step::FlushFailed(1, 2),
            Step::Write(2, b"anvl-log: io line=0\n", 20),
            Step::Flush(2),
        ],
        4,
        b"{\"groups\":[]}\n",
        b"anvl-log: io line=0\n",
    );
}

#[test]
fn table_without_closing_bytes_still_reports_a_failed_flush() {
    let source = source_with_entry(
        "run_log(true,65536_usize,32_usize,256_usize,4096_usize,0_u8,[0_u8;256],0_usize,false)",
    );
    check(
        &source,
        &[
            Step::Read(Some(
                b"{\"service\":\"a\",\"level\":\"info\",\"duration_ms\":2}\n",
            )),
            Step::Read(None),
            Step::Write(1, b"service\tcount\tduration_sum_ms\tduration_max_ms\n", 46),
            Step::Write(1, b"\"a\"\t1\t2\t2\n", 10),
            Step::FlushFailed(1, 2),
            Step::Write(2, b"anvl-log: io line=1\n", 20),
            Step::Flush(2),
        ],
        4,
        b"service\tcount\tduration_sum_ms\tduration_max_ms\n\"a\"\t1\t2\t2\n",
        b"anvl-log: io line=1\n",
    );
}

#[test]
fn failed_report_suffix_and_failed_diagnostic_do_not_retry_or_recurse() {
    check(
        &source(),
        &[
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 2),
            Step::WriteFailed(1, b"groups\":[", 2),
            Step::WriteFailed(2, b"anvl-log: io line=0\n", 2),
        ],
        4,
        b"{\"",
        b"",
    );
    check(
        &source(),
        &[
            Step::Read(Some(b"\n")),
            Step::Write(2, b"anvl-log: json line=1\n", 22),
            Step::FlushFailed(2, 2),
        ],
        2,
        b"",
        b"anvl-log: json line=1\n",
    );
}

#[test]
fn split_utf8_scalar_is_decoded_only_after_the_complete_line() {
    check(
        &source(),
        &[
            Step::Read(Some(b"{\"service\":\"\xc3")),
            Step::Read(Some(b"\xa9\",\"level\":\"info\",\"duration_ms\":2}\n")),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(
                1,
                b"{\"service\":\"\xc3\xa9\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2}",
                66,
            ),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[{\"service\":\"\xc3\xa9\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2}]}\n",
        b"",
    );
}

#[test]
fn truncated_utf8_at_eof_wins_over_raw_cr_on_the_second_line() {
    check(
        &source(),
        &[
            Step::Read(Some(
                b"{\"service\":\"a\",\"level\":\"info\",\"duration_ms\":2}\n\r\xe2\x82",
            )),
            Step::Read(None),
            Step::Write(2, b"anvl-log: encoding line=2\n", 26),
            Step::Flush(2),
        ],
        2,
        b"",
        b"anvl-log: encoding line=2\n",
    );
}

#[test]
fn final_bare_cr_wins_over_an_earlier_depth_excess() {
    check(
        &source_with_entry(
            "run_log(false,65536_usize,1_usize,256_usize,4096_usize,0_u8,[0_u8;256],0_usize,false)",
        ),
        &[
            Step::Read(Some(b"[[\r")),
            Step::Read(None),
            Step::Write(2, b"anvl-log: framing line=1\n", 25),
            Step::Flush(2),
        ],
        2,
        b"",
        b"anvl-log: framing line=1\n",
    );
}

#[test]
fn unpaired_surrogate_wins_over_missing_required_fields() {
    check(
        &source(),
        &[
            Step::Read(Some(b"{\"unused\":\"\\ud800\"}\n")),
            Step::Write(2, b"anvl-log: unicode line=1\n", 25),
            Step::Flush(2),
        ],
        2,
        b"",
        b"anvl-log: unicode line=1\n",
    );
}

#[test]
fn missing_required_field_wins_over_service_limit_and_filtering() {
    check(
        &source_with_entry(
            "run_log(false,65536_usize,32_usize,1_usize,4096_usize,3_u8,[0_u8;256],0_usize,false)",
        ),
        &[
            Step::Read(Some(b"{\"service\":\"aa\",\"level\":\"info\"}\n")),
            Step::Write(2, b"anvl-log: record line=1\n", 24),
            Step::Flush(2),
        ],
        2,
        b"",
        b"anvl-log: record line=1\n",
    );
}

#[test]
fn line_limit_wins_over_invalid_utf8() {
    check(
        &source_with_entry(
            "run_log(false,1_usize,32_usize,256_usize,4096_usize,0_u8,[0_u8;256],0_usize,false)",
        ),
        &[
            Step::Read(Some(b"\xffX\n")),
            Step::Write(2, b"anvl-log: line_limit line=1\n", 28),
            Step::Flush(2),
        ],
        5,
        b"",
        b"anvl-log: line_limit line=1\n",
    );
}

#[test]
fn depth_limit_wins_over_json_syntax() {
    check(
        &source_with_entry(
            "run_log(false,65536_usize,1_usize,256_usize,4096_usize,0_u8,[0_u8;256],0_usize,false)",
        ),
        &[
            Step::Read(Some(b"[[\n")),
            Step::Write(2, b"anvl-log: depth_limit line=1\n", 29),
            Step::Flush(2),
        ],
        5,
        b"",
        b"anvl-log: depth_limit line=1\n",
    );
}

#[test]
fn decoded_service_byte_limit_is_checked_before_level_filtering() {
    check(
        &source_with_entry(
            "run_log(false,65536_usize,32_usize,1_usize,4096_usize,3_u8,[0_u8;256],0_usize,false)",
        ),
        &[
            Step::Read(Some(
                b"{\"service\":\"\\u00e9\",\"level\":\"debug\",\"duration_ms\":2}\n",
            )),
            Step::Write(2, b"anvl-log: service_limit line=1\n", 31),
            Step::Flush(2),
        ],
        5,
        b"",
        b"anvl-log: service_limit line=1\n",
    );
}

#[test]
fn group_limit_on_second_line_wins_over_later_invalid_bytes_in_the_same_chunk() {
    check(
        &source_with_entry("run_log(false,65536_usize,32_usize,256_usize,1_usize,0_u8,[0_u8;256],0_usize,false)"),
        &[
            Step::Read(Some(
                b"{\"service\":\"a\",\"level\":\"info\",\"duration_ms\":2}\n{\"service\":\"b\",\"level\":\"info\",\"duration_ms\":3}\n\xff\n",
            )),
            Step::Write(2, b"anvl-log: group_limit line=2\n", 29),
            Step::Flush(2),
        ],
        5,
        b"",
        b"anvl-log: group_limit line=2\n",
    );
}

#[test]
fn overflow_category_and_rendering_have_a_literal_witness() {
    // A tiny replay cannot exhaust a full u64 counter. This witnesses only the
    // private fold-status -> public diagnostic/exit mapping, not run_log overflow.
    check(
        &source_with_entry(
            "log_error(log_category(LineResult { stage: 3_u8, status: 8_u8, used: 0_usize }), 2_u64)",
        ),
        &[
            Step::Write(2, b"anvl-log: overflow line=2\n", 26),
            Step::Flush(2),
        ],
        5,
        b"",
        b"anvl-log: overflow line=2\n",
    );
}

fn check_index_entry(entry: &str) {
    // Keep the seeded entry within the existing compiler limits. Take the
    // actual declarations from the live composition, excluding standalone fold_record.
    let live = controller::controller_source().unwrap();
    let mut probe = String::from("module main;\n");
    for (start, end) in [
        ("struct ServiceKey ", "struct FoldResult "),
        ("fn compare_service(", "fn service_selected("),
        ("struct Indexed ", "fn emit_log_number("),
    ] {
        probe.push_str(&live[live.find(start).unwrap()..live.find(end).unwrap()]);
    }
    probe.push_str(entry);
    check_case(&probe, &[], 0, b"", b"", ReplayCase::SeededIndex);
}

#[test]
fn index_record_checks_u64_boundaries_at_capacity() {
    check_index_entry(
        r"
fn sample(key: u8, duration: u64) -> SelectedRecord !{panic} {
    var bytes = [0_u8; 256];
    bytes[0_usize] = key;
    SelectedRecord { status: 0_u8, selected: true, length: 1_usize, bytes, level: 2_u8, duration_ms: duration }
}

fn main() -> u8 !{panic} {
    // Storage c,a,b at capacity. Only the first byte of each key is live.
    var groups = [Group { length: 0_usize, bytes: [0_u8; 256], count: 0_u64, sum: 0_u64, maximum: 0_u64 }; 4096];
    groups[0_usize] = Group { length: 1_usize, bytes: [99_u8; 256], count: 18446744073709551615_u64, sum: 4_u64, maximum: 4_u64 };
    groups[1_usize] = Group { length: 1_usize, bytes: [97_u8; 256], count: 9223372036854775807_u64, sum: 18446744073709551614_u64, maximum: 2_u64 };
    groups[2_usize] = Group { length: 1_usize, bytes: [98_u8; 256], count: 18446744073709551614_u64, sum: 18446744073709551612_u64, maximum: 1_u64 };
    // A one-byte key hashes to its byte, independent of stored padding.
    var table = [4096_usize; 16381];
    table[99_usize] = 0_usize;
    table[97_usize] = 1_usize;
    table[98_usize] = 2_usize;
    var expected = groups;
    let positions = table;
    let overflow = Indexed { status: 8_u8, used: 3_usize };

    // c overflows count alone. a overflows sum alone. Neither may raise maximum.
    let count = index_record(inout groups, inout table, 3_usize, sample(99_u8, 5_u64), 3_usize);
    if count != overflow { return 1_u8; };
    if groups != expected || table != positions { return 2_u8; };
    let sum = index_record(inout groups, inout table, 3_usize, sample(97_u8, 3_u64), 3_usize);
    if sum != overflow { return 3_u8; };
    if groups != expected || table != positions { return 4_u8; };

    // b reaches both maxima exactly. The original key padding must survive.
    let exact = index_record(inout groups, inout table, 3_usize, sample(98_u8, 3_u64), 3_usize);
    let success = Indexed { status: 0_u8, used: 3_usize };
    if exact != success { return 5_u8; };
    expected[2_usize] = Group { length: 1_usize, bytes: [98_u8; 256], count: 18446744073709551615_u64, sum: 18446744073709551615_u64, maximum: 3_u64 };
    if groups != expected || table != positions { return 6_u8; };
    0_u8
}
",
    );
}

#[test]
fn index_record_distinguishes_full_hash_collisions_and_sorts_nul_prefixes() {
    check_index_entry(
        r"
fn sample(bytes: [u8; 256], length: usize, duration: u64) -> SelectedRecord !{} {
    SelectedRecord { status: 0_u8, selected: true, length, bytes, level: 2_u8, duration_ms: duration }
}

fn main() -> u8 !{panic} {
    var groups = [Group { length: 0_usize, bytes: [0_u8; 256], count: 0_u64, sum: 0_u64, maximum: 0_u64 }; 4096];
    var expected = groups;
    var table = [4096_usize; 16381];
    var trailing = [0_u8; 256];
    trailing[0_usize] = 97_u8;
    var leading = [0_u8; 256];
    leading[1_usize] = 97_u8;
    let padded = [97_u8; 256];

    // Insert a-NUL before its shorter prefix. NUL-a and a both hash to 97
    // with stride one. They must occupy different groups and probe cells.
    let first = index_record(inout groups, inout table, 0_usize, sample(trailing, 2_usize, 3_u64), 3_usize);
    if first.status != 0_u8 || first.used != 1_usize { return 1_u8; };
    let second = index_record(inout groups, inout table, 1_usize, sample(leading, 2_usize, 8_u64), 3_usize);
    if second.status != 0_u8 || second.used != 2_usize { return 2_u8; };
    let third = index_record(inout groups, inout table, 2_usize, sample(padded, 1_usize, 2_u64), 3_usize);
    if third.status != 0_u8 || third.used != 3_usize { return 3_u8; };
    if table[97_usize] != 1_usize || table[98_usize] != 2_usize { return 4_u8; };

    // The duplicate must probe past NUL-a at capacity and keep the old padding.
    let positions = table;
    let again = index_record(inout groups, inout table, 3_usize, sample(trailing, 1_usize, 9_u64), 3_usize);
    if again.status != 0_u8 || again.used != 3_usize || table != positions { return 5_u8; };
    expected[0_usize] = Group { length: 2_usize, bytes: trailing, count: 1_u64, sum: 3_u64, maximum: 3_u64 };
    expected[1_usize] = Group { length: 2_usize, bytes: leading, count: 1_u64, sum: 8_u64, maximum: 8_u64 };
    expected[2_usize] = Group { length: 1_usize, bytes: padded, count: 2_u64, sum: 11_u64, maximum: 9_u64 };
    if groups != expected { return 6_u8; };

    // NUL-a, a, a-NUL. Treating the missing byte as zero would leave a-NUL first among the two a keys.
    let order = sorted_order(groups, 3_usize);
    if order[0_usize] != 1_usize || order[1_usize] != 2_usize || order[2_usize] != 0_usize { return 7_u8; };
    0_u8
}
",
    );
}

#[test]
fn reordered_fields_preserve_exact_service_and_minimum_level() {
    // All six orders in a single read. The filter selects "a" but not "ab".
    // The debug row misses the threshold. Both info rows meet it exactly.
    let input = b"{\"service\":\"a\",\"level\":\"info\",\"duration_ms\":0}\n\
                  {\"service\":\"a\",\"duration_ms\":7,\"level\":\"warn\"}\n\
                  {\"level\":\"error\",\"service\":\"ab\",\"duration_ms\":99}\n\
                  {\"level\":\"info\",\"duration_ms\": \t4294967295 \t,\"service\":\"a\"}\n\
                  {\"duration_ms\":13,\"service\":\"a\",\"level\":\"debug\"}\n\
                  {\"duration_ms\":2,\"level\":\"error\",\"service\":\"a\"}\n";
    let row =
        br#"{"service":"a","count":4,"duration_sum_ms":4294967304,"duration_max_ms":4294967295}"#;
    // The fourth line uses the full 59-byte allowance. Only byte zero of
    // the filter is live, even though the rest of its backing array is nonzero.
    check(
        &source_with_entry(
            "run_log(false,59_usize,32_usize,256_usize,4096_usize,1_u8,[97_u8;256],1_usize,true)",
        ),
        &[
            Step::Read(Some(input)),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 83),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[{\"service\":\"a\",\"count\":4,\"duration_sum_ms\":4294967304,\"duration_max_ms\":4294967295}]}\n",
        b"",
    );
}

#[test]
fn reordered_fields_resume_inside_tag_number_and_before_lf() {
    let program = source_with_entry(
        "run_log(false,48_usize,32_usize,256_usize,4096_usize,0_u8,[0_u8;256],0_usize,false)",
    );
    let row = br#"{"service":"a","count":1,"duration_sum_ms":42,"duration_max_ms":42}"#;
    check(
        &program,
        &[
            Step::Read(Some(b"{\"level\":\"warn\",\"duration_")),
            Step::Read(Some(b"ms\": 4")),
            Step::Read(Some(b"2,\"service\":\"a\"}")),
            Step::Read(Some(b"\n")),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 67),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[{\"service\":\"a\",\"count\":1,\"duration_sum_ms\":42,\"duration_max_ms\":42}]}\n",
        b"",
    );

    // The same row plus a legal space exceeds the limit even in a single read.
    check(
        &program,
        &[
            Step::Read(Some(
                b"{\"level\":\"warn\",\"duration_ms\":  42,\"service\":\"a\"}\n",
            )),
            Step::Write(2, b"anvl-log: line_limit line=1\n", 28),
            Step::Flush(2),
        ],
        5,
        b"",
        b"anvl-log: line_limit line=1\n",
    );
}

#[test]
fn key_prefix_collisions_require_decoded_equality_before_filtering() {
    // "ab" and "ba" have the same sum. The first two bytes of é sum to
    // more than 255. All are distinct keys, as are the one-byte and empty keys.
    let input = "{\"ab\":1,\"ba\":2,\"é\":3,\"a\":4,\"\":5,\"service\":\"api\",\"level\":\"info\",\"duration_ms\":7}\n";
    let row = br#"{"service":"api","count":1,"duration_sum_ms":7,"duration_max_ms":7}"#;
    check(
        &source(),
        &[
            Step::Read(Some(input.as_bytes())),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, row.len() as u32),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[{\"service\":\"api\",\"count\":1,\"duration_sum_ms\":7,\"duration_max_ms\":7}]}\n",
        b"",
    );

    let filtered = source_with_entry(
        "run_log(false,65536_usize,32_usize,256_usize,4096_usize,3_u8,[0_u8;256],0_usize,false)",
    );
    // Put each pair first so an unrelated escape cannot mask a missed duplicate.
    for pair in [
        r#""ab":0,"a\u0062":1"#,
        r#""a\u0062":0,"ab":1"#,
        r#""":0,""  :1"#,
        r#""é":0,"\u00e9":1"#,
    ] {
        let bad = format!("{{{pair},\"service\":\"api\",\"level\":\"debug\",\"duration_ms\":7}}\n");
        check(
            &filtered,
            &[
                Step::Read(Some(bad.as_bytes())),
                Step::Write(2, b"anvl-log: json line=1\n", 22),
                Step::Flush(2),
            ],
            2,
            b"",
            b"anvl-log: json line=1\n",
        );
    }
}

#[test]
fn reordered_fields_reject_invalid_filtered_rows_before_output() {
    let program = source_with_entry(
        "run_log(false,65536_usize,32_usize,256_usize,4096_usize,1_u8,[97_u8;256],1_usize,true)",
    );
    let prior = b"{\"level\":\"info\",\"service\":\"a\",\"duration_ms\": 1}\n";
    // A same-length near miss leaves the required key absent. A second
    // duration is a duplicate even if its underscore is escaped or the first
    // value is zero. The leading zero fails syntax before the range check.
    let json = b"anvl-log: json line=2\n";
    let record = b"anvl-log: record line=2\n";
    let cases: [(&[u8], &[u8], u32); 5] = [
        (
            b"{\"level\":\"debug\",\"duratioN_ms\":0,\"service\":\"b\"}\n",
            record,
            24,
        ),
        (
            b"{\"level\":\"debug\",\"duration_ms\":0,\"service\":\"b\",\"duration\\u005fms\":1}\n",
            json,
            22,
        ),
        (
            b"{\"level\":\"debug\",\"duration_ms\":0,\"service\":\"b\",\"duration_ms\":1}\n",
            json,
            22,
        ),
        (
            b"{\"level\":\"debug\",\"duration_ms\":01,\"service\":\"b\"}\n",
            json,
            22,
        ),
        (
            b"{\"level\":\"debug\",\"duration_ms\":4294967296,\"service\":\"b\"}\n",
            record,
            24,
        ),
    ];
    for (bad, diagnostic, count) in cases {
        check(
            &program,
            &[
                Step::Read(Some(prior)),
                Step::Read(Some(bad)),
                Step::Write(2, diagnostic, count),
                Step::Flush(2),
            ],
            2,
            b"",
            diagnostic,
        );
    }
}

#[test]
fn reordered_split_before_lf_bounded_192() {
    use anvl_runtime::{LiveOutputState, ReferenceCostPolicy, TypedOutcome};

    let body = br#"{"level":"info","service":"api","duration_ms": 1}"#;
    let row = br#"{"service":"api","count":192,"duration_sum_ms":192,"duration_max_ms":1}"#;
    assert_eq!(body.len(), 49);
    assert_eq!(row.len(), 71);
    let mut steps = Vec::with_capacity(389);
    for _ in 0..192 {
        steps.push(Step::Read(Some(body)));
        steps.push(Step::Read(Some(b"\n")));
    }
    assert_eq!(steps.len(), 384);
    steps.extend([
        Step::Read(None),
        Step::Write(1, b"{\"groups\":[", 11),
        Step::Write(1, row, 71),
        Step::Write(1, b"]}\n", 3),
        Step::Flush(1),
    ]);

    let source = source();
    let target = TargetPointerWidth::W64;
    let compiled =
        compile_log_stream_source_with_shared(source.as_bytes(), target, compilation_limits())
            .unwrap();
    let mut expected = transcript(&compiled, &steps).into_iter();
    let result = anvl_elaborate::execute_log_stream_source_with_shared(
        source.as_bytes(),
        target,
        vec![],
        "log-stream-0.1",
        &mut |request, _| {
            let step = expected.next().expect("unexpected host call");
            assert_eq!(request, step.request());
            Ok(step.response().clone())
        },
        compilation_limits(),
        MachineLimits::generous()
            .with_transitions(16_000_000)
            .with_value_elements(768_000_000)
            .with_value_bytes(1_073_741_824),
        &mut budget(),
        &mut budget(),
        ReferenceCostPolicy::ElementChargeV2,
    )
    .unwrap();

    let output = result.output();
    let metrics = output.metrics();
    let calls = steps.len() - expected.len();
    eprintln!(
        "data_reads={}/384 calls={calls}/389 transitions={} elements={} bytes={} state={:?}",
        calls.min(384),
        metrics.transitions,
        metrics.value_elements,
        metrics.value_bytes,
        output.state()
    );
    assert!(result.boundary_failure().is_none());
    let LiveOutputState::Complete {
        outcome: TypedOutcome::Return(value),
        inout,
    } = output.state()
    else {
        panic!("bounded fragmented delivery failed: {:?}", output.state());
    };
    assert!(inout.is_empty());
    assert_eq!(value.payload(), &unsigned(IntegerWidth::W8, 0));
    assert_eq!(calls, 389, "missing read, output or flush");
}

#[test]
fn escaped_keys_fit_bounded_256() {
    let input = b"{\"servic\\u0065\":\"api\",\"level\":\"info\",\"duration_ms\": 1}\n".repeat(256);
    let row = br#"{"service":"api","count":256,"duration_sum_ms":256,"duration_max_ms":1}"#;
    assert_eq!(input.len(), 14080);
    check_element_charged_with_limits(
        0,
        &[
            Step::Read(Some(&input[..4096])),
            Step::Read(Some(&input[4096..8192])),
            Step::Read(Some(&input[8192..12288])),
            Step::Read(Some(&input[12288..])),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 71),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        MachineLimits::generous()
            .with_transitions(16_000_000)
            .with_value_elements(768_000_000)
            .with_value_bytes(1_073_741_824),
    );
}

#[test]
fn escaped_keys_preserve_encoded_width_splits_and_filtering() {
    // Split after \u00 and before LF. Both accepted bodies use exactly 61 wire bytes.
    let first = b"{\"duration\\u005Fms\":0,\"\\u0073ervice\":\"a\",\"le\\u0076el\":\"warn\"}\r";
    let rest = b"\n{\"serv\\u0069ce\":\"a\",\"level\":\"error\",\"duration_ms\":4294967295}\n\
                  {\"level\":\"debug\",\"service\":\"a\",\"duration_m\\u0073\":12}\n";
    let row =
        br#"{"service":"a","count":2,"duration_sum_ms":4294967295,"duration_max_ms":4294967295}"#;
    let program = source_with_entry(
        "run_log(false,61_usize,32_usize,256_usize,4096_usize,2_u8,[97_u8;256],1_usize,true)",
    );
    check(
        &program,
        &[
            Step::Read(Some(&first[..14])),
            Step::Read(Some(&first[14..])),
            Step::Read(Some(rest)),
            Step::Read(None),
            Step::Write(1, b"{\"groups\":[", 11),
            Step::Write(1, row, 83),
            Step::Write(1, b"]}\n", 3),
            Step::Flush(1),
        ],
        0,
        b"{\"groups\":[{\"service\":\"a\",\"count\":2,\"duration_sum_ms\":4294967295,\"duration_max_ms\":4294967295}]}\n",
        b"",
    );
    check(
        &source_with_entry(
            "run_log(false,60_usize,32_usize,256_usize,4096_usize,2_u8,[97_u8;256],1_usize,true)",
        ),
        &[
            Step::Read(Some(first)),
            Step::Write(2, b"anvl-log: line_limit line=1\n", 28),
            Step::Flush(2),
        ],
        5,
        b"",
        b"anvl-log: line_limit line=1\n",
    );
}

#[test]
fn escaped_keys_never_repair_invalid_json_or_hide_filtered_errors() {
    let program = source_with_entry(
        "run_log(false,65536_usize,32_usize,256_usize,4096_usize,2_u8,[97_u8;256],1_usize,true)",
    );
    let prior = b"{\"duration\\u005Fms\":0,\"\\u0073ervice\":\"a\",\"le\\u0076el\":\"warn\"}\n";
    let json = b"anvl-log: json line=2\n";
    let record = b"anvl-log: record line=2\n";
    let cases: [(&[u8], &[u8], u32); 5] = [
        (
            b"{\"servic\\u0065\":\"a\",\"level\":\"debug\",\"duration_ms\":0,\"service\":\"b\"}\n",
            json,
            22,
        ),
        (
            b"{\"servic\\u0065\":\"a\",\"level\":\"debug\",\"duration_ms\":\\u0031}\n",
            json,
            22,
        ),
        (
            b"{\"service\":\"\\u006G\",\"level\":\"debug\",\"duration_ms\":1}\n",
            json,
            22,
        ),
        (
            b"{\"servic\\\\u0065\":\"a\",\"level\":\"debug\",\"duration_ms\":1}\n",
            record,
            24,
        ),
        (
            b"{\"servic\\u0065x\":\"a\",\"level\":\"debug\",\"duration_ms\":1}\n",
            record,
            24,
        ),
    ];
    for (bad, diagnostic, count) in cases {
        check(
            &program,
            &[
                Step::Read(Some(prior)),
                Step::Read(Some(bad)),
                Step::Write(2, diagnostic, count),
                Step::Flush(2),
            ],
            2,
            b"",
            diagnostic,
        );
    }
}
