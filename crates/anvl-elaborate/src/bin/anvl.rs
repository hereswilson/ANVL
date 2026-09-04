#![forbid(unsafe_code)]

use std::{env, fs, path::Path, process::ExitCode};

use anvl_elaborate::compile_source;
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;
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
    if arguments.next().is_some() || !matches!(command.as_str(), "check" | "run") {
        return Err(usage());
    }
    let mut bytes = Vec::new();
    fs::File::open(Path::new(&path))
        .and_then(|file| file.take(65_537).read_to_end(&mut bytes))
        .map_err(|error| format!("cannot read source: {error}"))?;
    let compiled = compile_source(&bytes, TargetPointerWidth::W64)?;
    let graph = compiled.graph;
    let program = compiled.program;
    if command == "check" {
        println!("checked: main");
        return Ok(());
    }

    let input = MachineInput::new([], [], [], MachineLimits::generous())
        .map_err(|error| format!("invalid execution input: {error:?}"))?;
    let direct = Interpreter::new(&graph, input.clone()).run();
    let lowered = SsaInterpreter::new(&program, input).run();
    if direct.semantic_observation() != lowered {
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
    "usage: anvl <check|run> FILE.anvl".into()
}
