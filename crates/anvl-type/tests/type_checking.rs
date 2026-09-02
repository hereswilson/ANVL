use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph, resolve_graph_analysis};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CallArgument, CanonicalType, CheckMode, Effect, FunctionParameter, GenericFunction,
    NominalDefinition, ParameterMode, PrimitiveType, PublicDeclaration, StoredType, TypeChecker,
    TypeLimits, TypeTemplate, check_modules, provisional_interface_fingerprint, validate_storage,
};

fn generous_limits() -> TypeLimits {
    TypeLimits::new(64, 10_000, 64, 256, 128, 2_000, 16_384).unwrap()
}

fn primitive(name: &str) -> CanonicalType {
    CanonicalType::Primitive(PrimitiveType::parse(name).unwrap())
}

#[test]
fn canonical_forms_have_exact_bytes_and_domain_separated_hashes() {
    let function = CanonicalType::Function {
        parameters: vec![FunctionParameter {
            mode: ParameterMode::Take,
            ty: primitive("u8"),
        }]
        .into_boxed_slice(),
        result: Box::new(CanonicalType::Parameter { ordinal: 0 }),
        effects: vec![Effect::Panic, Effect::Alloc, Effect::Io, Effect::Panic].into_boxed_slice(),
    };
    assert_eq!(
        function.canonical_bytes(64).unwrap(),
        br#"["function",[["take",["primitive","u8"]]],["parameter","0"],["alloc","io","panic"]]"#
    );
    assert_eq!(
        function.type_hash(64).unwrap(),
        "sha256:ee58b7f788eb1e6f17aa018d5dc1b49b7217c154de4acd5d8a8838c0effb8fc5"
    );

    let all = [
        primitive("bool"),
        CanonicalType::Nominal {
            symbol: "s:sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                .into(),
            arguments: vec![primitive("u8")].into_boxed_slice(),
        },
        CanonicalType::Tuple(vec![primitive("u8"), primitive("bool")].into_boxed_slice()),
        CanonicalType::Array {
            element: Box::new(primitive("char")),
            length: 12,
        },
        function,
        CanonicalType::Parameter { ordinal: 0 },
    ];
    for ty in all {
        let bytes = ty.canonical_bytes(64).unwrap();
        assert_eq!(bytes, ty.canonical_bytes(64).unwrap());
    }
}

#[test]
fn generic_alpha_renaming_and_private_state_cannot_change_identity() {
    let left = GenericFunction::new(
        "s:sha256:1111111111111111111111111111111111111111111111111111111111111111",
        ["T"],
        [TypeTemplate::Parameter(0)],
        TypeTemplate::Parameter(0),
        [],
    )
    .unwrap();
    let right = GenericFunction::new(
        "s:sha256:1111111111111111111111111111111111111111111111111111111111111111",
        ["ResultValue"],
        [TypeTemplate::Parameter(0)],
        TypeTemplate::Parameter(0),
        [],
    )
    .unwrap();
    assert_eq!(
        left.canonical_type().unwrap(),
        right.canonical_type().unwrap()
    );
    assert_eq!(
        left.canonical_type().unwrap().type_hash(64).unwrap(),
        right.canonical_type().unwrap().type_hash(64).unwrap()
    );
}

#[test]
fn contextual_literals_and_never_follow_bidirectional_rules() {
    let mut checker = TypeChecker::new(generous_limits(), CheckMode::Build).unwrap();
    assert_eq!(
        checker.check_integer_literal("255", Some(&primitive("u8")), "e:literal"),
        Some(primitive("u8"))
    );
    assert_eq!(
        checker.check_integer_literal("256", Some(&primitive("u8")), "e:range"),
        None
    );
    assert_eq!(checker.diagnostic_codes(), vec!["T3002"]);
    assert_eq!(
        checker.join(&primitive("never"), &primitive("u16"), "e:if"),
        Some(primitive("u16"))
    );
}

