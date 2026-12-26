//! The type of each expression: types.anvl against hand-worked answers, against the
//! acceptance pairs, and against the Rust checker on every example without imports.
use super::bootstrap_names::checker::{self, Checked};
use super::{
    BUILDER, LEXER, NAMES, NFC, PARSER, TARGET, budget, measure, run, whole_source_limits,
};
use anvl_elaborate::{Compilation, ModuleSource, compile_modules_for_process_exit_with_workers};
use anvl_native::shared::{
    self,
    native::{Optimization, Options},
};
use anvl_runtime::{MachineInput, MachineLimits, Outcome, RuntimeValue, ValidatedValue};
use anvl_type::{CanonicalType, PrimitiveType};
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
const PARTS: [ModuleSource; 8] = modules!(
    "tables", "written", "check", "members", "patterns", "contents", "coverage", "growth"
);

fn modules() -> Vec<ModuleSource<'static>> {
    let names = ModuleSource {
        path: "names",
        bytes: NAMES,
    };
    let front = [names, PARSER, LEXER, NFC, BUILDER];
    front.into_iter().chain(PARTS).collect()
}

fn compiled() -> Compilation<()> {
    compile(TYPES, &modules())
}

fn compile(main: &[u8], modules: &[ModuleSource<'static>]) -> Compilation<()> {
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

type Span = (usize, usize);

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
fn shown(source: &str, (start, end): Span) -> &str {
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
    ("type A = B; type B = A; fn main() -> u32 !{} { 1 }", "T3001 A"),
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
    // This takes a value apart, and only `match` can do that yet.
    (
        "fn main() -> u32 !{} { let (a, b) = (1, 2); 3 }",
        "CLI0001 (a, b)",
    ),
];

#[test]
fn mistakes_are_found_where_they_are() {
    let compiled = compiled();
    for (source, expected) in WRONG {
        let found = described(source, &run(&compiled, source, 0));
        let wrong = found
            .iter()
            .filter(|line| !line.contains(": ") || line.starts_with(expected));
        let wrong: Vec<_> = wrong.collect();
        assert_eq!(wrong, [expected], "{source}: {found:?}");
        // The Rust compiler says the same, but it names a whole item instead of its place.
        // It has no place for `_` yet, and refuses `let (a, b)` in a later step.
        let theirs = match checker::types(&[("main", source)]) {
            Some(Checked::Refused(theirs)) => theirs,
            _ => Vec::new(),
        };
        let Some((theirs, place)) = theirs.first() else {
            let known = expected.starts_with("CLI") || source.contains(": _");
            assert!(known, "{source}");
            continue;
        };
        let (code, _) = expected.split_once(' ').unwrap();
        assert_eq!(theirs, code, "{source}");
        let place = shown(source, *place);
        assert!(
            place.is_empty() || expected.ends_with(place),
            "{source}: {place}"
        );
    }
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
        (pair!("06_case"), "N2001 Delim::End"),
    ] {
        assert_eq!(differs(right, &run(&compiled, right, 0)), None);
        let found = described(wrong, &run(&compiled, wrong, 0));
        let mistakes = found.iter().filter(|line| line.as_str() == expected);
        assert_eq!(mistakes.count(), 1, "{found:?}");
        assert_eq!(differs(wrong, &run(&compiled, wrong, 0)), None);
    }
}

/// These need who owns a value, what a function does, or constant values.
fn is_later(code: &str) -> bool {
    matches!(code, "N2002" | "N2004" | "N2006" | "C6001") || code.starts_with(['O', 'E', 'K'])
}

/// What the ANVL and the Rust checker do not agree on.
fn differs(source: &str, output: &str) -> Option<String> {
    let Some(theirs) = checker::types(&[("main", source)]) else {
        return (!output.starts_with("error ")).then(|| "only Rust refuses the syntax".into());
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
        Checked::Refused(theirs) => {
            let first = theirs.iter().filter(|(code, _)| !is_later(code));
            let first = first.min_by_key(|(_, (start, end))| (*start, usize::MAX - end))?;
            let same = |mine: &&&(&str, Span, &str)| {
                mine.0 == first.0 && (first.1 == (0, 0) || mine.1 == first.1)
            };
            let found = mistakes.iter().any(|mine| same(&mine));
            return (!found).then(|| format!("Rust says {first:?}, ANVL {mistakes:?}"));
        }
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

#[test]
fn types_cost_grows_with_the_file() {
    let compiled = compiled();
    let costs = [20, 40, 80].map(|count| {
        let items = (0..count).map(|i| {
            format!(
                "struct S{i} {{ a: u32, b: Option<(u32, bool)>, }} fn f{i}<T>(a: S{i}, take b: T) -> u32 !{{panic}} {{
                    let c = f{}(a, (a.a, true)); match a.b {{ Option::Some((s, _)) => s + c, Option::None => 1, }} }}\n",
                i / 2
            )
        });
        let source: String = items.collect();
        let (output, costs) = measure(&compiled, &source, 0, whole_source_limits());
        assert!(output.lines().count() > count * 10);
        costs.transitions
    });
    for pair in costs.windows(2) {
        assert!(pair[1] * 10 <= pair[0] * 23, "{costs:?}");
    }
}

/// Check many files in one run, with the character U+0001 after each.
const MANY: &[u8] = b"use lexer::at;
use string_builder::{builder_append, builder_append_owned, builder_finish, builder_new};
use types::types_of;

fn main(src: text) -> text !{alloc, panic} {
    var out = builder_new();
    var from = 0_usize;
    for i in 0..text::scalar_count(src) {
        if at(src, i) == '\\u{1}' {
            let said = match text::slice(src, from, i) {
                Option::Some(file) => types_of(file),
                Option::None => panic(\"a file has both ends\"),
            };
            builder_append_owned(inout out, take said);
            builder_append(inout out, \"\\u{1}\");
            from = i + 1;
        };
    };
    builder_finish(take out)
}
";

/// What types.anvl says about each source, as compiled code.
fn compiled_answers(sources: &[String]) -> Vec<String> {
    let types = ModuleSource {
        path: "types",
        bytes: TYPES,
    };
    let modules: Vec<_> = modules().into_iter().chain([types]).collect();
    let compiled = compile(MANY, &modules);
    let target = if cfg!(windows) {
        shared::Target::WindowsX64V2
    } else {
        shared::Target::LinuxX64V2
    };
    let workers = NonZeroUsize::new(4).unwrap();
    let limits = shared::Limits::default();
    let lowered = shared::lower_and_verify(&compiled.program, target, limits, workers).unwrap();
    let options = Options {
        workers,
        optimization: Optimization::None,
        ..Options::default()
    };
    let artifact = shared::native::compile(&lowered, &options).unwrap();
    let linked = artifact.link(workers).unwrap();
    // A compiled run can ask for memory 65,536 times. Each line takes about 14.
    let mut inputs = vec![String::new()];
    for source in sources {
        if inputs.last().unwrap().len() + source.len() > 25_000 {
            inputs.push(String::new());
        }
        let input = inputs.last_mut().unwrap();
        input.push_str(source);
        input.push('\u{1}');
    }
    let mut answers = Vec::new();
    for source in &inputs {
        let execution = linked.execute_ordinary(&input(&compiled, source)).unwrap();
        let outcome = execution.observation.outcome();
        let Some(Outcome::Return(RuntimeValue::Text(answered))) = outcome else {
            panic!("{outcome:?}");
        };
        let mut parts: Vec<_> = answered.split('\u{1}').map(String::from).collect();
        parts.pop();
        answers.append(&mut parts);
    }
    assert_eq!(answers.len(), sources.len());
    answers
}

fn input(compiled: &Compilation<()>, source: &str) -> MachineInput {
    let context = compiled.program.nominal_context().unwrap();
    let entry = compiled.program.entry();
    let source = RuntimeValue::Text(source.into());
    let mut budget = budget();
    let source = ValidatedValue::from_untyped(
        source,
        CanonicalType::Primitive(PrimitiveType::Text),
        context.clone(),
        TARGET,
        &mut budget,
    );
    let limits = MachineLimits::generous();
    let arguments = vec![source.unwrap()];
    MachineInput::from_typed(
        arguments,
        [],
        [],
        limits,
        context,
        entry,
        TARGET,
        &mut budget,
    )
    .unwrap()
    .with_sufficient_resources()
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
    // What an import brings in is not known yet.
    files.retain(|(_, source)| !source.lines().any(|line| line.starts_with("use ")));
    files.sort();
    let sources: Vec<_> = files.iter().map(|(_, source)| source.clone()).collect();
    assert!(sources.len() > 600, "{}", sources.len());
    let answers = compiled_answers(&sources);
    let compared = std::iter::zip(&files, &answers);
    let compared = compared.filter_map(|((path, source), answer)| {
        // The Rust checker does not know the names in the pattern of a `let`, and the
        // ANVL parser stops at 24 levels.
        let known = path.ends_with("app_feedback/reports/let_tuple.anvl")
            || path.ends_with("log-analysis/kernel.anvl");
        let wrong = differs(source, answer).filter(|_| !known);
        wrong.map(|wrong| format!("{path}: {wrong}"))
    });
    let wrong: Vec<_> = compared.collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Put something else in the place of each expression. Both checkers must find the same
/// mistake first, or nothing if the program is still right.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn every_wrong_value_is_found() {
    let mut changed = Vec::new();
    for source in [RECORDS, NUMBERS, GENERICS, CONTROL] {
        let Some(Checked::Accepted((types, _))) = checker::types(&[("main", source)]) else {
            panic!("the program itself is right");
        };
        for (start, end) in types.into_keys() {
            for other in ["true", "5_u8", "\"x\"", "nobody", "Option::None"] {
                changed.push(format!("{} {other}{}", &source[..start], &source[end..]));
            }
        }
    }
    assert!(changed.len() > 500, "{}", changed.len());
    let answers = compiled_answers(&changed);
    let compared = std::iter::zip(&changed, &answers);
    let wrong: Vec<_> = compared
        .filter_map(|(source, answer)| Some(format!("{}\n{source}", differs(source, answer)?)))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
