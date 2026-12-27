//! Count actual starts below the bootstrap driver. Never use wall time as a test oracle.
#![cfg(all(feature = "cli", anvl_native_sdk))]

#[path = "../examples/support/bootstrap_program.rs"]
mod driver;
#[path = "../examples/support/bootstrap_steps.rs"]
#[allow(dead_code)]
mod steps;

use driver::{Compiler, Native};
use std::{
    num::NonZeroUsize,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

struct Runs {
    compiler: Compiler,
    starts: Arc<AtomicUsize>,
}

impl Runs {
    fn new(native: &Arc<Native>) -> Self {
        let starts = Arc::new(AtomicUsize::new(0));
        let workers = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
        let copies = (0..workers.get().min(8))
            .map(|_| {
                let count = starts.clone();
                let native = native.clone();
                Box::new(move |request: &str| {
                    count.fetch_add(1, Ordering::Relaxed);
                    native.run(&[request]).pop().unwrap()
                }) as driver::Copy
            })
            .collect();
        Self {
            compiler: Compiler::of(Native::from_copies(copies)),
            starts,
        }
    }

    fn lower(&self, name: &str, files: &[(&str, &str)]) -> (String, usize) {
        let phase = |label, before: Instant| {
            let n = self.starts.swap(0, Ordering::Relaxed);
            eprintln!("{name} {label}: {n} starts in {:?}", before.elapsed());
            n
        };
        self.starts.store(0, Ordering::Relaxed);
        let start = Instant::now();
        assert_eq!(self.compiler.check(files).lines, "checked\n");
        let inputs = self.compiler.inputs(files);
        phase("check+inputs", start);
        let start = Instant::now();
        let result = self.compiler.apart(files, &inputs);
        (result, phase("steps", start))
    }
}

fn verify(files: &[(&str, &str)], text: &str, answer: &str) {
    let modules = files[1..]
        .iter()
        .map(|(path, src)| anvl_elaborate::ModuleSource {
            path,
            bytes: src.as_bytes(),
        })
        .collect::<Vec<_>>();
    let limits = anvl_semantic::AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap();
    let compiled = anvl_elaborate::compile_modules_for_check_with_workers(
        files[0].1.as_bytes(),
        &modules,
        anvl_runtime::TargetPointerWidth::W64,
        &mut anvl_semantic::AdmissionBudget::new(limits),
        &mut None,
        NonZeroUsize::MIN,
    )
    .unwrap();
    let program = steps::read(text, &steps::Declared::of(&compiled, files)).unwrap();
    let seen = anvl_ssa::SsaInterpreter::new(&program, steps::no_input()).run();
    assert_eq!(steps::shown(seen.outcome().unwrap()), answer);
}

#[test]
fn edits_rebuild_only_changed_step_requests() {
    let native = Arc::new(Native::new(&driver::part("compiler")));
    let runs = Runs::new(&native);
    let files = |source| {
        [
            (
                "main",
                "module main; use a::value; fn main() -> u32 !{} { value() }",
            ),
            ("a", source),
            ("b", "module b; pub fn other() -> u32 !{} { 19 }"),
        ]
    };
    let first = "module a; pub fn value() -> u32 !{} { 7 }";
    let edit = "module a; pub fn value() -> u32 !{} { 8 }";
    let extra = "module a; pub fn value() -> u32 !{} { 8 } pub fn extra() -> u32 !{} { 3 }";
    let public = "module a; pub type Number = u32; pub fn value() -> Number !{} { 8 }";
    let build = |name, source, expected, answer| {
        let files = files(source);
        let (text, count) = runs.lower(name, &files);
        let fresh = Runs::new(&native).lower("fresh", &files);
        assert_eq!(fresh.1, 3);
        assert_eq!(text, fresh.0);
        verify(&files, &text, answer);
        assert_eq!(count, expected, "{name}");
    };
    build("cold", first, 3, "7");
    build("repeat", first, 0, "7");
    build("body", edit, 1, "8");
    build("a name that no other file uses", extra, 1, "8");
    build("interface", public, 2, "8");
    let bad = files("module a; pub fn value() -> bool !{} { true }");
    let error = runs.compiler.check(&bad).lines;
    assert!(error.starts_with("T3001 main "), "{error}");
    build("repair", public, 3, "8");

    let refused = [("main", "fn main<T>() -> u8 !{} { 1 }")];
    let inputs = runs.compiler.inputs(&refused);
    runs.starts.store(0, Ordering::Relaxed);
    for _ in 0..2 {
        let line = runs.compiler.apart(&refused, &inputs);
        assert!(
            line.starts_with("refused main ") && line.ends_with(" 7 main\n"),
            "{line}"
        );
        assert_eq!(runs.starts.swap(0, Ordering::Relaxed), 1);
    }
    build("after refusal", public, 3, "8");

    // The provider file is unchanged. Its base request gives no functions.
    // Only the consumer and the requested copy should run on a type edit.
    let generic = "module g; pub fn id<T>(take x: T) -> T !{} { take x }";
    for (ty, starts) in [("u32", 3), ("u8", 2), ("u8", 0), ("u32", 2)] {
        let src = format!("module main; use g::id; fn main() -> {ty} !{{}} {{ id(5_{ty}) }}");
        let files = [("main", src.as_str()), ("g", generic)];
        let (text, n) = runs.lower(ty, &files);
        assert_eq!(text, Runs::new(&native).lower("fresh", &files).0);
        verify(&files, &text, "5");
        assert_eq!(n, starts, "{ty}");
    }
}

#[test]
#[ignore = "measure a full self-lowering round with the pinned SDK"]
fn self_rebuild_starts() {
    let native = Arc::new(Native::new(&driver::part("compiler")));
    let runs = Runs::new(&native);
    let mut files = Compiler::files();
    let lower = |name, files: &[(String, String)]| {
        let inputs = files
            .iter()
            .map(|(name, src)| (name.as_str(), src.as_str()))
            .collect::<Vec<_>>();
        runs.lower(name, &inputs)
    };
    let (cold, starts) = lower("cold", &files);
    assert!(starts >= files.len() && cold.starts_with("fn "));
    let (warm, n) = lower("repeat", &files);
    assert!(warm == cold);
    assert_eq!(n, 0);
    files[0]
        .1
        .push_str("\n// Recheck the same compiler with a private edit.\n");
    let (edited, n) = lower("edit", &files);
    assert!(edited == cold);
    assert!((1..starts).contains(&n));
}

#[test]
fn comparison_rejects_a_changed_reply_and_discards_the_generation() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let starts = Arc::new(AtomicUsize::new(0));
    let count = starts.clone();
    let compiler = Compiler::of(Native::from_copies(vec![Box::new(move |_| {
        // Same length, changed literal on the second comparison.
        let n = if count.fetch_add(1, Ordering::Relaxed) < 2 {
            7
        } else {
            9
        };
        format!("fn main::main\ngives u8\ndoes\nblock 0\nlet 1 copy number {n} : u8\nreturn 1\n")
    })]));
    let source = "fn main() -> u8 !{} { 7 }";
    let files = [("main", source)];
    let inputs = [format!("part main\n{source}\u{1}\n")];
    let first = compiler.apart(&files, &inputs);
    assert!(first.contains("number 7 : u8"));
    assert_eq!(compiler.apart_with_comparison(&files, &inputs, true), first);
    let failure = catch_unwind(AssertUnwindSafe(|| {
        compiler.apart_with_comparison(&files, &inputs, true)
    }))
    .unwrap_err();
    let message = failure
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| failure.downcast_ref::<String>().map(String::as_str));
    assert_eq!(message, Some("cached steps differ"));
    assert!(compiler.apart(&files, &inputs).contains("number 9 : u8"));
    assert_eq!(starts.load(Ordering::Relaxed), 4);
}

