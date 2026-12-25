use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{CheckMode, CheckedGraph, ConstConfig, PatternConfig, TypeLimits, check_modules};

fn check(source_text: &str, max_operations: usize) -> CheckedGraph {
    let source = SourceText::new(source_text.as_bytes().to_vec());
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
    )
    .unwrap();
    assert!(
        parsed.is_build_accepted(),
        "parser diagnostics: {:?}",
        parsed.diagnostics()
    );
    let inputs = [ModuleInput::new("pkg:test", "test", &parsed)];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(16, 256, 256, 10_000, 64, 1 << 20),
    )
    .unwrap();
    check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(64, max_operations, 64, 256, 128, 2_000, 16_384).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap()
}

fn codes(source: &str) -> Vec<&'static str> {
    check(source, 100_000).diagnostic_codes()
}

#[test]
fn shared_accesses_overlap_but_every_copy_read_conflicts_with_inout() {
    let shared = check(
        "module test; fn inspect(a: u8, b: u8) -> unit !{} { () } fn ok(take source: u8) -> unit !{} { var x = take source; inspect(x, x); }",
        100_000,
    );
    assert!(shared.is_build_accepted(), "{:?}", shared.diagnostics());

    let conflict = check(
        "module test; fn mix(value: u8, inout slot: u8) -> unit !{} { () } fn bad(take source: u8) -> unit !{} { var x = take source; mix(x, inout x); }",
        100_000,
    );
    assert_eq!(conflict.diagnostic_codes(), ["O4004"]);
    let fact = conflict.diagnostics()[0].access_conflict().unwrap();
    assert_eq!(fact.prior_mode(), "read");
    assert_eq!(fact.prior_place(), "x");
    assert_eq!(fact.later_mode(), "inout");
    assert_eq!(fact.later_place(), "x");
    assert!(fact.prior_expression().starts_with("test:"));
}

#[test]
fn normalized_places_distinguish_fields_and_known_fixed_indices() {
    let fields = check(
        "module test; struct Pair { left: u8, right: u8, } fn split(inout a: u8, inout b: u8) -> unit !{} { () } fn ok(take source: Pair) -> unit !{} { var pair = take source; split(inout pair.left, inout pair.right); }",
        100_000,
    );
    assert!(fields.is_build_accepted(), "{:?}", fields.diagnostics());

    let indices = check(
        "module test; const LEFT: usize = 1; fn split(inout a: u8, inout b: u8) -> unit !{} { () } fn ok(take source: [u8; 4]) -> unit !{} { var values = take source; split(inout values[LEFT + 1], inout values[3]); }",
        100_000,
    );
    assert!(indices.is_build_accepted(), "{:?}", indices.diagnostics());

    assert_eq!(
        codes(
            "module test; fn split(inout a: u8, inout b: u8) -> unit !{} { () } fn bad(take source: [u8; 4], i: usize) -> unit !{} { var values = take source; split(inout values[i], inout values[0]); }"
        ),
        ["O4004"]
    );
    assert_eq!(
        codes(
            "module test; fn split(inout a: u8, inout b: u8) -> unit !{} { () } fn bad(take source: [u8; 4]) -> unit !{} { var values = take source; split(inout values[1], inout values[1]); }"
        ),
        ["O4004"]
    );
}

#[test]
fn inout_requires_mutable_storage_and_respects_parent_capabilities() {
    let valid = check(
        "module test; struct Pair { left: u8, right: u8, } fn bump(inout value: u8) -> unit !{} { value = 1; } fn nested(inout pair: Pair) -> unit !{} { bump(inout pair.left); bump(inout pair.right); }",
        100_000,
    );
    assert!(valid.is_build_accepted(), "{:?}", valid.diagnostics());

    assert_eq!(
        codes("module test; fn bad(value: u8) -> unit !{} { value = 1; }"),
        ["O4003"]
    );
    assert_eq!(
        codes(
            "module test; fn bump(inout value: u8) -> unit !{} { value = 1; } fn bad(value: u8) -> unit !{} { bump(inout value); }"
        ),
        ["O4003"]
    );
    assert_eq!(
        codes(
            "module test; fn bump(inout value: u8) -> unit !{} { value = 1; } fn bad(take source: u8) -> unit !{} { let value = take source; bump(inout value); }"
        ),
        ["O4007"]
    );
}

