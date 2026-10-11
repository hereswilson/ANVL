//! Current ANVL source bridge for the B8 finite-query research fixture.
#![deny(unsafe_code)]
#[allow(dead_code, unsafe_code)]
#[path = "finite-query.rs"]
mod query;
use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, ConstConfig, Effect, PatternConfig, TypeLimits, check_modules,
};
use std::collections::BTreeMap;
use std::fmt::Write;

fn check(source: &str, width: u16, n: usize) -> Result<Vec<u8>, Vec<&'static str>> {
    let source = SourceText::new(source.as_bytes().to_vec());
    let tree = TreeLimits::new(1 << 20, 1 << 20, 512);
    let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(1 << 20, 1 << 20, 512, tree),
    )
    .unwrap();
    assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
    let inputs = [ModuleInput::new("pkg:b8", "test", &parsed)];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(16, 512, 512, 100_000, 128, 1 << 20),
    )
    .unwrap();
    assert!(resolved.is_build_accepted(), "{:?}", resolved.diagnostics());
    let symbols: BTreeMap<_, _> = resolved.modules()[0]
        .symbols()
        .iter()
        .map(|s| (s.name().to_string(), s.id().to_string()))
        .collect();
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(64, 1_000_000, 64, 512, 128, 10_000, 1 << 20).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(width).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    if !checked.is_build_accepted() {
        return Err(checked.diagnostic_codes());
    }
    Ok((0..n)
        .map(|i| {
            let CanonicalType::Function { effects, .. } = checked
                .declaration(&symbols[&format!("f{i}")])
                .unwrap()
                .ty()
                .unwrap()
            else {
                panic!("not function")
            };
            effects.iter().fold(0, |mask, e| {
                mask | match e {
                    Effect::Alloc => 1,
                    Effect::Io => 2,
                    Effect::Panic => 4,
                }
            })
        })
        .collect())
}
fn source(g: &query::Graph) -> String {
    let mut out = String::from(
        "module test; fn seed_alloc() -> unit !{alloc} { () } fn seed_io() -> unit !{io} { () } fn seed_panic() -> unit !{panic} { () } ",
    );
    let names = ["alloc", "io", "panic"];
    for (i, node) in g.nodes.iter().enumerate() {
        write!(&mut out, "fn f{i}() -> unit ").unwrap();
        if let Some(mask) = node.declared {
            let effects: Vec<_> = names
                .iter()
                .enumerate()
                .filter(|(bit, _)| mask & (1 << bit) != 0)
                .map(|(_, s)| *s)
                .collect();
            write!(&mut out, "!{{{}}} ", effects.join(",")).unwrap();
        }
        out.push_str("{ ");
        for &j in &node.calls {
            write!(&mut out, "f{j}(); ").unwrap();
        }
        for (bit, name) in names.iter().enumerate() {
            if node.direct & (1 << bit) != 0 {
                write!(&mut out, "seed_{name}(); ").unwrap();
            }
        }
        out.push_str("() } ");
    }
    out
}
fn main() {
    let mut cases = query::fixtures()
        .into_iter()
        .map(|(name, g, expected)| (name.to_string(), g, expected))
        .collect::<Vec<_>>();
    for (index, g) in query::history().into_iter().enumerate() {
        let expected = query::oracle(&g);
        cases.push((format!("edit-{index}"), g, expected));
    }
    let mut checked_count = 0;
    for (name, g, expected) in cases {
        assert_eq!(query::oracle(&g), expected);
        let queries = (0..g.nodes.len()).collect::<Vec<_>>();
        for mode in query::MODES {
            assert_eq!(
                query::solve(&g, &queries, mode, 2_000_000).unwrap().0,
                expected
            );
        }
        let text = source(&g);
        for width in [32, 64] {
            assert_eq!(
                check(&text, width, g.nodes.len()),
                Ok(expected.clone()),
                "{name} W{width}"
            );
            println!(
                "SOURCE name={name} width={width} nodes={} bytes={} expected={expected:?}",
                g.nodes.len(),
                text.len()
            );
            checked_count += 1;
        }
    }
    for width in [32, 64] {
        let result = check(
            "module test; fn bad() -> unit !{} { panic(\"boom\"); }",
            width,
            0,
        );
        assert_eq!(result, Err(vec!["E5001"]));
        println!("REJECT declared-body-mismatch width={width} code=E5001");
    }
    println!("BRIDGE source_checks={checked_count} rejected_sources=2");
}