#[test]
fn an_older_call_cannot_republish_after_an_empty_generation() {
    use std::sync::Barrier;
    let starts = Arc::new(AtomicUsize::new(0));
    let count = starts.clone();
    let gate = Arc::new(Barrier::new(2));
    let worker = gate.clone();
    let compiler = Compiler::of(Native::from_copies(vec![Box::new(move |_| {
        if count.fetch_add(1, Ordering::Relaxed) == 0 {
            worker.wait();
            worker.wait();
        }
        "fn main::test\n".into()
    })]));
    let file = ("main", "");
    let key = "part main\n\u{1}\n".to_owned();
    std::thread::scope(|scope| {
        let older = scope.spawn(|| compiler.apart(&[file], std::slice::from_ref(&key)));
        gate.wait();
        let empty = compiler.apart(&[], &[]);
        gate.wait();
        assert!(empty.is_empty());
        assert_eq!(older.join().unwrap(), "fn main::test\n");
    });
    // Duplicate jobs still give both replies in order. Neither can hit the retired generation.
    assert_eq!(
        compiler.apart(&[file; 2], &[key.clone(), key]),
        "fn main::test\nfn main::test\n"
    );
    assert_eq!(starts.load(Ordering::Relaxed), 3);
}

#[test]
fn batch_keeps_the_original_keys_and_first_error() {
    let native = Arc::new(Native::new(&driver::part("compiler")));
    let files = [
        (
            "main",
            "// λ🦀\nmodule main; use a::value; fn main() -> u32 !{} { value() }",
        ),
        ("a", "module a; pub fn value() -> u32 !{} { 7 }"),
    ];
    let runs = Runs::new(&native);
    let answer = runs.compiler.check_self(&files);
    assert_eq!(answer.lines, "checked\n");
    assert_eq!(runs.starts.load(Ordering::Relaxed), 3); // outlines, checks, join
    let cached = runs.compiler.check(&files);
    assert_eq!(cached.lines, answer.lines);
    assert!(cached.checked.is_empty());
    assert_eq!(runs.starts.load(Ordering::Relaxed), 3);
    let text = runs.compiler.apart(&files, &runs.compiler.inputs(&files));
    verify(&files, &text, "7");

    // Longest first on the wire, shortest first in the diagnostic.
    let bad = [("main", "!"), ("a", "    !")];
    let failed = Runs::new(&native);
    assert_eq!(failed.compiler.check_self(&bad).lines, "error main 1\n");
    assert_eq!(failed.starts.load(Ordering::Relaxed), 1);
    let wrong = [
        files[0],
        ("a", "module a; pub fn value() -> bool !{} { true }"),
    ];
    let error = Runs::new(&native).compiler.check_self(&wrong).lines;
    assert!(error.starts_with("T3001 main "), "{error}");
    assert_eq!(error, Runs::new(&native).compiler.check(&wrong).lines);
}

