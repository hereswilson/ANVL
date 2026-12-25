//! What `LentOnceV3`, the policy of `anvl run`, charges for a read.
use anvl_elaborate::{CompilationLimits, compile_source_with_compilation_limits, library};
use anvl_runtime::ReferenceCostPolicy::{ElementChargeV2, LentOnceV3};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, ReferenceCostPolicy,
    RuntimeValue, TargetPointerWidth,
};

/// The elements and bytes that a run charges. `main` takes a `usize` or a text.
fn charged(source: &str, input: RuntimeValue, policy: ReferenceCostPolicy) -> [usize; 2] {
    let mut program = format!("module main;\n{source}").into_bytes();
    if source.contains("Vec<") {
        library::append(&mut program);
    }
    let limits = CompilationLimits::ordinary_programs();
    let compiled =
        compile_source_with_compilation_limits(&program, TargetPointerWidth::W64, limits).unwrap();
    let limits = MachineLimits::development()
        .with_value_bytes(usize::MAX)
        .with_value_elements(usize::MAX);
    let input = MachineInput::new([input], [], [], limits)
        .unwrap()
        .with_sufficient_resources();
    let run = Interpreter::new(&compiled.graph, input)
        .with_cost_policy(policy)
        .run();
    assert!(
        matches!(run.outcome(), Some(Outcome::Return(_))),
        "{source}: {:?}",
        run.limit()
    );
    [run.audit().value_elements(), run.audit().value_bytes()]
}

fn number(value: usize) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::Pointer64,
        value: value as u128,
    }
}

/// What one more pass of a loop costs.
fn per_pass(source: &str, policy: ReferenceCostPolicy) -> [usize; 2] {
    let [few, many] = [10, 30].map(|n| charged(source, number(n), policy));
    std::array::from_fn(|i| (many[i] - few[i]) / 20)
}

#[test]
fn reading_costs_the_same_whatever_the_size() {
    let array = |n: usize| {
        format!(
            "fn first(list: [u32; {n}]) -> u32 {{ list[0] }}
             fn main(n: usize) -> u32 !{{panic}} {{
                 let list = [1_u32; {n}]; var sum = 0_u32;
                 for _ in 0..n {{ sum = sum + first(list); }}; sum }}"
        )
    };
    let words = |n: usize| {
        let word = "a".repeat(n);
        format!(
            "fn size(word: text) -> usize {{ text::byte_len(word) }}
             fn main(n: usize) -> usize !{{panic}} {{
                 let word = \"{word}\"; var sum = 0_usize;
                 for i in 0..n {{
                     match text::scalar_at(word, i % 2) {{ Option::Some(c) => {{ }}, Option::None => {{ }}, }};
                     sum = sum + size(word) + text::byte_len(word); }}; sum }}"
        )
    };
    // The list reaches the loop inside a box.
    let boxed = |n: usize| {
        format!(
            "struct Held {{ list: Box<[u32; {n}]>, tag: u32, }}
             fn tag(held: Held) -> u32 {{ held.tag }}
             fn main(n: usize) -> u32 !{{alloc, panic}} {{
                 let held = Held {{ list: box([1_u32; {n}]), tag: 1 }}; var sum = 0_u32;
                 for _ in 0..n {{ sum = sum + tag(held); }}; sum }}"
        )
    };
    for (what, small, large) in [
        ("array", array(16), array(4096)),
        ("text", words(16), words(4096)),
        ("box", boxed(16), boxed(4096)),
    ] {
        let small = per_pass(&small, LentOnceV3);
        assert_eq!(small, per_pass(&large, LentOnceV3), "{what}");
        assert!(small[0] < 40 && small[1] < 100, "{what}: {small:?}");
        // The policy before charged all of it, each time.
        assert!(per_pass(&large, ElementChargeV2)[1] >= 4096, "{what}");
    }
}

#[test]
fn work_that_grows_with_a_value_still_costs_its_size() {
    for (what, body) in [
        ("count", "sum = sum + text::scalar_count(word);"),
        ("compare", "if word == other { sum = sum + 1; };"),
        ("clone", "sum = sum + text::byte_len(text::clone(word));"),
        ("copy", "let copy = list; sum = sum + usize(copy[0]);"),
        (
            "make",
            "let more = [7_u32; 4096]; sum = sum + usize(more[0]);",
        ),
    ] {
        let word = "a".repeat(4096);
        let source = format!(
            "fn main(n: usize) -> usize !{{alloc, panic}} {{
                 let word = \"{word}\"; let other = \"{word}\"; let list = [1_u32; 4096]; var sum = 0_usize;
                 for _ in 0..n {{ {body} }}; sum }}"
        );
        let [_, bytes] = per_pass(&source, LentOnceV3);
        assert!(bytes >= 4096, "{what}: {bytes}");
        // Nothing costs more than it did.
        assert!(bytes <= per_pass(&source, ElementChargeV2)[1], "{what}");
    }
}

#[test]
fn one_pass_over_a_text_and_a_growing_list_stay_in_proportion() {
    let pass = "fn main(word: text) -> usize !{panic} {
        var i = 0_usize;
        loop { match text::scalar_at(word, i) { Option::Some(c) => { i = i + 1; }, Option::None => { return i; }, }; } }";
    let push = "fn main(n: usize) -> usize !{alloc, panic} {
        var list: Vec<usize> = vec_new();
        for i in 0..n { vec_push(inout list, i); }; vec_len(list) }";
    let read = |n: usize| {
        format!(
            "fn same(x: usize) -> usize !{{alloc, panic}} {{ x }}
             fn main(n: usize) -> usize !{{alloc, panic}} {{
                 var list: Vec<usize> = vec_new(); var sum = 0_usize;
                 for i in 0..{n}_usize {{ vec_push(inout list, i); }};
                 for i in 0..n {{ match vec_get(inout list, i % {n}, same) {{
                     Option::Some(x) => {{ sum = sum + x; }}, Option::None => {{ }}, }}; }}; sum }}"
        )
    };
    let text = |n: usize| RuntimeValue::Text("é".repeat(n).into());
    for policy in [LentOnceV3, ElementChargeV2] {
        let grows = |few: [usize; 2], many: [usize; 2]| (many[0] / few[0]).max(many[1] / few[1]);
        let texts = grows(
            charged(pass, text(200), policy),
            charged(pass, text(1600), policy),
        );
        let lists = grows(
            charged(push, number(64), policy),
            charged(push, number(512), policy),
        );
        let reads = grows(per_pass(&read(32), policy), per_pass(&read(256), policy));
        // Eight times the size. A list adds one level each time it doubles.
        let expected = policy == LentOnceV3;
        assert_eq!(texts <= 8, expected, "{policy:?}: {texts}");
        assert_eq!(lists <= 16, expected, "{policy:?}: {lists}");
        assert_eq!(reads <= 2, expected, "{policy:?}: {reads}");
    }
}
