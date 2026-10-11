use std::collections::BTreeSet;

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_spec::{
    EvaluationMode, FAILURE_MODES, FailureMode, OPERATORS, OperandConstraint, OperatorBinding,
    ResultConstraint, TYPE_FAMILIES, TypeFamily,
};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, EqualityDefinition, FunctionParameter, ParameterMode, PrimitiveType,
    TypeChecker, TypeLimits, TypeTemplate, check_modules,
};

fn limits() -> TypeLimits {
    TypeLimits::new(128, 1_000_000, 64, 256, 128, 2_000, 1 << 20).unwrap()
}

fn primitive(name: &str) -> CanonicalType {
    CanonicalType::Primitive(PrimitiveType::parse(name).unwrap())
}

fn all_primitives() -> Vec<CanonicalType> {
    [
        "unit", "bool", "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128",
        "usize", "f32", "f64", "char", "text", "never",
    ]
    .into_iter()
    .map(primitive)
    .collect()
}

fn family_members(family: TypeFamily) -> Vec<CanonicalType> {
    fn visit(family: TypeFamily, names: &mut BTreeSet<&'static str>) {
        let binding = TYPE_FAMILIES
            .iter()
            .find(|binding| binding.family == family)
            .unwrap();
        names.extend(binding.primitive_members.iter().copied());
        for nested in binding.union_of {
            visit(*nested, names);
        }
    }
    let mut names = BTreeSet::new();
    visit(family, &mut names);
    names.into_iter().map(primitive).collect()
}

fn accepted_operands(binding: &OperatorBinding) -> Vec<Vec<CanonicalType>> {
    fn build(
        constraints: &[OperandConstraint],
        operands: &mut Vec<CanonicalType>,
        output: &mut Vec<Vec<CanonicalType>>,
    ) {
        let Some((constraint, remaining)) = constraints.split_first() else {
            output.push(operands.clone());
            return;
        };
        let candidates = match constraint {
            OperandConstraint::Exact(name) => vec![primitive(name)],
            OperandConstraint::Family(family) => family_members(*family),
            OperandConstraint::SameTypeAs(index) => vec![operands[*index as usize].clone()],
        };
        for candidate in candidates {
            operands.push(candidate);
            build(remaining, operands, output);
            operands.pop();
        }
    }
    let mut output = Vec::new();
    build(binding.operands, &mut Vec::new(), &mut output);
    output
}

fn expected_result(binding: &OperatorBinding, operands: &[CanonicalType]) -> CanonicalType {
    match binding.result {
        ResultConstraint::Exact(name) => primitive(name),
        ResultConstraint::SameTypeAs(index) => operands[index as usize].clone(),
    }
}

fn expected_failures(binding: &OperatorBinding, operands: &[CanonicalType]) -> Vec<FailureMode> {
    binding
        .failures
        .iter()
        .copied()
        .filter(|mode| {
            let definition = FAILURE_MODES
                .iter()
                .find(|definition| definition.mode == *mode)
                .unwrap();
            definition.family.is_none_or(|family| {
                matches!(operands[definition.operand.unwrap_or(0) as usize], CanonicalType::Primitive(primitive) if family_members(family).contains(&CanonicalType::Primitive(primitive)))
            }) && definition.left_family.is_none_or(|family| {
                matches!(operands[0], CanonicalType::Primitive(primitive) if family_members(family).contains(&CanonicalType::Primitive(primitive)))
            })
        })
        .collect()
}

#[test]
fn every_generated_primitive_row_has_exact_result_and_metadata() {
    // Table-consumption coverage, not an independent check of the table's meaning.
    // The direct contract cases below supply separate semantic expectations.
    let mut checked = 0;
    for binding in OPERATORS {
        for symbol in binding.symbols {
            for operands in accepted_operands(binding) {
                let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
                let typed = checker
                    .check_operator(symbol, &operands, &[], "e:generated")
                    .unwrap();
                assert_eq!(typed.result(), &expected_result(binding, &operands));
                assert_eq!(typed.evaluation(), binding.evaluation);
                assert_eq!(typed.failures(), expected_failures(binding, &operands));
                assert_eq!(typed.const_eligible(), binding.const_eligible);
                assert!(checker.diagnostics().is_empty());
                checked += 1;
            }
        }
    }
    // Decision 0048 adds 10 count types for each of 11 LHS types and two shifts.
    assert_eq!(checked, 449);
}