#[test]
fn batch_outline_refusals_match_the_parser_and_ordinary_driver() {
    let native = Arc::new(Native::new(&driver::part("compiler")));
    let deep = format!("fn f() {{ {}x{} }}", "(".repeat(40), ")".repeat(40));
    // interface_of uses the compact parser: identifier, path, path_primary,
    // expression, expression_statement and statement. The name f takes one
    // node. 1 + 6 * 21845 + 1 fills the tree at the next identifier, so
    // the semicolon is at 7 + 2 * 21845 + 1. This file runs as a single.
    let fits = format!("fn f(){{{}}}", "a;".repeat(7000));
    let large = format!("fn f(){{{}}}", "a;".repeat(32_000));
    for (source, expected, starts) in [
        ("fn f() -> u8 { ?todo }", "A7001 main 14 16\n", 1),
        (deep.as_str(), "CLI0001 main 48 49\n", 1),
        (fits.as_str(), "error a 1\n", 1),
        (large.as_str(), "refused main 43698 43699 large\n", 2),
    ] {
        let files = [("main", source), ("a", "!")];
        let grouped = Runs::new(&native);
        let answer = grouped.compiler.check_self(&files);
        assert_eq!(answer.lines, expected);
        assert_eq!(Runs::new(&native).compiler.check(&files).lines, expected);
        assert!(answer.checked.is_empty());
        assert_eq!(grouped.starts.load(Ordering::Relaxed), starts);
    }
}

#[test]
fn batch_part_refusal_cannot_be_hidden_by_another_files_main() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let compiler = |line: &'static str| {
        Compiler::of(Native::from_copies(vec![Box::new(move |request| {
            let frame = |x: &str, y: &str| format!("0 {}\n{x}1 {}\n{y}", x.len(), y.len());
            if request.starts_with("batch 2\n") && request.contains("\noutline\n") {
                return frame("imports\nneeds\n", "imports\nneeds\n");
            }
            if request.starts_with("batch 2\n") && request.contains("\ncheck\npart main\n") {
                return frame("step 0 0 0\nmain\n", line);
            }
            if request.starts_with("check\npart main\n") {
                return "fresh".into();
            }
            panic!("unexpected join or retry");
        })]))
    };
    let files = [("main", "main"), ("a", "λ")];
    for line in [
        "error a 2\n",
        "A7001 a 0 2\n",
        "CLI0001 a 0 2\n",
        "refused a 0 2 large\n",
    ] {
        assert_eq!(compiler(line).check_self(&files).lines, line);
    }
    for line in [
        "A7001 a 0 1\n",
        "A7001 a 2 0\n",
        "CLI0001 main 0 2\n",
        "CLI0001 a 0 3\n",
        "refused a 0 2\n",
        "refused a 0 2 large\nmain\n",
        "error a 02\n",
    ] {
        let c = compiler(line);
        let Err(fail) = catch_unwind(AssertUnwindSafe(|| c.check_self(&files))) else {
            panic!("accepted {line:?}")
        };
        assert_eq!(fail.downcast_ref::<&str>(), Some(&"invalid compiler batch"));
        // Even the well-formed sibling was not published.
        assert_eq!(c.ask(&["check\npart main\nmain\u{1}\n".into()]), ["fresh"]);
    }
}

