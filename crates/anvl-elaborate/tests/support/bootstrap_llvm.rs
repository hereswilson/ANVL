//! The code for LLVM that the ANVL parts write: its text, and what programs made from it do.
use super::{
    COMPILER, Way, borrowed, compiled, each, files, functions, interpreted, lowered, one, result,
    right_results,
};
use crate::bootstrap_program::Compiler;
use crate::{
    bootstrap_native::{Program, TARGET, outcome},
    bootstrap_steps::{Declared, read},
};
use anvl_runtime::{
    MachineInput, MachineLimits, Outcome,
    PanicPayload::{self, DivideByZero, InvalidShift, Overflow},
    RuntimeValue,
};
use anvl_ssa::{SsaInterpreter, VerifiedProgram};
use std::collections::{BTreeSet, HashMap};

/// A program from the code that the ANVL parts write for these steps.
pub struct Made {
    steps: String,
    declared: Declared,
    program: Program,
}

impl Made {
    /// `copies` says how many threads can run it at once.
    pub fn new(
        code: &str,
        steps: &str,
        declared: Declared,
        fast: bool,
        copies: usize,
    ) -> Result<Self, String> {
        Ok(Self {
            program: Program::new(&[code], fast, copies)?,
            steps: steps.into(),
            declared,
        })
    }

    /// What it does, and what it asks memory for.
    pub fn run(
        &self,
        copy: usize,
        input: &MachineInput,
    ) -> Result<(Outcome, Vec<(u32, u64)>), String> {
        let run = self.program.run(copy, input, true)?;
        let outcome = outcome(&run.ended, &self.steps, &self.declared)?;
        Ok((outcome, run.requests))
    }
}

#[test]
fn bootstrap_receipt_must_name_a_real_panic_step() {
    use crate::bootstrap_native::Ended::{Number, Panic, Value};
    use anvl_runtime::{IntegerWidth, NodeSubject, PanicInfo};

    // Hand-written steps for last have three lets, two drops and two cleanup drops.
    let (source, body) = super::STEPS
        .iter()
        .find(|(source, _)| source.starts_with("fn last("))
        .unwrap();
    let files = one(&source.replacen("fn last(", "fn main(", 1));
    let declared = Declared::of(&compiled(&files).unwrap(), &borrowed(&files));
    let steps = body
        .lines()
        .map(str::trim_start)
        .collect::<Vec<_>>()
        .join("\n")
        .replacen("fn main::last", "fn main::main", 1);
    read(&steps, &declared).unwrap();
    let decode = |ended| outcome(&ended, &steps, &declared);
    let owner = declared.function("main::main").unwrap();
    let node = NodeSubject::new(owner.clone(), 2);
    assert_eq!(
        decode(Panic(2, 2, 0, String::new())),
        Ok(Outcome::Panic(PanicInfo::new(owner, node, DivideByZero)))
    );
    for site in [5, 7, u64::MAX] {
        assert_eq!(
            decode(Panic(site, 2, 0, String::new())).unwrap_err(),
            "no such panic step"
        );
    }
    for wrong in [
        Panic(2, 6, 2 << 32, String::new()),
        Panic(2, 2, 1, String::new()),
        Panic(2, 2, 0, "extra".into()),
    ] {
        assert_eq!(decode(wrong).unwrap_err(), "invalid panic data");
    }
    assert_eq!(
        decode(Number(32, 42)),
        Ok(Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W32,
            value: 42
        }))
    );
    assert_eq!(
        decode(Number(32, (1 << 32) | 42)).unwrap_err(),
        "excess scalar bits"
    );
    assert_eq!(
        decode(Value(0x8000_0000, 42_u32.to_le_bytes().into())).unwrap_err(),
        "expected a scalar result"
    );
}

fn number(value: u128) -> RuntimeValue {
    let width = anvl_runtime::IntegerWidth::W128;
    RuntimeValue::Unsigned { width, value }
}

/// A program that does different things with two numbers. All numbers have 128 bits here, and the
/// program takes the lower ones that it needs.
#[derive(Default)]
struct Ways {
    /// The body of a function for each, with the numbers `a` and `b`.
    bodies: Vec<String>,
    /// What comes out, for a way and two numbers.
    right: Vec<(usize, u128, u128, u128)>,
    /// Why nothing comes out.
    wrong: Vec<(usize, u128, u128, PanicPayload)>,
}

impl Ways {
    fn add(&mut self, body: String) {
        self.bodies.push(body);
    }

    /// The last way has this answer.
    fn answers(&mut self, a: u128, b: u128, answer: Result<u128, PanicPayload>) {
        let way = self.bodies.len() - 1;
        match answer {
            Ok(answer) => self.right.push((way, a, b, answer)),
            Err(why) => self.wrong.push((way, a, b, why)),
        }
    }

    /// Some of the ways as functions, `way0` and so on.
    fn functions(&self, ways: impl IntoIterator<Item = usize>) -> (Vec<usize>, String) {
        let ways: BTreeSet<_> = ways.into_iter().collect();
        let functions = ways.iter().map(|way| {
            let body = &self.bodies[*way];
            format!("fn way{way}(a: u128, b: u128) -> u128 !{{panic}} {{ {body} }}\n")
        });
        let functions = functions.collect();
        (ways.into_iter().collect(), functions)
    }

    /// A program starts slowly on Windows. So everything that comes out right is in a few runs,
    /// and only a failure has its own. `salt` is 0, but nobody can know that before.
    fn check(self) {
        let mut programs = Vec::new();
        for right in self.right.chunks(150) {
            let (_, functions) = self.functions(right.iter().map(|(way, ..)| *way));
            let calls = right
                .iter()
                .map(|(way, a, b, _)| format!("way{way}({a} ^ salt, {b} ^ salt), "));
            let calls: String = calls.collect();
            let count = right.len();
            let answers = right.iter().map(|(.., answer)| number(*answer)).collect();
            programs.push((
                format!(
                    "{functions}fn main(salt: u128) -> [u128; {count}] !{{panic}} {{ [{calls}] }}"
                ),
                vec![(vec![number(0)], Ok(RuntimeValue::Array(answers)))],
            ));
        }
        for wrong in self.wrong.chunks(100) {
            let (ways, functions) = self.functions(wrong.iter().map(|(way, ..)| *way));
            let ways = ways.iter().map(|way| format!("{way} => way{way}(a, b), "));
            let ways: String = ways.collect();
            let inputs = wrong.iter().map(|(way, a, b, why)| {
                (
                    vec![number(*way as u128), number(*a), number(*b)],
                    Err(why.clone()),
                )
            });
            programs.push((
                format!(
                    "{functions}fn main(way: u128, a: u128, b: u128) -> u128 !{{panic}} {{
                        match way {{ {ways} _ => 0, }}
                    }}"
                ),
                inputs.collect(),
            ));
        }
        check(&programs);
    }
}

type Expected = (Vec<RuntimeValue>, Result<RuntimeValue, PanicPayload>);

