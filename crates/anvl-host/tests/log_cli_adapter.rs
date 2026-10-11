//! Literal source witnesses over supplied in-memory handles, not CLI containment.
#![forbid(unsafe_code)]

#[path = "../examples/support/log_cli_adapter.rs"]
mod adapter;

use adapter::{AdapterEvidence, AdapterFailure, execute_source};
use anvl_elaborate::{CompilationLimits, LiveBoundaryPhase};
use anvl_runtime::{
    IntegerWidth, LiveOutputState, MachineLimits, RuntimeValue, TargetPointerWidth, TypedOutcome,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::io::{self, Cursor, ErrorKind, Read, Write};

#[derive(Default)]
struct Sink {
    bytes: Vec<u8>,
    writes: usize,
    flushes: usize,
    first_prefix: Option<usize>,
    fail_write: Option<(usize, ErrorKind)>,
    fail_flush: Option<ErrorKind>,
}

impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes += 1;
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
