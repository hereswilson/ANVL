use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_semantic::{
    AccessTransition, DeclarationKind, DefinitionSpec, DigestDescriptor, GraphLimit, HashContext,
    NodeSpec, SemanticError, SemanticGraphBuilder, SemanticKind, SemanticLevel, SemanticLimits,
    SourceInterfaceEntry, SourceOrigin, ValueCategory, materialize_checked_modules,
    source_interface, source_interface_fingerprint,
};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, ConstConfig, Effect, PatternConfig, PrimitiveType, TypeLimits,
    check_modules,
};

const A: &str = "s:sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "s:sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "s:sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

fn digest(domain: &str, byte: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        domain,
        "sha256",
        &byte.to_string().repeat(64),
    )
    .unwrap()
}

fn context() -> HashContext {
    HashContext::new(
        "core0-2026",
        "anvl-semantic/1",
        digest("anvl-rule-set-v1", '1'),
        digest("anvl-semantic-configuration-v1", '2'),
    )
    .unwrap()
}

fn limits(nodes: usize) -> SemanticLimits {
    SemanticLimits::new(
        64,
        nodes,
        256,
        4096,
        64,
        256,
        64,
        256,
        32 * 1024,
        64 * 1024,
        64,
        128,
        128,
        64 * 1024,
    )
    .unwrap()
}

fn literal(
    builder: &mut SemanticGraphBuilder,
    provenance: anvl_semantic::ProvenanceIndex,
) -> anvl_semantic::NodeIndex {
    builder
        .add_node(
            NodeSpec::new(
                SemanticKind::Literal,
                CanonicalType::Primitive(PrimitiveType::U8),
                provenance,
            )
            .value_category(ValueCategory::Value)
            .access(AccessTransition::None)
            .text("1"),
        )
        .unwrap()
}

#[test]
fn digest_descriptors_fail_closed() {
    assert!(DigestDescriptor::parse("anvl-digest/1", "node-v1", "sha256", &"a".repeat(64)).is_ok());
    for (schema, domain, algorithm, value) in [
        ("anvl-digest/2", "node-v1", "sha256", "a".repeat(64)),
        ("anvl-digest/1", "unknown", "sha256", "a".repeat(64)),
        ("anvl-digest/1", "node-v1", "sha512", "a".repeat(64)),
        ("anvl-digest/1", "node-v1", "sha256", "A".repeat(64)),
        ("anvl-digest/1", "node-v1", "sha256", "a".repeat(63)),
    ] {
        assert!(DigestDescriptor::parse(schema, domain, algorithm, &value).is_err());
    }
}

#[test]
fn typed_framing_distinguishes_ambiguous_raw_fields() {
    let left =
        anvl_semantic::hash_text_fields(&context(), "node-v1", &["ab", "c"], limits(8)).unwrap();
    let right =
        anvl_semantic::hash_text_fields(&context(), "node-v1", &["a", "bc"], limits(8)).unwrap();
    assert_ne!(left, right);
}

#[test]
fn node_identity_excludes_provenance_but_binds_semantics_and_authority() {
    fn build(document: &str, start: usize, resolved: Option<&str>, rule: char) -> DigestDescriptor {
        let mut context = context();
        context
            .set_rule_set(digest("anvl-rule-set-v1", rule))
            .unwrap();
        let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context, limits(8));
        let provenance = builder
            .add_source_origin(SourceOrigin::new(document, 9, start, start + 1).unwrap())
            .unwrap();
        let mut node = NodeSpec::new(
            SemanticKind::Reference,
            CanonicalType::Primitive(PrimitiveType::U8),
            provenance,
        );
        if let Some(symbol) = resolved {
            node = node.resolved_symbol(symbol);
        }
        let root = builder.add_node(node).unwrap();
        builder
            .add_definition(DefinitionSpec::new(A, DeclarationKind::Function, root))
            .unwrap();
        builder
            .finish_build()
            .unwrap()
            .node(root)
            .unwrap()
            .content_hash()
            .clone()
    }

    assert_eq!(
        build("a.anvl", 1, Some(A), '1'),
        build("b.anvl", 90, Some(A), '1')
    );
    assert_ne!(
        build("a.anvl", 1, Some(A), '1'),
        build("a.anvl", 1, Some(B), '1')
    );
    assert_ne!(
        build("a.anvl", 1, Some(A), '1'),
        build("a.anvl", 1, Some(A), '3')
    );
}

