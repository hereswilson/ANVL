//! CSV application replay against the frozen log-cli-001 CSV byte fixtures.
//! The launcher and its invocation/open errors are outside this source boundary.
use anvl_elaborate::{
    Compilation, CompilationLimits, ElaborationLimits, ReplayEngine,
    compile_log_stream_source_with_shared, replay_log_stream_source_with_shared,
};
use anvl_resolve::LogStreamOperation;
use anvl_runtime::{
    HostResponse, HostTranscriptEntry, IntegerWidth, MachineLimits, Outcome, RuntimeValue,
    StructurallyValidatedOutput, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use anvl_type::{
    CanonicalType, CheckedDeclarationPayload, CheckedDeclarationShape, Effect, PrimitiveType,
};

use std::sync::OnceLock;

#[path = "support/application_widths.rs"]
mod application_widths;

#[path = "../../../examples/csv-to-jsonl/controller_source.rs"]
mod controller;

// Same bounds and checked transcript encoding as log_application.rs. Its helpers
// are private to the log integration test, which also installs its own allocator.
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

#[track_caller]
fn check(steps: &[Step<'_>], code: u8, stdout: &[u8], stderr: &[u8]) {
    let source = controller::controller_source().expect("fixed CSV application");
    let (targets, engines) = application_widths::replays(true);
    for &target in targets {
        // Only the fixed transcript fixture is shared. Each engine compiles its own replay.
        static W32: OnceLock<Compilation> = OnceLock::new();
        static W64: OnceLock<Compilation> = OnceLock::new();
        let fixture = match target {
            TargetPointerWidth::W32 => &W32,
            TargetPointerWidth::W64 => &W64,
        };
        let compiled = fixture.get_or_init(|| {
            compile_log_stream_source_with_shared(source.as_bytes(), target, compilation_limits())
                .unwrap()
        });
        let context = compiled.semantic.nominal_context().unwrap();
        let CanonicalType::Function {
            parameters,
            result,
            effects,
        } = context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("expected CSV entry function")
        };
        assert!(parameters.is_empty());
        assert_eq!(
            result.as_ref(),
            &CanonicalType::Primitive(PrimitiveType::U8)
        );
        assert_eq!(effects.as_ref(), &[Effect::Io, Effect::Panic]);
        let host = transcript(compiled, steps);
        let mut reference = None;
        for &engine in engines {
            let elements = match engine {
                ReplayEngine::Reference => 256_000_000,
                ReplayEngine::Ssa => 32_000_000,
            };
            let result = replay_log_stream_source_with_shared(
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
            let observed = match result {
                StructurallyValidatedOutput::Complete(output) => output.into_observation(),
                StructurallyValidatedOutput::Stopped(output) => panic!(
                    "{target:?}/{engine:?}: invalid={:?}, limit={:?}, events={}",
                    output.invalid(),
                    output.limit(),
                    output.host_events().len()
                ),
            };
            assert!(observed.complete());
            if let Some(previous) = &reference {
                assert!(previous == &observed, "{target:?} engine disagreement");
            }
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
            reference = Some(observed);
        }
    }
}

use Step::{Flush, FlushFailed, Read, ReadFailed, Write, WriteFailed};

const HEADER: &[u8] = b"name,value\n";
const API: &[u8] = b"{\"name\":\"api\",\"value\":2}\n";
const IO_2: &[u8] = b"anvl-csv: io line=2\n";

fn all(channel: u8, bytes: &[u8]) -> Step<'_> {
    Write(channel, bytes, u32::try_from(bytes.len()).unwrap())
}

// Absolute offsets from csv_fixtures.py. Each request offers the whole
// remaining row, even when the scripted sink accepts just one more byte.
fn reads<'a>(steps: &mut Vec<Step<'a>>, input: &'a [u8], cuts: &[usize]) {
    let mut start = 0;
    for end in cuts.iter().copied().chain([input.len()]) {
        assert!(end > start && end - start <= 4096);
        steps.push(Read(Some(&input[start..end])));
        start = end;
    }
}

fn writes<'a>(
    steps: &mut Vec<Step<'a>>,
    output: &'a [u8],
    row: std::ops::Range<usize>,
    cuts: &[usize],
) {
    let mut start = row.start;
    for end in cuts.iter().copied().chain([row.end]) {
        assert!(start < end && end <= row.end);
        steps.push(Write(
            1,
            &output[start..row.end],
            u32::try_from(end - start).unwrap(),
        ));
        start = end;
    }
}