/// Run each program with all of its arguments, optimized, and as it is only with the first ones.
/// The interpreter has to give the same answers, and it has to see a failure at the same place.
fn check(programs: &[(String, Vec<Expected>)]) {
    const COPIES: usize = 8;
    let files: Vec<_> = programs.iter().map(|(source, _)| one(source)).collect();
    let right = each(&files, |files| {
        compiled(files).unwrap_or_else(|why| panic!("{}\n{why:?}", files[0].1))
    });
    let steps = lowered(&files);
    let codes = each(&steps, |steps| COMPILER.code(steps, TARGET).unwrap());
    let jobs = programs
        .iter()
        .enumerate()
        .flat_map(|(at, (_, inputs))| [(at, true, &inputs[..]), (at, false, &inputs[..1])]);
    let jobs: Vec<_> = jobs.collect();
    let made = each(&jobs, |(at, fast, inputs)| {
        let declared = Declared::of(&right[*at], &borrowed(&files[*at]));
        let verified: VerifiedProgram = read(&steps[*at], &declared).unwrap();
        let copies = inputs.len().min(COPIES);
        let made = Made::new(&codes[*at], &steps[*at], declared, *fast, copies);
        (verified, made.unwrap())
    });
    let runs = jobs
        .iter()
        .zip(&made)
        .flat_map(|((_, fast, inputs), made)| {
            let inputs = inputs.iter().enumerate();
            inputs.map(move |(number, input)| (made, *fast, number, input))
        });
    let runs: Vec<_> = runs.collect();
    let wrong = each(
        &runs,
        |((verified, made), fast, number, (arguments, expected))| {
            let limits = MachineLimits::development();
            let input = MachineInput::new(arguments.clone(), [], [], limits);
            let input = input.unwrap().with_sufficient_resources();
            let found = made
                .run(number % COPIES, &input)
                .map(|(outcome, _)| outcome);
            let said = match &found {
                Ok(Outcome::Return(value)) => Ok(value.clone()),
                Ok(Outcome::Panic(info)) => Err(info.payload().clone()),
                other => panic!("{other:?}"),
            };
            let theirs = SsaInterpreter::new(verified, input).run();
            let right = said == *expected && theirs.outcome() == found.as_ref().ok();
            (!right)
                .then(|| format!("{fast} {arguments:?}: expected {expected:?}, found {found:?}"))
        },
    );
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

macro_rules! each_number {
    ($do:ident) => {
        $do!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128)
    };
}

/// Whole numbers in Rust follow the same rules as in ANVL (INT-001 to INT-003 in the guide), if
/// one asks for the checked operators. So they say what is right.
#[test]
fn operators_follow_the_rules_at_the_limits() {
    let mut ways = Ways::default();
    macro_rules! operators {
        ($($ty:ident)*) => {$(
            let ty = stringify!($ty);
            let less = (0 as $ty).wrapping_sub(1);
            let half = 1 << ($ty::BITS / 2);
            let quarter = $ty::MAX / 2 + 1;
            let few = [$ty::MIN, less, 0, 1, quarter, $ty::MAX];
            let mut pairs: Vec<_> = few.iter().flat_map(|a| few.map(|b| (*a, b))).collect();
            // Their products are just inside or just outside.
            pairs.extend([(half - 1, half + 1), (half, half / 2), (less - half + 1, half / 2), (half, half)]);
            pairs.sort();
            pairs.dedup();
            // Of the failures, only those that are close.
            let close = [
                ($ty::MAX, 1), (quarter, quarter), ($ty::MIN, 1), ($ty::MIN, less), (0, 1), (0, $ty::MIN),
                (half, half / 2), (half, half), (1, 0),
            ];
            let mut both = |sign: &str, checked: fn($ty, $ty) -> Option<$ty>, zero: PanicPayload| {
                ways.add(format!("u128::wrapping_from({ty}::wrapping_from(a) {sign} {ty}::wrapping_from(b))"));
                for (a, b) in &pairs {
                    let why = if *b == 0 { zero.clone() } else { Overflow };
                    let answer = checked(*a, *b).map(|n| n as u128).ok_or(why);
                    if answer.is_ok() || close.contains(&(*a, *b)) {
                        ways.answers(*a as u128, *b as u128, answer);
                    }
                }
            };
            both("+", $ty::checked_add, Overflow);
            both("-", $ty::checked_sub, Overflow);
            both("*", $ty::checked_mul, Overflow);
            both("/", $ty::checked_div, DivideByZero);
            both("%", $ty::checked_rem, DivideByZero);
            both("&", |a, b| Some(a & b), Overflow);
            both("|", |a, b| Some(a | b), Overflow);
            both("^", |a, b| Some(a ^ b), Overflow);
            // Each comparison is one bit.
            let signs = ["==", "!=", "<", "<=", ">", ">="];
            let bits = signs.iter().enumerate().map(|(at, sign)| {
                format!("(if {ty}::wrapping_from(a) {sign} {ty}::wrapping_from(b) {{ {} }} else {{ 0 }})", 1 << at)
            });
            ways.add(bits.collect::<Vec<_>>().join(" + "));
            for (a, b) in &pairs {
                let tests = [a == b, a != b, a < b, a <= b, a > b, a >= b];
                let bits = tests.iter().enumerate().map(|(at, test)| u128::from(*test) << at);
                ways.answers(*a as u128, *b as u128, Ok(bits.sum()));
            }
            ways.add(format!("u128::wrapping_from(~{ty}::wrapping_from(a))"));
            for a in few {
                ways.answers(a as u128, 0, Ok(!a as u128));
            }
            if less < 0 as $ty {
                ways.add(format!("u128::wrapping_from(-{ty}::wrapping_from(a))"));
                for a in few {
                    let answer = a.checked_neg().map(|n| n as u128);
                    ways.answers(a as u128, 0, answer.ok_or(Overflow));
                }
            }
        )*};
    }
    each_number!(operators);
    ways.check();
}

/// The number of bits to shift by can have any type. It counts as it is, before anything makes
/// it narrower.
#[test]
fn numbers_of_every_type_shift() {
    let mut ways = Ways::default();
    macro_rules! shifted {
        ($by:ident: $($ty:ident)*) => {$(
            let (ty, by) = (stringify!($ty), stringify!($by));
            let bits = $ty::BITS;
            let mut numbers: Vec<$by> = vec![0, 1, $by::MIN, $by::MAX, (0 as $by).wrapping_sub(1)];
            for number in [bits - 1, bits].map(u128::from).into_iter().chain([256, 1 << 64]) {
                numbers.extend($by::try_from(number).ok());
            }
            numbers.sort();
            numbers.dedup();
            for (sign, checked) in [("<<", $ty::checked_shl as fn($ty, u32) -> Option<$ty>), (">>", $ty::checked_shr)] {
                ways.add(format!("u128::wrapping_from({ty}::wrapping_from(a) {sign} {by}::wrapping_from(b))"));
                for number in &numbers {
                    // Its highest and its lowest bit are set, and some in between.
                    let value = (1 as $ty) << (bits - 1) | $ty::MAX / 5 << 1 | 1;
                    let answer = checked(value, u32::try_from(*number).unwrap_or(u32::MAX));
                    let answer = answer.map(|n| n as u128).ok_or(InvalidShift);
                    ways.answers(value as u128, *number as u128, answer);
                }
            }
        )*};
    }
    macro_rules! shifts {
        ($($by:ident)*) => {$( shifted!($by: i8 u32 i128); )*};
    }
    each_number!(shifts);
    ways.check();
}

