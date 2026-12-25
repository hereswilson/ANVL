use anvl_resolve::{
    DeclarationKind, ModuleInput, ResolveError, ResolveLimit, ResolveLimits, Severity,
    VariantShape, resolve_graph,
};
use anvl_syntax::{LexLimits, ParseLimits, Parsed, SourceText, TreeLimits, lex, parse};

const LIMITS: ResolveLimits = ResolveLimits::new(32, 256, 256, 100_000, 256, 64 * 1024);

fn parsed(text: &str) -> Parsed {
    let source = SourceText::new(text.as_bytes());
    let lexed = lex(&source, LexLimits::new(text.len())).expect("valid source");
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            100_000,
            50_000,
            256,
            TreeLimits::new(text.len(), 100_000, 512),
        ),
    )
    .expect("tree construction");
    assert!(parsed.is_build_accepted(), "fixture must parse: {text}");
    parsed
}

fn resolve<'a>(modules: &'a [(&'a str, &'a str, Parsed)]) -> anvl_resolve::ResolvedGraph {
    let inputs = modules
        .iter()
        .map(|(package, path, parsed)| ModuleInput::new(package, path, parsed))
        .collect::<Vec<_>>();
    resolve_graph(&inputs, LIMITS).expect("valid explicit graph")
}

#[test]
fn private_self_module_aliases_converge_without_exporting_private_bindings() {
    for imports in [
        "use local::z as a; use local::Seed as z;",
        "use local::Seed as z; use local::z as a;",
    ] {
        let graph = resolve(&[(
            "pkg@1",
            "local",
            parsed(&format!("module local; {imports} struct Seed {{}}")),
        )]);
        assert!(graph.is_build_accepted(), "{:?}", graph.diagnostic_codes());
        let module = graph.module("pkg@1", "local").unwrap();
        let seed = module.symbol("Seed").unwrap().id();
        assert_eq!(module.binding("a").unwrap().target_id(), seed);
        assert_eq!(module.binding("z").unwrap().target_id(), seed);
        assert!(module.exports().is_empty());

        let private = resolve(&[
            (
                "pkg@1",
                "local",
                parsed(&format!("module local; {imports} struct Seed {{}}")),
            ),
            ("pkg@1", "other", parsed("module other; use local::a;")),
        ]);
        assert!(!private.is_build_accepted());
        assert!(
            private
                .module("pkg@1", "other")
                .unwrap()
                .binding("a")
                .is_none()
        );
    }
}

#[test]
fn private_alias_resumptions_obey_the_exact_operation_budget() {
    let mut text = String::from("module chain;");
    for index in 0..15 {
        text.push_str(&format!("use chain::a{:02} as a{index:02};", index + 1));
    }
    text.push_str("use chain::Seed as a15; struct Seed {}");
    let source = parsed(&text);
    let inputs = [ModuleInput::new("pkg@1", "chain", &source)];
    // One input, 18 children, one symbol, 16 imports and 15 resumed waiters.
    let exact = ResolveLimits {
        max_operations: 51,
        ..LIMITS
    };
    let graph = resolve_graph(&inputs, exact).unwrap();
    assert!(graph.is_build_accepted());
    let module = graph.module("pkg@1", "chain").unwrap();
    let seed = module.symbol("Seed").unwrap().id();
    assert_eq!(module.bindings().len(), 16);
    assert!(
        module
            .bindings()
            .iter()
            .all(|binding| binding.target_id() == seed)
    );
    assert!(module.exports().is_empty());
    assert_eq!(
        resolve_graph(
            &inputs,
            ResolveLimits {
                max_operations: 50,
                ..exact
            }
        ),
        Err(ResolveError::LimitExceeded(ResolveLimit::Operations))
    );
}

