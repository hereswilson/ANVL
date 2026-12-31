//! `anvl run --native --self-hosted`: the compiler written in ANVL builds the program. The Rust
//! compiler has already accepted it, and stays the judge: it says what the program declares, and
//! its verifier reads the steps from ANVL before anything runs. It also builds the program if the
//! other compiler cannot do that yet.
use anvl_elaborate::{
    CompilationLimits, ModuleSource, compile_modules_for_check_with_workers, source_position,
};
use anvl_native::shared::{
    self,
    native::{Backend, NativeError, Optimization, Options, RunError, run_verified},
};
use anvl_runtime::{MachineInput, SemanticObservation, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::{SsaLimits, VerifiedProgram};
#[cfg(not(anvl_built_frontend))]
use driver::{Compiler, Native};
use std::{num::NonZeroUsize, path::Path, time::Instant};
use steps::{Declared, Refusal};

// The example and the tests of this compiler use these too.
#[path = "../../../examples/support/bootstrap_program.rs"]
mod driver;
#[allow(dead_code)]
#[path = "../../../examples/support/bootstrap_steps.rs"]
mod steps;

include!("frontend_sources.rs");

/// A file of the program that is built.
struct Source<'a> {
    name: &'a str,
    path: &'a Path,
    text: &'a str,
}

/// Why there are no steps to run.
enum Stop {
    /// The program is right, but this compiler cannot build it yet.
    NotYet(String),
    /// Something is wrong with one of the two compilers.
    Wrong(String),
}

/// What the compiler written in ANVL makes of the program, verified. It is `None` if that one
/// cannot build it yet. Then a note says why, and the Rust compiler has to. The files are the name
/// of each module, where it is and what is in it. The main file comes first and is called `main`.
pub(super) fn build<'a>(
    files: impl Iterator<Item = (&'a str, &'a Path, &'a [u8])>,
    admission: AdmissionLimits,
    workers: NonZeroUsize,
) -> Result<Option<VerifiedProgram>, String> {
    build_with(files, admission, workers, None)
}

#[derive(Default)]
pub(super) struct Session {
    #[cfg(not(anvl_built_frontend))]
    prepared: Option<driver::Prepared>,
    #[cfg(anvl_built_frontend)]
    used_image: bool,
    pub(super) reused: bool,
    pub(super) ran: bool,
}

#[cfg(not(anvl_built_frontend))]
impl Session {
    fn compiler(&mut self) -> Result<driver::ScopedCompiler<'_>, Stop> {
        let hit = self.prepared.is_some();
        let prepared = match &mut self.prepared {
            Some(prepared) => prepared,
            slot @ None => {
                slot.insert(driver::Prepared::new(FRONTEND, &parts()).map_err(Stop::NotYet)?)
            }
        };
        // A failed cache check must never select a Rust execution instead.
        let compiler = prepared.compiler().map_err(Stop::Wrong)?;
        self.reused = hit;
        Ok(compiler)
    }
}

pub(super) fn build_with<'a>(
    files: impl Iterator<Item = (&'a str, &'a Path, &'a [u8])>,
    admission: AdmissionLimits,
    workers: NonZeroUsize,
    session: Option<&mut Session>,
) -> Result<Option<VerifiedProgram>, String> {
    let sources = files.map(|(name, path, bytes)| {
        let text = std::str::from_utf8(bytes).map_err(|_| "a source file must be UTF-8")?;
        Ok::<_, String>(Source { name, path, text })
    });
    let sources = sources.collect::<Result<Vec<_>, _>>()?;
    match lower(&sources, admission, workers, session) {
        Ok(program) => Ok(Some(program)),
        Err(Stop::NotYet(why)) => {
            not_yet(&why);
            Ok(None)
        }
        Err(Stop::Wrong(why)) => Err(format!(
            "{why}. This is a mistake in one of the two compilers. Nothing was run. Leave out --self-hosted to use the Rust compiler alone."
        )),
    }
}

fn not_yet(why: &str) {
    eprintln!(
        "self-hosted: the compiler written in ANVL cannot build this program yet: {why}. The Rust compiler builds it."
    );
}

