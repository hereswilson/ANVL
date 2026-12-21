//! Validation of published profile assets, NOT execution of external functions.
//! Independent shapes follow accepted Decision0046; no dummy function bodies.
use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_runtime::{IntegerWidth, RuntimeValue, TargetPointerWidth, ValidatedValue};
use anvl_semantic::{
    AdmissionBudget, AdmissionError, AdmissionLimits, BuildGraph, DigestDescriptor, HashContext,
    SemanticLimits, materialize_checked_modules,
};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, CheckedDeclarationPayload as Payload,
    CheckedDeclarationShape as Shape, ConstConfig, PatternConfig, PrimitiveType, TypeLimits,
    check_modules,
};
use std::collections::BTreeMap;

const TYPES: &str = include_str!("../../../examples/log-analysis/log-stream-0.1/types.anvl");
const PACKAGE: &str = "pkg:anvl-log-stream-0.1";

fn nominal(symbol: &str) -> CanonicalType {
    CanonicalType::Nominal {
        symbol: symbol.into(),
        arguments: Box::new([]),
    }
}
fn primitive(ty: PrimitiveType) -> CanonicalType {
    CanonicalType::Primitive(ty)
}
fn tuple(types: Vec<CanonicalType>) -> Payload {
    Payload::Tuple(types.into_boxed_slice())
}

fn catalog(
    source: &str,
    target: TargetPointerWidth,
    assert_contract: bool,
) -> (BuildGraph, BTreeMap<String, String>) {
    let source = SourceText::new(source.as_bytes().to_vec());
    let lexical = lex(&source, LexLimits::new(65536)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(100000, 100000, 256, TreeLimits::new(65536, 100000, 256)),
    )
    .unwrap();
    assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
    let consumer = SourceText::new(b"module main; use log_stream::ReadResult as Read; fn identity(value: Read) -> Read { value }".to_vec());
    let lexed_consumer = lex(&consumer, LexLimits::new(65536)).unwrap();
    let parsed_consumer = parse(
        &consumer,
        &lexed_consumer,
        ParseLimits::new(100000, 100000, 256, TreeLimits::new(65536, 100000, 256)),
    )
    .unwrap();
    assert!(parsed_consumer.is_build_accepted());
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &parsed),
        ModuleInput::new("pkg:cli", "main", &parsed_consumer),
    ];
    let resolved = resolve_graph(&inputs, ResolveLimits::new(2, 64, 8, 100000, 64, 65536)).unwrap();
    assert!(resolved.is_build_accepted(), "{:?}", resolved.diagnostics());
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
    let module = resolved.module(PACKAGE, "log_stream").unwrap();
    assert_eq!(module.symbols().len(), 4);
    let names = ["IoFailure", "ReadResult", "WriteResult", "FlushResult"];
    let ids: BTreeMap<String, String> = names
        .into_iter()
        .map(|name| {
            let symbol = module.symbol(name).unwrap();
            assert!(symbol.is_public());
            (name.into(), symbol.id().into())
        })
        .collect();
    let app = resolved.module("pkg:cli", "main").unwrap();
    assert_eq!(app.binding("Read").unwrap().target_id(), ids["ReadResult"]);
    let CanonicalType::Function {
        parameters,
        result,
        effects,
    } = checked
        .declaration(app.symbol("identity").unwrap().id())
        .unwrap()
        .ty()
        .unwrap()
    else {
        panic!("function type")
    };
    assert_eq!(parameters.len(), 1);
    assert_eq!(parameters[0].ty, nominal(&ids["ReadResult"]));
    assert_eq!(**result, nominal(&ids["ReadResult"]));
    assert!(effects.is_empty());
    if assert_contract {
        let expected = [
            (
                "IoFailure",
                vec![
                    ("Interrupted", Payload::Unit),
                    ("Unavailable", Payload::Unit),
                    ("Failed", Payload::Unit),
                ],
            ),
            (
                "ReadResult",
                vec![
                    (
                        "Data",
                        tuple(vec![
                            primitive(PrimitiveType::U32),
                            CanonicalType::Array {
                                element: Box::new(primitive(PrimitiveType::U8)),
                                length: 4096,
                            },
                        ]),
                    ),
                    ("End", Payload::Unit),
                    ("Failed", tuple(vec![nominal(&ids["IoFailure"])])),
                ],
            ),
            (
                "WriteResult",
                vec![
                    ("Accepted", tuple(vec![primitive(PrimitiveType::U32)])),
                    ("Failed", tuple(vec![nominal(&ids["IoFailure"])])),
                ],
            ),
            (
                "FlushResult",
                vec![
                    ("Done", Payload::Unit),
                    ("Failed", tuple(vec![nominal(&ids["IoFailure"])])),
                ],
            ),
        ];
        for (name, variants) in expected {
            let shape = Shape::Enum(
                variants
                    .into_iter()
                    .map(|(name, payload)| (name.into(), payload))
                    .collect(),
            );
            assert_eq!(
                checked.nominal_declaration(&ids[name]),
                Some((0, shape)),
                "binding shape {name}"
            );
        }
    }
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
    (graph, ids)
}

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100000, 10000, 32).unwrap())
}

