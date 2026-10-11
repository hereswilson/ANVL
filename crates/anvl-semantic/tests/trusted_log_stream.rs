//! LOG-004: authenticated declarations, not executable code or host grants.
use anvl_resolve::{
    ModuleInput, ResolveLimits, ResolvedGraph, TrustedLogStream, resolve_graph,
    resolve_graph_with_log_stream,
};
use anvl_semantic::{
    DigestDescriptor, GraphLimit, HashContext, ProvenanceOrigin, SemanticError, SemanticKind,
    SemanticLimits, materialize_checked_modules,
};
use anvl_syntax::{LexLimits, ParseLimits, Parsed, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, CheckedGraph, ConstConfig, Effect, FunctionParameter, ParameterMode,
    PatternConfig, PrimitiveType, TypeLimits, check_modules,
};
use sha2::{Digest, Sha256};

const TYPES: &str = include_str!("../../../examples/log-analysis/log-stream-0.1/types.anvl");
const CATALOG: &[u8] =
    include_bytes!("../../../examples/log-analysis/log-stream-0.1/bindings.json");
const PACKAGE: &str = "pkg:anvl-log-stream-0.1";
const RESOLVE: ResolveLimits = ResolveLimits::new(8, 64, 64, 100_000, 64, 65_536);

fn parsed(text: &str) -> Parsed {
    let source = SourceText::new(text.as_bytes().to_vec());
    let lexical = lex(&source, LexLimits::new(16_384)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(10_000, 10_000, 128, TreeLimits::new(16_384, 10_000, 128)),
    )
    .unwrap();
    assert!(parsed.is_build_accepted());
    parsed
}

