#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::mem::size_of_val;
use std::time::Instant;

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{CheckMode, CheckedGraph, ConstConfig, PatternConfig, TypeLimits, check_modules};

const FUNCTIONS: usize = 128;

fn corpus_source() -> String {
    let mut source = String::from(
        "module measure; fn allocate() -> unit { let allocation = try_box(1_u8); () }",
    );
    for index in 0..FUNCTIONS {
        let next = (index + 1) % FUNCTIONS;
        source.push_str(&format!(
            " fn f{index:03}() -> unit requires true; {{ f{next:03}();{} }}",
            if index + 1 == FUNCTIONS {
                " allocate();"
            } else {
                ""
            }
        ));
    }
    source
}

fn check_source(source_text: &str) -> CheckedGraph {
    let source = SourceText::new(source_text.as_bytes());
    let lexed = lex(&source, LexLimits::new(16 << 20)).expect("lex corpus");
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            16 << 20,
            16 << 20,
            512,
            TreeLimits::new(16 << 20, 16 << 20, 512),
        ),
    )
    .expect("parse corpus");
    assert!(parsed.is_build_accepted(), "measurement corpus must parse");
    let inputs = [ModuleInput::new("pkg:measure", "measure", &parsed)];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(64, 8_192, 8_192, 8_000_000, 8_192, 8 << 20),
    )
    .expect("resolve corpus");
    check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(256, 8_000_000, 8_192, 8_192, 8_192, 8_192, 8 << 20).expect("type limits"),
        CheckMode::Build,
        ConstConfig::core0(64).expect("target configuration"),
        PatternConfig::core0(),
    )
    .expect("check corpus")
}

fn retained_state_proxy(checked: &CheckedGraph) -> usize {
    size_of_val(checked)
        + size_of_val(checked.declarations())
        + checked
            .declarations()
            .iter()
            .map(|declaration| declaration.symbol().len())
            .sum::<usize>()
        + checked
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.expression().len())
            .sum::<usize>()
}

fn diagnostic_stability() -> usize {
    let mut signatures = BTreeSet::new();
    for index in 0..64 {
        let source = format!(
            "module measure; fn leaf{index:02}() -> unit {{ panic(\"x\"); }} fn bad{index:02}() -> unit !{{}} {{ leaf{index:02}(); }}"
        );
        let checked = check_source(&source);
        let diagnostic = &checked.diagnostics()[0];
        signatures.insert(format!(
            "{}:{}:{}:{}",
            diagnostic.code(),
            diagnostic.reason().unwrap_or("none"),
            diagnostic.effect_excess().map_or(0, <[_]>::len),
            diagnostic.effect_causal_path().map_or(0, <[_]>::len),
        ));
    }
    signatures.len()
}

fn main() {
    let source_text = corpus_source();
    for _ in 0..5 {
        assert!(check_source(&source_text).is_build_accepted());
    }
    let mut samples = Vec::with_capacity(31);
    let mut checked = check_source(&source_text);
    for _ in 0..31 {
        let started = Instant::now();
        checked = check_source(&source_text);
        samples.push(started.elapsed().as_nanos());
        assert!(checked.is_build_accepted());
    }
    samples.sort_unstable();
    let metrics = checked.effect_metrics();
    let retained_proxy = retained_state_proxy(&checked);
    let operations = checked.metrics().operations;
    let distinct_signatures = diagnostic_stability();
    println!(
        "{{\"schema\":\"anvl-effect-measurement/0.4.1\",\"scope\":\"parse_resolve_type_and_private_effect_contract_resource_analysis\",\"functions\":{},\"samples\":{},\"median_ns\":{},\"checking_operations\":{},\"effect_functions\":{},\"call_edges\":{},\"effect_insertions\":{},\"worklist_visits\":{},\"contracts_proved\":{},\"contracts_checked\":{},\"infallible_allocations\":{},\"fallible_allocations\":{},\"retained_state_proxy_bytes\":{},\"diagnostic_permutations\":64,\"distinct_diagnostic_signatures\":{},\"dependencies_added\":0}}",
        FUNCTIONS + 1,
        samples.len(),
        samples[samples.len() / 2],
        operations,
        metrics.functions,
        metrics.call_edges,
        metrics.effect_insertions,
        metrics.worklist_visits,
        metrics.contracts_proved,
        metrics.contracts_checked,
        metrics.infallible_allocations,
        metrics.fallible_allocations,
        retained_proxy,
        distinct_signatures,
    );
}
