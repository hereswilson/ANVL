//! Checked-layer structural fixtures; no claim these generic enum functions execute.
use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, HostEvent, HostResponse,
    HostTranscriptEntry, IntegerWidth, MachineInput, MachineLimits, Outcome, OutputValidationError,
    RuntimeValue, SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth,
    TypedInputError, TypedOutcome,
};
use anvl_semantic::{
    AdmissionBudget, AdmissionError, AdmissionLimits, BuildGraph, DigestDescriptor, HashContext,
    SemanticLimits, materialize_checked_modules,
};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{CheckMode, ConstConfig, PatternConfig, TypeLimits, check_modules};

fn budget(nodes: usize) -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(nodes, 10_000, 128).unwrap())
}
fn catalog(target: TargetPointerWidth, comment: &str) -> (BuildGraph, Vec<String>) {
    let text = format!(
        "module main; {comment}
        struct Phantom<T> {{ flag: bool, }}
        enum Packet<T> {{ One(T), Empty, }}
        fn produce(inout x: Phantom<u8>) -> Phantom<u8> !{{}} {{ x }}
        fn accept(x: Phantom<u8>) -> bool !{{}} {{ x.flag }}
        fn wrong(x: Phantom<bool>) -> bool !{{}} {{ x.flag }}
        fn packet(x: Packet<u8>) -> Packet<u8> !{{}} {{ x }}"
    );
    let source = SourceText::new(text.into_bytes());
    let lexical = lex(&source, LexLimits::new(65536)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(100000, 100000, 256, TreeLimits::new(65536, 100000, 256)),
    )
    .unwrap();
    assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
    let inputs = [ModuleInput::new("pkg:output-test", "main", &parsed)];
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
    let symbols = ["Phantom", "Packet", "produce", "accept", "wrong", "packet"]
        .into_iter()
        .map(|name| resolved.modules()[0].symbol(name).unwrap().id().into())
        .collect();
    (graph, symbols)
}
fn record(graph: &BuildGraph, symbol: &str) -> RuntimeValue {
    RuntimeValue::Record {
        definition: graph.subject(symbol).unwrap().clone(),
        fields: Box::new([RuntimeValue::Bool(true)]),
    }
}
fn observation(returned: RuntimeValue, inout: Vec<RuntimeValue>) -> SemanticObservation {
    let transcript = HostTranscriptEntry::new(
        0,
        "fixture.write",
        "write",
        [RuntimeValue::Bool(true)],
        HostResponse::Value(RuntimeValue::Unit),
    );
    SemanticObservation::new(
        true,
        Some(Outcome::Return(returned)),
        None,
        None,
        [HostEvent::new(
            transcript.request().clone(),
            RuntimeValue::Unit,
        )],
        [AllocationTranscriptEntry::new(
            0,
            AllocationOperation::TryBox,
            1,
            AllocationResponse::Success,
        )],
        inout,
    )
}

#[test]
fn phantom_output_witness_survives_consuming_handoff_and_rejects_retyping() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, names) = catalog(target, "");
        let context = graph.nominal_context().unwrap();
        let raw = observation(record(&graph, &names[0]), vec![record(&graph, &names[0])]);
        let StructurallyValidatedOutput::Complete(typed) = raw
            .validate_structure(
                context.clone(),
                graph.subject(&names[2]).unwrap(),
                target,
                &mut budget(10000),
            )
            .unwrap()
        else {
            panic!()
        };
        let parts = typed.into_parts();
        assert_eq!(parts.host_events.len(), 1);
        assert_eq!(parts.allocation_events.len(), 1);
        let TypedOutcome::Return(value) = parts.outcome else {
            panic!()
        };
        assert_eq!(value.root_type(), parts.inout[0].root_type());
        let failure = MachineInput::from_typed_preserving(
            vec![value],
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            graph.subject(&names[4]).unwrap(),
            target,
            &mut budget(10000),
        )
        .unwrap_err();
        assert_eq!(
            failure.reason,
            TypedInputError::Admission(AdmissionError::TypeMismatch)
        );
        assert_eq!(failure.arguments[0].payload(), &record(&graph, &names[0]));
        let (stale, other_names) = catalog(target, "/* another exact snapshot */");
        let failure = MachineInput::from_typed_preserving(
            failure.arguments,
            [],
            [],
            MachineLimits::generous(),
            stale.nominal_context().unwrap(),
            stale.subject(&other_names[3]).unwrap(),
            target,
            &mut budget(1),
        )
        .unwrap_err();
        assert_eq!(
            failure.reason,
            TypedInputError::Admission(AdmissionError::ContextMismatch)
        );
        let input = MachineInput::from_typed_preserving(
            failure.arguments,
            [],
            [],
            MachineLimits::generous(),
            context,
            graph.subject(&names[3]).unwrap(),
            target,
            &mut budget(10000),
        )
        .unwrap();
        assert_eq!(input.arguments(), &[record(&graph, &names[0])]);
        // Handoff preparation only: this test does not execute the generic function.
    }
}

#[test]
fn malformed_nominal_outputs_and_late_limits_preserve_original_events() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, names) = catalog(target, "");
        let context = graph.nominal_context().unwrap();
        let good = || observation(record(&graph, &names[0]), vec![record(&graph, &names[0])]);
        let minimum = (1..1000)
            .find(|nodes| {
                good()
                    .validate_structure(
                        context.clone(),
                        graph.subject(&names[2]).unwrap(),
                        target,
                        &mut budget(*nodes),
                    )
                    .is_ok()
            })
            .unwrap();
        let raw = good();
        let expected = raw.clone(); // test oracle only, never production preservation
        let failure = raw
            .validate_structure(
                context.clone(),
                graph.subject(&names[2]).unwrap(),
                target,
                &mut budget(minimum - 1),
            )
            .unwrap_err();
        assert!(matches!(
            failure.reason,
            OutputValidationError::Admission(AdmissionError::Limit(_))
        ));
        assert_eq!(failure.observation, expected);
        let bad = RuntimeValue::Record {
            definition: graph.subject(&names[0]).unwrap().clone(),
            fields: Box::new([RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 1,
            }]),
        };
        let raw = observation(record(&graph, &names[0]), vec![bad]);
        let expected = raw.clone();
        let failure = raw
            .validate_structure(
                context,
                graph.subject(&names[2]).unwrap(),
                target,
                &mut budget(10000),
            )
            .unwrap_err();
        assert_eq!(
            failure.reason,
            OutputValidationError::Admission(AdmissionError::TypeMismatch)
        );
        assert_eq!(failure.observation, expected);
    }
}

#[test]
fn variant_result_requires_exact_ordinal_and_generic_payload() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, names) = catalog(target, "");
        for (variant, payload, accepted) in [
            (
                0,
                Some(Box::new(RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 7,
                })),
                true,
            ),
            (1, None, true),
            (2, None, false),
            (0, Some(Box::new(RuntimeValue::Bool(true))), false),
        ] {
            let raw = observation(
                RuntimeValue::Variant {
                    definition: graph.subject(&names[1]).unwrap().clone(),
                    variant_ordinal: variant,
                    payload,
                },
                vec![],
            );
            let result = raw.validate_structure(
                graph.nominal_context().unwrap(),
                graph.subject(&names[5]).unwrap(),
                target,
                &mut budget(10000),
            );
            assert_eq!(result.is_ok(), accepted);
        }
    }
}