#[test]
fn analysis_holes_never_become_build_graphs() {
    let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(8));
    let provenance = builder
        .add_source_origin(SourceOrigin::new("a.anvl", 1, 0, 1).unwrap())
        .unwrap();
    let root = builder
        .add_node(NodeSpec::new(
            SemanticKind::Hole,
            CanonicalType::Primitive(PrimitiveType::U8),
            provenance,
        ))
        .unwrap();
    builder
        .add_definition(DefinitionSpec::new(A, DeclarationKind::Function, root))
        .unwrap();
    let analysis = builder.finish_analysis().unwrap();
    assert!(!analysis.completeness().complete());
    assert_eq!(
        analysis.try_into_build(),
        Err(SemanticError::IncompleteBuild)
    );
}

#[test]
fn recursive_subjects_are_permutation_stable_and_nominally_distinct() {
    fn build(reverse: bool) -> (DigestDescriptor, DigestDescriptor) {
        let mut builder =
            SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(16));
        let provenance = builder
            .add_source_origin(SourceOrigin::new("a.anvl", 1, 0, 1).unwrap())
            .unwrap();
        let a = literal(&mut builder, provenance);
        let b = literal(&mut builder, provenance);
        let definitions = [
            DefinitionSpec::new(A, DeclarationKind::Function, a).dependency(B),
            DefinitionSpec::new(B, DeclarationKind::Function, b).dependency(A),
        ];
        for index in if reverse { [1, 0] } else { [0, 1] } {
            builder.add_definition(definitions[index].clone()).unwrap();
        }
        let graph = builder.finish_build().unwrap();
        (
            graph.subject(A).unwrap().clone(),
            graph.subject(B).unwrap().clone(),
        )
    }

    let forward = build(false);
    let reverse = build(true);
    assert_eq!(forward, reverse);
    assert_ne!(forward.0, forward.1);
}

#[test]
fn rename_changes_exact_subject() {
    fn build(symbol: &str) -> DigestDescriptor {
        let mut builder =
            SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(8));
        let provenance = builder
            .add_source_origin(SourceOrigin::new("a.anvl", 1, 0, 1).unwrap())
            .unwrap();
        let root = literal(&mut builder, provenance);
        builder
            .add_definition(DefinitionSpec::new(symbol, DeclarationKind::Struct, root))
            .unwrap();
        builder
            .finish_build()
            .unwrap()
            .subject(symbol)
            .unwrap()
            .clone()
    }
    assert_ne!(build(A), build(B));
}

#[test]
fn source_interface_ignores_private_bodies_and_binds_public_effects() {
    let public = SourceInterfaceEntry::new(
        true,
        "run",
        A,
        DeclarationKind::Function,
        0,
        CanonicalType::Function {
            parameters: Box::new([]),
            result: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
            effects: Box::new([]),
        },
    );
    let private_a = SourceInterfaceEntry::new(
        false,
        "helper",
        B,
        DeclarationKind::Function,
        0,
        CanonicalType::Primitive(PrimitiveType::U8),
    )
    .implementation("body-a");
    let private_b = private_a.clone().implementation("body-b");
    let baseline =
        source_interface_fingerprint(&context(), &[public.clone(), private_a], limits(8)).unwrap();
    let private_change =
        source_interface_fingerprint(&context(), &[public.clone(), private_b], limits(8)).unwrap();
    assert_eq!(baseline, private_change);

    let public_effect = public.clone().canonical_type(CanonicalType::Function {
        parameters: Box::new([]),
        result: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
        effects: vec![Effect::Panic].into_boxed_slice(),
    });
    let changed = source_interface_fingerprint(&context(), &[public_effect], limits(8)).unwrap();
    assert_ne!(baseline, changed);

    let inspection = source_interface(&context(), &[public], limits(8))
        .unwrap()
        .inspection_json()
        .unwrap();
    assert!(inspection.starts_with("{\"schema\":\"anvl-semantic-interface/1\""));
    assert!(!inspection.contains("implementation"));
}

