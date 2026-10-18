//! Fixed-input outer v2 vectors, independently framed from Decisions 0027/0047.
//! The root digest and signature are fixture inputs, not a source-program claim.
use super::*;

#[test]
fn compiled_authority_matches_current_specification_bytes() {
    assert_eq!(
        anvl_spec::SPECIFICATION_GRAPH_HASH,
        format!(
            "sha256:{}",
            sha(include_bytes!("../../../spec/spec-graph.json"))
        ),
        "generated Rust authority is stale; run tools/bindgen.ps1 after verifying authority"
    );
}

fn field(tag: u8, value: &[u8]) -> Vec<u8> {
    [
        vec![tag],
        (value.len() as u32).to_be_bytes().to_vec(),
        value.to_vec(),
    ]
    .concat()
}
fn list(tag: u8, values: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = (values.len() as u32).to_be_bytes().to_vec();
    for value in values {
        bytes.extend(field(0, value));
    }
    field(tag, &bytes)
}
fn descriptor(domain: &str, digest: &str) -> Vec<u8> {
    ["anvl-digest/1", domain, "sha256", digest]
        .into_iter()
        .flat_map(|part| {
            [
                (part.len() as u32).to_be_bytes().to_vec(),
                part.as_bytes().to_vec(),
            ]
            .concat()
        })
        .collect()
}
fn header(domain: &str) -> Vec<u8> {
    [
        field(1, b"anvl-semantic-hash/1"),
        field(2, domain.as_bytes()),
        field(3, b"fixture-edition"),
        field(4, b"anvl-semantic/1"),
        field(5, &descriptor("anvl-rule-set-v1", &"b".repeat(64))),
        field(
            6,
            &descriptor("anvl-semantic-configuration-v1", &"c".repeat(64)),
        ),
    ]
    .concat()
}
fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn digest_rendering_preserves_order_hash_membership_and_frozen_transcripts() {
    let raw = DigestDescriptor::from_digest("node-v1", [0x0f; 32]).unwrap();
    let parsed =
        DigestDescriptor::parse("anvl-digest/1", "node-v1", "sha256", &"0f".repeat(32)).unwrap();
    let hashed = std::collections::HashSet::from([raw.clone()]);
    let ordered = std::collections::BTreeSet::from([raw.clone()]);
    assert_eq!(raw.digest(), "0f".repeat(32));
    assert!(hashed.contains(&parsed));
    assert!(ordered.contains(&parsed));
    assert!(raw < DigestDescriptor::from_digest("node-v1", [0x10; 32]).unwrap());
    assert_eq!(
        raw.transcript_bytes(),
        descriptor("node-v1", &"0f".repeat(32))
    );
}

