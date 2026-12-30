//! Fixed-path sessions. Only run and fresh are accepted over stdin.
use super::{DEFAULT_ADMISSION, read_source, report_generic_copies, source_error, testing};
use anvl_elaborate::{CheckedCompilationError, CompilationLimits, ResidentCompiler};
use anvl_native::shared::{
    VerifiedLoweredProgram,
    native::{Optimization, Options, SessionCodegen},
};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits, DigestDescriptor};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    io::{self, BufRead, Read, Write},
    path::Path,
};

#[derive(Clone, Copy)]
enum Runner {
    Cranelift,
    Llvm,
}

#[derive(Clone, Copy)]
enum Mode<'a> {
    Check,
    Test,
    Build(&'a Path),
    Run(&'a [&'a str], Runner),
    SelfHosted(&'a [&'a str]),
}

impl Mode<'_> {
    fn native(self) -> bool {
        matches!(self, Self::Build(_) | Self::Run(..) | Self::SelfHosted(_))
    }
}

pub(super) fn dispatch(args: &[OsString]) -> Option<Result<(), String>> {
    let [command, path, flags @ ..] = args else {
        return None;
    };
    // Only the options before the first separator can start a run session.
    let (flags, positional) = if command == "run"
        && let Some(i) = flags.iter().position(|f| f == "--")
    {
        (&flags[..i], Some(&flags[i + 1..]))
    } else {
        (flags, None)
    };
    let (options, verify) = match flags {
        [head @ .., last] if last == "--verify-reuse" => (head, true),
        _ => (flags, false),
    };
    let mut values = Vec::new();
    let mode = match (command.to_str()?, options) {
        ("check", [flag]) if flag == "--session" => Mode::Check,
        ("test", [flag]) if flag == "--session" => Mode::Test,
        ("run", [native, backend @ .., opt, level, flag])
            if native == "--native" && opt == "--native-opt" && flag == "--session" =>
        {
            let arguments = positional.unwrap_or_default();
            if arguments.len() > 128 {
                return Some(Err(super::usage()));
            }
            for value in arguments {
                let Some(text) = value.to_str() else {
                    return Some(Err(super::usage()));
                };
                values.push(text);
            }
            match backend {
                [] if level == "none" => Mode::Run(&values, Runner::Cranelift),
                [hosted]
                    if hosted == "--self-hosted"
                        && level == "none"
                        && !verify
                        && cfg!(all(
                            any(target_os = "linux", windows),
                            target_arch = "x86_64"
                        )) =>
                {
                    Mode::SelfHosted(&values)
                }
                [llvm]
                    if llvm == "--llvm"
                        && level == "speed"
                        && positional.is_some()
                        && cfg!(all(
                            any(target_os = "linux", windows),
                            target_arch = "x86_64"
                        )) =>
                {
                    Mode::Run(&values, Runner::Llvm)
                }
                _ => return Some(Err(super::usage())),
            }
        }
        ("build", [native, opt, level, out, dest, flag])
            if native == "--native"
                && opt == "--native-opt"
                && level == "none"
                && out == "-o"
                && flag == "--session"
                && !dest.is_empty()
                && !dest.as_encoded_bytes().starts_with(b"--")
                && dest != "-o" =>
        {
            Mode::Build(Path::new(dest))
        }
        // In particular, never let -o consume a missing output's session flag.
        ("build" | "run", _)
            if flags
                .iter()
                .any(|f| f == "--session" || f == "--verify-reuse") =>
        {
            return Some(Err(super::usage()));
        }
        _ => return None,
    };
    if path.is_empty() || path.as_encoded_bytes().starts_with(b"--") || path == "-o" {
        return Some(Err(super::usage()));
    }
    Some(run(Path::new(path), mode, verify))
}

