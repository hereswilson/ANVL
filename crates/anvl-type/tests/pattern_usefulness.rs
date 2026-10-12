use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{CheckMode, ConstConfig, PatternConfig, PatternLimit, TypeLimits, check_modules};

fn type_limits() -> TypeLimits {
    TypeLimits::new(256, 4_000_000, 4_096, 4_096, 4_096, 4_096, 4 << 20).unwrap()
}

fn check(source_text: &str, pattern: PatternConfig) -> anvl_type::CheckedGraph {
    check_many(&[("main", source_text)], pattern)
}

fn check_many(modules: &[(&str, &str)], pattern: PatternConfig) -> anvl_type::CheckedGraph {
    let tree_limits = TreeLimits::new(2 << 20, 2 << 20, 1_024);
    let sources = modules
        .iter()
        .map(|(_, text)| SourceText::new(text.as_bytes()))
        .collect::<Vec<_>>();
    let parsed = sources
        .iter()
        .map(|source| {
            let lexical = lex(source, LexLimits::new(2 << 20)).unwrap();
            let parsed = parse(
                source,
                &lexical,
                ParseLimits::new(2 << 20, 2 << 20, 1_024, tree_limits),
            )
            .unwrap();
            assert!(
                parsed.is_build_accepted(),
                "parse diagnostics: {:?}",
                parsed.diagnostics()
            );
            parsed
        })
        .collect::<Vec<_>>();
    let inputs = modules
        .iter()
        .zip(&parsed)
        .map(|((path, _), parsed)| ModuleInput::new("pkg:patterns", path, parsed))
        .collect::<Vec<_>>();
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(16, 4_096, 4_096, 4_000_000, 4_096, 2 << 20),
    )
    .unwrap();
    check_modules(
        &inputs,
        &resolved,
        type_limits(),
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        pattern,
    )
    .unwrap()
}

fn core0() -> PatternConfig {
    PatternConfig::core0()
}

#[test]
fn qualified_variants_are_exhaustive_and_repeated_arms_are_unreachable() {
    let checked = check(
        "module main; enum Choice { First, Second, } fn f(take value: Choice) -> bool { match value { Choice::First => true, Choice::Second => false, Choice::Second => true, } }",
        core0(),
    );
    assert_eq!(checked.diagnostic_codes(), ["T3021"]);
    assert!(checked.diagnostics()[0].pattern_arm().is_some());
    assert!(checked.diagnostics()[0].pattern_witness().is_none());
}

#[test]
fn missing_nested_space_has_one_stable_source_witness() {
    let checked = check(
        "module main; enum Maybe<T> { Some(T), None, } fn f(take value: Maybe<bool>) -> bool { match value { Maybe::Some(true) => true, Maybe::None => false, } }",
        core0(),
    );
    assert_eq!(checked.diagnostic_codes(), ["T3020"]);
    assert_eq!(
        checked.diagnostics()[0].pattern_witness(),
        Some("Maybe::Some(false)")
    );
    assert_eq!(checked.pattern_metrics().witnesses, 1);
}

#[test]
fn bare_bindings_and_wildcards_are_irrefutable() {
    let binding = check(
        "module main; enum Choice { Value, } fn f(take value: Choice) -> Choice { match value { Value => Value, } }",
        core0(),
    );
    assert!(binding.is_build_accepted(), "{:?}", binding.diagnostics());

    let catchall = check(
        "module main; fn f(take value: i32) -> i32 { match value { _ => 0, 1 => 1, } }",
        core0(),
    );
    assert_eq!(catchall.diagnostic_codes(), ["T3021"]);
}

#[test]
fn guards_are_bool_checked_and_never_contribute_coverage() {
    let checked = check(
        "module main; enum Choice { First, Second, } fn f(take value: Choice, take flag: bool) -> bool { match value { Choice::First if flag => true, Choice::First => false, Choice::Second => false, } }",
        core0(),
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());

    let only_guard = check(
        "module main; enum Choice { First, } fn f(take value: Choice, take flag: bool) -> bool { match value { Choice::First if flag => true, } }",
        core0(),
    );
    assert_eq!(only_guard.diagnostic_codes(), ["T3020"]);
    assert_eq!(
        only_guard.diagnostics()[0].pattern_witness(),
        Some("Choice::First")
    );

    let bad_guard = check(
        "module main; enum Choice { First, } fn f(take value: Choice) -> bool { match value { Choice::First if 1 => true, Choice::First => false, } }",
        core0(),
    );
    assert_eq!(bad_guard.diagnostic_codes(), ["T3002"]);
}

