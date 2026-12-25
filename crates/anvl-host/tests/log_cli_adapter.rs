//! Literal source witnesses over supplied in-memory handles, not CLI containment.
#![forbid(unsafe_code)]

#[path = "../examples/support/log_cli_adapter.rs"]
mod adapter;
#[path = "../../../examples/csv-to-jsonl/controller_source.rs"]
mod csv;
#[path = "../examples/support/log_cli_program.rs"]
mod program;

use adapter::{AdapterEvidence, AdapterFailure, execute_controller, execute_source};
use anvl_elaborate::{CompilationLimits, ElaborationLimits, LiveBoundaryPhase};
use anvl_runtime::{
    IntegerWidth, LiveOutputState, MachineLimits, ReferenceCostPolicy, RuntimeValue,
    TargetPointerWidth, TypedOutcome,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use std::io::{self, Cursor, ErrorKind, Read, Write};

#[derive(Default)]
struct Sink {
    bytes: Vec<u8>,
    writes: usize,
    offers: Vec<Vec<u8>>,
    flushes: usize,
    first_prefix: Option<usize>,
    fail_write: Option<(usize, ErrorKind)>,
    fail_flush: Option<ErrorKind>,
}

impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        self.offers.push(bytes.to_vec());
        if let Some((call, kind)) = self.fail_write
            && self.writes == call
        {
            return Err(io::Error::from(kind));
        }
        let accepted = if self.writes == 1 {
            self.first_prefix.unwrap_or(bytes.len()).min(bytes.len())
        } else {
            bytes.len()
        };
        self.bytes.extend_from_slice(&bytes[..accepted]);
        Ok(accepted)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        self.fail_flush
            .map_or(Ok(()), |kind| Err(io::Error::from(kind)))
    }
}

struct FailedRead(ErrorKind);
impl Read for FailedRead {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::from(self.0))
    }
}

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(1_000_000, 20_000, 128).unwrap())
}

fn run(
    source: &[u8],
    input: impl Read,
    stdout: &mut Sink,
    stderr: &mut Sink,
    cap: u64,
) -> AdapterEvidence {
    execute_source(
        source,
        TargetPointerWidth::W64,
        vec![],
        input,
        stdout,
        stderr,
        cap,
        CompilationLimits::default(),
        MachineLimits::generous(),
        &mut budget(),
        &mut budget(),
    )
}

fn assert_return(evidence: &AdapterEvidence, expected: u128, width: IntegerWidth, calls: u64) {
    let source = evidence.source.as_ref().expect("admitted source execution");
    assert!(source.boundary_failure().is_none(), "{evidence:?}");
    assert_eq!(source.dispatched_calls(), calls);
    assert_eq!(evidence.failure, None);
    let LiveOutputState::Complete {
        outcome: TypedOutcome::Return(value),
        ..
    } = source.output().state()
    else {
        panic!("validated source return: {evidence:?}")
    };
    assert_eq!(
        value.payload(),
        &RuntimeValue::Unsigned {
            width,
            value: expected
        }
    );
}

#[test]
fn literal_mixed_read_write_end_and_flush_reach_source_branches() {
    let source = b"module main; use log_stream::read_chunk; use log_stream::ReadResult; use log_stream::write_chunk; use log_stream::WriteResult; use log_stream::flush; use log_stream::FlushResult; fn main() -> u8 !{io, panic} { match read_chunk(3_u32) { ReadResult::Data(n, bytes) => if n == 2_u32 && bytes[0_usize] == 65_u8 && bytes[1_usize] == 66_u8 { match write_chunk(1_u8, bytes, n) { WriteResult::Accepted(accepted) => if accepted == 2_u32 { match read_chunk(3_u32) { ReadResult::End => { var diagnostic = [0_u8;4096]; diagnostic[0_usize] = 33_u8; write_chunk(2_u8, diagnostic, 1_u32); flush(2_u8); match flush(1_u8) { FlushResult::Done => 7_u8, _ => 96_u8, } }, _ => 97_u8, } } else { 94_u8 }, _ => 98_u8, } } else { 99_u8 }, _ => 95_u8, } }";
    let (mut stdout, mut stderr) = (Sink::default(), Sink::default());
    let evidence = run(source, Cursor::new(b"AB"), &mut stdout, &mut stderr, 3);
    assert_return(&evidence, 7, IntegerWidth::W8, 6);
    assert_eq!(stdout.bytes, b"AB");
    assert_eq!(stderr.bytes, b"!");
    assert_eq!(
        (stdout.writes, stderr.writes, stdout.flushes, stderr.flushes),
        (1, 1, 1, 1)
    );
    assert_eq!(
        (
            evidence.stdout_bytes,
            evidence.stderr_bytes,
            evidence.stdout_flushed
        ),
        (2, 1, true)
    );
}

