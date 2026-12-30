//! The compiler that is written in ANVL, as compiled code. It checks a program of any size and
//! turns it into steps, and these into code for LLVM. Each file is looked at on its own, with an
//! interface in the place of every other file: just what this one needs of it. An answer about a
//! file depends on nothing but its input. So it is kept, and used again until the file or one of
//! these interfaces changes.
#![allow(dead_code)] // The tests and the example each need a part of this.
use anvl_elaborate::{Compilation, ModuleSource, compile_modules_for_process_exit_with_workers};
use anvl_native::shared::{
    self,
    native::{LinkedProgram, NativeError, Optimization, Options, SessionCodegen},
};
use anvl_runtime::{
    MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue, TargetPointerWidth,
    ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::VerifiedProgram;
use anvl_type::{CanonicalType, PrimitiveType};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt::Write,
    fs,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, TryLockError,
        atomic::{AtomicUsize, Ordering},
    },
};

#[path = "bootstrap_short.rs"]
mod short;

const TARGET: TargetPointerWidth = TargetPointerWidth::W64;
const MOST_COPIES: usize = 8;

pub type Native = ScopedNative<'static>;
pub type Compiler = ScopedCompiler<'static>;
pub type Copy = ScopedCopy<'static>;

/// A program in ANVL that takes a text and gives one back, as compiled code.
pub struct ScopedNative<'code> {
    /// A start changes who may read the executable, so on Windows two starts of one copy can get
    /// into each other's way. No two threads use the same one.
    copies: Vec<Mutex<ScopedCopy<'code>>>,
    next: AtomicUsize,
}

/// Runs a program with this input. If it cannot give an answer, the result is `stopped WHY`.
pub type ScopedCopy<'code> = Box<dyn Fn(&str) -> String + Send + Sync + 'code>;

/// All of its parts are one program, compiler.anvl. The first line of an input says what to do
/// with the rest.
pub struct ScopedCompiler<'code> {
    parts: ScopedNative<'code>,
    /// The answers about files, by their inputs.
    known: Mutex<HashMap<String, String>>,
    steps: Mutex<StepCache>,
}

// One generation, local to this compiler. Only whole replies live here,
// never the combined program, its verification or executable code.
#[derive(Default)]
struct StepCache {
    turn: Arc<()>,
    replies: HashMap<String, String>,
}

pub struct Answer {
    /// `checked`, `missing main` or the mistakes, as join.anvl says it. It is `stopped WHY` if
    /// the compiler could not go on.
    pub lines: String,
    /// The files that had to be checked for this. The others have an answer from before.
    pub checked: BTreeSet<String>,
}

/// What outline.anvl says about a file: the names that it imports, and the declarations that other
/// files can need.
struct Outline<'a> {
    imports: Vec<Name<'a>>,
    parts: Vec<Part<'a>>,
}

struct Part<'a> {
    name: &'a str,
    needs: Vec<Name<'a>>,
    code: &'a str,
}

/// A name behind its module.
type Name<'a> = (&'a str, &'a str);

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap())
}

/// A part of the compiler or its library, by its name.
pub fn part(name: &str) -> String {
    let own = format!("examples/bootstrap/{name}.anvl");
    if root().join(&own).exists() {
        return source(&own);
    }
    source(&format!("library/{name}.anvl"))
}

/// The functions that the code of every program can call.
fn helpers() -> String {
    source("examples/bootstrap/helpers.ll")
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn source(file: &str) -> String {
    let path = root().join(file);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The parts that this one needs. Each of them has every `use` at the start of a line.
pub fn parts(main: &str) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut next = vec![main.to_string()];
    while let Some(source) = next.pop() {
        for line in source.lines() {
            let path = line
                .strip_prefix("use ")
                .and_then(|path| path.split_once("::"));
            if let Some((name, _)) = path
                && !found.contains_key(name)
            {
                let source = part(name);
                next.push(source.clone());
                found.insert(name.to_string(), source);
            }
        }
    }
    found
}

/// Only the fixed compiler survives between requests. Each request gets its own
/// authenticated link, private execution directory and empty reply tables.
pub struct Prepared {
    compiled: Arc<Compilation<()>>,
    lowered: shared::VerifiedLoweredProgram,
    codegen: SessionCodegen,
}

impl Prepared {
    pub fn new(main: &str, parts: &BTreeMap<String, String>) -> Result<Self, String> {
        let compiled = Native::compile_parts(main, parts)?;
        let workers = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
        let lowered = Native::lower(&compiled.program, workers)?;
        Ok(Self {
            compiled: Arc::new(compiled),
            lowered,
            codegen: SessionCodegen::new(false),
        })
    }

    pub fn compiler(&mut self) -> Result<ScopedCompiler<'_>, String> {
        let start = std::env::var_os("ANVL_PROFILE_COMPILE").map(|_| std::time::Instant::now());
        let options = Options {
            workers: std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN),
            optimization: Optimization::None,
            verifier: true,
            ..Options::default()
        };
        let cranelift = std::cell::Cell::default();
        let profile = std::cell::Cell::new(None);
        let report = |stage: &str, time: std::time::Duration| match stage {
            "Cranelift" => cranelift.set(time),
            "native object" => profile.set(start.map(|t| (t.elapsed(), time))),
            _ => {}
        };
        #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
        let linked = self.codegen.link_dev(&self.lowered, &options, report);
        #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
        let linked = self
            .codegen
            .compile(&self.lowered, &options)
            .and_then(|artifact| {
                report("Cranelift", artifact.times.cranelift);
                report("native object", artifact.times.object);
                artifact.link(NonZeroUsize::MIN)
            });
        let linked = linked.map_err(|error| format!("{error:?}"))?;
        if let (Some(start), Some((codegen, object))) = (start, profile.get()) {
            let total = start.elapsed().as_nanos();
            let (compiled, reused, compared) = self.codegen.counts();
            #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
            let link_reused = self.codegen.link_reused();
            #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
            let link_reused = false;
            eprintln!(
                "compile stage: prepared compiler: codegen_ns={} cranelift_ns={} object_ns={} sdk_ns={} staging_ns={} link_ns={} total_ns={total} compiled={compiled} reused={reused} compared={compared} link_reused={link_reused}",
                codegen.as_nanos(),
                cranelift.get().as_nanos(),
                object.as_nanos(),
                linked.sdk_time.as_nanos(),
                linked.staging_time.as_nanos(),
                linked.link_time.as_nanos(),
            );
        }
        let native = ScopedNative::from_links(&self.compiled, vec![linked]);
        Ok(ScopedCompiler::of(native))
    }
}

