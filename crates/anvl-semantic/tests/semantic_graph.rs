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
        anvl_spec::EDITION,
        "anvl-semantic/1",
        DigestDescriptor::parse(
            "anvl-digest/1",
            "anvl-rule-set-v1",
            "sha256",
            anvl_spec::RULE_SET_HASH.strip_prefix("sha256:").unwrap(),
        )
        .unwrap(),
        DigestDescriptor::parse(
            "anvl-digest/1",
            "anvl-semantic-configuration-v1",
            "sha256",
            anvl_spec::SEMANTIC_CONFIGURATION_HASH
                .strip_prefix("sha256:")
                .unwrap(),
        )
        .unwrap(),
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
    for target in [32, 64] {
        assert_ne!(
            source_subject_target("module stable; struct Left { value: u32, }", "Left", target),
            source_subject_target(
                "module stable; struct Right { value: u32, }",
                "Right",
                target
            ),
        );
    }
}

#[test]
fn raw_nominal_definition_without_checked_shape_rejects() {
    for kind in [DeclarationKind::Struct, DeclarationKind::Enum] {
        let mut builder =
            SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(8));
        let provenance = builder
            .add_source_origin(SourceOrigin::new("a.anvl", 1, 0, 1).unwrap())
            .unwrap();
        let root = literal(&mut builder, provenance);
        assert_eq!(
            builder.add_definition(DefinitionSpec::new(A, kind, root)),
            Err(SemanticError::IncompleteBuild)
        );
        assert!(matches!(
            builder.finish_build(),
            Err(SemanticError::IncompleteBuild)
        ));
    }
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

#[test]
fn materialization_rejects_checked_facts_from_a_different_source_snapshot_or_target() {
    let parse_source = |bytes: &[u8]| {
        let source = SourceText::new(bytes.to_vec());
        let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
        parse(
            &source,
            &lexical,
            ParseLimits::new(
                1 << 20,
                1 << 20,
                512,
                TreeLimits::new(1 << 20, 1 << 20, 512),
            ),
        )
        .unwrap()
    };
    let original = parse_source(b"module stable; fn value() -> u8 !{} { 1 }");
    let changed = parse_source(b"module stable; fn value() -> u8 !{} { 2 }");
    let original_inputs = [ModuleInput::new("pkg:test", "stable", &original)];
    let changed_inputs = [ModuleInput::new("pkg:test", "stable", &changed)];
    let changed_resolution = resolve_graph(
        &changed_inputs,
        ResolveLimits::new(8, 64, 64, 10_000, 64, 1 << 20),
    )
    .unwrap();
    let resolved = resolve_graph(
        &original_inputs,
        ResolveLimits::new(8, 64, 64, 10_000, 64, 1 << 20),
    )
    .unwrap();
    for target in [32, 64] {
        let checked = check_modules(
            &original_inputs,
            &resolved,
            TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 1 << 20).unwrap(),
            CheckMode::Build,
            ConstConfig::core0(target).unwrap(),
            PatternConfig::core0(),
        )
        .unwrap();
        assert!(checked.is_build_accepted());
        let current = context();
        for forged in [
            HashContext::new(
                "unapproved-edition",
                current.semantic_schema(),
                current.rule_set().clone(),
                current.semantic_configuration().clone(),
            )
            .unwrap(),
            HashContext::new(
                current.edition(),
                "unapproved-semantic-schema",
                current.rule_set().clone(),
                current.semantic_configuration().clone(),
            )
            .unwrap(),
            HashContext::new(
                current.edition(),
                current.semantic_schema(),
                digest("anvl-rule-set-v1", 'f'),
                current.semantic_configuration().clone(),
            )
            .unwrap(),
            HashContext::new(
                current.edition(),
                current.semantic_schema(),
                current.rule_set().clone(),
                digest("anvl-semantic-configuration-v1", 'e'),
            )
            .unwrap(),
        ] {
            assert!(
                matches!(
                    materialize_checked_modules(
                        &original_inputs,
                        &resolved,
                        &checked,
                        forged,
                        limits(128),
                        target,
                        1
                    ),
                    Err(SemanticError::InvalidContext)
                ),
                "checked materialization must reject fabricated authority at W{target}"
            );
        }
        assert!(
            matches!(
                materialize_checked_modules(
                    &original_inputs,
                    &changed_resolution,
                    &checked,
                    context(),
                    limits(128),
                    target,
                    1
                ),
                Err(SemanticError::IncompleteBuild)
            ),
            "resolution from a different snapshot must reject at W{target}"
        );
        assert!(
            matches!(
                materialize_checked_modules(
                    &original_inputs,
                    &resolved,
                    &checked,
                    context(),
                    limits(128),
                    if target == 32 { 64 } else { 32 },
                    1
                ),
                Err(SemanticError::IncompleteBuild)
            ),
            "checked target W{target} must be retained"
        );
        assert!(
            materialize_checked_modules(
                &original_inputs,
                &resolved,
                &checked,
                context(),
                limits(128),
                target,
                1
            )
            .is_ok()
        );
        assert!(
            matches!(
                materialize_checked_modules(
                    &changed_inputs,
                    &resolved,
                    &checked,
                    context(),
                    limits(128),
                    target,
                    1
                ),
                Err(SemanticError::IncompleteBuild)
            ),
            "stale checked facts must not authorize a changed source at W{target}"
        );
    }
}