fn variant(
    graph: &BuildGraph,
    ids: &BTreeMap<String, String>,
    name: &str,
    ordinal: u32,
    fields: Option<Vec<RuntimeValue>>,
) -> RuntimeValue {
    RuntimeValue::Variant {
        definition: graph.subject(&ids[name]).unwrap().clone(),
        variant_ordinal: ordinal,
        // Decision0047: a unary tuple variant stores its one value directly.
        // Empty/multiple tuple fields are packed; this is not a source ABI.
        payload: fields.map(|mut fields| {
            Box::new(if fields.len() == 1 {
                fields.pop().unwrap()
            } else {
                RuntimeValue::Tuple(fields.into_boxed_slice())
            })
        }),
    }
}
fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}
fn bytes(length: usize, fill: u128) -> RuntimeValue {
    RuntimeValue::Array(vec![unsigned(IntegerWidth::W8, fill); length].into_boxed_slice())
}
fn admit(
    graph: &BuildGraph,
    ids: &BTreeMap<String, String>,
    name: &str,
    value: RuntimeValue,
    target: TargetPointerWidth,
) -> Result<(), AdmissionError> {
    ValidatedValue::from_untyped(
        value,
        nominal(&ids[name]),
        graph.nominal_context().unwrap(),
        target,
        &mut budget(),
    )
    .map(|_| ())
}

#[test]
fn exact_types_and_import_aliases_are_checked_on_both_widths() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, ids) = catalog(TYPES, target, true);
        for name in ["IoFailure", "ReadResult", "WriteResult", "FlushResult"] {
            assert_eq!(
                graph.nominal_context().unwrap().is_copy_type_at_depth(
                    &nominal(&ids[name]),
                    u16::from(target.bits()),
                    &mut budget(),
                    1
                ),
                Ok(true)
            );
        }
    }
}

#[test]
fn all_result_forms_have_literal_typed_value_witnesses() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, ids) = catalog(TYPES, target, true);
        for (name, ordinal) in [("ReadResult", 1), ("FlushResult", 0)] {
            assert_eq!(
                admit(
                    &graph,
                    &ids,
                    name,
                    variant(&graph, &ids, name, ordinal, None),
                    target
                ),
                Ok(())
            );
        }
        assert_eq!(
            admit(
                &graph,
                &ids,
                "ReadResult",
                variant(
                    &graph,
                    &ids,
                    "ReadResult",
                    0,
                    Some(vec![unsigned(IntegerWidth::W32, 4096), bytes(4096, 7)])
                ),
                target
            ),
            Ok(())
        );
        assert_eq!(
            admit(
                &graph,
                &ids,
                "WriteResult",
                variant(
                    &graph,
                    &ids,
                    "WriteResult",
                    0,
                    Some(vec![unsigned(IntegerWidth::W32, 1)])
                ),
                target
            ),
            Ok(())
        );
        for error in 0..3 {
            let failure = variant(&graph, &ids, "IoFailure", error, None);
            assert_eq!(
                admit(&graph, &ids, "IoFailure", failure.clone(), target),
                Ok(())
            );
            for (name, ordinal) in [("ReadResult", 2), ("WriteResult", 1), ("FlushResult", 1)] {
                assert_eq!(
                    admit(
                        &graph,
                        &ids,
                        name,
                        variant(&graph, &ids, name, ordinal, Some(vec![failure.clone()])),
                        target
                    ),
                    Ok(())
                );
            }
        }
    }
}