#[test]
fn header_only_still_requires_eof_and_stdout_flush() {
    check(&[Read(Some(HEADER)), Read(None), Flush(1)], 0, b"", b"");
}

#[test]
fn quoted_comma_and_control_escapes_survive_short_reads_and_writes() {
    fn split(input: &[u8], cuts: &[usize], output: &[u8], accepts: &[usize]) {
        let mut steps = Vec::new();
        reads(&mut steps, input, cuts);
        writes(&mut steps, output, 0..output.len(), accepts);
        steps.extend([Read(None), Flush(1)]);
        check(&steps, 0, output, b"");
    }
    split(
        b"name,value\n\"a,b\",0\n",
        &[13, 14, 16, 18],
        b"{\"name\":\"a,b\",\"value\":0}\n",
        &[10, 11, 24],
    );
    split(
        b"name,value\na\x08\x0c\t\x00\x0b\x1f/\\,9\n",
        &[16, 20, 22],
        b"{\"name\":\"a\\b\\f\\t\\u0000\\u000b\\u001f/\\\\\",\"value\":9}\n",
        &[11, 17, 20, 36, 49],
    );
}

#[test]
fn split_crlf_utf8_and_doubled_quotes_keep_both_rows_through_eof() {
    let input = b"name,value\r\n\"\xc3\xa9\"\"x\",\"4294967295\"\r\n\"\xc3\xa9\"\"x\",0";
    let output = b"{\"name\":\"\xc3\xa9\\\"x\",\"value\":4294967295}\n{\"name\":\"\xc3\xa9\\\"x\",\"value\":0}\n";
    let mut steps = Vec::new();
    // The read ending at 36 also supplies two bytes of the second record.
    reads(&mut steps, &input[..36], &[11, 14, 16, 19, 30, 33]);
    writes(&mut steps, output, 0..36, &[10, 12, 35]);
    steps.extend([
        Read(Some(&input[36..38])),
        Read(Some(&input[38..])),
        Read(None),
    ]);
    writes(&mut steps, output, 36..63, &[46, 48, 62]);
    steps.push(Flush(1));
    check(&steps, 0, output, b"");
}

#[test]
fn late_number_error_commits_only_the_first_row_and_stops_reading() {
    let input = b"name,value\napi,2\nbad,4294967296\nlater,3\n";
    let error = b"anvl-csv: number line=3\n";
    let mut steps = Vec::new();
    reads(&mut steps, &input[..17], &[16]);
    writes(&mut steps, API, 0..25, &[24]);
    // No read for later,3 and no EOF request after the error at offset 32.
    steps.extend([
        Read(Some(&input[17..30])),
        Read(Some(&input[30..32])),
        Flush(1),
        all(2, error),
        Flush(2),
    ]);
    check(&steps, 2, API, error);
}

#[test]
fn failed_suffix_write_never_repeats_the_eight_accepted_bytes() {
    let input = b"name,value\napi,2\n";
    check(
        &[
            Read(Some(&input[..16])),
            Read(Some(&input[16..])),
            Write(1, API, 3),
            Write(1, &API[3..], 5),
            WriteFailed(1, &API[8..], 2),
            all(2, IO_2),
            Flush(2),
        ],
        4,
        b"{\"name\":",
        IO_2,
    );
}

#[test]
fn read_failure_is_not_eof_and_failed_flush_is_not_success() {
    let early = b"anvl-csv: io line=0\n";
    check(&[ReadFailed(0), all(2, early), Flush(2)], 4, b"", early);
    check(
        &[
            Read(Some(b"name,value\napi,2\n")),
            all(1, API),
            Read(None),
            FlushFailed(1, 2),
            all(2, IO_2),
            Flush(2),
        ],
        4,
        API,
        IO_2,
    );
}

