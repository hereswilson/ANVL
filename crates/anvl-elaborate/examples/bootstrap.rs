//! Assemble a standalone ANVL program, or project Rust's result for the same input.
#[path = "support/bootstrap.rs"]
mod bootstrap;
#[path = "support/bootstrap_checker.rs"]
mod bootstrap_checker;
#[cfg(feature = "cli")]
#[path = "support/bootstrap_native.rs"]
mod bootstrap_native;
#[cfg(feature = "cli")]
#[path = "support/bootstrap_program.rs"]
mod bootstrap_program;
#[cfg(feature = "cli")]
#[path = "support/bootstrap_steps.rs"]
mod bootstrap_steps;

use bootstrap_checker::Checked;
#[cfg(feature = "cli")]
use bootstrap_program::Compiler;

use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};
#[cfg(feature = "cli")]
use std::{
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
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
    fn find(compiler: &Compiler, main: &str, modules: &[String]) -> Self {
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
        let files = compiler.with_imports(given, |path| {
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
            ["stopped", ..] => eprintln!("the compiler {first}"),
            ["error", module, end] => {
                eprintln!("{}: this does not parse", self.place(module, number(end)));
            }
            ["refused", module, start, _, why @ ..] => {
                let place = self.place(module, number(start));
                let what = bootstrap_program::not_yet(&why.concat());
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
    let compiler = Compiler::new();
    let compiled = start.elapsed();
    let program = Program::find(&compiler, main, modules);
    let answer = compiler.check(&program.files());
    let first = answer.lines.lines().next().unwrap_or("");
    if first == "checked" {
        println!(
            "checked: {} files in {:.1?}, after {compiled:.0?} to compile the compiler",
            answer.checked.len(),
            start.elapsed() - compiled
        );
        return ExitCode::SUCCESS;
    }
    program.show(first);
    ExitCode::FAILURE
}

/// Check a program and turn it into steps, both in ANVL. What its types hold comes behind them.
#[cfg(feature = "cli")]
fn lowered(compiler: &Compiler, main: &str, modules: &[String]) -> Option<(Program, String)> {
    let program = Program::find(compiler, main, modules);
    let files = program.files();
    let answer = compiler.check(&files);
    let first = answer.lines.lines().next().unwrap_or("");
    if first != "checked" {
        program.show(first);
        return None;
    }
    let steps = compiler.apart(&files, &compiler.inputs(&files));
    if steps.starts_with("refused ") || steps.starts_with("stopped ") {
        program.show(steps.trim_end());
        return None;
    }
    Some((program, steps))
}

#[cfg(feature = "cli")]
fn steps(main: &str, modules: &[String]) -> ExitCode {
    let Some((_, steps)) = lowered(&Compiler::new(), main, modules) else {
        return ExitCode::FAILURE;
    };
    print!("{steps}");
    ExitCode::SUCCESS
}

/// The code of a program for LLVM. The steps for it are not verified here.
#[cfg(feature = "cli")]
fn code(main: &str, modules: &[String]) -> ExitCode {
    let compiler = Compiler::new();
    let Some((_, steps)) = lowered(&compiler, main, modules) else {
        return ExitCode::FAILURE;
    };
    match compiler.code(&steps, bootstrap_native::TARGET) {
        Ok(code) => print!("{code}"),
        Err(refused) => {
            eprintln!("{}", not_built(&refused));
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

/// Why there is no code for a program that is right.
#[cfg(feature = "cli")]
fn not_built(refused: &str) -> String {
    if refused.starts_with("stopped ") {
        return format!("the compiler {}", refused.trim_end());
    }
    match refused.split_whitespace().collect::<Vec<_>>()[1..] {
        ["stack", function] => format!("{function} needs more than 16 MiB for its values"),
        ["size", function] => format!("{function} has more steps than one run can take"),
        ["types"] => "the type and function information does not fit in one compiler input".into(),
        _ => "the main function can only take one text, or numbers".into(),
    }
}

/// Run a program without parameters. ANVL writes its code, and the Rust compiler only says which
/// types and functions the program declares and verifies the steps for this code.
#[cfg(feature = "cli")]
fn run(main: &str, modules: &[String]) -> ExitCode {
    let compiler = Compiler::new();
    let Some((program, steps)) = lowered(&compiler, main, modules) else {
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
    let declared = bootstrap_steps::Declared::of(&compiled, &files);
    let verified = bootstrap_steps::read(&steps, &declared).expect("the steps are right");
    let entry =
        |function: &&anvl_ssa::VerifiedFunction| function.function().subject() == verified.entry();
    let entry = verified
        .functions()
        .iter()
        .find(entry)
        .expect("a program starts somewhere");
    if !entry.function().signature().parameters().is_empty() {
        eprintln!("the main function takes arguments, so only `anvl run` can start this");
        return ExitCode::FAILURE;
    }
    let code = match compiler.code(&steps, bootstrap_native::TARGET) {
        Ok(code) => code,
        Err(refused) => {
            eprintln!("{}", not_built(&refused));
            return ExitCode::FAILURE;
        }
    };
    let outcome = bootstrap_native::Program::new(&[&code], false, 1).and_then(|program| {
        let run = program.run(0, &bootstrap_steps::no_input(), false)?;
        bootstrap_native::outcome(&run.ended, &steps, &declared)
    });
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

/// Run each program in a folder with the code that ANVL writes, optimized, and in the interpreter
/// with the steps of the Rust compiler. Each one is a file whose main function takes a `u32`.
#[cfg(feature = "cli")]
fn compare(folder: &str) -> ExitCode {
    let files = fs::read_dir(folder).expect("a folder");
    let mut files: Vec<_> = files.map(|file| file.unwrap().path()).collect();
    files.sort();
    let compiler = Compiler::new();
    let next = AtomicUsize::new(0);
    let found = Mutex::new([Vec::new(), Vec::new(), Vec::new()]);
    std::thread::scope(|scope| {
        for _ in 0..12 {
            scope.spawn(|| {
                while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let source = fs::read_to_string(file).expect("a UTF-8 source file");
                    let (kind, what) = compared(&compiler, &source);
                    let line = format!("{}: {what}", file.display());
                    found.lock().unwrap()[kind].push(line);
                }
            });
        }
    });
    let [same, refused, mut different] = found.into_inner().unwrap();
    different.sort();
    for line in &different {
        println!("{line}");
    }
    println!(
        "{} same, {} refused, {} different",
        same.len(),
        refused.len(),
        different.len()
    );
    // Too many refused programs would make this an empty comparison.
    if different.is_empty() && same.len() > refused.len() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Whether both give the same result (0), nobody can build this (1), or they differ (2).
#[cfg(feature = "cli")]
fn compared(compiler: &Compiler, source: &str) -> (usize, String) {
    let files = [("main", source)];
    let compiled = match declared(&files) {
        Ok(compiled) => compiled,
        Err(why) => return (1, why),
    };
    let argument = anvl_runtime::RuntimeValue::Unsigned {
        width: anvl_runtime::IntegerWidth::W32,
        value: 3,
    };
    let limits = anvl_runtime::MachineLimits::development();
    let input = anvl_runtime::MachineInput::new([argument], [], [], limits);
    let input = input.unwrap().with_sufficient_resources();
    let theirs = anvl_ssa::SsaInterpreter::new(&compiled.program, input.clone()).run();
    let theirs = theirs.outcome().map_or_else(
        || "the interpreter takes too long".into(),
        bootstrap_steps::shown,
    );
    let steps = compiler.together(&[&files]).remove(0);
    let code = match compiler.code(&steps, bootstrap_native::TARGET) {
        Ok(code) => code,
        Err(refused) => return (1, not_built(&refused)),
    };
    let declared = bootstrap_steps::Declared::of(&compiled, &files);
    let mine = bootstrap_steps::read(&steps, &declared).and_then(|_| {
        let program = bootstrap_native::Program::new(&[&code], true, 1)?;
        let run = program.run(0, &input, false)?;
        let outcome = bootstrap_native::outcome(&run.ended, &steps, &declared)?;
        Ok(bootstrap_steps::shown(&outcome))
    });
    match mine {
        Ok(mine) if mine == theirs => (0, mine),
        mine => (2, format!("{theirs} in the interpreter, but {mine:?}")),
    }
}

/// Build the same sources twice, first with the Rust-built compiler and then with Stage 2.
#[cfg(feature = "cli")]
fn itself() -> ExitCode {
    match rebuild() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("bootstrap itself: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(feature = "cli")]
fn rebuild() -> Result<(), String> {
    use bootstrap_native::{Program, TARGET, compare_stages};

    let sources = Compiler::files();
    let files: Vec<_> = sources
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    let lines: usize = files.iter().map(|(_, source)| source.lines().count()).sum();
    println!(
        "the compiler has {} files with {lines} lines for {TARGET}",
        files.len()
    );
    let declared = bootstrap_steps::Declared::of(&declared(&files)?, &files);
    let start = Instant::now();
    let compiler = Compiler::new();
    println!(
        "Stage 1 made by the Rust compiler in {:.1?}",
        start.elapsed()
    );
    let (steps, code) =
        compile(&compiler, &files, &declared).map_err(|e| format!("Stage 2: {e}"))?;
    drop(compiler);
    let program = Program::new(&[&code], false, 8).map_err(|e| format!("Stage 2 link: {e}"))?;
    let stage_two = program.executable()?;
    println!(
        "Stage 2 built in {:.1?}",
        program.compiling + program.linking
    );

    let second = Compiler::of(bootstrap_program::Native::from_copies(program.each_copy()));
    let (again, emitted) =
        compile(&second, &files, &declared).map_err(|e| format!("Stage 3: {e}"))?;
    drop(second);
    compare_stages("steps", steps.as_bytes(), again.as_bytes())?;
    compare_stages("LLVM", code.as_bytes(), emitted.as_bytes())?;
    let third = Program::new(&[&emitted], false, 1).map_err(|e| format!("Stage 3 link: {e}"))?;
    println!("Stage 3 built in {:.1?}", third.compiling + third.linking);
    compare_stages("executable", &stage_two, &third.executable()?)
}

#[cfg(feature = "cli")]
fn compile(
    compiler: &Compiler,
    files: &[(&str, &str)],
    declared: &bootstrap_steps::Declared,
) -> Result<(String, String), String> {
    let start = Instant::now();
    bootstrap_native::require_checked(&compiler.check_self(files).lines)?;
    println!("  checked in {:.1?}", start.elapsed());
    let start = Instant::now();
    let steps = compiler.apart(files, &compiler.inputs(files));
    if steps.starts_with("stopped ") || steps.starts_with("refused ") {
        return Err(steps);
    }
    println!(
        "  {} functions with {} lines of steps in {:.1?}",
        steps.lines().filter(|line| line.starts_with("fn ")).count(),
        steps.lines().count(),
        start.elapsed()
    );
    let start = Instant::now();
    bootstrap_steps::read(&steps, declared).map_err(|e| format!("step verification: {e}"))?;
    println!(
        "  the Rust compiler verified its steps in {:.1?}",
        start.elapsed()
    );
    let start = Instant::now();
    let code = compiler
        .code(&steps, bootstrap_native::TARGET)
        .map_err(|why| not_built(&why))?;
    if code.is_empty() {
        return Err("empty LLVM output".into());
    }
    println!(
        "  {} lines of code in {:.1?}",
        code.lines().count(),
        start.elapsed()
    );
    Ok((steps, code))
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
fn code(main: &str, modules: &[String]) -> ExitCode {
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

#[cfg(not(feature = "cli"))]
fn compare(folder: &str) -> ExitCode {
    check(folder, &[])
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, main, modules @ ..] if mode == "check" => return check(main, modules),
        [mode, main, modules @ ..] if mode == "steps" => return steps(main, modules),
        [mode, main, modules @ ..] if mode == "code" => return code(main, modules),
        [mode, main, modules @ ..] if mode == "run" => return run(main, modules),
        [mode] if mode == "itself" => return itself(),
        [mode, folder] if mode == "compare" => return compare(folder),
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
            eprintln!("       bootstrap check|steps|code|run main.anvl [PATH=module.anvl...]");
            eprintln!("       bootstrap itself");
            eprintln!("       bootstrap compare FOLDER");
            return ExitCode::FAILURE;
        }
    };
    io::stdout().write_all(output.as_bytes()).unwrap();
    ExitCode::SUCCESS
}

#[cfg(feature = "cli")]
#[test]
fn oversized_start_data_is_distinct_from_unsupported_main_arguments() {
    assert_eq!(
        not_built("refused types"),
        "the type and function information does not fit in one compiler input"
    );
    assert_eq!(
        not_built("refused main"),
        "the main function can only take one text, or numbers"
    );
}
