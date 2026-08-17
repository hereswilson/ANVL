use std::time::Instant;

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_semantic::{DigestDescriptor, HashContext, SemanticLimits, materialize_checked_modules};
use anvl_spec::{EDITION, RULE_SET_HASH, SEMANTIC_CONFIGURATION_HASH};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{CheckMode, ConstConfig, PatternConfig, TypeLimits, check_modules};

fn descriptor(domain: &str, qualified: &str) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        domain,
        "sha256",
        qualified.strip_prefix("sha256:").unwrap(),
    )
    .unwrap()
}

fn main() {
    let source = SourceText::new(
        b"module measure; pub fn add(read left: u8, read right: u8) -> u8 !{panic} { left + right } fn allocate(take value: u8) -> unit { let item = box(take value); () } fn guarded() -> unit !{panic} requires true; { () }"
            .to_vec(),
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
    let inputs = [ModuleInput::new("pkg:measure", "measure", &parsed)];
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
    let limits = SemanticLimits::new(
        64,
        512,
        2048,
        64 * 1024,
        512,
        2048,
        64,
        2048,
        256 * 1024,
        256 * 1024,
        128,
        128,
        512,
        512 * 1024,
    )
    .unwrap();

    let iterations = 101_u64;
    let mut elapsed = Vec::with_capacity(iterations as usize);
    let mut last = None;
    for _ in 0..iterations {
        let start = Instant::now();
        let graph = materialize_checked_modules(
            &inputs,
            &resolved,
            &checked,
            context.clone(),
            limits,
            64,
            1,
        )
        .unwrap();
        elapsed.push(start.elapsed().as_nanos());
        last = Some(graph);
    }
    elapsed.sort_unstable();
    let graph = last.unwrap();
    let inspection_bytes = graph.inspection_json().unwrap().len();
    let add = resolved.modules()[0].symbol("add").unwrap().id();
    println!(
        "{{\"schema\":\"anvl-semantic-measurement/1\",\"timing_scope\":\"semantic_materialization_only\",\"iterations\":{iterations},\"median_elapsed_ns\":{},\"minimum_elapsed_ns\":{},\"maximum_elapsed_ns\":{},\"source_bytes\":{},\"definitions\":{},\"nodes\":{},\"provenance_records\":{},\"inspection_bytes\":{},\"add_subject\":\"{}\"}}",
        elapsed[elapsed.len() / 2],
        elapsed[0],
        elapsed[elapsed.len() - 1],
        source.bytes().len(),
        graph.definition_count(),
        graph.nodes().len(),
        graph.provenance().len(),
        inspection_bytes,
        graph.subject(add).unwrap().digest(),
    );
}
