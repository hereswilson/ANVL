//! The type of each expression and the owner of each value: types.anvl against hand-worked
//! answers, against the acceptance pairs, and against the Rust checker on the examples and
//! on its own files.
#[path = "open_types.rs"]
mod open_types;
use super::bootstrap_names::checker::{self, Checked};
use super::bootstrap_program::driver::{Compiler, Native};
use super::{
    BUILDER, LEXER, NAMES, NFC, PARSER, PLACES, RECOVER, TARGET, budget, measure, run,
    whole_source_limits,
};
use anvl_elaborate::{Compilation, ModuleSource, compile_modules_for_process_exit_with_workers};
use std::{collections::BTreeMap, fs, num::NonZeroUsize, path::Path};

macro_rules! modules {
    ($($name:literal),*) => {
        [$(ModuleSource {
            path: $name,
            bytes: include_bytes!(concat!("../../../../examples/bootstrap/", $name, ".anvl")),
        }),*]
    };
}

const TYPES: &[u8] = include_bytes!("../../../../examples/bootstrap/types.anvl");
const INTERFACE: &[u8] = include_bytes!("../../../../examples/bootstrap/interface.anvl");
const MAP: &[u8] = include_bytes!("../../../../library/map.anvl");
const VEC: &[u8] = include_bytes!("../../../../library/vec.anvl");
const PARTS: [ModuleSource; 18] = modules!(
    "tables",
    "written",
    "check",
    "members",
    "patterns",
    "contents",
    "coverage",
    "growth",
    "circles",
    "lines",
    "files",
    "ownership",
    "owners",
    "effects",
    "numbers",
    "fractions",
    "decimal",
    "constants"
);

fn modules() -> Vec<ModuleSource<'static>> {
    let names = ModuleSource {
        path: "names",
        bytes: NAMES,
    };
    let map = ModuleSource {
        path: "map",
        bytes: MAP,
    };
    let front = [names, PARSER, LEXER, NFC, BUILDER, map];
    front.into_iter().chain(PARTS).collect()
}

fn compiled() -> Compilation<()> {
    compile(TYPES, &modules())
}

pub(super) fn compile(main: &[u8], modules: &[ModuleSource]) -> Compilation<()> {
    compile_modules_for_process_exit_with_workers(
        main,
        modules,
        TARGET,
        &mut budget(),
        &mut None,
        NonZeroUsize::MIN,
    )
    .unwrap()
}

/// Do this for each item, with a few threads that have as much stack as the program `anvl`. The
/// results keep the order.
pub(super) fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    std::thread::scope(|scope| {
        let parts = items.chunks(items.len().div_ceil(8));
        let runs = parts.map(|part| {
            let run = || part.iter().map(&work).collect::<Vec<_>>();
            let thread = std::thread::Builder::new().stack_size(8 << 20);
            thread.spawn_scoped(scope, run).unwrap()
        });
        let runs: Vec<_> = runs.collect();
        let results = runs.into_iter().flat_map(|run| run.join().unwrap());
        results.collect()
    })
}

pub(super) type Span = (usize, usize);

/// A line of types.anvl: the code of a mistake if it is one, the bytes, and the rest.
fn read(line: &str) -> (&str, Span, &str) {
    let wrong = line.starts_with(|first: char| first.is_ascii_uppercase());
    let (code, rest) = if wrong {
        line.split_once(' ').unwrap()
    } else {
        ("", line)
    };
    let mut parts = rest.splitn(3, ' ');
    let mut number = || parts.next().unwrap().parse().unwrap();
    let place = (number(), number());
    (code, place, parts.next().unwrap_or(""))
}

/// The first line of the code at these bytes, without the space around it.
pub(super) fn shown(source: &str, (start, end): Span) -> &str {
    source[start..end].trim().lines().next().unwrap_or("")
}

/// Say it with the code instead of its bytes, as in `token.span: Span`.
fn described(source: &str, output: &str) -> Vec<String> {
    let describe = |line| match read(line) {
        ("", place, ty) => format!("{}: {ty}", shown(source, place)),
        (code, place, _) => format!("{code} {}", shown(source, place)),
    };
    output.lines().map(describe).collect()
}

const RECORDS: &str = "struct Span { start: u32, end: u32, }
struct Token { kind: u8, span: Span, }
enum Literal { Byte(u8), Pair(u16, bool), Named { at: Span, }, Nothing, }
fn size(token: Token) -> u32 !{panic} { token.span.end - token.span.start }
fn value(literal: Literal) -> u8 !{} {
    match literal {
        Literal::Byte(n) => n,
        Literal::Pair(_, yes) => if yes { 1 } else { 0 },
        Literal::Named { at } => 7,
        Literal::Nothing => 0,
    }
}
fn main() -> u8 !{} {
    let token = Token { kind: 9, span: Span { start: 11, end: 24 } };
    value(Literal::Pair(300, token.kind == 9))
}
";

const NUMBERS: &str = "fn main(small: u8, wide: i64) -> bool !{panic} {
    let next = 1 + small;
    let plain = 7;
    let half = 2.5;
    let shifted = small << 2;
    let less = -5 < wide;
    let far: f32 = -1.5;
    let same = u64(small) + 0x10 == 3;
    let maybe = i8::checked_from(wide);
    !less && (same || plain % 2 != 1)
}
";

const GENERICS: &str = "struct Pair<A, B> { left: A, right: B, }
type Marks = Pair<u8, [bool; 3]>;
fn swap<A, B>(take left: A, take right: B) -> Pair<B, A> !{} {
    Pair { left: take right, right: take left }
}
fn apply(step: fn(u16) -> u16 !{}, n: u16) -> u16 !{} { step(step(n)) }
fn same(n: u16) -> u16 !{} { n }
fn main(marks: Marks) -> Option<u8> !{} {
    let turned = swap(marks.left, marks.right);
    let first = turned.left[0];
    let none: Option<char> = Option::None;
    let rows = [[1_u16, 2], [3, 4]];
    let two = (apply(same, rows[1][0]), first);
    match two { (_, true) => Option::Some(turned.right), (n, _) => Option::None, }
}
";

