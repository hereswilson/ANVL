//! What each name stands for: names.anvl against hand-worked answers, and against the
//! facts that the Rust checker records for every variable, constant and function.
use super::{
    BUILDER, LEXER, LITERALS, NAMES, NFC, PARSER, PLACES, RECOVER, TARGET, VALUES, budget, measure,
    run, run_with_limits, whole_source_limits,
};
use anvl_elaborate::{Compilation, ModuleSource, compile_modules_for_process_exit_with_workers};
use anvl_syntax::{LexLimits, LexicalKind, SourceText, lex};
use std::{collections::BTreeSet, num::NonZeroUsize};

#[path = "../../examples/support/bootstrap_checker.rs"]
pub(super) mod checker;

const DECLARE: &[u8] = include_bytes!("../../../../examples/bootstrap/declare.anvl");
const RESOLVE: &[u8] = include_bytes!("../../../../examples/bootstrap/resolve.anvl");
const MAP: &[u8] = include_bytes!("../../../../library/map.anvl");
const VEC: &[u8] = include_bytes!("../../../../library/vec.anvl");

fn compiled() -> Compilation<()> {
    compile_modules_for_process_exit_with_workers(
        NAMES,
        &[PARSER, LEXER, NFC, BUILDER],
        TARGET,
        &mut budget(),
        &mut None,
        NonZeroUsize::MIN,
    )
    .unwrap()
}

/// Say it with the names, not their bytes: `x.2` is the second `x` in the source.
///
///   +x.1          declares it              x.2=x.1   stands for the first one
///   +x.2!x.1      but it is taken          +u8.1!*   by a built-in
///   u32.1*        is built in              -Some.1   belongs to the type before it
///   ?a::x.1       nothing has this path    ^result.1 is what the function returns
fn described(source: &str, output: &str) -> Vec<String> {
    let text = SourceText::new(source.as_bytes());
    let lexed = lex(&text, LexLimits::new(source.len())).unwrap();
    let identifier = LexicalKind::Token(anvl_spec::TokenKind::Identifier);
    let ids = lexed.items().iter().filter(|item| item.kind == identifier);
    let ids: Vec<_> = ids.map(|item| (item.span.start, item.span.end)).collect();
    let name = |end: usize| {
        let at = ids
            .iter()
            .position(|id| id.1 == end)
            .expect("a name ends here");
        let spelling = &source[ids[at].0..end];
        let same = ids[..=at]
            .iter()
            .filter(|(start, end)| &source[*start..*end] == spelling);
        format!("{spelling}.{}", same.count())
    };
    let describe = |line: &str| {
        let (label, rest) = line.split_once(' ').expect("a line has a label");
        let bytes: Vec<usize> = rest.split(' ').map(|part| part.parse().unwrap()).collect();
        let this = name(bytes[1]);
        match (label, bytes.get(3)) {
            ("declares", None) => format!("+{this}"),
            ("N2002", None) => format!("+{this}!*"),
            ("N2002", Some(other)) => format!("+{this}!{}", name(*other)),
            ("name", Some(other)) => format!("{this}={}", name(*other)),
            ("built_in", None) => format!("{this}*"),
            ("member", None) => format!("-{this}"),
            ("result", None) => format!("^{this}"),
            ("N2001", None) => {
                let last = ids.iter().find(|id| id.1 == bytes[1]).unwrap();
                format!("?{}{this}", &source[bytes[0]..last.0])
            }
            _ => panic!("unexpected line {line:?}"),
        }
    };
    output.lines().map(describe).collect()
}

