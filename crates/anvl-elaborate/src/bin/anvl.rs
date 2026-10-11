#![forbid(unsafe_code)]

use std::{env, fs, path::Path, process::ExitCode};

use anvl_elaborate::{CompilationLimits, compile_source_with_admission_and_diagnostics};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, ParameterMode,
    ReferenceCostPolicy, RuntimeValue, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
use anvl_ssa::{SsaInterpreter, SsaType};
use anvl_type::{CanonicalType, PrimitiveType};
use std::io::Read;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("anvl: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut arguments = env::args_os().skip(1);
    let command = arguments
        .next()
        .and_then(|value| value.into_string().ok())
        .ok_or_else(usage)?;
    let path = arguments.next().ok_or_else(usage)?;
    let mut limits = [100_000_000, 10_000_000, 256];
    let mut machine_limits = MachineLimits::generous()
        .with_transitions(1_000_000_000)
        .with_value_elements(1_000_000_000)
        .with_value_bytes(2_000_000_000);
    let mut values = Vec::new();
    while let Some(argument) = arguments.next() {
        let text = argument.to_str().ok_or_else(usage)?;
        if text == "--admission-budget" {
            let limit_text = arguments.next().ok_or_else(usage)?;
            let parts = limit_text
                .to_str()
                .ok_or_else(usage)?
                .split(',')
                .collect::<Vec<_>>();
            if parts.len() != 3 {
                return Err(usage());
            }
            for (limit, part) in limits.iter_mut().zip(parts) {
                *limit = usize::try_from(positive_limit(part, text)?).map_err(|_| usage())?;
            }
        } else if text.starts_with("--") {
            let limit_text = arguments.next().ok_or_else(usage)?;
            let value = positive_limit(limit_text.to_str().ok_or_else(usage)?, text)?;
            if text == "--transitions" {
                machine_limits = machine_limits.with_transitions(value);
                continue;
            }
            let value = usize::try_from(value)
                .map_err(|_| format!("{text} is too large for this machine"))?;
            machine_limits = match text {
                "--frames" => machine_limits.with_frames(value),
                "--continuations" => machine_limits.with_continuations(value),
                "--locals" => machine_limits.with_locals(value),
                "--heap-objects" => machine_limits.with_heap_objects(value),
                "--value-bytes" => machine_limits.with_value_bytes(value),
                "--value-elements" => machine_limits.with_value_elements(value),
                "--value-depth" => machine_limits.with_value_depth(value),
                "--trace-events" => machine_limits.with_trace_events(value),
                "--allocator-requests" => machine_limits.with_allocator_requests(value),
                "--host-requests" => machine_limits.with_host_requests(value),
                "--report-frames" => machine_limits.with_report_frames(value),
                _ => return Err(usage()),
            };
        } else {
            if values.len() == 128 {
                return Err(usage());
            }
            values.push(argument);
        }
    }
    let mut budget = AdmissionBudget::new(
        AdmissionLimits::new(limits[0], limits[1], limits[2]).ok_or_else(usage)?,
    );
    if values.len() > 128
        || (command == "check" && !values.is_empty())
        || !matches!(command.as_str(), "check" | "run")
    {
        return Err(usage());
    }
    let mut bytes = Vec::new();
    fs::File::open(Path::new(&path))
        .and_then(|file| {
            file.take(CompilationLimits::ordinary_programs().max_source_bytes as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|error| format!("cannot read source: {error}"))?;
    let mut diagnostic = None;
    let compiled = compile_source_with_admission_and_diagnostics(
        &bytes,
        TargetPointerWidth::W64,
        &mut budget,
        &mut diagnostic,
    )
    .map_err(|error| {
        let hint = match &error {
            anvl_elaborate::CheckedCompilationError::Link(anvl_ssa::LoweringError::Admission(
                reason,
            )) => admission_hint(reason),
            _ => String::new(),
        };
        if let Some(issue) = diagnostic {
            let offset = bytes
                .get(issue.offset..)
                .and_then(|tail| tail.iter().position(|byte| !byte.is_ascii_whitespace()))
                .map_or(issue.offset, |next| issue.offset + next);
            let source = anvl_syntax::SourceText::new(bytes);
            let position = source
                .position(offset)
                .map(|position| position.human())
                .unwrap_or(anvl_syntax::HumanPosition { line: 1, column: 1 });
            format!(
                "source admission failed: {}:{}:{}: {}: {}",
                Path::new(&path).display(),
                position.line,
                position.column,
                issue.code,
                issue.message
            )
        } else {
            format!("source admission failed: {error:?}{hint}")
        }
    })?;
    let graph = compiled.graph;
    let program = compiled.program;
    if command == "check" {
        println!("checked: main");
        return Ok(());
    }

    let signature = program
        .functions()
        .iter()
        .find(|function| function.function().subject() == program.entry())
        .ok_or("missing entry signature")?
        .function()
        .signature();
    if values.len() != signature.parameters().len()
        || signature
            .parameter_modes()
            .iter()
            .any(|mode| *mode != ParameterMode::Read)
    {
        return Err("run arguments must match read-only scalar entry parameters".into());
    }
    let values = values
        .iter()
        .zip(signature.parameters())
        .map(|(value, ty)| {
            let value = value.to_str().ok_or("invalid argument encoding")?;
            match ty {
                SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8))
                    if !value.is_empty()
                        && value.len() <= 3
                        && value.bytes().all(|byte| byte.is_ascii_digit()) =>
                {
                    value
                        .parse::<u8>()
                        .map(|value| RuntimeValue::Unsigned {
                            width: IntegerWidth::W8,
                            value: value.into(),
                        })
                        .map_err(|_| "expected decimal u8 argument (0..255)")
                }
                SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool)) => value
                    .parse::<bool>()
                    .map(RuntimeValue::Bool)
                    .map_err(|_| "expected true or false argument"),
                _ => Err("run supports only decimal u8 and true/false read arguments"),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let context = program.nominal_context().ok_or("missing checked context")?;
    let values = values
        .into_iter()
        .zip(signature.parameters())
        .map(|(value, ty)| {
            let SsaType::Language(ty) = ty else {
                return Err("run supports only language scalar arguments".to_owned());
            };
            // Parsing above accepts only primitive scalars; no recursive type clone.
            ValidatedValue::from_untyped(
                value,
                ty.clone(),
                context.clone(),
                TargetPointerWidth::W64,
                &mut budget,
            )
            .map_err(|error| {
                format!(
                    "argument admission failed: {error:?}{}",
                    admission_hint(&error)
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let input = MachineInput::from_typed(
        values,
        [],
        [],
        machine_limits,
        context.clone(),
        program.entry(),
        TargetPointerWidth::W64,
        &mut budget,
    )
    .map_err(|error| {
        let hint = match &error {
            anvl_runtime::TypedInputError::Admission(reason) => admission_hint(reason),
            _ => String::new(),
        };
        format!("invalid execution input: {error:?}{hint}")
    })?;
    let direct = Interpreter::new_with_admitted_input(&graph, input.clone())
        .map_err(|error| {
            format!(
                "reference input admission failed: {error:?}{}",
                admission_hint(&error)
            )
        })?
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
        .run()
        .into_semantic_observation();
    let lowered = SsaInterpreter::new_with_admitted_input(&program, input)
        .map_err(|error| {
            format!(
                "SSA input admission failed: {error:?}{}",
                admission_hint(&error)
            )
        })?
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
        .run_with_typed_output(&mut budget)
        .map_err(|error| match error {
            anvl_ssa::TypedExecutionError::BeforeExecution(reason) => {
                format!(
                    "SSA input admission failed: {reason:?}{}",
                    admission_hint(&reason)
                )
            }
            anvl_ssa::TypedExecutionError::AfterExecution(failure) => {
                output_failure("SSA", &failure.reason)
            }
        })?
        .into_output();
    // This source-owned reference graph supports structural checking, not a
    // claim of independently authenticated reference execution provenance.
    let direct = direct
        .validate_structure(
            context,
            program.entry(),
            TargetPointerWidth::W64,
            &mut budget,
        )
        .map_err(|failure| output_failure("reference", &failure.reason))?;
    let recover = |output| match output {
        anvl_runtime::StructurallyValidatedOutput::Complete(output) => output.into_observation(),
        anvl_runtime::StructurallyValidatedOutput::Stopped(observation) => observation,
    };
    let direct = recover(direct);
    let lowered = recover(lowered);
    let agree = direct == lowered;
    let stops = [
        ("reference", direct.limit()),
        ("checked SSA", lowered.limit()),
    ]
    .into_iter()
    .filter_map(|(engine, limit)| limit.map(|limit| limit_message(engine, limit)))
    .collect::<Vec<_>>();
    if !stops.is_empty() {
        return Err(stops.join("; "));
    }
    if !agree {
        return Err("reference and checked SSA execution disagree".into());
    }
    match direct.outcome() {
        Some(Outcome::Return(value)) => println!("{}", display_value(value)?),
        Some(Outcome::Panic(info)) => {
            return Err(format!("program panicked: {:?}", info.payload()));
        }
        Some(Outcome::ResourceAbort(reason)) => {
            return Err(format!("program exhausted a resource: {reason:?}"));
        }
        None => return Err("execution did not produce a complete outcome".into()),
    }
    Ok(())
}

fn admission_hint(reason: &AdmissionError) -> String {
    match reason {
        AdmissionError::Limit(AdmissionLimit::CounterOverflow) => {
            "; admission engine hit CounterOverflow; finite counters cannot be raised".into()
        }
        AdmissionError::Limit(limit) => format!(
            "; admission engine hit {limit:?}; raise --admission-budget NODES,INSTANTIATIONS,DEPTH"
        ),
        _ => String::new(),
    }
}

fn output_failure(engine: &str, reason: &anvl_runtime::OutputValidationError) -> String {
    let hint = match reason {
        anvl_runtime::OutputValidationError::Admission(reason) => admission_hint(reason),
        _ => String::new(),
    };
    format!(
        "{engine} post-execution output validation failed: {reason:?}; execution was not retried{hint}"
    )
}

fn limit_message(engine: &str, limit: anvl_runtime::EvaluationLimit) -> String {
    use anvl_runtime::EvaluationLimit as L;
    let flag = match limit {
        L::Transitions => "--transitions",
        L::Frames => "--frames",
        L::Continuations => "--continuations",
        L::Locals => "--locals",
        L::HeapObjects => "--heap-objects",
        L::ValueBytes => "--value-bytes",
        L::ValueElements => "--value-elements",
        L::ValueDepth => "--value-depth",
        L::TraceEvents => "--trace-events",
        L::AllocatorRequests => "--allocator-requests",
        L::HostRequests => "--host-requests",
        L::ReportFrames => "--report-frames",
        L::CounterOverflow => {
            return format!(
                "{engine} engine hit CounterOverflow; finite counters cannot be raised"
            );
        }
    };
    format!("{engine} engine hit {limit:?}; raise {flag}")
}

fn display_value(value: &RuntimeValue) -> Result<String, String> {
    match value {
        RuntimeValue::Unit => Ok("()".into()),
        RuntimeValue::Bool(value) => Ok(value.to_string()),
        RuntimeValue::Character(value) => Ok(value.to_string()),
        RuntimeValue::Signed { value, .. } => Ok(value.to_string()),
        RuntimeValue::Unsigned { value, .. } => Ok(value.to_string()),
        RuntimeValue::Text(value) => Ok(value.to_string()),
        _ => Err("the CLI cannot yet render this result type".into()),
    }
}

fn usage() -> String {
    "usage: anvl check FILE.anvl [LIMITS] | anvl run FILE.anvl [LIMITS] [SCALAR_ARGS...]\nLIMITS: --admission-budget NODES,INSTANTIATIONS,DEPTH; --transitions N; --frames N; --continuations N; --locals N; --heap-objects N; --value-bytes N; --value-elements N; --value-depth N; --trace-events N; --allocator-requests N; --host-requests N; --report-frames N (all limits must be positive finite integers)".into()
}

fn positive_limit(text: &str, flag: &str) -> Result<u64, String> {
    if !text.is_empty()
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && let Ok(value) = text.parse::<u64>()
        && value > 0
    {
        return Ok(value);
    }
    Err(format!("{flag} requires a positive finite integer"))
}
