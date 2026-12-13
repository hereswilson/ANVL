use std::collections::BTreeMap;

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, CheckedGraph, ConstConfig, Effect, PatternConfig, TypeLimits,
    check_modules,
};

struct Outcome {
    graph: CheckedGraph,
    symbols: BTreeMap<String, String>,
}

fn check(source_text: &str, max_operations: usize) -> Outcome {
    check_at_width(source_text, max_operations, 64)
}

fn check_at_width(source_text: &str, max_operations: usize, pointer_width: u16) -> Outcome {
    check_with_limits(source_text, max_operations, pointer_width, 4_000, 32_768)
}

fn check_with_limits(
    source_text: &str,
    max_operations: usize,
    pointer_width: u16,
    max_explanation_operations: usize,
    max_response_bytes: usize,
) -> Outcome {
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
        ResolveLimits::new(16, 256, 256, 100_000, 128, 1 << 20),
    )
    .unwrap();
    let symbols = resolved.modules()[0]
        .symbols()
        .iter()
        .map(|symbol| (symbol.name().to_owned(), symbol.id().to_owned()))
        .collect();
    let graph = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(
            64,
            max_operations,
            64,
            512,
            128,
            max_explanation_operations,
            max_response_bytes,
        )
        .unwrap(),
        CheckMode::Build,
        ConstConfig::core0(pointer_width).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    Outcome { graph, symbols }
}

fn effects(outcome: &Outcome, name: &str) -> Vec<Effect> {
    let declaration = outcome.graph.declaration(&outcome.symbols[name]).unwrap();
    let CanonicalType::Function { effects, .. } = declaration.ty().unwrap() else {
        panic!("{name} is not a function")
    };
    effects.to_vec()
}

#[test]
fn scalar_text_construction_requires_a_character_and_allocation() {
    for width in [32, 64] {
        let check = |body: &str| check_at_width(body, 100_000, width);
        let good = check("module test; fn f(c: char) -> text { text::clone(text::from_char(c)) }");
        assert!(good.graph.is_build_accepted());
        assert_eq!(effects(&good, "f"), [Effect::Alloc]);
        let pure = check("module test; fn f(c: char) -> text !{} { text::from_char(c) }");
        assert_eq!(pure.graph.diagnostic_codes(), ["E5001"]);
        assert_eq!(
            pure.graph.diagnostics()[0].effect_excess(),
            Some(&[Effect::Alloc][..])
        );
        let integer = check("module test; fn f() -> text !{alloc} { text::from_char(65_u32) }");
        assert_eq!(integer.graph.diagnostic_codes(), ["T3001"]);
    }
}

#[test]
fn omitted_private_effects_reach_a_recursive_least_fixed_point() {
    let outcome = check(
        "module test; fn first() -> unit { second(); } fn second() -> unit { third(); } fn third() -> unit { first(); panic(\"stop\"); }",
        100_000,
    );
    assert!(
        outcome.graph.is_build_accepted(),
        "{:?}",
        outcome.graph.diagnostics()
    );
    for name in ["first", "second", "third"] {
        assert_eq!(effects(&outcome, name), [Effect::Panic]);
    }
}

#[test]
fn clauses_distinguish_omission_unknown_names_and_duplicates() {
    let outcome = check(
        "module test; pub fn missing() -> unit { () } fn unknown() -> unit !{network} { () } fn duplicate() -> unit !{alloc, alloc} { () }",
        100_000,
    );
    assert_eq!(
        outcome.graph.diagnostic_codes(),
        ["E5003", "E5003", "E5003"]
    );
    assert_eq!(
        outcome
            .graph
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.reason().unwrap())
            .collect::<Vec<_>>(),
        [
            "missing_public_clause",
            "unknown_effect",
            "duplicate_effect"
        ]
    );
}

#[test]
fn declared_bounds_and_contract_panic_have_one_causal_diagnostic() {
    let body = check(
        "module test; fn excess() -> unit !{} { panic(\"body\"); }",
        100_000,
    );
    assert_eq!(body.graph.diagnostic_codes(), ["E5001"]);
    assert_eq!(
        body.graph.diagnostics()[0].effect_excess(),
        Some(&[Effect::Panic][..])
    );
    assert!(
        body.graph.diagnostics()[0]
            .effect_causal_path()
            .unwrap()
            .len()
            >= 2
    );

    let contract = check(
        "module test; fn guarded() -> unit !{} requires true; { () }",
        100_000,
    );
    assert_eq!(contract.graph.diagnostic_codes(), ["C6001"]);
    assert_eq!(contract.graph.effect_metrics().contracts_proved, 1);
}