const SUFFIX: &[u8] = b"module main; use log_stream::write_chunk; use log_stream::WriteResult; use log_stream::flush; fn main() -> u32 !{io, panic} { var bytes = [0_u8;4096]; bytes[0_usize] = 65_u8; bytes[1_usize] = 66_u8; bytes[2_usize] = 67_u8; match write_chunk(1_u8, bytes, 3_u32) { WriteResult::Accepted(n) => if n == 1_u32 { bytes[0_usize] = bytes[1_usize]; bytes[1_usize] = bytes[2_usize]; match write_chunk(1_u8, bytes, 2_u32) { WriteResult::Accepted(m) => { flush(1_u8); n + m }, _ => 99_u32, } } else { 98_u32 }, _ => 97_u32, } }";

#[test]
fn partial_prefix_is_not_retried_by_host_and_source_supplies_suffix() {
    let mut stdout = Sink {
        first_prefix: Some(1),
        ..Sink::default()
    };
    let mut stderr = Sink::default();
    let evidence = run(SUFFIX, io::empty(), &mut stdout, &mut stderr, 3);
    assert_return(&evidence, 3, IntegerWidth::W32, 3);
    assert_eq!(stdout.bytes, b"ABC");
    assert_eq!((stdout.writes, stdout.flushes), (2, 1));
    assert_eq!(
        (
            evidence.stdout_bytes,
            evidence.stderr_bytes,
            evidence.stdout_flushed
        ),
        (3, 0, true)
    );
}

#[test]
fn invalid_request_is_stopped_by_source_boundary_before_transport() {
    let source = b"module main; use log_stream::write_chunk; use log_stream::flush; fn main() -> u8 !{io} { write_chunk(3_u8, [65_u8;4096], 1_u32); flush(1_u8); 7_u8 }";
    let (mut stdout, mut stderr) = (Sink::default(), Sink::default());
    let evidence = run(source, io::empty(), &mut stdout, &mut stderr, 99);
    let output = evidence.source.as_ref().expect("source boundary envelope");
    assert_eq!(output.dispatched_calls(), 0);
    assert_eq!(
        output.boundary_failure().unwrap().phase,
        LiveBoundaryPhase::Request
    );
    assert!(matches!(
        output.output().state(),
        LiveOutputState::Stopped { .. }
    ));
    assert_eq!((stdout.writes, stderr.writes, stdout.flushes), (0, 0, 0));
    assert_eq!(
        (
            evidence.stdout_bytes,
            evidence.stderr_bytes,
            evidence.failure
        ),
        (0, 0, None)
    );
}

#[test]
fn short_write_then_clipped_suffix_preserves_only_the_accepted_prefix() {
    let mut stdout = Sink {
        first_prefix: Some(1),
        ..Sink::default()
    };
    let mut stderr = Sink::default();
    let evidence = run(SUFFIX, io::empty(), &mut stdout, &mut stderr, 2);
    assert_eq!(stdout.bytes, b"AB");
    assert!(stderr.bytes.is_empty());
    assert_eq!((stdout.writes, stderr.writes, stdout.flushes), (2, 0, 0));
    assert_eq!((evidence.stdout_bytes, evidence.stderr_bytes), (2, 0));
    assert_eq!(evidence.failure, Some(AdapterFailure::OutputByteLimit));
    assert!(!evidence.stdout_flushed);
    let output = evidence.source.as_ref().expect("stopped source execution");
    assert_eq!(output.dispatched_calls(), 2);
    assert_eq!(
        output.boundary_failure().unwrap().phase,
        LiveBoundaryPhase::Host
    );
    assert!(matches!(
        output.output().state(),
        LiveOutputState::Stopped { .. }
    ));
}