#[test]
fn byte_arrays_preserve_admission_charges_and_error_order() {
    use anvl_semantic::AdmissionError::{ContextMismatch, Limit, TypeMismatch};
    use anvl_semantic::AdmissionLimit::{Depth, Nodes};

    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, ids) = catalog(TYPES, target, true);
        let context = graph.nominal_context().unwrap();
        let array = |length| CanonicalType::Array {
            element: Box::new(primitive(PrimitiveType::U8)),
            length,
        };
        let check = |value: &RuntimeValue, length, nodes, depth, width| {
            let mut fuel = AdmissionBudget::new(AdmissionLimits::new(nodes, 1, depth).unwrap());
            let result =
                ValidatedValue::validate_untyped(value, &array(length), &context, width, &mut fuel);
            (result, fuel.nodes_used())
        };

        // Two type nodes and the array value, then a type and value per byte.
        let valid = bytes(3, 255);
        assert_eq!(check(&valid, 3, 9, 2, target), (Ok(()), 9));
        assert_eq!(check(&valid, 3, 8, 2, target), (Err(Limit(Nodes)), 8));
        assert_eq!(check(&valid, 3, 9, 1, target), (Err(Limit(Depth)), 1));
        assert_eq!(check(&valid, 2, 9, 2, target), (Err(TypeMismatch), 3));
        assert_eq!(check(&bytes(0, 0), 0, 3, 2, target), (Ok(()), 3));
        let other = match target {
            TargetPointerWidth::W32 => TargetPointerWidth::W64,
            TargetPointerWidth::W64 => TargetPointerWidth::W32,
        };
        assert_eq!(check(&valid, 3, 9, 2, other), (Err(ContextMismatch), 0));

        let byte = |n| unsigned(IntegerWidth::W8, n);
        let late = |last| RuntimeValue::Array(vec![byte(0), byte(1), last].into());
        let early = RuntimeValue::Array(vec![byte(0), byte(256), byte(1)].into());
        assert_eq!(check(&early, 3, 9, 2, target), (Err(TypeMismatch), 7));
        for last in [
            byte(256),
            unsigned(IntegerWidth::W16, 1),
            RuntimeValue::Bool(false),
        ] {
            let bad = late(last);
            assert_eq!(check(&bad, 3, 8, 2, target), (Err(Limit(Nodes)), 8));
            assert_eq!(check(&bad, 3, 9, 2, target), (Err(TypeMismatch), 9));
        }

        // Even in a byte slot the function signature and its result are charged
        // before rejecting the wrong kind. Its signature starts at depth one.
        let function = late(RuntimeValue::Function {
            definition: graph.subject(&ids["ReadResult"]).unwrap().clone(),
            signature: CanonicalType::Function {
                parameters: Box::new([]),
                result: Box::new(primitive(PrimitiveType::U8)),
                effects: Box::new([]),
            }
            .into(),
            target,
        });
        assert_eq!(check(&function, 3, 10, 2, target), (Err(Limit(Nodes)), 10));
        assert_eq!(check(&function, 3, 11, 2, target), (Err(TypeMismatch), 11));
    }
}

