#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::mem::size_of_val;
use std::time::Instant;

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{CheckMode, CheckedGraph, ConstConfig, ConstMetrics, TypeLimits, check_modules};

const CONSTANTS: usize = 256;

fn type_limits() -> TypeLimits {
    TypeLimits::new(128, 4_000_000, 1_024, 4_096, 1_024, 4_096, 1 << 20).expect("valid type limits")
}

fn resolve_limits() -> ResolveLimits {
    ResolveLimits::new(64, 4_096, 4_096, 4_000_000, 4_096, 1 << 20)
}

fn corpus_source() -> String {
    let mut source = String::from("module measure; struct Pair { left: u64, right: u64, }");
    source.push_str(" const c000: u64 = 1_u64;");
    for index in 1..CONSTANTS {
        source.push_str(&format!(
            " const c{index:03}: u64 = c{:03} + 1_u64;",
            index - 1
        ));
    }
    source.push_str(" const pair: Pair = Pair { right: c255, left: c000, };");
    source.push_str(" const guarded: bool = false && (1_i8 / 0_i8 == 0_i8);");
    source.push_str(" const maximum: usize = usize::MAX;");
    source
}

fn check_source(source: &str) -> CheckedGraph {
    let source = SourceText::new(source.as_bytes().to_vec());
    let lexed = lex(&source, LexLimits::new(1 << 20)).expect("lex corpus");
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            1 << 20,
            1 << 20,
            512,
            TreeLimits::new(1 << 20, 1 << 20, 512),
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
        anvl_type::PatternConfig::core0(),
    )
    .expect("check corpus")
}

fn retained_state_proxy(checked: &CheckedGraph) -> usize {
    size_of_val(checked.constants())
        + checked
            .constants()
            .iter()
            .map(|constant| {
                constant.symbol().len()
                    + constant.kind().len()
                    + constant
                        .ty()
                        .expect("constant type")
                        .canonical_bytes(128)
                        .expect("canonical type")
                        .len()
                    + 16
            })
            .sum::<usize>()
}

fn diagnostic_stability() -> usize {
    let declarations = [
        "const overflow: u8 = 255_u8 + 1_u8;",
        "const dependent: u8 = overflow + 1_u8;",
        "const divide: i8 = 1_i8 / 0_i8;",
        "const independent: u8 = 4_u8 + 5_u8;",
    ];
    let mut signatures = BTreeSet::new();
    for rotation in 0..64 {
        let mut source = String::from("module measure;");
        for offset in 0..declarations.len() {
            source.push(' ');
            source.push_str(declarations[(rotation + offset) % declarations.len()]);
        }
        let checked = check_source(&source);
        let mut facts = checked
            .diagnostics()
            .iter()
            .map(|diagnostic| {
                format!(
                    "{}:{}",
                    diagnostic.code(),
                    diagnostic.constant_failure().unwrap_or("")
                )
            })
            .collect::<Vec<_>>();
        facts.sort_unstable();
        signatures.insert(format!(
            "{}|{}|{}",
            checked.constant_count(),
            checked.is_build_accepted(),
            facts.join(",")
        ));
    }
    signatures.len()
}

fn main() {
    let source = SourceText::new(corpus_source().into_bytes());
    let lexed = lex(&source, LexLimits::new(1 << 20)).expect("lex corpus");
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            1 << 20,
            1 << 20,
            512,
            TreeLimits::new(1 << 20, 1 << 20, 512),
        ),
    )
    .expect("parse corpus");
    assert!(parsed.is_build_accepted());
    let inputs = [ModuleInput::new("pkg:measure", "measure", &parsed)];
    let resolved = resolve_graph(&inputs, resolve_limits()).expect("resolve corpus");
    let config = ConstConfig::core0(64).expect("target configuration");

    for _ in 0..10 {
        let checked = check_modules(
            &inputs,
            &resolved,
            type_limits(),
            CheckMode::Build,
            config,
            anvl_type::PatternConfig::core0(),
        )
        .expect("warmup");
        assert!(checked.is_build_accepted());
    }

    let mut samples = Vec::with_capacity(51);
    let mut metrics = ConstMetrics::default();
    let mut constant_count = 0;
    let mut retained_proxy = 0;
    for _ in 0..51 {
        let started = Instant::now();
        let checked = check_modules(
            &inputs,
            &resolved,
            type_limits(),
            CheckMode::Build,
            config,
            anvl_type::PatternConfig::core0(),
        )
        .expect("measurement");
        samples.push(started.elapsed().as_nanos());
        assert!(checked.is_build_accepted());
        metrics = checked.const_metrics();
        constant_count = checked.constant_count();
        retained_proxy = retained_state_proxy(&checked);
    }
    samples.sort_unstable();
    let context = format!(
        "constants={constant_count};ops={};edges={};depth={};values={};diagnostics=0;complete=true",
        metrics.operation_steps,
        metrics.dependency_edges,
        metrics.maximum_expression_depth,
        metrics.materialized_value_nodes,
    );
    println!(
        "{{\"schema\":\"anvl-constant-measurement/0.4.1\",\"scope\":\"checked_semantics_over_preparsed_resolved_cst\",\"source_constants\":{},\"evaluated_constants\":{},\"samples\":{},\"median_ns\":{},\"operation_steps\":{},\"dependency_edges\":{},\"maximum_expression_depth\":{},\"materialized_value_nodes\":{},\"causal_path_entries\":{},\"retained_state_proxy_bytes\":{},\"diagnostic_permutations\":64,\"distinct_diagnostic_signatures\":{},\"agent_context_bytes\":{},\"agent_context_complete\":true}}",
        CONSTANTS + 3,
        constant_count,
        samples.len(),
        samples[samples.len() / 2],
        metrics.operation_steps,
        metrics.dependency_edges,
        metrics.maximum_expression_depth,
        metrics.materialized_value_nodes,
        metrics.causal_path_entries,
        retained_proxy,
        diagnostic_stability(),
        context.len(),
    );
}
