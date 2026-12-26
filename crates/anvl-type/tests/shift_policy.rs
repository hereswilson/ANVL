//! Decision 0048: literal oracles independent of the generated operator table.
use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, ConstConfig, PrimitiveType, TypeChecker, TypeLimits, check_modules,
};

fn limits() -> TypeLimits {
    TypeLimits::new(128, 2_000_000, 1024, 1024, 1024, 1024, 1 << 20).unwrap()
}

fn primitive(name: &str) -> CanonicalType {
    CanonicalType::Primitive(PrimitiveType::parse(name).unwrap())
}

fn check(source: &str, width: u16) -> (anvl_type::CheckedGraph, String) {
    let source = SourceText::new(source.as_bytes().to_vec());
    let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(
            1 << 20,
            1 << 20,
            512,
            TreeLimits::new(1 << 20, 1 << 20, 512),
        ),
    )
    .unwrap();
    assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
    let inputs = [ModuleInput::new("pkg:shift", "main", &parsed)];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(64, 4096, 4096, 2_000_000, 1024, 1 << 20),
    )
    .unwrap();
    let value = resolved.modules()[0]
        .symbols()
        .iter()
        .find(|s| s.name() == "value")
        .map(|s| s.id().to_owned())
        .unwrap_or_default();
    (
        check_modules(
            &inputs,
            &resolved,
            limits(),
            CheckMode::Build,
            ConstConfig::core0(width).unwrap(),
            anvl_type::PatternConfig::core0(),
        )
        .unwrap(),
        value,
    )
}

#[test]
fn all_integer_count_types_preserve_left_result_and_reject_nonintegers() {
    let integers = [
        "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "usize",
    ];
    for symbol in ["<<", ">>"] {
        for left in integers {
            for right in integers {
                let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
                let typed = checker.check_operator(
                    symbol,
                    &[primitive(left), primitive(right)],
                    &[],
                    "shift",
                );
                assert_eq!(
                    typed.map(|t| t.result().clone()),
                    Some(primitive(left)),
                    "{left} {symbol} {right}"
                );
            }
            for right in ["bool", "f32", "text"] {
                let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
                assert!(
                    checker
                        .check_operator(symbol, &[primitive(left), primitive(right)], &[], "shift")
                        .is_none()
                );
            }
        }
    }
    let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
    assert!(
        checker
            .check_operator("+", &[primitive("u8"), primitive("u64")], &[], "add")
            .is_none()
    );
}

#[test]
fn typed_source_counts_and_unsuffixed_count_context() {
    for width in [32, 64] {
        for count in ["1_i8", "(1_u64)", "(1_i16 + 1)", "(1 + 1)", "1", "count"] {
            let source = format!(
                "module main; fn main(take value: u8, take count: i32) -> u8 !{{panic}} {{ value << {count} }}"
            );
            let (checked, _) = check(&source, width);
            assert!(
                checked.is_build_accepted(),
                "{source}: {:?}",
                checked.diagnostics()
            );
        }
        // A bare count literal defaults to usize, not i32: representable on W64 only.
        let (checked, _) = check(
            "module main; fn main(take value: u8) -> u8 !{panic} { value << (4294967296) }",
            width,
        );
        if width == 32 {
            assert_eq!(checked.diagnostic_codes(), ["T3002"]);
        } else {
            assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
        }
    }
}

