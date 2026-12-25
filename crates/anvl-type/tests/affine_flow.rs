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
fn grouping_a_value_that_is_only_read_does_not_create_an_owning_tuple() {
    // A branch would have to own the value it hands on (Decision 0056).
    for expression in ["value", "(value)", "{ value }", "({ value })"] {
        let source = format!(
            "module test; struct Pair {{ value: text, count: u8, }} fn inspect(value: Pair) -> unit !{{}} {{ () }} fn reader(value: Pair) -> unit !{{}} {{ inspect({expression}); }}"
        );
        let checked = check(&source, 100_000);
        assert!(
            checked.is_build_accepted(),
            "{expression}: {:?}",
            checked.diagnostics()
        );
    }
}

#[test]
fn affine_named_owning_positions_require_take_and_reject_reuse() {
    assert_eq!(
        codes("module test; fn missing(take value: text) -> text !{} { value }"),
        ["O4002"]
    );
    assert!(
        check(
            "module test; fn explicit(take value: text) -> text !{} { take value }",
            100_000
        )
        .is_build_accepted()
    );
    assert_eq!(
        codes(
            "module test; fn twice(take value: text) -> text !{} { let first = take value; take value }"
        ),
        ["O4001"]
    );
    assert_eq!(
        codes(
            "module test; fn consume(take value: text) -> unit !{} { () } fn statements(take value: text) -> unit !{} { consume(take value); consume(take value); }"
        ),
        ["O4001"]
    );
}