#[test]
fn malformed_payloads_fail_the_actual_nominal_value_checker() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, ids) = catalog(TYPES, target, true);
        let data = |fields| variant(&graph, &ids, "ReadResult", 0, fields);
        let cases = vec![
            data(None),
            data(Some(vec![])),
            data(Some(vec![unsigned(IntegerWidth::W64, 1), bytes(4096, 0)])),
            data(Some(vec![unsigned(IntegerWidth::W32, 1), bytes(4095, 0)])),
            data(Some(vec![unsigned(IntegerWidth::W32, 1), bytes(4097, 0)])),
            data(Some(vec![bytes(4096, 0), unsigned(IntegerWidth::W32, 1)])),
            variant(&graph, &ids, "ReadResult", 3, None),
            variant(&graph, &ids, "ReadResult", 1, Some(vec![])),
            variant(
                &graph,
                &ids,
                "ReadResult",
                2,
                Some(vec![variant(&graph, &ids, "IoFailure", 3, None)]),
            ),
            variant(
                &graph,
                &ids,
                "ReadResult",
                2,
                Some(vec![RuntimeValue::Unit]),
            ),
            variant(
                &graph,
                &ids,
                "WriteResult",
                1,
                Some(vec![variant(&graph, &ids, "IoFailure", 0, None)]),
            ),
        ];
        assert_eq!(cases.len(), 11);
        for (index, value) in cases.into_iter().enumerate() {
            assert_eq!(
                admit(&graph, &ids, "ReadResult", value, target),
                Err(AdmissionError::TypeMismatch),
                "{target:?} malformed{index}"
            );
        }
    }
}

#[test]
fn shape_validity_is_not_stream_protocol_validity_or_permission() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, ids) = catalog(TYPES, target, true);
        // Deliberately invalid API responses remain well-typed. Dispatcher checks
        // size, zero tails and grants separately; a typed value is not authority.
        for (used, fill) in [(0, 0), (4097, 0), (1, 7)] {
            let value = variant(
                &graph,
                &ids,
                "ReadResult",
                0,
                Some(vec![unsigned(IntegerWidth::W32, used), bytes(4096, fill)]),
            );
            assert_eq!(admit(&graph, &ids, "ReadResult", value, target), Ok(()));
        }
        let zero_write = variant(
            &graph,
            &ids,
            "WriteResult",
            0,
            Some(vec![unsigned(IntegerWidth::W32, 0)]),
        );
        assert_eq!(
            admit(&graph, &ids, "WriteResult", zero_write, target),
            Ok(())
        );
    }
}

#[test]
fn resolver_identity_does_not_authenticate_changed_type_content() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (original, ids) = catalog(TYPES, target, true);
        let changed = TYPES.replace("[u8; 4096]", "[u8; 4095]");
        assert_ne!(changed, TYPES);
        let (other, other_ids) = catalog(&changed, target, false);
        assert_eq!(
            ids, other_ids,
            "name-based resolver IDs deliberately unchanged"
        );
        assert_ne!(
            original.subject(&ids["ReadResult"]),
            other.subject(&ids["ReadResult"]),
            "complete nominal identity must include changed field"
        );
    }
}

#[test]
fn frozen_shape_assertion_detects_wrong_capacity_and_error_order() {
    for changed in [
        TYPES.replace("[u8; 4096]", "[u8; 4095]"),
        TYPES.replace(
            "    Interrupted,\n    Unavailable,",
            "    Unavailable,\n    Interrupted,",
        ),
    ] {
        assert_ne!(changed, TYPES);
        let failure = std::panic::catch_unwind(|| catalog(&changed, TargetPointerWidth::W64, true))
            .expect_err("fault survived shape oracle");
        let message = failure
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| failure.downcast_ref::<&str>().copied())
            .unwrap_or("");
        assert!(
            message.contains("binding shape"),
            "unrelated failure: {message}"
        );
        catalog(TYPES, TargetPointerWidth::W64, true);
    }
}