#[test]
fn incompatible_values_are_causal_and_numeric_values_do_not_convert() {
    let mut checker = TypeChecker::new(generous_limits(), CheckMode::Build).unwrap();
    assert!(
        checker
            .check_value(&primitive("bool"), &primitive("u8"), "e:bool")
            .is_none()
    );
    assert!(
        checker
            .check_value(&primitive("u8"), &primitive("u16"), "e:number")
            .is_none()
    );
    assert_eq!(checker.diagnostic_codes(), vec!["T3001", "T3003"]);
    let diagnostics = checker.diagnostics();
    assert_eq!(diagnostics[0].expression(), "e:bool");
    assert_eq!(diagnostics[0].expected(), Some(&primitive("u8")));
    assert_eq!(diagnostics[0].actual(), Some(&primitive("bool")));
    assert!(diagnostics.iter().all(|diagnostic| diagnostic.complete()));
}

#[test]
fn call_local_generic_inference_uses_arguments_and_expected_results() {
    let same = GenericFunction::new(
        "s:sha256:2222222222222222222222222222222222222222222222222222222222222222",
        ["T"],
        [TypeTemplate::Parameter(0), TypeTemplate::Parameter(0)],
        TypeTemplate::Parameter(0),
        [],
    )
    .unwrap();
    let make = GenericFunction::new(
        "s:sha256:3333333333333333333333333333333333333333333333333333333333333333",
        ["T"],
        [],
        TypeTemplate::Parameter(0),
        [],
    )
    .unwrap();

    let mut checker = TypeChecker::new(generous_limits(), CheckMode::Build).unwrap();
    assert_eq!(
        checker.check_call(
            &same,
            &[
                CallArgument::typed("e:a", primitive("u8")),
                CallArgument::typed("e:b", primitive("u8"))
            ],
            None,
            "e:same",
        ),
        Some(primitive("u8"))
    );
    assert_eq!(
        checker.check_call(&make, &[], Some(&primitive("u16")), "e:make"),
        Some(primitive("u16"))
    );
    assert!(checker.check_call(&make, &[], None, "e:missing").is_none());
    assert_eq!(checker.diagnostic_codes(), vec!["T3004"]);
}

#[test]
fn conflicting_generic_evidence_is_argument_order_invariant() {
    let same = GenericFunction::new(
        "s:sha256:4444444444444444444444444444444444444444444444444444444444444444",
        ["T"],
        [TypeTemplate::Parameter(0), TypeTemplate::Parameter(0)],
        TypeTemplate::Parameter(0),
        [],
    )
    .unwrap();
    let run = |arguments: [CanonicalType; 2]| {
        let mut checker = TypeChecker::new(generous_limits(), CheckMode::Build).unwrap();
        let result = checker.check_call(
            &same,
            &[
                CallArgument::typed("e:0", arguments[0].clone()),
                CallArgument::typed("e:1", arguments[1].clone()),
            ],
            None,
            "e:call",
        );
        (result, checker.diagnostics()[0].code())
    };
    assert_eq!(run([primitive("u8"), primitive("u16")]), (None, "T3001"));
    assert_eq!(run([primitive("u16"), primitive("u8")]), (None, "T3001"));
}

#[test]
fn holes_are_incomplete_analysis_obligations_and_never_build_types() {
    let mut analysis = TypeChecker::new(generous_limits(), CheckMode::Analysis).unwrap();
    assert!(
        analysis
            .check_hole("answer", Some(&primitive("u32")), "e:hole")
            .is_none()
    );
    assert_eq!(analysis.diagnostic_codes(), vec!["A7001"]);
    assert_eq!(analysis.holes()[0].expected(), Some(&primitive("u32")));
    assert!(!analysis.holes()[0].complete());
    assert!(analysis.diagnostics()[0].poison().is_none());

    let mut build = TypeChecker::new(generous_limits(), CheckMode::Build).unwrap();
    assert!(
        build
            .check_hole("answer", Some(&primitive("u32")), "e:hole")
            .is_none()
    );
    assert!(!build.is_build_accepted());
}

