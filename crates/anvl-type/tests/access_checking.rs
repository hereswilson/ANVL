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
        ["O4005"]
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
