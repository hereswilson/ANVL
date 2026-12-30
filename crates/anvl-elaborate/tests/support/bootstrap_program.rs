//! Whole programs. program.anvl gets all files at once, and then one file at a time with what
//! the driver gives it of the others. Both have to say what the Rust compiler shows its user
//! first.
#[path = "../../examples/support/bootstrap_program.rs"]
pub(super) mod driver;
use super::{
    TARGET,
    bootstrap_names::checker::{Checked, types},
    bootstrap_types::{each, in_groups, many, shown},
    budget,
};
use anvl_elaborate::{
    CheckedCompilationError, ModuleSource, compile_modules_for_check_with_workers,
};
use driver::{Compiler, Native};
use std::{collections::BTreeSet, fs, num::NonZeroUsize, path::Path};

/// The files of a program, as their names and sources. The main one comes first.
type Files = Vec<(String, String)>;

/// Each file starts with a line `module` and its name.
fn files(program: &str) -> Files {
    let mut found: Files = Vec::new();
    for line in program.split_inclusive('\n') {
        let line = line.trim_start_matches(' ');
        let name = line.strip_prefix("module ");
        if let Some((name, _)) = name.and_then(|rest| rest.split_once(';')) {
            found.push((name.into(), String::new()));
        }
        found.last_mut().unwrap().1.push_str(line);
    }
    found
}

fn borrowed(files: &Files) -> Vec<(&str, &str)> {
    let files = files.iter();
    files
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect()
}

/// The first mistake that the Rust compiler shows: its code, its file and the byte where it
/// starts. Of a file that does not parse, there is only the name.
fn rust(files: &Files) -> String {
    let modules = files[1..].iter().map(|(path, source)| ModuleSource {
        path,
        bytes: source.as_bytes(),
    });
    let mut issue = None;
    let result = compile_modules_for_check_with_workers(
        files[0].1.as_bytes(),
        &modules.collect::<Vec<_>>(),
        TARGET,
        &mut budget(),
        &mut issue,
        NonZeroUsize::MIN,
    );
    match (result, issue) {
        (Ok(_), _) => "checked".into(),
        (Err(_), Some(found)) if found.code.starts_with(['P', 'L']) => {
            format!("error {}", files[found.file].0)
        }
        (Err(_), Some(found)) => shown_place(files, found.code, &files[found.file].0, found.offset),
        (Err(CheckedCompilationError::Source(why)), None) => {
            assert_eq!(why, "program must define fn main");
            "missing main".into()
        }
        (Err(error), None) => panic!("{error:?}"),
    }
}

/// What the ANVL programs say first about each program: at once, and one file at a time with
/// what the driver gives it of the others. The driver starts the compiler for every question.
/// Here, each start answers many.
fn answers(programs: &[Files]) -> Vec<[String; 2]> {
    let ask = |module, function, inputs: Vec<String>| -> Vec<String> {
        let new: BTreeSet<_> = inputs.iter().cloned().collect();
        let new: Vec<_> = new.into_iter().collect();
        let said = in_groups(&Native::new(&many(module, function)), &new, 8_000);
        let answer = |input| said[new.binary_search(input).unwrap()].clone();
        inputs.iter().map(answer).collect()
    };
    let whole = programs.iter().map(|files| {
        let files = files.iter();
        let files = files.map(|(name, source)| format!("file {name}\n{source}\u{1}"));
        files.collect::<String>()
    });
    let together = ask("program", "check_program", whole.collect());
    let sources = programs.iter().flatten().map(|(_, source)| source.clone());
    let mut outlines = ask("outline", "outline_of", sources.collect()).into_iter();
    // A file that does not parse is found before any is checked.
    let inputs = programs.iter().map(|files| {
        let outlines: Vec<_> = outlines.by_ref().take(files.len()).collect();
        let mut said = files.iter().zip(&outlines);
        match said.find(|(_, outline)| outline.starts_with("error ")) {
            Some(((path, _), error)) => Err(error.replacen(' ', &format!(" {path} "), 1)),
            None => Ok(driver::with_interfaces(&borrowed(files), &outlines)),
        }
    });
    let inputs: Vec<_> = inputs.collect();
    let checks = inputs.iter().flatten().flatten().cloned();
    let mut checks = ask("program", "check_program", checks.collect()).into_iter();
    let files = inputs
        .iter()
        .map(|inputs| inputs.as_ref().map_or(0, Vec::len));
    let results = files.map(|count| checks.by_ref().take(count).collect());
    let joined = ask("join", "answer", results.collect());
    let apart = std::iter::zip(inputs, joined);
    let apart = apart.map(|(inputs, joined)| inputs.err().unwrap_or(joined));
    let first = |answer: &str| answer.lines().next().unwrap().to_string();
    let answers = std::iter::zip(&together, apart);
    answers
        .map(|(together, apart)| [first(together), first(&apart)])
        .collect()
}

