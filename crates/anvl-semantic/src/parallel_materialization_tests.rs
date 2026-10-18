use super::*;
use anvl_resolve::{ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{CheckMode, ConstConfig, PatternConfig, TypeLimits, check_modules};
use std::num::NonZeroUsize;

#[test]
fn definition_workers_preserve_order_identities_and_finite_limit_failures() {
    let mut text = String::from("module main;\n");
    for index in 0..64 {
        text.push_str(&format!(
            "fn func{index}(read n: u64) -> u64 !{{panic}} {{ let a = [n, {index}_u64]; a[0_usize] + a[1_usize] }}\n"
        ));
    }
    text.push_str("fn main() -> u64 !{panic} { func0(2_u64) + func63(3_u64) }\n");
    let source = SourceText::new(text.into_bytes());
    let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(
            1 << 20,
            1 << 20,
            256,
            TreeLimits::new(1 << 20, 1 << 20, 256),
        ),
    )
    .unwrap();
    let inputs = [ModuleInput::new("pkg:test", "main", &parsed)];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(1, 128, 64, 10_000, 64, 1 << 20)).unwrap();
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(256, 10_000_000, 65_536, 262_144, 128, 262_144, 67_108_864).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let root = parsed.root().view();
    let reference_index = syntax_span_index(&all_syntax_nodes(&root));
    let streamed_index = syntax_span_index_from_root(&root);
    assert_eq!(reference_index.len(), streamed_index.len());
    for (span, expected) in reference_index {
        assert_eq!(streamed_index[&span].id(), expected.id());
    }
    let descriptor = |domain, value: &str| {
        DigestDescriptor::parse(
            "anvl-digest/1",
            domain,
            "sha256",
            value.strip_prefix("sha256:").unwrap(),
        )
        .unwrap()
    };
    let context = HashContext::new(
        anvl_spec::EDITION,
        "anvl-semantic/1",
        descriptor("anvl-rule-set-v1", anvl_spec::RULE_SET_HASH),
        descriptor(
            "anvl-semantic-configuration-v1",
            anvl_spec::SEMANTIC_CONFIGURATION_HASH,
        ),
    )
    .unwrap();
    let base = SemanticLimits::new(
        1024,
        65536,
        262144,
        1 << 24,
        65536,
        262144,
        256,
        262144,
        1 << 24,
        1 << 24,
        256,
        128,
        65536,
        1 << 24,
    )
    .unwrap();
    let run = |limits, workers| {
        materialize_checked_modules_with_workers(
            &inputs,
            &resolved,
            &checked,
            context.clone(),
            limits,
            64,
            1,
            NonZeroUsize::new(workers).unwrap(),
        )
    };
    let serial = run(base, 1).unwrap();
    let reference = materialize_checked_modules_inner(
        &inputs,
        &resolved,
        &checked,
        context.clone(),
        base,
        64,
        1,
        NonZeroUsize::MIN,
        false,
    )
    .unwrap();
    assert_eq!(
        reference.inspection_json().unwrap(),
        serial.inspection_json().unwrap()
    );
    assert_eq!(serial.definition_count(), 65);
    assert!(serial.nodes().len() >= 64 * 8);
    for workers in [2, 3, 7] {
        assert_eq!(
            serial.inspection_json().unwrap(),
            run(base, workers).unwrap().inspection_json().unwrap()
        );
    }
    for (limits, expected) in [
        (
            SemanticLimits {
                max_nodes: 37,
                ..base
            },
            GraphLimit::Nodes,
        ),
        (
            SemanticLimits {
                max_nodes: serial.nodes().len() - 1,
                ..base
            },
            GraphLimit::Nodes,
        ),
        (
            SemanticLimits {
                max_child_edges: 37,
                ..base
            },
            GraphLimit::ChildEdges,
        ),
        (
            SemanticLimits {
                max_property_bytes: 37,
                ..base
            },
            GraphLimit::PropertyBytes,
        ),
        (
            SemanticLimits {
                max_provenance_records: 37,
                ..base
            },
            GraphLimit::ProvenanceRecords,
        ),
        (
            SemanticLimits {
                max_definitions: 37,
                ..base
            },
            GraphLimit::Definitions,
        ),
        (
            SemanticLimits {
                max_transcript_bytes: 37,
                ..base
            },
            GraphLimit::TranscriptBytes,
        ),
    ] {
        for workers in [1, 2, 3, 7] {
            assert_eq!(
                run(limits, workers).unwrap_err(),
                SemanticError::LimitExceeded(expected)
            );
        }
    }
}
