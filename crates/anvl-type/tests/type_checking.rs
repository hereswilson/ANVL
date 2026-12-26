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
fn source_keys_keep_equal_ranges_distinct_across_modules() {
    let texts = [
        "module left; fn value() -> u8 !{} { 7_u8 }",
        "module rght; fn value() -> i8 !{} { 7_i8 }",
    ];
    let parsed = texts.map(|text| {
        let source = SourceText::new(text.as_bytes());
        let lexed = lex(&source, LexLimits::new(16_384)).unwrap();
        parse(
            &source,
            &lexed,
            ParseLimits::new(10_000, 10_000, 128, TreeLimits::new(16_384, 10_000, 128)),
        )
        .unwrap()
    });
    for reverse in [false, true] {
        let mut inputs = [
            ModuleInput::new("pkg:test", "left", &parsed[0]),
            ModuleInput::new("pkg:test", "rght", &parsed[1]),
        ];
        if reverse {
            inputs.reverse();
        }
        let resolved =
            resolve_graph(&inputs, ResolveLimits::new(8, 64, 64, 10_000, 64, 16_384)).unwrap();
        let checked = check_modules(
            &inputs,
            &resolved,
            generous_limits(),
            CheckMode::Build,
            anvl_type::ConstConfig::core0(64).unwrap(),
            anvl_type::PatternConfig::core0(),
        )
        .unwrap();
        assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
        let mut keys = Vec::new();
        for (index, name, ty) in [(0, "left", "u8"), (1, "rght", "i8")] {
            let module = resolved.module("pkg:test", name).unwrap();
            let mut pending = vec![parsed[index].root()];
            let mut nodes = Vec::new();
            while let Some(node) = pending.pop() {
                pending.extend(node.children());
                nodes.push(node);
            }
            let literal = nodes
                .iter()
                .find(|node| {
                    node.kind()
                        == anvl_syntax::NodeKind::Syntax(anvl_spec::SyntaxKind::IntegerLiteral)
                })
                .unwrap();
            let range = literal.text_range();
            assert_eq!(
                texts[index][range.start..range.end].trim(),
                if index == 0 { "7_u8" } else { "7_i8" }
            );
            let (start, end) = (range.start, range.end);
            let matching = nodes
                .iter()
                .filter(|node| node.text_range() == range)
                .map(|node| anvl_type::source_expression_id(module, &node.view()))
                .collect::<Vec<_>>();
            assert!(matching.len() >= 3, "transparent precedence wrappers");
            assert!(matching.iter().all(|key| *key == matching[0]));
            let fact = checked.source_expression(&matching[0]).unwrap();
            assert_eq!(fact.ty(), &primitive(ty));
            assert_eq!(fact.id(), format!("{name}:{start:020}:{end:020}"));
            keys.push(matching[0]);
        }
        assert_eq!(
            (keys[0].start(), keys[0].end()),
            (keys[1].start(), keys[1].end())
        );
        assert_ne!(keys[0], keys[1]);
    }
}

#[test]
fn checking_rejects_resolution_from_a_different_source_snapshot() {
    let parse_text = |text: &str| {
        let source = SourceText::new(text.as_bytes());
        let lexed = lex(&source, LexLimits::new(16_384)).unwrap();
        parse(
            &source,
            &lexed,
            ParseLimits::new(10_000, 10_000, 128, TreeLimits::new(16_384, 10_000, 128)),
        )
        .unwrap()
    };
    let original = "module test; fn value() -> u8 !{} { 1_u8 }";
    let parsed = parse_text(original);
    let inputs = [ModuleInput::new("pkg:test", "test", &parsed)];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(8, 64, 64, 10_000, 64, 16_384)).unwrap();
    for target in [32, 64] {
        let check = |inputs: &[ModuleInput<'_>]| {
            check_modules(
                inputs,
                &resolved,
                generous_limits(),
                CheckMode::Build,
                anvl_type::ConstConfig::core0(target).unwrap(),
                anvl_type::PatternConfig::core0(),
            )
        };
        assert!(check(&inputs).unwrap().is_build_accepted());
        for changed in [
            original.replace("1_u8", "2_u8"),
            format!("{original} // changed"),
        ] {
            let parsed = parse_text(&changed);
            assert!(
                matches!(
                    check(&[ModuleInput::new("pkg:test", "test", &parsed)]),
                    Err(anvl_type::TypeError::RejectedInput)
                ),
                "stale resolution admitted at W{target}"
            );
        }
    }
}

#[test]
fn canonical_and_generic_ids_require_the_exact_symbol_digest_spelling() {
    let valid = format!("s:sha256:{}", "a".repeat(64));
    let nominal = |symbol: &str| CanonicalType::Nominal {
        symbol: symbol.into(),
        arguments: Box::new([]),
    };
    assert!(nominal(&valid).canonical_bytes(8).is_ok());
    assert!(anvl_type::EqualityDefinition::structural(valid.as_str(), 0, []).is_ok());
    assert!(
        GenericFunction::new(
            valid.as_str(),
            [] as [&str; 0],
            [],
            TypeTemplate::Canonical(primitive("u8")),
            []
        )
        .is_ok()
    );
    for digest in [
        String::new(),
        "a".repeat(63),
        "a".repeat(65),
        "A".repeat(64),
        "g".repeat(64),
    ] {
        let symbol = format!("s:sha256:{digest}");
        assert!(matches!(
            nominal(&symbol).canonical_bytes(8),
            Err(anvl_type::TypeError::InvalidCanonicalType)
        ));
        assert!(matches!(
            anvl_type::EqualityDefinition::structural(symbol.as_str(), 0, []),
            Err(anvl_type::TypeError::InvalidCanonicalType)
        ));
        assert!(matches!(
            GenericFunction::new(
                symbol.as_str(),
                [] as [&str; 0],
                [],
                TypeTemplate::Canonical(primitive("u8")),
                []
            ),
            Err(anvl_type::TypeError::InvalidGeneric)
        ));
    }
}