fn source_subject(source_text: &str, declaration: &str) -> DigestDescriptor {
    source_subject_target(source_text, declaration, 64)
}

#[test]
fn repeat_identity_is_explicit_and_does_not_capture_nested_seed_calls() {
    for target in [32, 64] {
        let repeated =
            "module stable; fn seed() -> u8 !{} { 7_u8 } fn main() -> [u8; 1] !{} { [seed(); 1] }";
        let (graph, _) = source_graph_target(repeated, target);
        assert!(
            graph
                .nodes()
                .iter()
                .any(|node| node.kind().as_str() == "array_repeat"),
            "repeat must have its own semantic kind"
        );
        assert!(
            graph
                .nodes()
                .iter()
                .any(|node| node.kind() == SemanticKind::Call),
            "seed call must retain its identity"
        );
        let repeated_subject = source_subject_target(repeated, "main", target);
        let ordinary = repeated.replace("[seed(); 1]", "[seed()]");
        assert_ne!(
            repeated_subject,
            source_subject_target(&ordinary, "main", target)
        );
        let equivalent = repeated.replace("[seed(); 1]", "[ seed() ; 0x1 ]");
        assert_eq!(
            repeated_subject,
            source_subject_target(&equivalent, "main", target)
        );
    }
}

#[test]
#[ignore = "opt-in frozen baseline/candidate full-graph comparison; not a standalone semantic oracle"]
fn span_index_full_graph_witnesses() {
    for functions in [1, 8] {
        let mut source = String::from("module stable; ");
        for index in 0..functions {
            source.push_str(&format!(
                "fn f{index}(read x: u8) -> u8 !{{panic}} {{ (x + 1) * 2 }} "
            ));
        }
        for target in [32, 64] {
            let (graph, resolved) = source_graph_target(&source, target);
            assert_eq!(graph.definition_count(), functions);
            assert!(
                graph
                    .nodes()
                    .iter()
                    .any(|node| node.kind() == SemanticKind::CheckedArithmetic)
            );
            assert!(
                graph
                    .subject(resolved.modules()[0].symbol("f0").unwrap().id())
                    .is_some()
            );
            let json = graph.inspection_json().unwrap();
            let mut hash = anvl_semantic::BootstrapSha256::default();
            hash.update(json.as_bytes());
            println!(
                "SPAN_GRAPH functions={functions} target={target} bytes={} sha256={:02x?}",
                json.len(),
                hash.finish()
            );
        }
    }
}

fn source_subject_target(source_text: &str, declaration: &str, target: u16) -> DigestDescriptor {
    let (graph, resolved) = source_graph_target(source_text, target);
    let symbol = resolved.modules()[0].symbol(declaration).unwrap().id();
    graph.subject(symbol).unwrap().clone()
}

fn source_graph_target(
    source_text: &str,
    target: u16,
) -> (anvl_semantic::BuildGraph, anvl_resolve::ResolvedGraph) {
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
        ConstConfig::core0(target).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let graph = materialize_checked_modules(
        &inputs,
        &resolved,
        &checked,
        context(),
        limits(128),
        target,
        1,
    )
    .unwrap();
    (graph, resolved)
}