#[test]
fn reused_node_hash_storage_keeps_exact_bytes_and_full_transcript_limits() {
    let parse = |domain, digit: &str| {
        DigestDescriptor::parse("anvl-digest/1", domain, "sha256", &digit.repeat(64)).unwrap()
    };
    let context = HashContext::new(
        "fixture-edition",
        "anvl-semantic/1",
        parse("anvl-rule-set-v1", "b"),
        parse("anvl-semantic-configuration-v1", "c"),
    )
    .unwrap();
    let limits = SemanticLimits::new(
        16, 16, 16, 4096, 16, 16, 16, 16, 16384, 16384, 16, 16, 16, 16384,
    )
    .unwrap();
    let text_type = [field(1, b"primitive"), field(2, b"text")].concat();
    let literal = |text: &[u8]| {
        [
            header("node-v1"),
            field(0x40, b"literal"),
            field(0x41, &text_type),
            list(0x42, &[]),
            field(0x43, b"value"),
            field(0x44, b"none"),
            field(0x45, b""),
            field(0x47, text),
            list(0x48, &[]),
        ]
        .concat()
    };
    let expected = literal(b"z");
    let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context.clone(), limits);
    let origin = builder
        .add_source_origin(SourceOrigin::new("fixture", 1, 0, 1).unwrap())
        .unwrap();
    let large = builder
        .add_node(
            NodeSpec::new(
                SemanticKind::Literal,
                CanonicalType::Primitive(PrimitiveType::Text),
                origin,
            )
            .text(&"x".repeat(1024)),
        )
        .unwrap();
    let small = builder
        .add_node(
            NodeSpec::new(
                SemanticKind::Literal,
                CanonicalType::Primitive(PrimitiveType::Text),
                origin,
            )
            .text("z"),
        )
        .unwrap();
    assert_eq!(builder.nodes[small.0].content_hash.digest(), sha(&expected));
    let tuple_type = [
        field(1, b"tuple"),
        list(3, &[text_type.clone(), text_type.clone()]),
    ]
    .concat();
    let tuple_bytes = [
        header("node-v1"),
        field(0x40, b"tuple"),
        field(0x41, &tuple_type),
        list(0x42, &[]),
        field(0x43, b"value"),
        field(0x44, b"none"),
        field(0x45, b""),
        field(0x46, b""),
        list(
            0x48,
            &[
                descriptor("node-v1", &sha(&literal(&vec![b'x'; 1024]))),
                descriptor("node-v1", &sha(&expected)),
            ],
        ),
    ]
    .concat();
    let tuple = builder
        .add_node(
            NodeSpec::new(
                SemanticKind::Tuple,
                CanonicalType::Tuple(Box::new([
                    CanonicalType::Primitive(PrimitiveType::Text),
                    CanonicalType::Primitive(PrimitiveType::Text),
                ])),
                origin,
            )
            .children([large, small]),
        )
        .unwrap();
    assert_eq!(
        builder.nodes[tuple.0].content_hash.digest(),
        sha(&tuple_bytes)
    );

    let mut bounded_limits = limits;
    bounded_limits.max_transcript_bytes = expected.len() - 1;
    let mut bounded = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context, bounded_limits);
    let origin = bounded
        .add_source_origin(SourceOrigin::new("fixture", 1, 0, 1).unwrap())
        .unwrap();
    bounded
        .add_node(NodeSpec::new(
            SemanticKind::Literal,
            CanonicalType::Primitive(PrimitiveType::Unit),
            origin,
        ))
        .unwrap();
    assert_eq!(
        bounded.add_node(
            NodeSpec::new(
                SemanticKind::Literal,
                CanonicalType::Primitive(PrimitiveType::Text),
                origin,
            )
            .text("z")
        ),
        Err(SemanticError::LimitExceeded(GraphLimit::TranscriptBytes))
    );
}

#[test]
fn reused_type_storage_keeps_nested_framing_and_recovers_after_invalid_types() {
    let limits = SemanticLimits::new(
        16, 16, 16, 4096, 16, 16, 16, 16, 16384, 16384, 16, 16, 16, 16384,
    )
    .unwrap();
    let u8_type = [field(1, b"primitive"), field(2, b"u8")].concat();
    let u64_type = [field(1, b"primitive"), field(2, b"u64")].concat();
    let expected = [field(1, b"tuple"), list(3, &[u8_type.clone(), u64_type])].concat();
    let pair = CanonicalType::Tuple(Box::new([
        CanonicalType::Primitive(PrimitiveType::U8),
        CanonicalType::Primitive(PrimitiveType::U64),
    ]));
    let mut encoded = Encoder::new(limits.max_transcript_bytes);
    encode_type_fields(&pair, &limits, 0, &mut encoded).unwrap();
    assert_eq!(encoded.bytes, expected);
    let capacity = encoded.bytes.capacity();
    encoded.bytes.clear();
    encode_type_fields(
        &CanonicalType::Primitive(PrimitiveType::U8),
        &limits,
        0,
        &mut encoded,
    )
    .unwrap();
    assert_eq!(encoded.bytes, u8_type);
    assert_eq!(encoded.bytes.capacity(), capacity);
    encoded.bytes.clear();
    assert_eq!(
        encode_type_fields(
            &CanonicalType::Tuple(Box::new([CanonicalType::Nominal {
                symbol: "invalid".into(),
                arguments: Box::new([]),
            }])),
            &limits,
            0,
            &mut encoded,
        ),
        Err(SemanticError::InvalidNode)
    );
    encoded.bytes.clear();
    encode_type_fields(&pair, &limits, 0, &mut encoded).unwrap();
    assert_eq!(encoded.bytes, expected);
}

fn subject(component: &str, ordinal: u32, symbol: &str) -> String {
    sha(&[
        header("definition-v2"),
        field(0x60, &descriptor("recursive-component-v2", component)),
        field(0x61, &ordinal.to_be_bytes()),
        field(0x62, symbol.as_bytes()),
    ]
    .concat())
}
fn member(symbol: &str, kind: &[u8], shape: &[u8], references: &[Vec<u8>]) -> Vec<u8> {
    [
        field(0x50, symbol.as_bytes()),
        field(0x51, kind),
        field(0x52, b"signature"),
        field(0x53, &descriptor("node-v1", &"a".repeat(64))),
        list(0x57, references),
        field(0x59, shape),
    ]
    .concat()
}