#[test]
fn reexports_cannot_expose_a_private_declaration_directly_or_through_an_alias() {
    for imports in [
        "pub use local::Seed as Export;",
        "pub use local::z as Export; use local::Seed as z;",
    ] {
        for public in [false, true] {
            let modifier = if public { "pub " } else { "" };
            let graph = resolve(&[
                (
                    "pkg@1",
                    "local",
                    parsed(&format!(
                        "module local; {imports} {modifier}struct Seed {{}}"
                    )),
                ),
                ("pkg@1", "other", parsed("module other; use local::Export;")),
            ]);
            assert_eq!(
                graph.is_build_accepted(),
                public,
                "{imports}, public={public}"
            );
            let local = graph.module("pkg@1", "local").unwrap();
            let other = graph.module("pkg@1", "other").unwrap();
            if public {
                assert_eq!(
                    other.binding("Export").unwrap().target_id(),
                    local.symbol("Seed").unwrap().id()
                );
            } else {
                assert_eq!(graph.diagnostic_codes(), ["N2005", "N2001"]);
                assert!(local.export("Export").is_none());
                assert!(other.binding("Export").is_none());
            }
        }
    }
}

#[test]
fn semantic_analysis_rejects_lexical_errors_but_keeps_valid_typed_holes() {
    for (text, accepted) in [
        (r#"module test; fn value() -> text { "\q" }"#, false),
        ("module test; fn value() -> u8 { 256_u8 }", false),
        ("module test; fn value() -> u8 { ?answer }", true),
    ] {
        let source = SourceText::new(text.as_bytes());
        let lexed = lex(&source, LexLimits::new(text.len())).unwrap();
        let parsed = parse(
            &source,
            &lexed,
            ParseLimits::new(1000, 1000, 64, TreeLimits::new(text.len(), 1000, 128)),
        )
        .unwrap();
        assert!(parsed.is_complete() && !parsed.recovered());
        assert!(parsed.diagnostics().is_empty());
        let input = [ModuleInput::new("pkg@1", "test", &parsed)];
        let result = anvl_resolve::resolve_graph_analysis(&input, LIMITS);
        if accepted {
            assert!(result.unwrap().is_build_accepted());
            assert!(!parsed.is_build_accepted());
        } else {
            assert!(matches!(result, Err(ResolveError::SourceRejected { .. })));
        }
    }
}

#[test]
fn package_instance_and_local_path_form_the_module_key() {
    let left_shared = parsed("module shared;\npub struct Item {}\n");
    let right_shared = parsed("module shared;\npub struct Item {}\n");
    let left_app = parsed("module app;\nuse shared::Item;\n");
    let graph = resolve(&[
        ("left@1", "shared", left_shared),
        ("right@1", "shared", right_shared),
        ("left@1", "app", left_app),
    ]);

    let left = graph.module("left@1", "shared").unwrap();
    let right = graph.module("right@1", "shared").unwrap();
    assert_ne!(
        left.symbol("Item").unwrap().id(),
        right.symbol("Item").unwrap().id()
    );
    assert_eq!(
        graph
            .module("left@1", "app")
            .unwrap()
            .binding("Item")
            .unwrap()
            .target_id(),
        left.symbol("Item").unwrap().id()
    );

    let duplicate_a = parsed("module shared;\n");
    let duplicate_b = parsed("module shared;\n");
    assert!(matches!(
        resolve_graph(
            &[
                ModuleInput::new("same@1", "shared", &duplicate_a),
                ModuleInput::new("same@1", "shared", &duplicate_b),
            ],
            LIMITS,
        ),
        Err(ResolveError::DuplicateModuleKey { .. })
    ));

    let first = parsed("module shared;\npub struct Item {}\n");
    let second = parsed("module shared;\npub struct Item {}\n");
    let consumer = parsed("module app;\nuse shared::Item;\n");
    let ambiguous = resolve(&[
        ("first@1", "shared", first),
        ("second@1", "shared", second),
        ("consumer@1", "app", consumer),
    ]);
    assert_eq!(ambiguous.diagnostic_codes(), ["N2001"]);
    assert!(
        ambiguous
            .module("consumer@1", "app")
            .unwrap()
            .binding("Item")
            .is_none()
    );
    assert!(!ambiguous.is_build_accepted());
}

#[test]
fn assigns_exact_stable_symbol_ids_for_all_declaration_kinds() {
    let graph = resolve(&[(
        "pkg@1",
        "app::model",
        parsed(
            "module app::model;\npub struct User<T> {}\npub enum State {}\npub type Name = text;\npub const LIMIT: u32 = 1;\npub fn load<T, E>() -> bool { true }\n",
        ),
    )]);
    let module = graph.module("pkg@1", "app::model").unwrap();
    let expected = [
        (
            "User",
            DeclarationKind::Struct,
            1,
            "s:sha256:dc7412dcce7565ce29d8ceff8861773e07685b5a710d8ee668ddd590e1afcbd6",
        ),
        (
            "State",
            DeclarationKind::Enum,
            0,
            "s:sha256:cfdbe255ad83d39a6755286272dd23a779ee0c9db5226030e905dcdaf8f81c7a",
        ),
        (
            "Name",
            DeclarationKind::Type,
            0,
            "s:sha256:bf9cad71566b670e9b631d57c643e30dd864e33c5fa156b30540775a25bb223d",
        ),
        (
            "LIMIT",
            DeclarationKind::Const,
            0,
            "s:sha256:b335856033c3c01f2b693d4d70b5822c81fb87d78b87ac53facef2e0ca727470",
        ),
        (
            "load",
            DeclarationKind::Fn,
            2,
            "s:sha256:be88d1c065d2dbfc58384585a96e301455c4c8e0656d72c2b2e2733063da061a",
        ),
    ];
    for (name, kind, arity, id) in expected {
        let symbol = module.symbol(name).unwrap();
        assert_eq!(symbol.kind(), kind);
        assert_eq!(symbol.generic_arity(), arity);
        assert_eq!(symbol.id(), id);
        assert!(symbol.is_public());
    }
}

#[test]
fn records_stable_declared_variant_facts() {
    let graph = resolve(&[(
        "pkg@1",
        "app",
        parsed("module app; enum Choice<T> { None, Some(T), Named { value: T, flag: bool, }, }"),
    )]);
    let module = graph.module("pkg@1", "app").unwrap();
    let parent = module.symbol("Choice").unwrap().id();
    let variants = module.variants(parent);
    assert_eq!(variants.len(), 3);
    assert_eq!(
        (
            variants[0].name(),
            variants[0].normalized_name(),
            variants[0].ordinal()
        ),
        ("None", "None", 0)
    );
    assert_eq!(variants[0].parent_id(), parent);
    assert_eq!(variants[0].shape(), &VariantShape::Unit);
    assert_eq!(variants[1].shape(), &VariantShape::Tuple { arity: 1 });
    let VariantShape::Record { fields } = variants[2].shape() else {
        panic!("expected record variant");
    };
    assert_eq!(
        fields
            .iter()
            .map(|field| (field.name(), field.normalized_name()))
            .collect::<Vec<_>>(),
        [("value", "value"), ("flag", "flag")]
    );
    assert_eq!(module.variant(parent, "Named"), Some(&variants[2]));
}

#[test]
fn resolves_explicit_imports_aliases_and_grounded_reexports() {
    let graph = resolve(&[
        (
            "core@1",
            "core",
            parsed("module core;\npub struct Option<T> {}\npub struct Result<T, E> {}\n"),
        ),
        (
            "app@1",
            "api",
            parsed("module api;\npub use core::Option as Maybe;\n"),
        ),
        (
            "app@1",
            "app",
            parsed(
                "module app;\nuse core::{Result, Option as Optional};\nuse api::Maybe;\nfn main() {}\n",
            ),
        ),
    ]);
    let app = graph.module("app@1", "app").unwrap();
    assert_eq!(
        app.binding("Result").unwrap().target_id(),
        graph
            .module("core@1", "core")
            .unwrap()
            .symbol("Result")
            .unwrap()
            .id()
    );
    assert_eq!(
        app.binding("Optional").unwrap().target_id(),
        graph
            .module("core@1", "core")
            .unwrap()
            .symbol("Option")
            .unwrap()
            .id()
    );
    assert_eq!(
        app.binding("Maybe").unwrap().target_id(),
        graph
            .module("core@1", "core")
            .unwrap()
            .symbol("Option")
            .unwrap()
            .id()
    );
    assert_eq!(
        graph
            .module("app@1", "api")
            .unwrap()
            .export("Maybe")
            .unwrap()
            .target_id(),
        graph
            .module("core@1", "core")
            .unwrap()
            .symbol("Option")
            .unwrap()
            .id()
    );
    assert!(graph.diagnostics().is_empty());
}

#[test]
fn enforces_private_access_and_normalized_binding_conflicts() {
    let graph = resolve(&[
        (
            "lib@1",
            "lib",
            parsed("module lib;\nstruct Hidden {}\npub struct Seen {}\n"),
        ),
        (
            "app@1",
            "app",
            parsed(
                "module app;\nuse lib::Hidden;\nuse lib::Seen as Local;\nuse lib::Seen as Local;\nstruct Local {}\n",
            ),
        ),
    ]);
    let codes = graph
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.code())
        .collect::<Vec<_>>();
    assert_eq!(codes, ["N2005", "N2003", "N2002"]);
    assert!(!graph.is_build_accepted());
}

