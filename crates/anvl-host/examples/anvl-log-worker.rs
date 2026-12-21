//! Private diagnostic worker; never invoke as an uncontained public command.
#![cfg_attr(not(windows), forbid(unsafe_code))]
#![deny(unsafe_code)]
// Private supervised child: never synthesize a console for missing streams.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[path = "support/log_cli_adapter.rs"]
mod adapter;
#[path = "support/log_cli_containment.rs"]
mod containment;
#[path = "../../../examples/csv-to-jsonl/controller_source.rs"]
mod csv;
#[path = "support/log_cli_program.rs"]
mod program;

use anvl_elaborate::{CompilationLimits, ElaborationLimits};
use anvl_runtime::{
    IntegerWidth, LiveOutputState, MachineLimits, ReferenceCostPolicy, RuntimeValue,
    TargetPointerWidth, TypedOutcome,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fs::File,
    io::{self, Read, Write},
    process::ExitCode,
    time::Instant,
};

// Shared by both streams. Escaped group keys alone can use 4096 * 256 * 6 bytes.
const OUTPUT_BYTES: u64 = 8_388_608;
const COST_POLICY: ReferenceCostPolicy = ReferenceCostPolicy::ElementChargeV2;

fn main() -> std::process::ExitCode {
    // No stdout/stderr attempt before admission: even a diagnostic could block.
    // The external trusted launcher supplies wall-clock enforcement and reaping.
    if !containment::admitted() {
        return ExitCode::from(125);
    }
    #[cfg(windows)]
    let (stdin, stdout, stderr) = {
        use std::os::windows::io::AsHandle;
        // Safe owned duplicates preserve caller ownership. File I/O propagates
        // invalid-handle errors that Windows stdio can silently turn into success.
        let clone = |stream: std::os::windows::io::BorrowedHandle<'_>| {
            stream.try_clone_to_owned().map(File::from)
        };
        match (
            clone(io::stdin().as_handle()),
            clone(io::stdout().as_handle()),
            clone(io::stderr().as_handle()),
        ) {
            (Ok(input), Ok(output), Ok(error)) => (input, output, error),
            _ => return ExitCode::from(125),
        }
    };
    #[cfg(not(windows))]
    let (stdin, stdout, stderr) = (io::stdin().lock(), io::stdout().lock(), io::stderr().lock());
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    if args.len() < 2 {
        return ExitCode::from(125);
    }
    // Private launcher selection only. Never parse a work limit from log options.
    // Private bounds allow headroom over 12,793,775 transitions for a 64 KiB
    // line and 684,566,363 value elements for 128 distinct groups.
    let mode = args[0].to_str();
    let limits = match mode {
        Some("--receipt" | "--csv-receipt") => MachineLimits::generous()
            .with_transitions(16_000_000)
            .with_value_elements(768_000_000)
            .with_value_bytes(1_073_741_824),
        Some("--development-receipt") => MachineLimits::development(),
        _ => return ExitCode::from(125),
    };
    // Private launcher evidence, not an ANVL file API. Never overwrite a path.
    let Ok(mut receipt) = File::options().write(true).create_new(true).open(&args[1]) else {
        return ExitCode::from(125);
    };
    let started = Instant::now();
    let csv = mode == Some("--csv-receipt");
    let (code, mut evidence) = run(&args[2..], stdin, stdout, stderr, limits, csv);
    if csv {
        evidence["application"] = json!("csv");
    }
    evidence["work_limits"] = json!({
        "cost_policy": format!("{COST_POLICY:?}"),
        "transitions": limits.transitions(),
        "value_elements": limits.value_elements(),
        "value_bytes": limits.value_bytes(),
    });
    evidence["exit_code"] = json!(code);
    evidence["elapsed_ms"] = json!(started.elapsed().as_millis());
    evidence["diagnostic_memory_bytes"] = json!(containment::MEMORY_BYTES);
    evidence["output_byte_ceiling"] = json!(OUTPUT_BYTES);
    let Ok(bytes) = serde_json::to_vec(&evidence) else {
        return ExitCode::from(125);
    };
    if bytes.len() > 16_384
        || receipt
            .write_all(&bytes)
            .and_then(|_| receipt.flush())
            .is_err()
    {
        return ExitCode::from(125);
    }
    ExitCode::from(code)
}