#[test]
fn contracts_enforce_scope_phase_type_and_totality() {
    let scope = check(
        "module test; fn bad(value: bool) -> bool !{panic} requires result; { value }",
        100_000,
    );
    assert_eq!(scope.graph.diagnostic_codes(), ["C6002"]);
    assert_eq!(scope.graph.diagnostics()[0].reason(), Some("result_scope"));

    let order = check(
        "module test; fn bad(value: bool) -> bool !{panic} ensures result; requires value; { value }",
        100_000,
    );
    assert_eq!(order.graph.diagnostic_codes(), ["C6002"]);
    assert_eq!(order.graph.diagnostics()[0].reason(), Some("phase_order"));

    assert_eq!(
        check(
            "module test; fn bad(value: u8) -> unit !{panic} requires value; { () }",
            100_000,
        )
        .graph
        .diagnostic_codes(),
        ["T3030"]
    );
    let partial = check(
        "module test; fn bad(value: u8) -> bool !{panic} requires 1_u8 / value == 0_u8; { true }",
        100_000,
    );
    assert_eq!(partial.graph.diagnostic_codes(), ["E5002"]);
    assert_eq!(
        partial.graph.diagnostics()[0].reason(),
        Some("partial_operator")
    );
}

#[test]
fn function_calls_are_forbidden_in_contracts_even_when_pure() {
    let outcome = check(
        "module test; fn pure() -> bool !{} { true } fn bad() -> unit !{panic} requires pure(); { () }",
        100_000,
    );
    assert_eq!(outcome.graph.diagnostic_codes(), ["E5002"]);
    assert_eq!(outcome.graph.diagnostics()[0].reason(), Some("call"));
}

#[test]
fn contract_loops_mutation_and_moves_are_rejected_before_checking_the_body() {
    for (condition, reason) in [
        ("(loop { break value > 0_u8; })", "loop"),
        ("{ while false { }; true }", "loop"),
        ("{ value = 5_u8; true }", "mutation"),
        ("{ if true { value = value + 1_u8; }; true }", "mutation"),
        ("take value == 7_u8", "ownership"),
    ] {
        for phase in ["requires", "ensures"] {
            let source = format!(
                "module test; fn bad(inout value:u8)->u8 !{{panic}} {phase} {condition}; {{ value }}"
            );
            let outcome = check(&source, 100_000);
            assert_eq!(outcome.graph.diagnostic_codes(), ["E5002"], "{source}");
            assert_eq!(outcome.graph.diagnostics()[0].reason(), Some(reason));
            assert_eq!(outcome.graph.effect_metrics().contracts_checked, 0);
            assert_eq!(outcome.graph.effect_metrics().contracts_proved, 0);
        }
    }
}

#[test]
fn contextual_function_effect_inclusion_only_widens() {
    let accepted = check(
        "module test; fn pure() -> unit !{} { () } fn apply(callback: fn() -> unit !{panic}) -> unit !{panic} { callback(); } fn ok() -> unit !{panic} { apply(pure); }",
        100_000,
    );
    assert!(
        accepted.graph.is_build_accepted(),
        "{:?}",
        accepted.graph.diagnostics()
    );

    let rejected = check(
        "module test; fn risky() -> unit !{panic} { panic(\"x\"); } fn apply(callback: fn() -> unit !{}) -> unit !{} { callback(); } fn bad() -> unit !{} { apply(risky); }",
        100_000,
    );
    assert_eq!(rejected.graph.diagnostic_codes(), ["E5001"]);
}

#[test]
fn checked_operations_and_allocation_produce_precise_effects() {
    let outcome = check(
        "module test; fn safe(values: [u8; 2]) -> u8 { values[1] } fn risky(values: [u8; 2], index: usize) -> u8 { values[index] } fn allocate(take value: u8) -> unit { let allocation = box(take value); () } fn recover(take value: u8) -> unit { let allocation = try_box(take value); () }",
        100_000,
    );
    assert!(
        outcome.graph.is_build_accepted(),
        "{:?}",
        outcome.graph.diagnostics()
    );
    assert_eq!(effects(&outcome, "safe"), []);
    assert_eq!(effects(&outcome, "risky"), [Effect::Panic]);
    assert_eq!(effects(&outcome, "allocate"), [Effect::Alloc]);
    assert_eq!(effects(&outcome, "recover"), [Effect::Alloc]);
    let metrics = outcome.graph.effect_metrics();
    assert_eq!(metrics.infallible_allocations, 1);
    assert_eq!(metrics.fallible_allocations, 1);
    assert!(metrics.worklist_visits >= 4);
}

#[test]
fn effect_work_uses_the_existing_operation_budget_without_partial_acceptance() {
    let source = "module test; fn first() -> unit { second(); } fn second() -> unit { third(); } fn third() -> unit { first(); panic(\"stop\"); }";
    let complete = check(source, 100_000);
    assert!(complete.graph.is_build_accepted());
    let limited = check(
        source,
        complete.graph.metrics().operations.saturating_sub(1),
    );
    assert_eq!(limited.graph.diagnostic_codes(), ["T3007"]);
    assert!(!limited.graph.is_build_accepted());
    assert!(
        limited
            .graph
            .declarations()
            .iter()
            .all(|declaration| declaration.ty().is_none())
    );
}

#[test]
fn causal_diagnostics_obey_explanation_and_response_budgets() {
    let source = "module test; fn excess() -> unit !{} { panic(\"body\"); }";
    for limited in [
        check_with_limits(source, 100_000, 64, 3, 32_768),
        check_with_limits(source, 100_000, 64, 4_000, 80),
    ] {
        assert_eq!(limited.graph.diagnostic_codes(), ["T3007"]);
        assert!(!limited.graph.is_build_accepted());
        assert!(
            limited
                .graph
                .declarations()
                .iter()
                .all(|declaration| declaration.ty().is_none())
        );
    }
}