#[test]
fn generated_primitive_rejections_have_stable_diagnostic_precedence() {
    for binding in OPERATORS {
        for symbol in binding.symbols {
            let accepted = accepted_operands(binding);
            for left in all_primitives() {
                let right_types = if binding.operands.len() == 1 {
                    vec![None]
                } else {
                    all_primitives().into_iter().map(Some).collect()
                };
                for right in right_types {
                    let operands =
                        right.map_or_else(|| vec![left.clone()], |right| vec![left.clone(), right]);
                    if accepted.contains(&operands) {
                        continue;
                    }
                    let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
                    assert!(
                        checker
                            .check_operator(symbol, &operands, &[], "e:rejected")
                            .is_none()
                    );
                    let both_numeric = operands.len() == 2
                        && operands.iter().all(|ty| {
                            matches!(ty, CanonicalType::Primitive(primitive) if family_members(TypeFamily::Numeric).contains(&CanonicalType::Primitive(*primitive)))
                        });
                    let family_accepts_both_individually = operands.len() == 2
                        && matches!(binding.operands[1], OperandConstraint::SameTypeAs(_))
                        && accepted.iter().any(|row| row[0] == operands[0])
                        && accepted.iter().any(|row| row[0] == operands[1]);
                    let exact_numeric_mismatch = operands.len() == 2
                        && matches!(binding.operands[1], OperandConstraint::Exact(name) if PrimitiveType::parse(name).is_some_and(|primitive| family_members(TypeFamily::Numeric).contains(&CanonicalType::Primitive(primitive))))
                        && accepted.iter().any(|row| row[0] == operands[0])
                        && both_numeric;
                    let expected = if both_numeric
                        && (family_accepts_both_individually || exact_numeric_mismatch)
                    {
                        "T3003"
                    } else {
                        "T3040"
                    };
                    assert_eq!(
                        checker.diagnostic_codes(),
                        vec![expected],
                        "{symbol} {operands:?}"
                    );
                }
            }
        }
    }

    for (symbol, operands) in [
        ("**", vec![primitive("i8"), primitive("i8")]),
        ("!", vec![primitive("bool"), primitive("bool")]),
    ] {
        let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
        assert!(
            checker
                .check_operator(symbol, &operands, &[], "e:arity")
                .is_none()
        );
        assert_eq!(checker.diagnostic_codes(), vec!["T3040"]);
    }
}

#[test]
fn structural_equality_is_recursive_and_nominally_governed() {
    const PAIR: &str = "s:sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const WRAP: &str = "s:sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const BOX: &str = "s:sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    let definitions = [
        EqualityDefinition::structural(PAIR, 1, [TypeTemplate::Parameter(0)]).unwrap(),
        EqualityDefinition::structural(
            WRAP,
            1,
            [TypeTemplate::Nominal {
                symbol: PAIR.into(),
                arguments: vec![TypeTemplate::Parameter(0)].into_boxed_slice(),
            }],
        )
        .unwrap(),
        EqualityDefinition::excluded(BOX),
    ];
    let comparable = CanonicalType::Tuple(
        vec![
            CanonicalType::Array {
                element: Box::new(primitive("text")),
                length: 2,
            },
            CanonicalType::Nominal {
                symbol: WRAP.into(),
                arguments: vec![primitive("u8")].into_boxed_slice(),
            },
        ]
        .into_boxed_slice(),
    );
    let function = CanonicalType::Function {
        parameters: vec![FunctionParameter {
            mode: ParameterMode::Take,
            ty: primitive("u8"),
        }]
        .into_boxed_slice(),
        result: Box::new(primitive("unit")),
        effects: Box::new([]),
    };
    let rejected = [
        function,
        CanonicalType::Nominal {
            symbol: BOX.into(),
            arguments: vec![primitive("u8")].into_boxed_slice(),
        },
    ];

    let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
    assert_eq!(
        checker
            .check_operator(
                "==",
                &[comparable.clone(), comparable],
                &definitions,
                "e:eq"
            )
            .unwrap()
            .result(),
        &primitive("bool")
    );
    for (index, ty) in rejected.into_iter().enumerate() {
        assert!(
            checker
                .check_operator(
                    "==",
                    &[ty.clone(), ty],
                    &definitions,
                    &format!("e:no-{index}")
                )
                .is_none()
        );
    }
    assert_eq!(checker.diagnostic_codes(), vec!["T3040", "T3040"]);
}