#[test]
fn affine_values_cannot_leave_read_or_inout_accesses() {
    assert_eq!(
        codes("module test; fn bad(value: text) -> text !{} { value }"),
        ["O4005"]
    );
    assert_eq!(
        codes("module test; fn bad(inout value: text) -> text !{} { value }"),
        ["O4002"]
    );
    assert_eq!(
        codes(
            "module test; fn consume(take value: text) -> unit !{} { () } fn bad(value: text) -> unit !{} { consume(take value); }"
        ),
        ["O4005"]
    );

    let copied = check("module test; fn ok(value: u8) -> u8 !{} { value }", 100_000);
    assert!(copied.is_build_accepted(), "{:?}", copied.diagnostics());
}

#[test]
fn argument_reservations_cover_later_nested_calls_and_release_after_failure() {
    assert_eq!(
        codes(
            "module test; fn touch(inout value: u8) -> u8 !{} { value } fn outer(inout value: u8, later: u8) -> unit !{} { () } fn bad(take source: u8) -> unit !{} { var x = take source; outer(inout x, touch(inout x)); }"
        ),
        ["O4004"]
    );

    assert_eq!(
        codes(
            "module test; fn pair(inout a: u8, inout b: u8) -> unit !{} { () } fn one(inout a: u8) -> unit !{} { () } fn after(take source: u8) -> unit !{} { var x = take source; pair(inout x, inout x); one(inout x); }"
        ),
        ["O4004"]
    );
}

#[test]
fn nonconsuming_match_bindings_hold_exact_source_projections_for_the_arm() {
    assert_eq!(
        codes(
            "module test; struct Pair { left: u8, right: u8, } fn bump(inout value: u8) -> unit !{} { value = 1; } fn bad(take source: Pair) -> unit !{} { var pair = take source; match pair { Pair { left, .. } => bump(inout pair.left), } }"
        ),
        ["O4004"]
    );

    let sibling = check(
        "module test; struct Pair { left: u8, right: u8, } fn bump(inout value: u8) -> unit !{} { value = 1; } fn ok(take source: Pair) -> unit !{} { var pair = take source; match pair { Pair { left, .. } => bump(inout pair.right), } }",
        100_000,
    );
    assert!(sibling.is_build_accepted(), "{:?}", sibling.diagnostics());

    let released = check(
        "module test; struct Pair { left: u8, right: u8, } fn bump(inout value: u8) -> unit !{} { value = 1; } fn ok(take source: Pair) -> unit !{} { var pair = take source; match pair { Pair { left, .. } if false => (), Pair { .. } => bump(inout pair.left), } }",
        100_000,
    );
    assert!(released.is_build_accepted(), "{:?}", released.diagnostics());
}

/// Expect these codes for a function body, or none if it is accepted.
fn expect(cases: &[(&str, &[&str])]) {
    let items = r#"module test;
        struct P { name: text, n: u8, m: u8, }
        fn make() -> P !{} { P { name: "ab", n: 1_u8, m: 2_u8 } }
        fn eat(take t: text) -> u8 !{} { 1_u8 }
        fn two(a: u8, b: u8) -> u8 !{} { b }
        fn look(t: text, b: u8) -> u8 !{} { b }
        fn change(inout a: u8, b: u8) -> u8 !{} { b }
        fn both(a: text, inout b: text) -> u8 !{} { 1_u8 }
        fn note(inout a: text, same: bool) -> u8 !{} { 1_u8 }"#;
    for (body, wanted) in cases {
        let source = format!(
            "{items} fn run(p: P, take o: Option<text>, c: bool, n: u8) -> u8 !{{panic}} {{ {body} }}"
        );
        assert_eq!(codes(&source), *wanted, "{body}");
    }
}