impl Native {
    /// Compile it with the parts of the compiler that it uses.
    pub fn new(main: &str) -> Self {
        let made = Self::with(main, &parts(main), MOST_COPIES);
        made.unwrap_or_else(|why| panic!("the parts of the compiler are right: {why}"))
    }

    /// The same with these sources. At most `copies` inputs run at the same time.
    pub fn with(
        main: &str,
        parts: &BTreeMap<String, String>,
        copies: usize,
    ) -> Result<Self, String> {
        Self::link(Self::compile_parts(main, parts)?, None, copies)
    }

    /// Build one verified dev worker without starting it. Only prepare_frontend needs this.
    #[cfg(all(target_arch = "x86_64", any(windows, target_os = "linux")))]
    pub(super) fn prepare_frontend(sources: &[(&str, &str)]) -> Result<Vec<u8>, String> {
        let [("main", main), rest @ ..] = sources else {
            return Err("missing frontend entry".into());
        };
        let parts: BTreeMap<_, _> = rest
            .iter()
            .map(|&(name, text)| (name.to_owned(), text.to_owned()))
            .collect();
        if parts.len() != rest.len() || parts.contains_key("main") {
            return Err("duplicate frontend source".into());
        }
        let compiled = Self::compile_parts(main, &parts)?;
        // Typed admission charges one text primitive regardless of its contents.
        // Admit the largest request against this entry and its original context
        // before packaging. Each call still enforces the byte cap and runtime limits.
        machine_input(&compiled, &"x".repeat(65_536))
            .check_admission(
                &compiled.program.nominal_context().unwrap(),
                compiled.program.entry(),
                TARGET,
            )
            .map_err(|error| format!("frontend admission failed: {error:?}"))?;
        let workers = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
        let lowered = Self::lower(&compiled.program, workers)?;
        let options = Options {
            workers,
            optimization: Optimization::None,
            verifier: true,
            ..Options::default()
        };
        shared::native::compile(&lowered, &options)
            .and_then(|artifact| artifact.link(NonZeroUsize::MIN))
            .and_then(|linked| linked.frontend_bundle(sources))
            .map_err(|error| format!("{error:?}"))
    }

    fn compile_parts(
        main: &str,
        parts: &BTreeMap<String, String>,
    ) -> Result<Compilation<()>, String> {
        let modules: Vec<_> = parts
            .iter()
            .map(|(path, source)| ModuleSource {
                path,
                bytes: source.as_bytes(),
            })
            .collect();
        let workers = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
        let compiled = compile_modules_for_process_exit_with_workers(
            main.as_bytes(),
            &modules,
            TARGET,
            &mut budget(),
            &mut None,
            workers,
        );
        compiled.map_err(|error| format!("{error:?}"))
    }

    /// Compiled code for a program, or for other steps that should do the same.
    pub fn of(compiled: Compilation<()>, steps: Option<&VerifiedProgram>) -> Self {
        Self::link(compiled, steps, MOST_COPIES).unwrap()
    }

    fn lower(
        program: &VerifiedProgram,
        workers: NonZeroUsize,
    ) -> Result<shared::VerifiedLoweredProgram, String> {
        let target = if cfg!(windows) {
            shared::Target::WindowsX64V2
        } else {
            shared::Target::LinuxX64V2
        };
        let limits = shared::Limits::default();
        let lowered = shared::lower_and_verify(program, target, limits, workers);
        lowered.map_err(|error| format!("{error:?}"))
    }