fn run(path: &Path, mode: Mode<'_>, verify: bool) -> Result<(), String> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut check = Checker::new(verify);
    let mut tests = testing::Session::default();
    let mut seen = false;
    let mut failed = false;
    let mut line = Vec::with_capacity(8);
    loop {
        line.clear();
        // "fresh\r\n" is the longest valid line. Drain an oversized request
        // without allocating for its tail or interpreting it as a second run.
        let n = (&mut input)
            .take(8)
            .read_until(b'\n', &mut line)
            .map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        seen = true;
        if n == 8 && !line.ends_with(b"\n") {
            input.skip_until(b'\n').map_err(|e| e.to_string())?;
        }
        let action = line
            .strip_suffix(b"\r\n")
            .or_else(|| line.strip_suffix(b"\n"))
            .unwrap_or(&line);
        if action == b"fresh" {
            check = Checker::new(verify);
            tests = testing::Session::default();
        }
        // Earlier failures must never report the previous request's work.
        let mut counts = (0, 0, 0);
        let mut response = if action != b"run" && action != b"fresh" {
            let error = "expected run or fresh".to_owned();
            if matches!(mode, Mode::Test) {
                test_error(error)
            } else {
                check_row(mode, None, false, Some(error))
            }
        } else if matches!(mode, Mode::Test) {
            tests.run(path, verify).unwrap_or_else(test_error)
        } else {
            check.run(path, mode, &mut counts)
        };
        if mode.native() {
            let (compiled, reused, compared) = counts;
            response["codegen_compiled"] = compiled.into();
            response["codegen_reused"] = reused.into();
            response["codegen_compared"] = compared.into();
        }
        failed |= response["status"] != "pass";
        // A completed failing suite may retain its independent passing files.
        if response["status"] == "incomplete" {
            check = Checker::new(verify);
            tests = testing::Session::default();
        }
        writeln!(output, "{response}")
            .and_then(|()| output.flush())
            .map_err(|e| e.to_string())?;
    }
    if !seen {
        Err("session received no requests".into())
    } else if failed {
        Err("session failed or incomplete".into())
    } else {
        Ok(())
    }
}

fn test_error(error: String) -> Value {
    json!({"mode":"test","status":"incomplete","error":error,
        "planned":0,"passed":0,"failed":0,"incomplete_files":0,
        "executed":0,"reused":0,"compared":0,"results":[]})
}

fn check_row(
    mode: Mode<'_>,
    compiler: Option<&ResidentCompiler>,
    unchanged: bool,
    error: Option<String>,
) -> Value {
    let bodies = compiler.map(ResidentCompiler::stats).unwrap_or_default();
    let ssa = compiler
        .map(ResidentCompiler::ssa_stats)
        .unwrap_or_default();
    let name = match mode {
        Mode::Run(..) | Mode::SelfHosted(_) => "run",
        Mode::Build(_) => "build",
        _ => "check",
    };
    let mut row = json!({"mode":name,"status":if error.is_some() {"incomplete"} else {"pass"},
        "error":error,"unchanged":unchanged,
        "checked":bodies.checked,"reused":bodies.reused,"compared":bodies.compared,
        "ssa_verified":ssa.verified,"ssa_reused":ssa.reused,"ssa_compared":ssa.compared});
    if matches!(mode, Mode::Run(..) | Mode::SelfHosted(_)) {
        row["output"] = Value::Null;
    }
    if matches!(mode, Mode::SelfHosted(_)) {
        row["compiler_reused"] = false.into();
        row["self_hosted"] = false.into();
    }
    if mode.native() {
        row["frontend_reused"] = false.into();
        row["link_reused"] = false.into();
    }
    row
}

// Check-only hits retain no program.
#[derive(PartialEq)]
struct Passed {
    source: Vec<u8>,
    copies: BTreeMap<Box<str>, usize>,
    entry: DigestDescriptor,
    nodes: usize,
    instantiations: usize,
}

fn admission_limits() -> AdmissionLimits {
    let [nodes, instances, depth] = DEFAULT_ADMISSION;
    AdmissionLimits::new(nodes, instances, depth).unwrap()
}

fn admission_budget() -> AdmissionBudget {
    AdmissionBudget::new(admission_limits())
}

// One fixed path and compile profile per session. Keep no executable graph.
struct Frontend {
    source: Vec<u8>,
    program: anvl_ssa::VerifiedProgram,
    source_locations: anvl_elaborate::SourceLocations,
    generic_copies: BTreeMap<Box<str>, usize>,
    display_names: BTreeMap<DigestDescriptor, anvl_elaborate::NominalDisplay>,
    instance_names: BTreeMap<DigestDescriptor, Box<str>>,
}

impl Frontend {
    fn new(source: Vec<u8>, c: anvl_elaborate::Compilation<()>) -> Self {
        Self {
            source,
            program: c.program,
            source_locations: c.source_locations,
            generic_copies: c.generic_copies,
            display_names: c.display_names,
            instance_names: c.instance_names,
        }
    }