#[test]
fn repeated_imports_are_ordered_by_normalized_module_path() {
    // Both spellings name the same module, so the later import is reported.
    let (joined, apart) = ("\u{e9}", "e\u{301}");
    for (first, second) in [
        (joined, joined),
        (joined, apart),
        (apart, joined),
        (apart, apart),
    ] {
        let earlier = format!("use {first}::X;");
        let source = format!("{earlier} use {second}::X;");
        let graph = resolve(&[("pkg@1", "main", parsed(&source))]);
        let [found] = graph.diagnostics() else {
            panic!("{source}: {:?}", graph.diagnostic_codes());
        };
        assert_eq!(
            (found.code(), found.span().start, found.span().end),
            ("N2003", earlier.len(), source.len()),
            "{source}"
        );
    }
}

#[test]
fn diagnoses_missing_names_ungrounded_cycles_and_module_mismatch() {
    let graph = resolve(&[
        (
            "app@1",
            "a",
            parsed("module wrong;\npub use b::B;\nuse Missing;\n"),
        ),
        ("app@1", "b", parsed("module b;\npub use a::B;\n")),
    ]);
    let codes = graph
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.code())
        .collect::<Vec<_>>();
    assert_eq!(codes, ["N2004", "N2001", "N2001", "N2001"]);
}