    fn link(
        compiled: Compilation<()>,
        steps: Option<&VerifiedProgram>,
        copies: usize,
    ) -> Result<Self, String> {
        let workers = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
        let program = steps.unwrap_or(&compiled.program);
        let lowered = Self::lower(program, workers)?;
        // A linked program borrows this, for as long as the process runs.
        let lowered = Box::leak(Box::new(lowered));
        let options = Options {
            workers,
            optimization: Optimization::None,
            ..Options::default()
        };
        let artifact = shared::native::compile(lowered, &options);
        let artifact = artifact.map_err(|error| format!("{error:?}"))?;
        let links = std::thread::scope(|scope| {
            let link = || artifact.link(NonZeroUsize::MIN);
            let links: Vec<_> = (0..workers.get().min(copies))
                .map(|_| scope.spawn(link))
                .collect();
            let links = links.into_iter().map(|link| link.join().unwrap());
            links.collect::<Result<Vec<_>, _>>()
        });
        let links = links.map_err(|error| format!("{error:?}"))?;
        Ok(Self::from_links(&Arc::new(compiled), links))
    }
}

impl<'code> ScopedNative<'code> {
    fn from_links(compiled: &Arc<Compilation<()>>, links: Vec<LinkedProgram<'code>>) -> Self {
        let copies = links.into_iter().map(|linked| {
            let compiled = Arc::clone(compiled);
            Box::new(move |input: &str| {
                Self::text_request(
                    input,
                    || machine_input(&compiled, input),
                    |request| linked.execute_ordinary(request),
                )
            }) as ScopedCopy<'code>
        });
        Self::from_copies(copies.collect())
    }

    #[cfg(anvl_built_frontend)]
    pub fn embedded(
        frontend: &'code anvl_native::shared::native::Frontend,
        failure: &'code std::sync::OnceLock<NativeError>,
    ) -> Self {
        Self::from_copies(vec![Box::new(move |input| {
            Self::text_request(
                input,
                || {
                    // The package fixes the entry to one read-only text argument.
                    MachineInput::new(
                        [RuntimeValue::Text(input.into())],
                        [],
                        [],
                        MachineLimits::development(),
                    )
                    .expect("bounded compiler text input")
                    .with_sufficient_resources()
                },
                |request| {
                    frontend.execute(request).inspect_err(|error| {
                        // A package failure is not a source-language refusal. Carry it
                        // outside the text protocol so it cannot select Rust fallback.
                        if !matches!(error, NativeError::Incomplete(_)) {
                            let _ = failure.set(error.clone());
                        }
                    })
                },
            )
        })])
    }

    fn text_request(
        input: &str,
        request: impl FnOnce() -> MachineInput,
        execute: impl FnOnce(&MachineInput) -> Result<shared::native::Execution, NativeError>,
    ) -> String {
        if input.len() > LONGEST + 100 {
            return "stopped a file and what it uses have more than 65,536 bytes".into();
        }
        let request = request();
        let start = std::env::var_os("ANVL_PROFILE_COMPILE").map(|_| std::time::Instant::now());
        let run = execute(&request);
        if let (Some(start), Ok(execution)) = (start, &run) {
            let outer = start.elapsed();
            let kind = match input.split_ascii_whitespace().next() {
                Some("outline") => "outline",
                Some("check") => "check",
                Some("fused") => "fused",
                Some("join") => "join",
                Some("steps") => "steps",
                _ => "other",
            };
            eprintln!(
                "compile stage: worker {kind}: kernel_ns={} wall_ns={} outer_ns={}",
                execution.kernel_time.as_nanos(),
                execution.wall_time.as_nanos(),
                outer.as_nanos()
            );
        }
        let why = match run.as_ref().map(|run| run.observation.outcome()) {
            Ok(Some(Outcome::Return(RuntimeValue::Text(answer)))) => {
                return answer.to_string();
            }
            Ok(Some(Outcome::Panic(info))) => match info.payload() {
                PanicPayload::Explicit(why) => why.to_string(),
                other => format!("{other:?}"),
            },
            Err(NativeError::Incomplete(limit)) => format!("at the limit for {limit:?}"),
            other => format!("{other:?}"),
        };
        format!("stopped {}", why.replace('\n', " "))
    }

    /// A program that something else has compiled.
    pub fn from_copies(copies: Vec<ScopedCopy<'code>>) -> Self {
        let copies = copies.into_iter().map(Mutex::new).collect();
        let next = AtomicUsize::new(0);
        Self { copies, next }
    }

    /// A copy that is free, or the next one that will be.
    fn free(&self) -> MutexGuard<'_, ScopedCopy<'code>> {
        let first = self.next.fetch_add(1, Ordering::Relaxed) % self.copies.len();
        let (before, behind) = self.copies.split_at(first);
        for copy in behind.iter().chain(before) {
            match copy.try_lock() {
                Ok(copy) => return copy,
                Err(TryLockError::Poisoned(error)) => return error.into_inner(),
                Err(TryLockError::WouldBlock) => {}
            }
        }
        let next = self.copies[first].lock();
        next.unwrap_or_else(|error| error.into_inner())
    }

    /// What it says about each input. Several of them run at once.
    pub fn run<Input: AsRef<str> + Sync>(&self, inputs: &[Input]) -> Vec<String> {
        self.each(inputs, |copy, input| copy(input.as_ref()))
    }