#[test]
fn recursive_storage_requires_box_indirection() {
    let node = "s:sha256:5555555555555555555555555555555555555555555555555555555555555555";
    let direct = NominalDefinition::new(node, false, [StoredType::nominal(node, [])]);
    let boxed = NominalDefinition::new(
        node,
        false,
        [StoredType::boxed(StoredType::nominal(node, []))],
    );
    assert_eq!(
        validate_storage(&[direct], generous_limits()).diagnostic_codes(),
        vec!["T3006"]
    );
    assert!(validate_storage(&[boxed], generous_limits()).is_build_accepted());

    let tuple_cycle = NominalDefinition::new(
        node,
        false,
        [StoredType::Tuple(
            vec![StoredType::nominal(node, [])].into_boxed_slice(),
        )],
    );
    let array_cycle = NominalDefinition::new(
        node,
        false,
        [StoredType::Array {
            element: Box::new(StoredType::nominal(node, [])),
            length: 1,
        }],
    );
    let option = "s:sha256:9999999999999999999999999999999999999999999999999999999999999999";
    let option_cycle = NominalDefinition::new(
        node,
        false,
        [StoredType::nominal(option, [StoredType::nominal(node, [])])],
    );
    for definition in [tuple_cycle, array_cycle, option_cycle] {
        assert_eq!(
            validate_storage(&[definition], generous_limits()).diagnostic_codes(),
            vec!["T3006"]
        );
    }
}

#[test]
fn every_declared_limit_fails_closed_without_partial_acceptance() {
    let limits = TypeLimits::new(2, 3, 1, 1, 1, 1, 32).unwrap();
    let deep = CanonicalType::Tuple(
        vec![CanonicalType::Tuple(
            vec![primitive("u8")].into_boxed_slice(),
        )]
        .into_boxed_slice(),
    );
    assert!(deep.canonical_bytes(limits.max_type_depth()).is_err());

    let mut checker = TypeChecker::new(limits, CheckMode::Build).unwrap();
    let _ = checker.check_value(&primitive("bool"), &primitive("u8"), "e:one");
    let _ = checker.check_value(&primitive("bool"), &primitive("u8"), "e:two");
    assert!(!checker.is_build_accepted());
    assert!(checker.diagnostic_codes().contains(&"T3007"));
    assert!(checker.accepted_types().is_empty());
}

#[test]
fn each_non_depth_budget_has_an_independent_fail_closed_case() {
    let generic = GenericFunction::new(
        "s:sha256:8888888888888888888888888888888888888888888888888888888888888888",
        ["T", "U"],
        [TypeTemplate::Parameter(0), TypeTemplate::Parameter(1)],
        TypeTemplate::Parameter(0),
        [],
    )
    .unwrap();
    let arguments = [
        CallArgument::typed("e:0", primitive("u8")),
        CallArgument::typed("e:1", primitive("u16")),
    ];

    let mut inference = TypeChecker::new(
        TypeLimits::new(64, 100, 1, 100, 10, 10, 4_096).unwrap(),
        CheckMode::Build,
    )
    .unwrap();
    assert!(
        inference
            .check_call(&generic, &arguments, None, "e:inference")
            .is_none()
    );
    assert_eq!(inference.diagnostic_codes(), vec!["T3007"]);

    let mut evidence = TypeChecker::new(
        TypeLimits::new(64, 100, 10, 1, 10, 10, 4_096).unwrap(),
        CheckMode::Build,
    )
    .unwrap();
    assert!(
        evidence
            .check_call(&generic, &arguments, None, "e:evidence")
            .is_none()
    );
    assert_eq!(evidence.diagnostic_codes(), vec!["T3007"]);

    let run_two_mismatches = |limits| {
        let mut checker = TypeChecker::new(limits, CheckMode::Build).unwrap();
        let _ = checker.check_value(&primitive("bool"), &primitive("u8"), "e:0");
        let _ = checker.check_value(&primitive("bool"), &primitive("u8"), "e:1");
        checker
    };
    let operations = run_two_mismatches(TypeLimits::new(64, 1, 10, 10, 10, 10, 4_096).unwrap());
    assert_eq!(operations.diagnostic_codes(), vec!["T3007"]);
    let diagnostics = run_two_mismatches(TypeLimits::new(64, 100, 10, 10, 1, 10, 4_096).unwrap());
    assert_eq!(diagnostics.diagnostic_codes(), vec!["T3007"]);
    let explanations = run_two_mismatches(TypeLimits::new(64, 100, 10, 10, 10, 1, 4_096).unwrap());
    assert_eq!(explanations.diagnostic_codes(), vec!["T3007"]);
    let response = run_two_mismatches(TypeLimits::new(64, 100, 10, 10, 10, 10, 8).unwrap());
    assert_eq!(response.diagnostic_codes(), vec!["T3007"]);
    assert!(TypeLimits::new(0, 1, 1, 1, 1, 1, 1).is_err());
}