#[test]
fn limit_failure_publishes_no_partial_build() {
    let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(1));
    let provenance = builder
        .add_source_origin(SourceOrigin::new("a.anvl", 1, 0, 1).unwrap())
        .unwrap();
    let _ = literal(&mut builder, provenance);
    assert_eq!(
        builder.add_node(NodeSpec::new(
            SemanticKind::Literal,
            CanonicalType::Primitive(PrimitiveType::U8),
            provenance,
        )),
        Err(SemanticError::LimitExceeded(GraphLimit::Nodes))
    );
    assert_eq!(builder.finish_build(), Err(SemanticError::IncompleteBuild));
}

#[test]
fn typed_integer_properties_bind_fixed_and_target_widths() {
    fn integer(ty: PrimitiveType, target_width: Option<u16>) -> (DigestDescriptor, String) {
        let mut builder =
            SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(8));
        let provenance = builder
            .add_source_origin(SourceOrigin::new("integer.anvl", 1, 0, 1).unwrap())
            .unwrap();
        let root = builder
            .add_node(
                NodeSpec::new(
                    SemanticKind::Literal,
                    CanonicalType::Primitive(ty),
                    provenance,
                )
                .integer(false, target_width.unwrap_or(8), target_width, 1)
                .unwrap(),
            )
            .unwrap();
        builder
            .add_definition(DefinitionSpec::new(A, DeclarationKind::Const, root))
            .unwrap();
        let graph = builder.finish_build().unwrap();
        (
            graph.node(root).unwrap().content_hash().clone(),
            graph.inspection_json().unwrap(),
        )
    }

    let (_, fixed) = integer(PrimitiveType::U8, None);
    assert!(fixed.contains(
        "\"properties\":{\"kind\":\"integer\",\"signed\":false,\"width\":8,\"target_width\":null,\"value\":\"01\"}"
    ));
    let (usize32, _) = integer(PrimitiveType::Usize, Some(32));
    let (usize64, _) = integer(PrimitiveType::Usize, Some(64));
    assert_ne!(usize32, usize64);
}

#[test]
fn invalid_integer_property_configuration_fails_closed() {
    let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(8));
    let provenance = builder
        .add_source_origin(SourceOrigin::new("integer.anvl", 1, 0, 1).unwrap())
        .unwrap();
    assert_eq!(
        NodeSpec::new(
            SemanticKind::Literal,
            CanonicalType::Primitive(PrimitiveType::Usize),
            provenance,
        )
        .integer(false, 16, Some(16), 1),
        Err(SemanticError::InvalidNode)
    );
}

#[test]
fn incomplete_analysis_preserves_the_first_limit_reason() {
    let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(1));
    let provenance = builder
        .add_source_origin(SourceOrigin::new("limit.anvl", 1, 0, 1).unwrap())
        .unwrap();
    let _ = literal(&mut builder, provenance);
    assert_eq!(
        builder.add_node(NodeSpec::new(
            SemanticKind::Literal,
            CanonicalType::Primitive(PrimitiveType::U8),
            provenance,
        )),
        Err(SemanticError::LimitExceeded(GraphLimit::Nodes))
    );
    let analysis = builder.finish_analysis().unwrap();
    assert_eq!(
        analysis.failure(),
        Some(&SemanticError::LimitExceeded(GraphLimit::Nodes))
    );
}

#[test]
fn scc_member_limit_applies_per_component_not_to_all_definitions() {
    let constrained =
        SemanticLimits::new(8, 8, 8, 1024, 8, 8, 1, 8, 8192, 8192, 8, 8, 8, 8192).unwrap();
    let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), constrained);
    let provenance = builder
        .add_source_origin(SourceOrigin::new("components.anvl", 1, 0, 1).unwrap())
        .unwrap();
    for symbol in [A, B, C] {
        let root = literal(&mut builder, provenance);
        builder
            .add_definition(DefinitionSpec::new(symbol, DeclarationKind::Const, root))
            .unwrap();
    }
    assert!(builder.finish_build().is_ok());
}