#[test]
fn source_prelude_identities_match_independent_transcripts() {
    use anvl_resolve::{ResolveLimits, resolve_graph};
    use anvl_syntax::{ParseLimits, TreeLimits, parse};
    use anvl_type::{CheckMode, ConstConfig, PatternConfig, TypeLimits, check_modules};

    let rule = anvl_spec::RULE_SET_HASH.strip_prefix("sha256:").unwrap();
    let config = anvl_spec::SEMANTIC_CONFIGURATION_HASH
        .strip_prefix("sha256:")
        .unwrap();
    // Current authority values are inputs; byte framing is independent.
    let header = |domain: &str| {
        [
            field(1, b"anvl-semantic-hash/1"),
            field(2, domain.as_bytes()),
            field(3, anvl_spec::EDITION.as_bytes()),
            field(4, b"anvl-semantic/1"),
            field(5, &descriptor("anvl-rule-set-v1", rule)),
            field(6, &descriptor("anvl-semantic-configuration-v1", config)),
        ]
        .concat()
    };

    // Expected prelude content is deliberately not read from the generated
    // catalog/checker. These declarations are the accepted spec/prelude.json.
    let parameter =
        |ordinal: u32| [field(1, b"parameter"), field(2, &ordinal.to_be_bytes())].concat();
    let variant = |ordinal: u32, name: &str, argument: Option<u32>| {
        [
            field(1, &ordinal.to_be_bytes()),
            field(2, name.as_bytes()),
            field(
                3,
                if argument.is_some() {
                    b"tuple"
                } else {
                    b"unit"
                },
            ),
            list(4, &argument.map(parameter).into_iter().collect::<Vec<_>>()),
        ]
        .concat()
    };
    let declarations = [
        (
            "Option",
            1_u32,
            vec![variant(0, "Some", Some(0)), variant(1, "None", None)],
        ),
        (
            "Result",
            2,
            vec![variant(0, "Ok", Some(0)), variant(1, "Err", Some(1))],
        ),
        (
            "AllocError",
            0,
            vec![
                variant(0, "OutOfMemory", None),
                variant(1, "CapacityOverflow", None),
            ],
        ),
        ("Box", 1, vec![]),
    ];
    let source = SourceText::new(
        b"module stable; struct Item { value: Box<Result<Option<u32>, AllocError>>, }".to_vec(),
    );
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
    let inputs = [ModuleInput::new("pkg:test", "stable", &parsed)];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(8, 64, 64, 10_000, 64, 1 << 20)).unwrap();
    for target in [32, 64] {
        let checked = check_modules(
            &inputs,
            &resolved,
            TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 1 << 20).unwrap(),
            CheckMode::Build,
            ConstConfig::core0(target).unwrap(),
            PatternConfig::core0(),
        )
        .unwrap();
        assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
        let context = HashContext::new(
            anvl_spec::EDITION,
            "anvl-semantic/1",
            DigestDescriptor::parse("anvl-digest/1", "anvl-rule-set-v1", "sha256", rule).unwrap(),
            DigestDescriptor::parse(
                "anvl-digest/1",
                "anvl-semantic-configuration-v1",
                "sha256",
                config,
            )
            .unwrap(),
        )
        .unwrap();
        let limits = SemanticLimits::new(
            64, 128, 256, 4096, 64, 256, 64, 256, 32768, 65536, 64, 128, 128, 65536,
        )
        .unwrap();
        let graph =
            materialize_checked_modules(&inputs, &resolved, &checked, context, limits, target, 1)
                .unwrap();
        assert_eq!(graph.definition_count(), 5);
        for (name, arity, variants) in &declarations {
            let opaque = *name == "Box";
            let kind = if opaque { "opaque" } else { "enum" };
            // Independent accepted prelude symbol scheme, including NUL framing.
            let symbol = format!(
                "s:sha256:{}",
                sha(format!("anvl:prelude-symbol:1\0{kind}\0{name}\0{arity}").as_bytes())
            );
            let ty = [
                field(1, b"nominal"),
                field(2, symbol.as_bytes()),
                list(3, &(0..*arity).map(parameter).collect::<Vec<_>>()),
            ]
            .concat();
            let shape = [
                field(1, b"anvl-nominal-shape/1"),
                field(2, kind.as_bytes()),
                field(3, &arity.to_be_bytes()),
                list(4, variants),
            ]
            .concat();
            let root = sha(&[
                header("node-v1"),
                field(0x40, if opaque { b"reference" } else { b"variant" }),
                field(0x41, &ty),
                list(0x42, &[]),
                field(0x43, b"value"),
                field(0x44, b"none"),
                field(0x45, symbol.as_bytes()),
                field(0x46, b""),
                list(0x48, &[]),
            ]
            .concat());
            let encoded_member = [
                field(0x50, symbol.as_bytes()),
                field(0x51, if opaque { b"type" } else { b"enum" }),
                field(0x52, &ty),
                field(0x53, &descriptor("node-v1", &root)),
                list(0x57, &[]),
                field(0x59, &shape),
            ]
            .concat();
            let component = sha(&[
                header("recursive-component-v2"),
                list(0x58, &[encoded_member]),
            ]
            .concat());
            let actual = &graph.identities[symbol.as_str()];
            assert_eq!(actual.component.digest(), component, "{name}, W{target}");
            assert_eq!(
                actual.subject.digest(),
                sha(&[
                    header("definition-v2"),
                    field(0x60, &descriptor("recursive-component-v2", &component)),
                    field(0x61, &0_u32.to_be_bytes()),
                    field(0x62, symbol.as_bytes())
                ]
                .concat()),
                "{name}, W{target}"
            );
            assert_eq!(actual.ordinal, 0);
        }
    }
}