#[test]
fn batch_rejects_damaged_frames_without_retry_and_keeps_large_singles() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    for reply in [
        "0 7\nerror 1",
        "0 7\nerror 10 7\nerror 1",
        "0 7\nerror 11 7\nerror 1x",
        "0 7\nerror 11 7\nerror λ",
        "0 7\nerror 11 0\n",
        "0 7\nerror 11 7\nnot ok!",
        "0 7\nerror 11 99\nerror 2",
        "0 7\nerror 11 9\nA7001 0 2",
        "0 7\nerror 11 11\nCLI0001 1 0",
        "0 7\nerror 11 11\nrefused 0 1",
    ] {
        let starts = Arc::new(AtomicUsize::new(0));
        let count = starts.clone();
        let compiler = Compiler::of(Native::from_copies(vec![Box::new(move |request| {
            count.fetch_add(1, Ordering::Relaxed);
            assert_eq!(request, "batch 2\n10\noutline\n !9\noutline\n!");
            reply.into()
        })]));
        let Err(fail) = catch_unwind(AssertUnwindSafe(|| {
            compiler.check_self(&[("main", "!"), ("a", " !")])
        })) else {
            panic!("bad batch accepted")
        };
        assert_eq!(fail.downcast_ref::<&str>(), Some(&"invalid compiler batch"));
        assert_eq!(starts.load(Ordering::Relaxed), 1);
    }
    let compiler = Compiler::of(Native::from_copies(vec![Box::new(|request| {
        assert!(request.starts_with("outline\n"));
        assert!(matches!(request.len(), 9 | 65_536));
        "error 1".into()
    })]));
    let full = "!".repeat(65_536 - "outline\n".len());
    assert_eq!(
        compiler.check_self(&[("main", &full), ("a", "!")]).lines,
        "error main 1\n"
    );
}

#[test]
#[ignore = "compare two cold compiler checks with the pinned SDK"]
fn batch_self_check_starts() {
    let native = Arc::new(Native::new(&driver::part("compiler")));
    let sources = Compiler::files();
    let files: Vec<_> = sources
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let ordinary = Runs::new(&native);
    let grouped = Runs::new(&native);
    let start = Instant::now();
    let plain = ordinary.compiler.check(&files);
    let plain_wall = start.elapsed();
    let start = Instant::now();
    let fast = grouped.compiler.check_self(&files);
    let grouped_wall = start.elapsed();
    let before = ordinary.starts.load(Ordering::Relaxed);
    let after = grouped.starts.load(Ordering::Relaxed);
    eprintln!("cold self check {before} -> {after} starts");
    eprintln!("cold self check {plain_wall:?} -> {grouped_wall:?} wall");
    assert_eq!(plain.lines, "checked\n");
    assert_eq!(fast.lines, plain.lines);
    assert_eq!(fast.checked, plain.checked);
    let mut keys: Vec<_> = files
        .iter()
        .map(|(_, src)| format!("outline\n{src}"))
        .collect();
    keys.extend(
        ordinary
            .compiler
            .inputs(&files)
            .iter()
            .map(|input| format!("check\n{input}")),
    );
    assert_eq!(grouped.compiler.ask(&keys), ordinary.compiler.ask(&keys));
    assert_eq!(grouped.starts.load(Ordering::Relaxed), after);
    assert_eq!(before, 2 * files.len() + 1);
    assert!(before >= after + 40, "{before} -> {after}");
}