fn lower(
    sources: &[Source],
    admission: AdmissionLimits,
    workers: NonZeroUsize,
    session: Option<&mut Session>,
) -> Result<VerifiedProgram, Stop> {
    let mut timer = Timer::new();
    let files: Vec<_> = sources.iter().map(|file| (file.name, file.text)).collect();
    let modules = files[1..].iter().map(|(path, text)| ModuleSource {
        path,
        bytes: text.as_bytes(),
    });
    // ANVL lowers every function, also one that `main` does not reach. So all have to be known.
    let mut issue = None;
    let compiled = compile_modules_for_check_with_workers(
        files[0].1.as_bytes(),
        &modules.collect::<Vec<_>>(),
        TargetPointerWidth::W64,
        &mut AdmissionBudget::new(admission),
        &mut issue,
        workers,
    );
    let compiled = compiled.map_err(|error| {
        let why = issue.map_or_else(
            || format!("{error:?}"),
            |issue| {
                let file = &sources[issue.file];
                let place = source_position(file.path, file.text.as_bytes(), issue.offset);
                format!("{place}: {}", issue.message)
            },
        );
        Stop::NotYet(why.trim_end_matches('.').into())
    })?;
    timer.finish("declarations");
    let mut emit = |compiler: driver::ScopedCompiler<'_>| {
        timer.finish("ANVL compiler");
        // With no other file, this is exactly the input from with_interfaces.
        let mut fuse = false;
        let mut first_page = None;
        let (answer, single) = if let [("main", source)] = files.as_slice()
            && source.len() <= 65_536 - "check part main\n\u{1}\n".len()
            && !source.contains(['\0', '\u{1}'])
        {
            let part = format!("part main\n{source}\u{1}\n");
            // Both phases share one worker budget. Limit the trial by source size
            // and already verified user SSA. Generic copies keep separate budgets.
            let functions = compiled.program.functions();
            fuse = source.len() <= 512
                && compiled.generic_copies.is_empty()
                && functions.len() <= 4
                && functions
                    .iter()
                    .all(|f| f.value_count() <= 96 && f.instruction_count() <= 64);
            let command = if fuse { "fused" } else { "check" };
            let mut report = compiler.ask(&[format!("{command} {part}")]).remove(0);
            // A nontrivial report still needs the ordinary join before any steps.
            if fuse && report.lines().next() == Some("checked") {
                if !report.starts_with("checked\n") || report.len() == "checked\n".len() {
                    return Err(Stop::Wrong("missing first page after check".into()));
                }
                first_page = Some(report.split_off("checked\n".len()));
            }
            let answer = if report.starts_with("step ") {
                compiler.ask(&[format!("join\n{report}")]).remove(0)
            } else {
                report
            };
            (answer, Some(vec![part]))
        } else {
            (compiler.check(&files).lines, None)
        };
        // Never retry a failed fused worker, including a stop on a later page.
        if fuse && answer.starts_with("stopped ") {
            return Err(Stop::Wrong(answer));
        }
        refused(answer.lines().next().unwrap_or(""), sources)?;
        // On the fused path this interval includes the first page of lowering.
        timer.finish("ANVL check");
        let inputs = single.unwrap_or_else(|| compiler.inputs(&files));
        let text = match first_page {
            Some(page) => compiler.apart_from_first(&files, &inputs, page),
            None => compiler.apart(&files, &inputs),
        };
        if fuse && text.starts_with("stopped ") {
            return Err(Stop::Wrong(text));
        }
        if text.starts_with("refused ") || text.starts_with("stopped ") {
            refused(text.trim_end(), sources)?;
        }
        timer.finish("ANVL lowering");
        Ok::<_, Stop>(text)
    };
    #[cfg(not(anvl_built_frontend))]
    let text = match session {
        Some(session) => emit(session.compiler()?),
        None => emit(compiler(sources.len()).map_err(Stop::NotYet)?),
    }?;
    #[cfg(anvl_built_frontend)]
    let text = {
        let mut embedded = Timer::new();
        let sources = [("main", FRONTEND)]
            .into_iter()
            .chain(OWN.iter().chain(LIBRARY).copied())
            .collect::<Vec<_>>();
        let wrong = |error| Stop::Wrong(format!("embedded frontend failed: {error:?}"));
        let frontend =
            anvl_native::shared::native::Frontend::prepare(&sources, workers).map_err(wrong)?;
        embedded.finish("embedded frontend");
        // Reuse describes the fixed image, never its admission, worker or answers.
        if let Some(session) = session {
            session.reused = session.used_image;
            session.used_image = true;
        }
        let failure = std::sync::OnceLock::new();
        let native = driver::ScopedNative::embedded(&frontend, &failure);
        let result = emit(driver::ScopedCompiler::of(native));
        if let Some(error) = failure.into_inner() {
            return Err(wrong(error));
        }
        result
    }?;
    let limits = CompilationLimits::ordinary_programs().ssa;
    let program = verified(&text, &Declared::of(&compiled, &files), limits, admission);
    timer.finish("ANVL steps verified");
    program
}