fn run(
    args: &[OsString],
    stdin: impl Read + 'static,
    stdout: impl Write,
    mut stderr: impl Write,
    limits: MachineLimits,
    csv: bool,
) -> (u8, Value) {
    // CSV accepts only "-- INPUT". Share the selected-path checks with log.
    let invocation = if csv && (args.len() != 2 || args[0] != "--") {
        Err(program::InvocationError)
    } else {
        program::parse_args(args)
    };
    let Ok(invocation) = invocation else {
        // Exact redacted invocation contract, no recursive reporting on failure.
        let written = stderr
            .write_all(if csv {
                b"anvl-csv: invocation line=0\n"
            } else {
                b"anvl-log: invocation line=0\n"
            })
            .is_ok();
        return (
            3,
            json!({"state":"invocation", "diagnostic_written":written}),
        );
    };
    let input: Box<dyn Read> = if invocation.is_stdin() {
        Box::new(stdin)
    } else {
        // The only selected-input open, already inside verified containment.
        match File::open(invocation.input()) {
            Ok(file) => Box::new(file),
            Err(_) => {
                let written = stderr
                    .write_all(if csv {
                        b"anvl-csv: io line=0\n"
                    } else {
                        b"anvl-log: io line=0\n"
                    })
                    .is_ok();
                return (
                    4,
                    json!({"state":"input_open_failed", "diagnostic_written":written}),
                );
            }
        }
    };
    let (source, arguments) = if csv {
        (csv::controller_source().ok(), Vec::new())
    } else {
        (
            program::application_source().ok(),
            invocation.arguments(TargetPointerWidth::W64),
        )
    };
    let Some(source) = source else {
        return (125, json!({"state":"source_assembly_failed"}));
    };
    // Compiling the fixed controller is independent of input size and run mode.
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
    let budget = || AdmissionBudget::new(AdmissionLimits::new(16_000_000, 10_000, 128).unwrap());
    let result = adapter::execute_controller(
        true,
        source.as_bytes(),
        TargetPointerWidth::W64,
        arguments,
        input,
        stdout,
        stderr,
        OUTPUT_BYTES,
        compile,
        limits,
        &mut budget(),
        &mut budget(),
        COST_POLICY,
    );
    let mut evidence = json!({"state":"source_rejected", "source_bytes":source.len(),
        "stdout_bytes":result.stdout_bytes, "stderr_bytes":result.stderr_bytes,
        "stdout_flushed":result.stdout_flushed, "validated_return":null,
        "adapter_failure":result.failure.map(|f| format!("{f:?}")), "boundary_failure":null});
    let Ok(live) = result.source else {
        return (125, evidence);
    };
    let output = live.output();
    let metrics = output.metrics();
    evidence["metrics"] = json!({"transitions":metrics.transitions,
        "maximum_continuations":metrics.maximum_continuations, "maximum_locals":metrics.maximum_locals,
        "maximum_call_frames":metrics.maximum_call_frames, "heap_objects":metrics.heap_objects,
        "value_bytes":metrics.value_bytes, "value_elements":metrics.value_elements});
    evidence["dispatched_calls"] = json!(live.dispatched_calls());
    evidence["host_attempts"] = json!(output.summary().host_attempts);
    evidence["host_responses"] = json!(output.summary().host_responses);
    if let Some(failure) = live.boundary_failure() {
        evidence["boundary_failure"] =
            json!({"ordinal":failure.ordinal,"phase":format!("{:?}",failure.phase)});
    }
    let code = match output.state() {
        LiveOutputState::Complete {
            outcome: TypedOutcome::Return(value),
            inout,
        } if inout.is_empty() => {
            evidence["state"] = json!("complete");
            match value.payload() {
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: code @ (0 | 2 | 4 | 5),
                } => {
                    evidence["validated_return"] = json!(*code as u8);
                    *code as u8
                }
                _ => 125,
            }
        }
        LiveOutputState::Stopped { limit, invalid, .. } => {
            evidence["state"] = json!("stopped");
            evidence["limit"] = json!(limit.as_ref().map(|v| format!("{v:?}")));
            evidence["invalid"] = json!(invalid.as_ref().map(|v| format!("{v:?}")));
            125
        }
        LiveOutputState::Rejected { .. } => {
            evidence["state"] = json!("output_rejected");
            125
        }
        _ => {
            evidence["state"] = json!("non_return_outcome");
            125
        }
    };
    // An OS zero is minted only from validated ANVL completion plus its effects.
    // Application errors may legitimately have no successful stdout flush.
    if live.boundary_failure().is_some()
        || result.failure.is_some()
        || output.summary().counter_overflow
        || (code == 0 && !result.stdout_flushed)
    {
        return (125, evidence);
    }
    (code, evidence)
}