#[test]
fn public_projection_ignores_private_changes_and_tracks_public_types() {
    let public_symbol = "s:sha256:6666666666666666666666666666666666666666666666666666666666666666";
    let private_symbol =
        "s:sha256:7777777777777777777777777777777777777777777777777777777777777777";
    let base = [
        PublicDeclaration::new(public_symbol, true, primitive("u8")),
        PublicDeclaration::new(private_symbol, false, primitive("u8")),
    ];
    let private_change = [
        PublicDeclaration::new(public_symbol, true, primitive("u8")),
        PublicDeclaration::new(private_symbol, false, primitive("u16")),
    ];
    let public_change = [
        PublicDeclaration::new(public_symbol, true, primitive("u16")),
        PublicDeclaration::new(private_symbol, false, primitive("u8")),
    ];
    assert_eq!(
        provisional_interface_fingerprint(&base, 64).unwrap(),
        provisional_interface_fingerprint(&private_change, 64).unwrap()
    );
    assert_ne!(
        provisional_interface_fingerprint(&base, 64).unwrap(),
        provisional_interface_fingerprint(&public_change, 64).unwrap()
    );
}

#[test]
fn generated_types_are_deterministic_and_single_mutations_change_identity() {
    for seed in 0_u64..128 {
        let ty = match seed % 4 {
            0 => primitive("u8"),
            1 => CanonicalType::Tuple(vec![primitive("u8"), primitive("bool")].into_boxed_slice()),
            2 => CanonicalType::Array {
                element: Box::new(primitive("char")),
                length: seed,
            },
            _ => CanonicalType::Function {
                parameters: vec![FunctionParameter {
                    mode: ParameterMode::Read,
                    ty: primitive("u16"),
                }]
                .into_boxed_slice(),
                result: Box::new(primitive("unit")),
                effects: vec![Effect::Io].into_boxed_slice(),
            },
        };
        let bytes = ty.canonical_bytes(64).unwrap();
        assert_eq!(ty.canonical_bytes(64).unwrap(), bytes);
        let mutated = CanonicalType::Tuple(vec![ty.clone()].into_boxed_slice());
        assert_ne!(ty.type_hash(64).unwrap(), mutated.type_hash(64).unwrap());
    }
}

#[test]
fn real_syntax_and_resolver_symbols_feed_the_checker() {
    let source = SourceText::new(
        b"module app; struct Byte { value: u8, } fn identity<T>(take value: T) -> T !{} { take value } fn choose(flag: bool, left: u8, right: u8) -> u8 !{} { if flag { left } else { right } }".to_vec(),
    );
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
    )
    .unwrap();
    assert!(parsed.is_build_accepted());
    let inputs = [ModuleInput::new("pkg:app", "app", &parsed)];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(16, 256, 256, 10_000, 64, 1 << 20),
    )
    .unwrap();
    assert!(resolved.is_build_accepted());

    let checked = check_modules(
        &inputs,
        &resolved,
        generous_limits(),
        CheckMode::Build,
        anvl_type::ConstConfig::core0(64).unwrap(),
        anvl_type::PatternConfig::core0(),
    )
    .unwrap();
    assert!(
        checked.is_build_accepted(),
        "diagnostics: {:?}",
        checked.diagnostics()
    );
    assert!(
        checked
            .declarations()
            .iter()
            .all(|declaration| declaration.ty().is_some())
    );
    let byte = resolved
        .module("pkg:app", "app")
        .unwrap()
        .symbol("Byte")
        .unwrap();
    assert!(
        checked
            .declaration(byte.id())
            .unwrap()
            .ty()
            .unwrap()
            .canonical_bytes(64)
            .unwrap()
            .starts_with(br#"["nominal","s:sha256:"#)
    );
}