#[test]
fn exhausted_shared_cap_after_flush_stops_before_other_channel_write() {
    let source = b"module main; use log_stream::write_chunk; use log_stream::flush; fn main() -> u8 !{io} { write_chunk(1_u8,[65_u8;4096],3_u32); flush(1_u8); write_chunk(2_u8,[66_u8;4096],1_u32); flush(2_u8); 7_u8 }";
    let (mut stdout, mut stderr) = (Sink::default(), Sink::default());
    let evidence = run(source, io::empty(), &mut stdout, &mut stderr, 3);
    assert_eq!(stdout.bytes, b"AAA");
    assert!(stderr.bytes.is_empty());
    assert_eq!(
        (stdout.writes, stderr.writes, stdout.flushes, stderr.flushes),
        (1, 0, 1, 0)
    );
    assert_eq!((evidence.stdout_bytes, evidence.stderr_bytes), (3, 0));
    assert_eq!(evidence.failure, Some(AdapterFailure::OutputByteLimit));
    assert!(evidence.stdout_flushed);
    let output = evidence.source.as_ref().expect("stopped source execution");
    assert_eq!(output.dispatched_calls(), 3);
    assert_eq!(
        output.boundary_failure().unwrap().phase,
        LiveBoundaryPhase::Host
    );
    assert!(matches!(
        output.output().state(),
        LiveOutputState::Stopped { .. }
    ));
}

#[test]
fn closed_io_failures_are_source_values_and_never_hidden_retries() {
    for (kind, expected) in [
        (ErrorKind::Interrupted, 11),
        (ErrorKind::WouldBlock, 12),
        (ErrorKind::Other, 13),
    ] {
        for operation in ["read", "write", "flush"] {
            let (result_type, expression) = match operation {
                "read" => ("ReadResult", "read_chunk(3_u32)"),
                "write" => ("WriteResult", "write_chunk(1_u8, [65_u8;4096], 3_u32)"),
                _ => ("FlushResult", "flush(1_u8)"),
            };
            let source = format!(
                "module main; use log_stream::read_chunk; use log_stream::write_chunk; use log_stream::flush; use log_stream::{result_type}; use log_stream::IoFailure; fn main() -> u8 !{{io}} {{ match {expression} {{ {result_type}::Failed(kind) => match kind {{ IoFailure::Interrupted => 11_u8, IoFailure::Unavailable => 12_u8, _ => 13_u8, }}, _ => 99_u8, }} }}"
            );
            let mut stdout = Sink {
                fail_write: Some((1, kind)),
                fail_flush: Some(kind),
                ..Sink::default()
            };
            let mut stderr = Sink::default();
            let evidence = run(
                source.as_bytes(),
                FailedRead(kind),
                &mut stdout,
                &mut stderr,
                9,
            );
            assert_return(&evidence, expected, IntegerWidth::W8, 1);
            assert!(stdout.bytes.is_empty() && stderr.bytes.is_empty());
            assert_eq!(
                (
                    evidence.stdout_bytes,
                    evidence.stderr_bytes,
                    evidence.stdout_flushed
                ),
                (0, 0, false)
            );
            assert_eq!(
                (stdout.writes, stdout.flushes),
                (
                    usize::from(operation == "write"),
                    usize::from(operation == "flush")
                )
            );
        }
    }
}

