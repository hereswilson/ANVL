//! Checked-signature low-level allocation fixture, NOT source allocation lowering.
use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, EXECUTABLE_GRAPH_SCHEMA,
    ExecutableDefinition, ExecutableGraphBuilder, ExecutableNodeFacts, Interpreter, MachineInput,
    MachineLimits, Outcome, ResourceAbort, RuntimeValue, SemanticOp, StructurallyValidatedOutput,
    TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AccessTransition, AdmissionBudget, AdmissionLimits, ValueCategory};
use anvl_ssa::{
    LoweringParameter, LoweringSignature, Ownership, SsaInterpreter, SsaLimits, SsaType,
    lower_program,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};

fn budget(nodes: usize) -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(nodes, 10000, 128).unwrap())
}
fn checked_context(
    target: TargetPointerWidth,
) -> (
    std::sync::Arc<anvl_semantic::CheckedNominalContext>,
    anvl_semantic::DigestDescriptor,
) {
    use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
    use anvl_semantic::{
        DigestDescriptor, HashContext, SemanticLimits, materialize_checked_modules,
    };
    use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
    use anvl_type::{CheckMode, ConstConfig, PatternConfig, TypeLimits, check_modules};
    let source = SourceText::new(
        b"module main; fn main(inout flag: bool) -> text !{alloc} { \"x\" }".to_vec(),
    );
    let lexical = lex(&source, LexLimits::new(65536)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(100000, 100000, 256, TreeLimits::new(65536, 100000, 256)),
    )
    .unwrap();
    assert!(parsed.is_build_accepted());
    let inputs = [ModuleInput::new("pkg:abort-test", "main", &parsed)];
    let resolved = resolve_graph(&inputs, ResolveLimits::new(1, 64, 0, 100000, 64, 65536)).unwrap();
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(128, 100000, 1024, 4096, 128, 4096, 65536).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(u16::from(target.bits())).unwrap(),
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
    let authority = HashContext::new(
        anvl_spec::EDITION,
        "anvl-semantic/1",
        digest("anvl-rule-set-v1", anvl_spec::RULE_SET_HASH),
        digest(
            "anvl-semantic-configuration-v1",
            anvl_spec::SEMANTIC_CONFIGURATION_HASH,
        ),
    )
    .unwrap();
    let graph = materialize_checked_modules(
        &inputs,
        &resolved,
        &checked,
        authority,
        SemanticLimits::new(
            64, 512, 2048, 65536, 512, 2048, 64, 2048, 262144, 262144, 128, 128, 512, 524288,
        )
        .unwrap(),
        u16::from(target.bits()),
        1,
    )
    .unwrap();
    let subject = graph
        .subject(resolved.modules()[0].symbol("main").unwrap().id())
        .unwrap()
        .clone();
    (graph.nominal_context().unwrap(), subject)
}
#[test]
fn denied_text_allocation_executes_abort_then_preserves_output_evidence() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for operation in [
            AllocationOperation::TextClone,
            AllocationOperation::TextConcat,
        ] {
            let (context, subject) = checked_context(target);
            let parameters = vec![anvl_runtime::Parameter::new(
                anvl_runtime::BinderId::new(subject.clone(), 0, 0),
                anvl_runtime::ParameterMode::Inout,
            )];
            let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
                .target_pointer_width(target)
                .nominal_context(context.clone());
            let facts = |effects, ordinal| {
                ExecutableNodeFacts::new(
                    CanonicalType::Primitive(PrimitiveType::Text),
                    effects,
                    ValueCategory::Value,
                    AccessTransition::None,
                    ordinal,
                )
            };
            let text = builder
                .add_typed_node(
                    subject.clone(),
                    facts(vec![], 0),
                    SemanticOp::Literal(RuntimeValue::Text("x".into())),
                )
                .unwrap();
            let mut arguments = vec![text];
            if operation == AllocationOperation::TextConcat {
                arguments.push(
                    builder
                        .add_typed_node(
                            subject.clone(),
                            facts(vec![], 1),
                            SemanticOp::Literal(RuntimeValue::Text("y".into())),
                        )
                        .unwrap(),
                );
            }
            let body = builder
                .add_typed_node(
                    subject.clone(),
                    facts(vec![Effect::Alloc], 2),
                    SemanticOp::Allocate {
                        operation,
                        arguments: arguments.into_boxed_slice(),
                    },
                )
                .unwrap();
            let entry = builder
                .add_definition(ExecutableDefinition::new(
                    subject.clone(),
                    parameters.clone(),
                    body,
                ))
                .unwrap();
            let graph = builder.finish(entry).unwrap();
            let signature = LoweringSignature::new(
                parameters.iter().map(|p| {
                    LoweringParameter::new(
                        p.binder().clone(),
                        SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool)),
                        Ownership::Copy,
                    )
                    .with_mode(p.mode())
                }),
                SsaType::Language(CanonicalType::Primitive(PrimitiveType::Text)),
                [Effect::Alloc],
            );
            let program = lower_program(
                &graph,
                [(entry, signature)],
                SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65536, 4096, 128).unwrap(),
            )
            .unwrap()
            .admit(&mut budget(100000))
            .unwrap();
            for response in [AllocationResponse::Success, AllocationResponse::Failure] {
                let transcript = AllocationTranscriptEntry::new(
                    0,
                    operation,
                    if operation == AllocationOperation::TextClone {
                        1
                    } else {
                        2
                    },
                    response,
                );
                let input = || {
                    let value = ValidatedValue::from_untyped(
                        RuntimeValue::Bool(true),
                        CanonicalType::Primitive(PrimitiveType::Bool),
                        context.clone(),
                        target,
                        &mut budget(1000),
                    )
                    .unwrap();
                    MachineInput::from_typed(
                        vec![value],
                        [transcript.clone()],
                        [],
                        MachineLimits::generous(),
                        context.clone(),
                        &subject,
                        target,
                        &mut budget(10000),
                    )
                    .unwrap()
                };
                let reference = Interpreter::new_with_admitted_input(&graph, input())
                    .unwrap()
                    .run()
                    .into_semantic_observation();
                let expected = match response {
                    AllocationResponse::Failure => {
                        Outcome::ResourceAbort(ResourceAbort::OutOfMemory)
                    }
                    AllocationResponse::Success => Outcome::Return(RuntimeValue::Text(
                        if operation == AllocationOperation::TextClone {
                            "x"
                        } else {
                            "xy"
                        }
                        .into(),
                    )),
                };
                assert_eq!(reference.outcome(), Some(&expected));
                assert_eq!(
                    reference.allocation_events(),
                    std::slice::from_ref(&transcript)
                );
                assert_eq!(reference.inout_outputs(), &[RuntimeValue::Bool(true)]);
                let StructurallyValidatedOutput::Complete(typed) =
                    SsaInterpreter::new_with_admitted_input(&program, input())
                        .unwrap()
                        .run_with_typed_output(&mut budget(10000))
                        .unwrap()
                        .into_output()
                else {
                    panic!()
                };
                assert_eq!(
                    typed.returned().is_some(),
                    response == AllocationResponse::Success
                );
                assert_eq!(typed.into_observation(), reference);
                let StructurallyValidatedOutput::Complete(typed) = reference
                    .clone()
                    .validate_structure(context.clone(), &subject, target, &mut budget(10000))
                    .unwrap()
                else {
                    panic!()
                };
                assert_eq!(typed.into_observation(), reference);
                let failure = reference
                    .clone()
                    .validate_structure(context.clone(), &subject, target, &mut budget(1))
                    .unwrap_err();
                assert_eq!(failure.observation, reference);
                let Err(anvl_ssa::TypedExecutionError::AfterExecution(failure)) =
                    SsaInterpreter::new_with_admitted_input(&program, input())
                        .unwrap()
                        .run_with_typed_output(&mut budget(1))
                else {
                    panic!("expected output failure after actual allocation denial")
                };
                assert_eq!(failure.observation, reference);
                // Explicit independent executions for comparison, never automatic error retry.
            }
        }
    }
}
