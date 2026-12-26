use std::collections::{BTreeMap, BTreeSet};

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_spec::PRELUDE_INTEGER_CONSTANTS;
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, ConstConfig, ConstLimit, PrimitiveType, TypeLimits, check_modules,
};

fn type_limits() -> TypeLimits {
    TypeLimits::new(128, 2_000_000, 1_024, 1_024, 1_024, 1_024, 1 << 20).unwrap()
}

fn check(
    modules: &[(&str, &str)],
    config: ConstConfig,
) -> (anvl_type::CheckedGraph, BTreeMap<String, String>) {
    let sources = modules
        .iter()
        .map(|(_, text)| SourceText::new(text.as_bytes().to_vec()))
        .collect::<Vec<_>>();
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let parsed = sources
        .iter()
        .map(|source| {
            let lexical = lex(source, LexLimits::new(1 << 20)).unwrap();
            let parsed = parse(
                source,
                &lexical,
                ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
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
        .map(|((path, _), parsed)| ModuleInput::new("pkg:const", path, parsed))
        .collect::<Vec<_>>();
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(64, 4_096, 4_096, 2_000_000, 1_024, 1 << 20),
    )
    .unwrap();
    let symbols = resolved
        .modules()
        .iter()
        .flat_map(|module| {
            module.symbols().iter().map(move |symbol| {
                (
                    format!("{}::{}", module.module_path(), symbol.name()),
                    symbol.id().to_owned(),
                )
            })
        })
        .collect();
    (
        check_modules(
            &inputs,
            &resolved,
            type_limits(),
            CheckMode::Build,
            config,
            anvl_type::PatternConfig::core0(),
        )
        .unwrap(),
        symbols,
    )
}

fn core0() -> ConstConfig {
    ConstConfig::core0(64).unwrap()
}

#[test]
fn evaluates_typed_scalars_generated_boundaries_and_short_circuiting() {
    let (checked, symbols) = check(
        &[(
            "main",
            "module main; const arithmetic: i8 = 1 + 2 * 3; const minimum: i8 = i8::MIN; const bits: u8 = ~0_u8; const shifted: u8 = 1_u8 << 7; const safe_and: bool = false && (1_i8 / 0_i8 == 0_i8); const safe_or: bool = true || (i8::MIN / -1_i8 == 0_i8); const float: f32 = 1.5_f32 * 2.0_f32; const character: char = '\\u{1f680}';",
        )],
        core0(),
    );
    assert!(
        checked.is_build_accepted(),
        "diagnostics: {:?}",
        checked.diagnostics()
    );
    assert_eq!(checked.constant_count(), 8);
    assert_eq!(
        checked
            .constant(&symbols["main::arithmetic"])
            .unwrap()
            .as_signed(),
        Some(7)
    );
    assert_eq!(
        checked
            .constant(&symbols["main::minimum"])
            .unwrap()
            .as_signed(),
        Some(i8::MIN.into())
    );
    assert_eq!(
        checked
            .constant(&symbols["main::bits"])
            .unwrap()
            .as_unsigned(),
        Some(u8::MAX.into())
    );
    assert_eq!(
        checked
            .constant(&symbols["main::shifted"])
            .unwrap()
            .as_unsigned(),
        Some(128)
    );
    assert_eq!(
        checked
            .constant(&symbols["main::safe_and"])
            .unwrap()
            .as_bool(),
        Some(false)
    );
    assert_eq!(
        checked
            .constant(&symbols["main::safe_or"])
            .unwrap()
            .as_bool(),
        Some(true)
    );
    assert_eq!(
        checked
            .constant(&symbols["main::float"])
            .unwrap()
            .as_f32_bits(),
        Some(3.0_f32.to_bits())
    );
    assert_eq!(
        checked
            .constant(&symbols["main::character"])
            .unwrap()
            .as_char(),
        Some('🚀')
    );
}

#[test]
fn grouped_aggregate_constants_keep_their_value_and_tuple_shape() {
    for target in [32, 64] {
        let (checked, symbols) = check(
            &[(
                "main",
                "module main; const array: [u8; 2] = ([1, 2]); const tuple: ([u8; 2],) = (([3, 4]),); const unit: unit = (); const scalar: u8 = (5_u8); const singleton: (u8,) = (6_u8,);",
            )],
            ConstConfig::core0(target).unwrap(),
        );
        assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
        for (name, kind) in [
            ("array", "array"),
            ("tuple", "tuple"),
            ("unit", "unit"),
            ("scalar", "unsigned"),
            ("singleton", "tuple"),
        ] {
            assert_eq!(
                checked
                    .constant(&symbols[&format!("main::{name}")])
                    .unwrap()
                    .kind(),
                kind
            );
        }
        assert_eq!(
            checked
                .constant(&symbols["main::scalar"])
                .unwrap()
                .as_unsigned(),
            Some(5)
        );
    }
}

#[test]
fn evaluates_copy_aggregates_and_all_variant_shapes() {
    let (checked, symbols) = check(
        &[(
            "main",
            "module main; struct Pair { left: u8, right: u8, } enum Choice { None, Some(u8), Named { value: u8, }, } const tuple: (u8, bool,) = (1, true,); const array: [u8; 2] = [2, 3]; const pair: Pair = Pair { right: 5, left: 4, }; const none: Choice = Choice::None; const some: Choice = Choice::Some(6); const named: Choice = Choice::Named { value: 7, };",
        )],
        core0(),
    );
    assert!(
        checked.is_build_accepted(),
        "diagnostics: {:?}",
        checked.diagnostics()
    );
    let nominal = |name: &str| CanonicalType::Nominal {
        symbol: symbols[&format!("main::{name}")].clone().into(),
        arguments: Box::new([]),
    };
    let u8_type = CanonicalType::Primitive(PrimitiveType::U8);
    let expected = [
        (
            "tuple",
            "tuple",
            CanonicalType::Tuple(
                vec![
                    u8_type.clone(),
                    CanonicalType::Primitive(PrimitiveType::Bool),
                ]
                .into(),
            ),
        ),
        (
            "array",
            "array",
            CanonicalType::Array {
                element: Box::new(u8_type),
                length: 2,
            },
        ),
        ("pair", "record", nominal("Pair")),
        ("none", "variant", nominal("Choice")),
        ("some", "variant", nominal("Choice")),
        ("named", "variant", nominal("Choice")),
    ];
    assert_eq!(checked.constant_count(), 6);
    // Exact aggregate payloads are checked by const_eval's private unit test.
    for (name, kind, ty) in expected {
        let constant = checked
            .constant(&symbols[&format!("main::{name}")])
            .unwrap();
        assert_eq!(constant.ty(), Some(&ty), "{name}");
        assert_eq!(constant.kind(), kind, "{name}");
        assert!(constant.is_aggregate());
    }
}

#[test]
fn rejects_forbidden_or_non_copy_constants_and_suppresses_dependents() {
    let (checked, _) = check(
        &[(
            "main",
            "module main; fn make() -> u8 !{} { 1 } const text_value: text = \"no\"; const call: u8 = make(); const conditional: u8 = if true { 1 } else { 2 }; const dependent: u8 = call + 1;",
        )],
        core0(),
    );
    assert!(!checked.is_build_accepted());
    assert_eq!(checked.diagnostic_codes(), vec!["K6101", "K6101", "K6101"]);
    assert_eq!(checked.constant_count(), 0);
}

#[test]
fn checked_failures_are_primary_and_do_not_cascade() {
    let (checked, symbols) = check(
        &[(
            "main",
            "module main; const overflow: u8 = 255_u8 + 1_u8; const divide: i16 = 1_i16 / 0_i16; const minimum: i8 = i8::MIN / -1_i8; const shift: u8 = 1_u8 << 8; const dependent: u8 = overflow + 1_u8; const independent: u8 = 4_u8 + 5_u8;",
        )],
        core0(),
    );
    assert_eq!(
        checked.diagnostic_codes(),
        vec!["K6103", "K6103", "K6103", "K6103"]
    );
    assert!(checked.constant(&symbols["main::dependent"]).is_none());
    assert_eq!(
        checked
            .constant(&symbols["main::independent"])
            .unwrap()
            .as_unsigned(),
        Some(9)
    );
}

#[test]
fn forward_imported_and_diamond_dependencies_are_order_independent() {
    let modules = [
        (
            "b",
            "module b; use a::base; pub const left: u16 = base + 1; pub const right: u16 = base + 2; const total: u16 = left + right;",
        ),
        (
            "a",
            "module a; pub const base: u16 = later + 1; const later: u16 = 4;",
        ),
    ];
    let (first, first_symbols) = check(&modules, core0());
    let (second, second_symbols) = check(&[modules[1], modules[0]], core0());
    assert!(first.is_build_accepted() && second.is_build_accepted());
    assert_eq!(
        first
            .constant(&first_symbols["b::total"])
            .unwrap()
            .as_unsigned(),
        Some(13)
    );
    assert_eq!(
        second
            .constant(&second_symbols["b::total"])
            .unwrap()
            .as_unsigned(),
        Some(13)
    );
    assert_eq!(first.const_metrics(), second.const_metrics());
}

#[test]
fn cycles_emit_one_stable_causal_diagnostic_per_component() {
    let modules = [
        (
            "a",
            "module a; use b::other; pub const self_cycle: u8 = self_cycle; pub const left: u8 = other; const poisoned: u8 = left + 1;",
        ),
        ("b", "module b; use a::left; pub const other: u8 = left;"),
    ];
    let (first, _) = check(&modules, core0());
    let (second, _) = check(&[modules[1], modules[0]], core0());
    assert_eq!(first.diagnostic_codes(), vec!["K6102", "K6102"]);
    assert_eq!(second.diagnostic_codes(), vec!["K6102", "K6102"]);
    let paths = |graph: &anvl_type::CheckedGraph| {
        graph
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.causal_path().unwrap().to_vec())
            .collect::<Vec<_>>()
    };
    assert_eq!(paths(&first), paths(&second));
    assert!(paths(&first).iter().all(|path| path.len() >= 2));
    assert_eq!(first.constant_count(), 0);
}

#[test]
fn target_width_and_each_deterministic_limit_are_explicit() {
    let source = "module main; const maximum: usize = usize::MAX;";
    let (wide, wide_symbols) = check(&[("main", source)], ConstConfig::core0(64).unwrap());
    let (narrow, narrow_symbols) = check(&[("main", source)], ConstConfig::core0(32).unwrap());
    assert_eq!(
        wide.constant(&wide_symbols["main::maximum"])
            .unwrap()
            .as_unsigned(),
        Some(u64::MAX.into())
    );
    assert_eq!(
        narrow
            .constant(&narrow_symbols["main::maximum"])
            .unwrap()
            .as_unsigned(),
        Some(u32::MAX.into())
    );
    assert!(ConstConfig::core0(16).is_err());

    let (too_wide, _) = check(
        &[(
            "main",
            "module main; const value: usize = 4294967296_usize;",
        )],
        ConstConfig::core0(32).unwrap(),
    );
    assert_eq!(too_wide.diagnostic_codes(), vec!["T3002"]);

    let cases = [
        (
            ConstConfig::new(64, 1, 64, 64, 64, 64).unwrap(),
            "module main; const value: u8 = 1 + 2;",
            ConstLimit::OperationSteps,
        ),
        (
            ConstConfig::new(64, 64, 0, 64, 64, 64).unwrap(),
            "module main; const source: u8 = 1; const value: u8 = source;",
            ConstLimit::DependencyEdges,
        ),
        (
            ConstConfig::new(64, 64, 64, 2, 64, 64).unwrap(),
            "module main; const value: u8 = (((1)));",
            ConstLimit::ExpressionDepth,
        ),
        (
            ConstConfig::new(64, 64, 64, 64, 1, 64).unwrap(),
            "module main; const value: (u8, u8,) = (1, 2,);",
            ConstLimit::MaterializedValueNodes,
        ),
    ];
    for (config, source, expected) in cases {
        let (checked, _) = check(&[("main", source)], config);
        assert_eq!(checked.diagnostic_codes(), vec!["K6104"]);
        let fact = checked.diagnostics()[0].constant_limit().unwrap();
        assert_eq!(fact.resource(), expected);
        assert_eq!(fact.attempted(), fact.limit() + 1);
    }
}

#[test]
fn every_generated_integer_boundary_matches_independent_bounds() {
    for pointer_width in [32, 64] {
        // Rust fixed-width bounds are independent of the ANVL generated table.
        // Never use the host's usize bounds to predict another target's usize.
        let signed = [
            ("i8", i128::from(i8::MIN), i128::from(i8::MAX)),
            ("i16", i128::from(i16::MIN), i128::from(i16::MAX)),
            ("i32", i128::from(i32::MIN), i128::from(i32::MAX)),
            ("i64", i128::from(i64::MIN), i128::from(i64::MAX)),
            ("i128", i128::MIN, i128::MAX),
        ];
        let unsigned = [
            ("u8", u128::from(u8::MIN), u128::from(u8::MAX)),
            ("u16", u128::from(u16::MIN), u128::from(u16::MAX)),
            ("u32", u128::from(u32::MIN), u128::from(u32::MAX)),
            ("u64", u128::from(u64::MIN), u128::from(u64::MAX)),
            ("u128", u128::MIN, u128::MAX),
            (
                "usize",
                0,
                if pointer_width == 32 {
                    u128::from(u32::MAX)
                } else {
                    u128::from(u64::MAX)
                },
            ),
        ];
        let types = signed
            .iter()
            .map(|(ty, _, _)| *ty)
            .chain(unsigned.iter().map(|(ty, _, _)| *ty));
        let paths = types
            .clone()
            .flat_map(|ty| [format!("{ty}::MIN"), format!("{ty}::MAX")])
            .collect::<BTreeSet<_>>();
        assert_eq!(PRELUDE_INTEGER_CONSTANTS.len(), 22);
        assert_eq!(
            PRELUDE_INTEGER_CONSTANTS
                .iter()
                .map(|binding| binding.path.to_owned())
                .collect::<BTreeSet<_>>(),
            paths
        );
        let declarations = types
            .map(|ty| {
                format!("const {ty}_min: {ty} = {ty}::MIN; const {ty}_max: {ty} = {ty}::MAX;")
            })
            .collect::<Vec<_>>()
            .join(" ");
        let source = format!("module main; {declarations}");
        let (checked, symbols) = check(
            &[("main", &source)],
            ConstConfig::core0(pointer_width).unwrap(),
        );
        assert!(
            checked.is_build_accepted(),
            "target {pointer_width}: {:?}",
            checked.diagnostics()
        );
        assert_eq!(checked.constant_count(), 22);
        for (ty, minimum, maximum) in signed {
            for (suffix, expected) in [("min", minimum), ("max", maximum)] {
                let constant = checked
                    .constant(&symbols[&format!("main::{ty}_{suffix}")])
                    .unwrap();
                assert_eq!(
                    constant.as_signed(),
                    Some(expected),
                    "{ty}::{suffix}, target {pointer_width}"
                );
            }
        }
        for (ty, minimum, maximum) in unsigned {
            for (suffix, expected) in [("min", minimum), ("max", maximum)] {
                let constant = checked
                    .constant(&symbols[&format!("main::{ty}_{suffix}")])
                    .unwrap();
                assert_eq!(
                    constant.as_unsigned(),
                    Some(expected),
                    "{ty}::{suffix}, target {pointer_width}"
                );
            }
        }
    }
}

#[test]
fn remaining_operator_families_and_ieee_edges_evaluate() {
    let (checked, symbols) = check(
        &[(
            "main",
            "module main; const sub: i16 = 7_i16 - 3_i16; const div: i16 = -7_i16 / 3_i16; const rem: i16 = -7_i16 % 3_i16; const and: u8 = 0b1100_u8 & 0b1010_u8; const or: u8 = 0b1100_u8 | 0b0011_u8; const xor: u8 = 0b1100_u8 ^ 0b1010_u8; const right_unsigned: u8 = 128_u8 >> 7; const right_signed: i8 = -2_i8 >> 1; const neg: i16 = -7_i16; const not: bool = !false; const less: bool = 1_i16 < 2_i16; const greater_equal: bool = 2_i16 >= 2_i16; const unequal: bool = 1_i16 != 2_i16; const infinity: f32 = 1.0_f32 / 0.0_f32; const nan: f32 = 0.0_f32 / 0.0_f32; const nan_equal: bool = nan == nan; const signed_zero_equal: bool = 0.0_f32 == -0.0_f32;",
        )],
        core0(),
    );
    assert!(
        checked.is_build_accepted(),
        "diagnostics: {:?}",
        checked.diagnostics()
    );
    let signed = |name: &str| {
        checked
            .constant(&symbols[&format!("main::{name}")])
            .unwrap()
            .as_signed()
            .unwrap()
    };
    let unsigned = |name: &str| {
        checked
            .constant(&symbols[&format!("main::{name}")])
            .unwrap()
            .as_unsigned()
            .unwrap()
    };
    let boolean = |name: &str| {
        checked
            .constant(&symbols[&format!("main::{name}")])
            .unwrap()
            .as_bool()
            .unwrap()
    };
    assert_eq!((signed("sub"), signed("div"), signed("rem")), (4, -2, -1));
    assert_eq!(
        (unsigned("and"), unsigned("or"), unsigned("xor")),
        (8, 15, 6)
    );
    assert_eq!(
        (unsigned("right_unsigned"), signed("right_signed")),
        (1, -1)
    );
    assert_eq!(signed("neg"), -7);
    assert!(boolean("not") && boolean("less") && boolean("greater_equal"));
    assert!(boolean("unequal") && !boolean("nan_equal") && boolean("signed_zero_equal"));
    let infinity = checked
        .constant(&symbols["main::infinity"])
        .unwrap()
        .as_f32_bits()
        .map(f32::from_bits)
        .unwrap();
    let nan = checked
        .constant(&symbols["main::nan"])
        .unwrap()
        .as_f32_bits()
        .unwrap();
    assert!(infinity.is_infinite() && infinity.is_sign_positive());
    assert_eq!(nan, 0x7fc0_0000);
}

/// The first mistake in a record is the first one that is written, not the first one that is
/// declared.
#[test]
fn record_fields_are_checked_and_computed_as_they_are_written() {
    let source = |record: &str| {
        let types = "struct P { x: u8, y: u8, } enum E { Named { x: u8, y: u8, }, }";
        format!("module main; {types} const a: {record};")
    };
    let first = |source: &str| {
        let (checked, _) = check(&[("main", source)], core0());
        let found = checked.diagnostics().first().expect(source);
        let place: Vec<_> = found.expression().rsplit(':').collect();
        let (end, start) = (place[0].parse().unwrap(), place[1].parse().unwrap());
        let text: &str = &source[start..end];
        format!("{} {}", found.code(), text.trim())
    };
    for record in ["P = P", "E = E::Named"] {
        let failing = source(&format!("{record} {{ y: 200 + 100, x: 1 / 0 }}"));
        assert_eq!(first(&failing), "K6103 200 + 100");
        let wrong = source(&format!("{record} {{ y: true, x: 300 }}"));
        assert_eq!(first(&wrong), "T3001 true");
        let (right, _) = check(
            &[("main", &source(&format!("{record} {{ y: 2, x: 1 }}")))],
            core0(),
        );
        assert!(right.is_build_accepted(), "{:?}", right.diagnostics());
    }
}

#[test]
fn forbidden_subtrees_still_participate_in_syntactic_cycle_discovery() {
    let (checked, _) = check(
        &[(
            "main",
            "module main; const bad: u8 = if true { bad } else { 0 };",
        )],
        core0(),
    );
    // The one about the whole constant is at its name.
    assert_eq!(checked.diagnostic_codes(), vec!["K6102", "K6101"]);
}

#[test]
fn causal_output_limit_is_reported_without_hiding_the_cycle() {
    let (checked, _) = check(
        &[("main", "module main; const cycle: u8 = cycle;")],
        ConstConfig::new(64, 64, 64, 64, 64, 1).unwrap(),
    );
    assert_eq!(checked.diagnostic_codes(), vec!["K6102", "K6104"]);
    let cycle = checked
        .diagnostics()
        .iter()
        .find(|diagnostic| diagnostic.code() == "K6102")
        .unwrap();
    assert!(cycle.causal_path_truncated());
    assert_eq!(cycle.causal_path().unwrap().len(), 1);
    let limit = checked
        .diagnostics()
        .iter()
        .find_map(|diagnostic| diagnostic.constant_limit())
        .unwrap();
    assert_eq!(limit.resource(), ConstLimit::CausalPathEntries);
}