    fn lower(
        &self,
        workers: std::num::NonZeroUsize,
        budget: &AdmissionBudget,
        prior: Option<Self>,
    ) -> Result<VerifiedLoweredProgram, String> {
        let lower = |program: &anvl_ssa::VerifiedProgram| {
            super::compare_lowering(program, workers, None, false, true)?
                .ok_or_else(|| "native lowering is unsupported".to_owned())
        };
        let current = lower(&self.program)?;
        // Verify mode rebuilt self. Independently re-admit the retained SSA and
        // compare the complete native input before producing any output.
        if let Some(old) = prior {
            let mut other = admission_budget();
            let program = old
                .program
                .admit(&mut other)
                .map_err(|e| format!("session frontend readmission failed: {e:?}"))?;
            // NominalDisplay has a serialization contract but no Eq implementation.
            let names = |f: &BTreeMap<DigestDescriptor, anvl_elaborate::NominalDisplay>| {
                serde_json::to_vec(&f.values().collect::<Vec<_>>())
                    .map_err(|e| format!("cannot verify display names: {e}"))
            };
            if old.generic_copies != self.generic_copies
                || old.instance_names != self.instance_names
                || old.display_names.keys().ne(self.display_names.keys())
                || names(&old.display_names)? != names(&self.display_names)?
                || old.source_locations != self.source_locations
                || program.entry() != self.program.entry()
                || other.nodes_used() != budget.nodes_used()
                || other.instantiations_used() != budget.instantiations_used()
                || lower(&program)? != current
            {
                return Err("session frontend mismatch".into());
            }
        }
        Ok(current)
    }
}

struct Checker {
    compiler: ResidentCompiler,
    codegen: Option<SessionCodegen>,
    verify: bool,
    last: Option<Passed>,
    built: Option<Frontend>,
    hosted: super::self_hosted::Session,
}

impl Checker {
    fn new(verify: bool) -> Self {
        Self {
            compiler: ResidentCompiler::new(verify),
            codegen: None,
            verify,
            last: None,
            built: None,
            hosted: Default::default(),
        }
    }

