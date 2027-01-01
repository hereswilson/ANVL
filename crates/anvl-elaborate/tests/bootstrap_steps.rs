//! Programs that the compiler parts written in ANVL turn into steps, and these into code. The
//! verifier of the Rust compiler has to accept the steps, and running them has to give the right
//! result: in the interpreter for steps, with the native code of the Rust compiler, and with the
//! code for LLVM that is written in ANVL.
#![cfg(all(feature = "cli", anvl_native_sdk))]

#[path = "support/bootstrap_llvm.rs"]
mod bootstrap_llvm;
#[path = "../examples/support/bootstrap_native.rs"]
mod bootstrap_native;
#[path = "../examples/support/bootstrap_program.rs"]
mod bootstrap_program;
#[path = "../examples/support/bootstrap_steps.rs"]
mod bootstrap_steps;

use anvl_elaborate::{
    Compilation, CompilationDiagnostic, ModuleSource, compile_modules_for_check_with_workers,
};
use anvl_native::shared::{
    self,
    native::{Optimization, Options},
};
use anvl_runtime::{AllocationOperation, Outcome, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::{SsaInterpreter, VerifiedProgram};
use bootstrap_llvm::Made;
use bootstrap_native::{Program, TARGET};
use bootstrap_program::{Compiler, Native, skip_blanks};
use bootstrap_steps::{Declared, no_input, read, shown};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    num::NonZeroUsize,
    path::Path,
    sync::{
        LazyLock,
        atomic::{AtomicUsize, Ordering},
    },
};

/// The files of a program, as their names and sources. The main one comes first.
type Files = Vec<(String, String)>;

static COMPILER: LazyLock<Compiler> = LazyLock::new(Compiler::new);

fn one(source: &str) -> Files {
    vec![("main".into(), source.into())]
}

fn borrowed(files: &Files) -> Vec<(&str, &str)> {
    let files = files.iter();
    files
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect()
}

/// The steps for each program, with all of its files at once.
fn lowered(programs: &[Files]) -> Vec<String> {
    let programs: Vec<_> = programs.iter().map(borrowed).collect();
    let programs: Vec<_> = programs.iter().map(Vec::as_slice).collect();
    COMPILER.together(&programs)
}

fn compiled(files: &Files) -> Result<Compilation<()>, Option<CompilationDiagnostic>> {
    let modules = files[1..].iter().map(|(path, source)| ModuleSource {
        path,
        bytes: source.as_bytes(),
    });
    let most = AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap();
    let mut issue = None;
    let compiled = compile_modules_for_check_with_workers(
        files[0].1.as_bytes(),
        &modules.collect::<Vec<_>>(),
        TargetPointerWidth::W64,
        &mut AdmissionBudget::new(most),
        &mut issue,
        NonZeroUsize::MIN,
    );
    compiled.map_err(|_| issue)
}

/// Do something for each of these on several threads.
fn each<Input: Sync, Output: Send>(
    inputs: &[Input],
    work: impl Fn(&Input) -> Output + Sync,
) -> Vec<Output> {
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let mut found = std::thread::scope(|scope| {
        let runs = (0..workers.min(12)).map(|_| {
            scope.spawn(|| {
                let mut found = Vec::new();
                while let at = next.fetch_add(1, Ordering::Relaxed)
                    && let Some(input) = inputs.get(at)
                {
                    found.push((at, work(input)));
                }
                found
            })
        });
        let runs: Vec<_> = runs.collect();
        let found = runs.into_iter().flat_map(|run| run.join().unwrap());
        found.collect::<Vec<_>>()
    });
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, output)| output).collect()
}

/// The result in the interpreter for steps.
fn interpreted(program: &VerifiedProgram) -> String {
    let seen = SsaInterpreter::new(program, no_input()).run();
    seen.outcome().map_or_else(|| format!("{seen:?}"), shown)
}

fn allocation_requests(seen: &anvl_runtime::SemanticObservation) -> Vec<(u32, u64)> {
    seen.allocation_events()
        .iter()
        .map(|entry| {
            let request = entry.request();
            // The number of each kind of request in the native runtime.
            let operation = match request.operation() {
                AllocationOperation::TextSlice => 8,
                other => other as u32,
            };
            (operation, request.logical_extent())
        })
        .collect()
}

/// Who makes code from the steps.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// The native backend of the Rust compiler.
    Rust,
    /// The ANVL parts and LLVM, without and with optimization.
    Plain,
    Fast,
}

/// The result of the steps, if the interpreter and the code made in each of these ways say the
/// same. That includes the place of a panic, and what the program asks memory for.
fn result(
    steps: &str,
    files: &Files,
    compiled: &Compilation<()>,
    ways: &[Way],
) -> Result<String, String> {
    let declared = || Declared::of(compiled, &borrowed(files));
    let program = read(steps, &declared())?;
    let seen = SsaInterpreter::new(&program, no_input()).run();
    let outcome = seen.outcome().ok_or_else(|| format!("{seen:?}"))?;
    let asked = allocation_requests(&seen);
    let code = LazyLock::new(|| COMPILER.code(steps, TARGET));
    for way in ways {
        let (found, requests) = match way {
            Way::Rust => {
                let options = Options {
                    optimization: Optimization::None,
                    ..Options::default()
                };
                let actual = shared::native::run_verified(
                    &program,
                    &no_input(),
                    shared::native::Backend::Cranelift,
                    shared::Limits::default(),
                    &options,
                )
                .map_err(|error| format!("{error:?}"))?
                .observation;
                let found = actual.outcome().ok_or_else(|| format!("{actual:?}"))?;
                (found.clone(), allocation_requests(&actual))
            }
            _ => {
                let made = Made::new(code.as_ref()?, steps, declared(), *way == Way::Fast, 1)?;
                made.run(0, &no_input())?
            }
        };
        if found != *outcome {
            return Err(format!("{outcome:?}, but {way:?} gives {found:?}"));
        }
        if requests != asked {
            return Err(format!("{way:?} asks for {requests:?} and not {asked:?}"));
        }
    }
    Ok(shown(outcome))
}

