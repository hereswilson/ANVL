#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::mem::size_of_val;
use std::time::Instant;

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CheckMode, CheckedGraph, ConstConfig, PatternConfig, PatternMetrics, TypeLimits, check_modules,
};

const FUNCTIONS: usize = 128;

fn type_limits() -> TypeLimits {
    TypeLimits::new(256, 8_000_000, 8_192, 8_192, 8_192, 8_192, 8 << 20).expect("valid type limits")
}

fn resolve_limits() -> ResolveLimits {
    ResolveLimits::new(64, 8_192, 8_192, 8_000_000, 8_192, 8 << 20)
}

fn corpus_source() -> String {
    let mut source = String::from(
        "module measure; enum State<T> { Empty, Full(T), Pair(T, T), Named { left: T, right: T, }, }",
    );
    for index in 0..FUNCTIONS {
        source.push_str(&format!(
            " fn f{index:03}(take value: State<bool>) -> bool {{ match value {{ State::Empty => false, State::Full(true) => true, State::Full(false) => false, State::Pair(true, true) => true, State::Pair(true, false) => false, State::Pair(false, true) => false, State::Pair(false, false) => false, State::Named {{ left: true, .. }} => true, State::Named {{ left: false, .. }} => false, }} }}"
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
    let resolved = resolve_graph(&inputs, resolve_limits()).expect("resolve corpus");
    check_modules(
        &inputs,
        &resolved,
        type_limits(),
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
    let arms = ["Maybe::Some(true) => true,", "Maybe::None => false,"];
    let mut signatures = BTreeSet::new();
    for rotation in 0..64 {
        let source = format!(
            "module measure; enum Maybe<T> {{ Some(T), None, }} fn f(take value: Maybe<bool>) -> bool {{ match value {{ {} {} }} }}",
            arms[rotation % arms.len()],
            arms[(rotation + 1) % arms.len()]
        );
        let checked = check_source(&source);
        let facts = checked
            .diagnostics()
            .iter()
            .map(|diagnostic| {
                format!(
                    "{}:{}",
                    diagnostic.code(),
                    diagnostic.pattern_witness().unwrap_or("")
                )
            })
            .collect::<Vec<_>>();
        signatures.insert(facts.join(","));
    }
    signatures.len()
}

fn main() {
    let source_text = corpus_source();
    for _ in 0..10 {
        assert!(check_source(&source_text).is_build_accepted());
    }

    let mut samples = Vec::with_capacity(51);
    let mut metrics = PatternMetrics::default();
    let mut retained_proxy = 0;
    for _ in 0..51 {
        let started = Instant::now();
        let checked = check_source(&source_text);
        samples.push(started.elapsed().as_nanos());
        assert!(checked.is_build_accepted());
        metrics = checked.pattern_metrics();
        retained_proxy = retained_state_proxy(&checked);
    }
    samples.sort_unstable();
    let distinct_signatures = diagnostic_stability();
    let context = format!(
        "matches={};arms={};steps={};depth={};cells={};witness_nodes={};diagnostics=0;complete=true",
        metrics.matches,
        metrics.arms,
        metrics.specialization_steps,
        metrics.maximum_pattern_depth,
        metrics.maximum_live_matrix_cells,
        metrics.witness_nodes,
    );
    println!(
        "{{\"schema\":\"anvl-pattern-measurement/0.4.1\",\"scope\":\"parse_resolve_and_checked_pattern_analysis\",\"functions\":{FUNCTIONS},\"samples\":{},\"median_ns\":{},\"matches\":{},\"arms\":{},\"specialization_steps\":{},\"maximum_pattern_depth\":{},\"maximum_live_matrix_cells\":{},\"witness_nodes\":{},\"witnesses\":{},\"retained_state_proxy_bytes\":{},\"diagnostic_permutations\":64,\"distinct_diagnostic_signatures\":{},\"agent_context_bytes\":{},\"agent_context_complete\":true}}",
        samples.len(),
        samples[samples.len() / 2],
        metrics.matches,
        metrics.arms,
        metrics.specialization_steps,
        metrics.maximum_pattern_depth,
        metrics.maximum_live_matrix_cells,
        metrics.witness_nodes,
        metrics.witnesses,
        retained_proxy,
        distinct_signatures,
        context.len(),
    );
}
