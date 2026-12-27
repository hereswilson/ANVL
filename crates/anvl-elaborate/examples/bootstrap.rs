//! Assemble a standalone ANVL program, or project Rust's result for the same input.
#[path = "support/bootstrap.rs"]
mod bootstrap;
#[path = "support/bootstrap_checker.rs"]
mod bootstrap_checker;
#[cfg(feature = "cli")]
#[path = "support/bootstrap_program.rs"]
mod bootstrap_program;
#[cfg(feature = "cli")]
#[path = "support/bootstrap_steps.rs"]
mod bootstrap_steps;

use bootstrap_checker::Checked;

#[cfg(feature = "cli")]
use std::time::Instant;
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

/// The files of a program by the names of their modules, and where each of them is.
#[cfg(feature = "cli")]
struct Program {
    files: Vec<(String, String)>,
    paths: BTreeMap<String, PathBuf>,
}

#[cfg(feature = "cli")]
impl Program {
    /// Find all files. One that is not given as PATH=FILE is next to the main file or in the
    /// library.
    fn find(checker: &mut bootstrap_program::Checker, main: &str, modules: &[String]) -> Self {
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
        Self { files, paths }
    }

    fn files(&self) -> Vec<(&str, &str)> {
        let files = self.files.iter();
        files
            .map(|(path, source)| (path.as_str(), source.as_str()))
            .collect()
    }

    fn place(&self, module: &str, offset: usize) -> String {
        let file = self.files.iter().find(|(path, _)| path == module);
        let source = &file.expect("a file of the program").1;
        let before = &source[..bootstrap_program::skip_blanks(source, offset)];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
        let path = self.paths[module].display().to_string().replace('\\', "/");
        format!("{path}:{line}:{column}")
    }

    /// Show the first mistake as `anvl check` does.
    fn show(&self, first: &str) {
        let words: Vec<_> = first.splitn(5, ' ').collect();
        let number = |word: &str| word.parse().expect("a byte offset");
        match words.as_slice() {
            ["error", module, end] => {
                eprintln!("{}: this does not parse", self.place(module, number(end)));
            }
            ["refused", module, start, _, why @ ..] => {
                let place = self.place(module, number(start));
                let what = match why.concat().as_str() {
                    "elements" => "an array of owned values",
                    "changed" => "changing a part of a value that also holds owned ones",
                    "one name" => "a pattern after `let`",
                    "no loop" => "`break` or `continue` without a loop",
                    "function" => "this function as a value",
                    "taken" => "`take` in front of a value without a name",
                    "compared" => "a text or a fraction in a pattern",
                    "lent" => "passing a part of a variable as `inout`",
                    "memory" => "a function that says when the memory runs out",
                    _ => "a main function with type parameters",
                };
                eprintln!("{place}: not possible yet: {what}");
            }
            [code, module, start, _, types @ ..] => {
                let place = self.place(module, number(start));
                eprintln!(
                    "{}",
                    format!("{place}: {code} {}", types.concat()).trim_end()
                );
            }
            _ => eprintln!("{first}"),
        }
    }
}

/// Check a program with the compiler parts written in ANVL.
#[cfg(feature = "cli")]
fn check(main: &str, modules: &[String]) -> ExitCode {
    let start = Instant::now();
    let mut checker = bootstrap_program::Checker::new();
    let compiled = start.elapsed();
    let program = Program::find(&mut checker, main, modules);
    let answer = checker.check(&program.files());
    let first = answer.lines.lines().next().unwrap_or("");
    if first == "checked" {
        println!(
            "checked: {} files in {:.1?}, after {compiled:.0?} to compile the checker",
            answer.checked.len(),
            start.elapsed() - compiled
        );
        return ExitCode::SUCCESS;
    }
    program.show(first);
    ExitCode::FAILURE
}

/// Check a program and turn it into steps, both in ANVL.
#[cfg(feature = "cli")]
fn lowered(main: &str, modules: &[String]) -> Option<(Program, String)> {
    let mut checker = bootstrap_program::Checker::new();
    let program = Program::find(&mut checker, main, modules);
    let files = program.files();
    let answer = checker.check(&files);
    let first = answer.lines.lines().next().unwrap_or("");
    if first != "checked" {
        program.show(first);
        return None;
    }
    let steps = bootstrap_program::Lowerer::new().apart(&files, &checker.inputs(&files));
    if steps.starts_with("refused ") {
        program.show(steps.trim_end());
        return None;
    }
    Some((program, steps))
}

#[cfg(feature = "cli")]
fn steps(main: &str, modules: &[String]) -> ExitCode {
    let Some((_, steps)) = lowered(main, modules) else {
        return ExitCode::FAILURE;
    };
    print!("{steps}");
    ExitCode::SUCCESS
}