#[test]
fn closed_type_admission_checks_every_container_and_generic_argument() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    let (graph, resolved) = source_graph_target("module stable; struct Marker<T> {}", 64);
    let context = graph.nominal_context().unwrap();
    let symbol = resolved.modules()[0].symbol("Marker").unwrap().id();
    for arguments in [vec![], vec![CanonicalType::Primitive(PrimitiveType::U8); 2]] {
        let ty = CanonicalType::Nominal {
            symbol: symbol.into(),
            arguments: arguments.into(),
        };
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(16, 16, 16).unwrap());
        assert_eq!(
            context.validate_closed_type(&ty, 64, &mut budget),
            Err(AdmissionError::TypeMismatch)
        );
    }
    let open = CanonicalType::Parameter { ordinal: 0 };
    let closed = CanonicalType::Primitive(PrimitiveType::U8);
    for ty in [
        CanonicalType::Tuple(Box::new([closed.clone(), open.clone()])),
        CanonicalType::Array {
            element: Box::new(open.clone()),
            length: 0,
        },
        CanonicalType::Function {
            parameters: Box::new([anvl_type::FunctionParameter {
                mode: anvl_type::ParameterMode::Read,
                ty: open.clone(),
            }]),
            result: Box::new(closed.clone()),
            effects: Box::new([]),
        },
        CanonicalType::Function {
            parameters: Box::new([anvl_type::FunctionParameter {
                mode: anvl_type::ParameterMode::Read,
                ty: closed.clone(),
            }]),
            result: Box::new(open),
            effects: Box::new([]),
        },
    ] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(16, 16, 16).unwrap());
        assert_eq!(
            context.validate_closed_type(&ty, 64, &mut budget),
            Err(AdmissionError::TypeMismatch)
        );
    }
    // Wide siblings exercise iterative resumption and repeated logical charges.
    let ty = CanonicalType::Tuple(vec![closed; 1024].into());
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1025, 1, 2).unwrap());
    assert_eq!(context.validate_closed_type(&ty, 64, &mut budget), Ok(()));
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1024, 1, 2).unwrap());
    assert_eq!(
        context.validate_closed_type(&ty, 64, &mut budget),
        Err(AdmissionError::Limit(anvl_semantic::AdmissionLimit::Nodes))
    );
}

#[test]
fn closed_type_admission_requires_canonical_function_effects() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    let function = |effects: &[Effect]| CanonicalType::Function {
        parameters: Box::new([]),
        result: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
        effects: effects.into(),
    };
    let fuel = |nodes| AdmissionBudget::new(AdmissionLimits::new(nodes, 1, 4).unwrap());
    for target in [32, 64] {
        let (graph, resolved) = source_graph_target("module stable; struct Marker<T> {}", target);
        let context = graph.nominal_context().unwrap();
        let marker = resolved.modules()[0].symbol("Marker").unwrap().id();
        for effects in [
            &[][..],
            &[Effect::Alloc][..],
            &[Effect::Io][..],
            &[Effect::Panic][..],
            &[Effect::Alloc, Effect::Io][..],
            &[Effect::Alloc, Effect::Panic][..],
            &[Effect::Io, Effect::Panic][..],
            &[Effect::Alloc, Effect::Io, Effect::Panic][..],
        ] {
            let ty = function(effects);
            assert_eq!(
                context.validate_closed_type(&ty, target, &mut fuel(2)),
                Ok(())
            );
            assert_eq!(
                context.validate_closed_type(&ty, target, &mut fuel(1)),
                Err(AdmissionError::Limit(AdmissionLimit::Nodes))
            );
        }
        for effects in [
            &[Effect::Io, Effect::Alloc][..],
            &[Effect::Panic, Effect::Panic][..],
            &[Effect::Alloc, Effect::Io, Effect::Panic, Effect::Alloc][..],
        ] {
            let bad = function(effects);
            for ty in [
                bad.clone(),
                CanonicalType::Tuple(Box::new([bad.clone()])),
                CanonicalType::Array {
                    element: Box::new(bad.clone()),
                    length: 0,
                },
                CanonicalType::Function {
                    parameters: Box::new([anvl_type::FunctionParameter {
                        mode: anvl_type::ParameterMode::Read,
                        ty: bad.clone(),
                    }]),
                    result: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
                    effects: Box::new([]),
                },
                CanonicalType::Function {
                    parameters: Box::new([]),
                    result: Box::new(bad.clone()),
                    effects: Box::new([]),
                },
                CanonicalType::Nominal {
                    symbol: marker.into(),
                    arguments: Box::new([bad.clone()]),
                },
            ] {
                assert_eq!(
                    context.validate_closed_type(&ty, target, &mut fuel(8)),
                    Err(AdmissionError::TypeMismatch),
                    "W{target}: {effects:?}"
                );
            }
            assert_eq!(
                context.instantiate_closed_type(&bad, &[], target, &mut fuel(8)),
                Err(AdmissionError::TypeMismatch)
            );
            assert_eq!(
                context.compare_closed_types(&bad, &bad, target, &mut fuel(8)),
                Err(AdmissionError::TypeMismatch)
            );
        }
    }
}