    fn run(&mut self, path: &Path, mode: Mode<'_>, counts: &mut (usize, usize, usize)) -> Value {
        let source = match read_source(path) {
            Ok(bytes) => bytes,
            Err(error) => return check_row(mode, None, false, Some(error)),
        };
        // Only check can return immediately on an exact match.
        let previous = self
            .last
            .take()
            .filter(|old| matches!(mode, Mode::Check) && old.source == source);
        if let Some(old) = &previous
            && !self.verify
        {
            report_generic_copies(&old.copies);
            self.last = previous;
            return check_row(mode, None, true, None);
        }

        let workers = std::thread::available_parallelism().unwrap_or(std::num::NonZeroUsize::MIN);
        // For self-hosted runs only the fixed compiler survives between requests.
        let mut cold;
        let compiler = if matches!(mode, Mode::SelfHosted(_)) {
            cold = ResidentCompiler::new(false);
            &mut cold
        } else {
            &mut self.compiler
        };
        let mut prior = self
            .built
            .take()
            .filter(|old| mode.native() && old.source == source);
        let hit = prior.is_some();
        let mut compiled = if !self.verify
            && let Some(old) = prior.take()
        {
            old
        } else {
            let mut diagnostic = None;
            let limits = if matches!(mode, Mode::Check) {
                CompilationLimits::whole_programs()
            } else {
                CompilationLimits::ordinary_programs()
            };
            match compiler.compile_for_session_with_workers(
                &source,
                TargetPointerWidth::W64,
                limits,
                &mut diagnostic,
                workers,
                mode.native(),
            ) {
                Ok(mut c) => {
                    if !matches!(mode, Mode::Run(..) | Mode::SelfHosted(_)) {
                        c.display_names.clear();
                        c.instance_names.clear();
                    }
                    Frontend::new(source, c)
                }
                Err(e) => {
                    return check_row(
                        mode,
                        Some(compiler),
                        false,
                        Some(source_error(
                            CheckedCompilationError::Source(e),
                            diagnostic,
                            &source,
                            path,
                        )),
                    );
                }
            }
        };
        let stats = (!hit || self.verify).then_some(&*compiler);
        let mut budget = admission_budget();
        compiled.program = match compiled.program.admit(&mut budget) {
            Ok(program) => program,
            Err(e) => {
                return check_row(
                    mode,
                    stats,
                    false,
                    Some(source_error(
                        CheckedCompilationError::Link(e),
                        None,
                        &compiled.source,
                        path,
                    )),
                );
            }
        };

        if mode.native() {
            report_generic_copies(&compiled.generic_copies);
            if let Mode::SelfHosted(values) = mode {
                self.hosted.ran = false;
                self.hosted.reused = false;
                let result = run_hosted(
                    &mut self.hosted,
                    path,
                    &compiled,
                    values,
                    &mut budget,
                    workers,
                    counts,
                );
                let mut row = match result {
                    Ok(output) => {
                        let mut row = check_row(mode, stats, false, None);
                        row["output"] = output.into();
                        row
                    }
                    Err(error) => check_row(mode, stats, false, Some(error)),
                };
                row["compiler_reused"] = self.hosted.reused.into();
                row["self_hosted"] = self.hosted.ran.into();
                return row;
            }
            let program = match compiled.lower(workers, &budget, prior) {
                Ok(program) => program,
                Err(error) => return check_row(mode, stats, false, Some(error)),
            };
            let cache = self
                .codegen
                .get_or_insert_with(|| SessionCodegen::new(self.verify));
            let result = match mode {
                Mode::Build(output) => {
                    emit_dev(path, &program, &compiled, output, workers, cache, hit).map(|()| None)
                }
                Mode::Run(values, runner) => {
                    let input = super::entry_signature(&compiled.program).and_then(|signature| {
                        super::admit_input(
                            &compiled.program,
                            signature,
                            values,
                            super::runtime::limits(),
                            true,
                            &mut budget,
                        )
                    });
                    let input = match input {
                        Ok(input) => input,
                        Err(error) => return check_row(mode, stats, false, Some(error)),
                    };
                    let options = match runner {
                        Runner::Cranelift => dev_options(path, &compiled, workers),
                        Runner::Llvm => Options {
                            workers,
                            optimization: Optimization::Speed,
                            verifier: true,
                            debug: Default::default(),
                        },
                    };
                    execute_dev(&program, &compiled, runner, options, &input, cache, hit).map(Some)
                }
                _ => unreachable!("only build and run use native code"),
            };
            if !matches!(mode, Mode::Run(_, Runner::Llvm)) {
                *counts = cache.counts();
            }
            let mut row = match result {
                Ok(output) => {
                    self.built = Some(compiled);
                    let mut row = check_row(mode, stats, false, None);
                    if let Some(text) = output {
                        row["output"] = text.into();
                    }
                    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
                    {
                        row["link_reused"] = cache.link_reused().into();
                        if matches!(mode, Mode::Run(_, Runner::Llvm)) {
                            row["llvm_object_reused"] = cache.llvm_object_reused().into();
                            row["llvm_object_compared"] = cache.llvm_object_compared().into();
                        }
                    }
                    row
                }
                Err(error) => check_row(mode, stats, false, Some(error)),
            };
            row["frontend_reused"] = hit.into();
            return row;
        }

        let checked = Passed {
            source: compiled.source,
            copies: compiled.generic_copies,
            entry: compiled.program.entry().clone(),
            nodes: budget.nodes_used(),
            instantiations: budget.instantiations_used(),
        };
        if previous.as_ref().is_some_and(|old| *old != checked) {
            return check_row(
                mode,
                Some(&self.compiler),
                false,
                Some("session check mismatch".into()),
            );
        }
        report_generic_copies(&checked.copies);
        self.last = Some(checked);
        check_row(mode, Some(&self.compiler), previous.is_some(), None)
    }
}