/// Run the steps of a program without parameters as compiled code. The Rust compiler only says
/// which types and functions the program declares, verifies the steps and makes code from them.
#[cfg(feature = "cli")]
fn run(main: &str, modules: &[String]) -> ExitCode {
    let Some((program, steps)) = lowered(main, modules) else {
        return ExitCode::FAILURE;
    };
    let files = program.files();
    let compiled = match declared(&files) {
        Ok(compiled) => compiled,
        Err(why) => {
            eprintln!("the Rust compiler cannot say what this declares: {why}");
            return ExitCode::FAILURE;
        }
    };
    let steps = bootstrap_steps::read(&steps, &bootstrap_steps::Declared::of(&compiled, &files));
    let steps = steps.expect("the steps are right");
    let entry =
        |function: &&anvl_ssa::VerifiedFunction| function.function().subject() == steps.entry();
    let entry = steps
        .functions()
        .iter()
        .find(entry)
        .expect("a program starts somewhere");
    if !entry.function().signature().parameters().is_empty() {
        eprintln!("the main function takes arguments, so only `anvl run` can start this");
        return ExitCode::FAILURE;
    }
    let outcome = bootstrap_steps::run(&steps, anvl_native::shared::native::Optimization::None);
    println!(
        "{}",
        bootstrap_steps::shown(&outcome.expect("the program ends"))
    );
    ExitCode::SUCCESS
}

#[cfg(feature = "cli")]
fn declared(files: &[(&str, &str)]) -> Result<anvl_elaborate::Compilation<()>, String> {
    let modules = files[1..].iter();
    let modules = modules.map(|(path, source)| anvl_elaborate::ModuleSource {
        path,
        bytes: source.as_bytes(),
    });
    let most = anvl_semantic::AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap();
    let mut issue = None;
    let compiled = anvl_elaborate::compile_modules_for_check_with_workers(
        files[0].1.as_bytes(),
        &modules.collect::<Vec<_>>(),
        anvl_runtime::TargetPointerWidth::W64,
        &mut anvl_semantic::AdmissionBudget::new(most),
        &mut issue,
        std::thread::available_parallelism().unwrap_or(std::num::NonZeroUsize::MIN),
    );
    compiled.map_err(|error| issue.map_or_else(|| format!("{error:?}"), |issue| issue.message))
}

/// The part that lowers programs, lowered by itself. Compiled from these steps, it has to give
/// the same steps again.
#[cfg(feature = "cli")]
fn itself() -> ExitCode {
    let files = bootstrap_program::Lowerer::files();
    let files = files.iter();
    let files: Vec<_> = files
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    let mut checker = bootstrap_program::Checker::new();
    let answer = checker.check(&files);
    if !answer.lines.starts_with("checked") {
        eprintln!("{}", answer.lines);
        return ExitCode::FAILURE;
    }
    let inputs = checker.inputs(&files);
    let start = Instant::now();
    let steps = bootstrap_program::Lowerer::new().apart(&files, &inputs);
    let functions = steps.lines().filter(|line| line.starts_with("fn ")).count();
    let lines: usize = files.iter().map(|(_, source)| source.lines().count()).sum();
    println!(
        "{} files with {lines} lines: {functions} functions with {} lines of steps in {:.1?}",
        files.len(),
        steps.lines().count(),
        start.elapsed()
    );
    let compiled = declared(&files).expect("the parts of the compiler are right");
    let program = bootstrap_steps::Declared::of(&compiled, &files);
    let program = bootstrap_steps::read(&steps, &program).expect("the steps are right");
    let second = bootstrap_program::Native::of(compiled, Some(&program));
    let start = Instant::now();
    let again = bootstrap_program::Lowerer::of(second).apart(&files, &inputs);
    if again != steps {
        eprintln!("compiled from them, it gives other steps");
        return ExitCode::FAILURE;
    }
    println!(
        "compiled from them, it gives the same steps in {:.1?}",
        start.elapsed()
    );
    ExitCode::SUCCESS
}

#[cfg(not(feature = "cli"))]
fn check(_: &str, _: &[String]) -> ExitCode {
    eprintln!("build this with `--features cli`");
    ExitCode::FAILURE
}

#[cfg(not(feature = "cli"))]
fn steps(main: &str, modules: &[String]) -> ExitCode {
    check(main, modules)
}

#[cfg(not(feature = "cli"))]
fn run(main: &str, modules: &[String]) -> ExitCode {
    check(main, modules)
}

#[cfg(not(feature = "cli"))]
fn itself() -> ExitCode {
    check("", &[])
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, main, modules @ ..] if mode == "check" => return check(main, modules),
        [mode, main, modules @ ..] if mode == "steps" => return steps(main, modules),
        [mode, main, modules @ ..] if mode == "run" => return run(main, modules),
        [mode] if mode == "itself" => return itself(),
        _ => {}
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
            eprintln!("       bootstrap check|steps|run main.anvl [PATH=module.anvl...]");
            eprintln!("       bootstrap itself");
            return ExitCode::FAILURE;
        }
    };
    io::stdout().write_all(output.as_bytes()).unwrap();
    ExitCode::SUCCESS
}