const CONTROL: &str = "fn parse(n: u32) -> Result<u32, text> !{panic} {
    if n > 9 { return Result::Err(\"large\"); };
    let half = parse(n / 2)?;
    var total = 0_u32;
    for i in 0..n { total = total + i; };
    let found = loop { if total == half { break total; }; total = total - 1; };
    while total < 5 { continue; };
    let never: u32 = panic(\"no\");
    Result::Ok(found)
}
fn main() -> usize !{alloc, panic} {
    var boxed = box(\"ab\");
    let whole = text::concat(\"a\", unbox(take boxed));
    let c = match text::scalar_at(whole, 0) { Option::Some(c) => c, Option::None => 'x', };
    text::byte_len(whole)
}
";

#[test]
fn type_reader_handles_later_files_and_fits_hosted_llvm() {
    use anvl_native::shared::{Limits, Target, lower_and_verify, native};

    let unit = compiled();
    // Parse both modules, but report types for the first only. The span
    // starts just after the opening brace, before the space preceding 7.
    let broken = "module main; fn main() -> u8 { 7 }\nmodule other; fn x( {";
    let fixed = "module main; fn main() -> u8 { 7 }\nmodule other; fn x() -> u16 { 300 }";
    assert_eq!(run(&unit, broken, 0), "error 56");
    assert_eq!(run(&unit, fixed, 0), "30 32 u8\n");

    // Export the same checked program with the normal frame limit. This
    // exercises the hosted emitter without an SDK, link or child process.
    let lowered = lower_and_verify(
        &unit.program,
        Target::DarwinX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let ir = native::emit_hosted_llvm(&lowered).unwrap();
    assert!(ir.contains("define void @anvl_entry()"));
}

#[test]
fn types_follow_the_rules() {
    let compiled = compiled();
    let check = |source: &str, expected: &str| {
        let found = described(source, &run(&compiled, source, 0));
        let expected: Vec<_> = expected.lines().map(str::trim).collect();
        assert_eq!(found, expected, "{source}");
    };
    // A field has the type that its record declares, and a plain number takes the one that
    // is asked for.
    check(
        RECORDS,
        "token: Token
         token.span.end: u32
         token: Token
         token.span.start: u32
         token.span.end - token.span.start: u32
         literal: Literal
         n: u8
         yes: bool
         1: u8
         0: u8
         if yes { 1 } else { 0 }: u8
         7: u8
         0: u8
         match literal {: u8
         9: u8
         11: u32
         24: u32
         Span { start: 11, end: 24 }: Span
         Token { kind: 9, span: Span { start: 11, end: 24 } }: Token
         300: u16
         token: Token
         token.kind: u8
         9: u8
         token.kind == 9: bool
         Literal::Pair(300, token.kind == 9): Literal
         value(Literal::Pair(300, token.kind == 9)): u8",
    );
    // Without anything to go by, a number is an i32 or an f64, and how far to shift a usize.
    check(
        NUMBERS,
        "1: u8
         small: u8
         1 + small: u8
         7: i32
         2.5: f64
         small: u8
         2: usize
         small << 2: u8
         5: i64
         -5: i64
         wide: i64
         -5 < wide: bool
         1.5: f32
         -1.5: f32
         small: u8
         u64(small): u64
         0x10: u64
         u64(small) + 0x10: u64
         3: u64
         u64(small) + 0x10 == 3: bool
         wide: i64
         i8::checked_from(wide): Option<i8>
         less: bool
         !less: bool
         same: bool
         plain: i32
         2: i32
         plain % 2: i32
         1: i32
         plain % 2 != 1: bool
         same || plain % 2 != 1: bool
         (same || plain % 2 != 1): bool
         !less && (same || plain % 2 != 1): bool",
    );
    // `#0` is the first type parameter of the item.
    check(
        GENERICS,
        "right: #1
         take right: #1
         left: #0
         take left: #0
         Pair { left: take right, right: take left }: Pair<#1, #0>
         step: fn(u16) -> u16 !{}
         step: fn(u16) -> u16 !{}
         n: u16
         step(n): u16
         step(step(n)): u16
         n: u16
         marks: Pair<u8, [bool; 3]>
         marks.left: u8
         marks: Pair<u8, [bool; 3]>
         marks.right: [bool; 3]
         swap(marks.left, marks.right): Pair<[bool; 3], u8>
         turned: Pair<[bool; 3], u8>
         0: usize
         [0]: bool
         turned.left[0]: bool
         Option::None: Option<char>
         1_u16: u16
         2: u16
         [1_u16, 2]: [u16; 2]
         3: u16
         4: u16
         [3, 4]: [u16; 2]
         [[1_u16, 2], [3, 4]]: [[u16; 2]; 2]
         same: fn(u16) -> u16 !{}
         rows: [[u16; 2]; 2]
         1: usize
         [1]: [u16; 2]
         0: usize
         [0]: u16
         rows[1][0]: u16
         apply(same, rows[1][0]): u16
         first: bool
         (apply(same, rows[1][0]), first): (u16, bool)
         two: (u16, bool)
         turned: Pair<[bool; 3], u8>
         turned.right: u8
         Option::Some(turned.right): Option<u8>
         Option::None: Option<u8>
         match two { (_, true) => Option::Some(turned.right), (n, _) => Option::None, }: Option<u8>",
    );
    // A call that never returns fits where a number is asked for.
    check(
        CONTROL,
        "n: u32
         9: u32
         n > 9: bool
         \"large\": text
         Result::Err(\"large\"): Result<u32, text>
         if n > 9 { return Result::Err(\"large\"); }: unit
         n: u32
         2: u32
         n / 2: u32
         parse(n / 2)?: u32
         0_u32: u32
         0: u32
         n: u32
         total: u32
         i: u32
         total + i: u32
         for i in 0..n { total = total + i; }: unit
         total: u32
         half: u32
         total == half: bool
         total: u32
         if total == half { break total; }: unit
         total: u32
         1: u32
         total - 1: u32
         loop { if total == half { break total; }; total = total - 1; }: u32
         total: u32
         5: u32
         total < 5: bool
         while total < 5 { continue; }: unit
         \"no\": text
         panic(\"no\"): u32
         found: u32
         Result::Ok(found): Result<u32, text>
         \"ab\": text
         box(\"ab\"): Box<text>
         \"a\": text
         boxed: Box<text>
         take boxed: Box<text>
         unbox(take boxed): text
         text::concat(\"a\", unbox(take boxed)): text
         whole: text
         0: usize
         text::scalar_at(whole, 0): Option<char>
         c: char
         'x': char
         match text::scalar_at(whole, 0) { Option::Some(c) => c, Option::None => 'x', }: char
         whole: text
         text::byte_len(whole): usize",
    );
    assert_eq!(run(&compiled, "fn main( {", 0), "error 10");
}

/// Each program has one mistake, with its code and the code that is wrong.
const WRONG: &[(&str, &str)] = &[
    (
        "struct Token { kind: u32, } fn main(t: Token) -> u32 !{} { t.span }",
        "T3001 .span",
    ),
    (
        "enum Literal { Byte(u8), Wide(u16), } fn main() -> Literal !{} { Literal::Byte(11_u16) }",
        "T3003 11_u16",
    ),
    (
        "enum Delim { Open, Close, } enum Event { Start, End, }
         fn main(d: Delim) -> bool !{} { match d { Delim::End => true, _ => false, } }",
        "N2001 Delim::End",
    ),
    (
        "enum Delim { Open, Close, } enum Event { Start, End, }
         fn main(d: Delim) -> bool !{} { match d { Event::End => true, _ => false, } }",
        "T3001 Event::End",
    ),
    // A pattern has the shape of its case: a name, parentheses or braces.
    (
        "enum E { A(), B, } fn main() -> u8 !{} { match E::B { E::A => 1, E::B => 2, } }",
        "T3001 E::A",
    ),
    (
        "enum E { A, B, } fn main() -> u8 !{} { match E::B { E::A() => 1, E::B => 2, } }",
        "T3001 E::A()",
    ),
    (
        "enum E { A { n: u8, }, B, } fn main() -> u8 !{} { match E::B { E::A => 1, E::B => 2, } }",
        "T3001 E::A",
    ),
    (
        "enum E { A { }, B, } fn main() -> u8 !{} { match E::B { E::A() => 1, E::B => 2, } }",
        "T3001 E::A()",
    ),
    (
        "fn main() -> u8 !{} { match Option::Some(1_u8) { Option::None() => 1, Option::Some(n) => n, } }",
        "T3001 Option::None()",
    ),
    (
        "enum Delim { Open, Close, } fn main() -> Delim !{} { Delim::Middle }",
        "N2001 Delim::Middle",
    ),
    (
        "struct P { x: u32, y: u32, } fn main() -> P !{} { P { x: 1 } }",
        "T3001 P { x: 1 }",
    ),
    (
        "struct P { x: u32, } fn main() -> P !{} { P { x: 1, x: 2 } }",
        "T3001 x: 2",
    ),
    (
        "struct P { x: u32, } fn main() -> P !{} { P { x: 1, z: 2 } }",
        "T3001 z: 2",
    ),
    (
        "struct P { x: u32, } fn main() -> P !{} { P { x: true } }",
        "T3001 true",
    ),
    (
        "struct P<A> { x: A, } fn main() -> u32 !{} { P { x: 1 } }",
        "T3001 P { x: 1 }",
    ),
    (
        "struct P<A> { x: A, } fn f<T>(take x: T) -> T !{} { P { x: take x } } fn main() -> u32 !{} { f(1) }",
        "T3001 P { x: take x }",
    ),
    ("fn main<T>() -> u32 !{} { let a: u32 = main; 1 }", "T3004 main"),
    ("fn main() -> u32 !{} { 1 << [1_u8; 2] }", "T3040 1 << [1_u8; 2]"),
    ("fn main() -> u8 !{} { 256 }", "T3002 256"),
    ("fn main() -> f32 !{} { 1e39 }", "T3002 1e39"),
    ("fn main(n: u32) -> u64 !{} { n }", "T3003 n"),
    ("fn main() -> u32 !{} { nobody }", "N2001 nobody"),
    ("fn main(a: Nobody) -> u32 !{} { 1 }", "N2001 Nobody"),
    ("fn main(a: _) -> u32 !{} { 1 }", "T3001 _"),
    (
        "fn main() -> u32 !{} { let a = Option::None; 1 }",
        "T3004 Option::None",
    ),
    ("fn main() -> u32 !{} { let a = box; 1 }", "T3004 box"),
    (
        "fn f() -> Result<u8, bool> !{} { Result::Ok(1) } fn main() -> u32 !{} { f(); 1 }",
        "T3012 f()",
    ),
    // Types without an end, also through others.
    (
        "struct List { head: u32, tail: Option<List>, } fn main() -> u32 !{} { 1 }",
        "T3006 List",
    ),
    (
        "struct A { a: [Option<(u8, A)>; 2], } fn main() -> u32 !{} { 1 }",
        "T3006 A",
    ),
    (
        "enum E<X> { More(Box<E<(X, X)>>), End, } fn main() -> u32 !{} { 1 }",
        "T3008 E",
    ),
    (
        "fn a<T>(take x: T) -> u32 !{} { b(take x) } fn b<T>(take x: T) -> u32 !{} { a(Option::Some(take x)) }
         fn main() -> u32 !{} { a(1) }",
        "T3008 a(Option::Some(take x))",
    ),
    ("type A = B; type B = A; fn main() -> u32 !{} { 1 }", "T3001 A\nT3001 B"),
    // Every value needs an arm, and every arm a value.
    (
        "enum Delim { Open, Close, } fn main(d: Delim) -> u32 !{} { match d { Delim::Open => 1, } }",
        "T3020 match d { Delim::Open => 1, }",
    ),
    (
        "fn main(a: bool) -> u32 !{} { match a { true => 1, _ => 2, false => 3, } }",
        "T3021 false",
    ),
    (
        "fn main(a: bool, b: bool) -> u32 !{} { match (a, b) { (true, _) => 1, (_, true) => 2, } }",
        "T3020 match (a, b) { (true, _) => 1, (_, true) => 2, }",
    ),
    (
        "fn main(a: bool) -> u32 !{} { match a { true if a => 1, false => 2, } }",
        "T3020 match a { true if a => 1, false => 2, }",
    ),
    (
        "fn main(a: u32) -> u32 !{} { match a { 16 => 1, 0x10 => 2, _ => 3, } }",
        "T3021 0x10",
    ),
    ("fn main(a: bool) -> bool !{} { a + a }", "T3040 a + a"),
    (
        "struct P { f: fn(u32) -> u32 !{}, } fn main(p: P) -> bool !{} { p == p }",
        "T3040 p == p",
    ),
    (
        "fn f(n: u32) -> u32 !{} { n } fn main() -> u32 !{} { f(1, 2) }",
        "T3001 f(1, 2)",
    ),
    ("fn main(n: u32) -> u32 !{} { n(1) }", "T3001 n(1)"),
    ("fn main(n: u32) -> u32 !{} { n[0] }", "T3001 [0]"),
    ("fn main(n: u32) -> u32 !{} { n? }", "T3001 ?"),
    (
        "fn main() -> [text; 3] !{} { [\"a\"; 3] }",
        "T3001 [\"a\"; 3]",
    ),
    ("fn main(n: u32) -> u32 !{} { if n { 1 } else { 2 } }", "T3001 n"),
    (
        "fn main(a: Option<u32, u32>) -> u32 !{} { 1 }",
        "T3001 Option",
    ),
    ("fn main(a: f64) -> u32 !{} { u32(a) }", "T3001 a"),
    (
        "fn main(a: u32) -> u32 !{} { var b = 1_u8; b = a; a }",
        "T3003 a",
    ),
    ("fn main(n: u32) -> u32 !{} requires n; { n }", "T3030 n"),
    (
        "fn main(n: u32) -> u32 !{} requires result > n; { n }",
        "C6002 requires result > n;",
    ),
    // A type parameter has to stand for something, even if only the function uses it.
    (
        "fn count<T>(n: u32) -> u32 !{} { n } fn main() -> u32 !{} { count(1) }",
        "T3004 count(1)",
    ),
    (
        "fn first<A, B>(take a: A) -> A !{} { take a } fn main() -> u8 !{} { first(1) }",
        "T3004 first(1)",
    ),
    (
        "fn count<T>(n: u32) -> u32 !{} { n }
         fn main() -> u32 !{} { let g: fn(u32) -> u32 !{} = count; 1 }",
        "T3004 count",
    ),
    // As a value, all of a generic function has to fit, not only its type parameters.
    (
        "fn size<T>(value: T) -> u8 !{} { 1 }
         fn main() -> u32 !{} { let g: fn(bool) -> bool !{} = size; 1 }",
        "T3001 size",
    ),
    (
        "fn size<T>(value: T, n: u8) -> u8 !{} { n }
         fn main() -> u32 !{} { let g: fn(bool, u16) -> u8 !{} = size; 1 }",
        "T3001 size",
    ),
    // A binding must fit the entire value and cannot fall through to another arm.
    (
        "fn main() -> u32 !{} { let (a, b) = (1, 2, 3); 3 }",
        "T3001 (a, b)",
    ),
    (
        "fn main() -> u32 !{} { let Option::Some(n) = Option::Some(3_u32); n }",
        "T3020 Option::Some(n)",
    ),
];

/// The same for who owns a value.
const WRONG_OWNERS: &[(&str, &str)] = &[
    // One owner at a time.
    (
        "fn main() -> usize !{} { let a = \"x\"; let b = take a; text::byte_len(a) }",
        "O4001 a",
    ),
    (
        "fn main() -> usize !{} { let a = \"x\"; let b = a; text::byte_len(b) }",
        "O4002 a",
    ),
    (
        "fn f(a: text) -> text !{} { a } fn main() -> usize !{} { text::byte_len(f(\"a\")) }",
        "O4005 a",
    ),
    (
        "struct P { a: text, } fn main() -> usize !{} { let p = P { a: \"x\" }; let b = take p.a; 1 }",
        "O4006 p.a",
    ),
    (
        "fn f(take t: (text, text)) -> usize !{} { match t { (a, b) => text::byte_len(a), } } fn main() -> usize !{} { let a = \"x\"; f((take a, a)) }",
        "O4001 a",
    ),
    (
        "struct P { a: text, n: u32, } fn main() -> u32 !{} { let p = P { a: \"x\", n: 5 }; let q = p.n; let r = take p.n; let s = p.a; q }",
        "O4002 p.a",
    ),
    (
        "struct P { a: text, n: u32, } fn f() -> P !{} { P { a: \"x\", n: 5 } } fn main() -> u32 !{} { let q = f().n; let s = f().a; q }",
        "O4006 f().a",
    ),
    (
        "fn main() -> usize !{} { let a = \"x\"; let b = take a; let c = text::byte_len(a) + text::byte_len(a); text::byte_len(a) + c }",
        "O4001 a",
    ),
    // What can change.
    (
        "fn f(a: u32) !{} { a = 5; } fn main() -> u32 !{} { f(1); 1 }",
        "O4003 a",
    ),
    (
        "fn main() -> u32 !{} { let a = 1_u32; a = 2; a }",
        "O4007 a",
    ),
    (
        "const A: u32 = 5; fn main() -> u32 !{} { A = 6; 1 }",
        "O4007 A",
    ),
    (
        "struct P { a: u32, t: text, } fn main() -> u32 !{} { var p = P { a: 1, t: \"x\" }; let q = take p; p.a = 5; 1 }",
        "O4001 p.a",
    ),
    // What is being read stays as it is.
    (
        "fn f(inout a: u32, inout b: u32) !{} { a = b; } fn main() -> u32 !{} { var a = 1_u32; f(inout a, inout a); a }",
        "O4004 inout a",
    ),
    (
        "struct P { a: u32, b: u32, } fn f(inout a: u32, b: u32) !{} { a = b; } fn main() -> u32 !{} { var p = P { a: 1, b: 2 }; f(inout p.a, p.a); p.a }",
        "O4004 p.a",
    ),
    (
        "const A: usize = 1; const B: usize = A * 2 - 1; fn f(inout a: u32, b: u32) !{} { a = b; } fn main() -> u32 !{panic} { var p = [1_u32, 2]; f(inout p[A], p[B]); f(inout p[A - 1], p[B]); p[0] }",
        "O4004 p[B]",
    ),
    (
        "fn f(inout a: u32, b: u32) !{} { a = b; } fn main(i: usize) -> u32 !{panic} { var p = [1_u32, 2]; f(inout p[i], p[1]); p[0] }",
        "O4004 p[1]",
    ),
    (
        "fn f(a: text, b: u32) -> u32 !{} { b } fn main() -> u32 !{} { var e = \"x\"; f(e, { e = \"y\"; 5 }) }",
        "O4004 e",
    ),
    (
        "fn main() -> bool !{} { let a = \"x\"; a == { let b = take a; take b } }",
        "O4004 a",
    ),
    (
        "fn main() -> usize !{} { var e = Option::Some(\"x\"); match e { Option::Some(t) => { e = Option::None; text::byte_len(t) }, Option::None => 0, } }",
        "O4004 e",
    ),
    (
        "struct T { f: fn(inout T2, u32) -> u32 !{}, n: u32, } struct T2 { n: u32, } fn g(inout t: T2, n: u32) -> u32 !{} { n } fn main() -> u32 !{} { var t = T2 { n: 1 }; let f = g; f(inout t, t.n) }",
        "O4004 t.n",
    ),
    (
        "fn f(a: text, inout b: text) !{} { b = \"z\"; } fn main() -> usize !{} { var e = \"x\"; f({ e }, inout e); 1 }",
        "O4004 inout e",
    ),
    // A variable is empty if it is on any way there.
    (
        "fn main(c: bool) -> usize !{} { let a = \"x\"; if c { let b = take a; }; text::byte_len(a) }",
        "O4001 a",
    ),
    (
        "fn g(take a: text) -> bool !{} { true } fn main(c: bool) -> usize !{} { let a = \"x\"; let d = c && g(take a); text::byte_len(a) }",
        "O4001 a",
    ),
    (
        "fn main() -> usize !{panic} { let a = \"x\"; for i in 0..3_u32 { let b = take a; }; 1 }",
        "O4001 a",
    ),
    (
        "fn main(n: u32) -> usize !{panic} { var a = \"x\"; for i in 0..n { for j in 0..n { let b = take a; if j == 1 { break; }; a = take b; }; }; 1 }",
        "O4001 a",
    ),
    (
        "fn main(n: u32) -> usize !{panic} { var a = \"x\"; for i in 0..n { let b = take a; if i == 1 { continue; }; a = take b; }; 1 }",
        "O4001 a",
    ),
    (
        "fn main(c: bool) -> usize !{} { let a = \"x\"; loop { if c { let b = take a; break; }; }; text::byte_len(a) }",
        "O4001 a",
    ),
    (
        "fn g(take a: text) -> bool !{} { false } fn main() -> usize !{} { let a = \"x\"; while g(take a) { }; 1 }",
        "O4001 a",
    ),
    (
        "enum E { A(text), B, } fn main() -> usize !{} { match E::A(\"x\") { E::A(t) if { let u = take t; true } => 1, _ => 2, } }",
        "O4005 t",
    ),
    (
        "fn main() -> usize !{} { text::byte_len({ let e = \"x\"; e }) }",
        "O4005 e",
    ),
    // Boxes, contracts, and what the caller gets back.
    (
        "fn main() -> usize !{alloc} { let b = box(\"x\"); let c = unbox(b); 1 }",
        "O4002 b",
    ),
    (
        "fn f(b: Box<text>) -> text !{} { unbox(b) } fn main() -> usize !{alloc} { text::byte_len(f(box(\"x\"))) }",
        "O4005 b",
    ),
    (
        "fn f(inout a: u32) !{} { a = 1; } fn main() -> u32 !{alloc} { var b = box(5_u32); f(inout unbox(b)); 1 }",
        "O4007 inout unbox(b)",
    ),
    (
        "fn f(take a: text) -> usize !{panic} ensures a != \"\"; { let b = take a; 1 } fn main() -> usize !{panic} { f(\"a\") }",
        "O4001 a",
    ),
    (
        "fn f(take a: text, c: bool) -> usize !{panic} ensures a != \"\"; { if c { let b = take a; return 2; }; 1 } fn main() -> usize !{panic} { f(\"a\", true) }",
        "O4001 a",
    ),
    (
        "fn f(inout a: text) !{} { let b = take a; } fn main() -> u32 !{} { var a = \"x\"; f(inout a); 1 }",
        "O4001 { let b = take a; }",
    ),
    (
        "fn g() -> Result<u32, bool> !{} { Result::Ok(1) } fn f(inout a: text) -> Result<u32, bool> !{} { let b = take a; let n = g()?; a = \"y\"; Result::Ok(n) } fn main() -> u32 !{} { 1 }",
        "O4001 g()?",
    ),
];

/// The same for what a function may do.
const WRONG_EFFECTS: &[(&str, &str)] = &[
    // An operation that can fail may panic.
    (
        "fn main(a: u32) -> u32 !{} { let b = a & 3; a + 1 }",
        "E5001 a + 1",
    ),
    ("fn main() -> u8 !{} { 200 + 100 }", "E5001 200 + 100"),
    ("fn main() -> u8 !{} { 200 / 0 }", "E5001 200 / 0"),
    (
        "fn f(a: i32) -> i32 !{} { -a } fn main() -> i32 !{} { -5 }",
        "E5001 -a",
    ),
    ("fn main(a: u32) -> u32 !{} { a << 3 }", "E5001 a << 3"),
    (
        "fn main(i: usize) -> u32 !{} { var a = [1_u32, 2]; a[1] = 5; a[i] = 6; 1 }",
        "E5001 a[i]",
    ),
    (
        "const A: u8 = 200; const B: u8 = A + 50; fn main() -> u8 !{} { B + 6 }",
        "E5001 B + 6",
    ),
    (
        "fn main(n: u32) -> u32 !{} { if false { n + 1 } else { 2 } }",
        "E5001 n + 1",
    ),
    (
        "fn main(n: u32) -> u32 !{} { assert(n == 1); 1 }",
        "E5001 assert(n == 1)",
    ),
    // A call does what the function does, also through others and through a value.
    (
        "fn a() -> u32 !{panic} { panic(\"x\") } fn b() -> u32 { a() } fn c() -> u32 { b() } fn main() -> u32 !{} { c() + 0 }",
        "E5001 c()",
    ),
    (
        "fn z() -> u32 !{panic} { panic(\"x\") } fn a() -> u32 !{panic} { 1 } fn main() -> u32 !{} { let x = z(); let y = a(); let w = z(); let v = a(); 1 }",
        "E5001 z()",
    ),
    (
        "fn z() -> u32 !{panic} { panic(\"x\") } fn main(n: u32) -> u32 !{} { let x = z(); let y = n + 1; 1 }",
        "E5001 z()",
    ),
    (
        "fn a(n: u32) -> u32 { if n == 0 { 0 } else { b(n) } } fn b(n: u32) -> u32 { a(n - 1) } fn main() -> u32 !{} { a(5) }",
        "E5001 a(5)",
    ),
    (
        "fn a<T>(take n: T) -> Box<T> { box(take n) } fn main() -> u32 !{} { let b = a(5_u32); 1 }",
        "E5001 a(5_u32)",
    ),
    (
        "fn a(n: u32) -> u32 { n + 1 } fn main() -> u32 !{panic} { let f: fn(u32) -> u32 !{} = a; f(1) }",
        "E5001 a",
    ),
    (
        "fn a(n: u32) -> u32 { n + 1 } fn g(f: fn(u32) -> u32) -> u32 !{} { f(1) } fn main() -> u32 !{panic} { g(a) }",
        "E5001 a",
    ),
    (
        "fn g(f: fn(u32) -> u32 !{panic}) -> u32 !{} { f(1) } fn main() -> u32 !{} { 1 }",
        "E5001 f(1)",
    ),
    (
        "fn a(n: u32) -> u32 { n + 1 } fn main() -> u32 !{} { let f = a; f(1) }",
        "E5001 f(1)",
    ),
    (
        "fn a(n: u32) -> u32 requires n > 1; { n } fn main() -> u32 !{} { a(5) }",
        "E5001 a(5)",
    ),
    // Built-in functions.
    (
        "fn main() -> usize !{} { let b = box(5_u32); text::byte_len(text::clone(\"a\")) }",
        "E5001 box(5_u32)",
    ),
    (
        "fn main(n: u32) -> u32 !{} { let m = n + 1; let b = box(5_u32); m }",
        "E5001 box(5_u32)",
    ),
    (
        "fn main(n: u32) -> u32 !{alloc} { let b = box(5_u32); n + 1 }",
        "E5001 n + 1",
    ),
    (
        "fn main() -> usize !{} { let a = text::slice(\"abc\", 0, 1); text::scalar_count(\"x\") }",
        "E5001 text::slice(\"abc\", 0, 1)",
    ),
    (
        "fn main() -> u32 !{} { let a = try_box(5_u32); 1 }",
        "E5001 try_box(5_u32)",
    ),
    // The clause itself.
    (
        "pub fn a(n: u32) -> u32 { n } fn main() -> u32 !{} { 1 }",
        "E5003 fn a(n: u32) -> u32 { n }",
    ),
    (
        "fn a(n: u32) -> u32 !{net} { n } fn main() -> u32 !{} { 1 }",
        "E5003 net",
    ),
    (
        "fn a(n: u32) -> u32 !{panic, panic} { n } fn main() -> u32 !{} { 1 }",
        "E5003 panic",
    ),
    // A contract only computes a value, and that never fails.
    (
        "fn a(n: u32) -> u32 !{} requires n > 1; { n } fn main() -> u32 !{} { 1 }",
        "C6001 requires n > 1;",
    ),
    (
        "fn a(n: u32) -> u32 !{} requires n > 1; { n + 1 } fn main() -> u32 !{} { 1 }",
        "C6001 requires n > 1;",
    ),
    (
        "fn a(n: u32) -> u32 !{panic} requires n > 1; { let b = box(n); n } fn main() -> u32 !{} { 1 }",
        "E5001 box(n)",
    ),
    (
        "fn c(n: u32) -> bool !{} { true } fn a(n: u32) -> u32 !{panic} requires c(n); { n } fn main() -> u32 !{} { 1 }",
        "E5002 requires c(n);",
    ),
    (
        "fn a(n: u8) -> u32 !{panic} requires u32(n) > 5; { 1 } fn main() -> u32 !{} { 1 }",
        "E5002 requires u32(n) > 5;",
    ),
    (
        "fn a(n: u32) -> u32 !{panic} requires n + 1 > 5; { 1 } fn main() -> u32 !{} { 1 }",
        "E5002 n + 1",
    ),
    (
        "fn a(n: [u32; 3], i: usize) -> u32 !{panic} requires n[1] > 5; requires n[i] > 5; { 1 } fn main() -> u32 !{} { 1 }",
        "E5002 [i]",
    ),
    (
        "fn a(n: u32) -> u32 !{panic} requires { while true { }; true }; { 1 } fn main() -> u32 !{} { 1 }",
        "E5002 requires { while true { }; true };",
    ),
    (
        "fn a(take n: text) -> u32 !{panic} requires take n == \"a\"; { 1 } fn main() -> u32 !{} { 1 }",
        "E5002 requires take n == \"a\";",
    ),
    (
        "fn f(a: [u32; 3], i: usize) -> u32 !{} { a[i] } fn main() -> u32 !{} { 1 }",
        "E5001 [i]",
    ),
    (
        "const N: usize = 2; fn f(a: [u32; 3]) -> u32 !{} { a[N + 1] } fn main() -> u32 !{} { 1 }",
        "E5001 [N + 1]",
    ),
    (
        "fn main() -> u32 !{} { let f: fn(u32) -> u32 !{net} = g; 1 } fn g(n: u32) -> u32 !{} { n }",
        "E5003 net",
    ),
    (
        "fn noisy<T>(value: T) -> u8 !{panic} { panic(\"x\") }
         fn main() -> u32 !{} { let g: fn(bool) -> u8 !{} = noisy; 1 }",
        "E5001 noisy",
    ),
];

/// The same for constants. Each stands before `fn main() -> u32 !{} { 1 }`.
const WRONG_CONSTANTS: &[(&str, &str)] = &[
    // All of a constant can be copied.
    ("const A: text = \"a\";", "K6101 const A: text = \"a\";"),
    (
        "struct S { t: Option<Box<u32>>, } const A: S = S { t: Option::None };",
        "K6101 const A: S = S { t: Option::None };",
    ),
    // It has only fixed parts.
    (
        "fn f(n: u32) -> u32 !{} { n } const A: u32 = 1 + f(5);",
        "K6101 (5)",
    ),
    ("const A: usize = text::byte_len(\"a\");", "K6101 (\"a\")"),
    (
        "const A: u32 = 1 + (if true { 1 } else { \"x\" });",
        "K6101 if true { 1 } else { \"x\" }",
    ),
    (
        "const A: u32 = match 1 { _ => 2, };",
        "K6101 match 1 { _ => 2, }",
    ),
    ("const A: u32 = { 1 };", "K6101 { 1 }"),
    (
        "const A: u32 = loop { break 5; };",
        "K6101 loop { break 5; }",
    ),
    ("const A: u32 = panic(\"x\");", "K6101 panic(\"x\")"),
    ("const A: u32 = 1; const B: u32 = take A;", "K6101 take A"),
    (
        "struct P { x: u32, } const A: P = P { x: 1 }; const B: u32 = A.x;",
        "K6101 A.x",
    ),
    (
        "const A: [u32; 2] = [1, 2]; const B: u32 = A[0];",
        "K6101 A[0]",
    ),
    (
        "const A: Result<u32, u32> = Result::Ok(1); const B: u32 = A?;",
        "K6101 A?",
    ),
    ("fn f() -> u32 !{} { 1 } const A: u32 = f;", "N2001 f"),
    ("const A: u8 = u32::MAX;", "T3003 u32::MAX"),
    // A constant that needs itself, also where it would be skipped.
    ("const A: u32 = 1 + A;", "K6102 A"),
    (
        "const A: bool = true || B; const B: bool = A;",
        "K6102 A\nK6102 B",
    ),
    // An operation that fails. The first one counts.
    ("const A: u8 = 250; const B: u8 = A + 6;", "K6103 A + 6"),
    (
        "const A: u8 = 1 + 255 + (3 / 0);",
        "K6103 1 + 255 + (3 / 0)",
    ),
    ("const A: u8 = 1 + (3 / 0) + 255;", "K6103 3 / 0"),
    ("const A: i8 = -i8::MIN;", "K6103 -i8::MIN"),
    ("const A: i32 = i32::MIN / -1;", "K6103 i32::MIN / -1"),
    ("const A: i32 = 5 % 0;", "K6103 5 % 0"),
    ("const A: u8 = 1 << 8;", "K6103 1 << 8"),
    ("const A: bool = true && 1_u8 / 0 == 1;", "K6103 1_u8 / 0"),
    ("const A: u8 = u8(256_u32);", "K6103 u8(256_u32)"),
    ("const A: u8 = u8('\\u{100}');", "K6103 u8('\\u{100}')"),
    (
        "const A: u8 = u8::trunc_from(256.0);",
        "K6103 u8::trunc_from(256.0)",
    ),
    (
        "const A: u8 = u8::round_from(255.5);",
        "K6103 u8::round_from(255.5)",
    ),
    (
        "const A: u8 = u8::floor_from(-0.25);",
        "K6103 u8::floor_from(-0.25)",
    ),
    (
        "const N: f64 = 0.0 / 0.0; const A: u8 = u8::ceil_from(N);",
        "K6103 u8::ceil_from(N)",
    ),
    // The nearest f64 is 256.
    (
        "const A: u8 = u8::trunc_from(255.99999999999999999999);",
        "K6103 u8::trunc_from(255.99999999999999999999)",
    ),
    (
        "const A: u8 = 100; const B: u8 = A * 2; const C: u8 = B - 100 - A - 1;",
        "K6103 B - 100 - A - 1",
    ),
    // Too many values, or too much to compare.
    (
        "const A: [[u8; 1000]; 1000] = [[0; 1000]; 1000];",
        "K6104 [[0; 1000]; 1000]",
    ),
    (
        "const ROW: [u8; 1000] = [0; 1000]; const A: ([[u8; 1000]; 1000], u8) = ([ROW; 1000], 1);",
        "K6104 [ROW; 1000]",
    ),
    (
        "const A: [u8; 200000] = [0; 200000];
         const B: bool = A == A && A == A && A == A && A == A && (A != A);",
        "K6104 A != A",
    ),
];

/// These have no mistake: `1 / 0` is skipped each time.
const RIGHT_CONSTANTS: &[&str] = &[
    "const A: bool = false && 1_u8 / 0 == 1; const B: bool = true || A || 1_u8 / 0 == 1;",
    "const A: u8 = B - 1; const B: u8 = C; const C: u8 = 5;",
    "const A: [u8; 2] = [1, 2]; const B: bool = A == [1, 2] || 1_u8 / 0 == 1;",
    "const A: [u8; 2] = [1, 2]; const B: bool = [1, 3] == A && 1_u8 / 0 == 1;",
    "const A: [[u8; 2]; 3] = [[7; 2]; 3];
     const B: bool = A == [[7, 7], [7; 2], [7, 7]] && [A; 2] == [A, A] || 1_u8 / 0 == 1;",
    "const A: bool = (1_u8, true, ()) == (1, true, ()) || 1_u8 / 0 == 1;",
    // The fields can be in any order.
    "struct P { x: u8, y: u8, } const A: P = P { x: 1, y: 2 }; const x: u8 = 1;
     const B: bool = P { y: 2, x } == A && P { y: 1, x: 2 } != A || 1_u8 / 0 == 1;",
    "enum E { Empty, Pair(u8, i32), Named { n: u8, f: f32, }, }
     const A: E = E::Named { n: 1, f: 0.5 }; const B: bool = A == E::Named { f: 0.5, n: 1 }
     && A != E::Empty && E::Pair(1, 2) != E::Pair(1, 3) && E::Empty == E::Empty || 1_u8 / 0 == 1;",
    "const A: Option<u8> = u8::checked_from(300); const B: bool = A == Option::None
     && u8::checked_from(30) == Option::Some(30) && u8::checked_from(30) != u8::checked_from(31)
     && Option::Some(1_u8) != A && A == u8::checked_from(-1) || 1_u8 / 0 == 1;",
    "const A: Option<char> = char::checked_from(55296_u32);
     const B: bool = A == Option::None && char::checked_from(97_u32) == Option::Some('a') || 1_u8 / 0 == 1;",
    // What is not a number is not even equal to itself.
    "const N: f64 = 0.0 / 0.0; const A: bool = N != N && !(N < N) && !(N >= N) || 1_u8 / 0 == 1;",
    // The first of these is a little above the middle between 1 and the next f32, which the
    // nearest f64 no longer shows. The second is exactly in the middle.
    "const A: f32 = 1.00000005960464477539062500000000001; const B: f32 = 1.000000059604644775390625;
     const C: bool = A > 1.0 && B == 1.0 || 1_u8 / 0 == 1;",
    // 251,003 values.
    "const ROW: [u8; 500] = [0; 500]; const A: [[u8; 500]; 500] = [ROW; 500];",
];

/// What each constant is, worked out by hand or by another language.
const VALUES: &[(&str, &str, &str)] = &[
    ("i32", "-7 / 2", "-3"),
    ("i32", "-7 % 2", "-1"),
    ("i8", "i8::MIN >> 1", "-64"),
    ("i8", "-1 >> 7", "-1"),
    ("i8", "1 << 7", "i8::MIN"),
    ("u8", "200 << 1", "144"),
    ("u8", "~5", "250"),
    ("i8", "~5", "-6"),
    ("i8", "-6 & 15 | 64", "74"),
    ("i16", "-2 ^ 5", "-5"),
    ("u8", "u8::wrapping_from(300)", "44"),
    ("i8", "i8::wrapping_from(200)", "-56"),
    ("u8", "u8::saturating_from(-5)", "0"),
    ("i8", "i8::saturating_from(-1000)", "i8::MIN"),
    ("u8", "u8::round_from(2.5)", "3"),
    ("i8", "i8::round_from(-2.5)", "-3"),
    ("i8", "i8::floor_from(-2.5)", "-3"),
    ("i8", "i8::ceil_from(-2.5)", "-2"),
    ("i8", "i8::trunc_from(-2.9)", "-2"),
    ("u8", "u8::saturating_from(1.0e300)", "255"),
    ("u8", "u8::saturating_from(0.0 / 0.0)", "0"),
    ("i8", "i8::saturating_from(-1.0 / 0.0)", "i8::MIN"),
    ("f32", "f32(16777217)", "16777216.0"),
    ("f32", "1.0 / 3.0", "0.33333334"),
    ("f64", "f64(0.1_f32)", "0.10000000149011612"),
    ("f64", "0.1 + 0.2", "0.30000000000000004"),
    ("f64", "1.0e23", "9.999999999999999e22"),
    (
        "f64",
        "123456789012345678901234567890.0",
        "1.2345678901234568e29",
    ),
    ("f64", "2.4703282292062328e-324", "4.9e-324"),
    ("f64", "-(-2.5) * 2.0 - 1.0", "4.0"),
    (
        "u128",
        "u128::MAX",
        "340282366920938463463374607431768211455",
    ),
    (
        "i128",
        "i128::MIN + 1",
        "-170141183460469231731687303715884105727",
    ),
    ("u32", "u32('é')", "233"),
    ("char", "'\\u{61}'", "'a'"),
    ("bool", "1 < 2 && 'a' < 'b' && -1.0 < 0.0", "true"),
    ("bool", "!!(2 <= 1 || 3 > 3)", "false"),
];

/// None of these does more than it says.
const RIGHT_EFFECTS: &[&str] = &[
    "fn f(a: f64, b: f64) -> f64 !{} { -a + b * a / b - 1.5 } fn main() -> u32 !{} { 1 }",
    "fn main() -> u32 !{} { 2 + 3 * 4 - (10 / 5) + (1 << 4) + 100 % 7 }",
    "fn main(n: u32) -> u32 !{} { return 1; n + 1 }",
    "fn a(n: u32) -> u32 { n + 1 } fn main() -> u32 !{panic} { let f: fn(u32) -> u32 !{panic} = a; f(1) }",
    "fn a(n: u32) -> u32 { n } fn main() -> u32 !{} { let f = a; f(1) }",
    "const K: u32 = 5; fn a(n: u32) -> u32 !{panic} requires n > K + 1; requires -5 < -3 + 1; { 1 } fn main() -> u32 !{} { 1 }",
    "fn a(n: u32) -> u32 !{panic} requires { let b = n; b > 1 }; { 1 } fn main() -> u32 !{} { 1 }",
    "fn a(n: u32) -> never !{} { loop {} } fn main() -> u32 !{} { 1 }",
    "fn main(n: u32) -> u32 !{} { for i in 0..n { }; 1 }",
    "fn main() -> u32 !{} { u32::MAX - 1 }",
    "const A: u8 = 200; const B: u8 = A + 50; fn main() -> u8 !{} { B + 5 }",
    "const N: usize = 2; fn f(a: [u32; 3]) -> u32 !{} { a[N] | a[N - 1] } fn main() -> u32 !{} { 1 }",
    // What `a` does is in the type of each value that comes from it.
    "fn a(n: u32) -> u32 { n + 1 } fn c(f: fn(u32) -> u32 !{panic}) -> u32 { f(1) }
     fn d() -> u32 { let g = c; g(a) } fn main() -> u32 !{panic} { let h = d; h() }",
    // What a loop gives with `break` can wait for the element or argument that has a type.
    "fn make<T>() -> T { panic(\"none\") } fn main(c: bool) -> usize !{panic} { [3, loop { if c { break make(); }; break 7; }, 5_usize][1] }",
    "fn make<T>() -> T { panic(\"none\") } fn pick<T>(take a: T, take b: T) -> T !{} { take a }
     fn main(c: bool) -> usize !{panic} { pick(loop { let n: u8 = loop { break make(); }; if c { break make(); }; break 7; }, 5_usize) }",
    "fn pick<T>(take a: T, take b: T) -> T !{} { take a } fn main() -> Option<u8> !{} { pick(loop { break Option::None; }, Option::Some(5_u8)) }",
];

/// Whether an expression is certain not to fail. The values are worked out by hand.
const EXACT: &[(&str, &str, bool)] = &[
    ("i8", "-127 - 1", true),
    ("i8", "-127 - 2", false),
    ("i8", "127 + 1", false),
    ("i8", "(-127 - 1) / -1", false),
    ("i8", "(-127 - 1) % -1", false),
    ("i8", "(-127 - 1) / 1", true),
    ("i8", "-(-127 - 1)", false),
    // -7 / 2 is -3, and -7 % 2 is -1.
    ("i8", "-7 / 2 * 2 + -7 % 2 - 120", true),
    ("i8", "-7 / 2 * 2 + -7 % 2 - 122", false),
    // -7 >> 1 is -4, and 1 << 7 is -128.
    ("i8", "(-7 >> 1) - 124", true),
    ("i8", "(-7 >> 1) - 125", false),
    ("i8", "(1 << 7) + 1", true),
    ("i8", "(1 << 7) - 1", false),
    ("i8", "1 << 8", false),
    ("i8", "~0 + 1", true),
    ("i8", "(-5 & 12) + 119", true),
    ("i8", "(-5 & 12) + 120", false),
    ("i8", "(-5 ^ 3) - 120", true),
    ("i8", "(-5 ^ 3) - 121", false),
    ("u8", "~0 + 1", false),
    ("u8", "3 - 4", false),
    ("u8", "15 * 17", true),
    ("u8", "16 * 16", false),
    ("u8", "7 / 0", false),
    ("u8", "(1 << 7) + 127", true),
    ("u8", "(1 << 7) + 128", false),
    ("u8", "u8(255_u32)", true),
    ("u8", "u8(256_u32)", false),
    ("u8", "u8::wrapping_from(-1_i32) + 0", true),
    ("u8", "u8::wrapping_from(-1_i32) + 1", false),
    ("i8", "i8::wrapping_from(255_u8) - 127", true),
    ("i8", "i8::saturating_from(-300_i32) - 1", false),
    ("i8", "i8::saturating_from(-300_i32) + 1", true),
    ("u64", "u64::MAX - 1", true),
    ("u64", "u64::MAX + 1", false),
    ("i64", "i64::MIN + 1", true),
    ("i64", "i64::MIN - 1", false),
    ("u128", "340282366920938463463374607431768211455 - 1", true),
    ("u128", "340282366920938463463374607431768211455 + 1", false),
    ("u128", "18446744073709551616 * 18446744073709551615", true),
    ("u128", "18446744073709551616 * 18446744073709551616", false),
    ("i128", "i128::MIN + 1", true),
    ("i128", "i128::MIN - 1", false),
    ("i128", "-(i128::MIN + 1)", true),
    ("u8", "u8::trunc_from(255.9)", true),
    ("u8", "u8::trunc_from(2.5 * 100.0)", true),
    ("u8", "u8::trunc_from(2.56 * 100.0)", false),
    ("u8", "u8::round_from(255.4999)", true),
    ("u8", "u8::round_from(255.5)", false),
    ("i32", "i32::ceil_from(-2147483648.5)", true),
    ("i32", "i32::floor_from(-2147483648.5)", false),
    // The nearest numbers are 255 and 256.
    ("u8", "u8::trunc_from(254.99999999999999999999)", true),
    ("u8", "u8::trunc_from(255.99999999999999999999)", false),
    ("u8", "u8('\\u{ff}')", true),
    ("u8", "u8('\\u{100}')", false),
];

const LOOPS: &str = "fn keep(take t: text) -> usize !{} { text::byte_len(t) }
fn main(n: u32) -> usize !{alloc, panic} {
    var word = \"a\";
    var sum = 0_usize;
    for i in 0..n {
        let old = take word;
        if i == 3 { word = \"b\"; continue; };
        word = text::concat(old, \"x\");
        if text::byte_len(word) > 5 { sum = sum + keep(take word); word = \"c\"; break; };
    };
    while text::byte_len(word) < 9 {
        let more = text::concat(word, word);
        word = take more;
    };
    let last = loop {
        let next = text::clone(word);
        if sum > 2 { break take next; };
        sum = sum + 1;
    };
    sum + keep(take last) + text::byte_len(word)
}
";

const GUARDS: &str = "enum Node { Leaf(text), Pair { left: text, right: text, }, Empty, }
fn make(n: u32) -> Node !{} { if n == 0 { Node::Leaf(\"a\") } else if n == 1 { Node::Pair { left: \"b\", right: \"c\" } } else { Node::Empty } }
fn pick(n: u32) -> text !{alloc} {
    match make(n) {
        Node::Leaf(word) if text::byte_len(word) > 3 => take word,
        Node::Leaf(word) => text::concat(word, \"!\"),
        Node::Pair { left, right } => { let both = text::concat(left, right); take both },
        _ => \"none\",
    }
}
fn look(node: Node) -> usize !{panic} {
    match node { Node::Leaf(word) => text::byte_len(word), Node::Pair { left: l, right: _ } if text::byte_len(l) == 1 => 5, _ => 0, }
}
fn main() -> usize !{alloc, panic} {
    let node = make(1);
    let size = look(node);
    let moved = take node;
    size + look(moved) + text::byte_len(pick(0))
}
";

const BOXES: &str = "enum List { End, More(u32, Box<List>), }
struct Pair { one: Box<text>, two: u32, }
fn sum(list: List) -> u32 !{panic} { match list { List::End => 0, List::More(n, rest) => n + sum(unbox(rest)), } }
fn push(take list: List, n: u32) -> List !{alloc} { List::More(n, box(take list)) }
fn main() -> u32 !{alloc, panic} {
    var list = List::End;
    list = push(take list, 4);
    list = push(take list, 5);
    let pair = Pair { one: box(\"ab\"), two: 7 };
    let held = box(pair.two);
    let size = text::byte_len(unbox(pair.one));
    let word = box(\"xyz\");
    let whole = unbox(take word);
    sum(list) + unbox(held) + (if size == 2 && text::byte_len(whole) == 3 { 1 } else { 0 })
}
";

const ENSURES: &str = "struct Pair { a: u32, t: text, }
fn grow(inout word: text, take more: text, n: u32) -> u32 !{alloc, panic}
    requires more != \"\";
    ensures word != \"\" && result > n;
{
    let old = take word;
    word = text::concat(old, more);
    n + 1
}
fn give(take word: text, n: u32) -> text !{panic} ensures result != \"q\"; ensures n < 9; { if word == \"\" { return \"x\"; }; take word }
fn first(inout word: text) -> Result<char, text> !{alloc, panic} ensures word != \"\";
{
    let old = take word;
    word = text::clone(old);
    let c = match text::scalar_at(old, 0) { Option::Some(c) => c, Option::None => { return Result::Err(take old); }, };
    let sure: Result<char, text> = Result::Ok(c);
    let sure2 = (take sure)?;
    Result::Ok(sure2)
}
fn main() -> usize !{alloc, panic} {
    var word = \"ab\";
    let n = grow(inout word, \"cd\", 5);
    let given = give(take word, n);
    word = \"z\";
    match first(inout word) { Result::Ok(_) => text::byte_len(word), Result::Err(e) => text::byte_len(e) + text::byte_len(given), }
}
";

const STEPS: &str = "struct Item { key: u32, name: text, next: Option<Box<Item>>, }
fn chain(n: u32) -> Option<Box<Item>> !{alloc, panic} { if n == 0 { Option::None } else { Option::Some(box(Item { key: n, name: \"i\", next: chain(n - 1) })) } }
fn total(item: Option<Box<Item>>) -> u32 !{panic} { match item { Option::Some(inner) => unbox(inner).key + total(unbox(inner).next), Option::None => 0, } }
fn drop_first(take item: Option<Box<Item>>) -> Option<Box<Item>> !{} { match take item { Option::Some(inner) => match unbox(take inner) { Item { next, .. } => take next, }, Option::None => Option::None, } }
fn name(item: Option<Box<Item>>) -> text !{alloc} { match item { Option::Some(inner) => text::clone(unbox(inner).name), Option::None => \"\", } }
fn main() -> u32 !{alloc, panic} {
    var list = chain(4);
    var sum = total(list);
    let first = name(list);
    while total(list) > 3 { list = drop_first(take list); sum = sum + 1; };
    let rest = take list;
    if first == \"i\" { sum = sum + total(rest); } else { list = take rest; };
    sum
}
";

#[test]
fn tuple_bindings_accept_a_pair() {
    use super::{IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue};
    use anvl_ssa::SsaInterpreter;

    let checker = compiled();
    for source in [
        "fn main() -> u32 !{} { let (a, b) = (1, 2); 3 }",
        "fn main() -> u32 !{panic} { let (a, b) = (1_u32, 2_u32); a + b }",
    ] {
        let output = run(&checker, source, 0);
        assert_eq!(differs(&[("main", source)], &output), None, "{source}");
        let program = compile(source.as_bytes(), &[]);
        let input = MachineInput::new([], [], [], MachineLimits::development()).unwrap();
        let direct = Interpreter::new(&program.graph, input.clone()).run();
        let ssa = SsaInterpreter::new(&program.program, input).run();
        assert_eq!(direct.semantic_observation(), ssa, "{source}");
        assert!(ssa.complete(), "{source}: {ssa:?}");
        assert_eq!(
            ssa.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: 3,
            })),
            "{source}"
        );
    }
}

#[test]
fn mistakes_are_found_where_they_are() {
    let compiled = compiled();
    let all = WRONG.iter().chain(WRONG_OWNERS).chain(WRONG_EFFECTS);
    let all = all.map(|(source, expected)| (source.to_string(), *expected));
    let constants = WRONG_CONSTANTS.iter();
    let constants = constants.map(|(source, expected)| (with_main(source), *expected));
    let all: Vec<_> = all.chain(constants).collect();
    each(&all, |(source, expected)| {
        let found = described(source, &run(&compiled, source, 0));
        let expected: Vec<_> = expected.lines().collect();
        let wrong = found.iter().filter(|line| {
            let known = expected.iter().any(|expected| line.starts_with(expected));
            !line.contains(": ") || known
        });
        let wrong: Vec<_> = wrong.collect();
        assert_eq!(wrong, expected, "{source}: {found:?}");
        // The Rust checker must reject the same source at the same place.
        let expected = expected[0];
        let theirs = match checker::types(&[("main", source)]) {
            Some(Checked::Refused(theirs)) => theirs,
            _ => Vec::new(),
        };
        let (theirs, place) = theirs.first().unwrap_or_else(|| panic!("{source}"));
        let (code, _) = expected.split_once(' ').unwrap();
        assert_eq!(theirs, code, "{source}");
        let place = shown(source, *place);
        assert!(expected.ends_with(place), "{source}: {place}");
    });
}

/// One mistake does not hide another that has nothing to do with it.
#[test]
fn several_mistakes_are_all_found() {
    let compiled = compiled();
    let start = "enum K { Red, Green, } fn eat(take t: text) -> u32 !{} { 1 }
        fn loud(n: u32) -> u32 !{panic} { n + 1 } fn apply(f: fn(u32) -> u32 !{}) -> u32 !{} { f(1) }";
    let programs: &[(&str, &[&str])] = &[
        (
            "fn main() -> u32 !{} { let t = \"x\"; let a = eat(take t); let b = eat(take t); apply(loud) }",
            &["E5001 loud", "O4001 t"],
        ),
        (
            "fn main() -> u32 !{} { let t = text::clone(\"x\"); apply(loud) }",
            &["E5001 text::clone(\"x\")", "E5001 loud"],
        ),
        (
            "fn main(k: K) -> u32 !{} { match k { K::Red => { eat(5); 1 }, } }",
            &["T3002 5", "T3020 match k { K::Red => { eat(5); 1 }, }"],
        ),
        // Without the value of an arm, the match is no value whose cases could be missing.
        (
            "fn main(k: K) -> u32 !{} { match k { K::Red => 1_u8, } }",
            &["T3003 1_u8"],
        ),
        // What is wrong with a part says enough about the whole.
        ("fn main() -> bool !{} { apply(5) == \"x\" }", &["T3002 5"]),
        // The names of types come first, wherever they are.
        (
            "fn main() -> u32 !{} { let a: u8 = true; let b: Nobody = 1; 1 }",
            &["N2001 Nobody"],
        ),
        (
            "fn main(k: K) -> u8 !{} { match k { K::Red => 1, K::Green => (2 == 2), } }",
            &["T3001 2 == 2"],
        ),
    ];
    each(programs, |(source, expected)| {
        let source = format!("{start}\n{source}");
        let output = run(&compiled, &source, 0);
        let found = described(&source, &output);
        let wrong: Vec<_> = found.iter().filter(|line| !line.contains(": ")).collect();
        for mistake in *expected {
            let same = wrong.iter().filter(|line| line.as_str() == *mistake);
            assert_eq!(same.count(), 1, "{source}: {wrong:?}");
        }
        assert_eq!(wrong.len(), expected.len(), "{source}: {wrong:?}");
        assert_eq!(differs(&[("main", &source)], &output), None);
    });
}

/// Each line of `type B = (A, A);` doubles a type, so 24 of them ask for 16 million parts.
#[test]
fn a_type_stays_within_the_limits() {
    let compiled = compiled();
    let aliases = |count: usize, next: &dyn Fn(usize) -> String| {
        let lines = (1..=count).map(|i| format!("type A{i} = {};\n", next(i - 1)));
        let lines: String = lines.collect();
        with_main(&format!(
            "type A0 = u8;\n{lines}fn f(a: A{count}) -> u32 !{{}} {{ 1 }}"
        ))
    };
    let twice = |i: usize| format!("(A{i}, A{i})");
    let inside = |i: usize| format!("Option<A{i}>");
    let programs = [
        (aliases(13, &twice), None),
        (aliases(24, &twice), Some("T3007 A16")),
        (aliases(127, &inside), None),
        (aliases(200, &inside), Some("T3007 A128")),
    ];
    each(&programs, |(source, expected)| {
        let found = described(source, &run(&compiled, source, 0));
        let wrong: Vec<_> = found.iter().filter(|line| !line.contains(": ")).collect();
        assert_eq!(wrong, expected.iter().collect::<Vec<_>>());
        let theirs = checker::types(&[("main", source)]);
        let refused = matches!(theirs, Some(Checked::Refused(theirs)) if theirs[0].0 == "T3007");
        assert_eq!(refused, expected.is_some());
    });
    // The parts of a case are types of their own.
    let list = vec!["A12"; 20].join(", ");
    let case = aliases(12, &twice) + &format!(" enum E {{ X({list}), }}");
    assert_eq!(differs(&[("main", &case)], &run(&compiled, &case, 0)), None);
}

/// The same programs as for the Rust checker, with the same answers.
#[test]
fn the_rest_of_an_open_type_counts() {
    let compiled = compiled();
    each(open_types::RIGHT, |(body, _)| {
        let source = open_types::program(body);
        let output = run(&compiled, &source, 0);
        let found = described(&source, &output);
        assert!(found.iter().all(|line| line.contains(": ")), "{found:?}");
        assert_eq!(differs(&[("main", &source)], &output), None, "{body}");
    });
    each(open_types::WRONG, |(body, code, place)| {
        let source = open_types::program(body);
        let output = run(&compiled, &source, 0);
        let found = described(&source, &output);
        let expected = format!("{code} {place}");
        assert!(found.contains(&expected), "{body}: {found:?}");
        assert_eq!(differs(&[("main", &source)], &output), None, "{body}");
    });
}

fn with_main(constants: &str) -> String {
    format!("{constants} fn main() -> u32 !{{}} {{ 1 }}")
}

#[test]
fn constants_have_the_right_values() {
    let compiled = compiled();
    let agrees = |source: &str, mistakes: usize| {
        let output = run(&compiled, source, 0);
        let found = described(source, &output);
        let fails = found.iter().filter(|line| line.starts_with("K6103 "));
        assert_eq!(fails.count(), mistakes, "{source}: {found:?}");
        assert_eq!(differs(&[("main", source)], &output), None, "{source}");
    };
    each(RIGHT_CONSTANTS, |source| agrees(&with_main(source), 0));
    each(VALUES, |(ty, value, expected)| {
        // `1 / 0` is only skipped if the comparison before it is true.
        for (operator, mistakes) in [("==", 0), ("!=", 1)] {
            let test = format!("A {operator} {expected} || 1_u8 / 0 == 1");
            let source = format!("const A: {ty} = {value}; const B: bool = {test};");
            agrees(&with_main(&source), mistakes);
        }
    });
}

macro_rules! pair {
    ($name:literal) => {
        (
            include_str!(concat!(
                "../../../../examples/basics/self_host_checks/",
                $name,
                ".anvl"
            )),
            include_str!(concat!(
                "../../../../examples/basics/self_host_checks/",
                $name,
                "_reject.anvl"
            )),
        )
    };
}

/// The answers are those of `self_host_checks/expected.json`, with the place added by hand.
#[test]
fn the_first_self_host_checks_pass() {
    let compiled = compiled();
    for ((right, wrong), expected) in [
        (pair!("01_field"), "T3001 .kind"),
        (pair!("02_payload"), "T3003 11_u16"),
        (pair!("03_take"), "O4001 spelling"),
        (pair!("04_effect"), "E5001 marker('λ')"),
        (pair!("06_case"), "N2001 Delim::End"),
        (pair!("07_branch"), "O4001 word"),
        (pair!("08_transitive"), "E5001 advance(254_u8)"),
    ] {
        assert_eq!(differs(&[("main", right)], &run(&compiled, right, 0)), None);
        let found = described(wrong, &run(&compiled, wrong, 0));
        let mistakes = found.iter().filter(|line| line.as_str() == expected);
        assert_eq!(mistakes.count(), 1, "{found:?}");
        assert_eq!(differs(&[("main", wrong)], &run(&compiled, wrong, 0)), None);
    }
}

/// Rust connects the names of all files first. program.anvl finds these mistakes in them.
fn is_later(code: &str) -> bool {
    matches!(code, "N2002" | "N2004" | "N2006")
}

/// What the ANVL and the Rust checker do not agree on in the first of these files. Of
/// several mistakes, the first one has to be the same: that is what Rust shows a user.
fn differs(files: &[(&str, &str)], output: &str) -> Option<String> {
    let source = files[0].1;
    let Some(theirs) = checker::types(files) else {
        // A typed hole parses, but a build refuses it.
        let refused = output.starts_with("error ") || output.starts_with("A7001 ");
        return (!refused).then(|| "only Rust refuses the syntax".into());
    };
    if output.starts_with("error ") {
        return Some("only ANVL refuses the syntax".into());
    }
    let lines: Vec<_> = output.lines().map(read).collect();
    let mistakes: Vec<_> = lines.iter().filter(|line| !line.0.is_empty()).collect();
    let (expected, constants) = match theirs {
        Checked::Accepted(accepted) => accepted,
        Checked::Refused(theirs) if theirs.is_empty() => {
            let found = !mistakes.is_empty();
            return (!found).then(|| "only Rust refuses it, without a place".into());
        }
        Checked::Unconnected(theirs) => {
            let first = theirs.iter().find(|(code, _)| !is_later(code))?;
            return another_first(first, &mistakes);
        }
        Checked::Refused(theirs) => return another_first(&theirs[0], &mistakes),
    };
    if !mistakes.is_empty() {
        return Some(format!("only ANVL refuses it: {mistakes:?}"));
    }
    // Rust keeps no types for the values of constants.
    let inside = |(start, end): Span| {
        let covers = |constant: &&Span| constant.0 <= start && end <= constant.1;
        constants.iter().any(|constant| covers(&constant))
    };
    let mut found = BTreeMap::new();
    for (_, place, ty) in lines.into_iter().filter(|line| !inside(line.1)) {
        if let Some(other) = found.insert(place, ty.to_string())
            && other != ty
        {
            return Some(format!("{place:?} is {other} and {ty}"));
        }
    }
    let wrong = expected
        .iter()
        .find(|(place, ty)| found.get(place) != Some(ty));
    let extra = found
        .iter()
        .find(|(place, _)| !expected.contains_key(place));
    wrong.or(extra).map(|(place, ty)| {
        let mine = found.get(place);
        format!("{:?} is {ty}, ANVL says {mine:?}", shown(source, *place))
    })
}

/// Rust sorts its mistakes by place and then by code. Of two that start together, the shorter
/// one is first.
fn another_first(first: &(String, Span), mistakes: &[&(&str, Span, &str)]) -> Option<String> {
    let mine = mistakes
        .iter()
        .min_by_key(|(code, place, _)| (*place, *code));
    let same = mine.is_some_and(|(code, place, _)| *code == first.0 && *place == first.1);
    (!same).then(|| format!("Rust says {first:?} first, ANVL {mine:?}"))
}

macro_rules! example {
    ($path:literal) => {
        include_str!(concat!("../../../../examples/basics/", $path))
    };
}

const SHAPES: (&str, &str) = ("shapes", example!("modules/shapes.anvl"));
const VAULT: (&str, &str) = ("vault", example!("modules/vault.anvl"));
const OFFSETS: (&str, &str) = ("offsets", example!("self_host_checks/offsets.anvl"));

/// The file to check comes first, then the others in any order.
fn joined(files: &[(&str, &str)]) -> String {
    let sources: Vec<_> = files.iter().map(|(_, source)| *source).collect();
    sources.join("\n")
}

#[test]
fn a_generic_value_and_a_parenthesized_call_keep_the_original_declaration() {
    let mut parts = modules();
    parts.push(ModuleSource {
        path: "types",
        bytes: TYPES,
    });
    let compiler = compile(
        b"use types::mistakes_of; fn main(src: text) -> text !{alloc, panic} { mistakes_of(src, 1) }",
        &parts,
    );
    let source = "module main; use lib::tag as get; fn hold<T>(take x: T) -> u8 !{} { let f: fn(T) -> u8 !{} =get; let y = f(x);(get)(Option::Some(take x)) }
fn main() -> u8 !{} { hold(1_u8) }
module lib; pub fn tag<T>(x: T) -> u8 !{} { 7 }";
    let output = run(&compiler, source, 0);
    assert!(output.starts_with("step 0 "), "{output}");
    // The alias refers to lib::tag. Neither f(x) nor Option::Some is a generic function use.
    let lines: Vec<_> = output.lines().skip(1).collect();
    assert_eq!(
        lines,
        [
            "flow - 92 95 41:hold 0 197:tag 0 same",
            "flow - 110 137 41:hold 0 197:tag 0 grows",
        ]
    );

    // The second call takes no type arguments. It must retain the first call's
    // substitution even when both calls share one postfix expression.
    let source = "module main;
fn seven() -> u8 !{} { 7 }
fn maker<T>(x: T) -> fn() -> u8 !{} !{} { seven }
fn chain<T>(take x: T) -> u8 !{} {
    let a = maker(x)();
    let b = (maker(x))();
    maker(Option::Some(take x))()
}
fn main() -> u8 !{} { chain(1_u8) }";
    let output = run(&compiler, source, 0);
    assert!(output.starts_with("step 0 "), "{output}");
    let lines: Vec<_> = output.lines().skip(1).collect();
    assert_eq!(
        lines,
        [
            "flow - 136 147 98:chain 0 48:maker 0 same",
            "flow - 162 170 98:chain 0 48:maker 0 same",
            "flow - 174 208 98:chain 0 48:maker 0 grows",
        ]
    );
}

#[test]
fn an_import_has_the_types_of_its_file() {
    let compiled = compiled();
    let generic = "module main; use lib::{size, zero}; fn main() -> u8 !{} { let a: Option<u8> = zero(); let g: fn(bool) -> u8 !{} = size; g(true) }";
    let lib = "module lib; pub fn size<T>(value: T) -> u8 !{} { 1 } pub fn count<T>(n: u32) -> u32 !{} { n }
        pub fn zero<T>() -> Option<T> !{} { Option::None }";
    let programs: [&[(&str, &str)]; 6] = [
        &[("main", generic), ("lib", lib)],
        &[("main", example!("modules/01_shapes.anvl")), SHAPES],
        &[
            ("main", example!("modules/02_generic.anvl")),
            ("pairs", example!("modules/pairs.anvl")),
        ],
        &[
            ("main", example!("modules/03_mutual_recursion.anvl")),
            ("even", example!("modules/even.anvl")),
            ("odd", example!("modules/odd.anvl")),
        ],
        &[("main", example!("modules/07_checked_value.anvl")), VAULT],
        &[
            ("main", example!("self_host_checks/05_import.anvl")),
            OFFSETS,
        ],
    ];
    let mut orders = Vec::new();
    for files in programs {
        for first in 0..files.len() {
            let mut files = files.to_vec();
            files.swap(0, first);
            orders.push(files);
        }
    }
    each(&orders, |files| {
        let output = run(&compiled, &joined(files), 0);
        assert_eq!(differs(files, &output), None);
    });
    // A file can pass on what it imports, under another name too.
    let files = [
        (
            "main",
            "module main; use b::{Size, twice as double}; fn main() -> Size !{panic} { double(4) }",
        ),
        (
            "b",
            "module b; pub use c::Length as Size; pub use c::twice; struct Size2 { a: u8, }",
        ),
        (
            "c",
            "module c; pub type Length = u16; pub fn twice(n: Length) -> Length !{panic} { n * 2 }",
        ),
    ];
    let found = described(files[0].1, &run(&compiled, &joined(&files), 0));
    assert_eq!(found, ["4: u16", "double(4): u16"]);
    // The first two answers are those of `expected.json`, with the place added by hand.
    let mistake = |files: &[(&str, &str)], expected: &str| {
        let output = run(&compiled, &joined(files), 0);
        let found = described(files[0].1, &output);
        assert!(found.iter().any(|line| line == expected), "{found:?}");
        assert_eq!(differs(files, &output), None);
    };
    mistake(
        &[
            ("main", example!("modules/08_forged_value_rejected.anvl")),
            VAULT,
        ],
        "N2005 Verified { level: 9_u32, user: 7_u32 }",
    );
    mistake(
        &[
            ("main", example!("modules/09_private_field_rejected.anvl")),
            VAULT,
        ],
        "N2005 .user",
    );
    mistake(
        &[
            ("main", example!("self_host_checks/05_import_reject.anvl")),
            OFFSETS,
        ],
        "T3001 initial",
    );
    // The type parameters of an imported function have to stand for something too.
    let open = "module main; use lib::count; fn main() -> u32 !{} { count(1) }";
    mistake(&[("main", open), ("lib", lib)], "T3004 count(1)");
    let other = "module main; use lib::size;
        fn main() -> u32 !{} { let g: fn(bool) -> bool !{} = size; 1 }";
    mistake(&[("main", other), ("lib", lib)], "T3001 size");
    let pattern = "module main; use vault::Verified;
        fn main(v: Verified) -> u32 !{} { match v { Verified { level } => level, } }";
    mistake(&[("main", pattern), VAULT], "N2005 Verified { level }");
    let value = "module main; use shapes::{Rect, area}; fn main() -> u32 !{} { let a = Rect; 1 }";
    mistake(&[("main", value), SHAPES], "N2001 Rect");
}

#[test]
fn an_interface_has_what_other_files_need() {
    let compiled = compile(INTERFACE, &modules());
    let source = "// The first comment.
module app::sizes;
use other::{Unit, scale as grow};

/// A size.
pub struct Size { pub wide: Unit, high: Hidden, again: Hidden, } // in pixels
struct Hidden { value: u32, }
enum Kind { Small, Large(u8), }
type Pair = (Size, Size);
pub const MOST: u32 = LEAST + 5;
const LEAST: u32 = 1;
pub fn area(take size: Size, inout count: u32) -> u32 !{alloc, panic}
    requires count > LEAST;
{ size.wide * size.high.value }
pub fn plain<T>(x: T) -> (T, Unit) { x }
fn helper() -> u32 !{} { grow(1) }
";
    let expected = "--
needs Size Unit Hidden
pub struct Size { pub wide: Unit, high: Hidden, again: Hidden, }
--
needs Hidden
struct Hidden { value: u32, }
--
needs Kind
enum Kind { Small, Large(u8), }
--
needs Pair Size
type Pair = (Size, Size);
--
needs MOST LEAST
pub const MOST: u32 = LEAST + 5;
--
needs LEAST
const LEAST: u32 = 1;
--
needs area Size
pub fn area(take size: Size, inout count: u32) -> u32 !{alloc, panic} { }
--
needs plain Unit
pub fn plain<T>(x: T) -> (T, Unit) { }
--
needs helper
fn helper() -> u32 !{} { }
";
    let shown = |source| run(&compiled, source, 0).replace('\u{1}', "--");
    assert_eq!(shown(source), expected);
    assert_eq!(shown("fn main( {"), "error 10");
}

/// Each file of the ANVL compiler and of its library, with what the driver gives it of the files
/// that it uses. Rust gets the files themselves.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn every_file_of_the_compiler_has_the_types_of_the_checker() {
    let others = modules!(
        "types",
        "declare",
        "resolve",
        "literals",
        "values",
        "interface",
        "outline",
        "program",
        "join"
    );
    // `recover` calls itself the main program.
    let named = [("vec", VEC), ("places", PLACES), ("main", RECOVER)];
    let library = named.map(|(path, bytes)| ModuleSource { path, bytes });
    let files: Vec<_> = modules().into_iter().chain(others).chain(library).collect();
    // The names of these files come from the command line. Two of them use each other, so
    // here each file starts with its own name.
    let named = |file: &ModuleSource<'static>| {
        let text = std::str::from_utf8(file.bytes).unwrap();
        let first = format!("module {};\n", file.path);
        let named = text.starts_with("module ");
        if named { text.into() } else { first + text }
    };
    let sources: Vec<String> = files.iter().map(named).collect();
    let paths = files.iter().map(|file| file.path);
    let named: Vec<_> = paths.zip(sources.iter().map(String::as_str)).collect();
    let inputs = Compiler::new().inputs(&named);
    let inputs = inputs.iter().map(|input| {
        // Without the line that says what each part is.
        let parts = input.split_terminator("\u{1}\n");
        let parts = parts.map(|part| part.split_once('\n').unwrap().1);
        parts.collect::<Vec<_>>().join("\n")
    });
    // The files that one file uses, and those that these use.
    let reached = |first: usize| {
        let mut found = vec![first];
        let mut next = 0;
        while let Some(&file) = found.get(next) {
            for line in sources[file].lines() {
                let path = line
                    .strip_prefix("use ")
                    .and_then(|path| path.split("::").next());
                let used = path.map(|path| files.iter().position(|file| file.path == path));
                let used = used.map(|used| used.expect("every import has its file"));
                found.extend(used.filter(|used| !found.contains(used)));
            }
            next += 1;
        }
        found
    };
    let answers = compiled_answers(&inputs.collect::<Vec<_>>());
    let numbered: Vec<_> = answers.iter().enumerate().collect();
    let compared = each(&numbered, |&(first, answer)| {
        let files: Vec<_> = reached(first).into_iter().map(|file| named[file]).collect();
        Some(format!("{}: {}", files[0].0, differs(&files, answer)?))
    });
    let wrong: Vec<_> = compared.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let lines: usize = answers.iter().map(|answer| answer.lines().count()).sum();
    assert!(lines > 20_000, "{lines}");
}

#[test]
fn what_cannot_fail_needs_no_effect() {
    let compiled = compiled();
    each(RIGHT_EFFECTS, |source| {
        let output = run(&compiled, source, 0);
        assert_eq!(differs(&[("main", source)], &output), None, "{source}");
        let found = described(source, &output);
        assert!(found.iter().all(|line| line.contains(": ")), "{found:?}");
    });
    each(EXACT, |(ty, value, certain)| {
        // The outcome is the same through a constant.
        let direct = format!("fn main() -> {ty} !{{}} {{ {value} }}");
        let output = run(&compiled, &direct, 0);
        let found = described(&direct, &output);
        let fails = found.iter().any(|line| line.starts_with("E5001 "));
        assert_eq!(fails, !certain, "{direct}: {found:?}");
        assert_eq!(differs(&[("main", &direct)], &output), None);
        let named = format!("const A: {ty} = {value}; fn main() -> {ty} !{{}} {{ A / 1 }}");
        let output = run(&compiled, &named, 0);
        assert_eq!(differs(&[("main", &named)], &output), None);
    });
}

#[test]
fn types_cost_grows_with_the_file() {
    let compiled = compiled();
    let costs = each(&[12, 24, 48], |&count| {
        let items = (0..count).map(|i| {
            format!(
                "struct S{i} {{ a: u32, b: Option<(u32, bool)>, }}
                fn use{i}<T>(a: S{i}, take b: T) -> u32 !{{alloc, panic}} {{
                    let d = text::clone(\"x\"); for i in 0..3_u32 {{ let e = text::clone(d); let f = take e; }};
                    let c = give{}((a.a, true)); match a.b {{ Option::Some((s, _)) => s + c, Option::None => 1, }} }}
                fn give{i}<T>(take b: T) -> u32 !{{}} {{ 1 }}
                fn next{i}(n: u32) -> u32 {{ next{}(n) }}\n",
                i / 2,
                (i + 1).min(count - 1)
            )
        });
        let source: String = items.collect();
        let (output, costs) = measure(&compiled, &source, 0, whole_source_limits());
        assert_eq!(differs(&[("main", &source)], &output), None);
        costs.transitions
    });
    for pair in costs.windows(2) {
        assert!(pair[1] * 10 <= pair[0] * 23, "{costs:?}");
    }
}

/// A program that gives many inputs to a function of a module, with the character U+0002
/// after each of them.
pub(super) fn many(module: &str, function: &str) -> String {
    format!(
        "use lexer::at;
use string_builder::{{builder_append, builder_append_owned, builder_finish, builder_new}};
use {module}::{function};

fn main(src: text) -> text !{{alloc, panic}} {{
    var out = builder_new();
    var from = 0_usize;
    for i in 0..text::scalar_count(src) {{
        if at(src, i) == '\\u{{2}}' {{
            let said = match text::slice(src, from, i) {{
                Option::Some(input) => {function}(input),
                Option::None => panic(\"an input has both ends\"),
            }};
            builder_append_owned(inout out, take said);
            builder_append(inout out, \"\\u{{2}}\");
            from = i + 1;
        }};
    }};
    builder_finish(take out)
}}
"
    )
}

/// What types.anvl says about each source, as compiled code.
fn compiled_answers(sources: &[String]) -> Vec<String> {
    let types = Native::new(&many("types", "types_of"));
    in_groups(&types, sources, 25_000)
}

/// What the program says about each source. One run gets as many of them as have this many
/// bytes together, because compiled code can ask for memory 65,536 times.
pub(super) fn in_groups(program: &Native, sources: &[String], most: usize) -> Vec<String> {
    let mut groups = vec![String::new()];
    for source in sources {
        if groups.last().unwrap().len() + source.len() > most {
            groups.push(String::new());
        }
        let group = groups.last_mut().unwrap();
        group.push_str(source);
        group.push('\u{2}');
    }
    let mut answers = Vec::new();
    for answered in program.run(&groups) {
        let mut parts: Vec<_> = answered.split('\u{2}').map(String::from).collect();
        parts.pop();
        answers.append(&mut parts);
    }
    assert_eq!(answers.len(), sources.len());
    answers
}

fn sources_in(directory: &Path, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources_in(&path, found);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "anvl")
        {
            let source = fs::read_to_string(&path).unwrap();
            found.push((path.display().to_string().replace('\\', "/"), source));
        }
    }
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn every_example_has_the_types_of_the_checker() {
    let mut files = Vec::new();
    sources_in(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples"),
        &mut files,
    );
    // The programs with imports have their own tests. To list every type of the kernel takes more
    // memory than a run can ask for, so the test about deep code checks it.
    files.retain(|(path, source)| {
        !source.lines().any(|line| line.starts_with("use "))
            && !path.ends_with("log-analysis/kernel.anvl")
    });
    files.sort();
    let sources: Vec<_> = files.iter().map(|(_, source)| source.clone()).collect();
    assert!(sources.len() > 600, "{}", sources.len());
    let answers = compiled_answers(&sources);
    let compared: Vec<_> = std::iter::zip(&files, &answers).collect();
    let compared = each(&compared, |((path, source), answer)| {
        // On its own, the Rust checker takes a deeper tree than the compiler.
        let known = path.ends_with("app_feedback/reports/deep_value.anvl");
        let wrong = differs(&[("main", source)], answer).filter(|_| !known);
        wrong.map(|wrong| format!("{path}: {wrong}"))
    });
    let wrong: Vec<_> = compared.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Put something else in the place of each expression and of each list of effects, take
/// away each `take` and `inout`, and put a `take` before each variable. Both checkers must find the same mistake first, or
/// nothing if the program is still right.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn every_wrong_value_is_found() {
    let mut changed = Vec::new();
    let types = |source| match checker::types(&[("main", source)]) {
        Some(Checked::Accepted((types, _))) => types.into_keys(),
        _ => panic!("the program itself is right: {source}"),
    };
    for source in [LOOPS, GUARDS, BOXES, ENSURES, STEPS] {
        for word in ["take ", "inout "] {
            let found = source.match_indices(word);
            changed.extend(found.map(|(at, _)| {
                let rest = &source[at + word.len()..];
                format!("{}{rest}", &source[..at])
            }));
        }
        // Every other clause in the place of each one.
        for (at, _) in source.match_indices("!{") {
            let rest = &source[at + source[at..].find('}').unwrap() + 1..];
            for clause in ["", "!{}", "!{alloc}", "!{panic}", "!{alloc, panic}"] {
                changed.push(format!("{}{clause}{rest}", &source[..at]));
            }
        }
        let is_name = |name: &str| name.chars().all(|c| c.is_alphanumeric() || c == '_');
        let names = types(source).filter(|place| is_name(shown(source, *place)));
        changed.extend(names.map(|(start, _)| {
            let rest = source[start..].trim_start();
            format!("{} take {rest}", &source[..start])
        }));
    }
    for source in [RECORDS, NUMBERS, GENERICS, CONTROL] {
        for (start, end) in types(source) {
            for other in ["true", "5_u8", "\"x\"", "nobody", "Option::None"] {
                changed.push(format!("{} {other}{}", &source[..start], &source[end..]));
            }
        }
    }
    assert!(changed.len() > 500, "{}", changed.len());
    let answers = compiled_answers(&changed);
    let compared: Vec<_> = std::iter::zip(&changed, &answers).collect();
    let compared = each(&compared, |(source, answer)| {
        let wrong = differs(&[("main", source)], answer)?;
        Some(format!("{wrong}\n{source}"))
    });
    let wrong: Vec<_> = compared.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
