use anvl_elaborate::{ElaborationLimits, elaborate_checked_module};
use anvl_resolve::{ModuleInput, ResolveLimits, ResolvedGraph, resolve_graph};
use anvl_runtime::{
    DefinitionIndex, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome,
    ParameterMode, RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_semantic::{
    AccessTransition, BuildGraph, DigestDescriptor, HashContext, SemanticLimits, ValueCategory,
    materialize_checked_modules,
};
use anvl_spec::{EDITION, RULE_SET_HASH, SEMANTIC_CONFIGURATION_HASH};
use anvl_ssa::{
    LoweringParameter, LoweringSignature, Ownership, SsaInterpreter, SsaLimits, SsaType,
    lower_program,
};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, CheckedGraph, ConstConfig, Effect, PatternConfig, PrimitiveType,
    TypeLimits, check_modules,
};

const PROGRAM: &str = "module task; fn choose(flag: bool, x: u8, y: u8) -> u8 !{panic} { if flag { x + 1_u8 } else { y } } fn main() -> u8 !{panic} { let base = 41_u8; choose(true, base, 1_u8) }";

fn descriptor(domain: &str, qualified: &str) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        domain,
        "sha256",
        qualified.strip_prefix("sha256:").unwrap(),
    )
    .unwrap()
}

fn with_frontend<T>(
    source_text: &str,
    action: impl FnOnce(ModuleInput<'_>, &ResolvedGraph, &CheckedGraph, &BuildGraph) -> T,
) -> T {
    let source = SourceText::new(source_text.as_bytes());
    let lexed = lex(&source, LexLimits::new(65_536)).unwrap();
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(100_000, 100_000, 256, TreeLimits::new(65_536, 100_000, 256)),
    )
    .unwrap();
    let input = ModuleInput::new("pkg:m1f004", "task", &parsed);
    let inputs = [input];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(1, 64, 0, 100_000, 64, 65_536)).unwrap();
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 65_536).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    assert!(
        checked.is_build_accepted(),
        "frontend rejected {:?}: {source_text}",
        checked.diagnostic_codes()
    );
    let context = HashContext::new(
        EDITION,
        "anvl-semantic/1",
        descriptor("anvl-rule-set-v1", RULE_SET_HASH),
        descriptor(
            "anvl-semantic-configuration-v1",
            SEMANTIC_CONFIGURATION_HASH,
        ),
    )
    .unwrap();
    let semantic = materialize_checked_modules(
        &inputs,
        &resolved,
        &checked,
        context,
        SemanticLimits::new(
            64, 512, 2048, 65_536, 512, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512, 524_288,
        )
        .unwrap(),
        64,
        1,
    )
    .unwrap();
    action(input, &resolved, &checked, &semantic)
}

fn compile(source_text: &str) -> anvl_runtime::ExecutableGraph {
    with_frontend(source_text, |input, resolved, checked, semantic| {
        let entry = resolved.modules()[0].symbol("main").unwrap().id();
        elaborate_checked_module(
            input,
            resolved,
            checked,
            semantic,
            entry,
            TargetPointerWidth::W64,
            ElaborationLimits::new(64, 1024, 128),
        )
        .unwrap()
    })
}

#[test]
fn source_elaboration_assurance_exact_graph_and_result() {
    let graph = compile(PROGRAM);
    assert_eq!(graph.definitions().len(), 2);
    assert_eq!(graph.entry(), DefinitionIndex::new(1));
    assert!(
        graph.definitions()[0].parameters().iter().enumerate().all(
            |(ordinal, parameter)| parameter.mode() == ParameterMode::Read
                && parameter.binder().scope_ordinal() == 0
                && parameter.binder().binder_ordinal() == ordinal as u32
        )
    );
    let call = graph
        .nodes()
        .iter()
        .find_map(|node| match node.operation() {
            SemanticOp::Call {
                definition,
                arguments,
            } => Some((*definition, arguments)),
            _ => None,
        })
        .unwrap();
    assert_eq!(call.0, DefinitionIndex::new(0));
    assert_eq!(call.1.len(), 3);
    assert!(
        call.1
            .iter()
            .all(|argument| argument.mode() == ParameterMode::Read)
    );
    assert!(matches!(
        graph.nodes()[call.1[0].value().get() as usize].operation(),
        SemanticOp::Literal(RuntimeValue::Bool(true))
    ));
    assert!(matches!(
        graph.nodes()[call.1[1].value().get() as usize].operation(),
        SemanticOp::LocalRead { .. }
    ));
    assert!(graph.nodes().iter().all(|node| {
        node.facts().value_category() == ValueCategory::Value
            && node.facts().provenance_ordinal() == Some(node.subject().structural_ordinal())
            && node.facts().access()
                == match node.operation() {
                    SemanticOp::LocalRead { .. } => AccessTransition::Read,
                    SemanticOp::Let { .. } => AccessTransition::Initialize,
                    _ => AccessTransition::None,
                }
    }));
    let observation = Interpreter::new(
        &graph,
        MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
    )
    .run();
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 42,
        }))
    );
}