#[test]
fn invalid_canonical_results_cannot_bypass_an_unlimited_response_ceiling() {
    let function = |result| {
        GenericFunction::new(
            "s:sha256:1111111111111111111111111111111111111111111111111111111111111111",
            [] as [&str; 0],
            [],
            TypeTemplate::Canonical(result),
            [],
        )
        .unwrap()
    };
    let checker = || {
        TypeChecker::new(
            TypeLimits::new(8, 100, 10, 10, 10, 100, usize::MAX).unwrap(),
            CheckMode::Build,
        )
        .unwrap()
    };
    let mut valid_checker = checker();
    assert_eq!(
        valid_checker.check_call(&function(primitive("u8")), &[], None, "e:valid-result"),
        Some(primitive("u8"))
    );
    assert!(valid_checker.is_build_accepted());
    let mut checker = checker();
    assert!(
        checker
            .check_call(
                &function(CanonicalType::Nominal {
                    symbol: "not-a-symbol".into(),
                    arguments: Box::new([]),
                }),
                &[],
                None,
                "e:invalid-result"
            )
            .is_none()
    );
    assert!(!checker.is_build_accepted());
    assert!(checker.accepted_types().is_empty());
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
fn generic_function_uses_retain_arguments_inside_function_types() {
    let checked = check_source(
        "module test; fn inc(take x:u8)->u8 !{panic} { x+1_u8 } fn apply<T>(f:fn(take T)->T !{panic},take x:T)->T !{panic} { f(take x) } fn value()->u8 !{panic} { apply(inc,7_u8) }",
        CheckMode::Build,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    assert!(
        checked
            .lowering_facts()
            .function_uses()
            .any(|site| site.arguments() == [primitive("u8")])
    );
}

#[test]
fn growing_instantiation_cycles_are_rejected_even_when_uncalled() {
    for declarations in [
        "fn grow<T>(take x:T,n:u8)->u8 !{panic} { if n==0_u8 { 7_u8 } else { grow(Option::Some(take x),n-1_u8) } }",
        "fn a<T>(take x:T,n:u8)->u8 !{panic} { b(take x,n) } fn b<T>(take x:T,n:u8)->u8 !{panic} { a(Option::Some(take x),n) }",
        "fn grow<T>(take x:T,n:u8)->u8 !{panic} { panic(\"stop\"); grow(Option::Some(take x),n) }",
        "fn grow<T>(take x:T,n:u8)->u8 !{panic} { return 7_u8; grow(Option::Some(take x),n) }",
    ] {
        let checked = check_source(
            &format!("module test; {declarations} fn main()->u8 !{{}} {{ 7_u8 }}"),
            CheckMode::Build,
        );
        assert!(!checked.is_build_accepted());
        assert!(
            checked
                .diagnostics()
                .iter()
                .any(|diagnostic| diagnostic.code() == "T3008"),
            "{:?}",
            checked.diagnostics()
        );
    }
    let checked = check_source(
        "module test; fn change<T>(take x:T,n:u8)->u8 !{panic} { if n==0_u8 { 7_u8 } else { change(true,n-1_u8) } } fn swap<T,U>(take x:T,take y:U,n:u8)->u8 !{panic} { if n==0_u8 { 7_u8 } else { swap(take y,take x,n-1_u8) } }",
        CheckMode::Build,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    for source in [
        "module test; fn main()->u8 !{} { return 7_u8; panic(\"dead\"); }",
        "module test; fn main()->u8 !{} { loop { return 7_u8; break false; } }",
    ] {
        let checked = check_source(source, CheckMode::Build);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
}

#[test]
fn type_declarations_that_never_stop_growing_are_rejected() {
    let codes = |declarations: &str, main: &str| {
        let source = format!("module test; {declarations} fn main()->u8 !{{}} {{ {main} 7_u8 }}");
        let checked = check_source(&source, CheckMode::Build);
        let codes = checked
            .diagnostics()
            .iter()
            .map(|found| found.code().to_string());
        codes.collect::<Vec<_>>()
    };
    for (declarations, code) in [
        // `Box` ends the storage of these, but not the list of types they need.
        ("enum E<X> { More(Box<E<(X,X)>>), End, }", "T3008"),
        ("enum E<X> { More(Box<E<Option<X>>>), End, }", "T3008"),
        ("enum E<X> { More([Box<E<[X;2]>>;3]), End, }", "T3008"),
        (
            "struct A<X> { b:Option<Box<B<u8,X>>>, } struct B<Y,Z> { a:Option<Box<A<(Y,Z)>>>, }",
            "T3008",
        ),
        ("struct S<X> { f:Option<fn(S<(X,X)>)->u8>, }", "T3008"),
        // Storage that contains itself keeps its own error.
        (
            "enum V<T> { None, One(T), } enum E<X> { More(V<E<(X,X)>>), End, }",
            "T3006",
        ),
        (
            "enum V<T> { None, One(T), } enum E<X> { More(V<E<X>>), End, }",
            "T3006",
        ),
    ] {
        assert_eq!(codes(declarations, ""), [code], "{declarations}");
    }
    // A type that contains itself comes before one that only grows.
    let both = "enum E<X> { More(Box<E<(X,X)>>), End, } struct L { l:L, }";
    assert_eq!(codes(both, ""), ["T3006"]);
    // The last error must also stop a check that goes on to use the type.
    let inline = "enum V<T> { None, One(T), } enum E<X> { More(V<E<(X,X)>>), End, }";
    assert_eq!(codes(inline, "let e:E<u8> = E::End;"), ["T3006"]);
    for declarations in [
        "struct Tree<T> { value:T, left:Option<Box<Tree<T>>>, right:Option<Box<Tree<T>>>, }",
        "struct Swap<A,B> { next:Option<Box<Swap<B,A>>>, a:A, b:B, }",
        // Each of these grows once and then stops.
        "struct Once<T> { pair:Option<Box<Pair<(T,T)>>>, } struct Pair<T> { value:T, }",
        "struct A<X> { b:Option<Box<B<(X,X)>>>, } struct B<Y> { a:Option<Box<A<u8>>>, y:Y, }",
    ] {
        assert!(codes(declarations, "").is_empty(), "{declarations}");
    }
}

#[test]
fn annotations_and_signatures_reject_unknown_types_and_wrong_arity() {
    for (declarations, code) in [
        ("fn value()->u8 !{} { let x:Missing=7_u8; x }", "N2001"),
        ("fn value()->u8 !{} { var x:Missing=7_u8; x }", "N2001"),
        ("fn keep(take x:T)->T { take x }", "N2001"),
        ("struct Bad { value:Option<u8,u8>, }", "T3001"),
        (
            "type Pair<T> = (T,T); fn value()->u8 !{} { let p:Pair<u8,u8> = (7_u8,7_u8); 7_u8 }",
            "T3001",
        ),
    ] {
        let checked = check_source(&format!("module test; {declarations}"), CheckMode::Build);
        assert!(!checked.is_build_accepted());
        assert!(
            checked
                .diagnostics()
                .iter()
                .any(|diagnostic| diagnostic.code() == code),
            "{declarations}: {:?}",
            checked.diagnostics()
        );
    }
}

#[test]
fn qualified_variant_constructors_resolve_in_function_bodies_like_constants() {
    for source in [
        "module test; enum Item { None, Some(u8), } const X: Item = Item::Some(7_u8); fn value()->Item !{} { Item::Some(7_u8) }",
        "module test; enum Item { None, Some(u8), } fn value()->Item !{} { Item::None }",
        "module test; fn value()->Option<u32> !{} { Option::Some(3_u32) }",
        "module test; fn value()->Option<u32> !{} { Option::None }",
        "module test; fn value()->Result<u32,u8> !{} { Result::Ok(3_u32) }",
        "module test; fn value()->Result<u32,u8> !{} { Result::Err(7_u8) }",
        "module test; fn value()->u32 !{} { let x=Option::Some(3_u32); match x { Option::Some(n)=>n, Option::None=>0_u32, } }",
        "module test; enum Pair<T> { Both(T,T), } fn value()->Pair<u8> !{} { Pair::Both(1_u8,2_u8) }",
        "module test; fn value()->Option<Option<u8>> !{} { Option::Some(Option::Some(7_u8)) }",
        "module test; fn Some(n:u32)->u32 !{} { n } fn value()->Option<u32> !{} { Option::Some(3_u32) }",
    ] {
        let checked = check_source(source, CheckMode::Build);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
}

#[test]
fn variant_constructors_keep_payload_arity_types_and_inference_errors() {
    for (source, code) in [
        (
            "module test; fn value()->Option<u8> !{} { Option::Missing }",
            "N2001",
        ),
        (
            "module test; fn value()->Option<u8> !{} { Option::Some() }",
            "T3001",
        ),
        (
            "module test; fn value()->Option<u8> !{} { Option::Some(1_u8,2_u8) }",
            "T3001",
        ),
        (
            "module test; fn value()->Option<u8> !{} { Option::Some(false) }",
            "T3001",
        ),
        (
            "module test; fn value()->Option<u8> !{} { Option::None() }",
            "T3001",
        ),
        (
            "module test; fn value()->Option<u8> !{} { Option::Some }",
            "T3001",
        ),
        (
            "module test; fn value()->Result<u8,u32> !{} { Result::Err(1_u8) }",
            "T3003",
        ),
        (
            "module test; fn value()->u8 !{} { let x=Option::None; 1_u8 }",
            "T3004",
        ),
        (
            "module test; fn value()->u8 !{} { let x=Result::Ok(1_u8); 1_u8 }",
            "T3004",
        ),
        (
            "module test; fn value()->Option<u8> !{} { var x=1_u8; Option::Some(inout x) }",
            "T3001",
        ),
        (
            "module test; enum A { V(u8), } enum B { V(u8), } fn value()->B !{} { A::V(1_u8) }",
            "T3001",
        ),
        (
            "module test; enum A { V(u8), } fn value()->A !{} { A::V(1_u16) }",
            "T3003",
        ),
    ] {
        let checked = check_source(source, CheckMode::Build);
        assert!(!checked.is_build_accepted(), "{source}");
        assert!(
            checked.diagnostic_codes().contains(&code),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
}

#[test]
fn analysis_checks_lexical_admission_even_when_source_bytes_match_resolution() {
    let text = r#"module test; fn value() -> text !{} { "\q" }"#;
    let source = SourceText::new(text.as_bytes());
    let good_source = SourceText::new(text.replace(r#""\q""#, r#""ok""#).into_bytes());
    let lexed = lex(&source, LexLimits::new(1024)).unwrap();
    let separate_lexed = lex(&good_source, LexLimits::new(1024)).unwrap();
    let limits = ParseLimits::new(1000, 1000, 64, TreeLimits::new(1024, 1000, 128));
    let actual = parse(&source, &lexed, limits).unwrap();
    let mismatched = parse(&source, &separate_lexed, limits).unwrap();
    assert!(!actual.is_lexically_accepted());
    assert!(mismatched.is_lexically_accepted());
    let resolve_limits = ResolveLimits::new(1, 10, 10, 1000, 10, 1024);
    let resolved = resolve_graph_analysis(
        &[ModuleInput::new("pkg:test", "test", &mismatched)],
        resolve_limits,
    )
    .unwrap();
    let input = ModuleInput::new("pkg:test", "test", &actual);
    // Matching bytes alone do not prove that this parser result passed lexing.
    assert!(resolved.matches_source(input));
    assert!(matches!(
        check_modules(
            &[input],
            &resolved,
            generous_limits(),
            CheckMode::Analysis,
            anvl_type::ConstConfig::core0(64).unwrap(),
            anvl_type::PatternConfig::core0()
        ),
        Err(anvl_type::TypeError::RejectedInput)
    ));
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
fn canonical_storage_graphs_and_resource_boundaries_are_checked() {
    let node = "s:sha256:5555555555555555555555555555555555555555555555555555555555555555";
    let recursive = CanonicalType::Nominal {
        symbol: node.into(),
        arguments: Box::new([]),
    };
    for field in [
        recursive.clone(),
        CanonicalType::Tuple(vec![recursive.clone()].into_boxed_slice()),
        CanonicalType::Array {
            element: Box::new(recursive),
            length: 1,
        },
    ] {
        let definition = NominalDefinition::new(node, false, [StoredType::Canonical(field)]);
        assert_eq!(
            validate_storage(&[definition], generous_limits()).diagnostic_codes(),
            vec!["T3006"]
        );
    }
    let limits = |depth, operations| {
        TypeLimits::new(depth, operations, 64, 256, 128, 2_000, 16_384).unwrap()
    };
    let simple = NominalDefinition::new(node, false, [StoredType::Canonical(primitive("bool"))]);
    // One catalog insert, one declaration, wrapper + primitive, graph root.
    assert!(validate_storage(std::slice::from_ref(&simple), limits(1, 5)).is_build_accepted());
    assert_eq!(
        validate_storage(&[simple], limits(1, 4)).diagnostic_codes(),
        vec!["T3007"]
    );
    let nested = NominalDefinition::new(
        node,
        false,
        [StoredType::Canonical(CanonicalType::Tuple(
            vec![primitive("bool")].into_boxed_slice(),
        ))],
    );
    assert!(validate_storage(std::slice::from_ref(&nested), limits(2, 100)).is_build_accepted());
    assert_eq!(
        validate_storage(&[nested], limits(1, 100)).diagnostic_codes(),
        vec!["T3007"]
    );
}

#[test]
fn source_storage_cycles_follow_actual_fields_after_alias_expansion() {
    for source in [
        "module test; struct Node { next: Node, }",
        "module test; type Link = Node; struct Node { next: Link, }",
        "module test; struct A { b: B, } struct B { a: A, }",
        "module test; struct Node { next: Option<Node>, }",
        "module test; struct Wrap<T> { value: T, } struct Node { next: Wrap<Node>, }",
        "module test; struct Node { next: (bool, [Node; 1]), }",
        "module test; struct Node { next: Outer<Node>, } struct Outer<T> { value: Inner<T>, } struct Inner<T> { value: T, }",
        "module test; struct Inner<T> { value: T, } struct Outer<T> { value: Inner<T>, } struct Node { next: Outer<Node>, }",
        "module test; struct Choose<A,B> { value: B, } struct Node { next: Choose<bool,Node>, }",
    ] {
        let checked = check_source(source, CheckMode::Build);
        assert!(
            checked.diagnostic_codes().contains(&"T3006"),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
    for source in [
        "module test; struct Node { next: Box<Node>, }",
        "module test; type Link = Box<Node>; struct Node { next: Link, }",
        "module test; struct Phantom<T> { flag: bool, } struct Node { next: Phantom<Node>, }",
        "module test; struct Wrap<T> { value: T, } struct Finite { next: Wrap<Wrap<u8>>, }",
        "module test; struct Indirect<T> { value: Box<T>, } struct Node { next: Indirect<Node>, }",
        "module test; struct Node { next: Outer<Node>, } struct Outer<T> { value: Inner<T>, } struct Inner<T> { flag: bool, }",
        "module test; struct Choose<A,B> { value: B, } struct Node { next: Choose<Node,bool>, }",
        "module test; struct Node { next: Result<Box<Node>,bool>, }",
    ] {
        let checked = check_source(source, CheckMode::Build);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
}

#[test]
fn finite_nested_copy_values_can_be_reused_and_classification_remains_bounded() {
    let copy = check_source(
        "module test; struct Pair<T> { value: T, } fn duplicate(value: Pair<Pair<u8>>) -> (Pair<Pair<u8>>, Pair<Pair<u8>>) !{} { (value, value) }",
        CheckMode::Build,
    );
    assert!(copy.is_build_accepted(), "{:?}", copy.diagnostics());
    let affine = check_source(
        "module test; struct Pair<T> { value: T, } fn implicit(take value: Pair<Pair<text>>) -> Pair<Pair<text>> !{} { value }",
        CheckMode::Build,
    );
    assert!(!affine.is_build_accepted());
    assert!(
        affine.diagnostic_codes().contains(&"O4002"),
        "{:?}",
        affine.diagnostics()
    );
    let boxed = check_source(
        "module test; struct Node<T> { next: Box<Node<T>>, value: T, } fn inspect(value: Node<bool>) -> bool !{} { true }",
        CheckMode::Build,
    );
    assert!(boxed.is_build_accepted(), "{:?}", boxed.diagnostics());
    let function = boxed
        .declarations()
        .iter()
        .find(|decl| matches!(decl.ty(), Some(CanonicalType::Function { .. })))
        .unwrap();
    assert_eq!(
        boxed.lowering_facts().parameter_copy(function.symbol()),
        Some([false].as_slice())
    );
    let recursive = check_source(
        "module test; struct Node { next: Node, } fn inspect(value: Node) -> bool !{} { true }",
        CheckMode::Build,
    );
    assert!(!recursive.is_build_accepted());
    assert!(
        recursive.diagnostic_codes().contains(&"T3006"),
        "{:?}",
        recursive.diagnostics()
    );
    let nested = format!("{}u8{}", "Pair<".repeat(70), ">".repeat(70));
    let limited = check_source(
        &format!(
            "module test; struct Pair<T> {{ value: T, }} fn inspect(value: {nested}) -> bool !{{}} {{ true }}"
        ),
        CheckMode::Build,
    );
    assert!(!limited.is_build_accepted());
    assert!(limited.diagnostic_codes().contains(&"T3007"));
}

#[test]
fn lowering_retains_checked_parameter_copy_facts_for_nominal_instantiations() {
    let checked = check_source(
        "module test; struct Pair<T> { value: T, } struct Phantom<T> { flag: bool, } fn inspect(a: Pair<u8>, b: Pair<text>, c: Phantom<text>, d: Box<u8>, e: [bool; 2], f: Pair<Pair<u8>>, g: Pair<Pair<text>>, h: Phantom<Phantom<text>>, i: Option<Option<u8>>) -> bool !{} { true }",
        CheckMode::Build,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let function = checked
        .declarations()
        .iter()
        .find(|declaration| matches!(declaration.ty(), Some(CanonicalType::Function { .. })))
        .unwrap();
    assert_eq!(
        checked.lowering_facts().parameter_copy(function.symbol()),
        Some([true, false, true, false, true, true, false, true, true].as_slice())
    );
    assert_eq!(checked.lowering_facts().parameter_copy("unknown"), None);
}

#[test]
fn checked_nominal_shapes_reuse_declarations_and_substitute_generics() {
    let checked = check_source(
        "module test; struct Pair<T> { first: T, second: bool, }",
        CheckMode::Build,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let symbol = checked
        .declarations()
        .iter()
        .find_map(|declaration| match declaration.ty()? {
            CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
            _ => None,
        })
        .unwrap();
    let nominal = CanonicalType::Nominal {
        symbol: symbol.clone(),
        arguments: Box::new([primitive("u8")]),
    };
    assert_eq!(
        checked.nominal_shape(&nominal),
        Some(anvl_type::CheckedNominalShape::Record(Box::new([
            primitive("u8"),
            primitive("bool")
        ])))
    );
    assert_eq!(
        checked.nominal_shape(&CanonicalType::Nominal {
            symbol,
            arguments: Box::new([])
        }),
        None
    );
    assert_eq!(
        checked.nominal_shape(&CanonicalType::Nominal {
            symbol: "unknown".into(),
            arguments: Box::new([])
        }),
        None
    );
    assert_eq!(checked.nominal_shape(&primitive("u8")), None);
    let rejected = check_source(
        "module test; struct Pair { first: u8, } fn bad() -> u8 !{} { true }",
        CheckMode::Build,
    );
    assert!(!rejected.is_build_accepted());
    let rejected_nominal = rejected
        .declarations()
        .iter()
        .find_map(|declaration| {
            declaration
                .ty()
                .filter(|ty| matches!(ty, CanonicalType::Nominal { .. }))
        })
        .unwrap();
    assert_eq!(rejected.nominal_shape(rejected_nominal), None);
}

#[test]
fn checked_nominal_variant_shapes_preserve_payload_kinds() {
    let checked = check_source(
        "module test; enum Choice<T> { None, Some(T), Named { value: T, }, }",
        CheckMode::Build,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let symbol = checked
        .declarations()
        .iter()
        .find_map(|declaration| match declaration.ty()? {
            CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
            _ => None,
        })
        .unwrap();
    let nominal = CanonicalType::Nominal {
        symbol,
        arguments: Box::new([primitive("u32")]),
    };
    assert_eq!(
        checked.nominal_shape(&nominal),
        Some(anvl_type::CheckedNominalShape::Enum(Box::new([
            anvl_type::CheckedVariantShape::Unit,
            anvl_type::CheckedVariantShape::Tuple(Box::new([primitive("u32")])),
            anvl_type::CheckedVariantShape::Record(Box::new([primitive("u32")])),
        ])))
    );
}

#[test]
fn checked_nominal_substitution_respects_output_depth_limit() {
    let checked = check_source(
        "module test; struct Deep<T> { value: (((T,),),), }",
        CheckMode::Build,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let symbol = checked
        .declarations()
        .iter()
        .find_map(|declaration| match declaration.ty()? {
            CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
            _ => None,
        })
        .unwrap();
    let mut argument = primitive("u8");
    for _ in 0..62 {
        argument = CanonicalType::Tuple(Box::new([argument]));
    }
    let nominal = CanonicalType::Nominal {
        symbol,
        arguments: Box::new([argument]),
    };
    assert!(nominal.canonical_bytes(64).is_ok());
    assert_eq!(checked.nominal_shape(&nominal), None);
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

/// The body used the function, constant or later parameter instead.
#[test]
fn source_parameters_cannot_shadow_visible_names() {
    for (source, suggestion) in [
        (
            "fn word() -> u8 { 1_u8 } fn f(word: u8) -> u8 { word }",
            "word_1",
        ),
        (
            "fn f(word: u8) -> u8 { 2_u8 } fn word() -> u8 { 1_u8 }",
            "word_1",
        ),
        (
            "fn word() -> u8 { 1_u8 } fn f(word: fn() -> u8) -> u8 { word() }",
            "word_1",
        ),
        (
            "fn word() -> u8 { 1_u8 } fn f(take word: text) -> text { take word }",
            "word_1",
        ),
        (
            "fn word() -> u8 { 1_u8 } fn f(inout word: u8) { word = 2_u8; }",
            "word_1",
        ),
        ("fn word(word: u8) -> u8 { word }", "word_1"),
        (
            "const WORD: u8 = 3_u8; fn f(WORD: u8) -> u8 { WORD }",
            "WORD_1",
        ),
        ("fn f(a: u8, b: u8, a: u8) -> u8 { a }", "a_1"),
        (
            "fn f(caf\u{e9}: u8, cafe\u{301}: u8) -> u8 { 1_u8 }",
            "caf\u{e9}_1",
        ),
        ("fn f<T>(T: u8) -> u8 { T }", "T_1"),
        ("fn f(box: u8) -> u8 { 1_u8 }", "box_1"),
        ("fn f(u32: u8) -> u8 { 1_u8 }", "u32_1"),
    ] {
        let checked = check_source(&format!("module test; {source}"), CheckMode::Build);
        let first = &checked.diagnostics()[0];
        assert_eq!(first.code(), "N2002", "{source}");
        assert_eq!(first.suggested_name(), Some(suggestion), "{source}");
        let conflicts = checked.diagnostic_codes();
        let conflicts = conflicts.iter().filter(|code| **code == "N2002");
        assert_eq!(conflicts.count(), 1, "{source}");
    }
    for source in [
        "fn f(a: u8) -> u8 { a } fn g(a: u8) -> u8 { a }",
        "struct Word { n: u8, } fn f(word: Word) -> u8 { word.n }",
        "struct P { word: u8, } fn word() -> u8 { 6_u8 } fn f() -> P { P { word: word() } }",
        "fn f(text: text) -> usize { text::byte_len(text) }",
    ] {
        let checked = check_source(&format!("module test; {source}"), CheckMode::Build);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
}

/// A name in a pattern was not compared with generic parameters and built-in
/// functions, so `box` or `T` could mean two things.
#[test]
fn source_pattern_names_cannot_shadow_visible_names() {
    let check = |name: &str, value: &str, pattern: &str| {
        let pattern = pattern.replace('?', name);
        let source = format!(
            "module test; struct P {{ n: u8, }} const WORD: u8 = 3_u8; fn word() -> u8 {{ 1_u8 }} fn p() -> P {{ P {{ n: 1_u8 }} }} fn f<T>(take t: T, caf\u{e9}: u8) -> u8 {{ let local = 1_u8; match {value} {{ {pattern} => 1_u8, }} }}"
        );
        (check_source(&source, CheckMode::Build), source)
    };
    for (value, pattern) in [
        ("1_u8", "?"),
        ("(1_u8, 2_u8)", "(_, ?)"),
        ("((1_u8, 2_u8), 3_u8)", "((_, ?), _)"),
        ("p()", "P { n: ? }"),
    ] {
        for (name, suggestion) in [
            ("word", "word_1"),
            ("WORD", "WORD_1"),
            ("local", "local_1"),
            ("cafe\u{301}", "caf\u{e9}_1"),
            ("T", "T_1"),
            ("box", "box_1"),
            ("unbox", "unbox_1"),
            ("u32", "u32_1"),
        ] {
            let (checked, source) = check(name, value, pattern);
            let first = &checked.diagnostics()[0];
            assert_eq!(first.code(), "N2002", "{source}");
            assert_eq!(first.suggested_name(), Some(suggestion), "{source}");
        }
        for name in ["other", "text", "P"] {
            let (checked, source) = check(name, value, pattern);
            let issues = checked.diagnostics();
            assert!(checked.is_build_accepted(), "{source}: {issues:?}");
        }
    }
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
fn source_block_locals_do_not_escape_their_lexical_scope() {
    for body in [
        "while false { let hidden = 1_u8; }; hidden",
        "{ let hidden = 1_u8; }; hidden",
        "while false { let hidden = 1_u8; }; let value = hidden; 0_u8",
    ] {
        let source = format!("module test; fn main() -> u8 !{{}} {{ {body} }}");
        let checked = check_source(&source, CheckMode::Build);
        assert!(!checked.is_build_accepted(), "{source}");
        assert_eq!(checked.diagnostic_codes(), vec!["N2001"], "{source}");
    }
    for body in [
        "while false { let item = 1_u8; }; let item = 2_u8; item",
        "{ let item = 1_u8; }; { let item = 2_u8; }; 3_u8",
        "var value = 0_u8; while false { value = 1_u8; }; value",
    ] {
        let source = format!("module test; fn main() -> u8 !{{}} {{ {body} }}");
        let checked = check_source(&source, CheckMode::Build);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostic_codes()
        );
    }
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

#[test]
fn indexed_assignment_requires_panic_unless_bounds_are_proved() {
    for (index, effects, accepted) in [
        ("0_usize", "", true),
        ("1_usize", "", true),
        ("2_usize", "", false),
        ("pos", "", false),
        ("pos", "panic", true),
        ("2_usize", "panic", true),
    ] {
        let source = format!(
            "module test; fn write(inout bytes: [u32; 2], pos: usize) -> u32 !{{{effects}}} {{ bytes[{index}] = 7_u32; 0_u32 }}"
        );
        let checked = check_source(&source, CheckMode::Build);
        assert_eq!(
            checked.is_build_accepted(),
            accepted,
            "{source}: {:?}",
            checked.diagnostics()
        );
        if !accepted {
            assert!(
                checked.diagnostic_codes().contains(&"E5001"),
                "{:?}",
                checked.diagnostics()
            );
        }
    }
}

#[test]
fn generic_calls_infer_from_later_arguments_before_contextual_constructors() {
    let checked = check_source(
        &include_str!("../../../examples/basics/programs/11_generic_helpers.anvl")
            .replace("module main;", "module test;"),
        CheckMode::Build,
    );
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let helper = "fn unwrap_or<T>(take o:Option<T>,take fallback:T)->T !{} { match take o { Option::Some(v)=>take v, Option::None=>take fallback, } }";
    for body in [
        "let q=unwrap_or(Option::None,40_u64); q",
        "let q=unwrap_or(Option::None,answer()); q",
        "let q=unwrap_or(Option::None,40_u64+2_u64); q",
        "unwrap_or(Option::None,40)",
        "let q=unwrap_or(Option::Some(2_u64),99_u64); q",
    ] {
        let source = format!(
            "module test; {helper} fn answer()->u64 !{{}} {{ 42_u64 }} fn main()->u64 !{{panic}} {{ {body} }}"
        );
        let checked = check_source(&source, CheckMode::Build);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
    let source = format!(
        "module test; {helper} fn main()->u64 !{{}} {{ unwrap_or(Option::Some(true),40_u64) }}"
    );
    let checked = check_source(&source, CheckMode::Build);
    assert!(!checked.is_build_accepted());
    assert!(
        checked.diagnostic_codes().contains(&"T3001"),
        "{:?}",
        checked.diagnostics()
    );
    let checked = check_source(
        "module test; fn id<T>(take value:Option<T>)->Option<T> !{} { take value } fn main()->bool !{} { let x=id(Option::None); true }",
        CheckMode::Build,
    );
    assert_eq!(checked.diagnostic_codes(), ["T3004"]);
}

#[test]
fn conversion_prelude_names_reserve_every_value_binding_with_a_distinct_name_fix() {
    // This list is the owner's C6 contract, independent of the implementation list.
    for name in [
        "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "usize", "f32",
        "f64", "char", "bool",
    ] {
        for declaration in [
            format!("fn /* comment */ {name}()->u8 !{{}} {{0_u8}}"),
            format!("fn f()->u8 !{{}} {{let ({name}, other)=(0_u8,1_u8); 0_u8}}"),
            format!("fn {name}()->u8 !{{}} {{0_u8}}"),
            format!("const {name}:u8=0_u8;"),
            format!("fn f({name}:u8)->u8 !{{}} {{0_u8}}"),
            format!("fn f()->u8 !{{}} {{let {name}=0_u8; 0_u8}}"),
            format!("fn f()->u8 !{{}} {{var {name}=0_u8; 0_u8}}"),
            format!("fn f()->u8 !{{}} {{match 0_u8 {{ {name}=>0_u8, }} }}"),
            format!("fn double(x:u8)->u8 !{{}} {{x}} fn f()->u8 !{{}} {{let {name}=double; 0_u8}}"),
            format!(
                "struct S {{ {name}:u8, }} fn f(s:S)->u8 !{{}} {{match s {{S {{ {name} }}=>0_u8,}}}}"
            ),
        ] {
            let source = format!("module test; {declaration}");
            let checked = check_source(&source, CheckMode::Build);
            assert!(!checked.is_build_accepted(), "{source}");
            let issue = checked.diagnostics().first().expect("binding diagnostic");
            assert_eq!(
                issue.code(),
                "N2002",
                "{source}: {:?}",
                checked.diagnostics()
            );
            assert_eq!(
                issue.suggested_name(),
                Some(format!("{name}_1").as_str()),
                "{source}"
            );
            let start = issue
                .expression()
                .rsplit(':')
                .nth(1)
                .unwrap()
                .parse::<usize>()
                .unwrap();
            let end = issue
                .expression()
                .rsplit(':')
                .next()
                .unwrap()
                .parse::<usize>()
                .unwrap();
            let binding = &source[start..end];
            assert!(binding.contains(name), "{source}: {binding}");
        }
    }
}

#[test]
fn conversion_name_fixes_skip_visible_names_and_allow_member_names() {
    let checked = check_source(
        "module test; fn f(u32:u8,u32_1:u8)->u8 !{} {0_u8}",
        CheckMode::Build,
    );
    assert_eq!(checked.diagnostics()[0].suggested_name(), Some("u32_2"));
    for name in [
        "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "usize", "f32",
        "f64", "char", "bool",
    ] {
        let source =
            format!("module test; struct S {{{name}:u8,}} fn f(s:S)->u8 !{{}} {{s.{name}}}");
        let checked = check_source(&source, CheckMode::Build);
        assert!(
            checked.is_build_accepted(),
            "{source}: {:?}",
            checked.diagnostics()
        );
    }
}

#[test]
fn nonconversion_type_names_remain_valid_value_bindings() {
    for name in ["text", "unit", "never"] {
        for declaration in [
            format!("fn {name}()->u8 !{{}} {{0_u8}}"),
            format!("const {name}:u8=0_u8;"),
            format!("fn f({name}:u8)->u8 !{{}} {{{name}}}"),
            format!("fn f()->u8 !{{}} {{let {name}=0_u8; {name}}}"),
            format!("fn f()->u8 !{{}} {{var {name}=0_u8; {name}}}"),
            format!("fn f()->u8 !{{}} {{match 0_u8 {{ {name}=>{name}, }} }}"),
        ] {
            let source = format!("module test; {declaration}");
            let checked = check_source(&source, CheckMode::Build);
            assert!(
                checked.is_build_accepted(),
                "{source}: {:?}",
                checked.diagnostics()
            );
        }
    }
}

#[test]
fn qualified_conversion_name_segments_are_allowed_and_value_imports_are_reserved() {
    // A path segment is parsed and resolved normally; an unknown path is N2001.
    let checked = check_source(
        "module test; fn f()->u8 !{} { a::u32(0_u8) }",
        CheckMode::Build,
    );
    assert_eq!(checked.diagnostic_codes(), ["N2001"]);
    for declaration in ["pub fn value()->u8 !{} {0_u8}", "pub const value:u8=0_u8;"] {
        let sources = [
            format!("module defs; {declaration}"),
            "module test; use defs::value as u32; fn f()->u8 !{} {0_u8}".into(),
        ];
        let parsed = sources
            .iter()
            .map(|text| {
                let source = SourceText::new(text.as_bytes());
                let lexed = lex(&source, LexLimits::new(16384)).unwrap();
                parse(
                    &source,
                    &lexed,
                    ParseLimits::new(10000, 10000, 128, TreeLimits::new(16384, 10000, 128)),
                )
                .unwrap()
            })
            .collect::<Vec<_>>();
        let inputs = [
            ModuleInput::new("pkg:test", "defs", &parsed[0]),
            ModuleInput::new("pkg:test", "test", &parsed[1]),
        ];
        let resolved =
            resolve_graph(&inputs, ResolveLimits::new(8, 64, 64, 10000, 64, 16384)).unwrap();
        let checked = check_modules(
            &inputs,
            &resolved,
            generous_limits(),
            CheckMode::Build,
            anvl_type::ConstConfig::core0(64).unwrap(),
            anvl_type::PatternConfig::core0(),
        )
        .unwrap();
        assert_eq!(checked.diagnostic_codes(), ["N2002"]);
        assert_eq!(checked.diagnostics()[0].suggested_name(), Some("u32_1"));
    }
}

#[test]
fn failed_nested_expression_does_not_leave_ranges_on_later_expressions() {
    let text = "module test; fn bad()->u8 !{} { let value:u8=(256); 7_u8 } fn good()->u16 !{} { if true { 8_u16 } else { 9_u16 } }";
    let checked = check_source(text, CheckMode::Build);
    assert_eq!(checked.diagnostic_codes(), ["T3002"]);
    for (literal, ty) in [("7_u8", "u8"), ("8_u16", "u16"), ("9_u16", "u16")] {
        let expression = checked
            .expressions()
            .iter()
            .find(|expression| {
                text[expression.key().start()..expression.key().end()].trim() == literal
            })
            .unwrap();
        assert_eq!(expression.ty(), &primitive(ty), "{literal}");
    }
    assert!(!checked.expressions().iter().any(|expression| {
        text[expression.key().start()..expression.key().end()].trim() == "256"
    }));
}

#[test]
fn a_result_cannot_be_ignored() {
    // ERR-006 and Decision 0056, items 1 and 2.
    let codes = |body: &str| {
        let source = format!(
            "module test; type Outcome = Result<u8, text>;
             fn risky(n: u8) -> Result<u8, u8> !{{}} {{ Result::Ok(n) }}
             fn named() -> Outcome !{{}} {{ Result::Ok(1_u8) }}
             fn maybe() -> Option<u8> !{{}} {{ Option::None }}
             fn keep<T>(take value: T) -> T !{{}} {{ take value }}
             fn run(c: bool) -> Result<u8, u8> !{{}} {{ {body} }}"
        );
        let checked = check_source(&source, CheckMode::Build);
        // Each error marks the ignored value.
        let marked = checked
            .diagnostics()
            .iter()
            .map(|issue| {
                let mut ends = issue.expression().rsplit(':');
                let end: usize = ends.next().unwrap().parse().unwrap();
                let start: usize = ends.next().unwrap().parse().unwrap();
                source[start..end].trim().to_owned()
            })
            .collect::<Vec<_>>();
        (checked.diagnostic_codes(), marked)
    };
    for (body, ignored) in [
        ("risky(1_u8); risky(2_u8)", "risky(1_u8)"),
        ("named(); risky(2_u8)", "named()"),
        ("keep(risky(1_u8)); risky(2_u8)", "keep(risky(1_u8))"),
        ("{ named() }; risky(2_u8)", "{ named() }"),
        (
            "if c { risky(1_u8) } else { risky(3_u8) }; risky(2_u8)",
            "if c { risky(1_u8) } else { risky(3_u8) }",
        ),
        (
            "match c { true => risky(1_u8), false => risky(3_u8), }; risky(2_u8)",
            "match c { true => risky(1_u8), false => risky(3_u8), }",
        ),
        (
            "loop { break risky(1_u8); }; risky(2_u8)",
            "loop { break risky(1_u8); }",
        ),
        ("loop { if c { break; }; named() }; risky(2_u8)", "named()"),
        ("let r = risky(1_u8); r; r", "r"),
        ("if c { risky(1_u8); }; risky(2_u8)", "risky(1_u8)"),
    ] {
        assert_eq!(
            codes(body),
            (vec!["T3012"], vec![ignored.to_owned()]),
            "{body}"
        );
    }
    for body in [
        "let _ = risky(1_u8); let _ = named(); risky(2_u8)",
        "let unread = risky(1_u8); risky(2_u8)",
        "risky(1_u8)?; risky(2_u8)",
        "match risky(1_u8) { Result::Ok(_) => (), Result::Err(_) => (), }; risky(2_u8)",
        "maybe(); keep(1_u8); risky(2_u8)",
        "loop { return risky(1_u8); }",
    ] {
        assert_eq!(codes(body), (vec![], vec![]), "{body}");
    }
}

#[test]
fn an_unnamed_binding_still_checks_its_value() {
    for (body, wanted) in [
        ("let _ = missing(1_u8); 1_u8", vec!["N2001"]),
        ("let _: u8 = \"x\"; 1_u8", vec!["T3001"]),
        ("let _: u8 = 256; 1_u8", vec!["T3002"]),
        ("let t = \"x\"; let _ = t; 1_u8", vec!["O4002"]),
        (
            "let t = \"x\"; let _ = take t; let _ = take t; 1_u8",
            vec!["O4001"],
        ),
        // It binds nothing, so it can repeat and hides no name.
        ("let k = 1_u8; let _ = 2_u8; var _ = 3_u8; k", vec![]),
        ("let t = \"x\"; let _ = take t; 1_u8", vec![]),
    ] {
        let source = format!("module test; fn run() -> u8 !{{}} {{ {body} }}");
        let checked = check_source(&source, CheckMode::Build);
        assert_eq!(checked.diagnostic_codes(), wanted, "{body}");
    }
}

#[test]
fn a_range_has_one_integer_type_and_no_effect() {
    // EXP-007. The counter `i` has the type that both ends share.
    for (body, wanted) in [
        ("for i in 0..n { last = i; }; 1_u8", vec![]),
        ("for i in n..9 { last = i; }; 1_u8", vec![]),
        ("for i in 0_usize..9 { last = i; }; 1_u8", vec![]),
        ("for i in 0..9_usize { last = i; }; 1_u8", vec![]),
        ("for i in 0..b { small = i; }; 1_u8", vec![]),
        ("for i in 0..9 { signed = i; }; 1_u8", vec![]),
        ("for i in -3..signed { signed = i; }; 1_u8", vec![]),
        ("for i in 0..9 { last = i; }; 1_u8", vec!["T3003"]),
        ("for i in b..n { }; 1_u8", vec!["T3003"]),
        ("for i in 0_u8..n { }; 1_u8", vec!["T3003"]),
        ("for i in 300..b { }; 1_u8", vec!["T3002"]),
        ("for i in -1..n { }; 1_u8", vec!["T3003"]),
        ("for i in 0.5..2.5 { }; 1_u8", vec!["T3001"]),
        ("for i in 'a'..'z' { }; 1_u8", vec!["T3001"]),
        ("for i in \"a\"..\"b\" { }; 1_u8", vec!["T3001"]),
        ("for i in true..false { }; 1_u8", vec!["T3001"]),
        // The loop adds no effect. What it evaluates still counts.
        ("for i in 0..n { last = i + 1; }; 1_u8", vec!["E5001"]),
        ("for i in 0..n + 1 { }; 1_u8", vec!["E5001"]),
    ] {
        let source = format!(
            "module test; fn run(n: usize, b: u8) -> u8 !{{}} {{ var last = 0_usize; var small = 0_u8; var signed = 0_i32; {body} }}"
        );
        let checked = check_source(&source, CheckMode::Build);
        assert_eq!(checked.diagnostic_codes(), wanted, "{body}");
    }
    let generic = "module test; fn run<T>(a: T, b: T) -> u8 !{} { for i in a..b { }; 1_u8 }";
    let checked = check_source(generic, CheckMode::Build);
    assert_eq!(checked.diagnostic_codes(), ["T3001"]);
}

/// The errors of a function that has a value of each of these types.
fn codes_beside(body: &str) -> Vec<String> {
    let source = format!(
        "module test;
         fn make<T>() -> T !{{}} {{ loop {{}} }}
         fn must<T>(take value: Option<T>) -> T !{{panic}} {{
             match take value {{ Option::Some(v) => take v, Option::None => panic(\"none\"), }}
         }}
         fn run(n: usize, b: u8, i: i64, x: f32, k: u8, c: bool, o: Option<usize>) -> bool !{{panic}} {{ {body} }}"
    );
    let checked = check_source(&source, CheckMode::Build);
    checked
        .diagnostic_codes()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_plain_number_takes_the_type_of_the_value_beside_it() {
    // EXP-008 and Decision 0060. The comparison shows which type came out.
    for body in [
        "let v = if c { 0 } else { n }; v == n",
        "let v = if c { n } else { 0 }; v == n",
        "let v = if c { 1 } else if k == 2 { n } else { 2 }; v == n",
        "let v = if c { n } else if k == 2 { 1 } else { 2 }; v == n",
        "let v = if c { 1 } else { if k == 2 { 3 } else { (n) } }; v == n",
        "let v = if c { let w = 5_u8; assert(w > 1); 0 } else { n }; v == n",
        "let v = if c { -(2 + 1) } else { i }; v == i",
        "let v = if c { 0.5 } else { x }; v == x",
        "let v = if c { 0 } else { must(o) }; v == n",
        "let v = match k { 0 => 0, 1 => 3000000000, _ => n, }; v == n",
        "let v = match o { Option::None => 0, Option::Some(m) => m, }; v == n",
        "let v = match k { 0 => 0, 1 => panic(\"no\"), 2 if c => 5, _ => n, }; v == n",
        "let v = match k { 0 => panic(\"no\"), 1 => if c { 1 } else { 2 }, _ => n, }; v == n",
        "let v = match k { 0 => { let m = n; m }, 1 => 1, _ => 2, }; v == n",
        "let v = [0, n]; v[0] == n",
        "let v = [0, 1, n, 2]; v[0] == n",
        "let v = [if c { 0 } else { 1 }, match k { 0 => 1, _ => 2, }, n]; v[0] == n",
        // An operator or a range takes such a number from a branch as well.
        "(if c { 0 } else { 1 }) + n < 9",
        "for m in (if c { 0 } else { 1 })..n { assert(m < n); }; c",
        // These learn their type from the number before them, as they always did.
        "let v = match k { 0 => 0, _ => make(), }; v == 1_i32",
        "let v = match k { 0 => 0, _ => must(Option::None), }; v == 1_i32",
        "let v = [0, make()]; v[0] == 1_i32",
        "let v = [0.5, must(Option::None)]; v[0] == 1.5_f64",
        "0 < must(Option::None)",
        "0 < (loop { break make(); })",
        // Unless something else decides.
        "let v = match k { 0 => 0, 1 => make(), _ => n, }; v == n",
        "let v = [0, make(), n]; v[0] == n",
        // What a statement needs does not matter to the value after it.
        "let v = match k { 0 => 0, _ => { let w: u8 = make(); assert(w > 1); n }, }; v == n",
    ] {
        assert_eq!(codes_beside(body), [""; 0], "{body}");
    }
    for (body, wanted) in [
        // The number has to fit.
        ("let v = if c { 300 } else { b }; c", "T3002"),
        ("let v = match k { 0 => 300, _ => b, }; c", "T3002"),
        ("let v = match k { 0 => 300, 1 => 2, _ => b, }; c", "T3002"),
        ("let v = [300, b]; c", "T3002"),
        ("let v = if c { -1 } else { n }; c", "T3003"),
        // Numbers alone keep their default.
        ("let v = if c { 0 } else { 1 }; v == n", "T3003"),
        ("let v = match k { 0 => 0, _ => 1, }; v == n", "T3003"),
        ("let v = [0, 1]; v[0] == n", "T3003"),
        ("let v = if c { 0 } else { 0.5 }; c", "T3001"),
        // A value that has a type is never converted.
        ("let v = if c { 0_u8 } else { n }; c", "T3001"),
        ("let v = [0, n, b]; c", "T3003"),
        ("let v = match k { 0 => 0, 1 => n, _ => b, }; c", "T3003"),
        ("let v = if c { 0 } else { true }; c", "T3001"),
        ("let v = [0, true]; c", "T3001"),
        ("let v = match k { 0 => 0, _ => true, }; c", "T3001"),
        ("let v = if c { 0 }; c", "T3001"),
        // Only numbers do this. A tuple or an array is not one.
        ("let v = if c { (0, 1) } else { (n, n) }; c", "T3001"),
        ("let v = [[0, 1], [n, n]]; c", "T3003"),
        // A call that needs a type still does not get it from a later value.
        (
            "let v = match k { 0 => make(), 1 => 0, _ => n, }; c",
            "T3004",
        ),
        ("let v = [make(), 0, n]; c", "T3004"),
    ] {
        assert_eq!(codes_beside(body), [wanted], "{body}");
    }
    // Where a number stands makes no difference, also to the error.
    for number in [
        "0",
        "-3",
        "300",
        "1.5",
        "(2 + 2)",
        "if k == 1 { 4 } else { 5 }",
    ] {
        for value in ["n", "b", "i", "x", "must(o)"] {
            for (first, second) in [
                (
                    "let v = if c { A } else { B }; c",
                    "let v = if c { B } else { A }; c",
                ),
                ("let v = [A, B]; c", "let v = [B, A]; c"),
                (
                    "let v = match k { 0 => A, _ => B, }; c",
                    "let v = match k { 0 => B, _ => A, }; c",
                ),
            ] {
                let with =
                    |body: &str| codes_beside(&body.replace('A', number).replace('B', value));
                assert_eq!(with(first), with(second), "{number} and {value}: {first}");
            }
        }
    }
}

#[test]
fn a_break_value_has_the_type_that_its_loop_is_asked_for() {
    // EXP-005. `let v: usize = loop { break 0; };` was refused.
    for body in [
        "let v: usize = loop { break 0; }; v == n",
        "let v: usize = loop { if c { break 0; }; break n; }; v == n",
        "n == (loop { if c { break 0; } else { break 1; }; })",
        "let v: Option<u8> = loop { if c { break Option::None; }; break Option::Some(3); }; c",
        "let v: [u8; 2] = loop { break [1, 2]; }; v[0] == b",
        // Each loop has its own type. A `while` gives nothing.
        "let v: usize = loop { let w: u8 = loop { break 7; }; while c { break; }; assert(w > 1); break 1; }; v == n",
        "let v = loop { break 0; }; v == 1_i32",
    ] {
        assert_eq!(codes_beside(body), [""; 0], "{body}");
    }
    for (body, wanted) in [
        ("let v: u8 = loop { break 300; }; c", "T3002"),
        ("let v: u8 = loop { break n; }; c", "T3003"),
        (
            "let v: u8 = loop { if c { break true; }; break 1; }; c",
            "T3001",
        ),
        (
            "let v: u8 = loop { while c { break 1; }; break 1; }; c",
            "T3001",
        ),
        ("let v = loop { if c { break 0; }; break n; }; c", "T3001"),
    ] {
        assert_eq!(codes_beside(body), [wanted], "{body}");
    }
}

#[test]
fn a_plain_number_takes_the_type_of_the_other_side() {
    // OP-002 and Decision 0059.
    let codes = |body: &str| {
        let source = format!(
            "module test; const LIMIT: u8 = 9;
             fn same<T>(take value: T) -> T !{{}} {{ take value }}
             fn make<T>() -> T !{{}} {{ loop {{}} }}
             fn run(n: usize, b: u8, i: i64, w: u64, x: f32, t: text, c: bool, h: char) -> bool !{{panic}} {{ {body} }}"
        );
        check_source(&source, CheckMode::Build).diagnostic_codes()
    };
    for body in [
        "0 < n",
        "0 == n",
        "-1 < i",
        "0.5 < x",
        "-0.5 * x < 1.0",
        "3 & n == 1",
        "~0 & b == b",
        // Every plain number before the typed operand.
        "1 + 2 + n < 9",
        "2 * (1 + 1) < b",
        "1 << 3 | b == 9",
        "1 + 2 * n < 9",
        // Too large for the default type, but not for this one.
        "3000000000 < w",
        // The surrounding code still comes first.
        "let v: u8 = 1 + b; 0 < v",
        "let v = 1 + b; let u: u8 = v; 0 < u",
        "0 < LIMIT && 0 < same(b) && 0 < same(3)",
        // This call learns its type from the number.
        "0 < make()",
        "let k = 1 << b; let j: i32 = k; 0 < j",
        "0 < (if c { b } else { 2_u8 })",
    ] {
        assert_eq!(codes(body), [""; 0], "{body}");
    }
    for (body, wanted) in [
        ("300 < b", "T3002"),
        ("1e39 < x", "T3002"),
        ("-1 < n", "T3003"),
        ("0_u8 < n", "T3003"),
        ("b < n", "T3003"),
        ("0 < missing", "N2001"),
        ("1 + missing + n < 9", "N2001"),
    ] {
        assert_eq!(codes(body), [wanted], "{body}");
    }
    // Which side a number is on makes no difference, also to the error.
    for number in ["0", "-3", "300", "1.5", "(2 + 2)"] {
        for value in ["n", "b", "i", "w", "x", "LIMIT"] {
            let left = codes(&format!("{number} == {value}"));
            let right = codes(&format!("{value} == {number}"));
            assert_eq!(left, right, "{number} and {value}");
        }
        for value in ["t", "c", "h"] {
            assert_eq!(codes(&format!("{number} == {value}")).len(), 1);
            assert_eq!(codes(&format!("{value} == {number}")).len(), 1);
        }
    }
    for (constants, wanted) in [
        ("const A: u8 = 3; const B: bool = 0 < A;", vec![]),
        ("const A: u8 = 3; const B: bool = 1 + 2 + A == 6;", vec![]),
        ("const A: f32 = 3.0; const B: bool = 0.5 < A;", vec![]),
        ("const A: u8 = 3; const B: bool = 300 < A;", vec!["T3002"]),
        ("const A: u8 = 3; const B: bool = 0_u16 < A;", vec!["T3003"]),
    ] {
        let source = format!(
            "module test; {constants} fn run(n: usize) -> bool !{{panic}} requires 0 < n; {{ B }}"
        );
        let checked = check_source(&source, CheckMode::Build);
        assert_eq!(checked.diagnostic_codes(), wanted, "{constants}");
    }
}

#[test]
fn a_float_literal_needs_a_finite_value() {
    // LIT-004 and Decision 0056, item 5. Halfway from the largest f32 to 2^128
    // is 2^128 - 2^103, and from the largest f64 to 2^1024 it is 2^1024 - 2^970.
    // A literal exactly halfway rounds to the even side, which is infinite.
    for (ty, literal, fits) in [
        ("f32", "340282346638528859811704183484516925440.0", true),
        ("f32", "340282356779733661637539395458142568447.9", true),
        ("f32", "340282356779733661637539395458142568448.0", false),
        ("f32", "1e39", false),
        ("f32", "1e39_f32", false),
        ("f32", "1_0.0e3_8", false),
        ("f32", "1e-60", true),
        ("f64", "1e39", true),
        ("f64", "1.797693134862315807e308", true),
        ("f64", "1.797693134862315808e308", false),
        ("f64", "1e309_f64", false),
        ("f64", "1e-400", true),
        ("f64", "0.0", true),
    ] {
        let wanted = if fits { vec![] } else { vec!["T3002"] };
        for source in [
            format!("module test; fn run() -> {ty} !{{}} {{ {literal} }}"),
            format!("module test; fn run() -> {ty} !{{}} {{ -{literal} }}"),
            format!(
                "module test; const LIMIT: {ty} = {literal}; fn run() -> {ty} !{{}} {{ LIMIT }}"
            ),
            format!(
                "module test; fn run(x: {ty}) -> u8 !{{}} {{ match x {{ {literal} => 1_u8, _ => 2_u8, }} }}"
            ),
        ] {
            let checked = check_source(&source, CheckMode::Build);
            assert_eq!(checked.diagnostic_codes(), wanted, "{source}");
        }
    }
    // Only a literal is refused. Arithmetic keeps its IEEE answer.
    let source = "module test; const BIG: f64 = 1e308 * 10.0; fn run() -> f64 !{} { BIG * 1e308 }";
    assert!(check_source(source, CheckMode::Build).is_build_accepted());
}