#[test]
fn failed_suffix_keeps_actual_prefix_and_failed_flush_is_not_success() {
    let mut stdout = Sink {
        first_prefix: Some(1),
        fail_write: Some((2, ErrorKind::Other)),
        ..Sink::default()
    };
    let mut stderr = Sink::default();
    let evidence = run(SUFFIX, io::empty(), &mut stdout, &mut stderr, 3);
    assert_return(&evidence, 99, IntegerWidth::W32, 2);
    assert_eq!(stdout.bytes, b"A");
    assert_eq!(
        (
            evidence.stdout_bytes,
            evidence.stdout_flushed,
            stdout.flushes
        ),
        (1, false, 0)
    );
    let source = b"module main; use log_stream::write_chunk; use log_stream::flush; use log_stream::FlushResult; fn main() -> u8 !{io} { write_chunk(1_u8,[65_u8;4096],1_u32); match flush(1_u8) { FlushResult::Failed(_) => 4_u8, _ => 0_u8, } }";
    let mut stdout = Sink {
        fail_flush: Some(ErrorKind::Other),
        ..Sink::default()
    };
    let evidence = run(source, io::empty(), &mut stdout, &mut stderr, 1);
    assert_return(&evidence, 4, IntegerWidth::W8, 2);
    assert_eq!(stdout.bytes, b"A");
    assert!(!evidence.stdout_flushed);
}

#[test]
fn output_ceiling_preserves_clipped_prefix_and_stops_without_a_source_return() {
    let source = b"module main; use log_stream::write_chunk; use log_stream::flush; fn main() -> u8 !{io} { write_chunk(1_u8,[65_u8;4096],3_u32); write_chunk(2_u8,[66_u8;4096],2_u32); flush(1_u8); 7_u8 }";
    let (mut stdout, mut stderr) = (Sink::default(), Sink::default());
    let evidence = run(source, io::empty(), &mut stdout, &mut stderr, 4);
    assert_eq!(stdout.bytes, b"AAA");
    assert_eq!(stderr.bytes, b"B");
    assert_eq!(
        (
            evidence.stdout_bytes,
            evidence.stderr_bytes,
            evidence.failure
        ),
        (3, 1, Some(AdapterFailure::OutputByteLimit))
    );
    assert!(!evidence.stdout_flushed);
    assert_eq!(stdout.flushes, 0);
    let output = evidence.source.as_ref().expect("stopped source execution");
    assert_eq!(output.dispatched_calls(), 2);
    assert_eq!(
        output.boundary_failure().unwrap().phase,
        LiveBoundaryPhase::Host
    );
    assert!(matches!(
        output.output().state(),
        LiveOutputState::Stopped { .. }
    ));
}

#[test]
fn later_stdout_write_invalidates_previous_flush_and_zero_cap_emits_nothing() {
    let source = b"module main; use log_stream::write_chunk; use log_stream::flush; fn main() -> u8 !{io} { write_chunk(1_u8,[65_u8;4096],1_u32); flush(1_u8); write_chunk(1_u8,[66_u8;4096],1_u32); 7_u8 }";
    let (mut stdout, mut stderr) = (Sink::default(), Sink::default());
    let evidence = run(source, io::empty(), &mut stdout, &mut stderr, 2);
    assert_return(&evidence, 7, IntegerWidth::W8, 3);
    assert_eq!(stdout.bytes, b"AB");
    assert!(!evidence.stdout_flushed);
    let (mut stdout, mut stderr) = (Sink::default(), Sink::default());
    let evidence = run(source, io::empty(), &mut stdout, &mut stderr, 0);
    assert_eq!(evidence.failure, Some(AdapterFailure::OutputByteLimit));
    assert_eq!((stdout.writes, stderr.writes, stdout.flushes), (0, 0, 0));
    assert!(stdout.bytes.is_empty() && stderr.bytes.is_empty());
    assert!(matches!(
        evidence.source.unwrap().output().state(),
        LiveOutputState::Stopped { .. }
    ));
}

struct SplitInput<'a> {
    chunks: &'a [&'a [u8]],
    reads: usize,
}

impl Read for SplitInput<'_> {
    fn read(&mut self, destination: &mut [u8]) -> io::Result<usize> {
        let chunk = self.chunks.get(self.reads).copied().unwrap_or_default();
        self.reads += 1;
        destination[..chunk.len()].copy_from_slice(chunk);
        Ok(chunk.len())
    }
}

struct ControllerCase<'a> {
    chunks: &'a [&'a [u8]],
    reads: usize,
    code: u128,
    stdout: &'a [u8],
    stdout_offers: &'a [&'a [u8]],
    stdout_flushes: usize,
    fail_stdout_flush: bool,
    diagnostic: &'a [u8],
}