#[test]
fn source_elaboration_assurance_alpha_and_trivia_are_structural() {
    let baseline = compile(PROGRAM);
    let renamed = PROGRAM.replace("base", "seed");
    let with_trivia = renamed.replace("let seed", "/* ignored */ let seed");
    let variant = compile(&with_trivia);
    assert_eq!(baseline.schema(), variant.schema());
    assert_eq!(baseline.nodes(), variant.nodes());
    assert_eq!(baseline.definitions(), variant.definitions());
    assert_eq!(baseline.entry(), variant.entry());
    assert_eq!(
        baseline.target_pointer_width(),
        variant.target_pointer_width()
    );
    assert_eq!(baseline.runtime_nominals(), variant.runtime_nominals());
    assert_ne!(baseline.nominal_context(), variant.nominal_context());
}

#[test]
fn source_elaboration_assurance_distinct_scopes_branches_and_forward_calls() {
    let cases = [
        (
            "module task; fn main() -> u8 !{panic} { let outer = 1_u8; if true { let branch = 40_u8; branch + 2_u8 } else { outer } }",
            42,
        ),
        (
            "module task; fn main() -> u8 !{panic} { let outer = 1_u8; let y = if true { let branch = 40_u8; branch } else { 0_u8 }; outer + y }",
            41,
        ),
        (
            "module task; fn main() -> u8 !{panic} { subtract(9_u8, 4_u8) } fn subtract(x: u8, y: u8) -> u8 !{panic} { x - y }",
            5,
        ),
        (
            "module task; fn choose(flag: bool, x: u8, y: u8) -> u8 !{} { if flag { x } else { y } } fn main() -> u8 !{} { choose(false, 7_u8, 9_u8) }",
            9,
        ),
    ];
    for (source, expected) in cases {
        let graph = compile(source);
        let outcome = Interpreter::new(
            &graph,
            MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
        )
        .run();
        assert_eq!(
            outcome.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: expected,
            }))
        );
    }
}

#[test]
fn source_elaboration_assurance_runtime_and_checked_ssa_agree() {
    let graph = compile(PROGRAM);
    let language = |primitive| SsaType::Language(CanonicalType::Primitive(primitive));
    let choose = &graph.definitions()[0];
    let signatures = [
        (
            DefinitionIndex::new(0),
            LoweringSignature::new(
                choose
                    .parameters()
                    .iter()
                    .enumerate()
                    .map(|(index, parameter)| {
                        LoweringParameter::new(
                            parameter.binder().clone(),
                            language(if index == 0 {
                                PrimitiveType::Bool
                            } else {
                                PrimitiveType::U8
                            }),
                            Ownership::Copy,
                        )
                    }),
                language(PrimitiveType::U8),
                [Effect::Panic],
            ),
        ),
        (
            DefinitionIndex::new(1),
            LoweringSignature::new([], language(PrimitiveType::U8), [Effect::Panic]),
        ),
    ];
    let program = lower_program(
        &graph,
        signatures,
        SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65_536, 4096, 128).unwrap(),
    )
    .unwrap();
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let direct = Interpreter::new(&graph, input.clone())
        .run()
        .semantic_observation();
    let lowered = SsaInterpreter::new(&program, input).run();
    assert_eq!(direct, lowered);
}