/// Conversions between whole numbers, at the limits of both types (Decision 0051).
#[test]
fn whole_numbers_convert_at_the_limits() {
    let mut ways = Ways::default();
    macro_rules! converted {
        ($from:ident: $($to:ident)*) => {$(
            let (from, to) = (stringify!($from), stringify!($to));
            let limits = [$from::try_from($to::MIN).ok(), $from::try_from($to::MAX).ok()];
            let below = limits[0].and_then(|n| n.checked_sub(1));
            let above = limits[1].and_then(|n| n.checked_add(1));
            let mut numbers = vec![0, $from::MIN, $from::MAX];
            numbers.extend(limits.into_iter().chain([below, above]).flatten());
            numbers.sort();
            numbers.dedup();
            let mut way = |words: &str, answer: fn($from) -> Option<$to>| {
                ways.add(format!("let n = {from}::wrapping_from(a); {words}").replace("TYPE", to));
                for n in &numbers {
                    let answer = answer(*n).map(|n| n as u128).ok_or(Overflow);
                    if answer.is_ok() || [below, above].contains(&Some(*n)) {
                        ways.answers(*n as u128, 77, answer);
                    }
                }
            };
            way("u128::wrapping_from(TYPE(n))", |n| $to::try_from(n).ok());
            way("u128::wrapping_from(TYPE::wrapping_from(n))", |n| Some(n as $to));
            way("u128::wrapping_from(TYPE::saturating_from(n))", |n| {
                Some($to::try_from(n).unwrap_or(if n > 0 { $to::MAX } else { $to::MIN }))
            });
            // 77 stands for no number here.
            way(
                "match TYPE::checked_from(n) { Option::Some(m) => u128::wrapping_from(m), Option::None => b, }",
                |n| Some($to::try_from(n).unwrap_or(77)),
            );
        )*};
    }
    macro_rules! conversions {
        ($($from:ident)*) => {$( converted!($from: u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128); )*};
    }
    each_number!(conversions);
    ways.check();
}