#[test]
fn direct_operator_metadata_matches_each_semantic_class() {
    // Contract examples reviewed against spec/operators.json. Do not derive
    // these expectations from OPERATORS or expected_failures: the checker uses
    // those same generated tables, so a shared table defect would pass both sides.
    use EvaluationMode::{
        LeftToRight, LeftToRightShortCircuit, LeftToRightStructuralEarlyExit, Strict,
    };
    use FailureMode::{
        IntegerDivisorZero, IntegerResultOutOfRange, ShiftCountOutOfRange, SignedMinDivNegOne,
        SignedMinNegation, SignedMinRemNegOne,
    };
    type MetadataCase<'a> = (
        &'a str,
        &'a [&'a str],
        &'a str,
        EvaluationMode,
        &'a [FailureMode],
    );
    let cases: &[MetadataCase<'_>] = &[
        (
            "&&",
            &["bool", "bool"],
            "bool",
            LeftToRightShortCircuit,
            &[],
        ),
        ("!", &["bool"], "bool", Strict, &[]),
        (
            "==",
            &["char", "char"],
            "bool",
            LeftToRightStructuralEarlyExit,
            &[],
        ),
        ("<", &["u8", "u8"], "bool", LeftToRight, &[]),
        (
            "+",
            &["i8", "i8"],
            "i8",
            LeftToRight,
            &[IntegerResultOutOfRange],
        ),
        ("+", &["f32", "f32"], "f32", LeftToRight, &[]),
        (
            "/",
            &["i8", "i8"],
            "i8",
            LeftToRight,
            &[IntegerDivisorZero, SignedMinDivNegOne],
        ),
        ("/", &["u8", "u8"], "u8", LeftToRight, &[IntegerDivisorZero]),
        (
            "%",
            &["i8", "i8"],
            "i8",
            LeftToRight,
            &[IntegerDivisorZero, SignedMinRemNegOne],
        ),
        ("%", &["u8", "u8"], "u8", LeftToRight, &[IntegerDivisorZero]),
        ("&", &["u8", "u8"], "u8", LeftToRight, &[]),
        ("~", &["u8"], "u8", Strict, &[]),
        (
            "<<",
            &["i16", "usize"],
            "i16",
            LeftToRight,
            &[ShiftCountOutOfRange],
        ),
        ("-", &["i8"], "i8", Strict, &[SignedMinNegation]),
        ("-", &["f32"], "f32", Strict, &[]),
    ];
    for &(symbol, names, result, evaluation, failures) in cases {
        let operands = names.iter().map(|name| primitive(name)).collect::<Vec<_>>();
        let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
        let typed = checker
            .check_operator(symbol, &operands, &[], "e:metadata")
            .unwrap();
        assert_eq!(typed.result(), &primitive(result), "{symbol} {names:?}");
        assert_eq!(typed.evaluation(), evaluation, "{symbol} {names:?}");
        assert_eq!(typed.failures(), failures, "{symbol} {names:?}");
        assert!(typed.const_eligible());
        assert!(checker.diagnostics().is_empty());
    }
}

fn check_source(source_text: &str, limits: TypeLimits) -> anvl_type::CheckedGraph {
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
        "parse diagnostics: {:?}",
        parsed.diagnostics()
    );
    let inputs = [ModuleInput::new("pkg:test", "test", &parsed)];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(16, 256, 256, 1_000_000, 128, 1 << 20),
    )
    .unwrap();
    check_modules(
        &inputs,
        &resolved,
        limits,
        CheckMode::Build,
        anvl_type::ConstConfig::core0(64).unwrap(),
        anvl_type::PatternConfig::core0(),
    )
    .unwrap()
}

#[test]
fn source_operators_fold_with_context_suffixes_and_precedence() {
    let checked = check_source(
        "module test; fn add() -> u8 !{} { 1 + 2 } fn float() -> f32 !{} { 1.0 + 2.0 } fn mixed() -> f64 !{} { 1.0 + 2 } fn shift(take value: i16) -> i16 !{panic} { value << 1 } fn chain() -> i32 !{} { 1 + 2 * 3 - 4 } fn logic(take a: bool, take b: bool) -> bool !{} { !a || b && true }",
        limits(),
    );
    assert!(
        checked.is_build_accepted(),
        "diagnostics: {:?}",
        checked.diagnostics()
    );

    let suffixed = check_source(
        "module test; fn exact() -> u8 !{} { 1_u8 + 2_u8 } fn mismatch() -> u16 !{} { 1_u8 + 2_u8 }",
        limits(),
    );
    assert_eq!(suffixed.diagnostic_codes(), vec!["T3003"]);

    let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
    assert_eq!(
        checker.check_integer_literal("16777216", Some(&primitive("f32")), "e:exact"),
        Some(primitive("f32"))
    );
    assert!(
        checker
            .check_integer_literal("16777217", Some(&primitive("f32")), "e:rounded")
            .is_none()
    );
    assert_eq!(checker.diagnostic_codes(), vec!["T3002"]);
}