#[test]
fn graph_and_interface_reject_noncanonical_function_effect_metadata() {
    for effects in [
        &[Effect::Io, Effect::Alloc][..],
        &[Effect::Panic, Effect::Panic][..],
        &[Effect::Alloc, Effect::Io, Effect::Panic, Effect::Alloc][..],
    ] {
        let ty = CanonicalType::Function {
            parameters: Box::new([]),
            result: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
            effects: effects.into(),
        };
        let mut builder =
            SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(8));
        let provenance = builder
            .add_source_origin(SourceOrigin::new("effects.anvl", 1, 0, 1).unwrap())
            .unwrap();
        let good = literal(&mut builder, provenance);
        builder
            .add_definition(DefinitionSpec::new(A, DeclarationKind::Const, good))
            .unwrap();
        let node_result = builder.add_node(NodeSpec::new(
            SemanticKind::Reference,
            ty.clone(),
            provenance,
        ));
        let entry = SourceInterfaceEntry::new(true, "run", A, DeclarationKind::Function, 0, ty);
        let interface_result = source_interface_fingerprint(&context(), &[entry], limits(8));
        assert_eq!(
            (node_result, interface_result),
            (
                Err(SemanticError::InvalidNode),
                Err(SemanticError::InvalidNode)
            )
        );
        assert!(matches!(
            builder.finish_build(),
            Err(SemanticError::IncompleteBuild)
        ));
    }
}

#[test]
fn admission_substitution_charges_before_expanding_generic_arguments() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    let (graph, _) = source_graph_target("module stable; struct Marker<T> {}", 64);
    let context = graph.nominal_context().unwrap();
    let parameter = CanonicalType::Parameter { ordinal: 0 };
    let argument =
        CanonicalType::Tuple(vec![CanonicalType::Primitive(PrimitiveType::U8); 1024].into());
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(1026, 1, 2).unwrap());
    assert_eq!(
        context.instantiate_closed_type(&parameter, std::slice::from_ref(&argument), 64, &mut fuel),
        Ok(argument.clone())
    );
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(1025, 1, 2).unwrap());
    assert_eq!(
        context.instantiate_closed_type(&parameter, std::slice::from_ref(&argument), 64, &mut fuel),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(1, 1, 1).unwrap());
    assert_eq!(
        context.instantiate_closed_type(&parameter, &[], 32, &mut fuel),
        Err(AdmissionError::ContextMismatch)
    );
    assert_eq!(
        context.instantiate_closed_type(&parameter, &[], 64, &mut fuel),
        Err(AdmissionError::TypeMismatch)
    );
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(10, 1, 2).unwrap());
    assert_eq!(
        context.instantiate_closed_type(
            &parameter,
            std::slice::from_ref(&parameter),
            64,
            &mut fuel
        ),
        Err(AdmissionError::TypeMismatch)
    );
}