/// The code, the file and the text of a mistake, as in `T3001 main 7_u32`.
fn described(files: &Files, line: &str) -> String {
    let words: Vec<_> = line.split(' ').collect();
    let [code, module, start, end, ..] = words.as_slice() else {
        return line.into();
    };
    let source = files.iter().find(|(name, _)| name == module).unwrap();
    let place = (start.parse().unwrap(), end.parse().unwrap());
    format!("{code} {module} {}", shown(&source.1, place))
}

/// A mistake as `rust` says it.
fn placed(files: &Files, line: &str) -> String {
    let words: Vec<_> = line.split(' ').collect();
    match words.as_slice() {
        ["error", module, ..] => format!("error {module}"),
        [code, module, start, ..] => shown_place(files, code, module, start.parse().unwrap()),
        _ => line.into(),
    }
}

/// A place starts where the text before it ends. A user is shown where its own text starts.
fn shown_place(files: &Files, code: &str, module: &str, start: usize) -> String {
    let source = files.iter().find(|(name, _)| name == module).unwrap();
    let start = driver::skip_blanks(&source.1, start);
    format!("{code} {module} {start}")
}

/// Mistakes that take two files to see, or whose order takes all files. The answers were
/// worked out by hand.
const WRONG: &[(&str, &str)] = &[
    // Names.
    (
        "module main; use b::{f, other}; fn main() -> u8 !{} { f() }
        module b; pub fn f() -> u8 !{} { 1 }",
        "N2001 main other",
    ),
    (
        "module main; use b::{helper}; fn main() -> u8 !{} { helper() }
        module b; fn helper() -> u8 !{} { 1 }",
        "N2005 main helper",
    ),
    (
        "module main; use b::{f, size}; fn main() -> u8 !{} { f() + size() }
        module b; use c::{size}; pub fn f() -> u8 !{} { size() }
        module c; pub fn size() -> u8 !{} { 1 }",
        "N2001 main size",
    ),
    (
        "module main; use b::{ALL, HALF}; fn main() -> u8 !{} { ALL }
        module b; const HALF: u8 = 2; pub const ALL: u8 = HALF * 2;",
        "N2005 main HALF",
    ),
    (
        "module main; use b::{f}; use c::{f}; fn main() -> u8 !{} { f() }
        module b; pub fn f() -> u8 !{} { 1 }
        module c; pub fn f() -> u8 !{} { 2 }",
        "N2003 main f",
    ),
    (
        "module main; use b::{gone}; fn main() -> u8 !{} { gone() }
        module b; pub use c::{gone};
        module c; pub fn f() -> u8 !{} { 1 }",
        "N2001 b gone",
    ),
    (
        "module main; fn main() -> u8 !{} { true }
        module b; use c::{gone}; pub fn f() -> u8 !{} { 1 }
        module c; fn g() -> u8 !{} { true }",
        "N2001 b gone",
    ),
    // Written types.
    (
        "module main; use b::{f}; fn main() -> u8 !{} { f(true) }
        module b; pub fn f(n: Nobody) -> u8 !{} { 1 }",
        "N2001 b Nobody",
    ),
    (
        "module main; use b::{Pair}; fn main(p: Pair<u8>) -> u8 !{} { 1 }
        module b; pub struct Pair<A, B> { a: A, b: B, }",
        "T3001 main Pair",
    ),
    (
        "module main; use b::{Outer}; fn main(o: Outer) -> u8 !{} { true }
        module b; use c::{Inner}; pub struct Outer { inner: Inner, }
        module c; use b::{Outer}; pub struct Inner { outer: Option<Outer>, }",
        "T3006 b Outer",
    ),
    (
        "module main; use b::{Left}; fn main(l: Left<u8>) -> u8 !{} { true }
        module b; use c::{Right}; pub struct Left<T> { next: Option<Box<Right<(T, T)>>>, }
        module c; use b::{Left}; pub struct Right<T> { next: Option<Box<Left<T>>>, }",
        "T3008 c Right",
    ),
    // Generic functions and types.
    (
        "module main; use b::{none}; fn main() -> u8 !{} { let a = none(); 1 }
        module b; pub fn none<T>() -> Option<T> !{} { Option::None }",
        "T3004 main none()",
    ),
    (
        "module main; use b::{pick}; fn main() -> u8 !{} { pick(1_u8, true) }
        module b; pub fn pick<T>(take a: T, take b: T) -> T !{} { take a }",
        "T3001 main true",
    ),
    (
        "module main; use b::{size}; fn main() -> u8 !{} { let g: fn(bool) -> bool !{} = size; 1 }
        module b; pub fn size<T>(value: T) -> u8 !{} { 1 }",
        "T3001 main size",
    ),
    (
        "module main; use b::{up}; fn main() -> u8 !{panic} { up(true, 1) }
        module b; use c::{down}; pub fn up<T>(take x: T, n: u8) -> u8 !{panic} { down(Option::Some(take x), n) }
        module c; use b::{up};
        pub fn down<T>(take x: T, n: u8) -> u8 !{panic} { if n == 0 { 0 } else { up(take x, n - 1) } }",
        "T3008 c up(take x, n - 1)",
    ),
    (
        "module main; use b::{Cell};
        fn main() -> u8 !{} { let one: Cell<text> = Cell { value: \"x\" }; let two = one; 1 }
        module b; pub struct Cell<T> { pub value: T, }",
        "O4002 main one",
    ),
    // Owners.
    (
        "module main; use b::{keep};
        fn main() -> usize !{alloc} { let word = text::concat(\"a\", \"b\"); keep(word) }
        module b; pub fn keep(take word: text) -> usize !{} { text::byte_len(word) }",
        "O4002 main word",
    ),
    (
        "module main; use b::{keep};
        fn main() -> usize !{alloc} { let word = text::concat(\"a\", \"b\"); let n = keep(take word); text::byte_len(word) }
        module b; pub fn keep(take word: text) -> usize !{} { text::byte_len(word) }",
        "O4001 main word",
    ),
    (
        "module main; use b::{keep}; fn main(word: text) -> usize !{} { keep(take word) }
        module b; pub fn keep(take word: text) -> usize !{} { text::byte_len(word) }",
        "O4005 main word",
    ),
    (
        "module main; use b::{set}; fn main() -> u8 !{} { let n = 1_u8; set(inout n); n }
        module b; pub fn set(inout n: u8) !{} { n = 2; }",
        "O4007 main inout n",
    ),
    (
        "module main; use b::{add}; fn main() -> u8 !{panic} { var n = 1_u8; add(inout n, n); n }
        module b; pub fn add(inout n: u8, more: u8) !{panic} { n = n + more; }",
        "O4004 main n",
    ),
    // Effects.
    (
        "module main; use b::{half}; fn main() -> u8 !{} { half(2) }
        module b; pub fn half(n: u8) -> u8 !{panic} { 10 / n }",
        "E5001 main half(2)",
    ),
    (
        "module main; use b::{half}; fn mine(n: u8) -> u8 { half(n) } fn main() -> u8 !{} { mine(2) }
        module b; pub fn half(n: u8) -> u8 !{panic} { 10 / n }",
        "E5001 main mine(2)",
    ),
    (
        "module main; use b::{f}; fn main() -> u8 !{} { f(2) }
        module b; use c::{half}; pub fn f(n: u8) -> u8 !{} { half(n) }
        module c; pub fn half(n: u8) -> u8 !{panic} { 10 / n }",
        "E5001 b half(n)",
    ),
    (
        "module main; use b::{apply}; use c::{half}; fn main() -> u8 !{} { apply(half, 2) }
        module b; pub fn apply(step: fn(u8) -> u8 !{}, n: u8) -> u8 !{} { step(n) }
        module c; pub fn half(n: u8) -> u8 !{panic} { 10 / n }",
        "E5001 main half",
    ),
    // Constants.
    (
        "module main; use b::{ROW}; fn main() -> u8 !{} { let a: [u8; 2] = ROW; a[0] }
        module b; pub const ROW: [u8; 3] = [1, 2, 3];",
        "T3001 main ROW",
    ),
    (
        "module main; use b::{MOST}; const NEXT: u8 = MOST + 1; fn main() -> u8 !{} { NEXT }
        module b; pub const MOST: u8 = 255;",
        "K6103 main MOST + 1",
    ),
    (
        "module main; use b::{A}; fn main() -> u8 !{} { A }
        module b; use c::{B}; pub const A: u8 = B;
        module c; use b::{A}; pub const B: u8 = A;",
        "K6102 b A",
    ),
    (
        "module main; use b::{LAST}; fn main(a: [u8; 2]) -> u8 !{} { a[LAST] }
        module b; use c::{SIZE}; pub const LAST: usize = SIZE - 1;
        module c; pub const SIZE: usize = 3;",
        "E5001 main [LAST]",
    ),
    // Fields and cases.
    (
        "module main; use b::{level}; fn main() -> u8 !{} { level(1).value }
        module b; pub struct Level { value: u8, } pub fn level(n: u8) -> Level !{} { Level { value: n } }",
        "N2005 main .value",
    ),
    (
        "module main; use b::{Level}; fn main() -> u8 !{} { let l = Level { value: 9 }; 1 }
        module b; pub struct Level { value: u8, }",
        "N2005 main Level { value: 9 }",
    ),
    (
        "module main; use b::{Light}; fn main(l: Light) -> u8 !{} { match l { Light::Red => 1, } }
        module b; pub enum Light { Red, Green, }",
        "T3020 main match l { Light::Red => 1, }",
    ),
    (
        "module main; use b::{Light}; fn main() -> u8 !{} { let l = Light::Blue; 1 }
        module b; pub enum Light { Red, Green, }",
        "N2001 main Light::Blue",
    ),
    // Which of two mistakes comes first. Files go by their names.
    (
        "module main; use b::{f}; fn main() -> u8 !{} { f(true) }
        module b; pub fn f(n: u8) -> u8 !{} { \"b\" }",
        "T3001 b \"b\"",
    ),
    (
        "module main; use z::{f}; fn main() -> u8 !{} { f(true) }
        module z; pub fn f(n: u8) -> u8 !{} { \"z\" }",
        "T3001 main true",
    ),
    (
        "module main; fn main() -> u8 !{} { 1 }
        module a; fn f() -> u8 !{} { \"a\" }
        module a1; fn f() -> u8 !{} { \"a1\" }",
        "T3001 a1 \"a1\"",
    ),
    (
        "module main; fn main() -> u8 !{} { true }
        module z; type Both = (Nobody, u8);",
        "N2001 z Nobody",
    ),
    (
        "module main; fn main() -> u8 !{} { true }
        module z; struct Self1 { next: Self1, }",
        "T3006 z Self1",
    ),
    // Without a main function, everything else still counts.
    (
        "module main; use b::{f}; fn other() -> u8 !{} { f() }
        module b; pub fn f() -> u8 !{} { true }",
        "T3001 b true",
    ),
];

/// Each program must get the same answer from the ANVL programs, at once and file by file, and
/// from Rust. CLI0001 is what the command says about a module that nobody gave it, and about
/// what a later step cannot build yet.
fn compare(programs: &[Files], answers: &[[String; 2]]) -> Vec<String> {
    let compared: Vec<_> = std::iter::zip(programs, answers).collect();
    let compared = each(&compared, |(files, [together, apart])| {
        let (mine, theirs) = (placed(files, together), rust(files));
        let command = theirs.starts_with("CLI0001 ")
            && (mine == "checked" || mine.replace("N2001", "CLI0001") == theirs);
        ((mine != theirs && !command) || together != apart)
            .then(|| format!("together {together:?}, apart {apart:?}, Rust {theirs:?}: {files:?}"))
    });
    compared.into_iter().flatten().collect()
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn mistakes_between_files_are_found() {
    let programs: Vec<_> = WRONG.iter().map(|(program, _)| files(program)).collect();
    let answers = answers(&programs);
    let mut wrong = compare(&programs, &answers);
    for ((files, [together, _]), (_, expected)) in programs.iter().zip(&answers).zip(WRONG) {
        let mine = described(files, together);
        if mine != *expected {
            wrong.push(format!("expected {expected:?}, found {mine:?}: {files:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// If a part of something is wrong, nothing is said about the whole. That would come first,
/// because the whole starts earlier. The answers were worked out by hand.
const INSIDE: &[(&str, &str)] = &[
    ("fn main() -> u8 { for i in 0..a { } }", "N2001 main a"),
    ("fn main() -> u8 { for i in 0_u8..a { } }", "N2001 main a"),
    (
        "fn main() -> u8 { for i in 0..true { } }",
        "T3001 main true",
    ),
    ("fn main() -> u8 { for i in 0..3_u8 { a } }", "N2001 main a"),
    ("fn main() -> u8 { while a { } }", "N2001 main a"),
    ("fn main() -> u8 { while true { 1 } }", "T3002 main 1"),
    (
        "fn main() -> u8 { loop { if a { break; }; } }",
        "N2001 main a",
    ),
    (
        "fn main() -> u8 { loop { match a { _ => { break; }, }; } }",
        "N2001 main a",
    ),
    (
        "fn main() -> u8 { assert(loop { break 1; }) }",
        "T3002 main 1",
    ),
    ("fn main() -> u8 { assert(a) }", "N2001 main a"),
    ("fn main() -> u8 { assert(1) }", "T3002 main 1"),
    ("fn main() -> u8 { panic(a) }", "N2001 main a"),
    ("fn main() -> u8 { ([1, a]).b }", "N2001 main a"),
    ("fn main() -> u8 { [1_u8, true].b }", "T3001 main true"),
    ("fn main() -> u8 { 5[true] }", "T3001 main true"),
    ("fn main() -> u8 { ({ a; b } << true) }", "N2001 main a"),
    // A wrong pattern says nothing about the type of its arm.
    (
        "fn main() -> u8 { -(match 1_u8 { true => 5_u8, _ => 0, }) }",
        "T3003 main -(match 1_u8 { true => 5_u8, _ => 0, })",
    ),
    // The whole is wrong on its own here. A loop with a condition gives no value, whatever its
    // `break` says.
    (
        "fn main() -> u8 { while true { break 1; } }",
        "T3001 main while true { break 1; }",
    ),
    (
        "fn main() -> u8 { loop { a; break; } }",
        "T3001 main loop { a; break; }",
    ),
    // Each round would lose an error.
    (
        "fn f() -> Result<u8, u8> { Result::Ok(1) } fn main() { loop { f() } }",
        "T3012 main f()",
    ),
];

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn a_whole_with_a_wrong_part_is_not_wrong_itself() {
    let program = |(source, _): &(&str, &str)| vec![("main".to_string(), source.to_string())];
    let programs: Vec<_> = INSIDE.iter().map(program).collect();
    let answers = answers(&programs);
    let mut wrong = compare(&programs, &answers);
    for ((files, [together, _]), (_, expected)) in programs.iter().zip(&answers).zip(INSIDE) {
        let mine = described(files, together);
        if mine != *expected {
            wrong.push(format!("expected {expected:?}, found {mine:?}: {files:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The parser counts how deep a tree is as the Rust compiler does. Both take the same programs,
/// and give the same reason for the first one of each kind that is too deep.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn code_can_nest_as_deeply_as_in_the_rust_compiler() {
    let main = |source: String| vec![("main".to_string(), source)];
    let function = |value: String| main(format!("fn f(a: bool) {{ {value} }}\nfn main() {{ }}"));
    type Kind<'a> = &'a (dyn Fn(usize) -> Files + Sync);
    let around = |open: &'static str, close: &'static str| {
        move |n: usize| {
            main(format!(
                "fn f(a: bool) {{ {}a{} }}\nfn main() {{ }}",
                open.repeat(n),
                close.repeat(n)
            ))
        }
    };
    let kinds: [Kind; 14] = [
        &around("(", ")"),
        &around("[", "]"),
        &around("{ ", " }"),
        &around("g(", ")"),
        &around("!(", ")"),
        &around("a && (", ")"),
        &around("a[", "]"),
        &around("if a { ", " } else { a }"),
        &around("while a { ", "; }"),
        &around("match a { true => ", ", _ => a, }"),
        &around("{ let b = P { c: ", " }; }"),
        &|n| function(format!("{}{{ a }}", "if a { a } else ".repeat(n))),
        &|n| {
            let ty = format!("{}u8{}", "Option<".repeat(n), ">".repeat(n));
            main(format!("type T = {ty};\nfn main() {{ }}"))
        },
        &|n| {
            function(format!(
                "match a {{ {}_{} => a, }};",
                "(".repeat(n),
                ", _)".repeat(n)
            ))
        },
    ];
    let compiler = Compiler::new();
    let deep = |answer: &str| answer.starts_with("CLI0001 ");
    let found = each(&kinds, |kind| {
        // The first one that is too deep, and the first one that the parser gives up on the way.
        let first = |is: &dyn Fn(&str) -> bool| (1..300).find(|n| is(&rust(&kind(*n))));
        let first_deep = first(&deep).expect("a depth that is too much");
        let stops = first(&|answer| answer.starts_with("error ")).expect("an end");
        assert!(first_deep < stops, "{:?}", kind(1));
        let checked = [first_deep - 1, first_deep, stops - 1, stops, stops + 20];
        checked.map(|n| {
            let files = kind(n);
            let mine = compiler.check(&borrowed(&files)).lines;
            let mine = placed(&files, mine.lines().next().unwrap());
            (mine != rust(&files)).then(|| format!("{n} levels of {:?}: {mine}", kind(1)))
        })
    });
    let wrong: Vec<_> = found.into_iter().flatten().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The example that nests most.
    let kernel =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/log-analysis/kernel.anvl");
    let kernel = main(fs::read_to_string(kernel).unwrap());
    assert_eq!(compiler.check(&borrowed(&kernel)).lines, "checked\n");
    assert_eq!(rust(&kernel), "checked");
}

/// The examples with several files, with the modules that `expected.json` gives them.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn every_example_with_modules_gets_the_same_answer() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/basics");
    let mut programs = Vec::new();
    for folder in ["modules", "self_host_checks", "visibility"] {
        let folder = root.join(folder);
        let read = |file: &str| fs::read_to_string(folder.join(file)).unwrap();
        let cases: serde_json::Value = serde_json::from_str(&read("expected.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let main = read(case["file"].as_str().unwrap());
            let mut files = vec![("main".to_string(), main)];
            for (path, file) in case["modules"].as_object().into_iter().flatten() {
                files.push((path.clone(), read(file.as_str().unwrap())));
            }
            programs.push(files);
        }
    }
    assert!(programs.len() > 40, "{}", programs.len());
    let wrong = compare(&programs, &answers(&programs));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Generic types, owners, effects and constants that go through four files.
const SHOP: &str = "module main;
use bag::{Bag, add, first, new_bag, size_of};
use sizes::{LIMIT, Table, fill, level, mark};
use words::{Word as Name, join, length, shout};
enum Step { Start, Next(Name), Stop { code: u32, }, }
fn run(step: Step, bag: Bag<Name>) -> u32 !{panic} {
    match step {
        Step::Start => LIMIT,
        Step::Next(name) => u32(length(name) % 100) + size_of(bag),
        Step::Stop { code } => code,
    }
}
fn main() -> u32 !{alloc, panic} {
    let name = join(\"a\", \"b\");
    let bag = add(new_bag(), shout(take name));
    let table: Table = fill(2);
    var high = level(3);
    mark(inout high, table[1]);
    match first(bag) {
        Option::Some(n) => run(Step::Start, bag) + n,
        Option::None => run(Step::Next(\"x\"), bag),
    }
}
module bag;
pub enum List<T> { End, More(T, Box<List<T>>), }
pub struct Bag<T> { items: List<T>, pub size: u32, }
pub fn new_bag<T>() -> Bag<T> !{} { Bag { items: List::End, size: 0 } }
pub fn add<T>(take bag: Bag<T>, take item: T) -> Bag<T> !{alloc, panic} {
    match take bag {
        Bag { items, size } => Bag { items: List::More(take item, box(take items)), size: size + 1 },
    }
}
pub fn size_of<T>(bag: Bag<T>) -> u32 !{panic} { count(bag.items) }
fn count<T>(list: List<T>) -> u32 !{panic} {
    match list { List::End => 0, List::More(_, rest) => 1 + count(unbox(rest)), }
}
pub fn first<T>(bag: Bag<T>) -> Option<u32> !{} {
    if bag.size == 0 { Option::None } else { Option::Some(bag.size) }
}
module sizes;
use words::{MOST};
pub type Table = [u8; 3];
pub const LIMIT: u32 = MOST * 2;
const FIRST: Table = [1, 2, 3];
pub struct Level { value: u32, pub open: bool, }
pub fn level(n: u32) -> Level !{} { Level { value: n, open: n > LIMIT } }
pub fn fill(n: u8) -> Table !{panic} {
    var table = FIRST;
    for i in 0..3_usize { table[i] = table[i] + n; };
    table
}
pub fn mark(inout one: Level, by: u8) !{panic} {
    one.value = one.value + u32(by);
    if one.value > LIMIT { one.open = false; };
}
module words;
pub type Word = text;
pub const MOST: u32 = 40 + 2;
pub fn join(a: text, b: text) -> Word !{alloc} { text::concat(a, b) }
pub fn shout(take word: Word) -> Word !{alloc} { let loud = text::concat(word, \"!\"); take loud }
pub fn length(word: Word) -> usize !{} { text::byte_len(word) }
";

/// Change something everywhere in each of the four files: a value, a type, a number, a list
/// of effects or a word such as `take`. Most of these programs are wrong then.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn a_change_in_any_file_gets_the_same_answer() {
    let shop = files(SHOP);
    let mut programs = vec![shop.clone()];
    for (at, (_, source)) in shop.iter().enumerate() {
        let mut put = |start: usize, end: usize, other: &str| {
            let mut changed = shop.clone();
            changed[at].1 = format!("{} {other}{}", &source[..start], &source[end..]);
            programs.push(changed);
        };
        let mut order = shop.clone();
        order.swap(0, at);
        let Some(Checked::Accepted((types, _))) = types(&borrowed(&order)) else {
            panic!("the program itself is right");
        };
        for (start, end) in types.into_keys() {
            put(start, end, "true");
            put(start, end, "nobody");
        }
        for word in ["take ", "inout ", "pub "] {
            for (start, _) in source.match_indices(word) {
                put(start, start + word.len(), "");
            }
        }
        for (start, _) in source.match_indices("!{") {
            let end = start + source[start..].find('}').unwrap() + 1;
            for clause in ["!{}", "!{panic}", "!{alloc}"] {
                put(start, end, clause);
            }
        }
        for (ty, other) in [
            ("u32", "u8"),
            ("text", "u32"),
            ("Bag<", "Option<"),
            ("Word", "u8"),
        ] {
            for (start, _) in source.match_indices(ty) {
                put(start, start + ty.len(), other);
            }
        }
    }
    assert!(programs.len() > 300, "{}", programs.len());
    let wrong = compare(&programs, &answers(&programs));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A file can declare and import as many names as an input has room for.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn a_file_can_have_all_names_that_fit() {
    let functions = (0..1800).map(|i| format!("pub fn go{i}() -> u8 !{{}} {{ 1 }}\n"));
    let names = |count: usize| {
        let names: Vec<_> = (0..count).map(|i| format!("go{i}")).collect();
        names.join(", ")
    };
    let program = |last: &str| {
        let main = format!(
            "module main; use many::{{{}, {last}}};\nfn main() -> u8 !{{}} {{ go1299() }}\n",
            names(1300)
        );
        let many = format!("module many;\n{}", functions.clone().collect::<String>());
        vec![("main".to_string(), main), ("many".to_string(), many)]
    };
    let compiler = Compiler::new();
    for last in ["go1799", "go1800"] {
        let files = program(last);
        let answer = compiler.check(&borrowed(&files)).lines;
        let first = answer.lines().next().unwrap();
        assert_eq!(placed(&files, first), rust(&files), "{last}");
        assert_eq!(first == "checked", last == "go1799", "{answer}");
    }
}

/// All constants of a program share one limit. No file goes over it alone.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn the_constants_of_all_files_count_together() {
    let program = |size: usize| {
        files(&format!(
            "module main; fn main() -> u8 !{{}} {{ 1 }}
            module b; pub const A: [u8; {size}] = [0; {size}];
            module c; pub const A: [u8; 131072] = [0; 131072];"
        ))
    };
    let compiler = Compiler::new();
    let check = |files: &Files| compiler.check(&borrowed(files)).lines;
    let (right, wrong) = (program(131_072 - 100), program(131_072 + 100));
    assert_eq!(check(&right), "checked\n");
    assert_eq!(rust(&right), "checked");
    // Which constant is the one too many is only known with all files at once.
    assert_eq!(check(&wrong), "K6104\n");
    assert!(rust(&wrong).starts_with("K6104 "));
}

/// A file gets just what it needs of the others: the names that it imports, those that these
/// use, and so on through all files. It is the same if two files write a name in two ways.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn a_file_gets_what_it_needs_of_the_others() {
    let shelf = "// The first comment.
module shelf;
use sizes::{Unit, scale as grow};
pub use words::cafe\u{301};
use words::Word;

/// A size.
pub struct Size { pub wide: Unit, high: Hidden, } // in pixels
struct Hidden { value: Alias<u8>, }
type Alias<T> = Option<(T, u32)>;
enum Kind { Small, Large(u8), }
pub const MOST: u32 = LEAST + 5;
const LEAST: u32 = 1;
pub fn area<T>(take size: Size, inout count: T) -> u32 !{alloc, panic}
    requires MOST > LEAST;
{ grow(size.wide, helper()) }
pub fn named(word: Word) -> u32 !{} { 1 }
fn helper() -> u32 !{} { 1 }
";
    let sizes = "use words::Word;
pub type Unit = u32;
pub fn scale(by: Unit, other: u32) -> u32 !{} { by }
pub fn look(word: Word) -> Unit !{} { 1 }
";
    let words = "pub type Word = text;\npub const caf\u{e9}: u32 = 3;\n";
    let compiler = Compiler::new();
    let gets = |uses: &str| {
        let main = format!("{uses}\nfn main() -> u32 !{{}} {{ 1 }}\n");
        let files = [("shelf", shelf), ("sizes", sizes), ("words", words)];
        let files: Vec<_> = std::iter::once(("main", main.as_str()))
            .chain(files)
            .collect();
        let input = compiler.inputs(&files).remove(0);
        let own = format!("part main\n{main}\u{1}\n");
        input.strip_prefix(&own).unwrap().replace("\u{1}\n", "--\n")
    };
    assert_eq!(gets(""), "");
    assert_eq!(gets("use nowhere::nothing;"), "");
    assert_eq!(
        gets("use shelf::nothing;"),
        "interface shelf\nmodule shelf;\n--\n"
    );
    // What a function does is not here, and neither is what only that needs. Its own `T` is no
    // name for others.
    assert_eq!(
        gets("use shelf::{area, helper};"),
        "interface shelf
module shelf;
use sizes::Unit;
pub struct Size { pub wide: Unit, high: Hidden, }
struct Hidden { value: Alias<u8>, }
type Alias<T> = Option<(T, u32)>;
pub fn area<T>(take size: Size, inout count: T) -> u32 !{alloc, panic} { }
fn helper() -> u32 !{} { }
--
interface sizes
pub type Unit = u32;
--
"
    );
    assert_eq!(
        gets("use shelf::{MOST, named}; use sizes::scale;"),
        "interface shelf
module shelf;
use words::Word;
pub const MOST: u32 = LEAST + 5;
const LEAST: u32 = 1;
pub fn named(word: Word) -> u32 !{} { }
--
interface sizes
pub type Unit = u32;
pub fn scale(by: Unit, other: u32) -> u32 !{} { }
--
interface words
pub type Word = text;
--
"
    );
    // The name that shelf passes on, and one that it keeps to itself.
    assert_eq!(
        gets("use shelf::{caf\u{e9}, grow};"),
        "interface shelf
module shelf;
use sizes::scale as grow;
pub use words::caf\u{e9};
--
interface sizes
pub type Unit = u32;
pub fn scale(by: Unit, other: u32) -> u32 !{} { }
--
interface words
pub const caf\u{e9}: u32 = 3;
--
"
    );
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn a_qualified_result_needs_its_alias_even_without_a_module_line() {
    let compiler = Compiler::new();
    let main = "use a::value; fn main() -> u32 !{} { value() }";
    for prefix in ["", "module a; "] {
        for (ty, body, other, again, expected) in [
            ("u32", "7", "u8", "a main", "checked"),
            ("u32", "7", "u16", "a", "checked"),
            ("bool", "true", "u16", "a main", "T3001 main value()"),
        ] {
            let source = format!(
                "{prefix}pub type T = {ty}; pub type Other = {other}; \
                 pub fn value() -> a::T !{{}} {{ {body} }}"
            );
            let files = vec![("main".into(), main.into()), ("a".into(), source)];
            let answer = compiler.check(&borrowed(&files));
            let inputs = compiler.inputs(&borrowed(&files));
            let alias = format!("pub type T = {ty};");
            assert!(inputs[0].lines().any(|line| line == alias), "{}", inputs[0]);
            assert!(!inputs[0].contains("pub type Other"));
            let line = answer.lines.lines().next().unwrap();
            assert_eq!(described(&files, line), expected);
            assert_eq!(placed(&files, line), rust(&files));
            let checked: Vec<_> = answer.checked.into_iter().collect();
            assert_eq!(checked.join(" "), again);
        }
    }
}

/// An answer is used again until something that it depends on changes.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn only_what_changed_is_checked_again() {
    let shop = files(SHOP);
    let compiler = Compiler::new();
    let check = |files: &Files| {
        let answer = compiler.check(&borrowed(files));
        let first = answer.lines.lines().next().unwrap().to_string();
        assert_eq!(placed(files, &first), rust(files));
        let again: Vec<_> = answer.checked.into_iter().collect();
        (again.join(" "), described(files, &first))
    };
    let right = |again: &str| (again.to_string(), "checked".to_string());
    assert_eq!(check(&shop), right("bag main sizes words"));
    assert_eq!(check(&shop), right(""));
    let changes = [
        // What only the file itself can see.
        ("sizes", "n > LIMIT", "n >= LIMIT", "sizes", "checked"),
        ("sizes", "[1, 2, 3]", "[3, 2, 1]", "sizes", "checked"),
        (
            "sizes",
            "table[i] + n",
            "table[i] + true",
            "sizes",
            "T3001 sizes true",
        ),
        (
            "words",
            "pub type",
            "// Letters.\npub type",
            "words",
            "checked",
        ),
        // A constant, and what is computed from it in another file.
        ("words", "40 + 2", "40 + 3", "main sizes words", "checked"),
        (
            "words",
            "40 + 2",
            "3000000000",
            "main sizes words",
            "K6103 sizes MOST * 2",
        ),
        // The effects, the owner and the type in the first line of a function.
        (
            "sizes",
            "-> Level !{}",
            "-> Level !{alloc}",
            "main sizes",
            "checked",
        ),
        (
            "words",
            "a: text, b: text) -> Word !{alloc}",
            "a: text, b: text) -> Word !{alloc, panic}",
            "main words",
            "checked",
        ),
        (
            "bag",
            "(bag: Bag<T>) -> u32",
            "(take bag: Bag<T>) -> u32",
            "bag main",
            "O4005 main bag",
        ),
        (
            "words",
            "(word: Word) -> usize",
            "(word: Word, more: u8) -> usize",
            "main words",
            "T3001 main length(name)",
        ),
        // A field and a case, which another file builds or takes apart.
        (
            "sizes",
            "pub open: bool",
            "pub open: u8",
            "main sizes",
            "T3001 sizes n > LIMIT",
        ),
        (
            "main",
            "Stop { code: u32, }",
            "Stop { code: u32, }, Wait",
            "main",
            "T3020 main match step {",
        ),
        // A type that the main file does not name. It needs it for one that it names.
        (
            "bag",
            "Box<List<T>>), }",
            "Box<List<T>>), Gone, }",
            "bag main",
            "T3020 bag match list { List::End => 0, List::More(_, rest) => 1 + count(unbox(rest)), }",
        ),
        // A function that nothing else in this program names.
        (
            "bag",
            "fn count<T>",
            "pub fn count2<T>(n: T) -> u8 !{} { 1 } fn count<T>",
            "bag",
            "checked",
        ),
    ];
    let mut wrong = Vec::new();
    for (file, old, new, again, expected) in changes {
        let mut changed = shop.clone();
        let source = &mut changed.iter_mut().find(|(path, _)| path == file).unwrap().1;
        assert_eq!(source.matches(old).count(), 1, "{old}");
        *source = source.replace(old, new);
        let found = check(&changed);
        if found != (again.to_string(), expected.to_string()) {
            wrong.push(format!(
                "{new}: expected {again:?} and {expected:?}, found {found:?}"
            ));
        }
        // The program from before still has all of its answers.
        assert_eq!(check(&shop), right(""));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The compiler, as far as it is written in ANVL, checks itself.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn the_compiler_checks_itself() {
    let compiler = Compiler::new();
    let main = vec![("main".to_string(), driver::part("compiler"))];
    let files = compiler.with_imports(main, |path| Some(driver::part(path)));
    assert!(files.len() > 25, "{}", files.len());
    let check = |files: &Files| {
        let answer = compiler.check(&borrowed(files));
        (
            answer.checked.len(),
            answer.lines.lines().next().unwrap().to_string(),
        )
    };
    assert_eq!(check(&files), (files.len(), "checked".into()));
    let change = |old: &str, new: &str| {
        let lexer = files.iter().position(|(path, _)| path == "lexer").unwrap();
        let mut changed = files.clone();
        assert!(changed[lexer].1.contains(old), "{old}");
        changed[lexer].1 = changed[lexer].1.replacen(old, new, 1);
        check(&changed)
    };
    // Something inside one function, and then the first line of one that most files use.
    assert_eq!(
        change("None => '\\0'", "None => '\\u{0}'"),
        (1, "checked".into())
    );
}
