//! Programs split across files that the caller lists with `--module NAME=FILE`.
//! Expected values are worked out by hand beside each case.
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Project(PathBuf);

impl Project {
    fn new(files: &[(&str, &str)]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "anvl-modules-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        for (name, source) in files {
            fs::write(dir.join(name), source).unwrap();
        }
        Self(dir)
    }

    fn module(&self, name: &str, file: &str) -> String {
        format!("{name}={}", self.0.join(file).display())
    }

    /// Module `a::b` lives in `a_b.anvl`. `main` is always `main.anvl`.
    fn call(&self, command: &str, modules: &[&str], extra: &[&str]) -> Output {
        let mut process = Command::new(env!("CARGO_BIN_EXE_anvl"));
        process.arg(command).arg(self.0.join("main.anvl"));
        for name in modules {
            let file = format!("{}.anvl", name.replace("::", "_"));
            process.args(["--module", &self.module(name, &file)]);
        }
        process.args(extra).output().unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Both interpreters must agree in either module order and with one or more
/// compiler workers.
fn expect(case: &str, files: &[(&str, &str)], modules: &[&str], expected: &str) {
    let project = Project::new(files);
    let reversed = modules.iter().rev().copied().collect::<Vec<_>>();
    for (order, workers) in [(modules, "1"), (&reversed, "1"), (modules, "4")] {
        let output = project.call(
            "run",
            order,
            &["--compare-ssa", "--compare-lowered", "--workers", workers],
        );
        let error = text(&output.stderr);
        assert!(output.status.success(), "{case} {order:?}: {error}");
        assert_eq!(
            text(&output.stdout),
            format!("{expected}\n"),
            "{case} {order:?} workers={workers}"
        );
        assert!(error.lines().any(|line| line == "ssa: matched"), "{error}");
        assert!(
            error.lines().any(|line| line == "lowered: matched"),
            "{error}"
        );
        let checked = project.call("check", order, &[]);
        assert!(checked.status.success(), "{}", text(&checked.stderr));
        assert_eq!(checked.stdout, b"checked: main\n");
    }
}

#[test]
fn each_module_calls_its_own_private_helper() {
    // 1 + 10 + 100. Module names sort on both sides of `main`, so using
    // another module's `helper` changes at least one digit.
    expect(
        "private names",
        &[
            (
                "main.anvl",
                "module main;\nuse alpha::value as low;\nuse zeta::value as high;\nfn helper() -> u32 { 100_u32 }\nfn main() -> u32 !{panic} { low() + high() + helper() }\n",
            ),
            (
                "alpha.anvl",
                "module alpha;\nfn helper() -> u32 { 1_u32 }\npub fn value() -> u32 !{} { helper() }\n",
            ),
            (
                "zeta.anvl",
                "module zeta;\nfn helper() -> u32 { 10_u32 }\npub fn value() -> u32 !{} { helper() }\n",
            ),
        ],
        &["alpha", "zeta"],
        "111",
    );
}

#[test]
fn records_enums_constants_and_aliases_cross_files() {
    // 3 * (6*6 + 4*5 + 0) = 168.
    expect(
        "nominal imports",
        &[
            (
                "main.anvl",
                "module main;
use shapes::{Rect, Shape, SCALE, Area as Size, area};
fn main() -> Size !{panic} {
    let r = Rect { w: 4_u32, h: 5_u32 };
    SCALE * (area(Shape::Square(6_u32)) + area(Shape::Block(r)) + area(Shape::Empty))
}
",
            ),
            (
                "shapes.anvl",
                "module shapes;
pub struct Rect { pub w: u32, pub h: u32, }
pub enum Shape { Empty, Square(u32), Block(Rect), }
pub const SCALE: u32 = 3_u32;
pub type Area = u32;
pub fn area(s: Shape) -> Area !{panic} {
    match s { Shape::Empty => 0_u32, Shape::Square(n) => n * n, Shape::Block(r) => r.w * r.h, }
}
",
            ),
        ],
        &["shapes"],
        "168",
    );
    // The match and its arms are in the importing file: 2*100 + 7.
    expect(
        "match an imported enum",
        &[
            (
                "main.anvl",
                "module main;
use tokens::{Token, next};
fn weigh(t: Token) -> u32 !{panic} {
    match t { Token::Number(n) => n, Token::End => 100_u32, }
}
fn main() -> u32 !{panic} { weigh(next(0_u32)) + weigh(next(7_u32)) + weigh(Token::End) }
",
            ),
            (
                "tokens.anvl",
                "module tokens;
pub enum Token { Number(u32), End, }
pub fn next(n: u32) -> Token !{} { if n == 0_u32 { Token::End } else { Token::Number(n) } }
",
            ),
        ],
        &["tokens"],
        "207",
    );
}

#[test]
fn record_variants_and_numeric_aliases_cross_files() {
    // The constructor and the alias conversions use imported names:
    // 300 saturates to 255 in u8, 5 fits, and 6*7 = 42. Total 302.
    expect(
        "aliases and record variants",
        &[
            (
                "main.anvl",
                "module main;
use kinds::{Kind, Small as Tiny, weight};
fn main() -> u32 !{panic} {
    u32(Tiny::saturating_from(300_u32)) + u32(Tiny(5_u32))
        + weight(Kind::Sized { high: 7_u32, wide: 6_u32 })
}
",
            ),
            (
                "kinds.anvl",
                "module kinds;
pub type Small = u8;
pub enum Kind { Bare, Sized { wide: u32, high: u32, }, }
pub fn weight(k: Kind) -> u32 !{panic} {
    match k { Kind::Bare => 0_u32, Kind::Sized { wide, high } => wide * high, }
}
",
            ),
        ],
        &["kinds"],
        "302",
    );
}

#[test]
fn function_values_errors_and_contracts_cross_files() {
    // half(20) = 10 through a function value, then half(10) = 5 through `?`.
    // half(5) is odd, so the last call takes the error branch: 10 + 5 + 100.
    expect(
        "calls",
        &[
            (
                "main.anvl",
                "module main;
use maths::half;
fn twice(n: u32) -> Result<u32, u32> !{panic} { let first = half(n)?; half(first) }
fn value(take r: Result<u32, u32>) -> u32 { match r { Result::Ok(n) => n, Result::Err(_) => 100_u32, } }
fn apply(f: fn(u32) -> Result<u32, u32> !{panic}, n: u32) -> u32 !{panic} { value(f(n)) }
fn main() -> u32 !{panic} { apply(half, 20_u32) + value(twice(20_u32)) + value(half(5_u32)) }
",
            ),
            (
                "maths.anvl",
                "module maths;
pub fn half(n: u32) -> Result<u32, u32> !{panic}
    requires n < 1000_u32;
{
    if n % 2_u32 == 0_u32 { Result::Ok(n / 2_u32) } else { Result::Err(n) }
}
",
            ),
        ],
        &["maths"],
        "115",
    );
    // The imported contract still runs: 1000 is outside its bound.
    let project = Project::new(&[
        (
            "main.anvl",
            "module main;\nuse maths::small;\nfn main(n: u32) -> u32 !{panic} { small(n) }\n",
        ),
        (
            "maths.anvl",
            "module maths;\npub fn small(n: u32) -> u32 !{panic}\n    requires n < 1000_u32;\n{ n }\n",
        ),
    ]);
    let inside = project.call("run", &["maths"], &["--compare-ssa", "999"]);
    assert_eq!(inside.stdout, b"999\n", "{}", text(&inside.stderr));
    let outside = project.call("run", &["maths"], &["--compare-ssa", "1000"]);
    assert!(!outside.status.success());
    assert!(outside.stdout.is_empty());
    assert!(
        text(&outside.stderr).to_lowercase().contains("contract"),
        "{}",
        text(&outside.stderr)
    );
}

#[test]
fn a_constant_can_use_a_constant_from_another_file() {
    // SIDE = 12, AREA = 12*12 = 144, main adds them.
    expect(
        "constant chain",
        &[
            (
                "main.anvl",
                "module main;\nuse area::AREA;\nuse side::SIDE;\nconst TOTAL: u32 = AREA + SIDE;\nfn main() -> u32 !{} { TOTAL }\n",
            ),
            (
                "area.anvl",
                "module area;\nuse side::SIDE;\npub const AREA: u32 = SIDE * SIDE;\n",
            ),
            ("side.anvl", "module side;\npub const SIDE: u32 = 12_u32;\n"),
        ],
        &["area", "side"],
        "156",
    );
}

#[test]
fn generic_types_and_functions_cross_files() {
    // swap(3, 8) = (8, 3), then 8*10 + 3. `text` uses a second instance.
    expect(
        "generics",
        &[
            (
                "main.anvl",
                "module main;
use pairs::{Pair, swap};
fn main() -> u32 !{panic} {
    let a: Pair<u32> = Pair { left: 3_u32, right: 8_u32 };
    let b: Pair<text> = Pair { left: \"a\", right: \"bcd\" };
    let p = swap(take a);
    let q = swap(take b);
    if q.left == \"bcd\" && q.right == \"a\" { p.left * 10_u32 + p.right } else { 0_u32 }
}
",
            ),
            (
                "pairs.anvl",
                "module pairs;
pub struct Pair<T> { pub left: T, pub right: T, }
pub fn swap<T>(take p: Pair<T>) -> Pair<T> !{} {
    match take p { Pair { left, right } => Pair { left: take right, right: take left }, }
}
",
            ),
        ],
        &["pairs"],
        "83",
    );
}

#[test]
fn library_collections_are_shared_between_files() {
    // tally.anvl updates a map that main.anvl owns: tea twice, milk once.
    // 1 vector item * 1000 + 2 teas * 100 + 1 milk * 10 + 2 keys.
    expect(
        "collections",
        &[
            (
                "main.anvl",
                "module main;
use map::{Map, map_copy_u32, map_get, map_len, map_new, map_text_order};
use tally::add;
use vec::{Vec, vec_len, vec_new, vec_push};
fn count(take m: Map<text, u32>, word: text) -> (Map<text, u32>, u32) !{alloc, panic} {
    match map_get(take m, word, map_text_order, map_copy_u32) {
        (rest, found) => (take rest, match found { Option::Some(n) => n, Option::None => 0_u32, }),
    }
}
fn main() -> u32 !{alloc, panic} {
    var m: Map<text, u32> = map_new();
    m = add(take m, \"tea\");
    m = add(take m, \"milk\");
    m = add(take m, \"tea\");
    let keys = u32(map_len(m));
    var v: Vec<u32> = vec_new();
    v = vec_push(take v, 5_u32);
    let total = u32(vec_len(v)) * 1000_u32 + keys;
    match count(take m, \"tea\") {
        (rest, teas) => match count(take rest, \"milk\") { (_, milks) => total + teas * 100_u32 + milks * 10_u32, },
    }
}
",
            ),
            (
                "tally.anvl",
                "module tally;
use map::{Map, map_copy_u32, map_get, map_put, map_text_order};
pub fn add(take m: Map<text, u32>, word: text) -> Map<text, u32> !{alloc, panic} {
    match map_get(take m, word, map_text_order, map_copy_u32) {
        (rest, found) => {
            let next = match found { Option::Some(n) => n + 1_u32, Option::None => 1_u32, };
            map_put(take rest, text::clone(word), next, map_text_order)
        },
    }
}
",
            ),
            ("map.anvl", include_str!("../../../library/map.anvl")),
            ("vec.anvl", include_str!("../../../library/vec.anvl")),
        ],
        &["tally", "map", "vec"],
        "1212",
    );
}

#[test]
fn nested_paths_reexports_and_cycles_resolve() {
    expect(
        "re-export",
        &[
            (
                "main.anvl",
                "module main;\nuse facade::depth;\nfn main() -> u32 !{} { depth() }\n",
            ),
            (
                "facade.anvl",
                "module facade;\npub use deep::inner::{level as depth};\n",
            ),
            (
                "deep_inner.anvl",
                "module deep::inner;\npub fn level() -> u32 !{} { 7_u32 }\n",
            ),
        ],
        &["facade", "deep::inner"],
        "7",
    );
    // 10 is even and 7 is odd, reached by calls that alternate files.
    expect(
        "mutual recursion",
        &[
            (
                "main.anvl",
                "module main;\nuse even::is_even;\nfn main() -> bool !{panic} { is_even(10_u32) && !is_even(7_u32) }\n",
            ),
            (
                "even.anvl",
                "module even;\nuse odd::is_odd;\npub fn is_even(n: u32) -> bool !{panic} { if n == 0_u32 { true } else { is_odd(n - 1_u32) } }\n",
            ),
            (
                "odd.anvl",
                "module odd;\nuse even::is_even;\npub fn is_odd(n: u32) -> bool !{panic} { if n == 0_u32 { false } else { is_even(n - 1_u32) } }\n",
            ),
        ],
        &["even", "odd"],
        "true",
    );
}

#[test]
fn the_named_file_supplies_the_entry_point_and_display_names() {
    expect(
        "entry point",
        &[
            (
                "main.anvl",
                "module main;\nuse other::five;\nfn main() -> u32 !{} { five() }\n",
            ),
            (
                "other.anvl",
                // No `module` line: the name comes from the command (NAM-001).
                "fn main() -> u32 { 9_u32 }\npub fn five() -> u32 !{} { 5_u32 }\n",
            ),
        ],
        &["other"],
        "5",
    );
    expect(
        "imported record result",
        &[
            (
                "main.anvl",
                "module main;\nuse shapes::{Rect, unit};\nfn main() -> Rect !{} { unit() }\n",
            ),
            (
                "shapes.anvl",
                "module shapes;\npub struct Rect { pub w: u32, pub h: u32, }\npub fn unit() -> Rect !{} { Rect { w: 4_u32, h: 5_u32 } }\n",
            ),
        ],
        &["shapes"],
        "Rect { w: 4, h: 5 }",
    );
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn native_runs_accept_the_same_files() {
    // 6*7 from the imported function, plus its imported constant.
    let project = Project::new(&[
        (
            "main.anvl",
            "module main;\nuse lib::{ONE, times};\nfn main() -> u32 !{panic} { times(6_u32, 7_u32) + ONE }\n",
        ),
        (
            "lib.anvl",
            "module lib;\npub const ONE: u32 = 1_u32;\npub fn times(a: u32, b: u32) -> u32 !{panic} { a * b }\n",
        ),
    ]);
    for mode in ["--native", "--compare-native"] {
        let output = project.call("run", &["lib"], &[mode]);
        let error = text(&output.stderr);
        assert!(output.status.success(), "{mode}: {error}");
        assert_eq!(output.stdout, b"43\n", "{mode}: {error}");
        assert_eq!(
            error.lines().any(|line| line == "native: matched"),
            mode == "--compare-native",
            "{error}"
        );
    }
}

#[test]
fn errors_name_the_file_that_contains_them() {
    const USES: &str = "module main;\nuse lib::value;\nfn main() -> u32 !{} { value() }\n";
    for (case, main, lib, file, position, code, message) in [
        (
            "type error in the module",
            USES,
            "module lib;\n// é keeps byte and column offsets apart\npub fn value() -> u32 !{} {\n    /* é */ true\n}\n",
            "lib.anvl",
            ":4:",
            "T3001",
            "Actual type does not equal expected type.",
        ),
        (
            "type error in main",
            "module main;\nuse lib::value;\nfn main() -> bool !{} {\n    value()\n}\n",
            "module lib;\npub fn value() -> u32 !{} { 1_u32 }\n",
            "main.anvl",
            ":4:5:",
            "T3001",
            "Actual type does not equal expected type.",
        ),
        (
            "syntax error in the module",
            USES,
            "module lib;\npub fn value() -> u32 !{} {\n    let = 1_u32;\n    0_u32\n}\n",
            "lib.anvl",
            ":3:9:",
            "P1101",
            "Expected",
        ),
        (
            "missing effect clause in the module",
            USES,
            "module lib;\n\npub fn value() -> u32 { 1_u32 }\n",
            "lib.anvl",
            ":3:",
            "E5003",
            "Effect clause is missing",
        ),
        (
            "shadowed name in the module",
            USES,
            "module lib;\npub fn value() -> u32 !{} {\n    let x = 1_u32;\n    let x = 2_u32;\n    x\n}\n",
            "lib.anvl",
            ":4:5:",
            "N2002",
            "Declaration duplicates or shadows a visible name.",
        ),
        (
            "local name that hides an import",
            "module main;\nuse lib::value;\nfn main() -> u32 !{} {\n    let value = 1_u32;\n    value\n}\n",
            "module lib;\npub fn value() -> u32 !{} { 1_u32 }\n",
            "main.anvl",
            ":4:5:",
            "N2002",
            "Declaration duplicates or shadows a visible name.",
        ),
        (
            "struct used as an enum",
            "module main;\nuse lib::Rect;\nfn main() -> u32 !{} {\n    let r = Rect::Wide { w: 1_u32 };\n    1_u32\n}\n",
            "module lib;\npub struct Rect { pub w: u32, }\n",
            "main.anvl",
            ":4:13:",
            "N2001",
            "A name does not resolve in active scope.",
        ),
        (
            "unhandled case in the module",
            USES,
            "module lib;\nenum E { A, B, }\nfn pick(e: E) -> u32 {\n    match e { E::A => 1_u32, }\n}\npub fn value() -> u32 !{} { pick(E::A) }\n",
            "lib.anvl",
            ":4:5:",
            "T3020",
            "Missing case: E::B",
        ),
        (
            "private declaration",
            USES,
            "module lib;\nfn value() -> u32 { 1_u32 }\n",
            "main.anvl",
            ":2:1:",
            "N2005",
            "A referenced declaration is private to another module.",
        ),
        (
            "missing declaration",
            USES,
            "module lib;\npub fn other() -> u32 !{} { 1_u32 }\n",
            "main.anvl",
            ":2:1:",
            "N2001",
            "A name does not resolve in active scope.",
        ),
        (
            "wrong module header",
            USES,
            "module library;\npub fn value() -> u32 !{} { 1_u32 }\n",
            "lib.anvl",
            ":1:1:",
            "N2004",
            "does not equal its assigned module path",
        ),
        (
            "module that was not listed",
            USES,
            "module lib;\n  use far::away::thing;\npub fn value() -> u32 !{} { thing() }\n",
            "lib.anvl",
            ":2:3:",
            "N2001",
            "Module `far::away` was not supplied. Add --module far::away=FILE to check or run.",
        ),
    ] {
        let project = Project::new(&[("main.anvl", main), ("lib.anvl", lib)]);
        for command in ["check", "run"] {
            let output = project.call(command, &["lib"], &[]);
            let error = text(&output.stderr);
            assert!(!output.status.success(), "{case}");
            assert!(output.stdout.is_empty(), "{case}");
            let location = format!("{}{position}", project.0.join(file).display());
            assert!(error.contains(&location), "{case}: {error}");
            assert!(error.contains(code), "{case}: {error}");
            assert!(error.contains(message), "{case}: {error}");
        }
    }
}

#[test]
fn a_name_the_library_also_uses_is_reported_where_the_program_declares_it() {
    const LIB: &str = "module lib;\npub fn five() -> u8 !{} { 5_u8 }\npub fn other() -> u8 !{} { 1_u8 }\npub fn vec_new() -> u8 !{} { 1_u8 }\n";
    for (case, main, position, name, distinct, file, line) in [
        (
            "pattern binding",
            "module main;\n\nfn value(n: usize) -> usize { n }\nfn main() -> usize { value(3_usize) }\n",
            "3:4",
            "value",
            "value_1",
            "library/vec.anvl",
            "VecEdit::Set(value) =>",
        ),
        (
            "parameter, declared after its use",
            "module main;\nfn main() -> usize { index(3_usize) }\nfn index(n: usize) -> usize { n }\n",
            "3:4",
            "index",
            "index_1",
            "library/vec.anvl",
            "fn vec_edit<T>(take v: Vec<T>, index: usize",
        ),
        (
            "local variable",
            "module main;\n/* é */ const height: u8 = 3_u8;\nfn main() -> u8 { height }\n",
            "2:15",
            "height",
            "height_1",
            "library/map.anvl",
            "let height = m.height;",
        ),
        (
            "declaration",
            "module main;\nstruct Map { a: u8, }\nfn main() -> u8 { 1_u8 }\n",
            "2:8",
            "Map",
            "Map_1",
            "library/map.anvl",
            "pub struct Map<K, V>",
        ),
        (
            "built-in name that the library calls",
            "module main;\nfn box(a: u8) -> u8 { a }\nfn main() -> u8 { box(1_u8) }\n",
            "2:4",
            "box",
            "box_1",
            "library/vec.anvl",
            "root: VecNode::Branch(box(take v), box(take leaf))",
        ),
        (
            "import under another name",
            "module main;\nuse lib::{other, five as size};\nfn main() -> u8 !{panic} { size() - other() }\n",
            "2:26",
            "size",
            "size_1",
            "library/vec.anvl",
            "Vec { size, root } => match take root {",
        ),
        (
            "import of a library function's name",
            "module main;\nuse lib::vec_new;\nfn main() -> u8 !{} { vec_new() }\n",
            "2:10",
            "vec_new",
            "vec_new_1",
            "library/vec.anvl",
            "pub fn vec_new<T>()",
        ),
        (
            "suggestion already taken",
            "module main;\nfn main() -> u8 { let part_1 = 1_u8; part_1 }\nfn part(n: u8) -> u8 { n }\n",
            "3:4",
            "part",
            "part_2",
            "library/string_builder.anvl",
            "fn builder_merge(take chunks: BuilderChunks, width: usize, take part: text)",
        ),
    ] {
        // Count the line and column in the library file itself.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let library = fs::read_to_string(root.join(file)).unwrap();
        let row = library
            .lines()
            .position(|found| found.contains(line))
            .unwrap();
        let column = library.lines().nth(row).unwrap().find(name).unwrap();
        let place = format!("{file}:{}:{}", row + 1, column + 1);
        let project = Project::new(&[("main.anvl", main), ("lib.anvl", LIB)]);
        for command in ["check", "run"] {
            let output = project.call(command, &["lib"], &["--std"]);
            assert!(!output.status.success(), "{case}");
            assert!(output.stdout.is_empty(), "{case}");
            assert_eq!(
                text(&output.stderr),
                format!(
                    "anvl: source admission failed: {}:{position}: N2002: `{name}` is also a name in {place}, which --std adds to this file. Choose a distinct name, for example `{distinct}`.\n",
                    project.0.join("main.anvl").display()
                ),
                "{case}"
            );
        }
    }
}

#[test]
fn an_unfinished_program_gets_the_same_error_with_the_library() {
    // The library text follows the program, but the error is at the program's end.
    for (main, position) in [
        ("module main;\nfn main() -> u8 { 1_u8\n", ":3:1: P1101: "),
        (
            "module main;\nfn main() -> u8 { 1_u8 }\nstruct A { x: u8,",
            ":3:18: P1101: ",
        ),
    ] {
        let project = Project::new(&[("main.anvl", main)]);
        let [alone, joined] = [&[][..], &["--std"]].map(|extra| {
            let output = project.call("check", &[], extra);
            assert!(!output.status.success());
            text(&output.stderr)
        });
        assert!(alone.contains(position), "{alone}");
        assert_eq!(joined, alone);
    }
}

const BANK: &str = "module bank;
pub struct Account { pub id: u32, cents: u32, }
pub struct Sealed<T> { inner: T, }
pub enum Event { Idle, Paid { amount: u32, }, }
pub fn open(id: u32) -> Account !{} { Account { id: id, cents: 500_u32 } }
pub fn cents(a: Account) -> u32 !{} { a.cents }
pub fn find(id: u32) -> Option<Account> !{} { Option::Some(open(id)) }
pub fn seal(n: u32) -> Sealed<u32> !{} { Sealed { inner: n } }
pub fn unseal(s: Sealed<u32>) -> u32 !{} { match s { Sealed { inner } => inner, } }
";

#[test]
fn public_fields_and_functions_work_beside_private_fields() {
    // 9*1000 (id set from this file) + 500 (cents through a function)
    // + 20 (a variant field follows its enum) + 3 (sealed and unsealed) + 9.
    expect(
        "private representation",
        &[
            (
                "main.anvl",
                "module main;
use bank::{Account, Event, cents, open, seal, unseal};
fn id_of(a: Account) -> u32 { match a { Account { id, .. } => id, } }
fn main() -> u32 !{panic} {
    var a = open(7_u32);
    a.id = 9_u32;
    let event = Event::Paid { amount: 20_u32 };
    let paid = match event { Event::Paid { amount } => amount, Event::Idle => 0_u32, };
    id_of(a) * 1000_u32 + cents(a) + paid + unseal(seal(3_u32)) + a.id
}
",
            ),
            ("bank.anvl", BANK),
        ],
        &["bank"],
        "9532",
    );
}

#[test]
fn another_file_cannot_reach_a_private_field() {
    const NAMED: &str = "This field is private to the file that declares its struct.";
    const BUILD: &str =
        "This struct has a private field, so only the file that declares it can build one.";
    const REST: &str = "This struct has a private field. End the pattern with `..` to skip it.";
    let body = |body: &str| {
        format!(
            "module main;\nuse bank::{{Account, find, open, seal}};\nfn main() -> u32 !{{panic}} {{\n{body}\n}}\n"
        )
    };
    for (case, main, position, message) in [
        ("read", body("    open(1_u32).cents"), ":4:16:", NAMED),
        (
            "read a generic struct",
            body("    seal(1_u32).inner"),
            ":4:16:",
            NAMED,
        ),
        (
            "set",
            body("    var a = open(1_u32);\n    a.cents = 9_u32;\n    a.id"),
            ":5:7:",
            NAMED,
        ),
        (
            "pass as inout",
            "module main;\nuse bank::open;\nfn bump(inout n: u32) !{panic} { n = n + 1_u32; }\nfn main() -> u32 !{panic} {\n    var a = open(1_u32);\n    bump(inout a.cents);\n    a.id\n}\n".into(),
            ":6:17:",
            NAMED,
        ),
        (
            "build",
            body("    let a = Account { id: 1_u32, cents: 9_u32 };\n    a.id"),
            ":4:13:",
            BUILD,
        ),
        (
            "build without naming it",
            body("    let a = Account { id: 1_u32 };\n    a.id"),
            ":4:13:",
            BUILD,
        ),
        (
            "match",
            body("    match open(1_u32) { Account { id, cents } => cents, }"),
            ":4:39:",
            NAMED,
        ),
        (
            "match beside a rest pattern",
            body("    match open(1_u32) { Account { cents, .. } => cents, }"),
            ":4:35:",
            NAMED,
        ),
        (
            "nested match",
            body("    match find(1_u32) { Option::Some(Account { cents, .. }) => cents, Option::None => 0_u32, }"),
            ":4:48:",
            NAMED,
        ),
        (
            "match that leaves it out",
            body("    match open(1_u32) { Account { id } => id, }"),
            ":4:25:",
            REST,
        ),
        (
            "constant",
            "module main;\nuse bank::Account;\nconst A: Account = Account { id: 1_u32, cents: 2_u32 };\nfn main() -> u32 !{} { 1_u32 }\n".into(),
            ":3:20:",
            BUILD,
        ),
        (
            "contract",
            "module main;\nuse bank::{Account, open};\nfn f(a: Account) -> u32 !{panic} requires a.cents > 0_u32; { 1_u32 }\nfn main() -> u32 !{panic} { f(open(1_u32)) }\n".into(),
            ":3:44:",
            NAMED,
        ),
        (
            "renamed import",
            "module main;\nuse bank::Account as Mine;\nfn main() -> u32 !{} { Mine { id: 1_u32, cents: 2_u32 }.id }\n".into(),
            ":3:24:",
            BUILD,
        ),
        (
            "re-exported struct",
            "module main;\nuse facade::Account;\nfn main() -> u32 !{} { Account { id: 1_u32, cents: 2_u32 }.id }\n".into(),
            ":3:24:",
            BUILD,
        ),
    ] {
        let project = Project::new(&[
            ("main.anvl", &main),
            ("bank.anvl", BANK),
            ("facade.anvl", "module facade;\npub use bank::Account;\n"),
        ]);
        let output = project.call("check", &["bank", "facade"], &[]);
        let error = text(&output.stderr);
        assert!(!output.status.success(), "{case} was accepted");
        assert!(output.stdout.is_empty(), "{case}");
        let expected = format!(
            "{}{position} N2005: {message}",
            project.0.join("main.anvl").display()
        );
        assert!(error.contains(&expected), "{case}: {error}");
    }
}

#[test]
fn an_unlisted_module_is_reported_and_never_searched_for() {
    // lib.anvl sits beside main.anvl and has the right name. Finding it
    // without being told would break the explicit module graph (NAM-006).
    let project = Project::new(&[
        (
            "main.anvl",
            "module main;\nuse lib::value;\nfn main() -> u32 !{} { value() }\n",
        ),
        (
            "lib.anvl",
            "module lib;\npub fn value() -> u32 !{} { 1_u32 }\n",
        ),
    ]);
    let output = project.call("run", &[], &[]);
    let error = text(&output.stderr);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        error.contains("main.anvl:2:1: CLI0001: Module `lib` was not supplied. Add --module lib=FILE to check or run."),
        "{error}"
    );
}

#[test]
fn module_options_reject_ambiguous_or_unsupported_requests() {
    let project = Project::new(&[
        (
            "main.anvl",
            "module main;\nfn main() -> u32 !{} { 1_u32 }\n",
        ),
        ("lib.anvl", "module lib;\n"),
    ]);
    let lib = project.module("lib", "lib.anvl");
    let named = |name: &str| project.module(name, "lib.anvl");
    let missing = project.module("lib", "missing.anvl");
    let (main, upper, empty, keyword) = (named("main"), named("Lib"), named(""), named("let"));
    let run = |command: &str, options: &[&str]| project.call(command, &[], options);
    for (command, options, message) in [
        (
            "run",
            vec!["--module", &lib, "--module", &lib],
            "module `lib` is listed twice",
        ),
        (
            "run",
            vec!["--module", &main],
            "`main` names the program file",
        ),
        ("run", vec!["--module", &upper], "invalid module name `Lib`"),
        ("run", vec!["--module", &empty], "invalid module name ``"),
        (
            "run",
            vec!["--module", &keyword],
            "invalid module name `let`",
        ),
        (
            "run",
            vec!["--module", "lib"],
            "--module requires NAME=FILE",
        ),
        (
            "run",
            vec!["--module", "lib="],
            "--module requires NAME=FILE",
        ),
        ("run", vec!["--module"], "--module requires NAME=FILE"),
        (
            "check",
            vec!["--module", &missing],
            "cannot read module `lib`",
        ),
        (
            "build",
            vec!["--module", &lib, "--native", "-o", "never-written"],
            "--module is available on check and run",
        ),
        (
            "serve",
            vec!["--module", &lib, "--listen", "127.0.0.1:0"],
            "--module is available on check and run",
        ),
    ] {
        let output = run(command, &options);
        let error = text(&output.stderr);
        assert!(!output.status.success(), "{options:?}");
        assert!(output.stdout.is_empty(), "{options:?}");
        assert!(error.contains(message), "{options:?}: {error}");
    }
    // After `--` the same text is an ordinary program argument.
    let output = run("run", &["--", "--module"]);
    assert!(
        !text(&output.stderr).contains("--module requires"),
        "{}",
        text(&output.stderr)
    );
}

#[test]
fn listed_files_share_the_single_file_size_and_count_limits() {
    // Either half fits in 4 MiB. Together they are one byte over.
    let header = "module main;\nfn main() -> u32 !{} { 1_u32 }\n";
    let half = 2_097_152;
    let main = format!("{header}{}", " ".repeat(half - header.len()));
    let lib = |extra: usize| {
        let header = "module lib;\n";
        format!("{header}{}", " ".repeat(half + extra - header.len()))
    };
    for (extra, accepted) in [(0, true), (1, false)] {
        let project = Project::new(&[("main.anvl", &main), ("lib.anvl", &lib(extra))]);
        let output = project.call("check", &["lib"], &[]);
        let error = text(&output.stderr);
        assert_eq!(output.status.success(), accepted, "{extra}: {error}");
        if !accepted {
            assert!(
                error.contains("source files exceed 4194304 bytes in total"),
                "{error}"
            );
        }
    }
    // 64 files including the program, then one more.
    let project = Project::new(&[("main.anvl", header), ("empty.anvl", "")]);
    for (count, accepted) in [(63, true), (64, false)] {
        let options = (0..count)
            .flat_map(|i| {
                [
                    "--module".to_owned(),
                    project.module(&format!("m{i}"), "empty.anvl"),
                ]
            })
            .collect::<Vec<_>>();
        let options = options.iter().map(String::as_str).collect::<Vec<_>>();
        let output = project.call("check", &[], &options);
        let error = text(&output.stderr);
        assert_eq!(output.status.success(), accepted, "{count}: {error}");
        if !accepted {
            assert!(error.contains("at most 64 files"), "{error}");
        }
    }
}