#[test]
fn canonical_function_effects_match_independent_node_framing() {
    let parse = |domain, digit: &str| {
        DigestDescriptor::parse("anvl-digest/1", domain, "sha256", &digit.repeat(64)).unwrap()
    };
    let context = HashContext::new(
        "fixture-edition",
        "anvl-semantic/1",
        parse("anvl-rule-set-v1", "b"),
        parse("anvl-semantic-configuration-v1", "c"),
    )
    .unwrap();
    let limits = SemanticLimits::new(
        16, 16, 16, 4096, 16, 16, 16, 16, 16384, 16384, 16, 16, 16, 16384,
    )
    .unwrap();
    // Literal type/effect fields, not the production canonical type encoder.
    let result = [field(1, b"primitive"), field(2, b"u8")].concat();
    let ty = [
        field(1, b"function"),
        list(2, &[]),
        field(3, &result),
        list(4, &[b"io".to_vec(), b"panic".to_vec()]),
    ]
    .concat();
    let expected = sha(&[
        header("node-v1"),
        field(0x40, b"reference"),
        field(0x41, &ty),
        list(0x42, &[]),
        field(0x43, b"value"),
        field(0x44, b"none"),
        field(0x45, b""),
        field(0x46, b""),
        list(0x48, &[]),
    ]
    .concat());
    let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context, limits);
    let provenance = builder
        .add_source_origin(SourceOrigin::new("fixture.anvl", 1, 0, 1).unwrap())
        .unwrap();
    let index = builder
        .add_node(NodeSpec::new(
            SemanticKind::Reference,
            CanonicalType::Function {
                parameters: Box::new([]),
                result: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
                effects: [Effect::Io, Effect::Panic].into_iter().collect(),
            },
            provenance,
        ))
        .unwrap();
    assert_eq!(builder.nodes[index.0].content_hash.digest(), expected);
}