#[test]
fn closed_type_comparison_checks_metadata_and_stops_at_the_first_failure() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_type::{FunctionParameter, ParameterMode};
    let (graph, _) = source_graph_target("module stable; struct Marker<T> {}", 64);
    let context = graph.nominal_context().unwrap();
    let make = |mode, result, effects| CanonicalType::Function {
        parameters: Box::new([FunctionParameter {
            mode,
            ty: CanonicalType::Primitive(PrimitiveType::U8),
        }]),
        result: Box::new(CanonicalType::Array {
            element: Box::new(result),
            length: 0,
        }),
        effects,
    };
    let good = make(
        ParameterMode::Read,
        CanonicalType::Primitive(PrimitiveType::Bool),
        Box::new([Effect::Panic]),
    );
    let fuel = |nodes| AdmissionBudget::new(AdmissionLimits::new(nodes, 1, 3).unwrap());
    assert_eq!(
        context.compare_closed_types(&good, &good, 64, &mut fuel(8)),
        Ok(())
    );
    assert_eq!(
        context.compare_closed_types(&good, &good, 64, &mut fuel(7)),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    for bad in [
        make(
            ParameterMode::Take,
            CanonicalType::Primitive(PrimitiveType::Bool),
            Box::new([Effect::Panic]),
        ),
        make(
            ParameterMode::Read,
            CanonicalType::Primitive(PrimitiveType::Bool),
            Box::new([]),
        ),
        make(
            ParameterMode::Read,
            CanonicalType::Parameter { ordinal: 0 },
            Box::new([Effect::Panic]),
        ),
    ] {
        assert_eq!(
            context.compare_closed_types(&good, &bad, 64, &mut fuel(8)),
            Err(AdmissionError::TypeMismatch)
        );
    }
    let hidden = make(
        ParameterMode::Read,
        CanonicalType::Primitive(PrimitiveType::U8),
        Box::new([Effect::Panic]),
    );
    assert_eq!(
        context.compare_closed_types(&good, &hidden, 64, &mut fuel(7)),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    assert_eq!(
        context.compare_closed_types(&good, &hidden, 64, &mut fuel(8)),
        Err(AdmissionError::TypeMismatch)
    );
    assert_eq!(
        context.compare_closed_types(&good, &hidden, 32, &mut fuel(1)),
        Err(AdmissionError::ContextMismatch)
    );
}

#[test]
fn admission_substitution_preserves_nested_nominals_arrays_and_function_metadata() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_type::{FunctionParameter, ParameterMode};
    let (graph, resolved) = source_graph_target("module stable; struct Marker<T> {}", 64);
    let context = graph.nominal_context().unwrap();
    let symbol = resolved.modules()[0].symbol("Marker").unwrap().id();
    let make = |first: CanonicalType, second: CanonicalType| {
        CanonicalType::Tuple(Box::new([
            CanonicalType::Array {
                element: Box::new(first.clone()),
                length: 0,
            },
            CanonicalType::Function {
                parameters: Box::new([FunctionParameter {
                    mode: ParameterMode::Take,
                    ty: second,
                }]),
                result: Box::new(CanonicalType::Nominal {
                    symbol: symbol.into(),
                    arguments: Box::new([first]),
                }),
                effects: Box::new([Effect::Alloc, Effect::Panic]),
            },
        ]))
    };
    let template = make(
        CanonicalType::Parameter { ordinal: 0 },
        CanonicalType::Parameter { ordinal: 1 },
    );
    let arguments = [
        CanonicalType::Primitive(PrimitiveType::U8),
        CanonicalType::Primitive(PrimitiveType::Bool),
    ];
    let expected = make(arguments[0].clone(), arguments[1].clone());
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(10, 1, 4).unwrap());
    assert_eq!(
        context.instantiate_closed_type(&template, &arguments, 64, &mut budget),
        Ok(expected)
    );
    assert_eq!(
        context.instantiate_closed_type(&template, &arguments, 64, &mut budget),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(10, 1, 3).unwrap());
    assert_eq!(
        context.instantiate_closed_type(&template, &arguments, 64, &mut budget),
        Err(AdmissionError::Limit(AdmissionLimit::Depth))
    );
}