/// The program that these steps make, if the Rust verifier accepts all of them.
fn verified(
    text: &str,
    declared: &Declared,
    limits: SsaLimits,
    admission: AdmissionLimits,
) -> Result<VerifiedProgram, Stop> {
    let program = steps::read_within(text, declared, limits, admission);
    program.map_err(|refusal| match refusal {
        Refusal::TooMuch(why) => Stop::NotYet(format!("it is too large ({why})")),
        Refusal::Wrong(why) => Stop::Wrong(format!(
            "the Rust verifier refuses what the compiler written in ANVL made of this program: {why}"
        )),
    })
}

/// The compiler as compiled code. It works on as many files at once as the program has.
#[cfg(not(anvl_built_frontend))]
fn compiler(files: usize) -> Result<Compiler, String> {
    Ok(Compiler::of(Native::with(
        FRONTEND,
        &parts(),
        files.min(8),
    )?))
}

#[cfg(not(anvl_built_frontend))]
fn parts() -> std::collections::BTreeMap<String, String> {
    let part = |(name, text): &(&str, &str)| (name.to_string(), text.to_string());
    OWN.iter().chain(LIBRARY).map(part).collect()
}

/// What the first line of an answer means: nothing if it is `checked`.
fn refused(line: &str, sources: &[Source]) -> Result<(), Stop> {
    let place = |module: &str, offset: &str| {
        let file = sources.iter().find(|file| file.name == module);
        let offset = offset.parse().unwrap_or(0);
        file.map_or_else(
            || module.to_string(),
            |file| source_position(file.path, file.text.as_bytes(), offset),
        )
    };
    let words: Vec<_> = line.splitn(5, ' ').collect();
    let found = match words.as_slice() {
        ["checked"] => return Ok(()),
        ["stopped", ..] => {
            let why = line.strip_prefix("stopped ").unwrap_or(line);
            return Err(Stop::NotYet(format!("it stopped ({why})")));
        }
        ["refused", module, start, _, why] => {
            let (place, what) = (place(module, start), driver::not_yet(why));
            return Err(Stop::NotYet(format!("{place} has {what}")));
        }
        ["error", module, end] => format!(
            "something that does not parse before {}",
            place(module, end)
        ),
        [code, module, start, _, ..] => format!("{code} at {}", place(module, start)),
        _ => format!("`{line}`"),
    };
    Err(Stop::Wrong(format!(
        "the compiler written in ANVL finds a mistake where the Rust compiler finds none: {found}"
    )))
}

/// Run a program that `build` gave. It is `None` if the native backend does not take it. Then
/// nothing was run yet.
pub(super) fn run(
    program: &VerifiedProgram,
    input: &MachineInput,
    llvm: bool,
    optimization: Optimization,
    workers: NonZeroUsize,
) -> Result<Option<SemanticObservation>, String> {
    let backend = if llvm {
        Backend::Llvm
    } else {
        Backend::Cranelift
    };
    let options = Options {
        workers,
        optimization,
        verifier: true,
        ..Options::default()
    };
    let ran = run_verified(program, input, backend, shared::Limits::default(), &options);
    // LLVM rejects the frame before linking. Keep the original pre-run fallback.
    if matches!(&ran, Err(RunError::Native(NativeError::LlvmFrame(_)))) {
        not_yet("the native backend does not take it (native stack storage budget)");
        return Ok(None);
    }
    if let Err(
        RunError::Lowering(shared::Error::Unsupported(why) | shared::Error::Limit(why))
        | RunError::Native(NativeError::Unsupported(why)),
    ) = &ran
        // A program that gives a result of the wrong kind has run. All others have not.
        && *why != "native aggregate outcome"
    {
        not_yet(&format!("the native backend does not take it ({why})"));
        return Ok(None);
    }
    eprintln!("self-hosted: built by the compiler written in ANVL");
    match ran {
        Ok(execution) => Ok(Some(execution.observation)),
        Err(RunError::Lowering(error)) => Err(format!("native lowering failed: {error:?}")),
        Err(RunError::Native(error)) => Err(format!("native execution failed: {error:?}")),
    }
}

/// How long each part takes, as the other stages say it.
struct Timer(Option<Instant>);

impl Timer {
    fn new() -> Self {
        Self(std::env::var_os("ANVL_PROFILE_COMPILE").map(|_| Instant::now()))
    }

