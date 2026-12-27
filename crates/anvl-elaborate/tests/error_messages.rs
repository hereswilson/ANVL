//! What a reader is told about one mistake. `^` marks the place to report.
use anvl_elaborate::{CompilationDiagnostic, ModuleSource, compile_modules_for_check_with_workers};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;

const LIB: &[u8] = b"module lib; pub fn f() -> i64 !{} { 1 } fn hidden() -> i64 { 1 }
pub struct Q { pub x: i64, } pub enum G { On, Off, } pub const N: i64 = 7;";

/// Everything that every program here can use.
const DECLARED: &str = "
struct P { x: i64, n: text, }
enum E { Ready, Busy(i64), Box { w: i64, h: i64, }, }
fn add(a: i64, b: i64) -> i64 !{panic} { a + b }
fn move_on(take t: text) -> i64 !{} { 1 }
fn change(inout t: text) !{} { t = \"x\"; }
fn maybe() -> Option<i64> !{} { Option::Some(1) }
fn p() -> P !{} { P { x: 1, n: \"a\" } }
fn main() -> i64 !{} { 1 }
";

fn compile(source: &str) -> Result<(), Option<CompilationDiagnostic>> {
    let mut issue = None;
    let result = compile_modules_for_check_with_workers(
        source.as_bytes(),
        &[ModuleSource {
            path: "lib",
            bytes: LIB,
        }],
        TargetPointerWidth::W64,
        &mut AdmissionBudget::new(AdmissionLimits::new(1_000_000, 100_000, 256).unwrap()),
        &mut issue,
        NonZeroUsize::MIN,
    );
    result.map(|_| ()).map_err(|_| issue)
}

fn check(program: &str, message: &str) {
    let place = program.find('^').expect("a marked place");
    let source = format!("module main; {}{DECLARED}", program.replacen('^', "", 1));
    let place = place + "module main; ".len();
    let issue = compile(&source).expect_err(program).expect(program);
    assert_eq!(
        format!("{}: {}", issue.code, issue.message),
        message,
        "{program}"
    );
    // An offset can lie in the blank before the text it marks.
    let blank = source[issue.offset..].len() - source[issue.offset..].trim_start().len();
    assert_eq!(
        (issue.file, issue.offset + blank),
        (0, place),
        "{program}: {}",
        &source[issue.offset..]
    );
}

#[test]
fn an_open_type_and_a_built_in_value_have_a_line() {
    let message = "T3001: Only a variable can leave its type open. Write the type here.";
    for program in [
        "fn f(n: ^_) -> i64 { 1 }",
        "fn f(n: i64) -> ^_ { 1 }",
        "fn f(n: Option<^_>) -> i64 { 1 }",
        "struct Q { x: ^_, }",
        "enum F { A(i64, ^_), }",
        "type T = (i64, ^_);",
        "const N: ^_ = 5_i64;",
        "const N: Option<^_> = Option::None;",
    ] {
        check(program, message);
    }
    check(
        "fn g(store: fn(take i64) -> Box<i64> !{alloc}) -> i64 { 1 } fn f() -> i64 { g(^box) }",
        "CLI0001: This function cannot be used as a value for now. Write a function that calls it.",
    );
    check(
        "fn g(open: fn(take Box<i64>) -> i64 !{}) -> i64 { 1 } fn f() -> i64 { g(^unbox) }",
        "CLI0001: This function cannot be used as a value for now. Write a function that calls it.",
    );
}

/// Which of several places the error names does not depend on the names of the functions.
#[test]
fn a_missing_effect_is_shown_where_it_is_needed_first() {
    let functions = "fn a() -> i64 !{panic} { 1 } fn b() -> i64 !{panic} { 2 } fn c() -> i64 { a() } fn d() -> i64 !{panic, alloc} { 4 }";
    let message = "E5001: This needs `panic`, which is missing from the function's `!{...}`.";
    for body in [
        "let x = 1; let y = ^a(); let z = b(); let w = c(); let v = a(); 1",
        "let x = 1; let y = ^b(); let z = c(); let w = a(); let v = b(); 1",
        "let x = 1; let y = ^c(); let z = b(); let w = a(); let v = c(); 1",
        // Before an operator of its own, and after one.
        "let x = ^a(); let y = n + 1; 1",
        "let x = ^n + 1; let y = a(); 1",
        // `a()` is checked first here, because it decides the type.
        "let x = ^1 + a(); let y = b(); 1",
        "if n == 1 { ^b() } else { a() }",
    ] {
        let program = format!("{functions} fn f(n: i64) -> i64 !{{}} {{ {body} }}");
        check(&program, message);
    }
    let program = format!("{functions} fn f(n: i64) -> i64 !{{panic}} {{ let x = a(); ^d() }}");
    let message = "E5001: This needs `alloc`, which is missing from the function's `!{...}`.";
    check(&program, message);
}

/// The names of the types change nothing.
#[test]
fn of_types_that_only_grow_the_later_one_has_the_error() {
    for (first, second) in [("Left", "Right"), ("Right", "Left")] {
        for (one, other) in [("(X, X)", "X"), ("X", "(X, X)")] {
            let types = format!(
                "struct {first}<X> {{ f: Option<Box<{second}<{one}>>>, }}
                struct ^{second}<X> {{ f: Option<Box<{first}<{other}>>>, }}"
            );
            check(
                &types,
                "T3008: A generic instantiation cycle grows a type argument; reported at the use closing the cycle, including in uncalled definitions.",
            );
        }
    }
}

/// Declarations that need each other are all wrong. The first one is shown, whatever they are
/// called, and in its place among other mistakes.
#[test]
fn a_circle_is_shown_where_it_starts() {
    for (one, other) in [("Left", "Right"), ("Right", "Left")] {
        for (circle, message) in [
            (
                format!("struct ^{one} {{ f: {other}, }} struct {other} {{ f: {one}, }}"),
                "T3006: Nominal storage recursion does not cross `Box<T>`.",
            ),
            (
                format!("type ^{one} = {other}; type {other} = {one};"),
                "T3001: Type alias cycle has no finite expansion.",
            ),
            (
                format!("const ^{one}: i64 = {other}; const {other}: i64 = {one};"),
                "K6102: Constant dependency graph contains a cycle.",
            ),
        ] {
            check(&circle, message);
        }
        let constants = format!("const {one}: i64 = {other}; const {other}: i64 = {one};");
        check(
            &format!("fn f() -> i64 {{ ^true }} {constants}"),
            "T3001: Expected `i64`, found `bool`.",
        );
        check(
            &format!(
                "{} fn f() -> i64 {{ true }}",
                constants.replacen("const ", "const ^", 1)
            ),
            "K6102: Constant dependency graph contains a cycle.",
        );
    }
}

#[test]
fn unknown_names_come_with_the_nearest_one_or_where_to_find_it() {
    for (program, message) in [
        (
            "fn f() -> i64 { let count = 1_i64; ^cuont }",
            "N2001: Nothing here is named `cuont`. Did you mean `count`?",
        ),
        (
            "fn f() -> i64 { ^ad(1, 2) }",
            "N2001: Nothing here is named `ad`. Did you mean `add`?",
        ),
        (
            "fn f() -> i64 { ^zebra }",
            "N2001: Nothing here is named `zebra`.",
        ),
        // One letter out of one is another name, not a slip.
        (
            "fn f(a: i64) -> i64 { ^b }",
            "N2001: Nothing here is named `b`.",
        ),
        (
            "const LIMIT: i64 = 4; const NEXT: i64 = ^LIMTI + 1;",
            "N2001: Nothing here is named `LIMTI`. Did you mean `LIMIT`?",
        ),
        (
            "fn f(a: ^Strng) -> i64 { 1 }",
            "N2001: Nothing here is named `Strng`.",
        ),
        (
            "fn f(a: ^String) -> i64 { 1 }",
            "N2001: Nothing here is named `String`. Did you mean `text`?",
        ),
        (
            "fn f(a: ^Optoin<i64>) -> i64 { 1 }",
            "N2001: Nothing here is named `Optoin`. Did you mean `Option`?",
        ),
        (
            "fn f() -> i64 { let q = ^Point { x: 1 }; 1 }",
            "N2001: Nothing here is named `Point`.",
        ),
        (
            "fn f(e: E) -> i64 { match e { ^D::Ready => 1, _ => 2, } }",
            "N2001: Nothing here is named `D`.",
        ),
        (
            "fn f() -> usize { ^text::length(\"a\") }",
            "N2001: `text` has no `length`. It has `byte_len`, `clone`, `concat`, `from_char`, `scalar_at`, `scalar_count`, `slice`, `try_clone` and `try_concat`.",
        ),
        (
            "fn f() -> usize { ^text::byte_length(\"a\") }",
            "N2001: `text` has no `byte_length`. Did you mean `byte_len`?",
        ),
        (
            "fn f() -> i64 { ^i64::max }",
            "N2001: `i64` has no `max`. Did you mean `MAX`?",
        ),
        (
            "fn f(n: i64) -> u8 { ^u8::from(n) }",
            "N2001: `u8` has no `from`. It has `MIN`, `MAX`, `checked_from`, `wrapping_from`, `saturating_from`, `trunc_from`, `round_from`, `floor_from` and `ceil_from`.",
        ),
        (
            "fn f() -> i64 { let q = ^P::new(1); 1 }",
            "N2001: `P` has no `new`. In ANVL a function does not belong to a type, so call it by its own name.",
        ),
        (
            "fn g(a: ^Vec<i64>) -> i64 { 1 }",
            "N2001: `Vec` is in ANVL's library. Add `--std` to use it.",
        ),
        (
            "fn g() -> i64 { let v = ^vec_new(); 1 }",
            "N2001: `vec_new` is in ANVL's library. Add `--std` to use it.",
        ),
        (
            "fn g() -> i64 { ^f() }",
            "N2001: `f` is in the module `lib`. Import it with `use lib::f;`.",
        ),
        // A private name of another file does not explain a slip here.
        (
            "fn g() -> i64 { ^hidden() }",
            "N2001: Nothing here is named `hidden`.",
        ),
        (
            "fn g() -> i64 { ^lib::f() }",
            "N2001: `f` is in the module `lib`. Import it with `use lib::f;`.",
        ),
        (
            "fn g() -> i64 { ^lib::hidden() }",
            "N2001: `hidden` is private to the module `lib`.",
        ),
    ] {
        check(program, message);
    }
    // The search for a near name ends early for a name that nobody types.
    let long = "a".repeat(5000);
    check(
        &format!("fn f() -> i64 {{ let b{long} = 1; ^{long} }}"),
        &format!("N2001: Nothing here is named `{long}`."),
    );
}

/// Whatever stood in front of a name was once ignored, so `lib::f()` called the
/// `f` of the file itself.
#[test]
fn a_path_leads_to_the_name_or_is_refused() {
    for (program, message) in [
        (
            "fn f() -> i64 { let n = 1_i64; ^zebra::n }",
            "N2001: Nothing here is named `zebra::n`. Did you mean `n`?",
        ),
        // A local variable belongs to no module.
        (
            "fn f() -> i64 { let n = 1_i64; ^main::n }",
            "N2001: Nothing here is named `main::n`. Did you mean `n`?",
        ),
        (
            "fn g() -> i64 { ^zebra::add(1, 2) }",
            "N2001: Nothing here is named `zebra::add`. Did you mean `add`?",
        ),
        (
            "fn g() -> i64 { let h = ^zebra::p; 1 }",
            "N2001: Nothing here is named `zebra::p`. Did you mean `p`?",
        ),
        (
            "fn f() -> i64 { 2 } fn g() -> i64 { ^lib::f() }",
            "N2001: `f` is in the module `lib`. Import it with `use lib::f;`.",
        ),
        (
            "use lib::f as other; fn f() -> i64 { 2 } fn g() -> i64 { ^lib::f() }",
            "N2001: `f` is in the module `lib`. Import it with `use lib::f;`.",
        ),
        // `other` is the name here, not the one in `lib`.
        (
            "use lib::f as other; fn g() -> i64 { ^lib::other() }",
            "N2001: Nothing here is named `lib::other`. Did you mean `other`?",
        ),
        (
            "fn g() -> i64 { let q = ^zebra::P { x: 1, n: \"a\" }; 1 }",
            "N2001: Nothing here is named `zebra::P`. Did you mean `P`?",
        ),
        (
            "fn g() -> E { ^zebra::E::Ready }",
            "N2001: Nothing here is named `zebra::E::Ready`.",
        ),
        (
            "struct S { x: i64, } const C: S = ^zebra::S { x: 1 };",
            "N2001: Nothing here is named `zebra::S`. Did you mean `S`?",
        ),
        (
            "const C: E = ^zebra::E::Ready;",
            "N2001: Nothing here is named `zebra::E::Ready`.",
        ),
        (
            "const N: i64 = 4; fn g() -> i64 { ^lib::N }",
            "N2001: `N` is in the module `lib`. Import it with `use lib::N;`.",
        ),
        (
            "const N: i64 = 4; const M: i64 = ^zebra::N;",
            "N2001: Nothing here is named `zebra::N`.",
        ),
        (
            "fn g(q: ^zebra::P) -> i64 { 1 }",
            "N2001: Nothing here is named `zebra::P`. Did you mean `P`?",
        ),
        (
            "fn g(q: ^zebra::Option<i64>) -> i64 { 1 }",
            "N2001: Nothing here is named `zebra::Option`. Did you mean `Option`?",
        ),
        (
            "struct Q { p: P, } fn g(q: ^lib::Q) -> i64 { 1 }",
            "N2001: `Q` is in the module `lib`. Import it with `use lib::Q;`.",
        ),
        (
            "fn g() -> i64 { let q: ^zebra::P = p(); 1 }",
            "N2001: Nothing here is named `zebra::P`. Did you mean `P`?",
        ),
        (
            "fn g(e: E) -> i64 { match e { ^zebra::E::Ready => 1, _ => 2, } }",
            "N2001: Nothing here is named `zebra::E`. Did you mean `E`?",
        ),
        (
            "fn g(e: E) -> i64 { match e { ^zebra::E::Box { w, h } => w, _ => 2, } }",
            "N2001: Nothing here is named `zebra::E`. Did you mean `E`?",
        ),
        (
            "fn g(q: P) -> i64 { match q { ^zebra::P { x, .. } => x, } }",
            "N2001: Nothing here is named `zebra::P`. Did you mean `P`?",
        ),
        (
            "fn g(q: Option<i64>) -> i64 { match q { ^zebra::Option::None => 1, _ => 2, } }",
            "N2001: Nothing here is named `zebra::Option`. Did you mean `Option`?",
        ),
    ] {
        check(program, message);
    }
    // The path of this file, and the one in the `use`, lead to the name.
    for program in [
        "fn g() -> i64 !{panic} { main::add(1, 2) }",
        "fn g() -> i64 { let h = main::maybe; 1 }",
        "const N: i64 = 4; const M: i64 = main::N; fn g() -> i64 { main::M }",
        "fn g(q: main::P, r: Option<main::E>) -> i64 { 1 }",
        "fn g(e: E) -> i64 { match e { main::E::Ready => 1, main::E::Box { w, .. } => w, _ => 2, } }",
        "fn g(q: P) -> i64 { match q { main::P { x, .. } => x, } }",
        "fn g() -> i64 { let q = main::P { x: 1, n: \"a\" }; q.x }",
        "fn g() -> E { main::E::Ready } fn h() -> E { main::E::Busy(2) } fn i() -> E { main::E::Box { w: 1, h: 2 } }",
        "struct S { x: i64, } const C: S = main::S { x: 1 }; const D: E = main::E::Box { h: 1, w: 2 }; const F: E = main::E::Busy(1);",
        "use lib::{Q, G}; fn g() -> lib::Q { lib::Q { x: 1 } } fn h() -> G { lib::G::On }",
        "use lib::f; fn g() -> i64 { lib::f() }",
        "use lib::{f, N, Q, G}; fn g(q: lib::Q, h: lib::G) -> i64 !{panic} { match h { lib::G::On => q.x + lib::f(), lib::G::Off => lib::N, } }",
        "use lib::N; const M: i64 = lib::N;",
        "use lib::Q as R; fn g(q: R) -> i64 { q.x }",
    ] {
        let source = format!("module main; {program}{DECLARED}");
        let result = compile(&source);
        assert!(result.is_ok(), "{program}: {:?}", result.unwrap_err());
    }
}

#[test]
fn records_and_cases_say_which_part_is_wrong() {
    for (program, message) in [
        (
            "fn f(q: P) -> i64 { q^.y }",
            "T3001: `P` has no field `y`. It has `x` and `n`.",
        ),
        (
            "struct User { name: i64, } fn f(u: User) -> i64 { u^.nmae }",
            "T3001: `User` has no field `nmae`. Did you mean `name`?",
        ),
        (
            "fn f(q: i64) -> i64 { q^.y }",
            "T3001: `i64` has no field `y`.",
        ),
        (
            "fn f(q: text) -> usize { q^.len() }",
            "T3001: `text` has no field `len`, and ANVL has no methods. Call a function with the value instead.",
        ),
        ("fn f() -> P { ^P { x: 1 } }", "T3001: `P` also has `n`."),
        (
            "fn f() -> P { P { x: 1, ^nn: \"a\" } }",
            "T3001: `P` has no field `nn`. Did you mean `n`?",
        ),
        (
            "fn f() -> P { P { x: 1, ^x: 2, n: \"a\" } }",
            "T3001: `x` is given twice.",
        ),
        (
            "fn f(q: P) -> i64 { match q { ^P { x } => x, } }",
            "T3001: `P` also has `n`. End the pattern with `..` to skip the rest.",
        ),
        (
            "fn f(q: P) -> i64 { match q { P { ^y, .. } => 1, } }",
            "T3001: `P` has no field `y`. It has `x` and `n`.",
        ),
        (
            "fn f(q: P) -> i64 { match q { P { x, ^x, .. } => 1, } }",
            "T3001: `x` is given twice.",
        ),
        (
            "fn f() -> i64 { let e = ^E::Raedy; 1 }",
            "N2001: `E` has no case `Raedy`. Did you mean `Ready`?",
        ),
        (
            "fn f(e: E) -> i64 { match e { ^E::Asleep => 1, _ => 2, } }",
            "N2001: `E` has no case `Asleep`. It has `Ready`, `Busy` and `Box`.",
        ),
        (
            "fn f() -> i64 { let e = ^E::Busy; 1 }",
            "T3001: This case holds 1 value, and none is given here.",
        ),
        (
            "fn f() -> i64 { let e = ^E::Busy(1, 2); 1 }",
            "T3001: This case holds 1 value, and 2 are given here.",
        ),
        (
            "fn f() -> i64 { let e = ^E::Ready(1); 1 }",
            "T3001: This case holds no values, and 1 is given here.",
        ),
        (
            "fn f(e: E) -> i64 { match e { ^E::Busy => 1, _ => 2, } }",
            "T3001: This case holds 1 value, and none is given here.",
        ),
        (
            "fn f() -> i64 { let e = ^E::Box(1, 2); 1 }",
            "T3001: This case has named fields. Write them in braces, as in `Shape::Box { width: 1 }`.",
        ),
        (
            "fn f(e: E) -> i64 { match e { ^E::Busy { w } => 1, _ => 2, } }",
            "N2001: This case has no named fields. Write its values in parentheses, as in `Shape::Round(1)`, or nothing if it has none.",
        ),
        (
            "fn f(e: E) -> i64 { match e { ^E::Box(w) => 1, _ => 2, } }",
            "T3001: This case has named fields. Write them in braces, as in `Shape::Box { width: 1 }`.",
        ),
        (
            "fn f(e: E) -> i64 { match e { ^Option::None => 1, _ => 2, } }",
            "T3001: Expected `E`, found `Option`.",
        ),
        (
            "fn f(n: i64) -> i64 { match n { ^E::Ready => 1, _ => 2, } }",
            "T3001: Expected `i64` here.",
        ),
        (
            "fn f(e: E) -> i64 { ^match e { E::Ready => 1, E::Busy(n) => n, } }",
            "T3020: This match does not handle every possible value. Missing case: E::Box { .. }",
        ),
    ] {
        check(program, message);
    }
}

#[test]
fn a_wrong_target_of_a_change_says_what_is_wrong() {
    for (program, message) in [
        (
            "fn f() { ^count = 2; }",
            "N2001: Nothing here is named `count`.",
        ),
        (
            "fn f() { ^count.x = 2; }",
            "N2001: Nothing here is named `count`.",
        ),
        (
            "fn f() { ^count[0] = 2; }",
            "N2001: Nothing here is named `count`.",
        ),
        (
            "fn f() { ^count = total; }",
            "N2001: Nothing here is named `count`.",
        ),
        (
            "struct S { a: i64, } fn f(take s: S) -> i64 { var r = take s; r.^b = 2; r.a }",
            "T3001: `S` has no field `b`. It has `a`.",
        ),
        (
            "struct S { a: [i64; 2], } fn f(take s: S) -> i64 { var r = take s; r.a[0].^b = 2; 1 }",
            "T3001: `i64` has no field `b`.",
        ),
        (
            "fn f() -> i64 { var n = 1_i64; n[^0] = 2; n }",
            "T3001: Only an array has numbered elements, and this is `i64`.",
        ),
        (
            "fn f(q: i64) -> i64 { q^[0] }",
            "T3001: Only an array has numbered elements, and this is `i64`.",
        ),
        (
            "fn f(q: text) -> i64 { let c = q^[0]; 1 }",
            "T3001: Only an array has numbered elements, and this is `text`. `text::scalar_at` gives one of its characters.",
        ),
        // These exist, but they are no variables.
        (
            "const N: i64 = 4; fn f() { ^N = 2; }",
            "O4007: `N` cannot be changed, because it is not a `var`. Declare it as one, or put its value into one.",
        ),
        (
            "fn f() { ^box = 2; }",
            "O4007: `box` cannot be changed, because it is not a `var`. Declare it as one, or put its value into one.",
        ),
    ] {
        check(program, message);
    }
}

#[test]
fn a_name_that_is_no_type_or_another_kind_of_type_says_so() {
    for (program, message) in [
        (
            "fn f(q: ^add) {}",
            "T3001: `add` is a function, not a type.",
        ),
        (
            "const N: i64 = 4; struct S { q: [^N; 2], }",
            "T3001: `N` is a constant, not a type.",
        ),
        (
            "use lib::f; fn g(q: ^f) {}",
            "T3001: `f` is a function, not a type.",
        ),
        (
            "fn f(q: ^Option) {}",
            "T3001: `Option` takes 1 type, and none is given here.",
        ),
        (
            "fn f(q: ^Result<i64>) {}",
            "T3001: `Result` takes 2 types, and 1 is given here.",
        ),
        (
            "fn f(q: ^P<i64, i64>) {}",
            "T3001: `P` takes no types, and 2 are given here.",
        ),
        // MAT-002 asks for the declared name.
        (
            "type Q = P; fn f() { ^Q { x: 1, n: \"a\" }; }",
            "N2001: `Q` is another name for `P`. Write `P` here.",
        ),
        (
            "type F = E; fn f() { ^F::Ready; }",
            "N2001: `F` is another name for `E`. Write `E` here.",
        ),
        (
            "type F = E; fn f(e: E) -> i64 { match e { ^F::Ready => 1, _ => 2, } }",
            "T3001: `F` is another name for `E`. Write `E` here.",
        ),
        (
            "type M = Option<i64>; const C: M = ^M::None;",
            "N2001: `M` is another name for `Option`. Write `Option` here.",
        ),
        (
            "fn f() { ^u32 { x: 1 }; }",
            "N2001: `u32` is a type without named fields, so it cannot be used like this.",
        ),
        (
            "struct S<T> { t: T, } fn f() { let s = ^S { t: 1 }; }",
            "T3004: Nothing here says which type this is. Write it down, as in `let x: Option<i64> = ...;`.",
        ),
    ] {
        check(program, message);
    }
}

#[test]
fn constants_report_the_same_mistakes_as_functions() {
    for (program, message) in [
        (
            "const C: E = ^E::Raedy;",
            "N2001: `E` has no case `Raedy`. Did you mean `Ready`?",
        ),
        (
            "const C: E = ^E::Busy;",
            "T3001: This case holds 1 value, and none is given here.",
        ),
        (
            "const C: E = ^E::Busy(1, 2);",
            "T3001: This case holds 1 value, and 2 are given here.",
        ),
        (
            "const C: E = ^E::Busy { w: 1 };",
            "T3001: This case has no named fields. Write its values in parentheses, as in `Shape::Round(1)`, or nothing if it has none.",
        ),
        (
            "const C: E = ^E::Box(1, 2);",
            "T3001: This case has named fields. Write them in braces, as in `Shape::Box { width: 1 }`.",
        ),
        (
            "const C: i64 = ^E::Ready;",
            "T3001: Expected `i64`, found `E`.",
        ),
        (
            "struct S { a: i64, } const C: S = S { ^b: 1 };",
            "T3001: `S` has no field `b`. It has `a`.",
        ),
        (
            "struct S { a: i64, b: i64, } const C: S = ^S { a: 1 };",
            "T3001: `S` also has `b`.",
        ),
        (
            "struct S { a: i64, } const C: S = S { a: 1, ^a: 2 };",
            "T3001: `a` is given twice.",
        ),
        (
            "struct S { a: i64, } struct T { a: i64, } const C: S = ^T { a: 1 };",
            "T3001: Expected `S`, found `T`.",
        ),
        (
            "const C: i64 = ^Colour { a: 1 };",
            "N2001: Nothing here is named `Colour`.",
        ),
        (
            "const C: u8 = ^u32::MAX;",
            "T3003: Expected `u8`, found `u32`. Convert it with `u8(...)`.",
        ),
        (
            "const C: bool = ^Option::None == Option::None;",
            "T3004: Nothing here says which type this is. Write it down, as in `let x: Option<i64> = ...;`.",
        ),
    ] {
        check(program, message);
    }
}

/// NAM-004 and NAM-005.
#[test]
fn a_name_is_declared_once() {
    let taken = |other: &str| {
        format!(
            "N2002: Declaration duplicates or shadows a visible name. Choose a distinct name, for example `{other}`."
        )
    };
    for (program, other) in [
        ("fn f<T, ^T>(take t: T) {}", "T_1"),
        ("struct S<T, U, ^T> { t: T, u: U, }", "T_1"),
        ("enum C<T, ^T> { A(T), }", "T_1"),
        ("type A<T, ^T> = Option<T>;", "T_1"),
        // One name in two spellings.
        ("fn f<\u{e9}, ^e\u{301}>(take t: \u{e9}) {}", "\u{e9}_1"),
        ("fn f() { let \u{e9} = 1; ^let e\u{301} = 2; }", "\u{e9}_1"),
    ] {
        check(program, &taken(other));
    }
    // A constant can have the name of a built-in function, as a function can.
    for program in [
        "const unbox: i64 = 4; fn g() -> i64 { unbox + 1 }",
        "fn box() -> i64 { 4 } fn g() -> i64 { box() }",
    ] {
        let source = format!("module main; {program}{DECLARED}");
        let result = compile(&source);
        assert!(result.is_ok(), "{program}: {:?}", result.unwrap_err());
    }
}

#[test]
fn types_that_differ_are_both_named() {
    for (program, message) in [
        (
            "fn f() -> i64 { ^\"a\" }",
            "T3001: Expected `i64`, found `text`.",
        ),
        (
            "fn f() -> i64 { ^maybe() }",
            "T3001: Expected `i64`, found `Option<i64>`.",
        ),
        (
            "fn f() -> i64 { let a: i64 = ^Option::Some(1); a }",
            "T3001: Expected `i64`, found `Option`.",
        ),
        (
            "fn f(a: (P, [u8; 2])) -> i64 { ^a }",
            "T3001: Expected `i64`, found `(P, [u8; 2])`.",
        ),
        (
            "fn g(a: fn(i64) -> i64 !{}) -> i64 { 1 } fn h(a: u8) -> i64 { 1 } fn f() -> i64 { g(^h) }",
            "T3001: Expected `fn(i64) -> i64 !{}`, found `fn(u8) -> i64 !{}`.",
        ),
        (
            "fn f(n: i64) -> i64 ^{ if n > 1 { return 2; }; }",
            "T3001: Expected `i64`, but this block ends without a value.",
        ),
        (
            "fn f(c: bool) -> i64 { let a = ^if c { 1 } else { \"x\" }; 1 }",
            "T3001: One part here gives `i32` and another gives `text`. They must agree.",
        ),
        (
            "fn f(c: bool) -> i64 { let a = ^if c { 1 }; 1 }",
            "T3001: One part here gives `i32` and another gives no value. They must agree.",
        ),
        (
            "fn f() -> i64 { ^add(1) }",
            "T3001: The function takes 2 arguments, and this call gives 1 argument.",
        ),
        (
            "fn f() -> P { ^p(1, 2) }",
            "T3001: The function takes no arguments, and this call gives 2 arguments.",
        ),
        (
            "fn f(n: i64) -> i64 { ^n(1) }",
            "T3001: `i64` is not a function.",
        ),
        // What the context expects comes first, also for a generic function.
        (
            "fn wrap<T>(take t: T) -> Option<T> { Option::Some(take t) } fn f() -> i64 { ^wrap(1) }",
            "T3001: Expected `i64` here.",
        ),
        (
            "fn size<T>(t: T) -> usize { 1 } fn f(b: bool) -> text { ^size(b) }",
            "T3001: Expected `text`, found `usize`.",
        ),
        (
            "fn f() -> i64 { var t = \"a\"; change(^t); 1 }",
            "T3001: The function may change this argument, so write `inout` in front of it.",
        ),
        (
            "fn f() -> i64 { var n = 1_i64; add(^inout n, 2) }",
            "T3001: The function does not change this argument, so leave out `inout`.",
        ),
        (
            "fn f(n: i64) -> i64 { n^? }",
            "T3001: `?` needs an `Option` or a `Result`, and this is `i64`.",
        ),
        (
            "fn f() -> i64 { maybe()^? }",
            "T3001: `?` can return early, so this function must give `Option<...>`, not `i64`.",
        ),
        (
            "fn g() -> Result<i64, u8> { Result::Ok(1) } fn f() -> Result<i64, text> { let a = g()^?; Result::Ok(a) }",
            "T3001: `?` can return the error early, so this function must have the same error type. It gives `Result<i64, text>`, and this is `Result<i64, u8>`.",
        ),
    ] {
        check(program, message);
    }
}

#[test]
fn numbers_and_operators_say_what_fits() {
    for (program, message) in [
        (
            "fn f() -> u8 { ^300 }",
            "T3002: `300` does not fit in `u8`.",
        ),
        (
            "fn f() -> bool { ^1 }",
            "T3002: Expected `bool`, found the number `1`.",
        ),
        (
            "fn f() -> usize { let a: usize = ^-5; a }",
            "T3003: `-5` does not fit in `usize`, which has no negative numbers.",
        ),
        (
            "fn f(a: i64, b: u8) -> i64 { a + ^b }",
            "T3003: Expected `i64`, found `u8`. Convert it with `i64(...)`.",
        ),
        (
            "fn f(x: f64) -> i64 { let a: i64 = ^x; a }",
            "T3003: Expected `i64`, found `f64`. Convert it with `i64::trunc_from(...)` or another way of rounding.",
        ),
        (
            "fn f(t: text) -> i64 { i64(^t) }",
            "T3001: `text` cannot be converted to `i64`.",
        ),
        (
            "fn f(b: bool) -> i64 { i64(^b) }",
            "T3001: `bool` cannot be converted to `i64`.",
        ),
        (
            "fn f(n: u8) -> char { char(^n) }",
            "T3001: Not every number is a character. `char::checked_from(...)` gives an `Option<char>`.",
        ),
        (
            "fn f(x: f64) -> i64 { i64(^x) }",
            "T3001: float-to-integer conversion requires trunc_from, round_from, floor_from, or ceil_from",
        ),
        (
            "const N: i64 = i64(^true);",
            "T3001: `bool` cannot be converted to `i64`.",
        ),
        (
            "fn f() -> i64 { ^i64(1, 2) }",
            "T3001: The function takes 1 argument, and this call gives 2 arguments.",
        ),
        (
            "fn f() -> text { ^\"a\" + \"b\" }",
            "T3040: `+` does not work on `text`. Join texts with `text::concat`.",
        ),
        (
            "fn f() -> bool { ^\"a\" < \"b\" }",
            "T3040: `<` does not work on `text`.",
        ),
        (
            "fn f() -> i64 { let a = ^Option::None; 1 }",
            "T3004: Nothing here says which type this is. Write it down, as in `let x: Option<i64> = ...;`.",
        ),
    ] {
        check(program, message);
    }
}

/// `let n = 0;` makes an `i32`. The error stands where `n` meets another type.
#[test]
fn a_plain_number_that_decided_a_type_is_named() {
    let ints = "Expected `i64`, found `i32`.";
    let has = |name: &str, word: &str| {
        format!(
            "`{name}` is `i32`, because it starts as a plain number. Write `{word} {name}: i64 = ...`."
        )
    };
    for (body, message) in [
        (
            "let step = if a { 1000 } else { 1 }; (v + ^step / 2) / step",
            format!("{ints} {}", has("step", "let")),
        ),
        ("let n = 0; v + ^n", format!("{ints} {}", has("n", "let"))),
        ("let n = 0; ^n", format!("{ints} {}", has("n", "let"))),
        ("let n = 2; add(^n, v)", format!("{ints} {}", has("n", "let"))),
        ("let n = -(2 + 3); v * (^n - 1)", format!("{ints} {}", has("n", "let"))),
        ("var n = 0; { v + ^n }", format!("{ints} {}", has("n", "var"))),
        (
            "let n = match v { 0 => 1, 1 => { 5 }, _ => if a { 2 } else { 3 }, }; v - ^n",
            format!("{ints} {}", has("n", "let")),
        ),
        // The plain number is on the left, and the other type at fault.
        (
            "var n = 0; n = ^v; 1",
            format!("Expected `i32`, found `i64`. {}", has("n", "var")),
        ),
        (
            "let n = 1; if n + 1 == ^v { 1 } else { 2 }",
            format!("Expected `i32`, found `i64`. {}", has("n", "let")),
        ),
        (
            "for i in 0..10 { if i == ^v { return i; }; }; 1",
            "Expected `i32`, found `i64`. `i` is `i32`, because its range has only plain numbers. Write `0_i64` there.".into(),
        ),
        (
            "for i in 2..10 { let k = v + ^i; }; 1",
            format!("{ints} `i` is `i32`, because its range has only plain numbers. Write `2_i64` there."),
        ),
        (
            "let half = 0.5; f64(v * 1) * f64(w * ^half); 1",
            "Expected `f32`, found `f64`. `half` is `f64`, because it starts as a plain number. Write `let half: f32 = ...`.".into(),
        ),
        (
            "let l = [1, 2, 3]; v + ^l[0]",
            format!("{ints} `l` holds `i32`, because it starts with plain numbers. Write `1_i64` there."),
        ),
        // The number in a condition decided nothing.
        (
            "let l = [if w > 0.5 { 4 } else { 5 }, 3]; v + ^l[0]",
            format!("{ints} `l` holds `i32`, because it starts with plain numbers. Write `4_i64` there."),
        ),
        ("let n = if w > 0.5 { 1 } else { 2 }; v + ^n", format!("{ints} {}", has("n", "let"))),
        (
            "var l = [0; 4]; l[1] = ^v; 1",
            "Expected `i32`, found `i64`. `l` holds `i32`, because it starts with plain numbers. Write `0_i64` there.".into(),
        ),
        // The result of a generic function is compared like any other.
        (
            "let n = 1; if n < ^size(v) { 1 } else { 2 }",
            "Expected `i32`, found `usize`. `n` is `i32`, because it starts as a plain number. Write `let n: usize = ...`.".into(),
        ),
        ("let m = s + ^size(v); 1", "Expected `i32`, found `usize`. Convert it with `i32(...)`.".into()),
        ("let m = s + same(^v); 1", "Expected `i32`, found `i64`. Convert it with `i32(...)`.".into()),
        // Nothing here comes from a plain number alone.
        ("let l = [1, s]; v + ^l[0]", format!("{ints} Convert it with `i64(...)`.")),
        ("let n = 0_i32; v + ^n", format!("{ints} Convert it with `i64(...)`.")),
        ("let n: i32 = 0; v + ^n", format!("{ints} Convert it with `i64(...)`.")),
        ("let n = s + 1; v + ^n", format!("{ints} Convert it with `i64(...)`.")),
        ("let n = if a { 1 } else { s }; v + ^n", format!("{ints} Convert it with `i64(...)`.")),
        ("v + ^s", format!("{ints} Convert it with `i64(...)`.")),
        ("{ let k = 0; }; v + ^s", format!("{ints} Convert it with `i64(...)`.")),
        // `n` stands on the left, but `short` decides what `v` has to be.
        ("let n = 0; let m = n + short(^v); 1", "Expected `i32`, found `i64`. Convert it with `i32(...)`.".into()),
        // A fraction cannot start as an `i64`.
        (
            "let x = 0.5; v * ^x",
            "Expected `i64`, found `f64`. Convert it with `i64::trunc_from(...)` or another way of rounding.".into(),
        ),
    ] {
        check(
            &format!("fn short(n: i32) -> i32 {{ n }} fn size<T>(take t: T) -> usize {{ 1 }} fn same<T>(take t: T) -> T {{ take t }} fn f(v: i64, s: i32, w: f32, a: bool) -> i64 {{ {body} }}"),
            &format!("T3003: {message}"),
        );
    }
}

#[test]
fn moves_changes_and_effects_say_how_to_fix_them() {
    for (program, message) in [
        (
            "fn f() -> text { let a = \"x\"; ^a }",
            "O4002: `a` owns its value. Write `take a` to move it, or copy it (`text::clone(a)` for a text).",
        ),
        (
            "fn f() -> text { let a = p(); ^a.n }",
            "O4002: `a.n` cannot be moved out on its own. You can copy it (`text::clone(a.n)` for a text), or take the whole record apart with `match take`.",
        ),
        (
            "fn f() -> text { let a = p(); take ^a.n }",
            "O4006: `a.n` cannot be moved out on its own. You can copy it (`text::clone(a.n)` for a text), or take the whole record apart with `match take`.",
        ),
        (
            "fn f() -> text { let a = [\"x\", \"y\"]; ^a[0] }",
            "O4002: `a[0]` cannot be moved out of its array. You can copy it (`text::clone(a[0])` for a text).",
        ),
        (
            "fn f() -> text { let a = \"x\"; let b = take a; take ^a }",
            "O4001: `a` may have been moved already, so it has no value to use here.",
        ),
        (
            "fn f(t: text) -> text { ^t }",
            "O4005: `t` is only lent here, so it cannot be moved, kept or returned. Copy it, or ask for it with `take`.",
        ),
        (
            "fn f(q: P) -> text { ^q.n }",
            "O4005: `q` is only lent here, so it cannot be moved, kept or returned. Copy it, or ask for it with `take`.",
        ),
        (
            "fn f(n: i64) -> i64 { ^n = 2; n }",
            "O4003: `n` is only lent for reading here, so it cannot be changed. Lend it as `inout`, or copy it into a `var`.",
        ),
        (
            "fn f() -> i64 { let q = p(); ^q.x = 2; 1 }",
            "O4007: `q` cannot be changed, because it is not a `var`. Declare it as one, or put its value into one.",
        ),
        (
            "fn f() -> i64 { let t = \"a\"; change(^inout t); 1 }",
            "O4007: `t` cannot be changed, because it is not a `var`. Declare it as one, or put its value into one.",
        ),
        (
            "fn f() -> i64 { change(^inout \"a\"); 1 }",
            "O4007: Only a `var` can be changed, and this is just a value.",
        ),
        (
            "fn f() -> i64 { change(inout ^E::Ready); 1 }",
            "T3001: Expected `text`, found `E`.",
        ),
        // `unbox` without `take` only reads.
        (
            "fn f() -> text { let b = box(\"a\"); unbox(^b) }",
            "O4002: `unbox(b)` only reads what the box holds. Write `unbox(take b)` to take it out, or copy it (`text::clone(unbox(b))` for a text).",
        ),
        (
            "fn f() -> text { let b = box(\"a\"); take unbox(^b) }",
            "O4002: `unbox(b)` only reads what the box holds. Write `unbox(take b)` to take it out, or copy it (`text::clone(unbox(b))` for a text).",
        ),
        (
            "fn f(b: Box<text>) -> text { unbox(^b) }",
            "O4005: `b` is only lent here, so what it holds has to stay in the box. Copy it (`text::clone(unbox(b))` for a text), or ask for `b` with `take`.",
        ),
        (
            "fn f(b: Box<text>) -> text { unbox(take ^b) }",
            "O4005: `b` is only lent here, so it cannot be moved, kept or returned. Copy it, or ask for it with `take`.",
        ),
        (
            "fn f() -> i64 { var b = box(\"a\"); change(^inout unbox(b)); 1 }",
            "O4007: What a box holds can only be read in place. Take it out with `unbox(take ...)`, change it, and put it back in a new box.",
        ),
        (
            "enum S { A(text), B, } fn f() -> i64 { var x = S::A(\"a\"); match x { S::A(t) => { ^x = S::B; 1 }, S::B => 2, } }",
            "O4004: `x` is still being read here, so it cannot be changed, taken or passed as `inout` yet. Write `match take x`, and give `x` a new value in each branch.",
        ),
        (
            "enum S { A(text), B, } fn f() -> i64 { var x = box(S::A(\"a\")); match unbox(x) { S::A(t) => { ^x = box(S::B); 1 }, S::B => 2, } }",
            "O4004: `x` is still being read here, so it cannot be changed, taken or passed as `inout` yet. Write `match unbox(take x)`, and give `x` a new value in each branch.",
        ),
        (
            "fn two(a: text, take b: Box<text>) !{} { () } fn f() -> i64 { let x = box(\"a\"); two(unbox(x), take ^x); 1 }",
            "O4004: `x` is still being read here, so it cannot be changed, taken or passed as `inout` yet.",
        ),
        (
            "fn two(inout a: text, b: text) !{} { () } fn f() -> i64 { var x = \"a\"; two(inout x, ^x); 1 }",
            "O4004: `x` is already passed as `inout` here, so nothing else can use it yet.",
        ),
        (
            "fn two(a: text, inout b: text) !{} { () } fn f() -> i64 { var x = \"a\"; two(x, ^inout x); 1 }",
            "O4004: `x` is still being read here, so it cannot be changed, taken or passed as `inout` yet.",
        ),
        (
            "fn f(n: i64) -> i64 !{} { ^n + 1 }",
            "E5001: This needs `panic`, which is missing from the function's `!{...}`.",
        ),
        (
            "fn g(t: text) -> text !{alloc, panic} { text::clone(t) } fn f() -> text !{} { ^g(\"a\") }",
            "E5001: This needs `alloc` and `panic`, which are missing from the function's `!{...}`.",
        ),
        (
            "fn g(h: fn(i64, i64) -> i64 !{}) -> i64 { 1 } fn f() -> i64 { g(^add) }",
            "E5001: This function needs `panic`, which the function type expected here does not allow.",
        ),
    ] {
        check(program, message);
    }
}

/// These pass the checks. What cannot be built has a place all the same.
#[test]
fn a_program_that_does_not_parse_says_what_to_write() {
    for (program, message) in [
        (
            "fn f() -> i64 { let ^read = 1; 1 }",
            "P1102: `read` is a keyword, so it cannot be a name.",
        ),
        (
            "struct S { ^type: i64, }",
            "P1102: `type` is a keyword, so it cannot be a name.",
        ),
        (
            "fn f(q: P) -> i64 { q.^match }",
            "P1102: `match` is a keyword, so it cannot be a name.",
        ),
        ("fn ^(a: i64) {}", "P1101: Expected a name, found `(`."),
        (
            "fn f() { let ^= 1; }",
            "P1101: Expected a name or `_`, found `=`.",
        ),
        (
            "fn f() -> i64 { let a = 1 ^let b = 2; a }",
            "P1101: Expected `;` before `let`.",
        ),
        (
            "fn f(a: i64) -> i64 { match a { 1 => 2 ^_ => 3, } }",
            "P1101: Expected `,` before `_`.",
        ),
        (
            "fn f() { for i in [1, 2] ^{}; }",
            "P1101: Expected `..`. A `for` loop counts over a range, such as `0..n`.",
        ),
        // Habits from other languages.
        (
            "fn f(n: u8) -> i64 { n ^as i64 }",
            "P1102: `as` only gives an import another name. Convert a number with the type you want, as in `u32(n)`.",
        ),
        (
            "fn f() { let mut ^a = 1; }",
            "P1102: Write `var a` for a variable that changes.",
        ),
        (
            "fn f() { var a = 1; a +^= 1; }",
            "P1102: ANVL has no `+=`. Name the variable twice, as in `n = n + 1`.",
        ),
        (
            "fn f(a: i64) -> i64 { if a ^= 1 { 1 } else { 2 } }",
            "P1102: `=` gives a variable a new value. Compare with `==`.",
        ),
        (
            "fn f(a: Option<i64>) { if ^let b = a {}; }",
            "P1102: ANVL has no `if let`. Take the value apart with `match`.",
        ),
        (
            "fn f() { let g = ^|x| x; }",
            "P1102: ANVL has no closures. Declare a function and use its name.",
        ),
        (
            "fn f() { let g = apply(1, ^fn(x) { x }); }",
            "P1102: ANVL has no closures. Declare a function and use its name.",
        ),
        (
            "const N ^= 5;",
            "P1102: A constant needs its type, as in `const N: i64 = 1;`.",
        ),
        (
            "fn f(a: [i64; ^N]) {}",
            "P1102: The length of an array is a number, not a name.",
        ),
        (
            "fn f() -> i64 { id::^<i64>(1) }",
            "P1102: The types of a call follow from its values. Leave out `::<...>`.",
        ),
        (
            "fn largest<T^: Ord>(a: T) {}",
            "P1102: A type parameter is only a name. ANVL has no bounds for it.",
        ),
        (
            "^impl Shape for P {}",
            "P1102: ANVL has no `impl`. Declare a `struct` and functions that take it.",
        ),
        ("^function f() {}", "P1102: A function starts with `fn`."),
        (
            "^import lib;",
            "P1102: An import starts with `use`, as in `use lib::name;`.",
        ),
        (
            "fn f(a: (i64, i64)) -> i64 { a.^0 }",
            "P1102: The parts of a tuple have no numbers. Take it apart with `match`, as in `match pair { (a, b) => a, }`.",
        ),
        (
            "fn f(a: i64) -> i64 { match a { 1 => ^return 2, _ => 3, } }",
            "P1102: `return` is a statement and gives no value. Put it in a block, as in `{ return; }`.",
        ),
        (
            "fn f(a: i64) -> i64 { 1 + ^match a { 1 => 2, _ => 3, } }",
            "P1102: Put this `match` in parentheses to use its value here.",
        ),
        (
            "fn f(a: bool) -> i64 { 2 * ^if a { 1 } else { 2 } }",
            "P1102: Put this `if` in parentheses to use its value here.",
        ),
        (
            "fn f(a: i64, b^) {}",
            "P1102: Every parameter needs its type, as in `b: i64`.",
        ),
        (
            "fn f() -> ^{ 1 }",
            "P1102: The type of the result is missing after `->`.",
        ),
        (
            "fn f() {} ^use lib::f;",
            "P1102: Imports come first in a file, before all other declarations.",
        ),
        (
            "^let a = 1;",
            "P1102: A variable belongs in a function. For the whole file, write `const limit: i64 = 10;`.",
        ),
        (
            "fn f() {}^;",
            "P1102: A declaration that ends with `}` needs no `;`.",
        ),
        ("fn f() -> i64 { 1^) }", "P1102: This `)` closes nothing."),
        (
            "fn f() -> i64 {\n let a = (1 + 2^; a }",
            "P1102: The `(` in line 2 is still open here.",
        ),
        (
            "fn f() -> i64 { [1, (2 + 3^] }",
            "P1102: The `(` in line 1 is still open here.",
        ),
        ("fn f() -> i64 { ^+ }", "P1102: Did not expect `+` here."),
        (
            "pub ^fn f() -> i64 { 1 }",
            "E5003: A `pub` function lists what it can do. Write `!{}` before its body if that is nothing.",
        ),
        (
            "fn f() !{alloc, ^disk} {}",
            "E5003: `disk` is not an effect. The effects are `alloc`, `io` and `panic`.",
        ),
        (
            "fn f() !{alloc, ^alloc} {}",
            "E5003: `alloc` is listed twice.",
        ),
    ] {
        check(program, message);
    }
}

#[test]
fn a_file_that_ends_too_soon_names_the_open_bracket() {
    for (source, line, bracket) in [
        ("module main;\nfn main() -> i64 {\n    1\n", 2, "{"),
        ("module main;\nfn main() -> i64 {\n    (1 + 2", 3, "("),
        (
            "module main;\nfn main() -> i64 {\n    if true { 1 } else { 2 \n}\n",
            2,
            "{",
        ),
    ] {
        let issue = compile(source).expect_err(source).expect(source);
        let message = format!("The file ends, but the `{bracket}` in line {line} is still open.");
        assert_eq!((issue.code, issue.message), ("P1101", message), "{source}");
    }
}

#[test]
fn what_cannot_be_built_yet_has_a_place_and_advice() {
    for (program, message) in [
        (
            "fn f(s: text) -> i64 { match s { ^\"a\" => 1, _ => 2, } }",
            "CLI0001: A pattern cannot compare texts or fractions yet. Use a guard, as in `x if x == \"a\" => ...`.",
        ),
        (
            "fn f() -> i64 { move_on(^take \"a\") }",
            "CLI0001: `take` moves a variable. This is already a value of its own, so leave out `take`.",
        ),
        (
            "fn f() -> i64 { var q = p(); change(inout ^q.n); 1 }",
            "CLI0001: Only a whole variable can be passed as `inout` for now, not a field or an element.",
        ),
        (
            "fn f() -> i64 { var q = p(); ^q.x = 2; 1 }",
            "CLI0001: A field or an element cannot be changed yet if the whole also holds a text, a box or another owned value. Build a new one instead.",
        ),
        (
            "fn f() -> i64 { let ^(a, b) = (1_i64, 2_i64); 1 }",
            "CLI0001: This can only take one name for now. Use `match` to take a value apart.",
        ),
        (
            "fn ^f(n: i64) -> i64 !{io} { n }",
            "CLI0001: signature is not yet supported by source execution.",
        ),
    ] {
        check(program, message);
    }
}

/// Several names of types are unknown. The first one in the file is shown.
#[test]
fn the_first_unknown_type_is_shown() {
    for name in ["a", "b", "c", "d", "e"] {
        let program = format!(
            "fn {name}(n: ^Nobody) -> i64 {{ 1 }} fn f(n: Someone) -> i64 {{ 1 }} struct Q2 {{ n: Other, }}"
        );
        check(&program, "N2001: Nothing here is named `Nobody`.");
    }
}

/// Each alias holds the one before, once or twice.
#[test]
fn a_type_that_is_too_large_or_too_deep_has_a_place() {
    let aliases = |count: usize, next: &dyn Fn(usize) -> String| {
        let lines = (1..=count).map(|i| format!("type A{i} = {}; ", next(i - 1)));
        format!("type A0 = i64; {}", lines.collect::<String>())
    };
    let twice = aliases(14, &|i| format!("(A{i}, A{i})"));
    let deep = aliases(127, &|i| format!("Option<A{i}>"));
    let large = "T3007: A type here has more than 65,536 parts. A type that holds another one twice, as in `(T, T)`, doubles in size at every step.";
    let levels = "T3007: A type here has too many levels inside each other. A type that holds another one, as in `Option<T>`, adds one. A struct in between starts again.";
    for (before, declaration, message) in [
        (&twice, "fn ^f(a: A14) -> i64 !{} { 1 }", large),
        (&twice, "fn ^f() -> A14 !{} { loop {} }", large),
        (
            &twice,
            "fn ^f(a: A12, b: A12, c: A12, d: A12, e: A12, f: A12, g: A12, h: A12, i: A12) !{} {}",
            large,
        ),
        (&twice, "struct ^S { a: A14, }", large),
        (&twice, "enum ^F { X(A14), }", large),
        (&twice, "const ^C: (A14, A14) = 1;", large),
        (&deep, "const ^C: Option<A127> = Option::None;", levels),
        (
            &deep,
            "fn ^f() !{} { let a: Option<A127> = Option::None; }",
            levels,
        ),
    ] {
        check(&format!("{before}{declaration}"), message);
    }
}

#[test]
fn a_generic_main_says_why_it_cannot_run() {
    let issue = compile("module main;\nfn main<T>() -> i64 !{} { 1 }").unwrap_err();
    let issue = issue.unwrap();
    assert_eq!((issue.code, issue.file), ("CLI0001", 0));
    assert_eq!(
        issue.message,
        "`main` cannot have type parameters, because no call says which types to use."
    );
    assert!((12..=16).contains(&issue.offset), "{}", issue.offset);
}