#[test]
fn names_follow_the_rules() {
    let compiled = compiled();
    let check = |source: &str, expected: &str| {
        let found = described(source, &run(&compiled, source, 0));
        // The built-in types would hide what a case is about.
        let shown = found
            .iter()
            .filter(|name| expected.contains('*') || !name.ends_with('*'));
        let shown: Vec<_> = shown.map(String::as_str).collect();
        assert_eq!(
            shown,
            expected.split_whitespace().collect::<Vec<_>>(),
            "{source}"
        );
    };
    // A name is visible after its own statement, until its block ends.
    check(
        "fn main(n: u32) { let m = { let m = n; m }; let k = m; k }",
        "+main.1 +n.1 +m.1 +m.2 n.2=n.1 m.3=m.2 +k.1 m.4=m.1 k.2=k.1",
    );
    check(
        "fn main() { let a = a; { let b = 1; }; b }",
        "+main.1 +a.1 ?a.2 +b.1 ?b.2",
    );
    // Each arm has its own names. A field without a pattern declares its name.
    check(
        "fn main(p: Pair) {
            match p {
                Pair { left: a, right } if a > right => a,
                Pair { left, .. } => right,
                _ => left,
            }
        }
        struct Pair { left: u32, right: u32, }",
        "+main.1 +p.1 Pair.1=Pair.4 p.2=p.1 Pair.2=Pair.4 +a.1 +right.1 a.2=a.1 right.2=right.1 a.3=a.1
         Pair.3=Pair.4 +left.2 ?right.3 ?left.3 +Pair.4",
    );
    // Neither end of a range sees the counter, even if it has a loop of its own.
    check(
        "fn main(n: u32) {
            for i in i..{ for _ in 0..n { n; }; for j in 0..n { j; }; n } { i; };
            i
        }",
        "+main.1 +n.1 +i.1 ?i.2 n.2=n.1 n.3=n.1 +j.1 n.4=n.1 j.2=j.1 n.5=n.1 i.3=i.1 ?i.4",
    );
    // NAM-005. After such a mistake the name means the new variable.
    check(
        "use lib::shared;
        const LIMIT: u32 = 1;
        fn f<T>(T: u32, a: u32, a: u32) {
            let f = 1; let LIMIT = 2; let shared = 3; let u8 = 4; let box = 5;
            match (1, 2) { (x, x) => x, }
        }
        fn u16() {}",
        "+shared.1 +LIMIT.1 u32.1* +f.1 +T.1 +T.2!T.1 u32.2* +a.1 u32.3* +a.2!a.1 u32.4*
         +f.2!f.1 +LIMIT.2!LIMIT.1 +shared.2!shared.1 +u8.1!* +box.1!* +x.1 +x.2!x.1 x.3=x.2 +u16.1!*",
    );
    // The names of types are not taken, except those of the conversions above.
    check(
        "struct Foo { a: u32, }
        fn main() { let Foo = 1; let text = 2; let Option = Foo + text; let p: Foo = Foo { a: Option }; }",
        "+Foo.1 +main.1 +Foo.2 +text.1 +Option.1 Foo.3=Foo.2 text.2=text.1
         +p.1 Foo.4=Foo.1 Foo.5=Foo.1 Option.2=Option.1",
    );
    // A type parameter belongs to its item.
    check(
        "struct T { a: u32, }
        fn f<T, U>(a: T) -> Option<U> { let b: T = a; b }
        fn g(a: T, b: U) {}",
        "+T.1 +f.1 +T.2 +U.1 +a.2 T.3=T.2 U.2=U.1 +b.1 T.4=T.2 a.3=a.2 b.2=b.1
         +g.1 +a.4 T.5=T.1 +b.3 ?U.3",
    );
    check(
        "struct S<T, U, T> { a: T, } fn f<S>(a: S) {}",
        "+S.1 +T.1 +U.1 +T.2!T.1 T.3=T.2 +f.1 +S.2 +a.2 S.3=S.2",
    );
    // An alias of a number type can be called. The step that knows types says which can.
    check(
        "type Size = u32;
        fn main(a: u64) { Size(a); Size::checked_from(a); let Size = 1; Size; }",
        "+Size.1 +main.1 +a.1 Size.2=Size.1 a.2=a.1 Size.3=Size.1 -checked_from.1 a.3=a.1 +Size.4 Size.5=Size.4",
    );
    // Fields need the type of their record, so they are left out.
    check(
        "struct P { x: u32, y: Q, }
        fn main(x: u32) !{alloc} { let p = P { x, y: x }; p.x; p.y.x; let q = P { z, x: 1 }; }",
        "+P.1 ?Q.1 +main.1 +x.2 +p.1 P.2=P.1 x.3=x.2 x.4=x.2 p.2=p.1 p.3=p.1 +q.1 P.3=P.1 ?z.1",
    );
    check(
        "fn main() { var a = [1]; a[i].b = a[0]; c = 2; }",
        "+main.1 +a.1 a.2=a.1 ?i.1 a.3=a.1 ?c.1",
    );
    // Only an `ensures` can speak of the result, and there it hides a parameter.
    check(
        "fn f(result: u32) -> u32 !{panic}
            requires result > 0;
            ensures result > f(result);
            ensures p.result;
        { result }",
        "+f.1 +result.1 result.2=result.1 ^result.3 f.2=f.1 ^result.4 ?p.1 result.6=result.1",
    );
    // Identity is the normal form (SRC-003). The Kelvin sign is a K.
    check(
        "fn main() { let caf\u{e9} = 1; cafe\u{301}; let cafe\u{301} = 2; \u{212a}; let K = 1; }",
        "+main.1 +caf\u{e9}.1 cafe\u{301}.1=caf\u{e9}.1 +cafe\u{301}.2!caf\u{e9}.1 ?\u{212a}.1 +K.1",
    );
}