fn checked(inputs: &[ModuleInput<'_>], resolved: &ResolvedGraph, width: u16) -> CheckedGraph {
    let checked = check_modules(
        inputs,
        resolved,
        TypeLimits::new(64, 10_000, 64, 256, 128, 2_000, 65_536).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(width).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    checked
}

fn context() -> HashContext {
    let descriptor = |domain, hash: &str| {
        DigestDescriptor::parse(
            "anvl-digest/1",
            domain,
            "sha256",
            hash.strip_prefix("sha256:").unwrap(),
        )
        .unwrap()
    };
    HashContext::new(
        anvl_spec::EDITION,
        "anvl-semantic/1",
        descriptor("anvl-rule-set-v1", anvl_spec::RULE_SET_HASH),
        descriptor(
            "anvl-semantic-configuration-v1",
            anvl_spec::SEMANTIC_CONFIGURATION_HASH,
        ),
    )
    .unwrap()
}

fn limits(
    definitions: usize,
    nodes: usize,
    properties: usize,
    provenance: usize,
) -> SemanticLimits {
    SemanticLimits::new(
        definitions,
        nodes,
        256,
        properties,
        provenance,
        256,
        64,
        256,
        32_768,
        65_536,
        64,
        128,
        128,
        65_536,
    )
    .unwrap()
}

fn generous() -> SemanticLimits {
    limits(64, 128, 4096, 128)
}

fn trusted(inputs: &[ModuleInput<'_>]) -> ResolvedGraph {
    resolve_graph_with_log_stream(
        inputs,
        RESOLVE,
        &TrustedLogStream::authenticate(TYPES.as_bytes(), CATALOG).unwrap(),
    )
    .unwrap()
}

#[test]
fn rejects_both_profile_mismatches_on_identical_pure_inputs() {
    let library = parsed(TYPES);
    let app = parsed("module main; fn main() -> u8 !{} { 1_u8 }");
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &library),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let ordinary = resolve_graph(&inputs, RESOLVE).unwrap();
    let trusted = trusted(&inputs);
    for width in [32, 64] {
        let ordinary_checked = checked(&inputs, &ordinary, width);
        let trusted_checked = checked(&inputs, &trusted, width);
        for (resolver, checker) in [(&ordinary, &trusted_checked), (&trusted, &ordinary_checked)] {
            assert!(
                inputs
                    .iter()
                    .all(|input| resolver.matches_source(*input) && checker.matches_source(*input))
            );
            assert!(
                matches!(
                    materialize_checked_modules(
                        &inputs,
                        resolver,
                        checker,
                        context(),
                        generous(),
                        width,
                        1
                    ),
                    Err(SemanticError::IncompleteBuild)
                ),
                "crossed profiles must fail before materialization at W{width}"
            );
        }
        for (resolver, checker) in [(&ordinary, &ordinary_checked), (&trusted, &trusted_checked)] {
            let graph = materialize_checked_modules(
                &inputs,
                resolver,
                checker,
                context(),
                generous(),
                width,
                1,
            )
            .unwrap();
            assert!(graph.nominal_context().is_some());
            assert!(!graph.is_executable());
        }
    }
}

#[test]
fn rejects_ambiguous_module_paths_and_duplicate_supplied_inputs() {
    for same_path in [true, false] {
        let first = parsed("module alpha; fn first() -> u8 !{} { 1_u8 }");
        let second = parsed(if same_path {
            "module alpha; fn second() -> u8 !{} { 2_u8 }"
        } else {
            "module beta; fn second() -> u8 !{} { 2_u8 }"
        });
        let inputs = [
            ModuleInput::new("pkg:first", "alpha", &first),
            ModuleInput::new(
                "pkg:second",
                if same_path { "alpha" } else { "beta" },
                &second,
            ),
        ];
        let resolved = resolve_graph(&inputs, RESOLVE).unwrap();
        for width in [32, 64] {
            let checker = checked(&inputs, &resolved, width);
            let supplied = if same_path {
                inputs
            } else {
                [inputs[0], inputs[0]]
            };
            assert!(
                matches!(
                    materialize_checked_modules(
                        &supplied,
                        &resolved,
                        &checker,
                        context(),
                        generous(),
                        width,
                        1
                    ),
                    Err(SemanticError::IncompleteBuild)
                ),
                "ambiguous or repeated module paths must fail at W{width}"
            );
            if !same_path {
                assert!(
                    materialize_checked_modules(
                        &inputs,
                        &resolved,
                        &checker,
                        context(),
                        generous(),
                        width,
                        1
                    )
                    .is_ok()
                );
            }
        }
    }
}

#[test]
fn rejects_checker_superset_even_when_every_supplied_source_matches() {
    let original = parsed("module alpha; fn first() -> u8 !{} { 1_u8 }");
    let inputs = [ModuleInput::new("pkg:first", "alpha", &original)];
    let resolved = resolve_graph(&inputs, RESOLVE).unwrap();
    for same_path in [true, false] {
        let extra = parsed(if same_path {
            "module alpha; fn second() -> u8 !{} { 2_u8 }"
        } else {
            "module beta; fn second() -> u8 !{} { 2_u8 }"
        });
        let wider = [
            inputs[0],
            ModuleInput::new(
                "pkg:extra",
                if same_path { "alpha" } else { "beta" },
                &extra,
            ),
        ];
        let wider_resolved = resolve_graph(&wider, RESOLVE).unwrap();
        for width in [32, 64] {
            let wider_checked = checked(&wider, &wider_resolved, width);
            assert!(wider_checked.matches_source(inputs[0]));
            assert!(
                matches!(
                    materialize_checked_modules(
                        &inputs,
                        &resolved,
                        &wider_checked,
                        context(),
                        generous(),
                        width,
                        1
                    ),
                    Err(SemanticError::IncompleteBuild)
                ),
                "an omitted checker module must not contribute facts at W{width}"
            );
            let exact = checked(&inputs, &resolved, width);
            assert!(
                materialize_checked_modules(
                    &inputs,
                    &resolved,
                    &exact,
                    context(),
                    generous(),
                    width,
                    1
                )
                .is_ok()
            );
        }
    }
}

// Independent TLV framing, following the published node-v1 transcript. This
// oracle never reads a production node's payload/signature to construct itself.
fn field(tag: u8, bytes: &[u8]) -> Vec<u8> {
    [
        vec![tag],
        u32::try_from(bytes.len()).unwrap().to_be_bytes().to_vec(),
        bytes.to_vec(),
    ]
    .concat()
}
fn list(tag: u8, items: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = u32::try_from(items.len()).unwrap().to_be_bytes().to_vec();
    for item in items {
        bytes.extend(field(0, item));
    }
    field(tag, &bytes)
}
fn descriptor(domain: &str, digest: &str) -> Vec<u8> {
    ["anvl-digest/1", domain, "sha256", digest]
        .into_iter()
        .flat_map(|part| {
            [
                u32::try_from(part.len()).unwrap().to_be_bytes().to_vec(),
                part.as_bytes().to_vec(),
            ]
            .concat()
        })
        .collect()
}
fn expected_flush_hash(symbol: &str, result_symbol: &str) -> String {
    let primitive = [field(1, b"primitive"), field(2, b"u8")].concat();
    let parameter = [field(1, b"read"), field(2, &primitive)].concat();
    let result = [
        field(1, b"nominal"),
        field(2, result_symbol.as_bytes()),
        list(3, &[]),
    ]
    .concat();
    let signature = [
        field(1, b"function"),
        list(2, &[parameter]),
        field(3, &result),
        list(4, &[b"io".to_vec()]),
    ]
    .concat();
    let payload = b"log-stream-0.1:flush:8920f3a706be6911c87c82aa374673e85622a8b7a6c0ddbbc2473d5f24874cda:d1edcd05344328daa10afd5c61b8daf666725d222db2bf0c31982bead51b56b3";
    let bytes = [
        field(1, b"anvl-semantic-hash/1"),
        field(2, b"node-v1"),
        field(3, anvl_spec::EDITION.as_bytes()),
        field(4, b"anvl-semantic/1"),
        field(
            5,
            &descriptor(
                "anvl-rule-set-v1",
                anvl_spec::RULE_SET_HASH.strip_prefix("sha256:").unwrap(),
            ),
        ),
        field(
            6,
            &descriptor(
                "anvl-semantic-configuration-v1",
                anvl_spec::SEMANTIC_CONFIGURATION_HASH
                    .strip_prefix("sha256:")
                    .unwrap(),
            ),
        ),
        field(0x40, b"reference"),
        field(0x41, &signature),
        list(0x42, &[b"io".to_vec()]),
        field(0x43, b"value"),
        field(0x44, b"none"),
        field(0x45, symbol.as_bytes()),
        field(0x47, payload),
        list(0x48, &[]),
    ]
    .concat();
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn alias_preserves_bodyless_signature_content_and_transitive_dependencies() {
    let library = parsed(TYPES);
    let app = parsed(
        "module main; use log_stream::flush as finish; use log_stream::FlushResult; fn main() -> FlushResult !{io} { finish(1_u8) }",
    );
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &library),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let resolved = trusted(&inputs);
    let lib = resolved.module(PACKAGE, "log_stream").unwrap();
    let flush = lib.symbol("flush").unwrap().id();
    let result = lib.symbol("FlushResult").unwrap().id();
    let failure = lib.symbol("IoFailure").unwrap().id();
    let entry = resolved
        .module("pkg:cli", "main")
        .unwrap()
        .symbol("main")
        .unwrap()
        .id();
    for width in [32, 64] {
        let checker = checked(&inputs, &resolved, width);
        let graph = materialize_checked_modules(
            &inputs,
            &resolved,
            &checker,
            context(),
            generous(),
            width,
            1,
        )
        .unwrap();
        assert!(graph.is_elaborated());
        assert!(!graph.is_executable());
        let expected = CanonicalType::Function {
            parameters: vec![FunctionParameter {
                mode: ParameterMode::Read,
                ty: CanonicalType::Primitive(PrimitiveType::U8),
            }]
            .into(),
            result: Box::new(CanonicalType::Nominal {
                symbol: result.into(),
                arguments: Box::new([]),
            }),
            effects: vec![Effect::Io].into(),
        };
        let context = graph.nominal_context().unwrap();
        let subject = graph.subject(flush).unwrap();
        assert_eq!(context.function_type(subject), Some(&expected));
        assert_eq!(
            context.function_parameter_copy(subject),
            Some([true].as_slice())
        );
        let declarations = graph
            .nodes()
            .iter()
            .filter(|node| {
                node.resolved_symbol() == Some(flush)
                    && node.children().is_empty()
                    && matches!(
                        &graph.provenance()[node.provenance().get()],
                        ProvenanceOrigin::Derived { .. }
                    )
            })
            .collect::<Vec<_>>();
        assert_eq!(declarations.len(), 1);
        let declaration = declarations[0];
        assert_eq!(declaration.kind(), SemanticKind::Reference);
        assert_eq!(declaration.ty(), &expected);
        assert_eq!(declaration.effects(), [Effect::Io]);
        assert_eq!(
            declaration.content_hash().digest(),
            expected_flush_hash(flush, result)
        );
        let projection = graph.definition_projection(entry, 128).unwrap();
        let mut expected_dependencies = vec![entry, flush, result, failure];
        expected_dependencies.sort_unstable();
        assert!(projection.completeness().complete());
        assert_eq!(projection.symbols(), expected_dependencies);
        let projection = graph.definition_projection(flush, 128).unwrap();
        let mut expected_dependencies = vec![flush, result, failure];
        expected_dependencies.sort_unstable();
        assert!(projection.completeness().complete());
        assert_eq!(projection.symbols(), expected_dependencies);
    }
}

#[test]
fn bodyless_declarations_charge_exact_existing_graph_budgets() {
    let library = parsed(TYPES);
    let inputs = [ModuleInput::new(PACKAGE, "log_stream", &library)];
    let resolved = trusted(&inputs);
    // Four source enums + three bodyless functions. Each external payload is
    // profile(14) + operation(10/11/5) + three colons + two 64-byte hex digests.
    // Thus seven nodes/definitions/provenance records, 155+156+150=461 bytes.
    for width in [32, 64] {
        let checker = checked(&inputs, &resolved, width);
        let exact = materialize_checked_modules(
            &inputs,
            &resolved,
            &checker,
            context(),
            limits(7, 7, 461, 7),
            width,
            1,
        )
        .unwrap();
        assert_eq!(exact.nodes().len(), 7);
        assert_eq!(exact.definition_count(), 7);
        assert_eq!(exact.provenance().len(), 7);
        for (budget, exhausted) in [
            (limits(6, 7, 461, 7), GraphLimit::Definitions),
            (limits(7, 6, 461, 7), GraphLimit::Nodes),
            (limits(7, 7, 460, 7), GraphLimit::PropertyBytes),
            (limits(7, 7, 461, 6), GraphLimit::ProvenanceRecords),
        ] {
            assert!(
                matches!(materialize_checked_modules(&inputs, &resolved, &checker, context(), budget, width, 1), Err(SemanticError::LimitExceeded(actual)) if actual == exhausted),
                "expected {exhausted:?} at W{width}"
            );
        }
    }
}
