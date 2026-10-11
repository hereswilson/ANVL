#![forbid(unsafe_code)]

use std::{env, fs, path::Path, process::ExitCode};

use anvl_elaborate::compile_source_with_admission_and_diagnostics;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, ParameterMode, RuntimeValue,
    TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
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
    if arguments.next().as_deref() != Some(std::ffi::OsStr::new("--admission-budget")) {
        return Err(usage());
    }
    let limit_text = arguments.next().ok_or_else(usage)?;
    let parts = limit_text
        .to_str()
        .ok_or_else(usage)?
        .splitn(4, ',')
        .collect::<Vec<_>>();
    if parts.len() != 3 {
        return Err(usage());
    }
    let mut limits = [0; 3];
    for (limit, text) in limits.iter_mut().zip(parts) {
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(usage());
        }
        *limit = text.parse::<usize>().map_err(|_| usage())?;
    }
    let mut budget = AdmissionBudget::new(
        AdmissionLimits::new(limits[0], limits[1], limits[2]).ok_or_else(usage)?,
    );
    let values = arguments.take(129).collect::<Vec<_>>();
    if values.len() > 128
        || (command == "check" && !values.is_empty())
        || !matches!(command.as_str(), "check" | "run")
    {
        return Err(usage());
    }
    let mut bytes = Vec::new();
    fs::File::open(Path::new(&path))
        .and_then(|file| file.take(65_537).read_to_end(&mut bytes))
        .map_err(|error| format!("cannot read source: {error}"))?;
    let mut diagnostic = None;
    let compiled = compile_source_with_admission_and_diagnostics(
        &bytes,
        TargetPointerWidth::W64,
        &mut budget,
        &mut diagnostic,
    )
    .map_err(|error| {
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
            format!("source admission failed: {error:?}")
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
            .map_err(|error| format!("argument admission failed: {error:?}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let input = MachineInput::from_typed(
        values,
        [],
        [],
        MachineLimits::generous(),
        context.clone(),
        program.entry(),
        TargetPointerWidth::W64,
        &mut budget,
    )
    .map_err(|error| format!("invalid execution input: {error:?}"))?;
    let direct = Interpreter::new_with_admitted_input(&graph, input.clone())
        .map_err(|error| format!("reference input admission failed: {error:?}"))?
        .run()
        .into_semantic_observation();
    let lowered = SsaInterpreter::new_with_admitted_input(&program, input)
        .map_err(|error| format!("SSA input admission failed: {error:?}"))?
        .run_with_typed_output(&mut budget)
        .map_err(|error| match error {
            anvl_ssa::TypedExecutionError::BeforeExecution(reason) => {
                format!("SSA input admission failed: {reason:?}")
            }
            anvl_ssa::TypedExecutionError::AfterExecution(failure) => format!(
                "SSA post-execution output validation failed: {:?}; execution was not retried",
                failure.reason
            ),
        })?
        .into_output();
    // This source-owned reference graph supports structural checking, not a
    // claim of independently authenticated reference execution provenance.
    let direct = direct.validate_structure(context, program.entry(), TargetPointerWidth::W64, &mut budget)
        .map_err(|failure| format!("reference post-execution output validation failed: {:?}; execution was not retried", failure.reason))?;
    let recover = |output| match output {
        anvl_runtime::StructurallyValidatedOutput::Complete(output) => output.into_observation(),
        anvl_runtime::StructurallyValidatedOutput::Stopped(observation) => observation,
    };
    let direct = recover(direct);
    let lowered = recover(lowered);
    if direct != lowered {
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
    "usage: anvl check FILE.anvl --admission-budget NODES,INSTANTIATIONS,DEPTH | anvl run FILE.anvl --admission-budget NODES,INSTANTIATIONS,DEPTH [SCALAR_ARGS...] (all budget values must be positive)".into()
}
