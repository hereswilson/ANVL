//! Check a program of any size with the parts of the compiler that are written in ANVL, as
//! compiled code. Each file is checked on its own, with an interface in the place of every
//! other file that it needs. An answer depends on nothing but its input. So it is kept, and
//! used again until the file or one of these interfaces changes.
use anvl_elaborate::{Compilation, ModuleSource, compile_modules_for_process_exit_with_workers};
use anvl_native::shared::{
    self,
    native::{LinkedProgram, Optimization, Options},
};
use anvl_runtime::{
    MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_type::{CanonicalType, PrimitiveType};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt::Write,
    fs,
    num::NonZeroUsize,
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

const TARGET: TargetPointerWidth = TargetPointerWidth::W64;

/// All of it is one program, so it is compiled once. The first line of the input says what
/// to do with the rest.
const MAIN: &str = "use join::answer;
use lexer::at;
use lines::{line_end, piece};
use outline::outline_of;
use program::check_program;

fn main(src: text) -> text !{alloc, panic} {
    let input = piece(src, line_end(src, 0) + 1, text::scalar_count(src));
    match at(src, 0) { 'o' => outline_of(input), 'c' => check_program(input), _ => answer(input), }
}
";

/// A program in ANVL that takes a text and gives one back, as compiled code.
pub struct Native {
    compiled: Compilation<()>,
    /// One copy for each thread. A start changes who may read the executable, so on Windows two
    /// starts of one copy can get into each other's way.
    copies: Vec<LinkedProgram<'static>>,
}

pub struct Checker {
    parts: Native,
    known: HashMap<String, String>,
}

pub struct Answer {
    /// `checked`, `missing main` or the mistakes, as join.anvl says it.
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
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file = format!("{name}.anvl");
    let own = root.join("examples/bootstrap").join(&file);
    let path = if own.exists() {
        own
    } else {
        root.join("library").join(&file)
    };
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
        let parts = parts(main);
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
        )
        .expect("the parts of the compiler are right");
        let target = if cfg!(windows) {
            shared::Target::WindowsX64V2
        } else {
            shared::Target::LinuxX64V2
        };
        let limits = shared::Limits::default();
        let lowered = shared::lower_and_verify(&compiled.program, target, limits, workers);
        // A linked program borrows this, for as long as the process runs.
        let lowered = Box::leak(Box::new(lowered.unwrap()));
        let options = Options {
            workers,
            optimization: Optimization::None,
            ..Options::default()
        };
        let artifact = shared::native::compile(lowered, &options).unwrap();
        let copies = std::thread::scope(|scope| {
            let link = || artifact.link(NonZeroUsize::MIN).unwrap();
            let links: Vec<_> = (0..workers.get().min(8))
                .map(|_| scope.spawn(link))
                .collect();
            links.into_iter().map(|link| link.join().unwrap()).collect()
        });
        Self { compiled, copies }
    }

    /// What it says about each input. Several of them run at once.
    pub fn run<Input: AsRef<str> + Sync>(&self, inputs: &[Input]) -> Vec<String> {
        let next = AtomicUsize::new(0);
        let mut answers = std::thread::scope(|scope| {
            let runs = self.copies.iter().take(inputs.len()).map(|copy| {
                scope.spawn(|| {
                    let mut answers = Vec::new();
                    while let at = next.fetch_add(1, Ordering::Relaxed)
                        && let Some(input) = inputs.get(at)
                    {
                        answers.push((at, self.run_one(copy, input.as_ref())));
                    }
                    answers
                })
            });
            let runs: Vec<_> = runs.collect();
            let answers = runs.into_iter().flat_map(|run| run.join().unwrap());
            answers.collect::<Vec<_>>()
        });
        answers.sort();
        answers.into_iter().map(|(_, answer)| answer).collect()
    }

    fn run_one(&self, copy: &LinkedProgram, input: &str) -> String {
        let input = machine_input(&self.compiled, input);
        let execution = copy.execute_ordinary(&input).unwrap();
        match execution.observation.outcome() {
            Some(Outcome::Return(RuntimeValue::Text(answer))) => answer.to_string(),
            other => panic!("{other:?}"),
        }
    }
}

impl Checker {
    pub fn new() -> Self {
        Self {
            parts: Native::new(MAIN),
            known: HashMap::new(),
        }
    }

    /// The answer to each input, from before if there is one.
    fn ask(&mut self, inputs: &[String]) -> Vec<String> {
        let new = inputs
            .iter()
            .filter(|input| !self.known.contains_key(*input));
        let new: Vec<_> = new.cloned().collect::<BTreeSet<_>>().into_iter().collect();
        let answers = self.parts.run(&new);
        self.known.extend(new.into_iter().zip(answers));
        let known = inputs.iter().map(|input| self.known[input].clone());
        known.collect()
    }

    /// These files, and every other one that they use. `find` gives the source of a module, if
    /// there is one. The names of the modules come with their sources.
    pub fn with_imports(
        &mut self,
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
                if said.starts_with("error ") {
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
    pub fn check(&mut self, files: &[(&str, &str)]) -> Answer {
        let asked = |(_, source): &(&str, &str)| format!("outline\n{source}");
        let outlines = self.ask(&files.iter().map(asked).collect::<Vec<_>>());
        for ((path, _), outline) in files.iter().zip(&outlines) {
            if let Some(end) = outline.strip_prefix("error ") {
                return Answer {
                    lines: format!("error {path} {end}\n"),
                    checked: BTreeSet::new(),
                };
            }
        }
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
            let mut input = format!("check\npart {path}\n{source}\u{1}\n");
            for module in needed {
                let interface = outlines[module].interface;
                write!(input, "interface {module}\n{interface}\u{1}\n").unwrap();
            }
            input
        });
        let inputs: Vec<_> = inputs.collect();
        let new = files.iter().zip(&inputs);
        let new = new.filter(|(_, input)| !self.known.contains_key(*input));
        let checked = new.map(|((path, _), _)| path.to_string()).collect();
        let results = self.ask(&inputs).concat();
        let lines = self.ask(&[format!("join\n{results}")]).remove(0);
        Answer { lines, checked }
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