fn check_source(source_text: &str, mode: CheckMode) -> anvl_type::CheckedGraph {
    let source = SourceText::new(source_text.as_bytes().to_vec());
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
    )
    .unwrap();
    if mode == CheckMode::Build {
        assert!(parsed.is_build_accepted());
    } else {
        assert!(parsed.is_complete() && !parsed.recovered());
    }
    let inputs = [ModuleInput::new("pkg:test", "test", &parsed)];
    let resolve_limits = ResolveLimits::new(16, 256, 256, 10_000, 64, 1 << 20);
    let resolved = if mode == CheckMode::Build {
        resolve_graph(&inputs, resolve_limits)
    } else {
        resolve_graph_analysis(&inputs, resolve_limits)
    }
    .unwrap();
    check_modules(
        &inputs,
        &resolved,
        generous_limits(),
        mode,
        anvl_type::ConstConfig::core0(64).unwrap(),
        anvl_type::PatternConfig::core0(),
    )
    .unwrap()
}

#[test]
fn source_signatures_and_bodies_use_the_same_canonical_types() {
    let checked = check_source(
        "module test; fn identity<T>(take value: T) -> T !{} { take value } fn use_identity() -> u8 !{} { identity(255) } fn products(take pair: (u8, bool,), take values: [u8; 2]) -> (u8, bool,) !{} { pair }",
        CheckMode::Build,
    );
    assert!(
        checked.is_build_accepted(),
        "diagnostics: {:?}",
        checked.diagnostics()
    );
    let identity = checked
        .declarations()
        .iter()
        .find(|declaration| {
            declaration
                .ty()
                .is_some_and(|ty| matches!(ty, CanonicalType::Function { result, .. } if **result == CanonicalType::Parameter { ordinal: 0 }))
        })
        .unwrap();
    assert_eq!(
        identity.ty().unwrap(),
        &CanonicalType::Function {
            parameters: vec![FunctionParameter {
                mode: ParameterMode::Take,
                ty: CanonicalType::Parameter { ordinal: 0 },
            }]
            .into_boxed_slice(),
            result: Box::new(CanonicalType::Parameter { ordinal: 0 }),
            effects: Box::new([]),
        }
    );
}

#[test]
fn source_body_mismatches_are_rejected_without_poison_cascades() {
    let checked = check_source(
        "module test; fn bad() -> u8 !{} { true } fn dependent() -> u8 !{} { bad() }",
        CheckMode::Build,
    );
    assert!(!checked.is_build_accepted());
    assert_eq!(checked.diagnostic_codes(), vec!["T3001"]);
    assert!(checked.diagnostics()[0].complete());
    assert!(checked.diagnostics()[0].poison().is_some());
    assert!(checked.diagnostics()[0].declaration().is_some());
    assert_eq!(checked.diagnostics()[0].cause_count(), 0);
}

#[test]
fn source_underconstrained_calls_do_not_poison_independent_tail_expressions() {
    let checked = check_source(
        "module test; fn make<T>() -> T !{} { loop {} } fn bad() -> unit !{} { let value = make(); () }",
        CheckMode::Build,
    );
    assert!(!checked.is_build_accepted());
    assert_eq!(checked.diagnostic_codes(), vec!["T3004"]);
    assert_eq!(checked.diagnostics()[0].parameter_ordinal(), Some(0));
}

#[test]
fn source_defaults_and_monomorphic_locals_are_checked_once() {
    let defaults = check_source(
        "module test; fn defaults() -> f64 !{} { let integer = 1; let truth = true; let character = 'x'; let words = \"ok\"; let empty = (); 1.5 }",
        CheckMode::Build,
    );
    assert!(defaults.is_build_accepted());

    let conflict = check_source(
        "module test; fn conflict() -> u16 !{} { let value = 1_u8; value }",
        CheckMode::Build,
    );
    assert_eq!(conflict.diagnostic_codes(), vec!["T3003"]);
}