#[test]
fn record_rest_is_explicit_and_field_order_is_semantically_irrelevant() {
    let complete = check(
        "module main; struct Pair { left: bool, right: bool, } fn f(take value: Pair) -> bool { match value { Pair { right: _, left: true, .. } => true, Pair { left: false, .. } => false, } }",
        core0(),
    );
    assert!(complete.is_build_accepted(), "{:?}", complete.diagnostics());

    let omitted = check(
        "module main; struct Pair { left: bool, right: bool, } fn f(take value: Pair) -> bool { match value { Pair { left } => left, } }",
        core0(),
    );
    assert_eq!(omitted.diagnostic_codes(), ["T3001"]);
    assert!(
        omitted
            .diagnostics()
            .iter()
            .all(|diagnostic| diagnostic.code() != "T3020")
    );

    for invalid in [
        "Pair { left: true, left: false, .. }",
        "Pair { missing: _, .. }",
    ] {
        let source = format!(
            "module main; struct Pair {{ left: bool, right: bool, }} fn f(take value: Pair) -> bool {{ match value {{ {invalid} => true, _ => false, }} }}"
        );
        assert_eq!(check(&source, core0()).diagnostic_codes(), ["T3001"]);
    }
}

#[test]
fn tuple_record_variant_and_generic_payload_shapes_are_exact() {
    let checked = check(
        "module main; enum Item<T> { Unit, Pair(T, bool), Named { value: T, flag: bool, }, } fn f(take item: Item<u8>) -> bool { match item { Item::Unit => false, Item::Pair(_, true) => true, Item::Pair(_, false) => false, Item::Named { flag: true, .. } => true, Item::Named { flag: false, value, } => value == 0_u8, } }",
        core0(),
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());

    let wrong = check(
        "module main; enum Item { Unit, Pair(bool), } fn f(take value: Item) -> bool { match value { Item::Pair => true, _ => false, } }",
        core0(),
    );
    assert_eq!(wrong.diagnostic_codes(), ["T3001"]);
}

#[test]
fn wrong_or_unknown_constructors_do_not_cascade_into_coverage() {
    for pattern in ["Other::Only", "Choice::Missing"] {
        let source = format!(
            "module main; enum Choice {{ Only, }} enum Other {{ Only, }} fn f(take value: Choice) -> bool {{ match value {{ {pattern} => true, }} }}"
        );
        let checked = check(&source, core0());
        assert!(matches!(
            checked.diagnostic_codes().as_slice(),
            ["N2001"] | ["T3001"]
        ));
        assert!(
            checked
                .diagnostics()
                .iter()
                .all(|diagnostic| !matches!(diagnostic.code(), "T3020" | "T3021"))
        );
    }
}

#[test]
fn bool_open_domains_empty_enums_and_never_have_explicit_totality() {
    let boolean = check(
        "module main; fn f(take value: bool) -> bool { match value { true => false, false => true, } }",
        core0(),
    );
    assert!(boolean.is_build_accepted(), "{:?}", boolean.diagnostics());

    let open = check(
        "module main; fn f(take value: i32) -> bool { match value { 0 => false, } }",
        core0(),
    );
    assert_eq!(open.diagnostics()[0].pattern_witness(), Some("_"));

    let empty = check(
        "module main; enum Void { } fn f(take value: Void) -> never { match value { } } fn g(take value: Void) -> never { match value { _ => loop { } , } }",
        core0(),
    );
    assert_eq!(empty.diagnostic_codes(), ["T3021"]);
}