#[test]
fn complete_v2_components_match_independent_framing() {
    // Literal shape bytes: struct, arity zero, zero fields. Do not invoke the
    // production shape encoder while constructing expected outer transcripts.
    let shape = b"\x01\0\0\0\x14anvl-nominal-shape/1\x02\0\0\0\x06struct\x03\0\0\0\x04\0\0\0\0\x04\0\0\0\x04\0\0\0\0";
    let parse = |domain, digit: &str| {
        DigestDescriptor::parse("anvl-digest/1", domain, "sha256", &digit.repeat(64)).unwrap()
    };
    let context = HashContext::new(
        "fixture-edition",
        "anvl-semantic/1",
        parse("anvl-rule-set-v1", "b"),
        parse("anvl-semantic-configuration-v1", "c"),
    )
    .unwrap();
    let limits = SemanticLimits::new(
        16, 16, 16, 4096, 16, 16, 16, 16, 16384, 16384, 16, 16, 16, 16384,
    )
    .unwrap();
    let node = SemanticNode {
        node_id: 0,
        kind: SemanticKind::Literal,
        ty: CanonicalType::Primitive(PrimitiveType::Bool).into(),
        effects: anvl_type::ClosedEffects::default(),
        value_category: ValueCategory::Value,
        access: AccessTransition::None,
        resolved_symbol: None,
        children: Box::new([]),
        provenance: ProvenanceIndex(0),
        payload: SemanticPayload::Boolean(true),
        content_hash: NodeDigest::new([0xaa; 32]),
    };
    let symbols = ["a", "b", "c", "d"].map(|digit| format!("s:sha256:{}", digit.repeat(64)));
    let local =
        |ordinal: u32| [field(0x54, b"local"), field(0x55, &ordinal.to_be_bytes())].concat();
    for count in [1, 2, 3, 4] {
        let first = member(&symbols[0], b"fn", b"", &[local(u32::from(count > 1))]);
        let mut members = vec![first];
        if count > 1 {
            members.push(member(&symbols[1], b"struct", shape, &[local(0)]));
        }
        let component = sha(&[header("recursive-component-v2"), list(0x58, &members)].concat());
        let mut expected = vec![(component.clone(), subject(&component, 0, &symbols[0]), 0)];
        if count > 1 {
            expected.push((component.clone(), subject(&component, 1, &symbols[1]), 1));
        }
        if count >= 3 {
            let reference = [
                field(0x54, b"external"),
                field(0x56, &descriptor("definition-v2", &expected[0].1)),
            ]
            .concat();
            let external = sha(&[
                header("recursive-component-v2"),
                list(0x58, &[member(&symbols[2], b"fn", b"", &[reference])]),
            ]
            .concat());
            expected.push((external.clone(), subject(&external, 0, &symbols[2]), 0));
        }
        if count == 4 {
            // D depends on A/B/C and itself. Symbol order puts the local D
            // reference last, while encoded-byte order must put it first.
            // Thus deleting the production sort cannot accidentally pass.
            let mut references: Vec<_> = expected
                .iter()
                .map(|(_, digest, _)| {
                    [
                        field(0x54, b"external"),
                        field(0x56, &descriptor("definition-v2", digest)),
                    ]
                    .concat()
                })
                .collect();
            references.push(local(0));
            let symbol_order = references.clone();
            references.sort();
            assert_ne!(references, symbol_order);
            assert_eq!(references[0], local(0));
            let component = sha(&[
                header("recursive-component-v2"),
                list(0x58, &[member(&symbols[3], b"fn", b"", &references)]),
            ]
            .concat());
            expected.push((component.clone(), subject(&component, 0, &symbols[3]), 0));
        }
        // Reverse insertion is intentional; canonical member ordering must not
        // depend on fixture insertion order.
        // Exercise the normal one-time dependency canonicalization boundary.
        let mut builder =
            SemanticGraphBuilder::new(SemanticLevel::Elaborated, context.clone(), limits);
        builder.nodes.push(node.clone());
        for index in (0..count).rev() {
            let mut definition = DefinitionSpec::new(
                &symbols[index],
                if index == 1 {
                    DeclarationKind::Struct
                } else {
                    DeclarationKind::Function
                },
                NodeIndex(0),
            )
            .signature(b"signature".to_vec())
            .dependency(&symbols[if index == 0 && count > 1 { 1 } else { 0 }]);
            if index == 1 {
                definition.nominal_shape = shape.to_vec().into_boxed_slice();
            }
            if index == 3 {
                // Include a duplicate dependency: the declared dependency set
                // is canonicalized before transcript encoding.
                for dependency in symbols.iter().rev() {
                    definition = definition.dependency(dependency);
                }
            }
            builder.add_definition(definition).unwrap();
        }
        let actual = build_definition_identities(
            &context,
            &limits,
            std::slice::from_ref(&node),
            &builder.definitions,
        )
        .unwrap();
        for index in 0..count {
            let identity = &actual[symbols[index].as_str()];
            assert_eq!(identity.component.domain(), "recursive-component-v2");
            assert_eq!(identity.subject.domain(), "definition-v2");
            assert_eq!(identity.component.digest(), expected[index].0);
            assert_eq!(identity.subject.digest(), expected[index].1);
            assert_eq!(identity.ordinal, expected[index].2);
        }
    }
}
