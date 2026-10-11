use anvl_host::{
    Control, EngineKind, Execution, Failure, Grant, Invocation, Revocation, execute_worker,
    preflight,
};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, Read, Write};
use std::sync::{Arc, Mutex};

const MAX_INPUT: u64 = 2 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    schema: String,
    invocation_id: String,
    engine: EngineKind,
    module_base64: String,
    arguments: Vec<i64>,
    inout_offset: u32,
    inout_count: usize,
    now: u64,
    grant: Grant,
    revocations: Vec<Revocation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ControlFrame {
    schema: String,
    invocation_id: String,
    kind: String,
    sequence: u64,
}

#[derive(Serialize)]
struct Output<'a> {
    schema: &'static str,
    invocation_id: &'a str,
    kind: &'a str,
    sequence: u64,
    pid: u32,
    value: Option<u8>,
    class: Option<&'a str>,
    execution: Option<&'a Execution>,
}

#[derive(Serialize)]
struct PreflightOutput<'a> {
    schema: &'static str,
    invocation_id: &'a str,
    class: &'a str,
}

fn emit(output: &Arc<Mutex<std::io::Stdout>>, record: &Output<'_>) -> Result<(), Failure> {
    let mut output = output.lock().map_err(|_| Failure::WorkerCrash)?;
    serde_json::to_writer(&mut *output, record).map_err(|_| Failure::ProtocolViolation)?;
    output
        .write_all(b"\n")
        .and_then(|_| output.flush())
        .map_err(|_| Failure::ProtocolViolation)
}

fn class(failure: Failure) -> &'static str {
    match failure {
        Failure::LanguagePanic => "language_panic",
        Failure::CapabilityDenied => "capability_denied",
        Failure::CapabilityRevoked => "capability_revoked",
        Failure::Cancelled => "cancelled",
        Failure::DeadlineExceeded => "deadline_exceeded",
        Failure::FuelExhausted => "fuel_exhausted",
        Failure::GuestTrap => "guest_trap",
        Failure::ResourceExhausted => "resource_exhausted",
        Failure::WorkerCrash => "worker_crash",
        Failure::ProtocolViolation => "protocol_violation",
    }
}

fn main() {
    let arguments = std::env::args().collect::<Vec<_>>();
    let result = match arguments.as_slice() {
        [_, mode] if mode == "--sealed-worker" => run_worker(),
        [_, mode] if mode == "--preflight" => run_preflight(false),
        [_, mode] if mode == "--preflight-measured" => run_preflight(true),
        _ => Err(Failure::ProtocolViolation),
    };
    let code = result.unwrap_or_else(|failure| {
        eprintln!("restricted worker setup failed: {}", class(failure));
        2
    });
    std::process::exit(code);
}

fn request(reader: &mut impl BufRead) -> Result<(Request, Invocation), Failure> {
    let mut initial = String::new();
    let bytes = reader
        .read_line(&mut initial)
        .map_err(|_| Failure::ProtocolViolation)?;
    if bytes == 0 || bytes as u64 > MAX_INPUT || !initial.ends_with('\n') {
        return Err(Failure::ProtocolViolation);
    }
    let request: Request =
        serde_json::from_str(&initial).map_err(|_| Failure::ProtocolViolation)?;
    if request.schema != "anvl-host-request/0.1" || request.invocation_id.is_empty() {
        return Err(Failure::ProtocolViolation);
    }
    let module = base64::engine::general_purpose::STANDARD
        .decode(&request.module_base64)
        .map_err(|_| Failure::ProtocolViolation)?;
    let invocation = Invocation {
        id: request.invocation_id.clone(),
        module,
        arguments: request.arguments.clone(),
        inout_offset: request.inout_offset,
        inout_count: request.inout_count,
        now: request.now,
        grant: request.grant.clone(),
        revocations: request.revocations.clone(),
    };
    Ok((request, invocation))
}

fn run_preflight(measured: bool) -> Result<i32, Failure> {
    let mut reader = std::io::BufReader::new(std::io::stdin().take(MAX_INPUT + 1));
    let (_, invocation) = request(&mut reader)?;
    let result = preflight(&invocation);
    let terminal = result.map_or_else(class, |_| "accepted");
    serde_json::to_writer(
        std::io::stdout(),
        &PreflightOutput {
            schema: "anvl-host-preflight/0.1",
            invocation_id: &invocation.id,
            class: terminal,
        },
    )
    .map_err(|_| Failure::ProtocolViolation)?;
    println!();
    if measured {
        // Keep the cgroup alive until the supervisor reads its admission-completion peak.
        std::io::stdout()
            .flush()
            .map_err(|_| Failure::ProtocolViolation)?;
        let mut byte = [0];
        if reader
            .read(&mut byte)
            .map_err(|_| Failure::ProtocolViolation)?
            != 0
        {
            return Err(Failure::ProtocolViolation);
        }
    }
    Ok(if result.is_ok() { 0 } else { 2 })
}

fn run_worker() -> Result<i32, Failure> {
    let mut reader = std::io::BufReader::new(std::io::stdin().take(MAX_INPUT + 1));
    let (request, invocation) = request(&mut reader)?;
    let output = Arc::new(Mutex::new(std::io::stdout()));
    emit(
        &output,
        &Output {
            schema: "anvl-host-worker/0.1",
            invocation_id: &invocation.id,
            kind: "ready",
            sequence: 0,
            pid: std::process::id(),
            value: None,
            class: None,
            execution: None,
        },
    )?;
    let effect_output = output.clone();
    let effect_id = invocation.id.clone();
    let control = Control::supervised(move |sequence, value| {
        emit(
            &effect_output,
            &Output {
                schema: "anvl-host-worker/0.1",
                invocation_id: &effect_id,
                kind: "effect",
                sequence,
                pid: std::process::id(),
                value: Some(value),
                class: None,
                execution: None,
            },
        )
    });
    let reader_control = control.clone();
    let reader_id = invocation.id.clone();
    std::thread::spawn(move || {
        for line in reader.lines() {
            let Ok(line) = line else {
                reader_control.protocol_violation();
                return;
            };
            let Ok(frame) = serde_json::from_str::<ControlFrame>(&line) else {
                reader_control.protocol_violation();
                return;
            };
            if frame.schema != "anvl-host-control/0.1" || frame.invocation_id != reader_id {
                reader_control.protocol_violation();
                return;
            }
            let result = match frame.kind.as_str() {
                "continue" => reader_control.acknowledge(frame.sequence),
                "revoke" => reader_control.revoke_at(frame.sequence),
                "cancel" => reader_control.cancel_at(frame.sequence),
                _ => Err(Failure::ProtocolViolation),
            };
            if result.is_err() {
                reader_control.protocol_violation();
                return;
            }
        }
    });
    let result = execute_worker(request.engine, &invocation, control.clone());
    let (terminal, execution) = match &result {
        Ok(execution) if (0..=255).contains(&execution.encoded) => ("success", Some(execution)),
        Ok(execution) => ("language_panic", Some(execution)),
        Err(failure) => (class(*failure), None),
    };
    let final_sequence = control.trace().len() as u64 + 1;
    emit(
        &output,
        &Output {
            schema: "anvl-host-worker/0.1",
            invocation_id: &invocation.id,
            kind: "final",
            sequence: final_sequence,
            pid: std::process::id(),
            value: None,
            class: Some(terminal),
            execution,
        },
    )?;
    Ok(if result.is_ok() { 0 } else { 2 })
}