#[test]
fn closed_nominal_type_admission_is_exact_and_budgeted() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    let (graph, resolved) = source_graph_target("module stable; struct Marker<T> {}", 64);
    let context = graph.nominal_context().unwrap();
    let symbol = resolved.modules()[0].symbol("Marker").unwrap().id();
    let marker = |argument| CanonicalType::Nominal {
        symbol: symbol.into(),
        arguments: Box::new([argument]),
    };
    let good = marker(CanonicalType::Primitive(PrimitiveType::U8));
    let nested = marker(good.clone());
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(3, 1, 3).unwrap());
    assert_eq!(
        context.validate_closed_type(&nested, 64, &mut budget),
        Err(AdmissionError::Limit(AdmissionLimit::Instantiations))
    );
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(3, 2, 3).unwrap());
    assert_eq!(
        context.validate_closed_type(&nested, 64, &mut budget),
        Ok(())
    );
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1, 1, 1).unwrap());
    let unknown = CanonicalType::Nominal {
        symbol: "unknown".into(),
        arguments: Box::new([]),
    };
    assert_eq!(
        context.validate_closed_type(&unknown, 64, &mut budget),
        Err(AdmissionError::TypeMismatch)
    );
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1, 1, 2).unwrap());
    assert_eq!(
        context.validate_closed_type(
            &marker(CanonicalType::Parameter { ordinal: 0 }),
            64,
            &mut budget
        ),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    let mut exact = AdmissionBudget::new(AdmissionLimits::new(2, 1, 2).unwrap());
    assert_eq!(context.validate_closed_type(&good, 64, &mut exact), Ok(()));
    assert_eq!(
        context.validate_closed_type(&good, 64, &mut exact),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    for (nodes, instances, depth, expected) in [
        (1, 1, 2, AdmissionLimit::Nodes),
        (2, 1, 1, AdmissionLimit::Depth),
    ] {
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(nodes, instances, depth).unwrap());
        assert_eq!(
            context.validate_closed_type(&good, 64, &mut budget),
            Err(AdmissionError::Limit(expected))
        );
    }
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(8, 8, 8).unwrap());
    assert_eq!(
        context.validate_closed_type(
            &marker(CanonicalType::Parameter { ordinal: 0 }),
            64,
            &mut budget
        ),
        Err(AdmissionError::TypeMismatch)
    );
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1, 1, 1).unwrap());
    assert_eq!(
        context.validate_closed_type(&good, 32, &mut budget),
        Err(AdmissionError::ContextMismatch)
    );
    assert!(AdmissionLimits::new(0, 1, 1).is_none());
    assert!(AdmissionLimits::new(1, 0, 1).is_none());
    assert!(AdmissionLimits::new(1, 1, 0).is_none());
}

#[test]
fn checked_context_binds_function_types_to_exact_current_subjects() {
    use anvl_type::{FunctionParameter, ParameterMode};
    for target in [32, 64] {
        let (graph, resolved) = source_graph_target(
            "module stable; struct Item { field: u32, } fn inspect(item: Item) -> u32 !{} { item.field }",
            target,
        );
        let context = graph.nominal_context().unwrap();
        let item = resolved.modules()[0].symbol("Item").unwrap().id();
        let function = resolved.modules()[0].symbol("inspect").unwrap().id();
        let expected = CanonicalType::Function {
            parameters: Box::new([FunctionParameter {
                mode: ParameterMode::Read,
                ty: CanonicalType::Nominal {
                    symbol: item.into(),
                    arguments: Box::new([]),
                },
            }]),
            result: Box::new(CanonicalType::Primitive(PrimitiveType::U32)),
            effects: Box::new([]),
        };
        assert_eq!(
            context.function_type(graph.subject(function).unwrap()),
            Some(&expected)
        );
        assert_eq!(context.function_type(graph.subject(item).unwrap()), None);
        assert_eq!(context.function_type(&digest("definition-v1", 'a')), None);
        let (changed, _) = source_graph_target(
            "module stable; struct Item { field: u32, } fn inspect(item: Item) -> u32 !{} { 1_u32 }",
            target,
        );
        assert_eq!(
            changed
                .nominal_context()
                .unwrap()
                .function_type(graph.subject(function).unwrap()),
            None
        );
    }
}

#[test]
fn checked_nominal_context_retains_exact_declarations_and_target() {
    for target in [32, 64] {
        let (graph, resolved) = source_graph_target(
            "module stable; struct Item<T> { field: T, boxed: Box<T>, }",
            target,
        );
        let context = graph
            .nominal_context()
            .expect("checked materialization retains context");
        assert_eq!(context.target_pointer_width(), target);
        let symbol = resolved.modules()[0].symbol("Item").unwrap().id();
        let declaration = context.declaration(symbol).unwrap();
        assert_eq!(declaration.subject(), graph.subject(symbol).unwrap());
        assert_eq!(declaration.generic_arity(), 1);
        let anvl_type::CheckedDeclarationShape::Record(fields) = declaration.shape() else {
            panic!("record shape required")
        };
        assert_eq!(
            fields[0],
            ("field".into(), CanonicalType::Parameter { ordinal: 0 })
        );
        assert!(context.declaration("unknown").is_none());
        let boxed = anvl_spec::PRELUDE_NOMINAL_TYPES
            .iter()
            .find(|item| item.name == "Box")
            .unwrap();
        let declaration = context.declaration(boxed.symbol).unwrap();
        assert_eq!(declaration.generic_arity(), 1);
        assert!(matches!(
            declaration.shape(),
            anvl_type::CheckedDeclarationShape::Opaque
        ));
    }
    let mut raw = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context(), limits(128));
    let origin = raw
        .add_source_origin(SourceOrigin::new("raw", 1, 0, 1).unwrap())
        .unwrap();
    let root = literal(&mut raw, origin);
    raw.add_definition(DefinitionSpec::new(A, DeclarationKind::Function, root))
        .unwrap();
    assert!(raw.finish_build().unwrap().nominal_context().is_none());
}