#[test]
fn stopped_outline_batch_uses_caller_order_and_publishes_nothing() {
    let starts = Arc::new(AtomicUsize::new(0));
    let seen = starts.clone();
    let driver = Compiler::of(Native::from_copies(vec![Box::new(move |request| {
        seen.fetch_add(1, Ordering::Relaxed);
        if request.starts_with("batch 2\n") {
            "stopped small group".into()
        } else if request.starts_with("outline\nlong") {
            "stopped long file".into()
        } else {
            panic!("unexpected retry or join")
        }
    })]));
    // Scheduled first by size, but last in source order on the first call.
    let long = "long".repeat(9000);
    let a = ("main", "a");
    let b = ("b", "bb");
    let c = ("c", long.as_str());
    assert_eq!(driver.check_self(&[a, b, c]).lines, "stopped small group");
    assert_eq!(starts.load(Ordering::Relaxed), 2);
    assert_eq!(driver.check_self(&[c, b, a]).lines, "stopped long file");
    assert_eq!(starts.load(Ordering::Relaxed), 4);
}

#[test]
fn stopped_checks_and_join_do_not_turn_into_cached_answers() {
    let starts = Arc::new(AtomicUsize::new(0));
    let seen = starts.clone();
    let driver = Compiler::of(Native::from_copies(vec![Box::new(move |request| {
        let frame = |x: &str, y: &str| format!("0 {}\n{x}1 {}\n{y}", x.len(), y.len());
        match seen.fetch_add(1, Ordering::Relaxed) {
            0 if request.contains("\noutline\n") => frame("imports\nneeds\n", "imports\nneeds\n"),
            1 if request.contains("\ncheck\n") => "stopped type tables".into(),
            2 if request.contains("\ncheck\n") => frame("step 0 0 0\nmain\n", "step 0 0 0\n"),
            3 if request.starts_with("join\n") => "stopped joining".into(),
            4 if request.starts_with("join\n") => "checked\n".into(),
            _ => panic!("unexpected request: {request}"),
        }
    })]));
    let files = [("main", "x"), ("a", "y")];
    assert_eq!(driver.check_self(&files).lines, "stopped type tables");
    assert_eq!(starts.load(Ordering::Relaxed), 2);
    assert_eq!(driver.check_self(&files).lines, "stopped joining");
    assert_eq!(starts.load(Ordering::Relaxed), 4);
    assert_eq!(driver.check_self(&files).lines, "checked\n");
    assert_eq!(starts.load(Ordering::Relaxed), 5);
}

#[test]
fn stopped_later_page_wins_over_comparison_and_retires_the_generation() {
    let starts = Arc::new(AtomicUsize::new(0));
    let seen = starts.clone();
    let driver = Compiler::of(Native::from_copies(vec![Box::new(
        move |request| match seen.fetch_add(1, Ordering::Relaxed) {
            0 | 3 if request.starts_with("steps 0\n") => "fn main::main\n".into(),
            1 if request.starts_with("steps 0\n") => "fn partial\nnext 5\n".into(),
            2 if request.starts_with("steps 5\n") => "stopped lowering".into(),
            _ => panic!("unexpected request: {request}"),
        },
    )]));
    let files = [("main", "x")];
    let inputs = ["part main\nx\u{1}\n".into()];
    assert_eq!(driver.apart(&files, &inputs), "fn main::main\n");
    let stop = driver.apart_with_comparison(&files, &inputs, true);
    assert_eq!(stop, "stopped lowering\n");
    assert_eq!(driver.code(&stop, "target").unwrap_err(), stop);
    assert_eq!(starts.load(Ordering::Relaxed), 3);
    assert_eq!(driver.apart(&files, &inputs), "fn main::main\n");
    assert_eq!(starts.load(Ordering::Relaxed), 4);
}

#[test]
fn stopped_code_and_start_pages_discard_the_prefix() {
    for phase in ["code", "start", "places"] {
        let driver = Compiler::of(Native::from_copies(vec![Box::new(move |request| {
            if request.starts_with(&format!("{phase} 0")) {
                return "prefix\nnext 9\n".into();
            }
            if request.starts_with(&format!("{phase} 9")) {
                return format!("stopped {phase}");
            }
            let whole = ["code 0\n", "start 0 target\n", "places 0 0\n"];
            assert!(phase != "code" && whole.iter().any(|first| request.starts_with(first)));
            "body\n".into()
        })]));
        assert_eq!(
            driver.code("fn main::main\n", "target").unwrap_err(),
            format!("stopped {phase}")
        );
    }
}