    /// Do some work for each input, on several threads.
    pub fn each<Input: Sync, Output: Send>(
        &self,
        inputs: &[Input],
        work: impl Fn(&ScopedCopy<'code>, &Input) -> Output + Sync,
    ) -> Vec<Output> {
        let next = AtomicUsize::new(0);
        let mut answers = std::thread::scope(|scope| {
            let runs = (0..self.copies.len().min(inputs.len())).map(|_| {
                scope.spawn(|| {
                    let mut answers = Vec::new();
                    while let at = next.fetch_add(1, Ordering::Relaxed)
                        && let Some(input) = inputs.get(at)
                    {
                        answers.push((at, work(&self.free(), input)));
                    }
                    answers
                })
            });
            let runs: Vec<_> = runs.collect();
            let answers = runs.into_iter().flat_map(|run| run.join().unwrap());
            answers.collect::<Vec<_>>()
        });
        answers.sort_by_key(|(at, _)| *at);
        answers.into_iter().map(|(_, answer)| answer).collect()
    }
}

impl Compiler {
    pub fn new() -> Self {
        Self::of(Native::new(&part("compiler")))
    }
}

impl<'code> ScopedCompiler<'code> {
    /// The same program, compiled in some other way.
    pub fn of(parts: ScopedNative<'code>) -> Self {
        Self {
            parts,
            known: Mutex::default(),
            steps: Mutex::default(),
        }
    }

    // Take the last generation before doing any work. A failure leaves no
    // replies behind. Never hold the lock across calls into the compiler.
    fn take_steps(&self) -> StepCache {
        let mut cache = self.steps.lock().unwrap();
        cache.turn = Arc::new(());
        StepCache {
            turn: cache.turn.clone(),
            replies: std::mem::take(&mut cache.replies),
        }
    }

    fn keep_steps(&self, finished: StepCache) {
        let mut cache = self.steps.lock().unwrap();
        // A concurrent check or lowering may have superseded this one.
        if Arc::ptr_eq(&cache.turn, &finished.turn) {
            *cache = finished;
        }
    }

    /// The program itself, with all of its files.
    pub fn files() -> Vec<(String, String)> {
        let main = part("compiler");
        let parts = parts(&main);
        std::iter::once(("main".to_string(), main))
            .chain(parts)
            .collect()
    }

    /// Whether there is an answer to this input from before.
    fn knows(&self, input: &str) -> bool {
        self.known.lock().unwrap().contains_key(input)
    }

    /// The answer to each input, from before if there is one.
    pub fn ask(&self, inputs: &[String]) -> Vec<String> {
        self.ask_using(inputs, false)
    }

    fn ask_using(&self, inputs: &[String], batch: bool) -> Vec<String> {
        let new = inputs.iter().filter(|input| !self.knows(input));
        let new: Vec<_> = new.cloned().collect::<BTreeSet<_>>().into_iter().collect();
        let answers = if batch {
            self.grouped(&new)
        } else {
            self.parts.run(&new)
        };
        let mut known = self.known.lock().unwrap();
        if answers.iter().any(|reply| reply.starts_with("stopped ")) {
            // Resolve this call from its own misses and previous hits. Never
            // publish a partial phase or replace a stop with a concurrent hit.
            return inputs
                .iter()
                .map(|key| match new.binary_search(key) {
                    Ok(i) => answers[i].clone(),
                    Err(_) => known[key].clone(),
                })
                .collect();
        }
        known.extend(new.into_iter().zip(answers));
        inputs.iter().map(|input| known[input].clone()).collect()
    }

    // Only the self-build opts in, separately for outlines and checks.
    // Group cache misses by size, but restore their order before publication.
    fn grouped(&self, inputs: &[String]) -> Vec<String> {
        let mut order: Vec<_> = (0..inputs.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(inputs[i].len()));
        let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
        for i in order {
            // At most five decimal digits and a newline per item in a 32 KiB group.
            let size = inputs[i].len() + 6;
            if let Some((used, ids)) = groups
                .iter_mut()
                .find(|(used, ids)| ids.len() < 4 && *used + size <= 32768)
            {
                *used += size;
                ids.push(i);
            } else {
                groups.push(("batch 0\n".len() + size, vec![i]));
            }
        }
        let jobs: Vec<_> = groups
            .iter()
            .map(|(_, ids)| {
                if ids.len() == 1 {
                    return inputs[ids[0]].clone();
                }
                let mut job = format!("batch {}\n", ids.len());
                for &i in ids {
                    writeln!(job, "{}", inputs[i].chars().count()).unwrap();
                    job.push_str(&inputs[i]);
                }
                job
            })
            .collect();
        let mut answers = vec![String::new(); inputs.len()];
        for ((_, ids), reply) in groups.into_iter().zip(self.parts.run(&jobs)) {
            if reply.starts_with("stopped ") {
                // A stopped worker returned no frames. Every member failed,
                // including the one earliest in the caller's order.
                for i in ids {
                    answers[i] = reply.clone();
                }
            } else if ids.len() == 1 {
                answers[ids[0]] = reply;
            } else if Self::unpack(inputs, &ids, &reply, &mut answers).is_none() {
                panic!("invalid compiler batch");
            }
        }
        answers
    }