    fn finish(&mut self, stage: &str) {
        if let Some(start) = &mut self.0 {
            let time = start.elapsed().as_secs_f64() * 1000.;
            eprintln!("compile stage: self-hosted: {stage}: {time:.3} ms");
            *start = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_compiler_has_all_of_its_files() {
        let mut found = BTreeSet::new();
        let mut next = vec![FRONTEND];
        while let Some(text) = next.pop() {
            for line in text.lines().filter_map(|line| line.strip_prefix("use ")) {
                let (module, _) = line.split_once("::").expect("each `use` names a module");
                if found.insert(module) {
                    let mut files = OWN.iter().chain(LIBRARY);
                    let Some((_, source)) = files.find(|(name, _)| *name == module) else {
                        panic!("add {module} to the list in frontend_sources.rs");
                    };
                    next.push(*source);
                }
            }
        }
        let listed = OWN.iter().chain(LIBRARY).map(|(name, _)| *name);
        let listed: BTreeSet<_> = listed.collect();
        assert_eq!(found, listed, "take out what the compiler does not use");
        // Even with a matching import list, a CLI run must not build the LLVM emitter.
        for name in ["compiler", "llvm", "start"] {
            assert!(!found.contains(name), "frontend pulled in {name}");
        }
    }

    fn admission() -> AdmissionLimits {
        AdmissionLimits::new(1_000_000, 100_000, 256).unwrap()
    }

    /// What becomes of a program when the compiler written in ANVL makes these steps of it.
    fn stop(source: &str, steps: &str, limits: SsaLimits) -> Result<VerifiedProgram, String> {
        let compiled = compile_modules_for_check_with_workers(
            source.as_bytes(),
            &[],
            TargetPointerWidth::W64,
            &mut AdmissionBudget::new(admission()),
            &mut None,
            NonZeroUsize::MIN,
        );
        let declared = Declared::of(&compiled.unwrap(), &[("main", source)]);
        verified(steps, &declared, limits, admission()).map_err(|stop| match stop {
            Stop::NotYet(why) => format!("not yet: {why}"),
            Stop::Wrong(why) => format!("wrong: {why}"),
        })
    }

    #[test]
    fn only_steps_that_the_rust_verifier_accepts_make_a_program() {
        let source = "fn main() -> usize !{} { let a = \"xy\"; text::byte_len(a) }";
        let steps = "fn main::main
gives usize
does
block 0
let 1 owned text \"xy\" : text
let 2 copy bytes 1 : usize
do drop 1
return 2
";
        let limits = CompilationLimits::ordinary_programs().ssa;
        let right = stop(source, steps, limits).unwrap();
        assert_eq!(right.functions().len(), 1);
        // The text is not dropped, it is dropped twice, and the function gives something else.
        for (from, to) in [
            ("do drop 1\n", ""),
            ("do drop 1\n", "do drop 1\ndo drop 1\n"),
            ("gives usize", "gives u64"),
        ] {
            let why = stop(source, &steps.replace(from, to), limits).unwrap_err();
            assert!(
                why.starts_with("wrong: the Rust verifier refuses ") && why.contains("main::main"),
                "{why}"
            );
        }
        // Room for two values in one block, but not for its three steps.
        let small = SsaLimits::new(1, 1, 2, 4, 1, 1, 4, 1_000, 8, 1).unwrap();
        let why = stop(source, steps, small).unwrap_err();
        assert!(why.starts_with("not yet: it is too large ("), "{why}");
    }

    #[test]
    fn another_answer_than_that_of_the_rust_compiler_is_no_reason_to_go_on() {
        let sources = [
            Source {
                name: "main",
                path: Path::new("a.anvl"),
                text: "use b::f;\n\n  fn main() {}\n",
            },
            Source {
                name: "b",
                path: Path::new("b.anvl"),
                text: "// f\npub fn f() {}\n",
            },
        ];
        let said = |line: &str| match refused(line, &sources) {
            Ok(()) => "go on".to_string(),
            Err(Stop::NotYet(why)) => format!("not yet: {why}"),
            Err(Stop::Wrong(why)) => format!("wrong: {why}"),
        };
        assert_eq!(said("checked"), "go on");
        assert_eq!(
            said("stopped too many variables"),
            "not yet: it stopped (too many variables)"
        );
        // A place starts where the text before it ends.
        assert_eq!(
            said("refused main 9 13 elements"),
            "not yet: a.anvl:3:3 has an array of owned values"
        );
        let other = "wrong: the compiler written in ANVL finds a mistake where the Rust compiler finds none: ";
        for (line, found) in [
            ("T3001 b 0 10 u8 text", "T3001 at b.anvl:2:1"),
            (
                "error b 4",
                "something that does not parse before b.anvl:2:1",
            ),
            ("missing main", "`missing main`"),
            ("", "``"),
        ] {
            assert_eq!(said(line), format!("{other}{found}"));
        }
    }
}