#[test]
fn first_failure_precedes_later_field_errors_and_never_echoes_input() {
    fn reject(chunks: &[&[u8]], eof: bool, code: u8, message: &[u8]) {
        let mut steps: Vec<_> = chunks.iter().map(|&bytes| Read(Some(bytes))).collect();
        if eof {
            steps.push(Read(None));
        }
        steps.extend([all(2, message), Flush(2)]);
        check(&steps, code, b"", message);
    }
    reject(&[], true, 2, b"anvl-csv: header line=1\n");
    reject(&[b"value,name\n"], false, 2, b"anvl-csv: header line=1\n");
    reject(
        &[b"name,value\na,1\r", b"b,2\n"],
        false,
        2,
        b"anvl-csv: framing line=2\n",
    );
    reject(
        &[b"name,value\n\xff", b",1", b",2\n"],
        false,
        2,
        b"anvl-csv: encoding line=2\n",
    );
    reject(
        &[b"name,value\na,\xe2", b"\x82"],
        true,
        2,
        b"anvl-csv: encoding line=2\n",
    );
    reject(
        &[b"name,value\n\"a,2"],
        true,
        2,
        b"anvl-csv: structure line=2\n",
    );
    reject(
        &[b"name,value\n\"\",1\n"],
        false,
        2,
        b"anvl-csv: name line=2\n",
    );
    let long = [HEADER, &b"\xc3\xa9".repeat(128), b"x,-1\n"].concat();
    reject(
        &[&long[..266], &long[266..267], &long[267..268], &long[268..]],
        false,
        5,
        b"anvl-csv: name_limit line=2\n",
    );
}

const TWO_ROWS: &[u8] = b"name,value\na,0\nb,1\n";
const TWO_LINES: &[u8; 46] = b"{\"name\":\"a\",\"value\":0}\n{\"name\":\"b\",\"value\":1}\n";

#[test]
fn same_read_rows_share_one_write_before_the_next_read() {
    check(
        &[
            Read(Some(TWO_ROWS)),
            Write(1, TWO_LINES, 46),
            Read(None),
            Flush(1),
        ],
        0,
        TWO_LINES,
        b"",
    );
}

#[test]
fn short_write_across_rows_resumes_after_the_second_opening_brace() {
    // Each JSON line occupies 23 bytes. Byte 24 is the next opening brace.
    check(
        &[
            Read(Some(TWO_ROWS)),
            Write(1, TWO_LINES, 24),
            Write(1, b"\"name\":\"b\",\"value\":1}\n", 22),
            Read(None),
            Flush(1),
        ],
        0,
        TWO_LINES,
        b"",
    );
}

#[test]
fn same_read_number_error_flushes_only_complete_rows_before_the_diagnostic() {
    let error = b"anvl-csv: number line=4\n";
    check(
        &[
            Read(Some(b"name,value\na,0\nb,1\nbad,4294967296\nlater,3\n")),
            Write(1, TWO_LINES, 46),
            Flush(1),
            all(2, error),
            Flush(2),
        ],
        2,
        TWO_LINES,
        error,
    );
}

#[test]
fn failed_cross_row_suffix_reports_the_partially_written_second_record() {
    // The header is line 1. All 23 bytes of line 2 and the first byte of line 3 were accepted.
    let error = b"anvl-csv: io line=3\n";
    check(
        &[
            Read(Some(TWO_ROWS)),
            Write(1, TWO_LINES, 24),
            WriteFailed(1, b"\"name\":\"b\",\"value\":1}\n", 2),
            all(2, error),
            Flush(2),
        ],
        4,
        b"{\"name\":\"a\",\"value\":0}\n{",
        error,
    );
}

#[test]
fn split_full_name_and_maximum_value_do_not_leak_into_short_rows() {
    let mut first = HEADER.to_vec();
    first.extend([b'x'; 255]);
    let mut output = b"{\"name\":\"".to_vec();
    output.extend([b'x'; 255]);
    output.extend_from_slice(b"\\\\\",\"value\":4294967295}\n");
    output.extend_from_slice(b"{\"name\":\"a\",\"value\":0}\n{\"name\":\"b\",\"value\":7}\n");
    let error = b"anvl-csv: number line=5\n";
    check(
        &[
            Read(Some(&first)),
            Read(Some(b"\\,429496729")),
            Read(Some(b"5\na,0\nb,7\nc,\n")),
            Write(1, &output, 334),
            Flush(1),
            all(2, error),
            Flush(2),
        ],
        2,
        &output,
        error,
    );
}