fn controller_profile() -> (CompilationLimits, MachineLimits, AdmissionLimits) {
    // Same fixed compile, admission, output and reference work profile as the
    // bounded worker. This call supplies Rust handles directly.
    let compile = CompilationLimits {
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
    };
    let limits = MachineLimits::generous()
        .with_transitions(16_000_000)
        .with_value_elements(768_000_000)
        .with_value_bytes(1_073_741_824);
    let admission = AdmissionLimits::new(16_000_000, 10_000, 128).unwrap();
    (compile, limits, admission)
}

fn check_controller(source: &str, arguments: Vec<RuntimeValue>, case: ControllerCase<'_>) {
    let mut input = SplitInput {
        chunks: case.chunks,
        reads: 0,
    };
    let mut stdout = Sink {
        first_prefix: Some(3),
        fail_flush: case.fail_stdout_flush.then_some(ErrorKind::Other),
        ..Sink::default()
    };
    let mut stderr = Sink::default();
    let (compile, limits, admission) = controller_profile();
    let evidence = execute_controller(
        true,
        source.as_bytes(),
        TargetPointerWidth::W64,
        arguments,
        &mut input,
        &mut stdout,
        &mut stderr,
        8_388_608,
        compile,
        limits,
        &mut AdmissionBudget::new(admission),
        &mut AdmissionBudget::new(admission),
        ReferenceCostPolicy::ElementChargeV2,
    );

    // In these cases the diagnostic has one write and one flush.
    let calls = (case.reads + case.stdout_offers.len() + case.stdout_flushes + 2) as u64;
    assert_return(&evidence, case.code, IntegerWidth::W8, calls);
    assert_eq!(input.reads, case.reads);
    assert_eq!(stdout.bytes, case.stdout);
    assert_eq!(stderr.bytes, case.diagnostic);
    assert_eq!(
        stdout.offers.iter().map(Vec::as_slice).collect::<Vec<_>>(),
        case.stdout_offers
    );
    assert_eq!(stderr.offers, [case.diagnostic.to_vec()]);
    assert_eq!((stdout.flushes, stderr.flushes), (case.stdout_flushes, 1));
    assert_eq!(evidence.stdout_bytes, case.stdout.len() as u64);
    assert_eq!(evidence.stderr_bytes, case.diagnostic.len() as u64);
    assert_eq!(
        evidence.stdout_flushed,
        case.stdout_flushes == 1 && !case.fail_stdout_flush
    );

    let output = evidence.source.as_ref().unwrap().output();
    let summary = output.summary();
    assert_eq!(
        (summary.host_attempts, summary.host_responses),
        (calls, calls)
    );
    assert!(!summary.counter_overflow);
    let metrics = output.metrics();
    assert!((1..=limits.transitions()).contains(&metrics.transitions));
    assert!((1..=limits.value_elements()).contains(&metrics.value_elements));
    assert!((1..=limits.value_bytes()).contains(&metrics.value_bytes));
}

#[test]
fn real_log_controller_supplied_handles_preserve_report_and_stop_on_error() {
    let source = program::application_source().unwrap();
    let invocation = program::parse_args(&["--".into(), "-".into()]).unwrap();
    assert_eq!(invocation.input().as_os_str(), "-");
    assert!(invocation.is_stdin());
    let arguments = || invocation.arguments(TargetPointerWidth::W64);

    // Reordered fields and a read cut before the duration digit.
    let first = b"{\"level\":\"info\",\"service\":\"api\",\"duration_ms\":";
    let last = b"2}\n";
    let header = b"{\"groups\":[";
    let row = b"{\"service\":\"api\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2}";
    let end = b"]}\n";
    check_controller(&source, arguments(), ControllerCase {
        chunks: &[first, last],
        reads: 3, // two data reads and EOF
        code: 4,
        stdout: b"{\"groups\":[{\"service\":\"api\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2}]}\n",
        stdout_offers: &[header, &header[3..], row, end],
        stdout_flushes: 1,
        fail_stdout_flush: true,
        diagnostic: b"anvl-log: io line=1\n",
    });
    check_controller(
        &source,
        arguments(),
        ControllerCase {
            chunks: &[
                first,
                last,
                b"not json\n",
                b"{\"service\":\"later\",\"level\":\"info\",\"duration_ms\":1}\n",
            ],
            reads: 3, // malformed second line stops before the later record or EOF
            code: 2,
            stdout: b"",
            stdout_offers: &[],
            stdout_flushes: 0,
            fail_stdout_flush: false,
            diagnostic: b"anvl-log: json line=2\n",
        },
    );
}