#[test]
fn paths_must_lead_to_their_name() {
    let compiled = compiled();
    let check = |source: &str, expected: &str| {
        let found = described(source, &run(&compiled, source, 0));
        let expected: Vec<_> = expected.split_whitespace().collect();
        assert_eq!(found, expected, "{source}");
    };
    // The path of an import is the one in its `use`, and a new name has none.
    check(
        "module app::one;
        use lib::shapes::{area, Shape, Shape as Form};
        use lib::limit as most;
        type Alias = Shape;
        fn main() {
            lib::shapes::area(); shapes::area(); lib::shapes::Shape::Round;
            lib::shapes::Form::Round; Form::Round; lib::limit; lib::most; most;
            app::one::main(); one::main(); main::main(); Alias::Round; nothing::Shape;
        }",
        "+area.1 +Shape.1 +Form.1 +most.1 +Alias.1 Shape.3=Shape.1 +main.1
         area.2=area.1 ?shapes::area.3 Shape.4=Shape.1 -Round.1
         ?lib::shapes::Form::Round.2 Form.3=Form.1 -Round.3 ?lib::limit.2 ?lib::most.2 most.3=most.1
         main.2=main.1 ?one::main.3 ?main::main.5 Alias.2=Alias.1 -Round.4 ?nothing::Shape.5",
    );
    // A file without a declaration is `main`.
    check(
        "struct P { a: E, }
        enum E { A, B { x: u32, }, }
        fn f(p: main::P) {
            main::f(); other::f(); main::f::x; E;
            match p { main::P { a: main::E::A } => 1, P { a: E::B { x } } => x, other::E::A => 2, E::A => 3, }
        }",
        "+P.1 E.1=E.2 +E.2 u32.1* +f.1 +p.1 P.2=P.1
         f.2=f.1 ?other::f.3 ?main::f::x.2 ?E.3
         p.2=p.1 P.3=P.1 E.4=E.2 -A.2 P.4=P.1 E.5=E.2 -B.2 +x.3 x.4=x.3 ?other::E::A.3 E.7=E.2 -A.4",
    );
    check(
        "fn main(a: u32) -> text {
            let b = u64(a);
            let c: Box<char> = box('x');
            text::concat(\"a\", \"b\"); u8::MAX; Option::None
        }",
        "+main.1 +a.1 u32.1* text.1* +b.1 u64.1* a.2=a.1 +c.1 Box.1* char.1* box.1*
         text.2* -concat.1 u8.1* -MAX.1 Option.1* -None.1",
    );
    // An item can have the name of a built-in, and then it is the item.
    check(
        "struct Option { a: u32, }
        fn box() {}
        fn main() { box(); let o: Option = Option { a: 1 }; main::Option::Some; foo::Result::Ok; }",
        "+Option.1 u32.1* +box.1 +main.1 box.2=box.1 +o.1 Option.2=Option.1 Option.3=Option.1
         Option.4=Option.1 -Some.1 ?foo::Result::Ok.1",
    );
    assert_eq!(run(&compiled, "fn main( {", 0), "error 10");
}

/// One file with those it imports. All of its names must mean what the checker says.
fn agree(compiled: &Compilation<()>, files: &[(&str, &str)]) -> usize {
    let source = files[0].1;
    let output = run_with_limits(compiled, source, 0, whole_source_limits());
    let checker::Names::Accepted((expected, unrecorded)) = checker::names(files).unwrap() else {
        panic!("the checker refuses {}", files[0].0);
    };
    let place = |line: &&str| {
        let mut parts = line.split(' ').skip(1).map(|part| part.parse().unwrap());
        (parts.next().unwrap(), parts.next().unwrap())
    };
    let lines: BTreeSet<&str> = output.lines().collect();
    let bad = lines.iter().filter(|line| line.starts_with("N2"));
    assert_eq!(bad.count(), 0, "{}: {output}", files[0].0);
    let recorded = lines
        .iter()
        .filter(|line| !unrecorded.contains(&place(line)));
    let recorded: BTreeSet<_> = recorded.map(|line| line.to_string()).collect();
    assert_eq!(recorded, expected, "{}", files[0].0);
    let places: BTreeSet<_> = lines.iter().map(place).collect();
    assert!(unrecorded.is_subset(&places), "{}", files[0].0);
    lines.len()
}