#[test]
fn a_place_cannot_be_assigned_while_it_is_still_read() {
    // Decision 0025, items 8, 9 and 13, and cases C37 and C38. The rule does
    // not depend on whether the value is copied.
    expect(&[
        ("var a = \"x\"; look(a, { a = \"y\"; 1_u8 })", &["O4004"]),
        ("var a = 1_u8; two(a, { a = 2_u8; 1_u8 })", &["O4004"]),
        (
            "var a = 1_u8; change(inout a, { a = 2_u8; 1_u8 })",
            &["O4004"],
        ),
        (
            "var q = make(); look(q.name, { q = make(); 1_u8 })",
            &["O4004"],
        ),
        (
            "var x = 1_u8; match x { item => { x = 3_u8; item }, }",
            &["O4004"],
        ),
        (
            "var x = Option::Some(1_u8); match x { Option::Some(v) => { x = Option::None; v }, _ => 0_u8, }",
            &["O4004"],
        ),
        // Parentheses and a block that ends in the variable still read it.
        ("var a = \"x\"; both((a), inout a)", &["O4004"]),
        ("var a = \"x\"; both(((a)), inout a)", &["O4004"]),
        (
            "var a = \"x\"; both({ let k = 1_u8; a }, inout a)",
            &["O4004"],
        ),
        ("var a = 1_u8; two((a), { a = 2_u8; 1_u8 })", &["O4004"]),
        // A block that ends in a number hands on a copy.
        ("var a = 1_u8; two({ a }, { a = 2_u8; 1_u8 })", &[]),
        // Another field, a finished call and an arm that binds nothing are free.
        ("var q = make(); two(q.n, { q.m = 5_u8; q.m })", &[]),
        ("var a = \"x\"; let r = look(a, 1_u8); a = \"y\"; r", &[]),
        (
            "var x = Option::Some(1_u8); match x { Option::Some(_) => { x = Option::None; 1_u8 }, _ => 0_u8, }",
            &[],
        ),
    ]);
}

#[test]
fn operators_inside_a_block_do_not_change_how_its_value_is_used() {
    for hidden in ["!c", "n - 1_u8", "~n", "eat(take spare)"] {
        let escape = format!(
            "module test; fn eat(take t: text) -> u8 !{{}} {{ 1_u8 }}
             fn keep(t: text, c: bool, n: u8, take spare: text) -> text !{{panic}} {{ {{ let m = {hidden}; t }} }}"
        );
        assert_eq!(codes(&escape), ["O4005"], "{hidden}");
    }
    expect(&[
        (
            "let a = \"x\"; let b = { let m = !c; a }; eat(take b)",
            &["O4002"],
        ),
        (
            "let a = \"x\"; let b = { let d = take a; d }; eat(take b)",
            &["O4002"],
        ),
        // Only `z` is used up. The block's value is `a`, which is only read.
        (
            "let a = \"x\"; let z = \"y\"; { eat(take z); a }; eat(take a)",
            &[],
        ),
        (
            "let z = \"y\"; let k = { eat(take z); p }.n; eat(take z)",
            &["O4001"],
        ),
    ]);
}

#[test]
fn a_value_that_is_only_read_cannot_outlive_its_variable() {
    expect(&[
        ("look({ let q = make(); q.name }, 1_u8)", &["O4005"]),
        ("look({ let t = \"x\"; t }, 1_u8)", &["O4005"]),
        (
            "look(match o { Option::Some(t) => t, _ => \"y\", }, 1_u8)",
            &["O4005"],
        ),
        (
            "if { let t = \"x\"; t } == \"x\" { 1_u8 } else { 0_u8 }",
            &["O4005"],
        ),
        // A number is copied, and a statement hands nothing on.
        ("two({ let q = make(); q.n }, 1_u8)", &[]),
        (
            "{ let t = \"x\"; t }; match o { Option::Some(t) => t, _ => \"y\", }; 1_u8",
            &[],
        ),
        ("look({ let k = 1_u8; p.name }, 1_u8)", &[]),
    ]);
}

#[test]
fn a_branch_gives_up_the_value_it_hands_on() {
    // OWN-003 and Decision 0056, item 3.
    expect(&[
        (
            "let a = \"x\"; let b = \"y\"; look(if c { a } else { b }, 1_u8)",
            &["O4002", "O4002"],
        ),
        (
            "let a = \"x\"; look(match n { 0_u8 => a, _ => \"y\", }, 1_u8)",
            &["O4002"],
        ),
        (
            "let a = \"x\"; look(if c { \"y\" } else if n > 1_u8 { { a } } else { \"z\" }, 1_u8)",
            &["O4002"],
        ),
        (
            "look({ let t = \"x\"; if c { t } else { \"y\" } }, 1_u8)",
            &["O4002"],
        ),
        (
            "let a = \"x\"; if (if c { a } else { \"y\" }) == \"y\" { 1_u8 } else { 0_u8 }",
            &["O4002"],
        ),
        // So is a field, even the same one in both branches.
        (
            "let q = make(); look(if c { q.name } else { q.name }, 1_u8)",
            &["O4002", "O4002"],
        ),
        ("look(if c { p.name } else { \"y\" }, 1_u8)", &["O4005"]),
        (
            "look(if c { make().name } else { \"y\" }, 1_u8)",
            &["O4006"],
        ),
        ("(if c { p } else { make() }).n", &["O4005"]),
        // Moving it out is fine, and then it is gone.
        (
            "let a = \"x\"; look(if c { take a } else { \"y\" }, 1_u8)",
            &[],
        ),
        (
            "let a = \"x\"; look(if c { take a } else { \"y\" }, 1_u8); eat(take a)",
            &["O4001"],
        ),
        // So is a number, a read inside the branch, a plain block, and a
        // statement whose value nothing uses.
        ("two(if c { p.n } else { n }, 1_u8)", &[]),
        ("if c { look(p.name, 1_u8) } else { 0_u8 }", &[]),
        ("let a = \"x\"; look({ a }, 1_u8); eat(take a)", &[]),
        (
            "let a = \"x\"; if c { a } else { p.name }; eat(take a)",
            &[],
        ),
    ]);
}