/// Values that are in memory, with results worked out by hand. A change of one must not reach
/// another that began as the same.
const IN_MEMORY: &[(&str, &str)] = &[
    (
        "struct P { a: u32, row: [u32; 4], }
        fn change(old: P, inout new: P) -> u32 !{panic} { new = P { a: new.a + old.a, row: [9, 7, 9, 9] }; old.a * 100 + old.row[1] }
        fn main() -> (u32, u32, u32) !{panic} { var p = P { a: 2, row: [1, 3, 5, 6] }; let old = p; let all = change(old, inout p); (all, p.a, p.row[1]) }",
        "(203, 4, 7)",
    ),
    (
        "fn main() -> ([u8; 3], [u8; 3]) !{panic} {
            var a = [1_u8, 2, 3]; var b = [4_u8, 5, 6];
            for i in 0..3_u8 { let c = a; a = b; b = c; a[0] = a[0] + i; };
            (a, b)
        }",
        "([6, 5, 6], [2, 2, 3])",
    ),
    (
        "struct Name { word: text, n: u32, }
        fn name(word: text) -> Name !{alloc} { Name { word: text::clone(word), n: 1 } }
        fn main() -> text !{alloc} {
            var a = name(\"a\"); var b = name(\"b\"); var c = name(\"c\");
            for i in 0..4_u8 { let first = take a; a = take b; b = take c; c = take first; };
            text::concat(a.word, text::concat(b.word, c.word))
        }",
        "\"bca\"",
    ),
    (
        "fn main() -> ([u8; 2], [[u8; 2]; 2]) !{panic} { var grid = [[1_u8, 2], [3, 4]]; let row = grid[1]; grid[1][0] = 9; grid[0] = row; (row, grid) }",
        "([3, 4], [[3, 4], [9, 4]])",
    ),
    (
        "struct Two { a: [u8; 9], b: [u8; 9], }
        fn main() -> (u8, u8, u8) !{panic} { var two = Two { a: [1; 9], b: [2; 9] }; two.a = two.b; two.b[0] = 5; two.b = two.a; two.a[1] = 7; (two.a[1], two.b[0], two.b[1]) }",
        "(7, 2, 2)",
    ),
    (
        "fn turned(row: [u8; 3]) -> [u8; 3] !{} { [row[2], row[1], row[0]] } fn same(row: [u8; 3]) -> [u8; 3] !{} { row }
        fn main() -> [u8; 3] !{panic} { var row = [1_u8, 2, 3]; row = turned(row); row = same(row); row[1] = 9; row = turned(row); row }",
        "[1, 9, 3]",
    ),
    (
        "enum State { On([u8; 3]), Off(u8), }
        fn main() -> (u8, u8) !{panic} {
            var state = State::On([4, 5, 6]);
            let seen = match take state { State::On(row) => { state = State::Off(9); row[0] }, State::Off(n) => { state = State::Off(n); n }, };
            (seen, match state { State::On(row) => row[1], State::Off(n) => n, })
        }",
        "(4, 9)",
    ),
    (
        "fn main() -> (u8, u8) !{panic} { var a = [1_u8; 20]; let b = [2_u8; 20]; let one = a[0]; let best = if one == 1 { a } else { b }; a[0] = 100; (best[0], a[0]) }",
        "(1, 100)",
    ),
    (
        "fn main() -> (u8, u8) !{panic} { var last = [0_u8; 20]; var now = [1_u8; 20]; loop { last = now; now[3] = now[3] * 2; if now[3] > 20 { break; }; }; (last[3], now[3]) }",
        "(16, 32)",
    ),
    (
        "fn swap(inout a: [u8; 9], inout b: [u8; 9]) !{} { let c = a; a = b; b = c; } fn next(inout n: u32) -> u32 !{panic} { n = n + 1; n * 2 }
        fn both(inout a: [u8; 9], inout b: [u8; 9], inout n: u32) -> u32 !{panic} { swap(inout a, inout b); a[0] = a[0] + 1; let twice = next(inout n); twice + n }
        fn main() -> (u8, u8, u32, u32) !{panic} { var a = [1_u8; 9]; var b = [5_u8; 9]; var n = 3_u32; let all = both(inout a, inout b, inout n); (a[0], b[0], n, all) }",
        "(6, 1, 4, 12)",
    ),
    (
        "enum List { End, More(u32, Box<List>), }
        fn main() -> (u32, List) !{alloc, panic} {
            var list = List::More(1, box(List::More(2, box(List::More(3, box(List::End)))))); var sum = 0_u32;
            for i in 0..2_u8 { list = match take list { List::More(n, rest) => { sum = sum * 10 + n; unbox(take rest) }, List::End => List::End, }; };
            (sum, take list)
        }",
        "(12, #1((3, box #0)))",
    ),
    // A function writes its result, and what it changes, while it still reads the rest.
    (
        "fn turned(row: [u8; 3]) -> [u8; 3] !{} { [row[2], row[0], row[1]] } fn turn(inout row: [u8; 3]) !{} { row = turned(row); }
        fn mixed(inout a: [u8; 3], b: [u8; 3]) !{} { a[0] = b[2]; a[1] = b[0]; a[2] = b[1]; }
        fn main() -> ([u8; 3], [u8; 3], [u8; 3]) !{panic} {
            var row = [1_u8, 2, 3]; for i in 0..4_u8 { row = turned(row); }; let first = row;
            turn(inout row); let second = row; for i in 0..2_u8 { let old = row; mixed(inout row, old); }; (first, second, row)
        }",
        "([3, 1, 2], [2, 3, 1], [3, 1, 2])",
    ),
    // A value can take the place of the one from whose parts it is built. Then a part must not be
    // overwritten before it is read.
    (
        "struct P { a: [u8; 9], b: [u8; 9], }
        fn main() -> (u8, u8) !{panic} { var p = P { a: [1; 9], b: [2; 9] }; for i in 0..3_u8 { p = P { a: p.b, b: p.a }; }; (p.a[0], p.b[0]) }",
        "(2, 1)",
    ),
    (
        "struct P { a: [u8; 9], b: [u8; 9], }
        fn swap(inout p: P) !{} { p = P { a: p.b, b: p.a }; } fn twice(inout p: P) !{} { p = P { a: p.a, b: p.a }; }
        fn main() -> (u8, u8, u8) !{panic} { var p = P { a: [1; 9], b: [2; 9] }; swap(inout p); let first = p.a[0]; twice(inout p); (first, p.a[0], p.b[0]) }",
        "(2, 2, 2)",
    ),
    (
        "struct E { x: u32, y: u32, }
        fn main() -> (u32, u32, u32) !{panic} {
            var row = [E { x: 1, y: 10 }, E { x: 2, y: 20 }, E { x: 3, y: 30 }];
            for i in 0..2_u8 { row = [row[2], row[0], row[1]]; };
            (row[0].x + row[0].y, row[1].x, row[2].y)
        }",
        "(22, 3, 10)",
    ),
    (
        "struct E { x: u32, y: u32, }
        fn main() -> (u32, u32, u32) !{panic} {
            var row = [E { x: 1, y: 10 }, E { x: 2, y: 20 }, E { x: 3, y: 30 }];
            for i in 0..2_u8 { row = [row[1]; 3]; row[1].x = row[1].x + 5; };
            (row[0].x, row[1].x, row[2].x)
        }",
        "(7, 12, 7)",
    ),
    (
        "fn main() -> (u8, u8, u8) !{panic} {
            var all = ([1_u8; 9], [2_u8; 9], [3_u8; 9]);
            for i in 0..4_u8 { all = match all { (a, b, c) => (b, c, a), }; };
            match all { (a, b, c) => (a[0], b[0], c[0]), }
        }",
        "(2, 3, 1)",
    ),
    (
        "enum S { One(u8, [u8; 9]), Two([u8; 9]), Both([u8; 9], [u8; 9]), }
        fn next(s: S) -> S !{panic} { match s { S::One(n, row) => S::Two(row), S::Two(row) => S::Both(row, [row[8]; 9]), S::Both(a, b) => S::Both(b, a), } }
        fn main() -> (u8, u8) !{panic} {
            var s = S::One(7, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
            for i in 0..5_u8 { s = match s { S::One(n, row) => S::Two(row), S::Two(row) => S::Both(row, [row[8]; 9]), S::Both(a, b) => S::Both(b, a), }; };
            for i in 0..2_u8 { s = next(s); };
            match s { S::Both(a, b) => (a[1], b[1]), _ => (0, 0), }
        }",
        "(9, 2)",
    ),
    (
        "struct N { a: text, b: text, n: u8, }
        fn main() -> text !{alloc, panic} {
            var p = N { a: text::clone(\"x\"), b: text::clone(\"yy\"), n: 1 };
            for i in 0..3_u8 { p = match take p { N { a, b, n } => N { a: take b, b: take a, n: n }, }; };
            text::concat(p.a, text::concat(\"-\", p.b))
        }",
        "\"yy-x\"",
    ),
    (
        "struct P { a: [u8; 9], b: [u8; 9], } struct Q { n: u32, p: P, r: P, }
        fn next(inout q: Q) !{panic} { q = Q { n: q.n * 2, p: P { a: q.p.b, b: q.r.a }, r: q.p }; }
        fn main() -> (u32, u8, u8, u8, u8) !{panic} {
            var q = Q { n: 1, p: P { a: [1; 9], b: [2; 9] }, r: P { a: [3; 9], b: [4; 9] } };
            for i in 0..3_u8 { next(inout q); }; q.p = P { a: q.p.b, b: q.r.b }; q.r = q.p;
            (q.n, q.p.a[0], q.p.b[0], q.r.a[0], q.r.b[0])
        }",
        // (1,2)(3,4) (2,3)(1,2) (3,1)(2,3) (1,2)(3,1), and then (2,1)(2,1).
        "(8, 2, 1, 2, 1)",
    ),
    (
        "fn main() -> [u8; 4] !{panic} {
            var grid = [[1_u8, 2, 3, 4], [5, 6, 7, 8]];
            for i in 0..3_usize { grid[i % 2] = [grid[1][3], grid[0][2], grid[(i + 1) % 2][1], grid[i % 2][0]]; };
            grid[0]
        }",
        // First [8, 3, 6, 1], then [8, 6, 3, 5] in the other row.
        "[5, 6, 6, 8]",
    ),
    // The same goes for an update that starts from another array.
    (
        "struct E { x: u32, y: u32, }
        fn main() -> (u32, u32, u32) !{panic} {
            let from = [E { x: 1, y: 10 }, E { x: 2, y: 20 }]; var row = [E { x: 3, y: 30 }, E { x: 4, y: 40 }];
            for i in 0..3_u8 { var next = from; next[0] = row[1]; row = next; row[1].x = row[1].x + row[0].x; };
            (row[0].x, row[1].x, from[0].x)
        }",
        "(8, 10, 1)",
    ),
    // And for the end of a function that gives back several values.
    (
        "struct P { a: [u8; 9], b: [u8; 9], }
        fn f(inout p: P, inout row: [u8; 9], other: P) !{} { row = p.b; p = other; }
        fn main() -> (u8, u8, u8) !{panic} { var p = P { a: [1; 9], b: [2; 9] }; var row = [3_u8; 9]; f(inout p, inout row, P { a: [7; 9], b: [8; 9] }); (row[0], p.a[0], p.b[0]) }",
        "(2, 7, 8)",
    ),
    (
        "struct P { a: [u8; 9], b: [u8; 9], }
        fn f(inout row: [u8; 9], n: u8) -> P !{panic} {
            var first = P { a: [n; 9], b: [2; 9] }; first.a[0] = 5; if n == 1 { return first; };
            let other = P { a: [n + 1; 9], b: [n + 2; 9] }; row = first.b; other
        }
        fn main() -> (u8, u8, u8) !{panic} { var row = [3_u8; 9]; let p = f(inout row, 10); (row[0], p.a[0], p.b[0]) }",
        "(2, 11, 12)",
    ),
    // The first element behind an array is not one of it, for a look and for a change.
    (
        "fn main() -> u8 !{panic} { let row = [1_u8, 2, 3]; var all = 0_u8; for i in 0..4_usize { all = all + row[i]; }; all }",
        "panicked: Bounds",
    ),
    (
        "fn set(inout grid: [[u8; 2]; 3], i: usize, k: usize) !{panic} { grid[i][k] = 9; }
        fn main() -> u8 !{panic} { var grid = [[1_u8, 2], [3, 4], [5, 6]]; set(inout grid, 2, 1); set(inout grid, 1, 2); grid[2][0] }",
        "panicked: Bounds",
    ),
    // Values without any size, functions as values, and arguments of all kinds in one call.
    (
        "struct E {} struct P { e: E, n: u8, f: E, } fn give(e: E) -> E !{} { e }
        fn main() -> (E, u8, P, [unit; 2], [[u8; 0]; 2]) !{} { let p = P { e: E {}, n: 7, f: E {} }; (give(p.e), p.n, p, [(), ()], [[], []]) }",
        "({}, 7, {{}, 7, {}}, [(), ()], [[], []])",
    ),
    (
        "fn two(f: fn(u8) -> u8 !{panic}, n: u8) -> u8 !{panic} { f(f(n)) } fn inc(n: u8) -> u8 !{panic} { n + 1 } fn dec(n: u8) -> u8 !{panic} { n - 1 }
        fn main() -> (u8, u8) !{panic} { let which = 3_u8; (two(if which > 2 { inc } else { dec }, 253), two(dec, 2)) }",
        "(255, 0)",
    ),
    (
        "fn f(a: u8, b: [u8; 3], c: i128, d: text, e: f64, inout g: u16, inout h: [u16; 2], i: bool, j: char) -> (u8, i128, usize, f64, bool, char) !{panic} {
            g = g + 1; h[1] = g; (a + b[2], c - 1, text::byte_len(d), e * 3.0, !i, j)
        }
        fn main() -> ((u8, i128, usize, f64, bool, char), u16, [u16; 2]) !{panic} {
            var g = 5_u16; var h = [1_u16, 2]; let all = f(1, [2, 3, 4], -1, \"abc\", 0.5, inout g, inout h, true, 'x'); (all, g, h)
        }",
        "((5, -2, 3, 1.5, false, 'x'), 6, [1, 6])",
    ),
    (
        "fn stop() -> never !{panic} { panic(\"deep\") } fn main() -> u8 !{panic} { if true { stop() } else { 1 } }",
        "panicked: Explicit(\"deep\")",
    ),
    // Two values are the same if all of their parts are.
    (
        "struct P { a: u32, b: f64, c: [u8; 2], } enum S { One(u8), Two(u8), Three(P, u8), Nil, }
        fn same(a: P, b: P) -> bool !{} { a == b }
        fn main() -> (bool, bool, bool, bool, bool, bool, bool, bool) !{} {
            let p = P { a: 1, b: 1.5, c: [1, 2] };
            (
                same(p, P { a: 1, b: 1.5, c: [1, 2] }), same(p, P { a: 1, b: 1.5, c: [1, 3] }),
                P { a: 1, b: 0.0 / 0.0, c: [1, 2] } == P { a: 1, b: 0.0 / 0.0, c: [1, 2] },
                S::One(1) == S::One(1), S::One(1) == S::Two(1), S::Nil == S::Nil, S::Three(p, 1) == S::Three(p, 2),
                (1_u8, \"a\") != (1_u8, \"b\"),
            )
        }",
        "(true, false, false, true, false, true, false, true)",
    ),
];

/// Some mistakes only show without optimization. LLVM can read a value early because nobody else
/// should write there.
#[test]
fn values_in_memory_stay_apart() {
    right_results(IN_MEMORY, &[Way::Plain, Way::Fast]);
}

/// Functions with their code, worked out by hand. The names of values, addresses and blocks are
/// numbered as they come. A failure says the number of its step in the function times 8, and
/// the number of its reason.
const CODE: &[(&str, &str)] = &[
    (
        "fn part(n: u32) -> u32 !{panic} { 100 / n }",
        r#"define internal fastcc i32 @"main::part"(i32 %v1) #0 {
        b1:
        %t1 = icmp eq i32 %v1, 0
        br i1 %t1, label %fail, label %b2
        b2:
        %v2 = udiv i32 100, %v1
        ret i32 %v2
        fail:
        %why = phi i64 [ 10, %b1 ]
        call void @fail(ptr @"at main::part", i64 %why)
        unreachable
        }"#,
    ),
    (
        "fn largest(a: i64, b: i64) -> i64 !{} { if a > b { a } else { b } }",
        r#"define internal fastcc i64 @"main::largest"(i64 %v1, i64 %v2) #0 {
        b1:
        %t1 = icmp sgt i64 %v1, %v2
        br i1 %t1, label %b2, label %b3
        b2:
        br label %b4
        b3:
        br label %b4
        b4:
        %v3 = phi i64 [ %v1, %b2 ], [ %v2, %b3 ]
        ret i64 %v3
        }"#,
    ),
    // The array comes as an address, and nobody writes there.
    (
        "fn sum(row: [u32; 8]) -> u64 !{panic} { var all = 0_u64; for i in 0..8_usize { all = all + u64(row[i]); }; all }",
        r#"define internal fastcc i64 @"main::sum"(ptr noalias readonly %v1) #0 {
        b1:
        br label %b2
        b2:
        %v2 = phi i64 [ 0, %b1 ], [ %v3, %b3 ]
        %v4 = phi i64 [ 0, %b1 ], [ %t1, %b3 ]
        %t2 = icmp ult i64 %v4, 8
        br i1 %t2, label %b4, label %b5
        b4:
        %t3 = icmp uge i64 %v4, 8
        br i1 %t3, label %fail, label %b6
        b5:
        ret i64 %v2
        b6:
        %t4 = mul i64 %v4, 4
        %t5 = getelementptr i8, ptr %v1, i64 %t4
        %v5 = load i32, ptr %t5
        %t6 = zext i32 %v5 to i64
        %t7 = call { i64, i1 } @llvm.uadd.with.overflow.i64(i64 %v2, i64 %t6)
        %t8 = extractvalue { i64, i1 } %t7, 1
        br i1 %t8, label %fail, label %b3
        b3:
        %v3 = extractvalue { i64, i1 } %t7, 0
        %t1 = add i64 %v4, 1
        br label %b2
        fail:
        %why = phi i64 [ 36, %b4 ], [ 57, %b6 ]
        call void @fail(ptr @"at main::sum", i64 %why)
        unreachable
        }"#,
    ),
    // The caller says where it wants the text. What nobody else gets is given back.
    (
        "struct Pair { name: text, n: u8, }
        fn shout(take pair: Pair) -> text !{alloc} { match take pair { Pair { name, n: _ } => text::concat(name, \"!\"), } }",
        r#"define internal fastcc void @"main::shout"(ptr noalias %out, ptr noalias readonly %v1) #0 {
        b1:
        call void @join_texts(ptr %out, ptr %v1, ptr @"main::shout 1")
        call void @drop_text(ptr %v1)
        ret void
        }
        @"main::shout 1." = private constant [1 x i8] c"!"
        @"main::shout 1" = private constant { ptr, i64, i64 } { ptr @"main::shout 1.", i64 1, i64 0 }"#,
    ),
    // The array of the caller is changed where it is.
    (
        "fn set(inout row: [u32; 8], i: usize) !{panic} { row[i] = 5; }",
        r#"define internal fastcc void @"main::set"(ptr noalias %v1, i64 %v2) #0 {
        b1:
        %t1 = icmp uge i64 %v2, 8
        br i1 %t1, label %fail, label %b2
        b2:
        %t2 = mul i64 %v2, 4
        %t3 = getelementptr i8, ptr %v1, i64 %t2
        store i32 5, ptr %t3
        ret void
        fail:
        %why = phi i64 [ 12, %b1 ]
        call void @fail(ptr @"at main::set", i64 %why)
        unreachable
        }"#,
    ),
    // The number of the case, and what it holds behind that.
    (
        "fn above(n: i8) -> Option<i8> !{} { if n > 1 { Option::Some(n) } else { Option::None } }",
        r#"define internal fastcc void @"main::above"(ptr noalias %out, i8 %v1) #0 {
        b1:
        %t1 = icmp sgt i8 %v1, 1
        br i1 %t1, label %b2, label %b3
        b2:
        store i32 0, ptr %out
        %t2 = getelementptr i8, ptr %out, i64 4
        store i8 %v1, ptr %t2
        br label %b4
        b3:
        call void @copy(ptr %out, ptr @"main::above 1", i64 8)
        br label %b4
        b4:
        ret void
        }
        @"main::above 1" = private constant [8 x i8] c"\01\00\00\00\00\00\00\00", align 4"#,
    ),
    // What it wants comes before the first step, and what it promises behind the last one.
    (
        "fn small(n: u32) -> u32 !{panic} requires n < 10; ensures result > n; { n + 1 }",
        r#"define internal fastcc i32 @"main::small"(i32 %v1) #0 {
        b1:
        %t1 = icmp ult i32 %v1, 10
        br i1 %t1, label %b2, label %clause0
        b2:
        %t2 = call { i32, i1 } @llvm.uadd.with.overflow.i32(i32 %v1, i32 1)
        %t3 = extractvalue { i32, i1 } %t2, 1
        br i1 %t3, label %fail, label %b3
        b3:
        %v2 = extractvalue { i32, i1 } %t2, 0
        %t4 = icmp ugt i32 %v2, %v1
        br i1 %t4, label %b4, label %clause1
        b4:
        ret i32 %v2
        fail:
        %why = phi i64 [ 33, %b2 ]
        call void @fail(ptr @"at main::small", i64 %why)
        unreachable
        clause0:
        call void @clause(ptr @"at main::small", i64 2, i64 0)
        unreachable
        clause1:
        call void @clause(ptr @"at main::small", i64 6, i64 4294967296)
        unreachable
        }"#,
    ),
];