    // Use the same refusal tags as the ordinary checker. For a check reply
    // offsets belong to the named part or interface.
    fn batch_refusal(input: &str, why: &str, place: &str) -> Option<()> {
        let (source, place) = if let Some(source) = input.strip_prefix("outline\n") {
            (source, place)
        } else {
            let (module, place) = place.strip_suffix('\n')?.split_once(' ')?;
            let source = input
                .strip_prefix("check\n")?
                .split_terminator("\u{1}\n")
                .find_map(|part| {
                    let (header, source) = part.split_once('\n')?;
                    let name = header
                        .strip_prefix("part ")
                        .or_else(|| header.strip_prefix("interface "))?;
                    (name == module && !name.is_empty()).then_some(source)
                })?;
            (source, place)
        };
        let offset = |word: &str| {
            let n = word.parse::<usize>().ok()?;
            (word == n.to_string() && source.is_char_boundary(n)).then_some(n)
        };
        let (start, end) = match why {
            "error" => ("0", place),
            "refused" => place.strip_suffix(" large")?.split_once(' ')?,
            "CLI0001" | "A7001" => place.split_once(' ')?,
            _ => return None,
        };
        (offset(start)? <= offset(end)?).then_some(())
    }

    // Requests use ANVL scalar offsets. Replies use UTF-8 byte lengths.
    // A broken group is fatal: never retry a member or cache a partial reply.
    fn unpack(
        inputs: &[String],
        ids: &[usize],
        mut rest: &str,
        answers: &mut [String],
    ) -> Option<()> {
        for (ordinal, &i) in ids.iter().enumerate() {
            let (header, body) = rest.split_once('\n')?;
            let size = header.split_once(' ')?.1.parse::<usize>().ok()?;
            if size == 0 || header != format!("{ordinal} {size}") {
                return None;
            }
            let (answer, tail) = body.split_at_checked(size)?;
            if let Some((why, place)) = refusal(answer) {
                Self::batch_refusal(&inputs[i], why, place)?;
            } else if inputs[i].starts_with("outline\n") {
                let mut lines = answer.lines();
                if lines.next()?.split(' ').next()? != "imports"
                    || lines.next()?.split(' ').next()? != "needs"
                {
                    return None;
                }
            } else {
                let mut fields = answer.split_once('\n')?.0.strip_prefix("step ")?.split(' ');
                if fields.next()?.parse::<u8>().ok()? > 5 {
                    return None;
                }
                fields.next()?.parse::<u64>().ok()?;
                fields.next()?.parse::<u64>().ok()?;
                if fields.next().is_some() || !answer.ends_with('\n') {
                    return None;
                }
            }
            answers[i] = answer.to_owned();
            rest = tail;
        }
        rest.is_empty().then_some(())
    }

    /// These files, and every other one that they use. `find` gives the source of a module, if
    /// there is one. The names of the modules come with their sources.
    pub fn with_imports(
        &self,
        mut files: Vec<(String, String)>,
        mut find: impl FnMut(&str) -> Option<String>,
    ) -> Vec<(String, String)> {
        let mut done = 0;
        while done < files.len() {
            let new = files[done..].iter();
            let new: Vec<_> = new
                .map(|(_, source)| format!("outline\n{source}"))
                .collect();
            done = files.len();
            for said in self.ask(&new) {
                if refusal(&said).is_some() {
                    continue;
                }
                for (path, _) in Outline::read("", &said).imports {
                    if files.iter().all(|(known, _)| known != path)
                        && let Some(source) = find(path)
                    {
                        files.push((path.into(), source));
                    }
                }
            }
        }
        files
    }

    /// Check a program. The main file comes first, and no two files have one name.
    pub fn check(&self, files: &[(&str, &str)]) -> Answer {
        self.check_using(files, false)
    }

    /// Only for the compiler checking its own files in one cold round.
    pub(crate) fn check_self(&self, files: &[(&str, &str)]) -> Answer {
        self.check_using(files, true)
    }

    fn check_using(&self, files: &[(&str, &str)], batch: bool) -> Answer {
        let saved = self.take_steps();
        let answer = self.check_files(files, batch);
        if answer.lines.lines().next() == Some("checked") {
            self.keep_steps(saved);
        }
        answer
    }

    fn check_files(&self, files: &[(&str, &str)], batch: bool) -> Answer {
        let asked = |(_, source): &(&str, &str)| format!("outline\n{source}");
        let outlines = self.ask_using(&files.iter().map(asked).collect::<Vec<_>>(), batch);
        let refused = |lines| Answer {
            lines,
            checked: BTreeSet::new(),
        };
        for ((path, _), outline) in files.iter().zip(&outlines) {
            match refusal(outline) {
                Some(("stopped", _)) => return refused(outline.clone()),
                Some((why, place)) => return refused(format!("{why} {path} {place}\n")),
                None => {}
            }
        }
        let inputs = with_interfaces(files, &outlines);
        let inputs: Vec<_> = inputs
            .iter()
            .map(|input| format!("check\n{input}"))
            .collect();
        let new = files.iter().zip(&inputs);
        let new = new.filter(|(_, input)| !self.knows(input));
        let checked = new.map(|((path, _), _)| path.to_string()).collect();
        let results = self.ask_using(&inputs, batch);
        // An unframed stop or standalone parser refusal has no step
        // header. Join could discard it after a successful sibling.
        for result in &results {
            if result.starts_with("stopped ") {
                return refused(result.clone());
            }
            if batch && refusal(result).is_some() {
                return Answer {
                    lines: result.clone(),
                    checked,
                };
            }
        }
        let results = results.concat();
        let lines = self.ask(&[format!("join\n{results}")]).remove(0);
        Answer { lines, checked }
    }