#[test]
fn an_owned_left_side_stays_as_it_is_during_a_comparison() {
    // OP-003 and Decision 0056, item 4.
    for operator in ["==", "!="] {
        for (left, change) in [
            ("a", "a = \"y\";"),
            ("a", "eat(take a);"),
            ("a", "note(inout a, true);"),
            ("(a)", "a = \"y\";"),
            ("({ let k = 1_u8; a })", "a = \"y\";"),
            ("q.name", "q = make();"),
            ("q.name", "q.name = \"y\";"),
            ("a", "if c { a = \"y\"; };"),
        ] {
            let body = format!(
                "var a = \"x\"; var q = make(); let r = {left} {operator} {{ {change} \"x\" }}; 1_u8"
            );
            expect(&[(&body, &["O4004"])]);
        }
    }
    expect(&[
        // Another field, a number and a finished comparison are free.
        (
            "var q = make(); let r = q.name == { q.m = 5_u8; \"x\" }; q.m",
            &[],
        ),
        ("var k = 1_u8; let r = k == { k = 2_u8; 1_u8 }; k", &[]),
        (
            "var q = make(); let r = q.n == { q = make(); 1_u8 }; q.n",
            &[],
        ),
        ("var a = \"x\"; let r = a == \"x\"; a = \"y\"; 1_u8", &[]),
        // The third operand is compared with a `bool`.
        (
            "var a = \"x\"; let r = a == \"x\" == { a = \"y\"; true }; 1_u8",
            &[],
        ),
        (
            "var a = \"x\"; let r = a == \"x\" && { a = \"y\"; true }; 1_u8",
            &[],
        ),
        // Reading beside an `inout` argument was allowed, and still is.
        ("var a = \"x\"; note(inout a, a == \"x\")", &[]),
    ]);
}

#[test]
fn an_owned_field_cannot_be_moved_out_of_an_unnamed_value() {
    expect(&[
        ("let t = make().name; eat(take t)", &["O4006"]),
        ("let t = { let k = n; p }.name; eat(take t)", &["O4006"]),
        ("let k = make().n; k", &[]),
    ]);
}