#[test]
fn normalized_duplicates_are_errors_but_confusables_only_warn() {
    let graph = resolve(&[(
        "pkg@1",
        "names",
        parsed(
            "module names;\nstruct café {}\nstruct cafe\u{301} {}\nstruct scope {}\nstruct scοpe {}\n",
        ),
    )]);
    let diagnostics = graph.diagnostics();
    assert_eq!(diagnostics[0].code(), "N2002");
    assert_eq!(diagnostics[0].severity(), Severity::Error);
    assert_eq!(diagnostics[1].code(), "N2006");
    assert_eq!(diagnostics[1].severity(), Severity::Warning);
}

#[test]
fn graph_and_source_order_do_not_change_canonical_output() {
    let forward = resolve(&[
        (
            "pkg@1",
            "a",
            parsed("module a;\npub use b::B;\nstruct Y {}\nstruct Z {}\n"),
        ),
        ("pkg@1", "b", parsed("module b;\npub struct B {}\n")),
    ]);
    let reverse = resolve(&[
        ("pkg@1", "b", parsed("module b;\npub struct B {}\n")),
        (
            "pkg@1",
            "a",
            parsed("module a;\npub use b::B;\nstruct Z {}\nstruct Y {}\n"),
        ),
    ]);
    for graph in [&forward, &reverse] {
        assert!(graph.is_build_accepted(), "{:?}", graph.diagnostics());
        assert!(graph.diagnostics().is_empty());
        assert_eq!(
            graph
                .modules()
                .iter()
                .map(|module| module.module_path())
                .collect::<Vec<_>>(),
            ["a", "b"]
        );
        for (module, expected_names) in graph.modules().iter().zip([&["Y", "Z"][..], &["B"][..]]) {
            let mut names = module
                .symbols()
                .iter()
                .map(|symbol| symbol.name())
                .collect::<Vec<_>>();
            names.sort_unstable();
            assert_eq!(names, expected_names);
        }
    }
    for (left, right) in forward.modules().iter().zip(reverse.modules()) {
        assert_eq!(left.module_path(), right.module_path());
        assert_eq!(left.symbol_ids(), right.symbol_ids());
        assert_eq!(left.binding_targets(), right.binding_targets());
        assert_eq!(left.export_targets(), right.export_targets());
    }
    assert_eq!(forward.diagnostic_codes(), reverse.diagnostic_codes());
}

