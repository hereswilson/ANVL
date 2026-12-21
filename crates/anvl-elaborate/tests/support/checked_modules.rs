//! Checked module test support. Each test target owns its inputs and budgets.
use anvl_elaborate::CompilationLimits;
use anvl_resolve::{
    ModuleInput, ResolveLimits, ResolvedGraph, TrustedLogStream, resolve_graph,
    resolve_graph_with_log_stream,
};
use anvl_runtime::{
    DefinitionIndex, ExecutableGraph, Interpreter, MachineInput, MachineLimits, RuntimeValue,
    SemanticObservation, ValidatedValue,
};
use anvl_semantic::{
    AdmissionBudget, BuildGraph, DigestDescriptor, HashContext, materialize_checked_modules,
};
use anvl_ssa::{
    LoweringParameter, LoweringSignature, Ownership, SsaInterpreter, SsaType, VerifiedProgram,
    lower_program,
};
use anvl_syntax::{LexLimits, ParseLimits, Parsed, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, CheckedGraph, ConstConfig, PatternConfig, check_modules,
};

pub(super) fn parsed(bytes: &[u8]) -> Parsed {
    let source = SourceText::new(bytes);
    let tokens = lex(&source, LexLimits::new(4096)).unwrap();
    let parsed = parse(
        &source,
        &tokens,
        ParseLimits::new(4096, 4096, 128, TreeLimits::new(4096, 4096, 128)),
    )
    .unwrap();
    assert!(parsed.is_build_accepted());
    parsed
}

pub(super) fn frontend(
    inputs: &[ModuleInput<'_>],
    profile: Option<&TrustedLogStream>,
    width: u16,
) -> (ResolvedGraph, CheckedGraph, BuildGraph) {
    let limits = CompilationLimits::default();
    let resolution = ResolveLimits::new(4, 64, 64, 100_000, 64, 65_536);
    let resolved = if let Some(profile) = profile {
        resolve_graph_with_log_stream(inputs, resolution, profile)
    } else {
        resolve_graph(inputs, resolution)
    }
    .unwrap();
    assert!(resolved.is_build_accepted());
    let checked = check_modules(
        inputs,
        &resolved,
        limits.type_check,
        CheckMode::Build,
        ConstConfig::core0(width).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let digest = |domain, hash: &str| {
        DigestDescriptor::parse(
            "anvl-digest/1",
            domain,
            "sha256",
            hash.strip_prefix("sha256:").unwrap(),
        )
        .unwrap()
    };
    let context = HashContext::new(
        anvl_spec::EDITION,
        "anvl-semantic/1",
        digest("anvl-rule-set-v1", anvl_spec::RULE_SET_HASH),
        digest(
            "anvl-semantic-configuration-v1",
            anvl_spec::SEMANTIC_CONFIGURATION_HASH,
        ),
    )
    .unwrap();
    let semantic = materialize_checked_modules(
        inputs,
        &resolved,
        &checked,
        context,
        limits.semantic,
        width,
        1,
    )
    .unwrap();
    (resolved, checked, semantic)
}

pub(super) fn lower(graph: &ExecutableGraph, budget: &mut AdmissionBudget) -> VerifiedProgram {
    let context = graph.nominal_context().unwrap();
    let signatures = graph
        .definitions()
        .iter()
        .enumerate()
        .map(|(i, definition)| {
            let CanonicalType::Function {
                parameters,
                result,
                effects,
            } = context.function_type(definition.subject()).unwrap()
            else {
                panic!("expected a checked function")
            };
            let copy = context
                .function_parameter_copy(definition.subject())
                .unwrap();
            assert_eq!(parameters.len(), definition.parameters().len());
            assert_eq!(parameters.len(), copy.len());
            let args = definition
                .parameters()
                .iter()
                .zip(parameters)
                .zip(copy)
                .map(|((runtime, checked), copy)| {
                    LoweringParameter::new(
                        runtime.binder().clone(),
                        SsaType::Language(checked.ty.clone()),
                        if *copy {
                            Ownership::Copy
                        } else {
                            Ownership::Affine
                        },
                    )
                    .with_mode(runtime.mode())
                });
            (
                DefinitionIndex::new(i as u32),
                LoweringSignature::new(
                    args,
                    SsaType::Language((**result).clone()),
                    effects.iter().copied(),
                ),
            )
        });
    lower_program(graph, signatures, CompilationLimits::default().ssa)
        .unwrap()
        .admit(budget)
        .unwrap()
}

pub(super) fn observe(
    graph: &ExecutableGraph,
    program: &VerifiedProgram,
    arguments: impl IntoIterator<Item = (RuntimeValue, CanonicalType)>,
    budget: &mut AdmissionBudget,
    case: impl std::fmt::Display,
) -> SemanticObservation {
    let target = graph.target_pointer_width();
    let context = program.nominal_context().unwrap();
    let typed = arguments
        .into_iter()
        .map(|(value, ty)| {
            ValidatedValue::from_untyped(value, ty, context.clone(), target, budget).unwrap()
        })
        .collect();
    let input = MachineInput::from_typed(
        typed,
        [],
        [],
        MachineLimits::generous(),
        context,
        program.entry(),
        target,
        budget,
    )
    .unwrap();
    let reference = Interpreter::new_with_admitted_input(graph, input.clone())
        .unwrap()
        .run()
        .semantic_observation();
    let ssa = SsaInterpreter::new_with_admitted_input(program, input)
        .unwrap()
        .run();
    assert_eq!(reference, ssa, "{case}");
    assert!(reference.complete(), "{target:?}: {reference:?}");
    assert!(reference.host_events().is_empty());
    reference
}