fn text(bytes: &'static [u8]) -> &'static str {
    std::str::from_utf8(bytes).unwrap()
}

macro_rules! example {
    ($path:literal) => {
        include_str!(concat!("../../../../examples/", $path))
    };
}

#[test]
fn names_match_the_checker() {
    let compiled = compiled();
    let shapes = ("shapes", example!("basics/modules/shapes.anvl"));
    let programs: [&[(&str, &str)]; 4] = [
        &[("main", example!("quickstart.anvl"))],
        &[("main", example!("basics/modules/01_shapes.anvl")), shapes],
        &[shapes],
        &[(
            "main",
            example!("basics/programs/08_bank_state_machine.anvl"),
        )],
    ];
    let names: usize = programs.iter().map(|files| agree(&compiled, files)).sum();
    assert!(names > 150, "{names}");
}

#[test]
#[ignore = "whole-source runs in two interpreters, run in release mode with --include-ignored"]
fn every_name_of_the_front_end_matches_the_checker() {
    let compiled = compiled();
    let module = |module: ModuleSource<'static>| (module.path, text(module.bytes));
    let files = [
        module(LEXER),
        module(PARSER),
        module(NFC),
        module(LITERALS),
        module(super::bootstrap_resolve::LINES),
        module(BUILDER),
        ("map", text(MAP)),
        ("vec", text(VEC)),
        ("values", text(VALUES)),
        ("recover", text(RECOVER)),
        ("places", text(PLACES)),
        ("declare", text(DECLARE)),
        ("resolve", text(RESOLVE)),
        ("names", text(NAMES)),
    ];
    let names = std::thread::scope(|scope| {
        let runs = (0..files.len()).map(|first| {
            let compiled = &compiled;
            let mut files = files;
            files.swap(0, first);
            // `recover` calls itself the main program.
            if files[0].0 == "recover" {
                files[0].0 = "main";
            }
            let others = files
                .into_iter()
                .skip(1)
                .filter(|(path, _)| *path != "recover");
            let files: Vec<_> = std::iter::once(files[0]).chain(others).collect();
            scope.spawn(move || agree(compiled, &files))
        });
        let runs: Vec<_> = runs.collect();
        runs.into_iter()
            .map(|run| run.join().unwrap())
            .sum::<usize>()
    });
    assert!(names > 8_000, "{names}");
}

/// Rename one use after the other to something unknown. Wherever the checker reports
/// it, so must names.anvl.
#[test]
#[ignore = "one run for each name of a program, run in release mode with --include-ignored"]
fn every_wrong_name_is_found() {
    let compiled = compiled();
    let source = "enum Shape { Round(u32), Square { side: u32, }, }
struct Pair { left: u32, right: Shape, }
const LIMIT: u32 = 5;
type Size = u32;
fn area(shape: Shape) -> Size !{panic} {
    match shape {
        Shape::Round(r) if r > LIMIT => r * r,
        Shape::Round(r) => r,
        Shape::Square { side } => { let twice = side + side; twice },
    }
}
fn main(count: u32) -> u32 !{panic} {
    var total = 0_u32;
    for i in 0..count { total = total + i; };
    let left = total;
    let pair = Pair { left, right: Shape::Round(count) };
    area(pair.right) + pair.left
}
";
    let checker::Names::Accepted(..) = checker::names(&[("main", source)]).unwrap() else {
        panic!("the program itself is right");
    };
    let output = run(&compiled, source, 0);
    let uses: Vec<_> = output
        .lines()
        .filter(|line| line.starts_with("name "))
        .collect();
    let mut shared = 0;
    for line in &uses {
        let bytes: Vec<usize> = line
            .split(' ')
            .skip(1)
            .map(|part| part.parse().unwrap())
            .collect();
        let wrong = format!("{}nobody{}", &source[..bytes[0]], &source[bytes[1]..]);
        let end = bytes[0] + "nobody".len();
        let (checker::Names::Unconnected(errors) | checker::Names::Refused(errors)) =
            checker::names(&[("main", &wrong)]).unwrap()
        else {
            panic!("{wrong}");
        };
        // A path is unknown as a whole, so only its start is certain.
        let place = format!("N2001 {} ", bytes[0]);
        let report = run(&compiled, &wrong, 0);
        assert!(
            report.lines().any(|line| line.starts_with(&place)),
            "{place}: {report}"
        );
        let covers = |(code, (start, last)): &&(String, (usize, usize))| {
            code == "N2001" && *start <= bytes[0] && end <= *last
        };
        shared += usize::from(errors.iter().any(|error| covers(&error)));
    }
    // For the checker, the field without a value is one that the record does not have.
    assert_eq!((shared, uses.len()), (26, 27));
}

#[test]
fn names_cost_grows_with_the_file() {
    let compiled = compiled();
    let costs = [40, 80, 160].map(|count| {
        let functions = (0..count).map(|i| {
            format!("fn f{i}(a{i}: u32) -> u32 {{ let b{i} = a{i}; let c = b{i} + f0(a{i}); c }}\n")
        });
        let source: String = functions.collect();
        let (output, costs) = measure(&compiled, &source, 0, whole_source_limits());
        // Each function declares four names and uses five, and two more are types.
        assert_eq!(output.lines().count(), count * 11);
        costs.transitions
    });
    for pair in costs.windows(2) {
        assert!(pair[1] * 10 <= pair[0] * 22, "{costs:?}");
    }
}
