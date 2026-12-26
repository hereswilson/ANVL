//! Assemble a standalone ANVL program, or project Rust's result for the same input.
#[path = "support/bootstrap.rs"]
mod bootstrap;
#[path = "support/bootstrap_checker.rs"]
mod bootstrap_checker;
#[cfg(feature = "cli")]
#[path = "support/bootstrap_program.rs"]
mod bootstrap_program;

use bootstrap_checker::Checked;

use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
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
        Checked::Unconnected(found) | Checked::Refused(found) => {
            let found = found.iter();
            found
                .map(|(code, (start, end))| format!("refused {code} {start} {end}"))
                .collect()
        }
    };
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// Check a program with the compiler parts written in ANVL, and show the first mistake as
/// `anvl check` does. A file that is not given as PATH=FILE is next to the main file or in
/// the library.
#[cfg(feature = "cli")]
fn check(main: &str, modules: &[String]) -> ExitCode {
    let start = std::time::Instant::now();
    let mut checker = bootstrap_program::Checker::new();
    let compiled = start.elapsed();
    let folder = Path::new(main)
        .parent()
        .unwrap_or(Path::new(""))
        .to_path_buf();
    let mut paths = BTreeMap::from([("main".to_string(), PathBuf::from(main))]);
    for module in modules {
        let (path, file) = module.split_once('=').expect("expected PATH=module.anvl");
        paths.insert(path.into(), file.into());
    }
    let read = |file: &Path| fs::read_to_string(file).expect("expected a UTF-8 source file");
    let mut given = vec![("main".to_string(), read(&paths["main"]))];
    for module in modules {
        let (path, _) = module.split_once('=').expect("this was looked at before");
        given.push((path.into(), read(&paths[path])));
    }
    let files = checker.with_imports(given, |path| {
        let name = format!("{}.anvl", path.replace("::", "/"));
        let places = [folder.join(&name), Path::new("library").join(&name)];
        let file = places.into_iter().find(|file| file.is_file())?;
        let source = read(&file);
        paths.insert(path.into(), file);
        Some(source)
    });
    let files = files.iter();
    let files: Vec<_> = files
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    let answer = checker.check(&files);
    let first = answer.lines.lines().next().unwrap_or("");
    let place = |module: &str, offset: usize| {
        let file = files.iter().find(|(path, _)| *path == module);
        let source = file.expect("a file of the program").1;
        let before = &source[..bootstrap_program::skip_blanks(source, offset)];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
        let path = paths[module].display().to_string().replace('\\', "/");
        format!("{path}:{line}:{column}")
    };
    let words: Vec<_> = first.splitn(5, ' ').collect();
    let number = |word: &str| word.parse().expect("a byte offset");
    match words.as_slice() {
        ["checked"] => {
            println!(
                "checked: {} files in {:.1?}, after {compiled:.0?} to compile the checker",
                answer.checked.len(),
                start.elapsed() - compiled
            );
            return ExitCode::SUCCESS;
        }
        ["error", module, end] => eprintln!("{}: this does not parse", place(module, number(end))),
        [code, module, start, _, types @ ..] => {
            let said = format!(
                "{}: {code} {}",
                place(module, number(start)),
                types.concat()
            );
            eprintln!("{}", said.trim_end());
        }
        _ => eprintln!("{first}"),
    }
    ExitCode::FAILURE
}

#[cfg(not(feature = "cli"))]
fn check(_: &str, _: &[String]) -> ExitCode {
    eprintln!("build this with `--features cli`");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    if let [mode, main, modules @ ..] = args.as_slice()
        && mode == "check"
    {
        return check(main, modules);
    }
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
            eprintln!("       bootstrap check main.anvl [PATH=module.anvl...]");
            return ExitCode::FAILURE;
        }
    };
    io::stdout().write_all(output.as_bytes()).unwrap();
    ExitCode::SUCCESS
}