#[test]
fn rejects_invalid_graph_metadata_and_limits_without_partial_output() {
    let source = parsed("pub struct Item {}\n");
    let invalid = [ModuleInput::new("", "Bad::path", &source)];
    assert!(matches!(
        resolve_graph(&invalid, LIMITS),
        Err(ResolveError::InvalidPackageId { index: 0 })
    ));

    let valid = [ModuleInput::new("pkg@1", "app", &source)];
    let tiny = ResolveLimits::new(0, 256, 256, 100_000, 256, 64 * 1024);
    assert_eq!(
        resolve_graph(&valid, tiny),
        Err(ResolveError::LimitExceeded(ResolveLimit::Modules))
    );
}

#[test]
fn rejects_each_graph_boundary_before_exposing_a_partial_result() {
    let good = parsed("pub struct Item {}\n");
    let recovered = {
        let source = SourceText::new(b"struct {".as_slice());
        let lexed = lex(&source, LexLimits::new(8)).unwrap();
        parse(
            &source,
            &lexed,
            ParseLimits::new(1000, 1000, 32, TreeLimits::new(8, 1000, 64)),
        )
        .unwrap()
    };
    for path in ["", "Bad", "a::::b", "fn", "a::B"] {
        assert!(matches!(
            resolve_graph(&[ModuleInput::new("pkg", path, &good)], LIMITS),
            Err(ResolveError::InvalidModulePath { index: 0 })
        ));
    }
    assert!(matches!(
        resolve_graph(&[ModuleInput::new("pkg", "app", &recovered)], LIMITS),
        Err(ResolveError::SourceRejected { .. })
    ));
    assert!(matches!(
        resolve_graph(
            &[
                ModuleInput::new("same", "app", &good),
                ModuleInput::new("same", "app", &good),
            ],
            LIMITS,
        ),
        Err(ResolveError::DuplicateModuleKey { .. })
    ));

    let declarations = parsed("struct A {}\nstruct B {}\n");
    assert_eq!(
        resolve_graph(
            &[ModuleInput::new("pkg", "app", &declarations)],
            ResolveLimits::new(1, 1, 10, 1000, 10, 1000),
        ),
        Err(ResolveError::LimitExceeded(ResolveLimit::Declarations))
    );
    let imports = parsed("use lib::A;\nuse lib::B;\n");
    assert_eq!(
        resolve_graph(
            &[ModuleInput::new("pkg", "app", &imports)],
            ResolveLimits::new(1, 10, 1, 1000, 10, 1000),
        ),
        Err(ResolveError::LimitExceeded(ResolveLimit::Imports))
    );
    assert_eq!(
        resolve_graph(
            &[ModuleInput::new("pkg", "app", &good)],
            ResolveLimits::new(1, 10, 10, 0, 10, 1000),
        ),
        Err(ResolveError::LimitExceeded(ResolveLimit::Operations))
    );
    assert_eq!(
        resolve_graph(
            &[ModuleInput::new("pkg", "app", &good)],
            ResolveLimits::new(1, 10, 10, 1000, 10, 0),
        ),
        Err(ResolveError::LimitExceeded(ResolveLimit::InputBytes))
    );
    let mismatch = parsed("module wrong;\n");
    assert_eq!(
        resolve_graph(
            &[ModuleInput::new("pkg", "app", &mismatch)],
            ResolveLimits::new(1, 10, 10, 1000, 0, 1000),
        ),
        Err(ResolveError::LimitExceeded(ResolveLimit::Diagnostics))
    );
}

