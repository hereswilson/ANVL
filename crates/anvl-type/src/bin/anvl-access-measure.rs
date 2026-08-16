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
        "module measure; struct Pair { left: u8, right: u8, } fn split(inout left: u8, inout right: u8) -> unit !{} { left = 1; right = 2; }",
    );
    for index in 0..FUNCTIONS {
        source.push_str(&format!(
            " fn f{index:03}(take source: Pair, take array_source: [u8; 4]) -> unit !{{}} {{ var pair = take source; var values = take array_source; split(inout pair.left, inout pair.right); split(inout values[1 + 1], inout values[3]); }}"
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
        let root = format!("value{index}");
        let source = format!(
            "module measure; fn mix(value: u8, inout slot: u8) -> unit !{{}} {{ () }} fn bad(take source: u8) -> unit !{{}} {{ var {root} = take source; mix({root}, inout {root}); }}"
        );
        let checked = check_source(&source);
        let diagnostic = &checked.diagnostics()[0];
        let fact = diagnostic.access_conflict().expect("causal access fact");
        signatures.insert(format!(
            "{}:{}:{}",
            diagnostic.code(),
            fact.prior_mode(),
            fact.later_mode()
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
    let mut operations = 0;
    let mut retained_proxy = 0;
    for _ in 0..31 {
        let started = Instant::now();
        let checked = check_source(&source_text);
        samples.push(started.elapsed().as_nanos());
        assert!(checked.is_build_accepted());
        operations = checked.metrics().operations;
        retained_proxy = retained_state_proxy(&checked);
    }
    samples.sort_unstable();
    let distinct_signatures = diagnostic_stability();
    println!(
        "{{\"schema\":\"anvl-access-measurement/0.4.1\",\"scope\":\"parse_resolve_type_and_private_access_analysis\",\"functions\":{FUNCTIONS},\"access_arguments\":{},\"samples\":{},\"median_ns\":{},\"checking_operations\":{},\"retained_state_proxy_bytes\":{},\"diagnostic_permutations\":64,\"distinct_diagnostic_signatures\":{},\"dependencies_added\":0}}",
        FUNCTIONS * 4,
        samples.len(),
        samples[samples.len() / 2],
        operations,
        retained_proxy,
        distinct_signatures,
    );
}
