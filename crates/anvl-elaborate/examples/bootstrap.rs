//! Assemble a standalone ANVL program, or project Rust's result for the same input.
#[path = "support/bootstrap.rs"]
mod bootstrap;
#[path = "support/bootstrap_names.rs"]
mod bootstrap_names;

use std::{
    env, fs,
    io::{self, Write},
    process::ExitCode,
};

/// The Rust side of names.anvl. Each module is given as PATH=FILE.
fn names(main: &str, modules: &[String]) -> String {
    let read = |file: &str| fs::read_to_string(file).expect("expected a UTF-8 source file");
    let mut files = vec![("main".to_string(), read(main))];
    for module in modules {
        let (path, file) = module.split_once('=').expect("expected PATH=FILE");
        files.push((path.into(), read(file)));
    }
    let files: Vec<_> = files
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    match bootstrap_names::names(&files) {
        None => "unparsed\n".into(),
        Some(bootstrap_names::Names::Accepted(lines, types)) => {
            let types = types
                .iter()
                .map(|(start, end)| format!("type {start} {end}\n"));
            lines
                .iter()
                .map(|line| format!("{line}\n"))
                .chain(types)
                .collect()
        }
        Some(bootstrap_names::Names::Refused(found)) => {
            let line = |(code, (start, end)): &(_, _)| format!("refused {code} {start} {end}\n");
            let lines = found.iter().map(line);
            lines.collect()
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let output = match args.as_slice() {
        [mode] => bootstrap::program(mode),
        [mode, main, modules @ ..] if mode == "names" => names(main, modules),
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
            eprintln!("       bootstrap names input.anvl [PATH=module.anvl...]");
            return ExitCode::FAILURE;
        }
    };
    io::stdout().write_all(output.as_bytes()).unwrap();
    ExitCode::SUCCESS
}