#[test]
fn real_csv_controller_supplied_handles_preserve_rows_and_stop_on_error() {
    let source = csv::controller_source().unwrap();
    // Frozen first row, split inside the header and row CRLF, the UTF-8
    // scalar and doubled quote, and before the final digit of u32::MAX.
    let valid: &[&[u8]] = &[
        b"name,value\r",
        b"\n\"\xc3",
        b"\xa9\"",
        b"\"x\",\"429496729",
        b"5\"\r",
        b"\n",
    ];
    let row = b"{\"name\":\"\xc3\xa9\\\"x\",\"value\":4294967295}\n";
    check_controller(
        &source,
        vec![],
        ControllerCase {
            chunks: valid,
            reads: 7, // six data reads and EOF
            code: 4,
            stdout: row,
            stdout_offers: &[row, &row[3..]],
            stdout_flushes: 1,
            fail_stdout_flush: true,
            diagnostic: b"anvl-csv: io line=2\n",
        },
    );
    let mut late = valid.to_vec();
    late.extend_from_slice(&[b"bad,429496729", b"6\n", b"later,3\n"]);
    check_controller(
        &source,
        vec![],
        ControllerCase {
            chunks: &late,
            reads: 8, // stop on the overflow row, with the next row still unread
            code: 2,
            stdout: row,
            stdout_offers: &[row, &row[3..]],
            stdout_flushes: 1,
            fail_stdout_flush: false,
            diagnostic: b"anvl-csv: number line=3\n",
        },
    );
}

#[test]
fn csv_exact_batch_and_one_byte_over_drain_before_late_number_error() {
    let source = csv::controller_source().unwrap();
    let base = [b"name,value\n".as_slice(), &b"a,0\n".repeat(177)].concat();
    // 177 * 23 = 4071. Only a 25-byte final row fits, after JSON escaping.
    let prefix = b"{\"name\":\"a\",\"value\":0}\n".repeat(177);
    let cases: [(&[u8], &[u8], bool); 4] = [
        (b"api,0\n", b"{\"name\":\"api\",\"value\":0}\n", true),
        (b"apis,0\n", b"{\"name\":\"apis\",\"value\":0}\n", false),
        (b"a\\,0\n", b"{\"name\":\"a\\\\\",\"value\":0}\n", true),
        (b"aa\\,0\n", b"{\"name\":\"aa\\\\\",\"value\":0}\n", false),
    ];
    for (row, last, fits) in cases {
        let input = [base.as_slice(), row, b"bad,01\n"].concat();
        let stdout = [prefix.as_slice(), last].concat();
        // The sink accepts just three bytes of the first offer.
        let offers: Vec<&[u8]> = if fits {
            vec![&stdout, &stdout[3..]]
        } else {
            vec![&prefix, &prefix[3..], last]
        };
        check_controller(
            &source,
            vec![],
            ControllerCase {
                chunks: &[&input],
                reads: 1,
                code: 2,
                stdout: &stdout,
                stdout_offers: &offers,
                stdout_flushes: 1,
                fail_stdout_flush: false,
                diagnostic: b"anvl-csv: number line=180\n",
            },
        );
    }
}