#[test]
fn copy_take_preserves_initialization() {
    let checked = check(
        "module test; fn copy(take value: u8) -> u8 !{} { let first = take value; value }",
        100_000,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
}

#[test]
fn variant_payloads_own_values_even_when_a_function_shares_the_variant_name() {
    let declarations = "module test; fn Some(value:text)->unit !{} { () }";
    let valid = format!(
        "{declarations} fn wrap(take value:text)->Option<text> !{{}} {{ Option::Some(take value) }}"
    );
    let checked = check(&valid, 100_000);
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    for (body, code) in [
        ("Option::Some(value)", "O4002"),
        (
            "let first=Option::Some(take value); Option::Some(take value)",
            "O4001",
        ),
    ] {
        let source =
            format!("{declarations} fn wrap(take value:text)->Option<text> !{{}} {{ {body} }}");
        assert_eq!(codes(&source), [code], "{source}");
    }
}

#[test]
fn copy_derivation_is_structural_and_alias_transparent() {
    let copy = check(
        "module test; type Byte = u8; struct Pair { first: Byte, second: (bool, [u8; 2],), } fn keep(take pair: Pair) -> Pair !{} { let duplicate = take pair; pair }",
        100_000,
    );
    assert!(copy.is_build_accepted(), "{:?}", copy.diagnostics());

    assert_eq!(
        codes(
            "module test; type Words = text; struct Message { words: Words, } fn move_once(take message: Message) -> Message !{} { let first = take message; take message }"
        ),
        ["O4001"]
    );

    let generic_copy = check(
        "module test; fn keep(take value: Option<u8>) -> Option<u8> !{} { let duplicate = take value; value }",
        100_000,
    );
    assert!(
        generic_copy.is_build_accepted(),
        "{:?}",
        generic_copy.diagnostics()
    );
    assert_eq!(
        codes(
            "module test; fn move_option(take value: Option<text>) -> Option<text> !{} { let first = take value; take value }"
        ),
        ["O4001"]
    );
}

#[test]
fn propagation_checks_enclosing_family_and_consumes_its_operand() {
    let affine = check(
        "module test; fn propagate(take value: Option<text>, take fallback: Option<text>) -> Option<text> !{} { let payload = (take value)?; take fallback }",
        100_000,
    );
    assert!(affine.is_build_accepted(), "{:?}", affine.diagnostics());

    assert_eq!(
        codes(
            "module test; fn missing_take(take value: Option<text>, take fallback: Option<text>) -> Option<text> !{} { let payload = value?; take fallback }"
        ),
        ["O4002"]
    );

    let copy = check(
        "module test; fn copy(value: Option<u8>) -> Option<u8> !{} { let payload = value?; value }",
        100_000,
    );
    assert!(copy.is_build_accepted(), "{:?}", copy.diagnostics());

    assert_eq!(
        codes(
            "module test; fn wrong_error(take value: Result<u8, text>, take fallback: Result<u8, u8>) -> Result<u8, u8> !{} { let payload = (take value)?; take fallback }"
        ),
        ["T3001"]
    );
}

#[test]
fn moved_var_can_be_reinitialized_but_let_cannot_be_assigned() {
    let replaced = check(
        "module test; fn replace(take value: text) -> text !{} { var slot = take value; let moved = take slot; slot = \"new\"; take slot }",
        100_000,
    );
    assert!(replaced.is_build_accepted(), "{:?}", replaced.diagnostics());

    assert_eq!(
        codes("module test; fn bad() -> unit !{} { let slot = \"old\"; slot = \"new\"; }"),
        ["O4007"]
    );
}

#[test]
fn branch_join_requires_initialization_on_every_reachable_path() {
    assert_eq!(
        codes(
            "module test; fn branch(take value: text, take flag: bool) -> text !{} { let selected = if flag { take value } else { \"fallback\" }; take value }"
        ),
        ["O4001"]
    );
}

#[test]
fn terminated_paths_do_not_participate_in_joins() {
    let checked = check(
        "module test; fn choose(take value: text, take flag: bool) -> text !{} { let selected = if flag { return take value; } else { \"fallback\" }; take value }",
        100_000,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
}

#[test]
fn never_returning_calls_terminate_their_control_flow_path() {
    let checked = check(
        "module test; fn stop() -> never !{} { loop {} } fn choose(take value: text, take flag: bool) -> text !{} { let selected = if flag { let moved = take value; stop() } else { \"fallback\" }; take value }",
        100_000,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
}

#[test]
fn short_circuit_and_zero_trip_loop_are_optional_paths() {
    assert_eq!(
        codes(
            "module test; fn consume(take value: text) -> bool !{} { true } fn short(take value: text, take flag: bool) -> text !{} { let used = flag && consume(take value); take value }"
        ),
        ["O4001"]
    );
    assert_eq!(
        codes(
            "module test; fn consume(take value: text) -> unit !{} { () } fn repeat(take value: text, take flag: bool) -> text !{} { let used = while flag { let consumed = consume(take value); }; take value }"
        ),
        ["O4001"]
    );
}

/// A second look at the body would start from what the error left behind. That
/// once went back and forth until the budget ran out, and hid the error.
#[test]
fn a_mistake_in_a_loop_is_reported_once_and_where_it_is() {
    for around in [
        "while n < 3 { BODY }",
        "for i in 0..3 { BODY }",
        "loop { BODY }",
        "while n < 3 { while n < 2 { BODY }; }",
        "loop { for i in 0..3 { BODY }; }",
    ] {
        for (body, code, place) in [
            // `u` lacks its `take`.
            ("let u = join(take v); v = u;", "O4002", "u;"),
            ("let u = take v; eat(take u); v = u;", "O4001", "u;"),
            ("eat(take v); v = u;", "O4002", "u;"),
            ("eat(take v); lent = \"x\";", "O4003", "lent ="),
            // Right in the first pass and wrong in the second one.
            ("eat(take v);", "O4001", "v);"),
        ] {
            let around = around.replace("BODY", body);
            let source = format!(
                "module test; fn eat(take value: text) -> unit !{{}} {{ () }} fn join(take value: text) -> text !{{}} {{ take value }} fn run(lent: text) !{{}} {{ let u = \"u\"; var v = \"v\"; let n = 0; {around}; }}"
            )
            // Each body declares its own `u`, or uses the one outside.
            .replace(
                if body.contains("let u") { "let u = \"u\"; " } else { "\0" },
                "",
            );
            let checked = check(&source, 100_000);
            assert_eq!(checked.diagnostic_codes(), [code], "{source}");
            let label = checked.diagnostics()[0].expression();
            let start = label.rsplit(':').nth(1).unwrap().parse::<usize>().unwrap();
            assert!(
                source[start..].trim_start().starts_with(place),
                "{source}: {}",
                &source[start..]
            );
        }
    }
}

#[test]
fn a_for_loop_may_run_its_body_never_or_many_times() {
    for (body, wanted) in [
        // The second pass would find `t` empty, and so might the code after it.
        ("for i in 0..3 { eat(take t); }; 1_u8", vec!["O4001"]),
        (
            "for i in 0..3 { eat(take t); break; }; eat(take t)",
            vec!["O4001"],
        ),
        (
            "let u = take t; for i in 0..3 { t = \"x\"; }; eat(take t)",
            vec!["O4001"],
        ),
        ("for i in 0..3 { eat(take t); break; }; 1_u8", vec![]),
        (
            "for i in 0..3 { eat(take t); t = \"x\"; }; eat(take t)",
            vec![],
        ),
        (
            "for i in 0..3 { if i == 1 { continue; }; let u = take t; t = take u; }; eat(take t)",
            vec![],
        ),
        // Both ends are read before the first pass.
        ("for i in 0..text::byte_len(t) { }; eat(take t)", vec![]),
        (
            "for i in 0..usize_of(take t) { }; eat(take t)",
            vec!["O4001"],
        ),
        ("for i in 0..3 { let i2 = i; }; eat(take t)", vec![]),
    ] {
        let source = format!(
            "module test; fn eat(take value: text) -> u8 !{{}} {{ 1_u8 }} fn usize_of(take value: text) -> usize !{{}} {{ 1_usize }} fn run() -> u8 !{{}} {{ var t = \"t\"; {body} }}"
        );
        assert_eq!(codes(&source), wanted, "{body}");
    }
}

#[test]
fn loop_fixed_points_and_value_breaks_preserve_affine_state() {
    let repeating = check(
        "module test; fn consume(take value: text) -> unit !{} { () } fn repeat(take initial: text) -> never !{} { var value = take initial; loop { let consumed = consume(take value); value = \"again\"; } }",
        100_000,
    );
    assert!(
        repeating.is_build_accepted(),
        "{:?}",
        repeating.diagnostics()
    );

    assert_eq!(
        codes(
            "module test; fn consume(take value: text) -> unit !{} { () } fn repeat(take initial: text) -> never !{} { var value = take initial; loop { let consumed = consume(take value); } }"
        ),
        ["O4001"]
    );

    let broken = check(
        "module test; fn once(take value: text) -> text !{} { loop { break take value; } }",
        100_000,
    );
    assert!(broken.is_build_accepted(), "{:?}", broken.diagnostics());
    assert_eq!(
        codes("module test; fn once(take value: text) -> text !{} { loop { break value; } }"),
        ["O4002"]
    );
}

#[test]
fn take_parameter_uses_concrete_copy_status() {
    let copy = check(
        "module test; fn identity<T>(take value: T) -> T !{} { take value } fn copy() -> u8 !{} { let value = 1_u8; let result = identity(take value); value }",
        100_000,
    );
    assert!(copy.is_build_accepted(), "{:?}", copy.diagnostics());

    assert_eq!(
        codes(
            "module test; fn identity<T>(take value: T) -> T !{} { take value } fn affine() -> text !{} { let value = \"x\"; identity(value) }"
        ),
        ["O4002"]
    );
}

#[test]
fn match_transfer_is_whole_root_and_arm_local() {
    let moved = check(
        "module test; fn select(take value: text) -> text !{} { match take value { item => take item, } }",
        100_000,
    );
    assert!(moved.is_build_accepted(), "{:?}", moved.diagnostics());

    let read = check(
        "module test; fn inspect(take value: text) -> text !{} { let unit = match value { _ => (), }; take value }",
        100_000,
    );
    assert!(read.is_build_accepted(), "{:?}", read.diagnostics());

    assert_eq!(
        codes(
            "module test; fn missing(take value: text) -> text !{} { match value { item => take item, } }"
        ),
        // Decision 0025: a non-consuming binding is a loan and cannot transfer its referent.
        ["O4005"]
    );
}

#[test]
fn nested_affine_pattern_bindings_have_arm_local_move_state() {
    assert_eq!(
        codes(
            "module test; enum Wrapped { Text(text), } fn twice(take value: Wrapped) -> text !{} { match take value { Wrapped::Text(item) => { let first = take item; take item }, } }"
        ),
        ["O4001"]
    );
}

#[test]
fn an_empty_exhaustive_match_terminates_ownership_flow() {
    let checked = check(
        "module test; enum Void {} fn unreachable(take impossible: Void, take value: text) -> text !{} { let first = take value; let absurd = match impossible {}; take value }",
        100_000,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
}

#[test]
fn assignment_evaluates_rhs_before_reinitializing_the_target() {
    assert!(
        codes(
            "module test; fn self_move(take value: text) -> text !{} { var slot = take value; slot = take slot; take slot }"
        )
        .is_empty()
    );
    assert_eq!(
        codes(
            "module test; struct Pair { first: text, second: text, } fn projection_after_move(take pair: Pair) -> unit !{} { var slot = take pair; let moved = take slot; slot.first = \"new\"; }"
        ),
        ["O4001"]
    );
}

#[test]
fn partial_take_is_rejected_without_moving_the_root() {
    assert_eq!(
        codes(
            "module test; struct Pair { first: text, second: text, } fn partial(take pair: Pair) -> Pair !{} { let field = take pair.first; take pair }"
        ),
        ["O4006"]
    );
    assert_eq!(
        codes(
            "module test; struct Pair { first: text, second: text, } fn moved_root(take pair: Pair) -> unit !{} { let moved = take pair; let field = take pair.first; }"
        ),
        ["O4001"]
    );

    assert_eq!(
        codes(
            "module test; struct Pair { first: text, second: text, } fn missing_marker(take pair: Pair) -> Pair !{} { let field = pair.first; take pair }"
        ),
        ["O4002"]
    );

    let copied_projection = check(
        "module test; struct Pair { label: text, code: u8, } fn inspect(take pair: Pair) -> Pair !{} { let code = pair.code; take pair }",
        100_000,
    );
    assert!(
        copied_projection.is_build_accepted(),
        "{:?}",
        copied_projection.diagnostics()
    );
}

#[test]
fn ownership_work_is_bounded_by_the_existing_operation_limit() {
    let checked = check(
        "module test; fn limited(take value: text) -> text !{} { let first = take value; take value }",
        12,
    );
    assert_eq!(checked.diagnostic_codes(), ["T3007"]);
    assert!(!checked.is_build_accepted());
}

#[test]
fn branch_order_and_irrelevant_copy_roots_do_not_change_outcomes() {
    let left = codes(
        "module test; fn branch(take value: text, take flag: bool) -> text !{} { let selected = if flag { take value } else { \"fallback\" }; take value }",
    );
    let reversed = codes(
        "module test; fn branch(take value: text, take flag: bool) -> text !{} { let selected = if flag { \"fallback\" } else { take value }; take value }",
    );
    let noisy = codes(
        "module test; fn branch(take value: text, take flag: bool) -> text !{} { let irrelevant = take flag; let selected = if flag { take value } else { \"fallback\" }; take value }",
    );
    assert_eq!(left, ["O4001"]);
    assert_eq!(reversed, left);
    assert_eq!(noisy, left);
}