#[test]
fn checked_source_materializes_an_executable_graph_and_bounded_agent_view() {
    let source = SourceText::new(
        b"module math; pub fn add(read left: u8, read right: u8) -> u8 !{panic} { left + right } fn consume(take value: text) -> text !{} { take value } fn discard(take value: text) !{} {}"
            .to_vec(),
    );
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
    )
    .unwrap();
    let inputs = [ModuleInput::new("pkg:test", "math", &parsed)];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(8, 64, 64, 10_000, 64, 1 << 20)).unwrap();
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 1 << 20).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    assert!(checked.is_build_accepted());

    let graph =
        materialize_checked_modules(&inputs, &resolved, &checked, context(), limits(128), 64, 7)
            .unwrap();
    let symbol = resolved.modules()[0].symbol("add").unwrap().id();
    assert!(graph.is_elaborated());
    assert!(!graph.is_executable());
    assert!(graph.subject(symbol).is_some());
    assert!(
        graph
            .nodes()
            .iter()
            .any(|node| node.kind() == SemanticKind::CheckedArithmetic)
    );
    assert!(
        graph
            .nodes()
            .iter()
            .any(|node| node.kind() == SemanticKind::Move)
    );
    assert!(
        graph
            .nodes()
            .iter()
            .any(|node| node.kind() == SemanticKind::Drop)
    );

    let projection = graph.definition_projection(symbol, 128).unwrap();
    assert!(projection.completeness().complete());
    assert_eq!(projection.symbols(), [symbol]);
    assert_eq!(
        projection.subjects(),
        [graph.subject(symbol).unwrap().clone()]
    );
    assert_eq!(projection.level(), SemanticLevel::Elaborated);
    assert!(!projection.provenance().is_empty());
    let json = graph.inspection_json().unwrap();
    assert!(json.starts_with("{\"schema\":\"anvl-semantic-graph/1\""));
    assert!(!json.contains("node_id"));
}

fn source_subject(source_text: &str, declaration: &str) -> DigestDescriptor {
    let source = SourceText::new(source_text.as_bytes().to_vec());
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
    )
    .unwrap();
    let inputs = [ModuleInput::new("pkg:test", "stable", &parsed)];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(8, 64, 64, 10_000, 64, 1 << 20)).unwrap();
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 1 << 20).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    let graph =
        materialize_checked_modules(&inputs, &resolved, &checked, context(), limits(128), 64, 1)
            .unwrap();
    let symbol = resolved.modules()[0].symbol(declaration).unwrap().id();
    graph.subject(symbol).unwrap().clone()
}

#[test]
fn source_trivia_and_equivalent_integer_spelling_do_not_change_exact_subject() {
    let decimal = source_subject("module stable; pub fn answer() -> u8 !{} { 1 }", "answer");
    let hexadecimal = source_subject(
        "module stable; pub fn answer() -> u8 !{} { /* provenance only */ 0x01 }",
        "answer",
    );
    assert_eq!(decimal, hexadecimal);
}

#[test]
fn contracts_and_allocations_are_explicit_nodes() {
    let source = SourceText::new(
        b"module ops; fn guarded() -> unit !{panic} requires true; { () } fn allocate(take value: u8) -> unit { let item = box(take value); () }"
            .to_vec(),
    );
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
    )
    .unwrap();
    let inputs = [ModuleInput::new("pkg:test", "ops", &parsed)];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(8, 64, 64, 10_000, 64, 1 << 20)).unwrap();
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 1 << 20).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    let graph =
        materialize_checked_modules(&inputs, &resolved, &checked, context(), limits(128), 64, 1)
            .unwrap();
    assert!(
        graph
            .nodes()
            .iter()
            .any(|node| node.kind() == SemanticKind::ContractCheck
                && node.effects() == [Effect::Panic]),
        "{:?}",
        graph
            .nodes()
            .iter()
            .map(|node| (node.kind(), node.effects()))
            .collect::<Vec<_>>()
    );
    assert!(
        graph
            .nodes()
            .iter()
            .any(|node| node.kind() == SemanticKind::AllocationBoundary
                && node.effects() == [Effect::Alloc])
    );
}