#[test]
fn a_grounded_reexport_cycle_converges_and_preserves_identity() {
    let graph = resolve(&[
        (
            "pkg@1",
            "a",
            parsed("module a;\npub use b::Back;\npub struct Seed {}\n"),
        ),
        (
            "pkg@1",
            "b",
            parsed("module b;\npub use a::Seed as Back;\n"),
        ),
    ]);
    let seed = graph
        .module("pkg@1", "a")
        .unwrap()
        .symbol("Seed")
        .unwrap()
        .id();
    assert_eq!(
        graph
            .module("pkg@1", "a")
            .unwrap()
            .export("Back")
            .unwrap()
            .target_id(),
        seed
    );
    assert_eq!(
        graph
            .module("pkg@1", "b")
            .unwrap()
            .export("Back")
            .unwrap()
            .target_id(),
        seed
    );
    assert!(graph.is_build_accepted());
}

#[test]
#[ignore = "measurement baseline; run explicitly in release mode"]
fn measure_stage0_resolver_baseline() {
    use std::time::Instant;

    let forward = (0..128)
        .map(|index| {
            let path = format!("m{index:03}");
            let text = if index == 0 {
                format!("module {path};\npub struct Root {{}}\n")
            } else {
                format!("module {path};\npub use m{:03}::Root;\n", index - 1)
            };
            (path, parsed(&text))
        })
        .collect::<Vec<_>>();
    let reverse = (0..128)
        .map(|index| {
            let path = format!("m{index:03}");
            let text = if index == 127 {
                format!("module {path};\npub struct Root {{}}\n")
            } else {
                format!("module {path};\npub use m{:03}::Root;\n", index + 1)
            };
            (path, parsed(&text))
        })
        .collect::<Vec<_>>();
    let limits = ResolveLimits::new(256, 512, 512, 10_000_000, 512, 1024 * 1024);
    for (ordering, modules, terminal) in
        [("forward", &forward, "m127"), ("reverse", &reverse, "m000")]
    {
        let inputs = modules
            .iter()
            .map(|(path, parsed)| ModuleInput::new("benchmark@1", path, parsed))
            .collect::<Vec<_>>();
        let mut samples = Vec::new();
        for _ in 0..51 {
            let started = Instant::now();
            let graph = resolve_graph(&inputs, limits).unwrap();
            samples.push(started.elapsed().as_nanos());
            assert!(graph.is_build_accepted());
            assert!(
                graph
                    .module("benchmark@1", terminal)
                    .unwrap()
                    .export("Root")
                    .is_some()
            );
        }
        samples.sort_unstable();
        println!(
            "resolver_baseline ordering={ordering} modules=128 imports=127 samples=51 median_ns={}",
            samples[samples.len() / 2]
        );
    }
}