#[test]
fn unsuffixed_control_flow_counts_retain_usize_context() {
    for expression in [
        "(if true { 4294967296 } else { 1 })",
        "(if true { 1_i8 } else { 2_i8 })",
    ] {
        let source = format!(
            "module main; fn main(take value: u8) -> u8 !{{panic}} {{ value << {expression} }}"
        );
        let (checked, _) = check(&source, 64);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
}

#[test]
fn previous_usize_context_and_typed_call_results_are_preserved() {
    for count_type in ["usize", "i8", "u64"] {
        let source = format!(
            "module main; fn count() -> {count_type} !{{}} {{ 1 }} fn main(take value: u8, take amount: {count_type}, take flag: bool) -> u8 !{{panic}} {{ value << (if flag {{ amount }} else {{ 1_{count_type} }}) }}"
        );
        assert!(check(&source, 64).0.is_build_accepted(), "{source}");
        let source = format!(
            "module main; fn count() -> {count_type} !{{}} {{ 1 }} fn main(take value: u8) -> u8 !{{panic}} {{ value << count() }}"
        );
        assert!(check(&source, 64).0.is_build_accepted(), "{source}");
    }
    for count in [
        "(if flag { amount } else { 1 })",
        "(if flag { amounts[0_usize] } else { 1 })",
        "identity(4294967296)",
        "identity(1_i8)",
    ] {
        let source = format!(
            "module main; fn identity<T>(take value: T) -> T !{{}} {{ take value }} fn main(take value: u8, take amount: usize, take amounts: [usize; 1], take flag: bool) -> u8 !{{panic}} {{ value << {count} }}"
        );
        let (checked, _) = check(&source, 64);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
}

#[test]
fn a_generic_result_can_count_with_the_type_inside_an_argument() {
    for count in ["unbox(held)", "first((3_i8, true))", "chosen([2_u64; 3])"] {
        let source = format!(
            "module main; fn first<T>(take pair: (T, bool)) -> T !{{}} {{ match take pair {{ (a, _) => take a, }} }} fn chosen<T>(take items: [T; 3]) -> T !{{panic}} {{ panic(\"none\") }} fn main(held: Box<u32>) -> u8 !{{panic}} {{ 8_u8 >> {count} }}"
        );
        let (checked, _) = check(&source, 64);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
    // Nothing says what this is, so it stays a `usize`.
    let source = "module main; fn any<T>() -> T !{panic} { panic(\"none\") } fn main() -> u8 !{panic} { 8_u8 >> any() }";
    assert!(check(source, 64).0.is_build_accepted());
}

#[test]
fn constants_use_fixed_width_bits_and_checked_original_counts() {
    for width in [32, 64] {
        for (ty, expression, expected) in [
            ("u8", "128_u8 << 1_i8", "0"),
            ("u8", "255_u8 << 1_u64", "254"),
            ("i8", "64_i8 << 1_u8", "-128"),
            ("i8", "-2_i8 >> 1_u64", "-1"),
            ("u8", "128_u8 >> 7_i128", "1"),
            (
                "u128",
                "u128::MAX << 1_i16",
                "340282366920938463463374607431768211454",
            ),
            ("i128", "i128::MAX << 1_u8", "-2"),
        ] {
            let source = format!("module main; const value: {ty} = {expression};");
            let (checked, id) = check(&source, width);
            assert!(
                checked.is_build_accepted(),
                "{source}: {:?}",
                checked.diagnostics()
            );
            let value = checked.constant(&id).unwrap();
            if ty.starts_with('i') {
                assert_eq!(value.as_signed(), expected.parse().ok());
            } else {
                assert_eq!(value.as_unsigned(), expected.parse().ok());
            }
        }
        for expression in [
            "1_u8 << -1_i8",
            "1_u8 >> 8_u64",
            "1_u8 << 4294967296_u64",
            "1_u8 << u128::MAX",
            "255_u8 + 1_u8",
            "(128_u8 << 1) - 1_u8",
        ] {
            let (checked, _) = check(
                &format!("module main; const value: u8 = {expression};"),
                width,
            );
            assert_eq!(
                checked.diagnostic_codes(),
                ["K6103"],
                "{expression}: {:?}",
                checked.diagnostics()
            );
        }
    }
}

#[test]
fn effect_proofs_do_not_treat_shift_as_unbounded_multiplication() {
    for width in [32, 64] {
        let (safe, _) = check("module main; fn main() -> u8 !{} { 128_u8 << 1 }", width);
        assert!(safe.is_build_accepted(), "{:?}", safe.diagnostics());
        let (unsafe_arithmetic, _) = check(
            "module main; fn main() -> u8 !{} { (128_u8 << 1) - 1_u8 }",
            width,
        );
        assert!(
            !unsafe_arithmetic.is_build_accepted(),
            "wrapped zero minus one must require panic"
        );
        let (nested_safe, _) = check(
            "module main; fn main() -> u8 !{} { (128_u8 << 1) + 1_u8 }",
            width,
        );
        assert!(
            nested_safe.is_build_accepted(),
            "{:?}",
            nested_safe.diagnostics()
        );
        let (signed_overflow, _) = check(
            "module main; fn main() -> i8 !{} { (64_i8 << 1_u8) / -1_i8 }",
            width,
        );
        assert!(
            !signed_overflow.is_build_accepted(),
            "shifted MIN/-1 must require panic"
        );
    }
}

#[test]
fn unsigned_not_facts_do_not_hide_overflow_in_shift_counts() {
    for width in [32, 64] {
        let (checked, _) = check(
            "module main; fn main() -> u8 !{} { 1_u8 << ((~0_u8) + 1_u8) }",
            width,
        );
        assert_eq!(
            checked.diagnostic_codes(),
            ["E5001"],
            "{:?}",
            checked.diagnostics()
        );
        let (safe, _) = check(
            "module main; fn main() -> u8 !{} { 1_u8 << (~254_u8) }",
            width,
        );
        assert!(safe.is_build_accepted(), "{:?}", safe.diagnostics());
    }
}

#[test]
fn signed_minimum_remainder_facts_preserve_the_existing_overflow_rule() {
    for width in [32, 64] {
        for (ty, expression) in [
            ("i8", "(64_i8 << 1_u8) % -1_i8"),
            ("i8", "(-127_i8 - 1_i8) % -1_i8"),
            ("i128", "(1_i128 << 127_u8) % -1_i128"),
        ] {
            let (checked, _) = check(
                &format!("module main; fn main() -> {ty} !{{}} {{ {expression} }}"),
                width,
            );
            assert_eq!(
                checked.diagnostic_codes(),
                ["E5001"],
                "{expression}: {:?}",
                checked.diagnostics()
            );
        }
    }
}
