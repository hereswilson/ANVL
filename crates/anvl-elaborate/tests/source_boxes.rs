//! A trial: `unbox(b)` without `take` reads what the box holds where it is.
use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

const TREES: &str = r#"module main;
struct Pair { name: text, n: i64, }
enum Tree { Leaf, Node(Box<Tree>, i64), }
fn leaf() -> Tree !{} { Tree::Leaf }
fn chain() -> Tree !{alloc} { Tree::Node(box(Tree::Node(box(Tree::Leaf), 4)), 30) }
fn sum(t: Tree) -> i64 !{panic} { match t { Tree::Leaf => 200, Tree::Node(rest, n) => n + sum(unbox(rest)), } }
fn eat(take t: Tree) -> i64 !{} { 1 }
fn both(a: Tree, inout b: Box<Tree>) -> i64 !{} { 1 }
fn other(inout b: Box<Tree>, a: Tree) -> i64 !{} { 1 }
fn gone(a: Tree, take b: Box<Tree>) -> i64 !{} { 1 }
fn change(inout t: Tree) -> i64 !{} { t = Tree::Leaf; 1 }
"#;

fn source(body: &str) -> String {
    format!("{TREES} fn main() -> i64 !{{alloc, panic}} {{ {body} }}")
}

/// What the program returns, how often it asked for memory, in both interpreters.
fn run(body: &str) -> (i128, usize) {
    let [narrow, wide] = [TargetPointerWidth::W32, TargetPointerWidth::W64].map(|target| {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source(body).as_bytes(), target, &mut budget)
            .unwrap_or_else(|error| panic!("{body}: {error:?}"));
        let input = MachineInput::from_typed(
            vec![],
            [],
            [],
            MachineLimits::generous(),
            compiled.program.nominal_context().unwrap(),
            compiled.program.entry(),
            target,
            &mut budget,
        )
        .unwrap()
        .with_sufficient_resources();
        let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(direct, ssa, "{body}");
        match direct.outcome() {
            Some(Outcome::Return(RuntimeValue::Signed { value, .. })) => {
                (*value, direct.allocation_events().len())
            }
            other => panic!("{body}: {other:?}"),
        }
    });
    assert_eq!(narrow, wide, "{body}");
    wide
}

#[test]
fn a_box_keeps_what_is_read_from_it() {
    for (body, expected, allocations) in [
        (
            "let b = box(chain()); sum(unbox(b)) + sum(unbox(b))",
            468,
            3,
        ),
        (
            "let b = box(chain()); sum(unbox(b)) + eat(unbox(take b))",
            235,
            3,
        ),
        ("let b = box(box(chain())); sum(unbox(unbox(b)))", 234, 4),
        // Fields, elements and copied values.
        (
            "let p = box(Pair { name: \"é\", n: 2 }); unbox(p).n * 10 + i64(text::byte_len(unbox(p).name))",
            22,
            1,
        ),
        (
            "let a = box([4_i64, 5, 6]); unbox(a)[1] * 10 + unbox(a)[2]",
            56,
            1,
        ),
        (
            "let n = box(5_i64); let m = unbox(n); m * 10 + unbox(n)",
            55,
            1,
        ),
        (
            "let t = box(\"a\"); if unbox(t) == \"a\" { 1 } else { 2 }",
            1,
            1,
        ),
        // A match reads the parts in place, also behind a guard or in a loop.
        (
            "let b = box(chain()); match unbox(b) { Tree::Node(rest, n) if n > 50 => 0, Tree::Node(rest, n) => match unbox(rest) { Tree::Node(_, m) => n + m, Tree::Leaf => 1, }, Tree::Leaf => 2, }",
            34,
            3,
        ),
        (
            "let b = box(chain()); var s = 0_i64; for i in 0..3_i64 { s = s + sum(unbox(b)) * i; }; s",
            702,
            3,
        ),
        // After the last read the box can be replaced or taken.
        (
            "var b = box(chain()); let s = sum(unbox(b)); b = box(leaf()); s + sum(unbox(b))",
            434,
            4,
        ),
        // A value without a name is still taken, as before.
        ("eat(unbox(box(leaf()))) + sum(unbox(box(leaf())))", 201, 2),
    ] {
        assert_eq!(run(body), (expected, allocations), "{body}");
    }
}

#[test]
fn reading_a_box_does_not_give_its_content_away() {
    for (body, code) in [
        ("let b = box(leaf()); let t = unbox(b); 1", "O4002"),
        ("let b = box(leaf()); eat(unbox(b))", "O4002"),
        (
            "let p = box(Pair { name: \"x\", n: 2 }); let t = unbox(p).name; 1",
            "O4002",
        ),
        // Out of a box that is only lent, not even with `take`.
        (
            "let b = box(chain()); match unbox(b) { Tree::Leaf => 0, Tree::Node(next, _) => eat(unbox(take next)), }",
            "O4005",
        ),
        // The box may not change or go while something reads it.
        ("var b = box(leaf()); both(unbox(b), inout b)", "O4004"),
        ("var b = box(leaf()); other(inout b, unbox(b))", "O4004"),
        ("let b = box(leaf()); gone(unbox(b), take b)", "O4004"),
        (
            "var b = box(chain()); match unbox(b) { Tree::Leaf => 0, Tree::Node(next, n) => { b = box(leaf()); n }, }",
            "O4004",
        ),
        (
            "let b = box(leaf()); let c = take b; sum(unbox(b))",
            "O4001",
        ),
        // Changing the content in place is not part of this trial.
        ("var b = box(leaf()); change(inout unbox(b))", "O4007"),
    ] {
        let error = compile_source(source(body).as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap_or_else(|| panic!("accepted: {body}"));
        assert!(error.contains(code), "{body}: {error}");
    }
}