/// Programs with their results. These were worked out by hand.
const RESULTS: &[(&str, &str)] = &[
    // Numbers. What is certain is only a number in the end.
    ("fn main() -> u32 !{} { 2 + 3 * 4 }", "14"),
    ("fn main() -> i8 !{panic} { let low = i8::MIN; low / 1 }", "-128"),
    ("fn main() -> i8 !{panic} { let low = i8::MIN; -low }", "panicked: Overflow"),
    ("fn main() -> u8 !{panic} { let n: u8 = 200; n + 56 }", "panicked: Overflow"),
    ("fn main() -> i32 !{panic} { let n = 0; 7 / n }", "panicked: DivideByZero"),
    ("fn main() -> i32 !{panic} { let n = -7; n % 4 }", "-3"),
    ("fn main() -> u32 !{panic} { let by = 32; 1_u32 << by }", "panicked: InvalidShift"),
    ("fn main() -> u8 !{panic} { let n: u8 = 0b1010; (n | 1) ^ (n & 2) ^ ~n }", "252"),
    ("fn main() -> f64 !{} { let half = 0.5; -half * 3.0 }", "-1.5"),
    ("fn main() -> u8 !{} { let n = 300_u32; u8::wrapping_from(n) }", "44"),
    ("fn main() -> u8 !{} { let n = 300_u32; u8::saturating_from(n) }", "255"),
    ("fn main() -> Option<u8> !{} { let n = 300_u32; u8::checked_from(n) }", "#1"),
    ("fn main() -> Option<u8> !{} { let n = 30_u32; u8::checked_from(n) }", "#0(30)"),
    ("fn main() -> i32 !{panic} { let n = -2.5; i32::floor_from(n) }", "-3"),
    ("fn main() -> u8 !{panic} { let n = 256_u32; u8(n) }", "panicked: Overflow"),
    ("fn main() -> char !{} { let c = 'a'; c }", "'a'"),
    // The right side only runs if it has to.
    (
        "fn zero() -> bool !{panic} { let n = 0; 1 / n == 1 }
        fn main() -> (bool, bool) !{panic} { (false && zero(), true || zero()) }",
        "(false, true)",
    ),
    (
        "fn main() -> bool !{panic} { let n = 0; n == 0 && 1 / n == 1 }",
        "panicked: DivideByZero",
    ),
    // Ways that meet.
    (
        "fn sign(n: i32) -> i32 !{} { if n < 0 { -1 } else if n == 0 { 0 } else { 1 } }
        fn main() -> [i32; 3] !{} { [sign(-5), sign(0), sign(9)] }",
        "[-1, 0, 1]",
    ),
    (
        "fn main() -> u32 !{panic} { var a = 1_u32; var b = 2_u32; if a < b { a = 5; } else { b = 7; }; a * 10 + b }",
        "52",
    ),
    (
        "fn pick(n: u32) -> u32 !{} { let x: u32 = if n == 0 { return 9; } else { 4 }; x }
        fn main() -> (u32, u32) !{} { (pick(0), pick(1)) }",
        "(9, 4)",
    ),
    // Loops.
    (
        "fn main() -> u32 !{panic} { var sum = 0_u32; for i in 0..5_u32 { if i == 3 { continue; }; sum = sum + i; }; sum }",
        "7",
    ),
    (
        "fn main() -> (u32, u32) !{panic} {
            var a = 0_u32; var b = 1_u32;
            for _ in 0..10_u32 { let next = a + b; a = b; b = next; };
            (a, b)
        }",
        "(55, 89)",
    ),
    (
        "fn main() -> u32 !{panic} { var n = 27_u32; var steps = 0_u32;
            while n != 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; steps = steps + 1; };
            steps
        }",
        "111",
    ),
    (
        "fn main() -> u32 !{panic} { var n = 0_u32; let found = loop { n = n + 7; if n % 5 == 0 { break n * 2; }; }; found + n }",
        "105",
    ),
    (
        "fn main() -> u8 !{} { let last = 255_u8; var count = 0_u8; for i in 253..last { count = i; }; count }",
        "254",
    ),
    (
        "fn main() -> u32 !{panic} {
            var count = 0_u32; var outer = 0_u32;
            loop {
                outer = outer + 1;
                while { if outer == 3 { break; }; count < outer * 10 } { count = count + 1; };
            };
            count
        }",
        "20",
    ),
    // Variables that share a number, before a call changes one of them.
    (
        "fn up(inout n: u32) !{panic} { n = n + 1; }
        fn main() -> (u32, u32) !{panic} { var a = 5_u32; var b = a; up(inout b); up(inout b); (a, b) }",
        "(5, 7)",
    ),
    (
        "fn swap(inout a: u32, inout b: u32) !{} { let held = a; a = b; b = held; }
        fn main() -> (u32, u32) !{} { var x = 1_u32; var y = 2_u32; swap(inout x, inout y); (x, y) }",
        "(2, 1)",
    ),
    (
        "fn first(inout row: [u8; 40]) -> u8 !{} { let before = row; row[0] = 9; before[0] }
        fn main() -> (u8, u8) !{} { var row = [3_u8; 40]; let old = first(inout row); (old, row[0]) }",
        "(3, 9)",
    ),
    (
        "fn fail(inout n: u32) !{panic} { n = 2; assert(n == 3); }
        fn main() -> u32 !{panic} { var n = 1_u32; fail(inout n); n }",
        "panicked: AssertionFailed",
    ),
    // Parts of a value.
    (
        "struct P { x: u32, y: [u32; 3], }
        fn main() -> P !{panic} { var p = P { y: [1, 2, 3], x: 0 }; let i = 1_usize; p.y[i] = 8; p.x = p.y[i] + p.y[2]; p }",
        "{11, [1, 8, 3]}",
    ),
    (
        "fn at(n: usize) -> usize !{panic} { panic(\"asked\") }
        fn main() -> u8 !{panic} { var grid = [[0_u8; 2]; 2]; let i = 2_usize; grid[i][at(1)] = 1; 0 }",
        "panicked: Bounds",
    ),
    (
        "const GRID: [[u8; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
        fn main() -> u32 !{panic} { var sum = 0_u32; for i in 0..2_usize { for k in 0..3_usize { sum = sum + u32(GRID[i][k]); }; }; sum }",
        "21",
    ),
    // Owned values: each way gives them away or drops them.
    (
        "fn main() -> text !{alloc, panic} { var word = \"a\"; for i in 0..3_u32 { word = text::concat(word, \"b\"); }; take word }",
        "\"abbb\"",
    ),
    (
        "fn eat(take word: text) -> usize !{} { text::byte_len(word) }
        fn main() -> usize !{alloc, panic} {
            var word = text::from_char('é'); var sum = 0_usize;
            loop { sum = sum + eat(take word); if sum > 5 { break; }; word = text::concat(\"xy\", \"z\"); };
            sum
        }",
        "8",
    ),
    (
        "fn eat(take word: text) -> usize !{} { text::byte_len(word) }
        fn some(n: u32) -> usize !{alloc} { let word = text::clone(\"abc\"); if n == 0 { eat(take word) } else { 7 } }
        fn main() -> (usize, usize) !{alloc} { (some(0), some(1)) }",
        "(3, 7)",
    ),
    (
        "fn risky(take word: text, n: u32) -> text !{panic} { let part = 6 / n; take word }
        fn main() -> text !{alloc, panic} { let a = text::clone(\"a\"); let b = risky(text::clone(\"b\"), 0); text::concat(a, b) }",
        "panicked: DivideByZero",
    ),
    (
        "struct P { name: text, n: u32, }
        fn main() -> usize !{alloc} { let p = P { name: text::clone(\"four\"), n: 1 }; { let q = text::clone(\"x\"); text::byte_len(p.name) } }",
        "4",
    ),
    (
        "fn main() -> text !{alloc} { let word = text::clone(\"end\"); match 1_u8 { 0 => { word }, _ => text::clone(\"\"), }; take word }",
        "\"end\"",
    ),
    // Patterns.
    (
        "enum Shape { Dot, Line(u32), Box { w: u32, h: u32, }, None(), }
        fn size(s: Shape) -> u32 !{panic} {
            match s { Shape::Dot => 0, Shape::Line(n) if n > 9 => 9, Shape::Line(n) => n, Shape::Box { h, w: 2 } => h, Shape::Box { w, h } => w * h, Shape::None() => 100, }
        }
        fn main() -> [u32; 6] !{panic} {
            [size(Shape::Dot), size(Shape::Line(12)), size(Shape::Line(4)), size(Shape::Box { h: 7, w: 2 }), size(Shape::Box { w: 3, h: 5 }), size(Shape::None())]
        }",
        "[0, 9, 4, 7, 15, 100]",
    ),
    (
        "enum Tree { Leaf(text), Fork(Box<Tree>, Box<Tree>), }
        fn join(take tree: Tree) -> text !{alloc} {
            match take tree { Tree::Leaf(word) => take word, Tree::Fork(a, b) => text::concat(join(unbox(take a)), join(unbox(take b))), }
        }
        fn main() -> text !{alloc} {
            let left = Tree::Fork(box(Tree::Leaf(\"a\")), box(Tree::Leaf(\"b\")));
            join(Tree::Fork(box(take left), box(Tree::Leaf(\"c\"))))
        }",
        "\"abc\"",
    ),
    (
        "fn main() -> u32 !{alloc, panic} {
            let pair = (text::clone(\"ab\"), Option::Some(5_u32));
            let size = match pair { (word, Option::Some(n)) => u32(text::byte_len(word)) * n, (_, Option::None) => 0, };
            size + (match take pair { (word, _) => u32(text::byte_len(word)), })
        }",
        "12",
    ),
    (
        "struct Row { note: Option<text>, n: u32, }
        fn main() -> u32 !{alloc} {
            var row = Row { note: Option::Some(text::clone(\"old\")), n: 1 };
            match row.note { Option::Some(_) => { row = Row { note: Option::None, n: 2 }; row.n }, Option::None => 0, }
        }",
        "2",
    ),
    // What the caller gets back, also from a function that fails or says what it does.
    (
        "fn half(n: Option<u32>) -> Option<u32> !{panic} { let m = n?; if m % 2 == 0 { Option::Some(m / 2) } else { Option::None } }
        fn main() -> [Option<u32>; 3] !{panic} { [half(Option::Some(8)), half(Option::Some(3)), half(Option::None)] }",
        "[#0(4), #1, #1]",
    ),
    (
        "fn word_if(ok: bool) -> Result<text, text> !{alloc} { if ok { Result::Ok(text::clone(\"yes\")) } else { Result::Err(text::clone(\"no\")) } }
        fn size(ok: bool) -> Result<usize, text> !{alloc} { let word = word_if(ok)?; Result::Ok(text::byte_len(word)) }
        fn main() -> (Result<usize, text>, Result<usize, text>) !{alloc} { (size(true), size(false)) }",
        "(#0(3), #1(\"no\"))",
    ),
    (
        "fn add(inout sum: u32, n: u32) -> u32 !{panic}
            requires n < 10; requires sum < 100; ensures sum > n; ensures result == n; { if n == 5 { sum = 0; return n; }; sum = sum + n; n }
        fn main() -> u32 !{panic} { var sum = 1_u32; add(inout sum, 9); add(inout sum, 5); sum }",
        "panicked: ContractViolation { phase: Ensures, ordinal: 0 }",
    ),
    (
        "fn add(n: u32) -> u32 !{panic} requires n > 0; requires n < 10; { n }
        fn main() -> u32 !{panic} { add(3) + add(10) }",
        "panicked: ContractViolation { phase: Requires, ordinal: 1 }",
    ),
    // Functions as values, and generic ones with several types.
    (
        "fn twice(n: u32) -> u32 !{panic} { n * 2 } fn same(n: u32) -> u32 !{} { n }
        fn apply(step: fn(u32) -> u32 !{panic}, n: u32) -> u32 !{panic} { step(step(n)) }
        fn main() -> (u32, u32) !{panic} { let plain = same; (apply(twice, 3), apply(plain, 3)) }",
        "(12, 3)",
    ),
    (
        "fn size(count: fn(text) -> usize !{}, word: text) -> usize !{} { count(word) }
        fn main() -> (usize, usize) !{} { (size(text::byte_len, \"é\"), size(text::scalar_count, \"é\")) }",
        "(2, 1)",
    ),
    (
        "struct Pair<A, B> { a: A, b: B, }
        fn turn<A, B>(take p: Pair<A, B>) -> Pair<B, A> !{} { match take p { Pair { a, b } => Pair { a: take b, b: take a }, } }
        fn main() -> Pair<text, u8> !{} { turn(turn(turn(Pair { a: 1_u8, b: \"x\" }))) }",
        "{\"x\", 1}",
    ),
    (
        "fn last<T>(take list: List<T>) -> Option<T> !{} {
            match take list { List::End => Option::None, List::More(item, rest) => match unbox(take rest) { List::End => Option::Some(take item), more => last(take more), }, }
        }
        enum List<T> { End, More(T, Box<List<T>>), }
        fn main() -> (Option<text>, Option<u8>) !{alloc} {
            (last(List::More(\"a\", box(List::More(\"b\", box(List::End))))), last(List::End))
        }",
        "(#0(\"b\"), #1)",
    ),
    // Texts.
    (
        "fn main() -> (Option<char>, Option<char>, Option<text>, Option<text>) !{alloc} {
            let word = \"aé水\"; (text::scalar_at(word, 1), text::scalar_at(word, 3), text::slice(word, 1, 3), text::slice(word, 2, 1))
        }",
        "(#0('é'), #1, #0(\"é水\"), #1)",
    ),
    ("fn main() -> text !{} { \"a\\\"\\n\\u{6c34}\" }", "\"a\\\"\\n水\""),
    ("fn main() -> u32 !{panic} { panic(\"stop\") }", "panicked: Explicit(\"stop\")"),
    // Comparing random programs found that the Rust compiler could not build these two.
    (
        "struct P { name: text, } fn make() -> P !{} { P { name: \"abc\" } } fn size(word: text) -> usize !{} { text::byte_len(word) }
        fn main() -> usize !{} { size({ let n = 1; make().name }) }",
        "3",
    ),
    (
        "fn f(n: u8) -> u8 !{} { if n == 1 { return 5; }; if loop { let m: u8 = loop { continue; break 1; }; break m == 1; } { 1 } else { 2 } }
        fn main() -> u8 !{} { f(1) }",
        "5",
    ),
    // A guard can match the same value again, and leave the function for the case of its own arm.
    // The arm can still use its names. The results are 7 * 10 + 4 and 7 + 300.
    (
        "fn f(r: Result<u8, u16>) -> u16 {
            match r {
                Result::Err(e) if { match r { Result::Ok(_) => (), Result::Err(_) => { return 7; }, }; true } => e,
                Result::Err(e) => e,
                Result::Ok(n) => u16(n),
            }
        }
        fn main() -> u16 { f(Result::Err(4)) * 10 + f(Result::Ok(4)) }",
        "74",
    ),
    (
        "fn f(r: Result<u8, u16>) -> u16 {
            match r {
                Result::Ok(n) if { match r { Result::Ok(_) => { return 7; }, Result::Err(_) => (), }; true } => u16(n),
                Result::Ok(_) => 19,
                Result::Err(e) => e,
            }
        }
        fn main() -> u16 { f(Result::Ok(4)) + f(Result::Err(300)) }",
        "307",
    ),
    // The guards also change a variable, look at it and at several names, and one is inside another.
    (
        "enum S { A(u8, [u8; 3]), B { n: u16, m: (u8, u8), }, C, }
        fn f(s: S, k: u8) -> u32 !{panic} {
            var sum = k;
            match s {
                S::A(n, row) if { sum = sum + n; match s { S::A(m, _) if m == n => sum > 3, _ => { return 1000; }, } } => u32(row[1]) * 10 + u32(sum),
                S::B { n, m: (a, b) } if { match s { S::C => (), S::A(_, _) => (), S::B { .. } => { if n > 500 { return 2000; }; }, }; a > b } => u32(n) + u32(a),
                S::B { n, .. } => u32(n) * 3 + u32(sum),
                S::A(n, _) if n > 1 && sum > 1 => u32(n) * 100 + u32(sum),
                _ => 9 + u32(sum),
            }
        }
        fn main() -> [u32; 7] !{panic} {
            let row = [4_u8, 5, 6];
            [f(S::A(2, row), 3), f(S::A(2, row), 1), f(S::B { n: 7, m: (3, 1) }, 1), f(S::B { n: 7, m: (1, 3) }, 1), f(S::B { n: 501, m: (3, 1) }, 1), f(S::C, 4), f(S::A(1, row), 1)]
        }",
        "[55, 203, 10, 22, 2000, 13, 11]",
    ),
];

/// Each program has to give its result: in the interpreter for the steps of the Rust compiler, and
/// in the one for the steps from ANVL as well as in these ways.
fn right_results(programs: &[(&str, &str)], ways: &[Way]) {
    let files: Vec<_> = programs.iter().map(|(source, _)| one(source)).collect();
    let compiled = each(&files, |files| {
        compiled(files).unwrap_or_else(|why| panic!("{}\n{why:?}", files[0].1))
    });
    let steps = lowered(&files);
    assert_eq!(steps.len(), programs.len());
    let cases = programs.iter().zip(&files).zip(&compiled).zip(&steps);
    let cases: Vec<_> = cases.collect();
    let wrong = each(
        &cases,
        |((((source, expected), files), compiled), steps)| {
            let theirs = interpreted(&compiled.program);
            let mine = result(steps, files, compiled, ways);
            let right = theirs == *expected && mine.as_deref() == Ok(*expected);
            (!right)
                .then(|| format!("expected {expected}, found {mine:?}, Rust {theirs}: {source}"))
        },
    );
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn verified_native_steps_preserve_requests_before_return_and_panic() {
    use anvl_native::shared::native::{Backend, NativeError, RunError, run_verified};
    use anvl_runtime::{
        AllocationResponse::Success, AllocationTranscriptEntry, IntegerWidth, MachineInput,
        MachineLimits, PanicPayload, RuntimeValue,
    };

    // Read the ANVL compiler's steps. Rust supplies declarations and a separate control.
    let files = one(r#"fn main(n: u8) -> u8 !{alloc, panic} {
            let a = text::clone("é");
            let word = text::concat(a, "!");
            n + u8(text::byte_len(word))
        }"#);
    let rust = compiled(&files).unwrap();
    let steps = lowered(std::slice::from_ref(&files));
    assert_eq!(steps.len(), 1);
    let program = read(&steps[0], &Declared::of(&rust, &borrowed(&files))).unwrap();
    let byte = |value| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    };
    let requests = [
        AllocationTranscriptEntry::new(0, AllocationOperation::TextClone, 2, Success),
        AllocationTranscriptEntry::new(1, AllocationOperation::TextConcat, 3, Success),
    ];
    let limits = shared::Limits::default();
    let options = Options::default();
    for backend in [Backend::Cranelift, Backend::Llvm] {
        let run =
            |input: &MachineInput, limits| run_verified(&program, input, backend, limits, &options);
        assert_eq!(
            run(&no_input(), limits).err(),
            Some(RunError::Native(NativeError::Protocol(
                "entry argument count"
            )))
        );
        for n in [252, 253] {
            let input = MachineInput::new([byte(n)], [], [], MachineLimits::development())
                .unwrap()
                .with_sufficient_resources();
            let seen = run(&input, limits).unwrap().observation;
            assert!(seen.complete());
            assert_eq!(seen.allocation_events(), &requests);
            if n == 252 {
                assert_eq!(seen.outcome(), Some(&Outcome::Return(byte(255))));
            } else {
                assert!(matches!(seen.outcome(), Some(Outcome::Panic(info))
                    if info.payload() == &PanicPayload::Overflow));
            }
            assert_eq!(seen, SsaInterpreter::new(&program, input.clone()).run());
            let control = SsaInterpreter::new(&rust.program, input).run();
            // Rust and ANVL can assign different node identities to the same panic.
            assert_eq!(
                shown(control.outcome().unwrap()),
                shown(seen.outcome().unwrap())
            );
        }
    }
    let denied = shared::Limits {
        functions: 0,
        ..limits
    };
    assert_eq!(
        run_verified(&program, &no_input(), Backend::Cranelift, denied, &options).err(),
        Some(RunError::Lowering(shared::Error::Limit("functions")))
    );
}

#[test]
fn programs_give_the_right_results() {
    right_results(RESULTS, &[Way::Rust, Way::Plain, Way::Fast]);
}

/// As much as a function or a file can have, and what is said about more.
#[test]
fn much_fits_into_a_program() {
    fn list(count: usize, item: impl Fn(usize) -> String) -> String {
        (0..count).map(item).collect::<Vec<_>>().join(", ")
    }
    let with_parameters = |count: usize| {
        let takes = list(count, |i| format!("a{i}: u8"));
        let given = list(count, |i| (i % 100).to_string());
        let last = count - 1;
        format!(
            "fn last({takes}) -> u8 !{{}} {{ a{last} }}\nfn main() -> u8 !{{}} {{ last({given}) }}"
        )
    };
    let with_types = |count: usize| {
        let types = list(count, |i| format!("T{i}"));
        let takes = list(count, |i| format!("take a{i}: T{i}"));
        let given = list(count, |i| format!("{i}_u8"));
        let last = count - 1;
        format!(
            "fn last<{types}>({takes}) -> T{last} !{{}} {{ take a{last} }}\nfn main() -> u8 !{{}} {{ last({given}) }}"
        )
    };
    let texts = (0..600).map(|i| format!("let t{i} = text::concat(\"a\", \"{i}\");\n"));
    let table = |i: usize| i * 7 % 1000;
    // Each line break is one character and two in the program.
    let letters = "abc\\n\u{e9}".repeat(6000);
    let functions = (0..900).map(|i| format!("fn say{i}() -> u16 !{{}} {{ {i} }}\n"));
    let programs = [
        (with_parameters(256), "55".to_string()),
        (with_types(64), "63".into()),
        (
            format!(
                "fn main() -> text !{{alloc}} {{\n{} take t599 }}",
                texts.collect::<String>()
            ),
            "\"a599\"".into(),
        ),
        (
            format!(
                "fn pick(i: usize) -> u16 !{{panic}} {{ let t = [0_u16, {}]; t[i + 1] }}
                fn main() -> u16 !{{panic}} {{ pick(4321) }}",
                list(5000, |i| table(i).to_string())
            ),
            table(4321).to_string(),
        ),
        (
            format!(
                "fn main() -> (usize, usize, Option<char>) !{{}} {{ let t = \"{letters}\";
                (text::byte_len(t), text::scalar_count(t), text::scalar_at(t, 29998)) }}"
            ),
            // `\u{e9}` is the last of five characters and has two bytes.
            "(36000, 30000, #0('\\n'))".into(),
        ),
        (
            format!(
                "{}fn main() -> u16 !{{panic}} {{ say7() + say899() }}",
                functions.collect::<String>()
            ),
            "906".into(),
        ),
    ];
    let borrowed = programs.each_ref();
    let borrowed = borrowed.map(|(source, result)| (source.as_str(), result.as_str()));
    right_results(&borrowed, &[Way::Rust, Way::Plain]);

    let lowered = lowered(&[one(&with_parameters(257))]);
    assert_eq!(lowered, ["stopped a call has too many arguments"]);
    let source = with_types(65);
    let checked = COMPILER.check(&[("main", &source)]).lines;
    assert_eq!(checked, "stopped there are too many type parameters");
}

/// Functions with their steps, also worked out by hand. Values and blocks have the numbers in
/// which they come.
const STEPS: &[(&str, &str)] = &[
    // Each operator follows its own left operand. Neither token index is a third operand.
    (
        "fn mix(a: f64, b: f64, c: f64) -> f64 !{} { a - b + c }",
        "fn main::mix
        takes read copy f64
        takes read copy f64
        takes read copy f64
        gives f64
        does
        block 1
        in 1 copy f64
        in 2 copy f64
        in 3 copy f64
        let 4 copy binary subtract 1 2 : f64
        let 5 copy binary add 4 3 : f64
        return 5",
    ),
    // An operator that can fail ends its block. Then the function fails for the same reason.
    (
        "fn part(n: u32) -> u32 !{panic} { 100 / n }",
        "fn main::part
        takes read copy u32
        gives u32
        does panic
        block 1
        in 1 copy u32
        let 2 copy number 100 : u32
        let 3 copy try_binary divide 2 1 : u32
        try 3 2 ok / 3 bad
        block 2
        in 4 copy u32
        return 4
        failures 0
        block 3
        in 5 copy reason
        raise 5",
    ),
    // If it does, everything that is there is dropped first, the last one first.
    (
        "fn last(word: text, n: u32) -> u32 !{alloc, panic} { let own = text::clone(word); let part = 100 / n; part }",
        "fn main::last
        takes read owned text
        takes read copy u32
        gives u32
        does alloc panic
        block 1
        in 1 owned text
        in 2 copy u32
        let 3 owned clone 1 : text
        let 4 copy number 100 : u32
        let 5 copy try_binary divide 4 2 : u32
        try 5 2 ok 1 3 / 3 bad 1 3
        block 2
        in 6 copy u32
        in 7 owned text
        in 8 owned text
        do drop 8
        do drop 7
        return 6
        failures 2
        block 3
        in 9 copy reason
        in 10 owned text
        in 11 owned text
        do drop 11
        do drop 10
        raise 9",
    ),
    // The two ways meet with a number of their own. The word is dropped where they do.
    (
        "fn size(take word: text, short: bool) -> usize !{} { if short { 1 } else { text::byte_len(word) } }",
        "fn main::size
        takes take owned text
        takes read copy bool
        gives usize
        does
        block 1
        in 1 owned text
        in 2 copy bool
        branch 2 2 1 / 3 1
        block 2
        in 3 owned text
        let 4 copy number 1 : usize
        jump 4 3 4
        block 3
        in 5 owned text
        let 6 copy bytes 5 : usize
        jump 4 5 6
        block 4
        in 7 owned text
        in 8 copy usize
        do drop 7
        return 8",
    ),
    // One way gives the word away. So the other one drops it before they meet.
    (
        "fn keep(take word: text, all: bool) -> text !{} { if all { take word } else { \"\" } }",
        "fn main::keep
        takes take owned text
        takes read copy bool
        gives text
        does
        block 1
        in 1 owned text
        in 2 copy bool
        branch 2 2 1 / 3 1
        block 2
        in 3 owned text
        jump 4 3
        block 3
        in 4 owned text
        let 5 owned text \"\" : text
        do drop 4
        jump 4 5
        block 4
        in 6 owned text
        return 6",
    ),
    // A loop starts with a new value for what changes in it.
    (
        "fn count(most: u32) -> u32 !{} { var n = 0_u32; for i in 0..most { n = i; }; n }",
        "fn main::count
        takes read copy u32
        gives u32
        does
        block 1
        in 1 copy u32
        let 2 copy number 0 : u32
        let 3 copy number 0 : u32
        jump 2 2 3
        block 2
        in 4 copy u32
        in 5 copy u32
        let 6 copy binary less 5 1 : bool
        branch 6 3 / 4
        block 3
        let 7 copy unit : unit
        let 8 copy next 5 : u32
        jump 2 5 8
        block 4
        let 9 copy unit : unit
        return 4",
    ),
    // The caller sees each new value of what it lends, also if the call fails.
    (
        "fn grow(inout word: text) !{alloc} { word = text::concat(word, \"!\"); }",
        "fn main::grow
        takes inout owned text
        gives unit
        does alloc
        block 1
        in 1 owned text
        let 2 owned text \"!\" : text
        let 3 owned concat 1 2 : text
        do drop 2
        do drop 1
        do commit 0 3
        let 4 copy unit : unit
        return 4 3",
    ),
    // What a name of a pattern looks into cannot go away before it.
    (
        "fn length(word: Option<text>) -> usize !{} { match word { Option::Some(w) => text::byte_len(w), Option::None => 0, } }",
        "fn main::length
        takes read owned Option<text>
        gives usize
        does
        block 1
        in 1 owned Option<text>
        let 2 copy test 1 case Option 0 one any : bool
        branch 2 2 1 / 3 1
        block 2
        in 3 owned Option<text>
        let 4 owned lend 3 : token
        let 5 owned borrow 3 4 p0 : text
        let 6 copy bytes 5 : usize
        do drop 5
        do back 4
        jump 4 3 6
        block 3
        in 7 owned Option<text>
        let 8 copy number 0 : usize
        jump 4 7 8
        block 4
        in 9 owned Option<text>
        in 10 copy usize
        do drop 9
        return 10",
    ),
];

/// The same steps, with values and blocks numbered as they come.
fn renumbered(steps: &str) -> String {
    let mut values = HashMap::new();
    let mut blocks = HashMap::new();
    for line in steps.lines() {
        let words: Vec<_> = line.split(' ').collect();
        match words[0] {
            "in" | "let" | "more" => values.insert(words[1], values.len() + 1),
            "block" => blocks.insert(words[1], blocks.len() + 1),
            _ => None,
        };
    }
    let lines = steps.lines().map(|line| {
        let words: Vec<_> = line.split(' ').collect();
        // Only some of the numbers are values. After the name of a step, that depends on it.
        let is_value = |at: usize| match (words[0], words.get(3).copied()) {
            ("failures", _) => false,
            ("let", Some("number" | "text")) => at == 1,
            ("let", Some("test")) => at == 1 || at == 4,
            ("do", _) if words[1] == "commit" => at == 3,
            _ => true,
        };
        let start = |at: usize| match words[0] {
            "block" => at == 1,
            "jump" => at == 1,
            "branch" | "try" => at == 2 || words[at - 1] == "/",
            _ => false,
        };
        let words = words.iter().enumerate().map(|(at, word)| {
            let known = if at > 0 && start(at) {
                blocks.get(word)
            } else if at > 0 && is_value(at) {
                values.get(word)
            } else {
                None
            };
            known.map_or(word.to_string(), usize::to_string)
        });
        words.collect::<Vec<_>>().join(" ")
    });
    lines.collect::<Vec<_>>().join("\n")
}

#[test]
fn functions_become_these_steps() {
    let main = "\nfn main() -> unit !{} {}";
    let programs = STEPS
        .iter()
        .map(|(source, _)| one(&format!("{source}{main}")));
    let programs: Vec<_> = programs.collect();
    let mut wrong = String::new();
    for ((source, expected), steps) in STEPS.iter().zip(lowered(&programs)) {
        let first = steps.split("fn main::main\n").next().unwrap();
        let found = renumbered(first.trim_end());
        let expected: Vec<_> = expected.lines().map(str::trim_start).collect();
        if found != expected.join("\n") {
            wrong += &format!("{source}\n{found}\n\n");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

// The first three programs were refusal probes. Both compilers must now execute them.
#[test]
fn self_hosted_updates_bindings_loans_and_matches() {
    let programs = &[
        (
            "struct P { a: text, n: u8, } fn main() -> u8 !{} { var p = P { a: \"x\", n: 1 }; p.n = 2; p.n }",
            "2",
        ),
        (
            "fn main() -> u8 !{} { match \"b\" { \"a\" => 1, _ => 2, } }",
            "2",
        ),
        (
            "struct P { n: u8, } fn set(inout n: u8) !{} { n = 1; } fn main() -> u8 !{} { var p = P { n: 0 }; set(inout p.n); p.n }",
            "1",
        ),
        (
            r#"struct P { name: text, n: u8, }
            fn main() -> (usize, u8) !{alloc} {
                var p = P { name: text::clone("é"), n: 9 };
                p.name = text::concat(p.name, "!");
                (text::byte_len(p.name), p.n)
            }"#,
            "(3, 9)",
        ),
        (
            "fn main() -> (u8, u8) !{} {
                let pair = (3_u8, 8_u8);
                let (a, b) = pair;
                (b, a)
            }",
            "(8, 3)",
        ),
        (
            "fn swap(inout a: u8, inout b: u8) !{} { let old = a; a = b; b = old; }
            fn main() -> [u8; 3] !{} {
                var row = [3_u8, 5, 7];
                swap(inout row[0], inout row[2]);
                row
            }",
            "[7, 5, 3]",
        ),
        // The loan must be checked before entering the callee.
        (
            "fn divide(inout n: u8, d: u8) !{panic} { n = n / d; }
            fn run(i: usize) -> u8 !{panic} {
                var row = [6_u8, 2];
                divide(inout row[i], 0);
                row[0]
            }
            fn main() -> u8 !{panic} { run(2) }",
            "panicked: Bounds",
        ),
        (
            r#"fn pick(s: text) -> u8 !{} { match s { "é" => 1, "é!" => 2, _ => 3, } }
            fn main() -> u8 !{alloc} { pick(text::concat("é", "!")) }"#,
            "2",
        ),
        (
            r#"fn f(r: Result<u8, text>) -> usize {
                match r {
                    Result::Err(e) if { match r { Result::Ok(_) => (), Result::Err(_) => { return 7; }, }; true } => text::byte_len(e),
                    Result::Err(e) => text::byte_len(e),
                    Result::Ok(n) => usize(n),
                }
            }
            fn main() -> (usize, usize) { (f(Result::Err("abc")), f(Result::Ok(4))) }"#,
            "(7, 4)",
        ),
    ];
    right_results(programs, &[Way::Rust, Way::Plain, Way::Fast]);
}

#[test]
fn self_hosted_projected_loans_and_owned_patterns() {
    let programs = &[
        // Exchange both owners, then read one sibling while replacing the other.
        (
            r#"struct Pair { left: text, right: text, }
            fn swap(inout a: text, inout b: text) !{} {
                let tmp = take a; a = take b; b = take tmp;
            }
            fn append(suffix: text, inout target: text) -> text !{alloc} {
                target = text::concat(target, suffix);
                text::concat(target, "!")
            }
            fn main() -> (bool, bool, bool) !{alloc} {
                var p = Pair { left: text::clone("hi"), right: text::clone("yo") };
                swap(inout p.left, inout p.right);
                let out = append(p.right, inout p.left);
                (p.left == "yohi", p.right == "hi", out == "yohi!")
            }"#,
            "(true, true, true)",
        ),
        // Both updates must reach the same root, without losing the returned text.
        (
            r#"struct State { name: text, counts: [u8; 2], }
            fn edit(inout name: text, inout count: u8) -> text !{alloc, panic} {
                name = text::concat(name, "*");
                count = count + 5;
                text::concat(name, "!")
            }
            fn main() -> (bool, [u8; 2], bool) !{alloc, panic} {
                var s = State { name: text::clone("Ada"), counts: [3, 4] };
                let out = edit(inout s.name, inout s.counts[1]);
                (s.name == "Ada*", s.counts, out == "Ada*!")
            }"#,
            "(true, [3, 9], true)",
        ),
        (
            "fn next(inout i: usize) -> usize !{panic} { let old = i; i = i + 1; old }
            fn bump(inout n: u8) !{panic} { n = n + 10; }
            fn main() -> (usize, [u8; 3]) !{panic} {
                var row = [2_u8, 4, 8];
                var i = 1_usize;
                bump(inout row[next(inout i)]);
                (i, row)
            }",
            "(2, [2, 14, 8])",
        ),
        (
            r#"struct Pair { left: text, right: text, }
            fn main() -> usize !{alloc} {
                let p = Pair { left: text::clone("é"), right: text::clone("water") };
                let Pair { left, right } = take p;
                let (kept, _) = (take right, take left);
                text::byte_len(kept)
            }"#,
            "5",
        ),
        // The nested match takes neither ownership nor the next arm's payload.
        (
            r#"fn size(r: Result<u8, text>) -> usize !{panic} {
                match r {
                    Result::Err(e) if match r {
                        Result::Err(s) => text::byte_len(s) == 1,
                        Result::Ok(_) => false,
                    } => text::byte_len(e),
                    Result::Err(e) => 10 + text::byte_len(e),
                    Result::Ok(n) => usize(n),
                }
            }
            fn main() -> (usize, usize, usize) !{panic} {
                (size(Result::Err("x")), size(Result::Err("é")), size(Result::Ok(6)))
            }"#,
            "(1, 12, 6)",
        ),
        // The text is active only if both tags match. The two active words have equal byte length.
        (
            r#"enum Msg { Data(Option<text>), Count(u8), }
            fn pick(m: Msg) -> u8 !{} {
                match m {
                    Msg::Data(Option::Some("é水")) => 1,
                    Msg::Data(Option::Some(_)) => 2,
                    Msg::Data(Option::None) => 3,
                    Msg::Count(n) => n,
                }
            }
            fn main() -> [u8; 4] !{alloc} {
                [pick(Msg::Count(0)), pick(Msg::Data(Option::None)),
                 pick(Msg::Data(Option::Some("水é"))), pick(Msg::Data(Option::Some(text::concat("é", "水"))))]
            }"#,
            "[0, 3, 2, 1]",
        ),
    ];
    right_results(programs, &[Way::Rust, Way::Plain, Way::Fast]);
}

#[test]
fn self_hosted_projected_loans_write_back_before_panic() {
    use anvl_runtime::{IntegerWidth, MachineInput, MachineLimits, PanicPayload, RuntimeValue};

    let files = one("fn change(inout a: u8, inout b: u8) -> u8 !{panic} {
            a = a + 50; b = b + 70; 1 / 0
        }
        fn main(inout row: [u8; 3]) -> u8 !{panic} {
            change(inout row[2], inout row[0])
        }");
    let rust = compiled(&files).unwrap();
    let steps = lowered(std::slice::from_ref(&files));
    assert_eq!(steps.len(), 1);
    let program = read(&steps[0], &Declared::of(&rust, &borrowed(&files))).unwrap();
    let row = |values: [u128; 3]| {
        RuntimeValue::Array(Box::new(values.map(|value| RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        })))
    };
    // Worker receipts lack entry inout outputs. Observe them in SSA and the verified lowered form.
    let target = if cfg!(windows) {
        shared::Target::WindowsX64V2
    } else {
        shared::Target::LinuxX64V2
    };
    for (producer, source) in [("Rust", &rust.program), ("ANVL", &program)] {
        let native =
            shared::lower_and_verify(source, target, shared::Limits::default(), NonZeroUsize::MIN)
                .unwrap_or_else(|error| panic!("{producer}: {error:?}"));
        // The callee writes index 2 before index 0. Only completed assignments survive.
        for (before, after, fault) in [
            ([2, 5, 9], [72, 5, 59], PanicPayload::DivideByZero),
            ([200, 5, 9], [200, 5, 59], PanicPayload::Overflow),
            ([2, 5, 211], [2, 5, 211], PanicPayload::Overflow),
        ] {
            let input =
                MachineInput::new([row(before)], [], [], MachineLimits::development()).unwrap();
            let seen = SsaInterpreter::new(source, input.clone()).run();
            assert!(seen.complete(), "{producer} {before:?}: {seen:?}");
            assert!(
                matches!(seen.outcome(), Some(Outcome::Panic(info)) if info.payload() == &fault),
                "{producer} {before:?}: {seen:?}"
            );
            assert_eq!(seen.inout_outputs(), &[row(after)], "{producer} {before:?}");
            let actual =
                shared::interpret_with_input(&native, &input, shared::ExecutionLimits::default())
                    .unwrap();
            assert_eq!(actual, seen, "{producer} {before:?}");
        }
    }
}

#[test]
fn self_hosted_projected_loans_return_both_updates() {
    // Keep a local root as the control for the same call through a parameter.
    check_projected_return(
        "fn change(inout a: u8, inout b: u8) !{panic} {
            a = a + 50; b = b + 70;
        }
        fn main() -> [u8; 3] !{panic} {
            var row = [2_u8, 5, 9];
            change(inout row[2], inout row[0]);
            row
        }",
        "[72, 5, 59]",
    );
}

#[test]
fn self_hosted_projected_loans_preserve_parameter_snapshot() {
    check_projected_return(
        "fn change(inout a: u8, inout b: u8) !{panic} {
            a = a + 50; b = b + 70;
        }
        fn update(inout row: [u8; 3]) -> [u8; 3] !{panic} {
            let before = row;
            change(inout row[2], inout row[0]);
            before
        }
        fn main() -> ([u8; 3], [u8; 3]) !{panic} {
            var row = [2_u8, 5, 9];
            let old = update(inout row);
            (old, row)
        }",
        "([2, 5, 9], [72, 5, 59])",
    );
}

// Observe the arrays through the worker's ordinary return channel.
fn check_projected_return(source: &str, expected: &str) {
    use anvl_native::shared::native::{Backend, run_verified};

    let files = one(source);
    let rust = compiled(&files).unwrap();
    let steps = lowered(std::slice::from_ref(&files));
    assert_eq!(steps.len(), 1);
    let program = read(&steps[0], &Declared::of(&rust, &borrowed(&files))).unwrap();
    let direct = anvl_runtime::Interpreter::new(&rust.graph, no_input())
        .run()
        .semantic_observation();
    assert!(direct.complete(), "{direct:?}");
    assert_eq!(shown(direct.outcome().unwrap()), expected);
    for (producer, source) in [("Rust", &rust.program), ("ANVL", &program)] {
        let seen = SsaInterpreter::new(source, no_input()).run();
        assert_eq!(seen, direct, "{producer}");
        for backend in [Backend::Cranelift, Backend::Llvm] {
            let actual = run_verified(
                source,
                &no_input(),
                backend,
                shared::Limits::default(),
                &Options::default(),
            )
            .unwrap_or_else(|error| panic!("{producer} {backend:?}: {error:?}"));
            assert_eq!(actual.observation, seen, "{producer} {backend:?}");
        }
    }
}

#[test]
fn self_hosted_rejects_invalid_patterns_loans_moves_and_effects() {
    for (source, code) in [
        (
            r#"struct P { name: text, } fn main() -> u8 !{} {
                var p = P { name: "a" }; let other = "b"; p.name = other; 0
            }"#,
            "O4002",
        ),
        (
            "fn main() -> u8 !{} { let Option::Some(n) = Option::Some(1_u8); n }",
            "T3020",
        ),
        (
            r#"fn main(s: text) -> u8 !{} { match s { "a" => 1, "a" => 2, _ => 3, } }"#,
            "T3021",
        ),
        (
            "struct P { n: u8, } fn set(inout a: u8, inout b: u8) !{} { a = b; }
            fn main() -> u8 !{} { var p = P { n: 1 }; set(inout p.n, inout p.n); p.n }",
            "O4004",
        ),
        (
            r#"fn main() -> u8 !{} {
                match Option::Some("x") { Option::Some(t) if { let u = take t; true } => 1, _ => 2, }
            }"#,
            "O4005",
        ),
        (
            r#"fn main() -> Result<text, AllocError> !{} { text::try_clone("hi") }"#,
            "E5001",
        ),
    ] {
        let issue = compiled(&one(source)).err().flatten().expect(source);
        assert_eq!(issue.code, code, "{source}");
        let answer = COMPILER.check(&[("main", source)]).lines;
        assert!(
            answer.starts_with(&format!("{code} main ")),
            "{source}: {answer}"
        );
    }
}

#[test]
fn self_hosted_fallible_allocations_stop_at_the_first_failure() {
    use anvl_native::shared::native::{Backend, run_verified};
    use anvl_runtime::{
        AllocationOperation::{TryBox, TryTextClone, TryTextConcat},
        AllocationResponse::{Failure, Success},
        AllocationTranscriptEntry as Entry, MachineInput, MachineLimits,
    };

    let files = one(r#"fn build() -> Result<Box<text>, AllocError> !{alloc} {
            let copy = text::try_clone("é")?;
            let joined = text::try_concat(copy, "!")?;
            try_box(take joined)
        }
        fn main() -> usize !{alloc} {
            match build() {
                Result::Ok(b) => text::byte_len(unbox(b)),
                Result::Err(AllocError::OutOfMemory) => 99,
                Result::Err(AllocError::CapacityOverflow) => 88,
            }
        }"#);
    let rust = compiled(&files).unwrap();
    let declared = || Declared::of(&rust, &borrowed(&files));
    let steps = lowered(std::slice::from_ref(&files));
    assert_eq!(steps.len(), 1);
    let steps = &steps[0];
    let program = read(steps, &declared()).unwrap();
    // UTF-8 bytes for the two strings, then one box. A failed request ends the trace.
    let copy = |reply| Entry::new(0, TryTextClone, 2, reply);
    let join = |reply| Entry::new(1, TryTextConcat, 3, reply);
    let boxed = |reply| Entry::new(2, TryBox, 1, reply);
    let mut cases = Vec::new();
    for (events, expected) in [
        (vec![copy(Failure)], "99"),
        (vec![copy(Success), join(Failure)], "99"),
        (vec![copy(Success), join(Success), boxed(Failure)], "99"),
        (vec![copy(Success), join(Success), boxed(Success)], "3"),
    ] {
        let input = MachineInput::new([], events.iter().cloned(), [], MachineLimits::development())
            .unwrap();
        let seen = SsaInterpreter::new(&program, input.clone()).run();
        let control = SsaInterpreter::new(&rust.program, input.clone()).run();
        for observation in [&control, &seen] {
            assert!(observation.complete(), "{observation:?}");
            assert_eq!(observation.allocation_events(), events.as_slice());
            assert_eq!(shown(observation.outcome().unwrap()), expected);
        }
        let native = run_verified(
            &program,
            &input,
            Backend::Cranelift,
            shared::Limits::default(),
            &Options::default(),
        )
        .unwrap();
        assert_eq!(native.observation, seen);
        cases.push((input, expected));
    }
    let code = COMPILER.code(steps, TARGET).unwrap();
    let wire = [(3_u32, 2_u64), (5, 3), (1, 1)];
    for fast in [false, true] {
        let made = Made::new(&code, steps, declared(), fast, 1).unwrap();
        for (input, expected) in &cases {
            let (outcome, requests) = made.run(0, input).unwrap();
            assert_eq!(shown(&outcome), *expected);
            assert_eq!(requests, wire[..input.allocator().len()]);
        }
        // Keep the original bootstrap harness control with no transcript.
        let (outcome, requests) = made.run(0, &no_input()).unwrap();
        assert_eq!(shown(&outcome), "3");
        assert_eq!(requests, [(3, 2), (5, 3), (1, 1)]);
        if !fast {
            for (events, error) in [
                (
                    vec![Entry::new(0, TryTextConcat, 2, Failure)],
                    "allocation transcript mismatch",
                ),
                (vec![copy(Success)], "missing allocation response"),
                (
                    vec![copy(Failure), join(Success)],
                    "unused allocation response",
                ),
            ] {
                let wrong =
                    MachineInput::new([], events, [], MachineLimits::development()).unwrap();
                assert_eq!(made.run(0, &wrong).unwrap_err(), error);
            }
        }
    }
}

/// What cannot be built yet, with the reason and the part of the source that it is about.
const NOT_READY: &[(&str, &str)] = &[
    (
        "fn main() -> usize !{} { let words = [\"a\", \"b\"]; 1 }",
        "elements [\"a\", \"b\"]",
    ),
    (
        "fn row<T>(take a: T) -> [T; 1] !{} { [take a] } fn main() -> u8 !{} { row(1_u8)[0] }",
        "",
    ),
    (
        "fn row<T>(take a: T) -> [T; 1] !{} { [take a] } fn main() -> u8 !{} { row(\"a\"); 1 }",
        "elements [take a]",
    ),
    (
        "fn set(inout words: [text; 2]) !{} { words[1] = \"b\"; } fn main() -> u8 !{} { 1 }",
        "changed words[1] = \"b\";",
    ),
    ("fn main() -> u8 !{} { break; 1 }", "no loop break;"),
    (
        "fn main() -> u8 !{} { while { continue; true } {}; 1 }",
        "no loop continue;",
    ),
    (
        "fn main() -> u8 !{alloc} { let f: fn(take u8) -> Box<u8> !{alloc} = box; 1 }",
        "function box",
    ),
    (
        "fn one() -> text !{} { \"1\" } fn main() -> text !{} { take one() }",
        "taken take one()",
    ),
    (
        "fn main() -> u8 !{} { match (1_u8, 0.5) { (1, 0.5) => 1, _ => 2, } }",
        "compared 0.5",
    ),
    ("fn main<T>() -> u8 !{} { 1 }", "main main"),
    // The first one counts. If two start together, the outer one does.
    (
        "fn main() -> u8 !{} { let a = [[\"a\"]]; break; 1 }",
        "elements [[\"a\"]]",
    ),
];

/// The place in a line `refused MODULE START END WHY`, as the user sees it.
fn refused<'a>(files: &'a Files, steps: &'a str) -> Option<(&'a str, &'a str, usize, &'a str)> {
    let rest = steps.trim_end().strip_prefix("refused ")?;
    let words: Vec<_> = rest.splitn(4, ' ').collect();
    let source = &files.iter().find(|(path, _)| path == words[0]).unwrap().1;
    let start = skip_blanks(source, words[1].parse().unwrap());
    let end: usize = words[2].parse().unwrap();
    Some((words[3], words[0], start, &source[start..end]))
}

/// Where the Rust compiler says that it cannot build something yet. A module that nobody gave
/// it has the same code.
fn not_ready(files: &Files, issue: &CompilationDiagnostic) -> Option<(String, usize)> {
    let (path, source) = &files[issue.file];
    (issue.code == "CLI0001" && !issue.message.contains("--module"))
        .then(|| (path.clone(), skip_blanks(source, issue.offset)))
}

#[test]
fn what_cannot_be_built_yet_is_refused_in_both() {
    let programs: Vec<_> = NOT_READY.iter().map(|(source, _)| one(source)).collect();
    let mut wrong = Vec::new();
    for ((files, steps), (source, expected)) in
        programs.iter().zip(lowered(&programs)).zip(NOT_READY)
    {
        let mine = refused(files, &steps);
        let said = mine.map_or(String::new(), |(why, _, _, text)| format!("{why} {text}"));
        let mine = mine.map(|(_, path, start, _)| (path.to_string(), start));
        let theirs = match compiled(files) {
            Ok(_) => None,
            Err(issue) => not_ready(files, &issue.expect("a place")),
        };
        if said != *expected || mine != theirs {
            wrong.push(format!(
                "expected {expected:?}, found {said:?}, Rust {theirs:?}: {source}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every example whose main function has no parameters, with the modules that go with it.
fn examples() -> Vec<Files> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/basics");
    let mut found = Vec::new();
    let mut folders = vec![root.clone()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().path());
        let (more, files): (Vec<_>, Vec<_>) = entries.partition(|path| path.is_dir());
        folders.extend(more);
        let list = folder.join("expected.json");
        if !list.exists() {
            continue;
        }
        let read = |file: &str| fs::read_to_string(folder.join(file)).unwrap();
        let cases: serde_json::Value = serde_json::from_str(&read("expected.json")).unwrap();
        for case in cases.as_array().into_iter().flatten() {
            let Some(file) = case["file"].as_str() else {
                continue;
            };
            let no_arguments = case["args"].as_array().is_none_or(Vec::is_empty);
            if !no_arguments || !files.contains(&folder.join(file)) {
                continue;
            }
            let mut program = one(&read(file));
            for (path, file) in case["modules"].as_object().into_iter().flatten() {
                program.push((path.clone(), read(file.as_str().unwrap())));
            }
            found.push(program);
        }
    }
    found
}

/// A step without its numbers and names: which kind it is, and of which types.
fn kind(step: &str) -> String {
    let mut kind = String::new();
    let mut rest = step;
    while let Some(first) = rest.chars().next() {
        let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_');
        let (word, more) = rest.split_at(end.unwrap_or(rest.len()).max(first.len_utf8()));
        kind += if kind.ends_with("::") {
            "name"
        } else if word.bytes().all(|byte| byte.is_ascii_digit()) {
            "1"
        } else {
            word
        };
        rest = more;
    }
    kind
}

#[test]
fn examples_give_the_same_results() {
    let programs = examples();
    // The other tests look at programs that the checker refuses.
    let theirs = each(&programs, compiled);
    let right = programs
        .into_iter()
        .zip(theirs)
        .filter_map(|(files, theirs)| match theirs {
            Ok(compiled) => Some((files, Ok(compiled))),
            Err(issue) => {
                let place = not_ready(&files, &issue?)?;
                Some((files, Err(place)))
            }
        });
    let (programs, theirs): (Vec<_>, Vec<_>) = right.unzip();
    let steps = lowered(&programs);
    // A program starts slowly on Windows. So only those run as code that have a step of a kind
    // that none before them has.
    let mut known = HashSet::new();
    let ways = steps.iter().map(|steps| {
        let before = known.len();
        known.extend(steps.lines().map(kind));
        if known.len() == before {
            &[][..]
        } else {
            &[Way::Fast]
        }
    });
    let ways: Vec<_> = ways.collect();
    let cases = programs.iter().zip(&theirs).zip(&steps).zip(&ways);
    let cases: Vec<_> = cases.collect();
    let wrong = each(&cases, |(((files, theirs), steps), ways)| {
        let (mine, theirs) = match theirs {
            Ok(compiled) => {
                let mine = result(steps, files, compiled, ways);
                (mine, interpreted(&compiled.program))
            }
            Err((path, start)) => {
                let mine = refused(files, steps);
                let mine = mine.map(|(_, path, start, _)| format!("refused {path} {start}"));
                (
                    Ok(mine.unwrap_or_default()),
                    format!("refused {path} {start}"),
                )
            }
        };
        (mine.as_ref() != Ok(&theirs)).then(|| format!("{mine:?} but Rust {theirs}: {files:?}"))
    });
    let code = ways.iter().filter(|ways| !ways.is_empty()).count();
    assert!(cases.len() > 400 && code > 150, "{} {code}", cases.len());
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Generic functions that ask for each other over three files, with types that only one of
/// them knows.
const SEVERAL: &str = "module main;
use list::{List, empty, more, each_size, last};
use words::{Word, loud, plain, size_of, text_of};
struct Mark { n: u32, }
fn main() -> (usize, u32, text) !{alloc, panic} {
    let words = more(more(empty(), plain(\"ab\")), loud(\"c\"));
    let marks = more(empty(), Mark { n: 7 });
    let size = each_size(words, size_of);
    let mark = match last(take marks) { Option::Some(mark) => mark.n, Option::None => 0, };
    (size, mark, match last(take words) { Option::Some(word) => text_of(take word), Option::None => \"\", })
}
module list;
use pair::{Pair, pair, left};
pub enum List<T> { End, More(Pair<T, Box<List<T>>>), }
pub fn empty<T>() -> List<T> !{} { List::End }
pub fn more<T>(take list: List<T>, take item: T) -> List<T> !{alloc} { List::More(pair(take item, box(take list))) }
pub fn last<T>(take list: List<T>) -> Option<T> !{} {
    match take list { List::End => Option::None, List::More(both) => Option::Some(left(take both)), }
}
pub fn each_size<T>(list: List<T>, size: fn(T) -> usize !{}) -> usize !{panic} {
    match list { List::End => 0, List::More(both) => size(both.a) + each_size(unbox(both.b), size), }
}
module pair;
pub struct Pair<A, B> { pub a: A, pub b: B, }
pub fn pair<A, B>(take a: A, take b: B) -> Pair<A, B> !{} { Pair { a: take a, b: take b } }
pub fn left<A, B>(take both: Pair<A, B>) -> A !{} { match take both { Pair { a, b: _ } => take a, } }
module words;
pub struct Word { chars: text, kind: Kind, }
enum Kind { Plain, Loud(u32), }
pub fn plain(chars: text) -> Word !{alloc} { Word { chars: text::clone(chars), kind: Kind::Plain } }
pub fn loud(chars: text) -> Word !{alloc} { Word { chars: text::concat(chars, \"!\"), kind: Kind::Loud(2) } }
pub fn size_of(word: Word) -> usize !{} { text::byte_len(word.chars) }
pub fn text_of(take word: Word) -> text !{} { match take word { Word { chars, kind: _ } => take chars, } }
";

/// Each file starts with a line `module` and its name.
fn files(program: &str) -> Files {
    let mut found: Files = Vec::new();
    for line in program.split_inclusive('\n') {
        let name = line.strip_prefix("module ");
        if let Some((name, _)) = name.and_then(|rest| rest.split_once(';')) {
            found.push((name.into(), String::new()));
        }
        found.last_mut().unwrap().1.push_str(line);
    }
    found
}

/// The functions among these steps, in the order of their names.
fn functions(steps: &str) -> BTreeMap<&str, &str> {
    let functions = steps.split("fn ").skip(1);
    functions
        .map(|function| function.split_once('\n').unwrap())
        .collect()
}

#[test]
fn files_can_be_lowered_one_by_one() {
    let mut programs = vec![files(SEVERAL)];
    programs.extend(examples().into_iter().filter(|files| files.len() > 1));
    let right = programs.into_iter().filter_map(|files| {
        let compiled = compiled(&files).ok()?;
        Some((files, compiled))
    });
    let (programs, theirs): (Vec<_>, Vec<_>) = right.unzip();
    assert!(programs.len() > 5, "{}", programs.len());
    let together = lowered(&programs);
    let mut wrong = Vec::new();
    for ((files, compiled), together) in programs.iter().zip(&theirs).zip(&together) {
        let files_ = borrowed(files);
        let apart = COMPILER.apart(&files_, &COMPILER.inputs(&files_));
        let mine = result(&apart, files, compiled, &[Way::Plain]);
        let theirs = interpreted(&compiled.program);
        if functions(&apart) != functions(together) || mine != Ok(theirs) {
            wrong.push(format!("{mine:?}: {files:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let first = result(&together[0], &programs[0], &theirs[0], &[]);
    assert_eq!(first.as_deref(), Ok("(4, 7, \"c!\")"));
}

/// The verifier finds a missing step, a value that is passed on twice or not at all, and one
/// that is dropped twice. So steps that it accepts are not right by chance.
#[test]
fn broken_steps_are_refused() {
    let source = "struct P { name: text, n: u32, }
        fn more(inout word: text, by: text) -> usize !{alloc, panic} { word = text::concat(word, by); text::byte_len(word) }
        fn main() -> u32 !{alloc, panic} {
            var word = text::clone(\"a\"); var sum = 0_u32;
            for i in 0..3_u32 {
                let p = P { name: text::clone(word), n: i };
                sum = sum + u32(more(inout word, p.name)) + match p { P { name, n } => if name == \"a\" { n + 10 } else { n }, };
            };
            sum
        }";
    let source = source.replace(
        "+ match p { P { name, n } => if name == \"a\" { n + 10 } else { n }, };",
        "+ (match p { P { name, n } => if name == \"a\" { n + 10 } else { n }, });",
    );
    let files = one(&source);
    let compiled = compiled(&files).unwrap();
    let declared = Declared::of(&compiled, &borrowed(&files));
    let steps = lowered(std::slice::from_ref(&files)).remove(0);
    let lines: Vec<_> = steps.lines().collect();
    // 2, 4 and 8 letters, then 0 + 1 + 2 and once 10.
    let right = result(&steps, &files, &compiled, &[]);
    assert_eq!(right.as_deref(), Ok("27"));
    let mut broken = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let mut change = |new: &[&str]| {
            let before = lines[..at].iter().chain(new).chain(&lines[at + 1..]);
            broken.push(before.copied().collect::<Vec<_>>().join("\n"));
        };
        let words: Vec<_> = line.split(' ').collect();
        match words[0] {
            "do" if words[1] != "commit" => {
                change(&[]);
                change(&[line, line]);
            }
            "let" if words[2] == "owned" => change(&[]),
            "failures" => {
                let steps: usize = words[1].parse().unwrap();
                change(&[&format!("failures {}", steps + 1)]);
            }
            "jump" | "branch" | "try" | "return" | "raise" => {
                change(&[]);
                if words.len() > 3 {
                    change(&[&words[..words.len() - 1].join(" ")]);
                    let twice = format!("{line} {}", words[words.len() - 1]);
                    change(&[&twice]);
                }
            }
            _ => {}
        }
    }
    assert!(broken.len() > 90, "{}", broken.len());
    let accepted = each(&broken, |steps| read(steps, &declared).is_ok());
    let accepted = broken
        .iter()
        .zip(accepted)
        .filter(|(_, accepted)| *accepted);
    let accepted: Vec<_> = accepted.map(|(steps, _)| steps.as_str()).collect();
    assert!(accepted.is_empty(), "{}", accepted.join("\n\n"));
}

/// Compare the exact material used by the two links, including embedded zeroes.
#[test]
fn stage_comparison_rejects_partial_success_and_different_artifacts() {
    use bootstrap_native::{compare_stages, require_checked};

    require_checked("checked\n").unwrap();
    for report in ["", "checked", "checked later\n", "checked\nstopped limit\n"] {
        assert!(require_checked(report).is_err(), "{report:?}");
    }
    compare_stages("fixture", b"MZ\0A", b"MZ\0A").unwrap();
    for (kind, old, new, offset) in [
        ("steps", "fn x\n", "fn y\n", 3),
        ("LLVM", "ret i8 1\n", "ret i8 1", 8),
        ("executable", "MZ\0A", "MZ\0B", 3),
    ] {
        let error = compare_stages(kind, old.as_bytes(), new.as_bytes()).unwrap_err();
        assert!(
            error.contains(&format!("{kind} differs at byte {offset}")),
            "{error}"
        );
    }
    assert!(compare_stages("executable", b"", b"").is_err());
}

/// Share the seed build, verification and Rust-lowered control across the two tests.
struct SelfBuild {
    files: Files,
    declared: Declared,
    steps: String,
    code: String,
    lowered_again: String,
}

static ITSELF: LazyLock<SelfBuild> = LazyLock::new(|| {
    let files = Compiler::files();
    let borrowed = borrowed(&files);
    let compiled = compiled(&files).unwrap();
    let declared = Declared::of(&compiled, &borrowed);
    bootstrap_native::require_checked(&COMPILER.check_self(&borrowed).lines).unwrap();
    let inputs = COMPILER.inputs(&borrowed);
    let steps = COMPILER.apart(&borrowed, &inputs);
    let program = read(&steps, &declared).unwrap();
    assert!(functions(&steps).len() > 900);
    let code = COMPILER.code(&steps, TARGET).unwrap();
    assert!(!code.is_empty());
    let other = Compiler::of(Native::of(compiled, Some(&program)));
    let lowered_again = other.apart(&borrowed, &inputs);
    SelfBuild {
        files,
        declared,
        steps,
        code,
        lowered_again,
    }
});

/// The same ANVL steps through the Rust compiler's native backend.
#[test]
fn the_compiler_lowers_itself() {
    assert!(
        ITSELF.lowered_again == ITSELF.steps,
        "from its own steps, it gives other ones"
    );
}

#[test]
fn the_compiler_makes_itself() {
    use bootstrap_native::compare_stages;

    let SelfBuild {
        files,
        declared,
        steps,
        code,
        ..
    } = &*ITSELF;
    let borrowed = borrowed(files);
    let compiler = |program: Program| Compiler::of(Native::from_copies(program.each_copy()));
    let program = Program::new(&[code], false, 8).unwrap();
    let stage_two = program.executable().unwrap();

    // Stage 2 has its own workers, interfaces and caches. Verify its output before linking.
    let second = compiler(program);
    assert_eq!(second.check(&borrowed).lines, "checked\n");
    let again = second.apart(&borrowed, &second.inputs(&borrowed));
    read(&again, declared).unwrap();
    compare_stages("steps", steps.as_bytes(), again.as_bytes()).unwrap();
    let emitted = second.code(&again, TARGET).unwrap();
    compare_stages("LLVM", code.as_bytes(), emitted.as_bytes()).unwrap();
    drop(second);

    let third = Program::new(&[&emitted], false, 1).unwrap();
    compare_stages("executable", &stage_two, &third.executable().unwrap()).unwrap();
    let optimized = compiler(Program::new(&[code], true, 8).unwrap()).code(steps, TARGET);
    assert!(
        optimized.as_ref() == Ok(code),
        "optimized, it gives other code"
    );
}