    /// Each file of a right program, with the interfaces of the others that it needs.
    pub fn inputs(&self, files: &[(&str, &str)]) -> Vec<String> {
        let asked = |(_, source): &(&str, &str)| format!("outline\n{source}");
        let outlines = self.ask(&files.iter().map(asked).collect::<Vec<_>>());
        if let Some(stop) = outlines.iter().find(|line| line.starts_with("stopped ")) {
            return vec![stop.clone()];
        }
        with_interfaces(files, &outlines)
    }

    /// The steps for each program, with all of its files at once. Behind them comes what its
    /// types hold.
    pub fn together(&self, programs: &[&[(&str, &str)]]) -> Vec<String> {
        self.parts.each(programs, |copy, files| {
            let files = files.iter();
            let files = files.map(|(path, source)| format!("file {path}\n{source}\u{1}\n"));
            whole(copy, "steps", "", &files.collect::<String>())
        })
    }

    /// The steps for a program, one file after the other. `inputs` has each of the files with
    /// its interfaces.
    pub fn apart(&self, files: &[(&str, &str)], inputs: &[String]) -> String {
        self.apart_with_comparison(files, inputs, false)
    }

    /// With comparison, run every job and check every hit against its full fresh reply.
    pub fn apart_with_comparison(
        &self,
        files: &[(&str, &str)],
        inputs: &[String],
        compare: bool,
    ) -> String {
        self.apart_using(files, inputs, compare, None)
    }

    /// The single-file CLI already has page zero from this request's check.
    pub(crate) fn apart_from_first(
        &self,
        files: &[(&str, &str)],
        inputs: &[String],
        page: String,
    ) -> String {
        assert_eq!((files.len(), inputs.len()), (1, 1));
        self.apart_using(files, inputs, false, Some(page))
    }

    fn apart_using(
        &self,
        files: &[(&str, &str)],
        inputs: &[String],
        compare: bool,
        mut first_page: Option<String>,
    ) -> String {
        let mut saved = self.take_steps();
        if let Some(stop) = inputs.iter().find(|line| line.starts_with("stopped ")) {
            return format!("{stop}\n");
        }
        let mut previous = std::mem::take(&mut saved.replies);
        // Only use the per-file format made by with_interfaces. Otherwise
        // pass the inputs through as before, without retaining the result.
        let mut reusable = first_page.is_none()
            && files.len() == inputs.len()
            && files.iter().zip(inputs).all(|((name, src), input)| {
                input
                    .strip_prefix("part ")
                    .and_then(|s| s.split_once('\n'))
                    .is_some_and(|(path, body)| {
                        path == *name
                            && body
                                .strip_prefix(*src)
                                .is_some_and(|tail| tail.starts_with("\u{1}\n"))
                    })
            });
        if !reusable {
            previous.clear();
        }
        // These are retention caps only. Larger jobs still run normally.
        let mut left = 16 * 1024 * 1024_usize;
        let mut all = String::new();
        // Several files can say what a type holds. They have to agree.
        let mut holds = String::new();
        let mut known = HashMap::<String, String>::new();
        let mut asked = BTreeSet::new();
        let mut jobs: Vec<_> = (0..files.len()).map(|file| (file, String::new())).collect();
        while !jobs.is_empty() {
            // Each key is exactly the body after "steps 0": all requested copies
            // in order followed by the module, its source and every interface.
            let work: Vec<_> = jobs
                .into_iter()
                .map(|(file, mut key)| {
                    key.push_str(&inputs[file]);
                    let hit = previous.remove(&key);
                    (key, hit)
                })
                .collect();
            let misses: Vec<_> = work
                .iter()
                .filter(|(_, hit)| compare || hit.is_none())
                .map(|(key, _)| key.as_str())
                .collect();
            let mut fresh = if let Some(page) = first_page.take() {
                // Exactly one initial miss. Subsequent generic requests start at zero.
                let copy = self.parts.free();
                vec![whole_from(&copy, "steps", "", misses[0], Some(page))]
            } else {
                self.parts
                    .each(&misses, |copy, key| whole(copy, "steps", "", key))
            }
            .into_iter();
            let mut said = Vec::with_capacity(work.len());
            for (key, hit) in work {
                let reply = match hit {
                    Some(old) if !compare => old,
                    old => {
                        let reply = fresh.next().unwrap();
                        // A stop is not an answer to compare. Propagate it
                        // below in file order, discarding this generation.
                        if !reply.starts_with("stopped ") {
                            assert!(
                                old.is_none_or(|value| value == reply),
                                "cached steps differ"
                            );
                        }
                        reply
                    }
                };
                said.push((key, reply));
            }
            // A file can ask for a generic function of another one.
            let mut next = BTreeMap::<usize, String>::new();
            for line in said.iter().flat_map(|(_, reply)| reply.lines()) {
                if line.starts_with("refused ") || line.starts_with("stopped ") {
                    return format!("{line}\n");
                }
                if let Some(shape) = line.strip_prefix("type ") {
                    let name = shape.split(' ').next().unwrap().to_string();
                    let before = known.insert(name, line.into());
                    if before.is_none() {
                        writeln!(holds, "{line}").unwrap();
                    }
                    assert!(before.is_none_or(|before| before == line), "{line}");
                    continue;
                }
                let Some(name) = line.strip_prefix("want ") else {
                    all.push_str(line);
                    all.push('\n');
                    continue;
                };
                if asked.insert(name.to_string()) {
                    let plain = name.split('<').next().unwrap();
                    let (module, _) = plain.rsplit_once("::").expect("a name has its module");
                    let file = files.iter().position(|(path, _)| *path == module);
                    let wanted = next
                        .entry(file.expect("a file of the program"))
                        .or_default();
                    writeln!(wanted, "{line}").unwrap();
                }
            }
            for (key, reply) in said {
                // A generic provider may legitimately produce no steps yet.
                reusable &= reply.is_empty()
                    || reply.starts_with("fn ")
                    || reply.starts_with("want ")
                    || reply.starts_with("type ");
                let bytes = key.capacity() + reply.capacity();
                if reusable && bytes <= left && saved.replies.len() < 4096 {
                    left -= bytes;
                    saved.replies.insert(key, reply);
                }
            }
            jobs = next.into_iter().collect();
        }
        all += &holds;
        if reusable {
            self.keep_steps(saved);
        }
        all
    }