#[test]
fn referenced_prelude_nominals_receive_current_definition_identities() {
    for target in [32, 64] {
        let (graph, _) = source_graph_target(
            "module stable; struct Item { value: Box<Result<Option<u32>, AllocError>>, }",
            target,
        );
        for builtin in anvl_spec::PRELUDE_NOMINAL_TYPES {
            let identity = graph.subject(builtin.symbol).expect(builtin.name);
            assert_eq!(identity.domain(), "definition-v2");
        }
        // Repeated references share a declaration identity, not cloned definitions.
        assert_eq!(graph.definition_count(), 5);
    }
}

#[test]
fn function_identity_binds_nominals_used_only_in_its_body() {
    for target in [32, 64] {
        let subject = |payload: &str| {
            source_subject_target(
                &format!(
                    "module stable; struct Other {{ field: {payload}, }} struct Item<T> {{ field: u32, }} fn value() -> u32 !{{}} {{ let item: Item<Other> = Item {{ field: 0_u32 }}; 0_u32 }}"
                ),
                "value",
                target,
            )
        };
        assert_ne!(
            subject("u32"),
            subject("bool"),
            "body-only nominal shape must affect its containing function at W{target}"
        );
    }
}

#[test]
fn boxed_recursive_nominal_identity_binds_shape_and_ignores_declaration_order() {
    for target in [32, 64] {
        let subject = |declarations: &str| {
            source_subject_target(&format!("module stable; {declarations}"), "Node", target)
        };
        let original = subject("struct Node { next: Box<Node>, value: u32, }");
        assert_ne!(
            original,
            subject("struct Node { next: Box<Node>, value: bool, }")
        );
        assert_eq!(
            subject("struct Node { next: Box<Other>, } struct Other { next: Box<Node>, }"),
            subject("struct Other { next: Box<Node>, } struct Node { next: Box<Other>, }")
        );
    }
}

#[test]
fn enum_identity_distinguishes_payload_kinds_names_and_order() {
    for target in [32, 64] {
        let mut identities = std::collections::BTreeSet::new();
        for declaration in [
            "enum Item { A, B, }",
            "enum Item { A(), B, }",
            "enum Item { A {}, B, }",
            "enum Item { C, B, }",
            "enum Item { B, A, }",
        ] {
            let source = format!("module stable; {declaration}");
            assert!(
                identities.insert(source_subject_target(&source, "Item", target)),
                "{target}: {declaration}"
            );
        }
    }
}

#[test]
fn nominal_generic_identity_preserves_arity_and_parameter_ordinals() {
    for target in [32, 64] {
        let subject = |declaration: &str| {
            source_subject_target(&format!("module stable; {declaration}"), "Item", target)
        };
        assert_eq!(
            subject("struct Item<T> { value: T, }"),
            subject("struct Item<U> { value: U, }")
        );
        assert_ne!(
            subject("struct Item<T> { value: u32, }"),
            subject("struct Item<T, U> { value: u32, }")
        );
        assert_ne!(
            subject("struct Item<T, U> { value: T, }"),
            subject("struct Item<T, U> { value: U, }")
        );
    }
}

#[test]
fn contextual_float_integer_literals_bind_value_and_ignore_equivalent_spelling() {
    for target in [32, 64] {
        for primitive in ["f32", "f64"] {
            let source =
                |literal| format!("module stable; fn value() -> {primitive} !{{}} {{ {literal} }}");
            let one = source_subject_target(&source("1"), "value", target);
            let two = source_subject_target(&source("2"), "value", target);
            assert_ne!(
                one, two,
                "{primitive}, W{target}: distinct values lost their identity"
            );
            assert_eq!(
                one,
                source_subject_target(&source("1.0"), "value", target),
                "{primitive}, W{target}: spelling is not semantic content"
            );
        }
    }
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