fn csv_delivery(cap: usize, mode: adapter::Controller, expected_nodes: usize) {
    let data = [b"name,value\n".as_slice(), &b"a,0\n".repeat(323)].concat();
    let expected = b"{\"name\":\"a\",\"value\":0}\n".repeat(323);
    assert_eq!((data.len(), expected.len()), (1303, 7429));
    let chunks = data.chunks(cap).collect::<Vec<_>>();
    let mut input = SplitInput {
        chunks: &chunks,
        reads: 0,
    };
    let (mut stdout, mut stderr) = (Sink::default(), Sink::default());
    let (compile, limits, admission) = controller_profile();
    let mut budget = AdmissionBudget::new(admission);
    let evidence = adapter::execute_controller_with_mode(
        mode,
        csv::controller_source().unwrap().as_bytes(),
        TargetPointerWidth::W64,
        vec![],
        &mut input,
        &mut stdout,
        &mut stderr,
        8_388_608,
        compile,
        limits,
        &mut budget,
        &mut AdmissionBudget::new(admission),
        ReferenceCostPolicy::ElementChargeV2,
    );
    let source = evidence.source.as_ref().unwrap();
    let summary = source.output().summary();
    let counts = (
        summary.host_attempts,
        source.dispatched_calls(),
        summary.host_responses,
    );
    let io = (
        input.reads,
        stdout.writes,
        stdout.bytes.len(),
        stdout.flushes,
    );
    eprintln!(
        "cap={cap} nodes={} reads/writes/bytes/flushes={io:?} attempts/dispatches/responses={counts:?} boundary={:?}",
        budget.nodes_used(),
        source.boundary_failure()
    );
    assert_eq!(evidence.failure, None);
    assert!(!summary.counter_overflow);
    assert_eq!(evidence.stdout_bytes, stdout.bytes.len() as u64);
    assert_eq!(
        (stderr.writes, stderr.flushes, evidence.stderr_bytes),
        (0, 0, 0)
    );
    assert_eq!(budget.nodes_used(), expected_nodes);
    if cap == 1 && matches!(mode, adapter::Controller::Shared) {
        use anvl_elaborate::SourceExecutionError::Input;
        use anvl_runtime::{InvalidInput, TypedInputError::Admission};
        use anvl_semantic::{AdmissionError::Limit, AdmissionLimit::Nodes};

        assert_eq!(budget.nodes_used(), 16_000_000);
        let failure = source.boundary_failure().unwrap();
        assert_eq!(
            (failure.phase, failure.ordinal),
            (LiveBoundaryPhase::Response, 1391)
        );
        assert!(matches!(failure.reason, Input(Admission(Limit(Nodes)))));
        assert!(matches!(
            source.output().state(),
            LiveOutputState::Stopped {
                invalid: Some(InvalidInput::HostRequestMismatch),
                limit: None,
                ..
            }
        ));
        assert_eq!(counts, (1392, 1392, 1391));
        assert_eq!(io, (1116, 276, 6348, 0));
        assert!(!evidence.stdout_flushed);
        assert_eq!(stdout.bytes, expected[..6348]);
    } else {
        let (reads, writes, calls) = if cap == 1 {
            (1304, 323, 1628)
        } else {
            (2, 2, 5)
        };
        assert_eq!(io, (reads, writes, 7429, 1));
        assert_eq!(stdout.bytes, expected);
        assert!(evidence.stdout_flushed);
        assert_return(&evidence, 0, IntegerWidth::W8, calls);
        assert_eq!(counts, (calls, calls, calls));
    }
}

// W64 program admission alone, measured before any I/O. Keeping line state
// in the scanner loop saves 177 nodes, and looking back from each match arm
// for its own test saves 44. Stream charges are unchanged.
const CSV_SETUP_NODES: usize = 19_583;

#[test]
fn fragmented_csv_contiguous_control() {
    csv_delivery(4096, adapter::Controller::Shared, CSV_SETUP_NODES + 27_414);
    csv_delivery(
        4096,
        adapter::Controller::SharedBuffers,
        CSV_SETUP_NODES + 12_333,
    );
}

#[test]
fn fragmented_csv_legacy_response_exhaustion() {
    csv_delivery(1, adapter::Controller::Shared, 16_000_000);
}

#[test]
fn fragmented_csv_one_byte_reads_deliver_every_row() {
    csv_delivery(
        1,
        adapter::Controller::SharedBuffers,
        CSV_SETUP_NODES + 6_678_315,
    );
}
