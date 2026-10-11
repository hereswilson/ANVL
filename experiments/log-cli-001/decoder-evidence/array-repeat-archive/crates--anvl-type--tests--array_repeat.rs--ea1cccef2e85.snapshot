use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CheckMode, CheckedGraph, ConstConfig, ConstLimit, PatternConfig, TypeLimits, check_modules,
};

fn checked(source: &str, config: ConstConfig) -> CheckedGraph {
    let source = SourceText::new(source.as_bytes());
    let lexical = lex(&source, LexLimits::new(16_384)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(16_384, 16_384, 128, TreeLimits::new(65_536, 16_384, 128)),
    )
    .unwrap();
    assert!(
        parsed.is_build_accepted(),
        "repeat must parse: {:?}",
        parsed.diagnostics()
    );
    let inputs = [ModuleInput::new("pkg:repeat", "main", &parsed)];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(8, 256, 256, 100_000, 128, 65_536),
    )
    .unwrap();
    check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(128, 100_000, 256, 256, 256, 256, 65_536).unwrap(),
        CheckMode::Build,
        config,
        PatternConfig::core0(),
    )
    .unwrap()
}

fn accepted(source: &str, width: u16) -> CheckedGraph {
    let result = checked(source, ConstConfig::core0(width).unwrap());
    assert!(result.is_build_accepted(), "{:?}", result.diagnostics());
    result
}

#[test]
fn repeat_context_and_inference_cover_zero_one_many_and_literal_spellings() {
    for width in [32, 64] {
        for (length, spelling) in [(0, "0"), (1, "1"), (3, "0x3"), (16, "1_6")] {
            accepted(
                &format!(
                    "module main; fn main() -> [u8; {length}] !{{}} {{ [{length}; {spelling}] }}"
                ),
                width,
            );
            accepted(
                &format!(
                    "module main; fn main() -> [u32; {length}] !{{}} {{ let values = [7_u32; {spelling}]; values }}"
                ),
                width,
            );
        }
    }
}

#[test]
fn nested_record_tuple_variant_and_unit_copy_seeds_are_accepted() {
    for width in [32, 64] {
        for source in [
            "module main; struct Pair { left: u8, right: u8, } fn main() -> [Pair; 3] !{} { [Pair { left: 2, right: 7 }; 3] }",
            "module main; enum Item { None, Some(u8), } fn main(seed: Item) -> [Item; 3] !{} { [seed; 3] }",
            "module main; fn main() -> [(u8, bool,); 3] !{} { [(7, true,); 3] }",
            "module main; fn main() -> [[(); 2]; 3] !{} { [[(); 2]; 3] }",
        ] {
            accepted(source, width);
        }
    }
}

#[test]
fn repeat_rejects_affine_seeds_even_at_zero_and_one() {
    for width in [32, 64] {
        for length in [0, 1, 3] {
            for seed in ["value", "take value"] {
                let result = checked(
                    &format!(
                        "module main; fn main(take value: text) -> () !{{}} {{ let values = [{seed}; {length}]; () }}"
                    ),
                    ConstConfig::core0(width).unwrap(),
                );
                assert!(
                    result.diagnostic_codes().contains(&"T3001"),
                    "affine seed accepted or rejected for the wrong reason at N={length}: {:?}",
                    result.diagnostics()
                );
            }
        }
    }
}

#[test]
fn repeat_rejects_context_length_and_element_mismatches() {
    for source in [
        "module main; fn main() -> [u8; 2] !{} { [1; 3] }",
        "module main; fn main() -> [u8; 0] !{} { [true; 0] }",
        "module main; fn main() -> [u8; 3] !{} { [256; 3] }",
    ] {
        assert!(!checked(source, ConstConfig::core0(64).unwrap()).is_build_accepted());
    }
}

#[test]
fn repeat_length_is_target_sized_without_materializing_the_array() {
    let source = "module main; fn main() -> () !{} { let values = [(); 4294967296]; () }";
    let result = checked(source, ConstConfig::core0(32).unwrap());
    assert!(
        result.diagnostic_codes().contains(&"T3002"),
        "{:?}",
        result.diagnostics()
    );
    accepted(source, 64);
    let result = checked(
        "module main; fn main() -> () !{} { let values = [(); 18446744073709551616]; () }",
        ConstConfig::core0(64).unwrap(),
    );
    assert!(
        result.diagnostic_codes().contains(&"T3002"),
        "{:?}",
        result.diagnostics()
    );
}

#[test]
fn repeat_length_is_a_literal_not_an_expression_or_runtime_value() {
    for length in ["-1", "1 + 2", "length", "3.0", "3,"] {
        let text = format!(
            "module main; fn main(length: usize) -> () !{{}} {{ let values = [7_u8; {length}]; () }}"
        );
        let source = SourceText::new(text.as_bytes());
        let lexical = lex(&source, LexLimits::new(16_384)).unwrap();
        let parsed = parse(
            &source,
            &lexical,
            ParseLimits::new(16_384, 16_384, 128, TreeLimits::new(65_536, 16_384, 128)),
        )
        .unwrap();
        assert!(!parsed.is_build_accepted(), "accepted length {length}");
    }
}

#[test]
fn constant_repeat_matches_independent_explicit_values() {
    for width in [32, 64] {
        let result = accepted(
            "module main; const values: [[u8; 2]; 3] = [[7; 2]; 3]; const expected: [[u8; 2]; 3] = [[7, 7], [7, 7], [7, 7]]; const same: bool = values == expected;",
            width,
        );
        let comparison = result
            .constants()
            .iter()
            .find(|value| value.as_bool().is_some())
            .unwrap();
        assert_eq!(comparison.as_bool(), Some(true));
        let result = accepted(
            "module main; enum Item { None, Some(u8), } const values: [Item; 3] = [Item::Some(7); 3]; const expected: [Item; 3] = [Item::Some(7), Item::Some(7), Item::Some(7)]; const same: bool = values == expected;",
            width,
        );
        assert_eq!(
            result.constants().iter().find_map(|value| value.as_bool()),
            Some(true)
        );
    }
}