    /// The functions among these steps, in parts that fit into an input. Each part has all types.
    pub fn code_inputs(steps: &str) -> Result<Vec<String>, String> {
        if steps.starts_with("stopped ") || steps.starts_with("refused ") {
            return Err(steps.into());
        }
        let at = steps.find("\ntype ").map_or(steps.len(), |at| at + 1);
        let (functions, types) = steps.split_at(at);
        let mut inputs = vec![types.to_string()];
        let mut kinds = short::Kinds::default();
        let (mut from, mut size) = (0, 0);
        while from < functions.len() {
            let end = functions[from + 1..].find("\nfn ");
            let end = end.map_or(functions.len(), |end| from + 1 + end + 1);
            let function = &functions[from..end];
            let mut short = kinds.shorten(function);
            let last = inputs.last().unwrap().len() + short.len();
            if size > 0 && (size + function.len() > MUCH || last > LONGEST) {
                inputs.push(types.to_string());
                kinds = short::Kinds::default();
                short = kinds.shorten(function);
                size = 0;
            }
            let input = inputs.last_mut().unwrap();
            *input += &short;
            if input.len() > LONGEST {
                let name = function.lines().next().unwrap();
                return Err(name.replace("fn ", "refused size "));
            }
            (from, size) = (end, size + function.len());
        }
        Ok(inputs)
    }

    /// The code for LLVM of a program, from its steps and what its types hold. If something is
    /// too large for this, the result says what.
    pub fn code(&self, steps: &str, target: &str) -> Result<String, String> {
        let saved = self.take_steps();
        let result = self.emit_code(steps, target);
        if result.is_ok() {
            self.keep_steps(saved);
        }
        result
    }

    fn emit_code(&self, steps: &str, target: &str) -> Result<String, String> {
        let at = steps.find("\ntype ").map_or(steps.len(), |at| at + 1);
        let types = &steps[at..];
        let inputs = Self::code_inputs(steps)?;
        let codes = self
            .parts
            .each(&inputs, |copy, input| whole(copy, "code", "", input));
        let ends = |code: &&String| code.starts_with("refused ") || code.starts_with("stopped ");
        if let Some(refused) = codes.iter().find(ends) {
            return Err(refused.clone());
        }
        // The start has to know some things about the functions. Several of them can need the same
        // type. But two arguments of one type are not the same argument. Those that are used as
        // values have to be in their order in the program.
        let lines = codes.iter().flat_map(|code| code.lines());
        let lines: Vec<_> = lines.filter_map(|line| line.strip_prefix("; ")).collect();
        let values = lines.iter().filter_map(|line| line.strip_prefix("value "));
        let values: BTreeSet<_> = values.collect();
        let mut facts = BTreeSet::new();
        let mut input = types.to_string();
        // How many steps each function has, in parts that fit into an input. Each part comes with
        // the number of its first step in the program.
        let mut places = vec![(0, String::new())];
        let mut steps = 0;
        for line in lines {
            if let Some((name, count)) = line.strip_prefix("steps ").and_then(|f| f.split_once(' '))
            {
                if places.last().unwrap().1.len() + line.len() > LONGEST {
                    places.push((steps, String::new()));
                }
                writeln!(places.last_mut().unwrap().1, "{name} {count}").unwrap();
                steps += count.parse::<u64>().expect("a number of steps");
                if values.contains(name) {
                    writeln!(input, "; value {name}").unwrap();
                }
            } else if line.starts_with("takes ")
                || (!line.starts_with("value ") && facts.insert(line))
            {
                writeln!(input, "; {line}").unwrap();
            }
        }
        if input.len() > LONGEST {
            return Err("refused types".into());
        }
        let mut jobs = vec![("start", format!(" {target}"), input)];
        jobs.extend(
            places
                .into_iter()
                .map(|(first, functions)| ("places", format!(" {first}"), functions)),
        );
        let start = self.parts.each(&jobs, |copy, (command, rest, input)| {
            whole(copy, command, rest, input)
        });
        if let Some(stopped) = start.iter().find(ends) {
            return Err(stopped.clone());
        }
        Ok([start.concat(), helpers()].concat() + "\n" + &codes.concat())
    }
}

/// Why the parser refuses a file, and where. Otherwise, the outline of the file starts with its
/// imports.
fn refusal(outline: &str) -> Option<(&str, &str)> {
    outline
        .split_once(' ')
        .filter(|(why, _)| ["error", "CLI0001", "refused", "A7001", "stopped"].contains(why))
}

/// What a right program has that this compiler cannot build yet, by the last word of a line
/// `refused MODULE START END WHY`.
pub fn not_yet(why: &str) -> &'static str {
    match why {
        "elements" => "an array of owned values",
        "changed" => "changing a part of a value that also holds owned ones",
        "one name" => "a pattern after `let`",
        "no loop" => "`break` or `continue` without a loop",
        "function" => "this function as a value",
        "taken" => "`take` in front of a value without a name",
        "compared" => "a text or a fraction in a pattern",
        "lent" => "passing a part of a variable as `inout`",
        "memory" => "a function that says when the memory runs out",
        "large" => "so much in one file",
        _ => "a main function with type parameters",
    }
}

