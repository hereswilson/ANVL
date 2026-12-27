//! The compiler that is written in ANVL, as compiled code. It checks a program of any size and
//! turns it into steps, and these into code for LLVM. Each file is looked at on its own, with an
//! interface in the place of every other file that it needs. An answer about a file depends on
//! nothing but its input. So it is kept, and used again until the file or one of these
//! interfaces changes.
#![allow(dead_code)] // The tests and the example each need a part of this.
use anvl_elaborate::{Compilation, ModuleSource, compile_modules_for_process_exit_with_workers};
use anvl_native::shared::{
    self,
    native::{NativeError, Optimization, Options},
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

const TARGET: TargetPointerWidth = TargetPointerWidth::W64;
const MOST_COPIES: usize = 8;

/// A program in ANVL that takes a text and gives one back, as compiled code.
pub struct Native {
    /// A start changes who may read the executable, so on Windows two starts of one copy can get
    /// into each other's way. No two threads use the same one.
    copies: Vec<Mutex<Copy>>,
    next: AtomicUsize,
}

/// Runs a program with this input. If it cannot give an answer, the result is `stopped WHY`.
pub type Copy = Box<dyn Fn(&str) -> String + Send + Sync>;

/// All of its parts are one program, compiler.anvl. The first line of an input says what to do
/// with the rest.
pub struct Compiler {
    parts: Native,
    /// The answers about files, by their inputs.
    known: Mutex<HashMap<String, String>>,
}

pub struct Answer {
    /// `checked`, `missing main` or the mistakes, as join.anvl says it. It is `stopped WHY` if
    /// the compiler could not go on.
    pub lines: String,
    /// The files that had to be checked for this. The others have an answer from before.
    pub checked: BTreeSet<String>,
}

/// What outline.anvl says about a file: the files that it imports, those that its interface
/// needs, and the interface.
struct Outline<'a> {
    imports: Vec<&'a str>,
    needs: Vec<&'a str>,
    interface: &'a str,
}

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
        let compiled = compiled.map_err(|error| format!("{error:?}"))?;
        Self::link(compiled, None, copies)
    }

    /// Compiled code for a program, or for other steps that should do the same.
    pub fn of(compiled: Compilation<()>, steps: Option<&VerifiedProgram>) -> Self {
        Self::link(compiled, steps, MOST_COPIES).unwrap()
    }

    fn link(
        compiled: Compilation<()>,
        steps: Option<&VerifiedProgram>,
        copies: usize,
    ) -> Result<Self, String> {
        let workers = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
        let program = steps.unwrap_or(&compiled.program);
        let target = if cfg!(windows) {
            shared::Target::WindowsX64V2
        } else {
            shared::Target::LinuxX64V2
        };
        let limits = shared::Limits::default();
        let lowered = shared::lower_and_verify(program, target, limits, workers);
        let lowered = lowered.map_err(|error| format!("{error:?}"))?;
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
        let compiled = Arc::new(compiled);
        let copies = links.into_iter().map(|linked| {
            let compiled = compiled.clone();
            Box::new(move |input: &str| {
                if input.len() > LONGEST + 100 {
                    return "stopped a file and what it uses have more than 65,536 bytes".into();
                }
                let run = linked.execute_ordinary(&machine_input(&compiled, input));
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
            }) as Copy
        });
        Ok(Self::from_copies(copies.collect()))
    }

    /// A program that something else has compiled.
    pub fn from_copies(copies: Vec<Copy>) -> Self {
        let copies = copies.into_iter().map(Mutex::new).collect();
        let next = AtomicUsize::new(0);
        Self { copies, next }
    }

    /// A copy that is free, or the next one that will be.
    fn free(&self) -> MutexGuard<'_, Copy> {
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
        work: impl Fn(&Copy, &Input) -> Output + Sync,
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

    /// The same program, compiled in some other way.
    pub fn of(parts: Native) -> Self {
        let known = Mutex::default();
        Self { parts, known }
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
        let new = inputs.iter().filter(|input| !self.knows(input));
        let new: Vec<_> = new.cloned().collect::<BTreeSet<_>>().into_iter().collect();
        let answers = self.parts.run(&new);
        let mut known = self.known.lock().unwrap();
        known.extend(new.into_iter().zip(answers));
        inputs.iter().map(|input| known[input].clone()).collect()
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
                for path in Outline::read(&said).imports {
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
        let asked = |(_, source): &(&str, &str)| format!("outline\n{source}");
        let outlines = self.ask(&files.iter().map(asked).collect::<Vec<_>>());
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
        let results = self.ask(&inputs);
        if let Some(stopped) = results.iter().find(|said| said.starts_with("stopped ")) {
            return refused(stopped.clone());
        }
        let results = results.concat();
        let lines = self.ask(&[format!("join\n{results}")]).remove(0);
        Answer { lines, checked }
    }

    /// Each file of a right program, with the interfaces of the others that it needs.
    pub fn inputs(&self, files: &[(&str, &str)]) -> Vec<String> {
        let asked = |(_, source): &(&str, &str)| format!("outline\n{source}");
        let outlines = self.ask(&files.iter().map(asked).collect::<Vec<_>>());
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
        let mut all = String::new();
        // Several files can say what a type holds. They have to agree.
        let mut holds = String::new();
        let mut known = HashMap::<String, String>::new();
        let mut asked = BTreeSet::new();
        let mut jobs: Vec<_> = (0..files.len()).map(|file| (file, String::new())).collect();
        while !jobs.is_empty() {
            let said = self.parts.each(&jobs, |copy, (file, wanted)| {
                whole(copy, "steps", "", &format!("{wanted}{}", inputs[*file]))
            });
            // A file can ask for a generic function of another one.
            let mut next = BTreeMap::<usize, String>::new();
            for line in said.iter().flat_map(|said| said.lines()) {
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
            jobs = next.into_iter().collect();
        }
        all + &holds
    }

    /// The functions among these steps, in parts that fit into an input. Each part has all types.
    /// What only cleans up after a failure is left out, because the program ends there.
    pub fn code_inputs(steps: &str) -> Result<Vec<String>, String> {
        let at = steps.find("\ntype ").map_or(steps.len(), |at| at + 1);
        let (functions, types) = steps.split_at(at);
        let mut inputs = vec![types.to_string()];
        let mut from = 0;
        while from < functions.len() {
            let end = functions[from + 1..].find("\nfn ");
            let end = end.map_or(functions.len(), |end| from + 1 + end + 1);
            let function = without_failures(&functions[from..end]);
            let last = inputs.last_mut().unwrap();
            if last.len() > types.len() && last.len() + function.len() > 58_000 {
                inputs.push(types.to_string());
            }
            let input = inputs.last_mut().unwrap();
            *input += &function;
            if input.len() > LONGEST {
                let name = function.lines().next().unwrap();
                return Err(name.replace("fn ", "refused size "));
            }
            from = end;
        }
        Ok(inputs)
    }

    /// The code for LLVM of a program, from its steps and what its types hold. If something is
    /// too large for this, the result says what.
    pub fn code(&self, steps: &str, target: &str) -> Result<String, String> {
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
        // The start has to know some things about each function. Several functions can need the
        // same type. But two arguments of one type are not the same argument.
        let mut facts = BTreeSet::new();
        let mut input = types.to_string();
        for line in codes.iter().flat_map(|code| code.lines()) {
            if line.starts_with("; takes ") || (line.starts_with("; ") && facts.insert(line)) {
                input += &format!("{line}\n");
            }
        }
        if input.len() > LONGEST {
            return Err("refused functions".into());
        }
        let starts = self.parts.each(&[input], |copy, input| {
            whole(copy, "start", &format!(" {target}"), input)
        });
        let start = starts.concat();
        if ends(&&start) {
            return Err(start);
        }
        Ok([start, helpers()].concat() + "\n" + &codes.concat())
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

fn with_interfaces(files: &[(&str, &str)], outlines: &[String]) -> Vec<String> {
    let outlines = outlines.iter().map(|outline| Outline::read(outline));
    let paths = files.iter().map(|(path, _)| *path);
    let outlines: BTreeMap<_, _> = paths.zip(outlines).collect();
    let inputs = files.iter().map(|(path, source)| {
        let mut needed = BTreeSet::new();
        let mut next = outlines[path].imports.clone();
        while let Some(module) = next.pop() {
            // A file that is not there leads to a mistake at the import.
            if let Some(outline) = outlines.get(module)
                && module != *path
                && needed.insert(module)
            {
                next.extend(&outline.needs);
            }
        }
        let mut input = format!("part {path}\n{source}\u{1}\n");
        for module in needed {
            let interface = outlines[module].interface;
            write!(input, "interface {module}\n{interface}\u{1}\n").unwrap();
        }
        input
    });
    inputs.collect()
}

/// The steps of a function up to the line `failures N`, and no ways that lead behind it.
fn without_failures(function: &str) -> String {
    let mut lines = String::new();
    for line in function.lines() {
        let way = line.split_once(" / ").filter(|_| line.starts_with("try "));
        lines += way.map_or(line, |(way, _)| way);
        lines.push('\n');
        if line.starts_with("failures ") {
            break;
        }
    }
    lines
}

/// An input can have 65,536 bytes, with a command in its first line.
const LONGEST: usize = 65_536 - 100;

/// A long result comes in several parts.
fn whole(copy: &Copy, command: &str, rest: &str, input: &str) -> String {
    let mut all = String::new();
    let mut first = "0".to_string();
    loop {
        let part = copy(&format!("{command} {first}{rest}\n{input}"));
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
    fn read(said: &'a str) -> Self {
        let (imports, rest) = said
            .split_once('\n')
            .expect("the first line has the imports");
        let (needs, interface) = rest
            .split_once('\n')
            .expect("the second line has the needs");
        let modules = |line: &'a str| line.split(' ').skip(1).collect();
        Self {
            imports: modules(imports),
            needs: modules(needs),
            interface,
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
