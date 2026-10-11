//! 8MiB qualification candidate: actual ANVL writes, bounded sinks, no OS claim.
#![forbid(unsafe_code)]
#[path = "../examples/support/log_cli_adapter.rs"]
mod adapter;
use anvl_elaborate::CompilationLimits;
use anvl_runtime::{
    IntegerWidth, LiveOutputState, MachineLimits, RuntimeValue, TargetPointerWidth, TypedOutcome,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::io::{self, Write};

#[derive(Default)]
struct Sink {
    bytes: usize,
    writes: usize,
    flushes: usize,
}
impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        assert!(!bytes.is_empty() && bytes.len() <= 4096);
        assert!(bytes.iter().all(|byte| *byte == b'A'));
        self.bytes += bytes.len();
        self.writes += 1;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        Ok(())
    }
}

#[test]
fn eight_mib_is_shared_across_channels_and_clips_only_the_accepted_prefix() {
    const CAP: u64 = 8 * 1024 * 1024;
    for (ceiling, extra, complete, stderr_bytes) in [
        (CAP, false, true, 4096),
        (CAP - 1, false, false, 4095),
        (CAP, true, false, 4096),
    ] {
        let tail = if extra {
            "write_chunk(2_u8, bytes, 1_u32);"
        } else {
            ""
        };
        let source = format!(
            "module main; use log_stream::write_chunk; use log_stream::flush; fn main() -> u8 !{{io, panic}} {{ let bytes = [65_u8;4096]; var i = 0_u32; while i < 2047_u32 {{ write_chunk(1_u8, bytes, 4096_u32); i = i + 1_u32; }}; write_chunk(2_u8, bytes, 4096_u32); {tail} flush(1_u8); flush(2_u8); 7_u8 }}"
        );
        let (mut stdout, mut stderr) = (Sink::default(), Sink::default());
        // Harness-only work/admission allowance for 2048 fixed chunks. No
        // default, worker profile, host request or OS limit is changed.
        let budget =
            || AdmissionBudget::new(AdmissionLimits::new(128_000_000, 20_000, 128).unwrap());
        let result = adapter::execute_source(
            source.as_bytes(),
            TargetPointerWidth::W64,
            vec![],
            io::empty(),
            &mut stdout,
            &mut stderr,
            ceiling,
            CompilationLimits::default(),
            MachineLimits::generous()
                .with_value_elements(64_000_000)
                .with_value_bytes(1_073_741_824),
            &mut budget(),
            &mut budget(),
        );
        assert_eq!(stdout.bytes, 2047 * 4096);
        assert_eq!(stderr.bytes, stderr_bytes);
        assert_eq!((stdout.writes, stderr.writes), (2047, 1));
        assert_eq!(
            (result.stdout_bytes, result.stderr_bytes),
            (stdout.bytes as u64, stderr.bytes as u64)
        );
        let source = result.source.as_ref().expect("source envelope");
        if complete {
            assert!(source.boundary_failure().is_none());
            assert_eq!(result.failure, None);
            let LiveOutputState::Complete {
                outcome: TypedOutcome::Return(value),
                ..
            } = source.output().state()
            else {
                panic!("{result:?}")
            };
            assert_eq!(
                value.payload(),
                &RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 7
                }
            );
            assert_eq!((stdout.flushes, stderr.flushes), (1, 1));
            assert!(result.stdout_flushed);
            assert_eq!(source.dispatched_calls(), 2050);
        } else {
            assert_eq!(
                result.failure,
                Some(adapter::AdapterFailure::OutputByteLimit)
            );
            assert!(matches!(
                source.output().state(),
                LiveOutputState::Stopped { .. }
            ));
            assert_eq!((stdout.flushes, stderr.flushes), (0, 0));
            assert!(!result.stdout_flushed);
            assert_eq!(source.dispatched_calls(), if extra { 2049 } else { 2048 });
        }
    }
}