/// Each file with what it needs of the others, from what outline.anvl says about all of them.
pub fn with_interfaces(files: &[(&str, &str)], outlines: &[String]) -> Vec<String> {
    let outlines = files.iter().zip(outlines);
    let outlines = outlines.map(|((path, _), said)| (*path, Outline::read(path, said)));
    let outlines: BTreeMap<_, _> = outlines.collect();
    let inputs = files.iter().map(|(path, source)| {
        // The places of the parts that this file needs, by their module.
        let mut needed = BTreeMap::<&str, BTreeSet<usize>>::new();
        let mut next = outlines[path].imports.clone();
        while let Some((module, name)) = next.pop() {
            // A file that is not there leads to a mistake at the import.
            let outline = outlines.get(module).filter(|_| module != *path);
            let parts = outline.iter().flat_map(|outline| &outline.parts);
            for (at, part) in parts.enumerate() {
                if (part.name == name || part.name == "module")
                    && needed.entry(module).or_default().insert(at)
                {
                    next.extend(&part.needs);
                }
            }
        }
        let mut input = format!("part {path}\n{source}\u{1}\n");
        for (module, places) in needed {
            writeln!(input, "interface {module}").unwrap();
            input.extend(places.iter().map(|&at| outlines[module].parts[at].code));
            input.push_str("\u{1}\n");
        }
        input
    });
    inputs.collect()
}

/// An input can have 65,536 bytes, with a command in its first line.
const LONGEST: usize = 65_536 - 100;

/// Several inputs can be worked on at once. So one gets no more functions if it has this many bytes
/// of steps.
const MUCH: usize = 100_000;

/// A long result comes in several parts.
fn whole(copy: &ScopedCopy<'_>, command: &str, rest: &str, input: &str) -> String {
    whole_from(copy, command, rest, input, None)
}

fn whole_from(
    copy: &ScopedCopy<'_>,
    command: &str,
    rest: &str,
    input: &str,
    mut page: Option<String>,
) -> String {
    let mut all = String::new();
    let mut first = "0".to_string();
    loop {
        let part = page
            .take()
            .unwrap_or_else(|| copy(&format!("{command} {first}{rest}\n{input}")));
        if part.starts_with("refused ") || part.starts_with("stopped ") {
            return part;
        }
        // The next part goes on right behind this one, even inside a line.
        let last = part.trim_end().rfind('\n').unwrap_or(0);
        let Some(next) = part[last..].strip_prefix("\nnext ") else {
            return all + &part;
        };
        all += &part[..last];
        first = next.trim_end().to_string();
    }
}

impl<'a> Outline<'a> {
    fn read(path: &'a str, said: &'a str) -> Self {
        // A name without a module belongs to the file itself.
        let names = |line: &'a str| {
            let words = line.split(' ').skip(1);
            words.map(|name| name.rsplit_once("::").unwrap_or((path, name)))
        };
        let (imports, parts) = said
            .split_once('\n')
            .expect("the first line has the imports");
        let parts = parts.split("\u{1}\n").map(|part| {
            let (needs, code) = part.split_once('\n').expect("a part says what it needs");
            let mut needs = names(needs);
            let (_, name) = needs.next().unwrap_or_default();
            let needs = needs.collect();
            Part { name, needs, code }
        });
        Self {
            imports: names(imports).collect(),
            parts: parts.collect(),
        }
    }
}

/// A place starts where the token before it ends. Go on to what it is about.
pub fn skip_blanks(source: &str, from: usize) -> usize {
    let mut at = from;
    loop {
        let rest = &source[at..];
        let text = rest.trim_start();
        at += rest.len() - text.len();
        if !text.starts_with("//") {
            return at;
        }
        at += text.find('\n').unwrap_or(text.len());
    }
}

/// A program whose main function takes one text gets this one, with the limits of `anvl run`.
fn machine_input(compiled: &Compilation<()>, source: &str) -> MachineInput {
    let context = compiled.program.nominal_context().unwrap();
    let mut budget = budget();
    let source = ValidatedValue::from_untyped(
        RuntimeValue::Text(source.into()),
        CanonicalType::Primitive(PrimitiveType::Text),
        context.clone(),
        TARGET,
        &mut budget,
    );
    MachineInput::from_typed(
        vec![source.unwrap()],
        [],
        [],
        MachineLimits::development(),
        context,
        compiled.program.entry(),
        TARGET,
        &mut budget,
    )
    .unwrap()
    .with_sufficient_resources()
}