#[test]
fn generated_prelude_variants_use_exact_generic_arguments() {
    let checked = check(
        "module main; fn option(take value: Option<u8>) -> u8 { match value { Option::Some(inner) => inner, Option::None => 0, } } fn result(take value: Result<bool, u8>) -> bool { match value { Result::Ok(inner) => inner, Result::Err(_) => false, } }",
        core0(),
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
}

#[test]
fn aliases_and_imported_variant_metadata_preserve_constructor_identity() {
    let alias = check(
        "module main; enum Choice { First, Second, } type Alias = Choice; fn f(take value: Alias) -> bool { match value { Choice::First => true, Choice::Second => false, } }",
        core0(),
    );
    assert!(alias.is_build_accepted(), "{:?}", alias.diagnostics());

    let imported = check_many(
        &[
            ("defs", "module defs; pub enum Choice { First, Second, }"),
            (
                "main",
                "module main; use defs::Choice; fn f(take value: Choice) -> bool { match value { Choice::First => true, Choice::Second => false, } }",
            ),
        ],
        core0(),
    );
    assert!(imported.is_build_accepted(), "{:?}", imported.diagnostics());

    let constructed = check_many(
        &[
            ("defs", "module defs; pub enum Choice { First, Value(u8), }"),
            (
                "main",
                "module main; use defs::Choice as Local; fn unit()->Local { Local::First } fn tuple()->Local { Local::Value(7_u8) }",
            ),
        ],
        core0(),
    );
    assert!(
        constructed.is_build_accepted(),
        "{:?}",
        constructed.diagnostics()
    );
}

fn assert_limit(source: &str, config: PatternConfig, resource: PatternLimit) {
    let checked = check(source, config);
    assert_eq!(checked.diagnostic_codes(), ["T3007"]);
    let fact = checked.diagnostics()[0].pattern_limit().unwrap();
    assert_eq!(fact.resource(), resource);
    assert_eq!(fact.attempted(), fact.limit() + 1);
    assert!(!checked.is_build_accepted());
    assert!(
        checked
            .declarations()
            .iter()
            .all(|declaration| declaration.ty().is_none())
    );
}

#[test]
fn every_pattern_limit_fails_closed_with_stable_facts() {
    assert!(PatternConfig::new(0, 1, 1, 1, 1).is_err());
    let source = "module main; fn f(take value: (bool, bool,)) -> bool { match value { (true, _) => true, (false, _) => false, } }";
    assert_limit(
        source,
        PatternConfig::new(1, 1_000, 1_000, 1_000, 1).unwrap(),
        PatternLimit::PatternDepth,
    );
    assert_limit(
        source,
        PatternConfig::new(100, 1, 1_000, 1_000, 1).unwrap(),
        PatternLimit::SpecializationSteps,
    );
    assert_limit(
        source,
        PatternConfig::new(100, 1_000, 1, 1_000, 1).unwrap(),
        PatternLimit::LiveMatrixCells,
    );
    assert_limit(
        "module main; enum Maybe<T> { Some(T), None, } fn f(take value: Maybe<bool>) -> bool { match value { Maybe::None => false, } }",
        PatternConfig::new(100, 1_000, 1_000, 1, 1).unwrap(),
        PatternLimit::WitnessNodes,
    );
}

#[test]
fn duplicate_bindings_and_unknown_constructor_parents_are_primary_errors() {
    let duplicate = check(
        "module main; fn f(take value: (bool, bool,)) -> bool { match value { (same, same) => true, } }",
        core0(),
    );
    assert_eq!(duplicate.diagnostic_codes(), ["N2002"]);
    assert_eq!(duplicate.diagnostics()[0].suggested_name(), Some("same_1"));

    let unknown = check(
        "module main; enum Choice { Only, } fn f(take value: Choice) -> bool { match value { Missing::Only => true, } }",
        core0(),
    );
    assert_eq!(unknown.diagnostic_codes(), ["N2001"]);
    assert!(
        unknown
            .diagnostics()
            .iter()
            .all(|diagnostic| !matches!(diagnostic.code(), "T3020" | "T3021"))
    );
}

#[test]
fn separate_match_arms_may_reuse_a_binding_name() {
    let checked = check(
        "module main; enum Choice { First(u8), Second(u8), } fn f(take value: Choice) -> u8 { match value { Choice::First(item) => item, Choice::Second(item) => item, } }",
        core0(),
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
}

#[test]
fn usefulness_is_deterministic_under_arm_and_field_permutations() {
    let left = check(
        "module main; struct Pair { left: bool, right: bool, } fn f(take value: Pair) -> bool { match value { Pair { left: true, right: false } => true, Pair { right: true, left: true } => true, Pair { left: false, .. } => false, } }",
        core0(),
    );
    let right = check(
        "module main; struct Pair { left: bool, right: bool, } fn f(take value: Pair) -> bool { match value { Pair { right: true, left: true } => true, Pair { right: false, left: true } => true, Pair { left: false, .. } => false, } }",
        core0(),
    );
    for checked in [&left, &right] {
        assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
        assert!(checked.diagnostics().is_empty());
        assert_eq!(checked.pattern_metrics().matches, 1);
        assert_eq!(checked.pattern_metrics().arms, 3);
    }
    assert_eq!(left.diagnostic_codes(), right.diagnostic_codes());
    assert_eq!(left.pattern_metrics(), right.pattern_metrics());
}

#[test]
fn never_first_arms_do_not_constrain_later_values() {
    for body in [
        "match true { true => { return; }, false => {}, };",
        "match true { true => {}, false => { return; }, };",
        "loop { match true { true => { break; }, false => {}, }; };",
        "loop { match true { true => { continue; }, false => { break; }, }; };",
    ] {
        let source = format!("module main; fn main()->unit !{{}} {{ {body} }}");
        let checked = check(&source, core0());
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
    let checked = check(
        "module main; fn main()->unit !{} { let v=match true { true=>{ return; }, false=>true, }; }",
        core0(),
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let checked = check(
        "module main; fn main()->unit !{} { let v=match 0_u8 { 0_u8=>{ return; }, 1_u8=>true, _=>1_u8, }; }",
        core0(),
    );
    assert_eq!(checked.diagnostic_codes(), ["T3001"]);
}

#[test]
fn an_explicit_never_result_still_requires_diverging_arms() {
    let checked = check(
        "module main; fn value(flag:bool)->never !{} { match flag { true=>{}, false=>{}, } }",
        core0(),
    );
    assert!(!checked.is_build_accepted());
    assert!(
        checked.diagnostic_codes().contains(&"T3001"),
        "{:?}",
        checked.diagnostics()
    );
    let checked = check(
        "module main; fn value(flag:bool)->never !{} { match flag { true=>loop {}, false=>loop {}, } }",
        core0(),
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
}