#[test]
fn source_operator_failures_are_primary_and_cascade_suppressed() {
    let conversion = check_source(
        "module test; fn bad(take left: u8, take right: u16) -> u8 !{} { left + right }",
        limits(),
    );
    assert_eq!(conversion.diagnostic_codes(), vec!["T3003"]);

    let unsupported = check_source(
        "module test; fn bad(take left: bool, take right: bool) -> bool !{} { left + right }",
        limits(),
    );
    assert_eq!(unsupported.diagnostic_codes(), vec!["T3040"]);

    let primary = check_source("module test; fn bad() -> u8 !{} { 256 + 1 }", limits());
    assert_eq!(primary.diagnostic_codes(), vec!["T3002"]);
}

#[test]
fn source_nominal_equality_uses_all_stored_fields() {
    let accepted = check_source(
        "module test; struct Pair<T> { first: T, second: T, } enum Choice<T> { Some(T), None, } fn pair(take left: Pair<u8>, take right: Pair<u8>) -> bool !{} { left == right } fn choice(take left: Choice<(u8, char,)>, take right: Choice<(u8, char,)>) -> bool !{} { left != right }",
        limits(),
    );
    assert!(
        accepted.is_build_accepted(),
        "diagnostics: {:?}",
        accepted.diagnostics()
    );

    let rejected = check_source(
        "module test; struct Callbacks { callback: fn(take u8) -> unit !{}, } fn bad(take left: Callbacks, take right: Callbacks) -> bool !{} { left == right }",
        limits(),
    );
    assert_eq!(rejected.diagnostic_codes(), vec!["T3040"]);
}

#[test]
fn operator_results_are_permutation_and_parentheses_stable() {
    let cases = [
        ("+", vec![primitive("u8"), primitive("u8")]),
        ("==", vec![primitive("char"), primitive("char")]),
        ("<<", vec![primitive("i16"), primitive("usize")]),
        ("!", vec![primitive("bool")]),
    ];
    let evaluate = |indices: &[usize]| {
        let mut output = Vec::new();
        for index in indices {
            let (symbol, operands) = &cases[*index];
            let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
            let typed = checker
                .check_operator(symbol, operands, &[], "e:permutation")
                .unwrap();
            output.push((
                *symbol,
                operands.clone(),
                typed.result().clone(),
                typed.evaluation(),
                typed.failures().to_vec(),
            ));
        }
        output.sort_by(|left, right| left.0.cmp(right.0));
        output
    };
    assert_eq!(evaluate(&[0, 1, 2, 3]), evaluate(&[3, 1, 0, 2]));

    let plain = check_source(
        "module test; fn calculate() -> i32 !{} { 1 + 2 * 3 }",
        limits(),
    );
    let parenthesized = check_source(
        "module test; fn calculate() -> i32 !{} { 1 + (2 * 3) }",
        limits(),
    );
    assert!(
        plain.is_build_accepted() && parenthesized.is_build_accepted(),
        "plain={:?}; parenthesized={:?}",
        plain.diagnostics(),
        parenthesized.diagnostics()
    );
    let metadata = |checked: &anvl_type::CheckedGraph| {
        checked
            .operators()
            .iter()
            .map(|operator| {
                (
                    operator.symbol().to_owned(),
                    operator.arity(),
                    operator.result().clone(),
                    operator.evaluation(),
                    operator.failures().to_vec(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(metadata(&plain), metadata(&parenthesized));
}

#[test]
fn deep_equality_and_long_chains_fail_closed_under_type_limits() {
    let nested = CanonicalType::Tuple(
        vec![CanonicalType::Tuple(
            vec![CanonicalType::Tuple(
                vec![primitive("u8")].into_boxed_slice(),
            )]
            .into_boxed_slice(),
        )]
        .into_boxed_slice(),
    );
    let shallow = TypeLimits::new(2, 1_000, 8, 8, 8, 8, 1_024).unwrap();
    let mut checker = TypeChecker::new(shallow, CheckMode::Build).unwrap();
    assert!(
        checker
            .check_operator("==", &[nested.clone(), nested], &[], "e:deep")
            .is_none()
    );
    assert_eq!(checker.diagnostic_codes(), vec!["T3007"]);

    let bounded = TypeLimits::new(64, 12, 8, 8, 8, 8, 1_024).unwrap();
    let checked = check_source(
        "module test; fn chain() -> i32 !{} { 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9 + 10 }",
        bounded,
    );
    assert_eq!(checked.diagnostic_codes(), vec!["T3007"]);
    assert!(
        checked
            .declarations()
            .iter()
            .all(|declaration| declaration.ty().is_none())
    );
}