#[test]
fn source_local_bindings_cannot_shadow_visible_names() {
    for source in [
        "module test; fn shadows_parameter(take value: u8) -> u8 !{} { let value = 1_u8; value }",
        "module test; fn shadows_local() -> u8 !{} { let value = 1_u8; let value = 2_u8; value }",
        "module test; fn shadows_from_nested_block() -> u8 !{} { let value = 1_u8; { let value = 2_u8; value } }",
        "module test; fn shadows_normalized() -> u8 !{} { let caf\u{e9} = 1_u8; let cafe\u{301} = 2_u8; caf\u{e9} }",
    ] {
        let checked = check_source(source, CheckMode::Build);
        assert_eq!(checked.diagnostic_codes(), vec!["N2002"], "{source}");
        assert!(!checked.is_build_accepted(), "{source}");
    }

    let checked = check_source(
        "module test; fn proposes_distinct(take value: u8) -> u8 !{} { let value = 1_u8; value }",
        CheckMode::Build,
    );
    assert_eq!(checked.diagnostics()[0].suggested_name(), Some("value_1"));

    let checked = check_source(
        "module test; fn skips_visible(take value: u8, take value_1: u8) -> u8 !{} { let value = 1_u8; value }",
        CheckMode::Build,
    );
    assert_eq!(checked.diagnostics()[0].suggested_name(), Some("value_2"));
}

#[test]
fn source_aliases_expand_before_canonical_checking() {
    let checked = check_source(
        "module test; type Byte = u8; type Pair<T> = (T, T,); fn alias(take value: Byte, take pair: Pair<u8>) -> u8 !{} { value }",
        CheckMode::Build,
    );
    assert!(
        checked.is_build_accepted(),
        "diagnostics: {:?}",
        checked.diagnostics()
    );
    let function = checked
        .declarations()
        .iter()
        .find_map(|declaration| match declaration.ty()? {
            CanonicalType::Function { parameters, .. } => Some(parameters),
            _ => None,
        })
        .unwrap();
    assert_eq!(function[0].ty, primitive("u8"));
    assert_eq!(
        function[1].ty,
        CanonicalType::Tuple(vec![primitive("u8"), primitive("u8")].into_boxed_slice())
    );
}

#[test]
fn imported_generic_functions_retain_their_resolver_identity() {
    let source_a = SourceText::new(
        b"module a; pub fn identity<T>(take value: T) -> T !{} { take value }".to_vec(),
    );
    let source_b = SourceText::new(
        b"module b; use a::identity as imported; fn run() -> u8 !{} { imported(7) }".to_vec(),
    );
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let parse_source = |source: &SourceText| {
        let lexical = lex(source, LexLimits::new(1 << 20)).unwrap();
        parse(
            source,
            &lexical,
            ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
        )
        .unwrap()
    };
    let parsed_a = parse_source(&source_a);
    let parsed_b = parse_source(&source_b);
    let inputs = [
        ModuleInput::new("pkg:cross", "b", &parsed_b),
        ModuleInput::new("pkg:cross", "a", &parsed_a),
    ];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(16, 256, 256, 10_000, 64, 1 << 20),
    )
    .unwrap();
    let identity = resolved
        .module("pkg:cross", "a")
        .unwrap()
        .symbol("identity")
        .unwrap();
    assert_eq!(
        resolved
            .module("pkg:cross", "b")
            .unwrap()
            .binding("imported")
            .unwrap()
            .target_id(),
        identity.id()
    );
    let checked = check_modules(
        &inputs,
        &resolved,
        generous_limits(),
        CheckMode::Build,
        anvl_type::ConstConfig::core0(64).unwrap(),
        anvl_type::PatternConfig::core0(),
    )
    .unwrap();
    assert!(
        checked.is_build_accepted(),
        "diagnostics: {:?}",
        checked.diagnostics()
    );
}

#[test]
fn source_if_joins_check_conditions_and_never_branches() {
    let checked = check_source(
        "module test; fn diverge() -> never !{} { loop {} } fn choose(take flag: bool) -> u16 !{} { if flag { diverge() } else { 12 } }",
        CheckMode::Build,
    );
    assert!(
        checked.is_build_accepted(),
        "diagnostics: {:?}",
        checked.diagnostics()
    );
}

#[test]
fn source_typed_holes_survive_only_as_analysis_obligations() {
    let checked = check_source(
        "module test; fn incomplete() -> u8 !{} { ?answer }",
        CheckMode::Analysis,
    );
    assert!(!checked.is_build_accepted());
    assert_eq!(checked.diagnostic_codes(), vec!["A7001"]);
    assert_eq!(checked.holes().len(), 1);
    assert_eq!(checked.holes()[0].name(), "answer");
    assert_eq!(checked.holes()[0].expected(), Some(&primitive("u8")));
}
