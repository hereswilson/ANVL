//! Real source controller through bounded replay; not live CLI qualification.
use anvl_elaborate::{
    Compilation, CompilationLimits, ElaborationLimits, ReplayEngine, compile_log_stream_source,
    replay_log_stream_source,
};
use anvl_resolve::LogStreamOperation;
use anvl_runtime::{
    HostResponse, HostTranscriptEntry, IntegerWidth, MachineLimits, Outcome, RuntimeValue,
    StructurallyValidatedOutput, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use anvl_type::{CanonicalType, CheckedDeclarationPayload, CheckedDeclarationShape};
use std::time::Instant;

#[path = "../examples/support/admission_alloc.rs"]
mod allocation;

#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

fn source() -> String {
    source_with_entry(
        "run_log(false,65536_usize,32_usize,256_usize,4096_usize,0_u8,[0_u8;256],0_usize,false)",
    )
}

fn source_with_entry(entry: &str) -> String {
    let kernel = include_str!("../../../examples/log-analysis/kernel.anvl");
    let stream = include_str!("../../../examples/log-analysis/stream.anvl");
    assert_eq!(kernel.matches("fn main(").count(), 1);
    format!(
        "{}\n{}\n{}\n{}\nfn main() -> u8 !{{io, panic}} {{ {entry} }}",
        stream.replacen("module main;", "module main; use log_stream::read_chunk; use log_stream::ReadResult; use log_stream::flush; use log_stream::FlushResult;", 1),
        kernel.strip_prefix("module main;").unwrap().replace("fn main(", "fn decimal_entry("),
        include_str!("../../../examples/log-analysis/startup.anvl"),
        include_str!("../../../examples/log-analysis/application.anvl"),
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

fn check(source: &str, steps: &[Step<'_>], code: u8, stdout: &[u8], stderr: &[u8]) {
    check_case(source, steps, code, stdout, stderr, false);
}

fn check_case(
    source: &str,
    steps: &[Step<'_>],
    code: u8,
    stdout: &[u8],
    stderr: &[u8],
    measured: bool,
) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let base = if measured { allocation::reset() } else { 0 };
        let started = Instant::now();
        let compiled =
            compile_log_stream_source(source.as_bytes(), target, compilation_limits()).unwrap();
        if measured {
            let ns = started.elapsed().as_nanos();
            let memory = allocation::requests_and_peak(base);
            println!(
                "MEASURE,{target:?},compile,{ns},{},{},source_bytes={},semantic_nodes={},executable_nodes={},ssa_instructions={}",
                memory[0],
                memory[1],
                source.len(),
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
        let host = transcript(&compiled, steps);
        for engine in [ReplayEngine::Reference, ReplayEngine::Ssa] {
            // Reuse the prior three-line composition diagnostic allowances.
            // Reference counts cumulative elements; SSA counts live elements.
            // This does NOT qualify a stable application resource profile.
            let elements = match engine {
                ReplayEngine::Reference => 256_000_000,
                ReplayEngine::Ssa => 32_000_000,
            };
            let base = if measured { allocation::reset() } else { 0 };
            let started = Instant::now();
            let result = replay_log_stream_source(
                source.as_bytes(),
                target,
                vec![],
                host.clone(),
                engine,
                compilation_limits(),
                MachineLimits::generous()
                    .with_value_elements(elements)
                    .with_value_bytes(1_073_741_824),
                &mut budget(),
                &mut budget(),
            )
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
fn short_reads_crlf_and_final_unterminated_record_produce_one_sorted_report() {
    sorted_report_case(false);
}

fn sorted_report_case(measured: bool) {
    sorted_report_source(&source(), measured);
}

fn sorted_report_source(source: &str, measured: bool) {
    check_case(source, &[
        Step::Read(Some(b"{\"service\":\"z\",\"level\":\"info\",\"duration_ms\":7}\r")),
        Step::Read(Some(b"\n{\"service\":\"a\",\"level\":\"warn\",\"duration_ms\":2}")),
        Step::Read(None),
        Step::Write(1, b"{\"groups\":[", 11),
        Step::Write(1, b"{\"service\":\"a\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2}", 65),
        Step::Write(1, b",{\"service\":\"z\",\"count\":1,\"duration_sum_ms\":7,\"duration_max_ms\":7}", 66),
        Step::Write(1, b"]}\n", 3),
        Step::Flush(1),
    ], 0, b"{\"groups\":[{\"service\":\"a\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2},{\"service\":\"z\",\"count\":1,\"duration_sum_ms\":7,\"duration_max_ms\":7}]}\n", b"", measured);
}

#[test]
#[ignore = "isolated diagnostic measurement; one test thread; not live CLI or RSS"]
fn measure_complete_two_record_controller_replay() {
    allocation::self_check();
    // One warm-up plus one measured observation per engine/width. This finds
    // scale problems, not statistical performance or a stable resource profile.
    sorted_report_case(false);
    sorted_report_case(true);
}

#[test]
#[ignore = "isolated terminal-call allocation discriminator; not live CLI or RSS"]
fn measure_extra_terminal_render_controller_replay() {
    allocation::self_check();
    let original = source();
    let marker = "            let flushed = match flush(1_u8)";
    assert_eq!(original.matches(marker).count(), 1);
    let extra = "            let extra = render_next(groups, order, used, inout output, inout report, human);\n            if extra.status != 0_u8 || extra.used != 0_usize { let failed = 1_u8 / 0_u8; };\n";
    let variant = original.replacen(marker, &format!("{extra}{marker}"), 1);
    // Literal transcript/output/exit and diagnostic budgets remain identical.
    // Terminal rendering must return no bytes; it may still copy call arguments.
    sorted_report_source(&variant, false);
    sorted_report_source(&variant, true);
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