fn run_hosted(
    session: &mut super::self_hosted::Session,
    path: &Path,
    compiled: &Frontend,
    values: &[&str],
    budget: &mut AdmissionBudget,
    workers: std::num::NonZeroUsize,
    counts: &mut (usize, usize, usize),
) -> Result<String, String> {
    let admit = |program: &anvl_ssa::VerifiedProgram, budget: &mut AdmissionBudget| {
        super::admit_input(
            program,
            super::entry_signature(program)?,
            values,
            super::runtime::limits(),
            true,
            budget,
        )
    };
    let input = admit(&compiled.program, budget)?;
    let limits = admission_limits();
    let files = std::iter::once(("main", path, compiled.source.as_slice()));
    if let Some(own) = super::self_hosted::build_with(files, limits, workers, Some(session))? {
        let own_input = admit(&own, &mut AdmissionBudget::new(limits))?;
        if let Some(observation) =
            super::self_hosted::run(&own, &own_input, false, Optimization::None, workers)?
        {
            session.ran = true;
            return super::render_outcome(
                &observation,
                &compiled.display_names,
                &compiled.instance_names,
                false,
            );
        }
    }
    // Only an explicit pre-execution refusal reaches the Rust fallback.
    let program = super::compare_lowering(&compiled.program, workers, None, false, false)?
        .ok_or("native lowering is unsupported")?;
    let mut cache = SessionCodegen::new(false);
    let output = execute_dev(
        &program,
        compiled,
        Runner::Cranelift,
        dev_options(path, compiled, workers),
        &input,
        &mut cache,
        false,
    );
    *counts = cache.counts();
    output
}

fn dev_options(
    path: &Path,
    compiled: &Frontend,
    workers: std::num::NonZeroUsize,
) -> anvl_native::shared::native::Options {
    anvl_native::shared::native::Options {
        workers,
        optimization: anvl_native::shared::native::Optimization::None,
        verifier: true,
        debug: super::native_debug_lines(
            path.as_os_str(),
            &compiled.source,
            &compiled.source_locations,
            &compiled.program,
        ),
    }
}

fn execute_dev(
    program: &VerifiedLoweredProgram,
    compiled: &Frontend,
    runner: Runner,
    options: Options,
    input: &anvl_runtime::MachineInput,
    cache: &mut SessionCodegen,
    exact: bool,
) -> Result<String, String> {
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    {
        let profile = std::env::var_os("ANVL_PROFILE_COMPILE").is_some();
        let report = |name: &str, time: std::time::Duration| {
            if profile {
                eprintln!(
                    "compile stage: {name}: {:.3} ms",
                    time.as_secs_f64() * 1000.
                );
            }
        };
        let execution = match runner {
            Runner::Cranelift => cache.run_dev(program, &options, input, exact, report),
            Runner::Llvm => cache.run_llvm(program, &options, input, exact, report),
        }
        .map_err(|e| format!("native execution failed: {e:?}"))?;
        super::render_outcome(
            &execution.observation,
            &compiled.display_names,
            &compiled.instance_names,
            false,
        )
    }
    #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
    {
        let _ = (program, compiled, runner, options, input, cache, exact);
        Err("native run sessions require x86-64 Windows or Linux".into())
    }
}

// Rebuild the complete isolated development package, including the current
// source map. The ordinary packager owns exclusive creation of the output.
fn emit_dev(
    path: &Path,
    program: &VerifiedLoweredProgram,
    compiled: &Frontend,
    output: &Path,
    workers: std::num::NonZeroUsize,
    cache: &mut SessionCodegen,
    exact: bool,
) -> Result<(), String> {
    super::build::emit(
        program,
        &compiled.source,
        None,
        super::build::Backend {
            llvm: false,
            minimal: false,
            single_process: false,
        },
        output,
        dev_options(path, compiled, workers),
        Some((cache, exact)),
    )
}

#[test]
fn verified_hit_rejects_stale_debug_locations_before_codegen() {
    let workers = std::num::NonZeroUsize::MIN;
    let make = || {
        let source = b"module main; fn main() -> u8 !{panic} { 41_u8 + 1_u8 }".to_vec();
        let mut budget = admission_budget();
        let c = anvl_elaborate::compile_source_for_native_with_workers(
            &source,
            TargetPointerWidth::W64,
            &mut budget,
            &mut None,
            workers,
        )
        .unwrap();
        (Frontend::new(source, c), budget)
    };
    let (fresh, budget) = make();
    assert_eq!(
        fresh
            .lower(workers, &budget, Some(make().0))
            .unwrap()
            .function_count(),
        1
    );
    let (mut stale, _) = make();
    assert!(!stale.source_locations.is_empty());
    stale.source_locations.clear();
    assert_eq!(
        fresh.lower(workers, &budget, Some(stale)).unwrap_err(),
        "session frontend mismatch"
    );
}
