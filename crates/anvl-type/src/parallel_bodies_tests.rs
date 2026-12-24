use super::*;

fn check(workers: usize, operations: usize) -> CheckedGraph {
    check_bodies(workers, operations, None).unwrap()
}

fn check_bodies(
    workers: usize,
    operations: usize,
    cache: Option<&mut BodyCache>,
) -> Result<CheckedGraph, TypeError> {
    let mut source = String::new();
    for index in 0..128 {
        source.push_str(&format!(
            "fn f_{index}(read x: i32) -> i32 !{{panic}} {{ x + {index} }}\n"
        ));
    }
    check_source(&source, workers, operations, cache)
}

fn check_source(
    source: &str,
    workers: usize,
    operations: usize,
    cache: Option<&mut BodyCache>,
) -> Result<CheckedGraph, TypeError> {
    let text = anvl_syntax::SourceText::new(source.as_bytes());
    let lexical = anvl_syntax::lex(&text, anvl_syntax::LexLimits::new(1 << 20)).unwrap();
    let parsed = anvl_syntax::parse(
        &text,
        &lexical,
        anvl_syntax::ParseLimits::new(
            1 << 20,
            1 << 20,
            256,
            anvl_syntax::TreeLimits::new(1 << 20, 1 << 20, 256),
        ),
    )
    .unwrap();
    let inputs = [ModuleInput::new("pkg:test", "main", &parsed)];
    let resolved = anvl_resolve::resolve_graph(
        &inputs,
        anvl_resolve::ResolveLimits::new(1, 4096, 0, 100_000, 64, 1 << 20),
    )
    .unwrap();
    let limits = TypeLimits::new(256, operations, 65_536, 262_144, 128, 262_144, 64 << 20).unwrap();
    let workers = std::num::NonZeroUsize::new(workers).unwrap();
    if let Some(cache) = cache {
        return cache.check(
            inputs[0],
            &resolved,
            limits,
            ConstConfig::core0(64).unwrap(),
            workers,
        );
    }
    check_modules_with_workers(
        &inputs,
        &resolved,
        limits,
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        PatternConfig::core0(),
        workers,
    )
}

#[test]
fn body_growth_preserves_prior_hits_but_header_growth_invalidates_all() {
    let base = "fn first()->u8 !{} { 7_u8 } fn second(read x:u8)->u8 !{} { 1_u8 } fn main()->u8 !{} { second(first()) }";
    for (edit, hits) in [
        (base.replace("1_u8", "12_u8"), 1),
        (base.replace("read x", "take  x"), 0),
        (base.replace("read x", "take y"), 0),
        (base.replace("read x", "take x").replace("7_u8", "9_u8"), 0),
    ] {
        let mut cache = BodyCache::new(true);
        for src in [base, edit.as_str()] {
            assert!(
                check_source(src, 1, 1_000_000, Some(&mut cache))
                    .unwrap()
                    .is_build_accepted()
            );
        }
        assert_eq!(cache.stats().compared, hits, "{edit}");
        assert_eq!(cache.stats().checked, 3 - hits);
    }
}

#[test]
fn signature_reuse_never_masks_a_bad_function_value_or_a_tight_effect_bound() {
    for (body, from, to, code) in [
        ("let g:fn(u8)->u8 !{}=f; g(2_u8)", "read", "take", "T3001"),
        ("f(2_u8)", "!{     }", "!{panic}", "E5001"),
    ] {
        let base = format!(
            "fn f(read x:u8)->u8 !{{     }} {{ x }} fn other()->u8 !{{}} {{ 8_u8 }} fn main()->u8 !{{}} {{ {body} }}"
        );
        let changed = base.replace(from, to);
        let fresh = check_source(&changed, 1, 1_000_000, None).unwrap();
        assert_eq!(fresh.diagnostics()[0].code(), code);
        for verify in [false, true] {
            let mut cache = BodyCache::new(verify);
            assert!(
                check_source(&base, 1, 1_000_000, Some(&mut cache))
                    .unwrap()
                    .is_build_accepted()
            );
            let rejected = check_source(&changed, 4, 1_000_000, Some(&mut cache)).unwrap();
            assert_eq!(rejected.diagnostics(), fresh.diagnostics());
            assert_eq!(rejected.metrics(), fresh.metrics());
            assert_eq!(cache.stats().reused, 1);
            assert_eq!(cache.stats().invalidated_unchanged, 2);
            assert!(
                check_source(&base, 1, 1_000_000, Some(&mut cache))
                    .unwrap()
                    .is_build_accepted()
            );
            assert_eq!(cache.stats().reused, 0);
        }
    }
}

#[test]
fn resident_bodies_preserve_order_limits_and_fresh_check_disagreements() {
    let mut cache = BodyCache::new(true);
    let serial = check_bodies(1, 1_000_000, Some(&mut cache)).unwrap();
    let parallel = check_bodies(4, 1_000_000, Some(&mut cache)).unwrap();
    assert!(serial.is_build_accepted() && parallel.is_build_accepted());
    assert_eq!(cache.stats().compared, 128);
    assert_eq!(serial.expressions(), parallel.expressions());
    assert_eq!(serial.metrics(), parallel.metrics());
    cache.corrupt_first_body();
    assert!(matches!(
        check_bodies(4, 1_000_000, Some(&mut cache)),
        Err(TypeError::BodyCacheMismatch)
    ));
    assert!(
        check_bodies(4, 1_000_000, Some(&mut cache))
            .unwrap()
            .is_build_accepted()
    );
    assert_eq!(cache.stats().reused, 0);
    let limited = check_bodies(1, 4_000, Some(&mut cache)).unwrap();
    assert_eq!(cache.stats().invalidated_unchanged, 128);
    assert_eq!(limited.diagnostics()[0].code(), "T3007");
    assert_eq!(limited.diagnostics(), check(1, 4_000).diagnostics());
}

#[test]
fn global_operation_boundary_and_diagnostics_do_not_depend_on_workers() {
    let serial = check(1, 4_000);
    let parallel = check(4, 4_000);
    assert!(!serial.is_build_accepted());
    assert!(
        !serial.expressions().is_empty(),
        "the limit must stop body work, after declarations"
    );
    assert_eq!(serial.diagnostics()[0].code(), "T3007");
    assert_eq!(serial.diagnostics(), parallel.diagnostics());
    assert_eq!(serial.metrics(), parallel.metrics());
    let serial = check(1, 1_000_000);
    let parallel = check(4, 1_000_000);
    assert!(serial.is_build_accepted() && parallel.is_build_accepted());
    assert_eq!(serial.metrics(), parallel.metrics());
    assert_eq!(serial.expressions(), parallel.expressions());
    assert_eq!(serial.diagnostics(), parallel.diagnostics());
}
