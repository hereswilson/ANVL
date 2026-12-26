//! Assemble a standalone ANVL program, or project Rust's result for the same input.
#[path = "support/bootstrap.rs"]
mod bootstrap;

use std::{
    env, fs,
    io::{self, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let output = match args.as_slice() {
        [mode] => bootstrap::program(mode),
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
            return ExitCode::FAILURE;
        }
    };
    io::stdout().write_all(output.as_bytes()).unwrap();
    ExitCode::SUCCESS
}