#[test]
fn static_possibility_includes_branches_and_short_circuit_but_not_dead_suffixes() {
    let outcome = check(
        "module test; fn risky() -> bool { panic(\"x\"); } fn alternatives(take value: u8) -> unit { if true { let allocation = box(take value); } else { panic(\"x\"); } } fn short() -> bool { false && risky() } fn terminal(take value: u8) -> never { panic(\"first\"); box(take value); }",
        100_000,
    );
    assert!(
        outcome.graph.is_build_accepted(),
        "{:?}",
        outcome.graph.diagnostics()
    );
    assert_eq!(
        effects(&outcome, "alternatives"),
        [Effect::Alloc, Effect::Panic]
    );
    assert_eq!(effects(&outcome, "short"), [Effect::Panic]);
    assert_eq!(effects(&outcome, "terminal"), [Effect::Panic]);
}

#[test]
fn explicit_callee_summaries_are_requirements_not_body_guesses() {
    let outcome = check(
        "module test; pub fn imported_shape() -> unit !{io} { () } fn caller() -> unit { imported_shape(); }",
        100_000,
    );
    assert!(
        outcome.graph.is_build_accepted(),
        "{:?}",
        outcome.graph.diagnostics()
    );
    assert_eq!(effects(&outcome, "caller"), [Effect::Io]);
}

#[test]
fn imported_effect_summaries_propagate_across_modules() {
    let sources = [
        SourceText::new(b"module b; use a::host; fn caller() -> unit { host(); }".to_vec()),
        SourceText::new(b"module a; pub fn host() -> unit !{io} { () }".to_vec()),
    ];
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let parsed = sources
        .iter()
        .map(|source| {
            let lexical = lex(source, LexLimits::new(1 << 20)).unwrap();
            parse(
                source,
                &lexical,
                ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    let inputs = [
        ModuleInput::new("pkg:cross", "b", &parsed[0]),
        ModuleInput::new("pkg:cross", "a", &parsed[1]),
    ];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(16, 256, 256, 100_000, 128, 1 << 20),
    )
    .unwrap();
    let caller = resolved
        .module("pkg:cross", "b")
        .unwrap()
        .symbol("caller")
        .unwrap()
        .id()
        .to_owned();
    let graph = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(64, 100_000, 64, 512, 128, 4_000, 32_768).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    assert!(graph.is_build_accepted(), "{:?}", graph.diagnostics());
    let CanonicalType::Function { effects, .. } = graph.declaration(&caller).unwrap().ty().unwrap()
    else {
        panic!("caller is not a function")
    };
    assert_eq!(effects.as_ref(), [Effect::Io]);
}

#[test]
fn exact_checked_proofs_remove_only_concrete_panic_observations() {
    let outcome = check(
        "module test; fn safe() -> u8 { 1_u8 + 2_u8 } fn overflow() -> u8 { 255_u8 + 1_u8 }",
        100_000,
    );
    assert!(
        outcome.graph.is_build_accepted(),
        "{:?}",
        outcome.graph.diagnostics()
    );
    assert_eq!(effects(&outcome, "safe"), []);
    assert_eq!(effects(&outcome, "overflow"), [Effect::Panic]);
}

#[test]
fn exact_usize_proofs_respect_the_target_pointer_width() {
    let source = "module test; fn boundary() -> usize { 4294967295_usize + 1_usize }";
    let width32 = check_at_width(source, 100_000, 32);
    let width64 = check_at_width(source, 100_000, 64);
    assert_eq!(effects(&width32, "boundary"), [Effect::Panic]);
    assert_eq!(effects(&width64, "boundary"), []);
}

#[test]
fn contract_proof_status_is_bounded_and_public_panic_remains() {
    let outcome = check(
        "module test; pub fn proven(value: bool) -> bool !{panic} requires true; ensures result == value; { value } fn checked(value: bool) -> bool requires false; { value }",
        100_000,
    );
    assert!(
        outcome.graph.is_build_accepted(),
        "{:?}",
        outcome.graph.diagnostics()
    );
    assert_eq!(effects(&outcome, "proven"), [Effect::Panic]);
    assert_eq!(effects(&outcome, "checked"), [Effect::Panic]);
    let metrics = outcome.graph.effect_metrics();
    assert_eq!(metrics.contracts_proved, 1);
    assert_eq!(metrics.contracts_checked, 2);
}

#[test]
fn generated_text_bindings_preserve_allocation_and_pure_queries() {
    let outcome = check(
        "module test; fn duplicate(value: text) -> text { text::clone(value) } fn length(value: text) -> usize { text::byte_len(value) }",
        100_000,
    );
    assert!(
        outcome.graph.is_build_accepted(),
        "{:?}",
        outcome.graph.diagnostics()
    );
    assert_eq!(effects(&outcome, "duplicate"), [Effect::Alloc]);
    assert_eq!(effects(&outcome, "length"), []);
}