#[test]
fn zero_length_does_not_hide_seed_effects_or_constant_ineligibility() {
    let source = "module main; fn seed() -> u8 !{panic} { 1_u8 / 0_u8 } fn main() -> [u8; 0] !{} { [seed(); 0] }";
    let result = checked(source, ConstConfig::core0(64).unwrap());
    assert!(
        result.diagnostic_codes().contains(&"E5001"),
        "{:?}",
        result.diagnostics()
    );
    let result = checked(
        "module main; fn seed() -> u8 !{} { 7_u8 } const values: [u8; 0] = [seed(); 0];",
        ConstConfig::core0(64).unwrap(),
    );
    assert_eq!(result.diagnostic_codes(), vec!["K6101"]);
    accepted(
        "module main; fn seed() -> u8 !{panic} { 1_u8 / 0_u8 } fn main() -> [u8; 0] !{panic} { [seed(); 0] }",
        64,
    );
}

#[test]
fn structural_affine_seeds_are_rejected_instead_of_moved_into_repetition() {
    for length in [0, 1] {
        for (declaration, ty) in [
            ("struct Bag { value: text, }", "Bag"),
            ("enum Bag { Value(text), }", "Bag"),
            ("", "[text; 1]"),
        ] {
            let result = checked(
                &format!(
                    "module main; {declaration} fn main(take seed: {ty}) -> () !{{}} {{ let values = [take seed; {length}]; () }}"
                ),
                ConstConfig::core0(64).unwrap(),
            );
            assert!(
                result.diagnostic_codes().contains(&"T3001"),
                "{ty} N{length}: {:?}",
                result.diagnostics()
            );
        }
    }
}

#[test]
fn constant_repeat_shape_walk_has_exact_bounded_operation_cost() {
    // Evaluate the repeat and seed; visit each logical seed node only for N>0.
    // Nested example: 3 evaluations + 1 inner walk + 3 outer walk = 7.
    for (source, steps) in [
        ("module main; const values: [u8; 0] = [7; 0];", 2),
        ("module main; const values: [u8; 1] = [7; 1];", 3),
        ("module main; const values: [u8; 3] = [7; 3];", 3),
        ("module main; const values: [[u8; 2]; 3] = [[7; 2]; 3];", 7),
    ] {
        let config = |limit| ConstConfig::new(64, limit, 256, 128, 256, 256).unwrap();
        let result = checked(source, config(steps));
        assert!(result.is_build_accepted(), "{:?}", result.diagnostics());
        assert_eq!(result.const_metrics().operation_steps, steps);
        let result = checked(source, config(steps - 1));
        assert_eq!(result.diagnostic_codes(), vec!["K6104"]);
        let fact = result.diagnostics()[0].constant_limit().unwrap();
        assert_eq!(fact.resource(), ConstLimit::OperationSteps);
        assert_eq!(fact.attempted(), steps);
    }
}

#[test]
fn constant_repeat_evaluates_failing_seed_even_when_empty() {
    for length in [0, 1, 3] {
        let result = checked(
            &format!("module main; const values: [u8; {length}] = [1_u8 / 0_u8; {length}];"),
            ConstConfig::core0(64).unwrap(),
        );
        assert_eq!(result.diagnostic_codes(), vec!["K6103"]);
    }
}

#[test]
fn constant_repeat_charges_expanded_nodes_at_literal_boundaries() {
    // Seed evaluation retains its ordinary charges. The new result adds its
    // entire logical tree, independent of Arc sharing or zero-byte storage.
    for (source, nodes) in [
        ("module main; const values: [u8; 0] = [7; 0];", 2),
        ("module main; const values: [u8; 1] = [7; 1];", 3),
        ("module main; const values: [u8; 3] = [7; 3];", 5),
        ("module main; const values: [[u8; 2]; 3] = [[7; 2]; 3];", 14),
        (
            "module main; const values: [[(); 2]; 3] = [[(); 2]; 3];",
            14,
        ),
        (
            "module main; const pair: [u8; 2] = [1, 2]; const values: [[u8; 2]; 3] = [pair; 3];",
            13,
        ),
    ] {
        for width in [32, 64] {
            let config = |limit| ConstConfig::new(width, 100_000, 256, 128, limit, 256).unwrap();
            let result = checked(source, config(nodes));
            assert!(
                result.is_build_accepted(),
                "{source}: {:?}",
                result.diagnostics()
            );
            assert_eq!(result.const_metrics().materialized_value_nodes, nodes);
            let rejected = checked(source, config(nodes - 1));
            assert_eq!(rejected.diagnostic_codes(), vec!["K6104"], "{source}");
            let fact = rejected.diagnostics()[0].constant_limit().unwrap();
            assert_eq!(fact.resource(), ConstLimit::MaterializedValueNodes);
            assert_eq!(fact.attempted(), nodes);
        }
    }
}

#[test]
fn huge_zero_byte_constant_repeats_fail_before_materialization() {
    for length in ["262144", "18446744073709551615"] {
        let result = checked(
            &format!("module main; const values: [(); {length}] = [(); {length}];"),
            ConstConfig::core0(64).unwrap(),
        );
        assert_eq!(result.diagnostic_codes(), vec!["K6104"]);
        assert_eq!(
            result.diagnostics()[0].constant_limit().unwrap().resource(),
            ConstLimit::MaterializedValueNodes
        );
    }
}
