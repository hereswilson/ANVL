use super::*;

fn check(workers: usize, operations: usize) -> CheckedGraph {
    let mut source = String::new();
    for index in 0..128 {
        source.push_str(&format!(
            "fn f_{index}(read x: i32) -> i32 !{{panic}} {{ x + {index} }}\n"
        ));
    }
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
    check_modules_with_workers(
        &inputs,
        &resolved,
        limits,
        CheckMode::Build,
        ConstConfig::core0(64).unwrap(),
        PatternConfig::core0(),
        std::num::NonZeroUsize::new(workers).unwrap(),
    )
    .unwrap()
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