#[test]
fn source_elaboration_rejects_a_semantic_graph_from_another_snapshot() {
    with_frontend(PROGRAM, |_, _, _, original_semantic| {
        // Even trivia changes require a fresh checked binding, although logical hashes agree.
        for changed in [
            PROGRAM.replace("41_u8", "40_u8"),
            format!("{PROGRAM} // new snapshot"),
        ] {
            with_frontend(&changed, |input, resolved, checked, _| {
                let entry = resolved.modules()[0].symbol("main").unwrap().id();
                assert!(
                    matches!(
                        elaborate_checked_module(
                            input,
                            resolved,
                            checked,
                            original_semantic,
                            entry,
                            TargetPointerWidth::W64,
                            ElaborationLimits::new(64, 1024, 128)
                        ),
                        Err(anvl_elaborate::ElaborationError::InvalidInput)
                    ),
                    "a stale semantic snapshot must not authorize changed source"
                );
            });
        }
    });
}

#[test]
fn source_elaboration_rejects_a_target_different_from_checked_facts() {
    with_frontend(PROGRAM, |input, resolved, checked, semantic| {
        let entry = resolved.modules()[0].symbol("main").unwrap().id();
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let result = elaborate_checked_module(
                input,
                resolved,
                checked,
                semantic,
                entry,
                target,
                ElaborationLimits::new(64, 1024, 128),
            );
            if target == TargetPointerWidth::W64 {
                assert!(result.is_ok());
            } else {
                assert!(
                    matches!(result, Err(anvl_elaborate::ElaborationError::InvalidInput)),
                    "W64 checked facts must not authorize W32 elaboration"
                );
            }
        }
    });
}

#[test]
fn source_elaboration_assurance_excluded_forms_and_limits_fail_closed() {
    let excluded = [
        "module task; fn main() -> u8 !{} { let (x, y,) = (1_u8, 2_u8,); 1_u8 }",
        "module task; fn main() -> u8 !{} { return 1_u8; }",
        // Decision 0048 shifts now have positive execution cases in authority_clarifications.
        // DELIVERY-002 covers lazy booleans positively; unary lowering stays closed.
        "module task; fn main() -> bool !{} { !true }",
        "module task; fn main() -> (u8, u8,) !{} { (1_u8, 2_u8,) }",
        "module task; fn main() -> u8 !{panic} requires true; { 1_u8 }",
        "module task; fn main(take value: u8) -> u8 !{} { take value }",
        "module task; fn main<T>(take value: T) -> T !{} { take value }",
    ];
    for source in excluded {
        with_frontend(source, |input, resolved, checked, semantic| {
            let entry = resolved.modules()[0].symbol("main").unwrap().id();
            assert!(
                elaborate_checked_module(
                    input,
                    resolved,
                    checked,
                    semantic,
                    entry,
                    TargetPointerWidth::W64,
                    ElaborationLimits::new(64, 1024, 128),
                )
                .is_err(),
                "excluded source was elaborated: {source}"
            );
        });
    }
    with_frontend(PROGRAM, |input, resolved, checked, semantic| {
        let entry = resolved.modules()[0].symbol("main").unwrap().id();
        for limits in [
            ElaborationLimits::new(1, 1024, 128),
            ElaborationLimits::new(64, 1, 128),
            ElaborationLimits::new(64, 1024, 1),
        ] {
            assert!(
                elaborate_checked_module(
                    input,
                    resolved,
                    checked,
                    semantic,
                    entry,
                    TargetPointerWidth::W64,
                    limits,
                )
                .is_err()
            );
        }

        let changed_text = PROGRAM.replace("41_u8", "40_u8");
        let changed_source = SourceText::new(changed_text.as_bytes());
        let changed_lexed = lex(&changed_source, LexLimits::new(65_536)).unwrap();
        let changed_parsed = parse(
            &changed_source,
            &changed_lexed,
            ParseLimits::new(100_000, 100_000, 256, TreeLimits::new(65_536, 100_000, 256)),
        )
        .unwrap();
        assert!(
            elaborate_checked_module(
                ModuleInput::new("pkg:m1f004", "task", &changed_parsed),
                resolved,
                checked,
                semantic,
                entry,
                TargetPointerWidth::W64,
                ElaborationLimits::new(64, 1024, 128),
            )
            .is_err()
        );
    });
}