#[test]
fn an_unknown_outer_index_does_not_erase_later_field_disjointness() {
    let checked = check(
        "module test; struct Pair { left: u8, right: u8, } fn split(inout a: u8, inout b: u8) -> unit !{} { () } fn ok(take source: [Pair; 4], i: usize, j: usize) -> unit !{panic} { var values = take source; split(inout values[i].left, inout values[j].right); }",
        100_000,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
}

#[test]
fn index_typing_optional_static_evaluation_and_bounds_order_are_explicit() {
    assert_eq!(
        codes(
            "module test; fn read_one(value: u8) -> unit !{} { () } fn bad(take source: [u8; 2]) -> unit !{} { let values = take source; read_one(values[0_i32]); }"
        ),
        ["T3001"]
    );
    assert_eq!(
        codes(
            "module test; fn bad(inout values: [u8; 2], index: i32) -> unit !{} { values[index] = 1; }"
        ),
        ["T3001"]
    );

    assert_eq!(
        codes(
            "module test; fn split(inout a: u8, inout b: u8) -> unit !{} { () } fn conservative(take source: [u8; 2]) -> unit !{} { var values = take source; split(inout values[1 / 0], inout values[0]); }"
        ),
        ["O4004"]
    );

    let panics_before_reservation = check(
        "module test; fn split(inout a: u8, inout b: u8) -> unit !{} { () } fn bounded(take source: [u8; 2]) -> unit !{panic} { var values = take source; split(inout values[2], inout values[2]); }",
        100_000,
    );
    assert!(
        panics_before_reservation.is_build_accepted(),
        "{:?}",
        panics_before_reservation.diagnostics()
    );
}

#[test]
fn inout_call_markers_are_checked_before_access_analysis() {
    assert_eq!(
        codes(
            "module test; fn bump(inout value: u8) -> unit !{} { value = 1; } fn bad(take source: u8) -> unit !{} { var value = take source; bump(value); }"
        ),
        ["T3001"]
    );
    assert_eq!(
        codes(
            "module test; fn inspect(value: u8) -> unit !{} { () } fn bad(take source: u8) -> unit !{} { var value = take source; inspect(inout value); }"
        ),
        ["T3001"]
    );
}

#[test]
fn match_binding_capabilities_cannot_be_mutably_reborrowed() {
    assert_eq!(
        codes(
            "module test; struct Pair { left: u8, right: u8, } fn bump(inout value: u8) -> unit !{} { value = 1; } fn bad(take source: Pair) -> unit !{} { let pair = take source; match pair { Pair { left, .. } => bump(inout left), } }"
        ),
        ["O4003"]
    );
}

#[test]
fn access_work_exhausts_the_existing_operation_budget_without_partial_acceptance() {
    let source = "module test; struct Pair { left: u8, right: u8, } fn split(inout a: u8, inout b: u8) -> unit !{} { () } fn bounded(take source: Pair) -> unit !{} { var pair = take source; split(inout pair.left, inout pair.right); }";
    let complete = check(source, 100_000);
    assert!(complete.is_build_accepted(), "{:?}", complete.diagnostics());
    let limited = check(source, complete.metrics().operations.saturating_sub(1));
    assert_eq!(limited.diagnostic_codes(), ["T3007"]);
    assert!(!limited.is_build_accepted());
}

#[test]
fn an_inout_value_may_be_taken_if_it_is_given_back() {
    // Trial. `a` starts full in every case.
    let items = "module test;
        struct W { t: text, n: u8, }
        fn add(take t: text) -> text !{} { take t }
        fn eat(take t: text) -> u8 !{} { 1_u8 }
        fn see(inout t: text) -> u8 !{} { 1_u8 }
        fn step(take t: text) -> Result<text, u8> !{} { Result::Ok(take t) }";
    for (body, wanted) in [
        ("a = add(take a); 1_u8", vec![]),
        ("let old = take a; a = add(take old); 1_u8", vec![]),
        ("let n = eat(take a); a = \"x\"; n", vec![]),
        ("if c { a = add(take a); }; 1_u8", vec![]),
        ("while c { a = add(take a); }; 1_u8", vec![]),
        (
            "let old = take a; if c { a = take old; } else { a = \"x\"; }; 1_u8",
            vec![],
        ),
        (
            "match step(take a) { Result::Ok(t) => { a = take t; 1_u8 }, Result::Err(n) => { a = \"x\"; n }, }",
            vec![],
        ),
        (
            "match take w { W { t, n } => { w = W { t: take t, n: n }; }, }; 1_u8",
            vec![],
        ),
        // Every way out must find it full.
        ("let old = take a; 1_u8", vec!["O4001"]),
        ("eat(take a)", vec!["O4001"]),
        (
            "let old = take a; if c { a = take old; }; 1_u8",
            vec!["O4001"],
        ),
        (
            "let old = take a; if c { return 1_u8; }; a = take old; 1_u8",
            vec!["O4001"],
        ),
        ("while c { let n = eat(take a); }; 1_u8", vec!["O4001"]),
        // An empty one cannot be read, passed on or taken again.
        (
            "let old = take a; let n = see(inout a); a = take old; n",
            vec!["O4001"],
        ),
        (
            "let old = take a; let same = a == \"x\"; a = take old; 1_u8",
            vec!["O4001"],
        ),
        (
            "let n = eat(take a); let m = eat(take a); a = \"x\"; n",
            vec!["O4001"],
        ),
        // A field cannot leave alone, and a `read` value never can.
        (
            "let t = take w.t; w = W { t: take t, n: 1_u8 }; 1_u8",
            vec!["O4006"],
        ),
        ("eat(take r)", vec!["O4005"]),
        ("let b = a; 1_u8", vec!["O4002"]),
    ] {
        let source = format!(
            "{items} fn run(inout a: text, inout w: W, r: text, c: bool) -> u8 !{{}} {{ {body} }}"
        );
        assert_eq!(codes(&source), wanted, "{body}");
    }
    let question = format!(
        "{items} fn run(inout a: text) -> Result<u8, u8> !{{}} {{ a = step(take a)?; Result::Ok(1_u8) }}"
    );
    assert_eq!(codes(&question), ["O4001"]);
}