/// The same code, with the values `%v`, the other results `%t`, the rooms `%s` and the blocks `b`
/// numbered as they come.
fn renumbered(code: &str) -> String {
    let mut known: HashMap<char, Vec<&str>> = HashMap::new();
    let mut result = String::new();
    let mut rest = code;
    while let Some(first) = rest.chars().next() {
        // A name starts behind `%`, and that of a block also at the start of a line.
        let percent = first == '%';
        let start = percent || result.is_empty() || result.ends_with('\n');
        let name = &rest[usize::from(percent)..];
        let kind = name.chars().next().unwrap_or(' ');
        let digits = name.get(1..).unwrap_or("");
        let end = digits
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(digits.len());
        if start && end > 0 && (kind == 'b' || (percent && "vtsm".contains(kind))) {
            let names = known.entry(kind).or_default();
            let at = names.iter().position(|known| *known == &digits[..end]);
            let at = at.unwrap_or_else(|| {
                names.push(&digits[..end]);
                names.len() - 1
            });
            result += &format!("{}{kind}{}", if percent { "%" } else { "" }, at + 1);
            rest = &name[1 + end..];
        } else {
            result.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    result
}

#[test]
fn functions_become_this_code() {
    let main = "\nfn main() -> unit !{} {}";
    let programs = CODE
        .iter()
        .map(|(source, _)| one(&format!("{source}{main}")));
    let programs: Vec<_> = programs.collect();
    let mut wrong = String::new();
    for ((source, expected), steps) in CODE.iter().zip(lowered(&programs)) {
        let code = COMPILER.code(&steps, TARGET).unwrap();
        // What belongs to the program comes before the first function, and `main` last.
        let start = code
            .rfind("\ndefine internal fastcc void @\"main::main\"")
            .unwrap();
        let start = code[..start].rfind("\ndefine internal fastcc ").unwrap();
        let end = code
            .rfind("\ndefine internal fastcc void @\"main::main\"")
            .unwrap();
        let lines = code[start..end].lines().map(str::trim_start);
        let lines: Vec<_> = lines
            .filter(|line| !line.is_empty() && !line.starts_with(';'))
            .collect();
        let found = renumbered(&lines.join("\n"));
        let expected: Vec<_> = expected.lines().map(str::trim_start).collect();
        if found != expected.join("\n") {
            wrong += &format!("{source}\n{found}\n\n");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

/// Numbers of every type come in as they are, and so does a text.
#[test]
fn arguments_arrive_as_they_are() {
    use RuntimeValue as V;
    use anvl_runtime::IntegerWidth as W;
    let unsigned = |width, value| V::Unsigned { width, value };
    let signed = |width, value| V::Signed { width, value };
    let types = "u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 bool char f32 f64 unit";
    let types: Vec<_> = types.split(' ').collect();
    let names = (0..types.len()).map(|at| format!("a{at}"));
    let names: Vec<_> = names.collect();
    let takes = names
        .iter()
        .zip(&types)
        .map(|(name, ty)| format!("{name}: {ty}"));
    let numbers = format!(
        "fn main({}) -> ({}) !{{}} {{ ({}) }}",
        takes.collect::<Vec<_>>().join(", "),
        types.join(", "),
        names.join(", ")
    );
    let largest = vec![
        unsigned(W::W8, 0xfe),
        unsigned(W::W16, 0xfedc),
        unsigned(W::W32, 0xfedc_ba98),
        unsigned(W::W64, 0xfedc_ba98_7654_3210),
        unsigned(W::W128, u128::MAX - 5),
        unsigned(W::Pointer64, 0xfedc_ba98_7654_3210),
        signed(W::W8, -2),
        signed(W::W16, -300),
        signed(W::W32, i128::from(i32::MIN)),
        signed(W::W64, i128::from(i64::MIN) + 1),
        signed(W::W128, i128::MIN + 7),
        V::Bool(true),
        V::Character('\u{10ffff}'),
        V::Float32(0x8000_0001),
        V::Float64(0x7ff0_0000_0000_0000),
        V::Unit,
    ];
    let given = V::Tuple(largest.clone().into());
    let text = |word: &str| V::Text(word.into());
    let texts = ["", "aé水\0\n", &"ab".repeat(20_000)]
        .map(|word| (vec![text(word)], Ok(text(&format!("{word}.")))));
    check(&[
        (numbers, vec![(largest, Ok(given))]),
        (
            "fn main(word: text) -> text !{alloc} { text::concat(word, \".\") }".into(),
            texts.into(),
        ),
        // Each kind of plain result alone.
        (
            "fn main(n: i128) -> i128 !{panic} { n - 1 }".into(),
            vec![(
                vec![signed(W::W128, -(1 << 90))],
                Ok(signed(W::W128, -(1 << 90) - 1)),
            )],
        ),
        (
            "fn main(n: f32) -> f32 !{} { -n }".into(),
            vec![(
                vec![V::Float32(1.5_f32.to_bits())],
                Ok(V::Float32((-1.5_f32).to_bits())),
            )],
        ),
        (
            "fn main(n: f64) -> f64 !{} { n / 0.0 - n / 0.0 }".into(),
            vec![(
                vec![V::Float64(1.0_f64.to_bits())],
                Ok(V::Float64(0x7ff8_0000_0000_0000)),
            )],
        ),
        (
            "fn main(there: bool) -> bool !{} { !there }".into(),
            vec![(vec![V::Bool(false)], Ok(V::Bool(true)))],
        ),
        (
            "fn main(a: i8, b: i8) -> i8 !{panic} { a - b }".into(),
            vec![(
                vec![signed(W::W8, -100), signed(W::W8, 28)],
                Ok(signed(W::W8, -128)),
            )],
        ),
    ]);
}

/// The steps of a function as the driver gives them to llvm.anvl. A number is twice the way from
/// the last new one, or one less if it leads back: `!` is 0, `"` is 1, `#` is 2 and `$` is 3.
#[test]
fn steps_get_shorter() {
    let long = "fn main::part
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
let 5 copy number 7 : u32
let 6 copy tuple 4 5 5 4 : (u32,u32,u32,u32)
return 6
failures 2
block 3
in 7 copy reason
raise 7
";
    // Only one way leads to the block 2. So 4 is another name for 3 there.
    let short = "fn main::part
takes read copy u32
gives u32
does panic
failures 2
!block #
#!in # copy u32
!!let # copy number * : u32
#100;!let # copy try_binary divide # # : u32
#\"$!try # #
!\"\"\"$'7;!let # copy tuple & : (u32,u32,u32,u32)
#%&\"\"&!return #
!
";
    assert_eq!(Compiler::code_inputs(long).unwrap(), [short]);
}

/// Functions with thousands of steps. What they give is worked out here in the same order.
#[test]
fn a_function_can_be_long() {
    let mut sum = 1;
    let mut added = String::new();
    for i in 0..3000_u64 {
        added += &format!("n = n + {};\n", i * 7 % 10);
        sum += i * 7 % 10;
    }
    // Ways that part and meet again, next to a text and a table that change on them.
    let (mut n, mut word, mut row) = (0, String::new(), [0; 5]);
    let mut tests = String::new();
    for i in 0..500 {
        let (by, rest) = (i % 7 + 2, i % 3);
        tests += &format!(
            "if n % {by} == {rest} {{ n = n + 1; word = text::concat(word, \"{}\"); }} else {{ row[n % 5] = {i}; }};\n",
            i % 10
        );
        if n % by == rest {
            n += 1;
            word += &(i % 10).to_string();
        } else {
            row[n % 5] = i;
        }
    }
    let loops = |i: usize| format!("for k in 0..{}_u32 {{ n = n ^ (k + {i}); }};\n", i % 5);
    let looped = (0..300).fold(9, |n, i| (0..i % 5).fold(n, |n, k| n ^ (k + i)));
    let programs = [
        (
            format!("fn main() -> u64 !{{panic}} {{ var n = 1_u64;\n{added} n }}"),
            sum.to_string(),
        ),
        (
            format!(
                "fn main() -> (usize, text, [usize; 5]) !{{alloc, panic}} {{
                var n = 0_usize; var word = text::clone(\"\"); var row = [0_usize; 5];\n{tests} (n, take word, row) }}"
            ),
            format!("({n}, {word:?}, {row:?})"),
        ),
        (
            format!(
                "fn main() -> u32 !{{panic}} {{ var n = 9_u32;\n{} n }}",
                (0..300).map(loops).collect::<String>()
            ),
            looped.to_string(),
        ),
    ];
    let programs = programs.each_ref();
    let programs = programs.map(|(source, result)| (source.as_str(), result.as_str()));
    right_results(&programs, &[Way::Plain, Way::Fast]);
}

/// The code of a program can be longer than one run can write.
#[test]
fn long_code_comes_in_parts() {
    // From 128 on, only the nearest number fits. A conversion is short, and its code is long.
    let step = "n = n + 1; n = i64::saturating_from(i8::saturating_from(i64::saturating_from(i8::saturating_from(n))));";
    let source = format!(
        "fn main() -> i64 !{{panic}} {{ var n = 5_i64; {} n }}",
        step.repeat(190)
    );
    let steps = lowered(&[one(&source)]).remove(0);
    let [input] = &Compiler::code_inputs(&steps).unwrap()[..] else {
        panic!("one function is one input");
    };
    let mut parts = String::new();
    let mut first = 0;
    let mut count = 0;
    loop {
        let part = COMPILER.ask(&[format!("code {first}\n{input}")]).remove(0);
        count += 1;
        let Some((part, next)) = part.rsplit_once("\nnext ") else {
            parts += &part;
            break;
        };
        parts += part;
        let next = next.trim_end().parse().unwrap();
        assert!(next > first, "it does not go on");
        first = next;
    }
    assert!(count > 1, "all of it fits into one part");
    assert!(COMPILER.code(&steps, TARGET).unwrap().ends_with(&parts));
    let answer = Ok(RuntimeValue::Signed {
        width: anvl_runtime::IntegerWidth::W64,
        value: 127,
    });
    check(&[(source, vec![(vec![], answer)])]);
}

/// What is too large, or what nobody can give to a program.
#[test]
fn what_cannot_be_built_is_refused() {
    // 16 MiB are the most for one function.
    let row = |length: usize| {
        format!(
            "fn main() -> u8 !{{panic}} {{ var row = [1_u8; {length}]; row[3] = 7; row[3] + row[4] }}"
        )
    };
    let many = format!(
        "fn main() -> u64 !{{panic}} {{ var n = 1_u64; {} n }}",
        "n = n * 3 + 1 - n; ".repeat(2500)
    );
    let cases = [
        (row(16 * 1024 * 1024), ""),
        (row(16 * 1024 * 1024 + 1), "refused stack main::main"),
        (many, "refused size main::main"),
        (
            "fn main(row: [u8; 2]) -> u8 !{} { row[0] }".into(),
            "refused main",
        ),
        (
            "fn main(a: text, b: text) -> bool !{} { a == b }".into(),
            "refused main",
        ),
        ("fn main(inout n: u8) !{} { n = 1; }".into(), "refused main"),
    ];
    let programs = cases.iter().map(|(source, _)| one(source));
    for ((source, expected), steps) in cases.iter().zip(lowered(&programs.collect::<Vec<_>>())) {
        let found = COMPILER.code(&steps, TARGET).err().unwrap_or_default();
        let source: String = source.chars().take(100).collect();
        assert_eq!(found.trim_end(), *expected, "{source}");
    }
}

/// The names of all functions are longer than one input has room for. So the numbers of their
/// steps come in several parts. A failure in the last file has to have the right place.
#[test]
fn a_program_can_have_thousands_of_functions() {
    let name = |file: &str, i: usize| format!("one_of_many_things_that_{file}_does_{i}");
    let part = |file: &str| {
        let own = (0..700).map(|i| {
            let name = name(file, i);
            format!("pub fn {name}(n: u32) -> u32 !{{panic}} {{ n + {i} }}\n")
        });
        format!("module {file};\n{}", own.collect::<String>())
    };
    let used = [("c", 699), ("a", 3), ("b", 5)];
    let uses = used.map(|(file, i)| format!("use {file}::{};\n", name(file, i)));
    let calls = used.map(|(file, i)| name(file, i));
    let run = |numbers: [u32; 3]| {
        let calls = std::iter::zip(&calls, numbers);
        let calls = calls.map(|(name, n)| format!("call({name}, {n})"));
        let main = format!(
            "module main;\n{}fn call(f: fn(u32) -> u32 !{{panic}}, n: u32) -> u32 !{{panic}} {{ f(n) }}
            fn main() -> u32 !{{panic}} {{ {} }}\n",
            uses.concat(),
            calls.collect::<Vec<_>>().join(" + ")
        );
        let files = files(&(main + &part("a") + &part("b") + &part("c")));
        let compiled = compiled(&files).unwrap();
        let borrowed = borrowed(&files);
        let steps = COMPILER.apart(&borrowed, &COMPILER.inputs(&borrowed));
        assert_eq!(functions(&steps).len(), 2102);
        let mine = result(&steps, &files, &compiled, &[Way::Rust, Way::Plain]);
        assert_eq!(mine, Ok(interpreted(&compiled.program)));
        (steps, mine.unwrap())
    };
    let (steps, right) = run([1, 2, 3]);
    assert_eq!(right, "713");
    let (_, failed) = run([u32::MAX, 2, 3]);
    assert_eq!(failed, "panicked: Overflow");
    // The runtime can look for a function by its address. So their table has the order of the
    // code, not the one in which the program names them.
    let code = COMPILER.code(&steps, TARGET).unwrap();
    let (_, table) = code
        .split_once("@anvl_native_functions = constant [3 x ptr] [\n")
        .unwrap();
    let table: Vec<_> = table.lines().take(3).collect();
    let expected = [("a", 3), ("b", 5), ("c", 699)];
    let expected = expected.map(|(file, i)| format!("  ptr @\"{file}::{}\"", name(file, i)));
    assert_eq!(table.join("\n"), expected.join(",\n") + "]");

    // Count the original steps in file order, including the cleanup after "failures".
    // The cleanup is written out in full here, so its summary adds nothing.
    let mut places = code.lines().filter(|line| line.starts_with("@\"at "));
    let mut first = 0_usize;
    let mut count = 0;
    let mut name_bytes = 0;
    for line in steps.lines() {
        if let Some(function) = line.strip_prefix("fn ") {
            let expected = format!("@\"at {function}\" = private constant i64 {first}");
            assert_eq!(places.next(), Some(expected.as_str()));
            count += 1;
            name_bytes += function.len();
        } else if line.starts_with("let ") || line.starts_with("do ") {
            first += 1;
        }
    }
    assert_eq!(count, 2102);
    assert_eq!(places.next(), None);
    // Even the names alone must exceed one compiler input.
    assert!(name_bytes > 65_536);
}

/// The runtime notices if something is not given back, or twice. So the results of the other
/// tests also say that all of this happens once.
#[test]
fn each_drop_is_needed() {
    let source = "struct P { name: text, n: u32, }
        enum Chain { One(text), More(P, Box<Chain>), }
        fn longer(take chain: Chain, name: text) -> Chain !{alloc} { Chain::More(P { name: text::clone(name), n: 1 }, box(take chain)) }
        fn first(take chain: Chain) -> text !{} { match take chain { Chain::More(p, _) => match take p { P { name, n: _ } => take name, }, Chain::One(name) => take name, } }
        fn main() -> usize !{alloc, panic} {
            var chain = Chain::One(text::clone(\"xyz\")); var word = text::clone(\"a\");
            for i in 0..3_u8 { word = text::concat(word, \"b\"); chain = longer(take chain, word); };
            let name = first(take chain); let more = box(text::concat(name, word));
            text::byte_len(name) + text::byte_len(unbox(take more))
        }";
    let files = one(source);
    let compiled = compiled(&files).unwrap();
    let steps = lowered(std::slice::from_ref(&files)).remove(0);
    let code = COMPILER.code(&steps, TARGET).unwrap();
    let lines: Vec<_> = code.lines().collect();
    let functions = lines
        .iter()
        .position(|line| line.contains("fastcc void @\"main::longer\""));
    let mut broken = vec![("as it is".to_string(), code.clone())];
    for at in functions.unwrap()..lines.len() {
        if lines[at].starts_with("  call void @drop") {
            for times in [0, 2] {
                let same = std::iter::repeat_n(&lines[at], times);
                let changed = lines[..at].iter().chain(same).chain(&lines[at + 1..]);
                let changed = changed.copied().collect::<Vec<_>>().join("\n");
                let near = lines[at - 3..at + 3].join("\n");
                broken.push((format!("{times} times: {}\nin\n{near}", lines[at]), changed));
            }
        }
    }
    assert!(broken.len() > 10, "{}", broken.len());
    let ended = each(&broken, |(_, code)| {
        let program = Program::new(&[code], false, 1).unwrap();
        let run = program.run(0, &crate::bootstrap_steps::no_input(), false)?;
        let declared = Declared::of(&compiled, &borrowed(&files));
        outcome(&run.ended, &steps, &declared)
    });
    // Four letters, and then twice as many.
    let right = ended[0].as_ref().map(crate::bootstrap_steps::shown);
    assert_eq!(right.as_deref(), Ok("12"));
    let unnoticed = broken.iter().zip(&ended).skip(1);
    let unnoticed = unnoticed.filter(|(_, ended)| ended.is_ok());
    let unnoticed: Vec<_> = unnoticed.map(|((what, _), _)| what.as_str()).collect();
    assert!(unnoticed.is_empty(), "{}", unnoticed.join("\n\n"));
}
