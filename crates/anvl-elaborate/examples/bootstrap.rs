//! Assemble a standalone ANVL program, or project Rust's result for the same input.
#[path = "support/bootstrap.rs"]
mod bootstrap;
#[path = "support/bootstrap_checker.rs"]
mod bootstrap_checker;

use bootstrap_checker::Checked;

use std::{
    env, fs,
    io::{self, Write},
    process::ExitCode,
};

/// The Rust side of names.anvl and types.anvl. Each module is given as PATH=FILE, and so
/// is the first file if other modules import it.
fn checked(mode: &str, main: &str, modules: &[String]) -> String {
    let read = |file: &str| fs::read_to_string(file).expect("expected a UTF-8 source file");
    let named = |file: &str| {
        let (path, file) = file.split_once('=').unwrap_or(("main", file));
        (path.to_string(), read(file))
    };
    let modules = modules.iter().map(|module| named(module));
    let files: Vec<_> = std::iter::once(named(main)).chain(modules).collect();
    let files: Vec<_> = files
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    let lines = if mode == "names" {
        bootstrap_checker::names(&files).map(|found| {
            described(found, |(lines, types)| {
                let types = types
                    .iter()
                    .map(|(start, end)| format!("type {start} {end}"));
                lines.iter().cloned().chain(types).collect()
            })
        })
    } else {
        bootstrap_checker::types(&files).map(|found| {
            described(found, |(types, _)| {
                let types = types.iter();
                types
                    .map(|((start, end), ty)| format!("{start} {end} {ty}"))
                    .collect()
            })
        })
    };
    lines.unwrap_or_else(|| "unparsed\n".into())
}

fn described<T>(found: Checked<T>, accepted: impl FnOnce(T) -> Vec<String>) -> String {
    let lines = match found {
        Checked::Accepted(found) => accepted(found),
        Checked::Refused(found) => {
            let found = found.iter();
            found
                .map(|(code, (start, end))| format!("refused {code} {start} {end}"))
                .collect()
        }
    };
    lines.iter().map(|line| format!("{line}\n")).collect()
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let output = match args.as_slice() {
        [mode] => bootstrap::program(mode),
        [mode, main, modules @ ..] if mode == "names" || mode == "types" => {
            checked(mode, main, modules)
        }
        [mode, path] => {
            let input = fs::read_to_string(path).expect("expected a UTF-8 source file");
            let Some(expected) = bootstrap::reference(mode, &input) else {
                eprintln!("no accepted Rust projection for {path}");
                return ExitCode::FAILURE;
            };
            expected
        }
        _ => {
            eprintln!("usage: bootstrap scan|values|parse|parse_places|recover [input.anvl]");
            eprintln!("       bootstrap names|types [PATH=]input.anvl [PATH=module.anvl...]");
            return ExitCode::FAILURE;
        }
    };
    io::stdout().write_all(output.as_bytes()).unwrap();
    ExitCode::SUCCESS
}
