//! Exact-source/profile admission tests independent of the high-level compiler.
use anvl_elaborate::{
    CompilationLimits, ElaborationError, elaborate_checked_module, elaborate_log_stream_module,
};
use anvl_resolve::{
    ModuleInput, ResolveLimits, ResolvedGraph, TrustedLogStream, resolve_graph,
    resolve_graph_with_log_stream,
};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{BuildGraph, DigestDescriptor, HashContext, materialize_checked_modules};
use anvl_syntax::{LexLimits, ParseLimits, Parsed, SourceText, TreeLimits, lex, parse};
use anvl_type::{CheckMode, CheckedGraph, ConstConfig, PatternConfig, check_modules};

const TYPES: &[u8] = include_bytes!("../../../examples/log-analysis/log-stream-0.1/types.anvl");
const CATALOG: &[u8] =
    include_bytes!("../../../examples/log-analysis/log-stream-0.1/bindings.json");
fn parsed(bytes: &[u8]) -> Parsed {
    let source = SourceText::new(bytes);
    let tokens = lex(&source, LexLimits::new(4096)).unwrap();
    let parsed = parse(
        &source,
        &tokens,
        ParseLimits::new(4096, 4096, 128, TreeLimits::new(4096, 4096, 128)),
    )
    .unwrap();
    assert!(parsed.is_build_accepted());
    parsed
}
fn frontend(
    inputs: &[ModuleInput<'_>],
    trusted: bool,
    width: u16,
) -> (ResolvedGraph, CheckedGraph, BuildGraph) {
    let limits = CompilationLimits::default();
    let resolution = ResolveLimits::new(4, 64, 64, 100_000, 64, 65_536);
    let resolved = if trusted {
        resolve_graph_with_log_stream(
            inputs,
            resolution,
            &TrustedLogStream::authenticate(TYPES, CATALOG).unwrap(),
        )
    } else {
        resolve_graph(inputs, resolution)
    }
    .unwrap();
    assert!(resolved.is_build_accepted());
    let checked = check_modules(
        inputs,
        &resolved,
        limits.type_check,
        CheckMode::Build,
        ConstConfig::core0(width).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let digest = |domain, hash: &str| {
        DigestDescriptor::parse(
            "anvl-digest/1",
            domain,
            "sha256",
            hash.strip_prefix("sha256:").unwrap(),
        )
        .unwrap()
    };
    let context = HashContext::new(
        anvl_spec::EDITION,
        "anvl-semantic/1",
        digest("anvl-rule-set-v1", anvl_spec::RULE_SET_HASH),
        digest(
            "anvl-semantic-configuration-v1",
            anvl_spec::SEMANTIC_CONFIGURATION_HASH,
        ),
    )
    .unwrap();
    let semantic = materialize_checked_modules(
        inputs,
        &resolved,
        &checked,
        context,
        limits.semantic,
        width,
        1,
    )
    .unwrap();
    (resolved, checked, semantic)
}

#[test]
fn rejects_graph_checker_profile_cross_on_identical_sources() {
    let library = parsed(TYPES);
    let app = parsed(b"module main; fn main() -> u8 !{} { 7_u8 }");
    // Library sorts first: executable selection must use exact package/path.
    let inputs = [
        ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (resolved, checked, semantic) = frontend(&inputs, true, u16::from(target.bits()));
        let (_, ordinary_checked, ordinary_semantic) =
            frontend(&inputs, false, u16::from(target.bits()));
        assert!(ordinary_semantic.matches_checked_source(inputs[1], u16::from(target.bits())));
        assert!(!ordinary_semantic.matches_checker(&checked));
        assert!(!semantic.matches_checker(&ordinary_checked));
        let entry = resolved
            .module("pkg:cli", "main")
            .unwrap()
            .symbol("main")
            .unwrap()
            .id();
        let limits = CompilationLimits::default().elaboration;
        let accepted = elaborate_log_stream_module(
            &inputs, &resolved, &checked, &semantic, entry, target, limits,
        )
        .unwrap();
        assert_eq!(accepted.definitions().len(), 1);
        assert_eq!(
            accepted.definitions()[0].subject(),
            semantic.subject(entry).unwrap()
        );
        assert_eq!(
            elaborate_log_stream_module(
                &inputs,
                &resolved,
                &checked,
                &ordinary_semantic,
                entry,
                target,
                limits
            )
            .unwrap_err(),
            ElaborationError::InvalidInput
        );
        assert_eq!(
            elaborate_checked_module(
                inputs[1], &resolved, &checked, &semantic, entry, target, limits
            )
            .unwrap_err(),
            ElaborationError::InvalidInput
        );
    }
}

#[test]
fn exact_package_input_set_and_current_source_are_required() {
    let library = parsed(TYPES);
    let app = parsed(b"module main; fn main() -> u8 !{} { 7_u8 }");
    let changed = parsed(b"module main; fn main() -> u8 !{} { 8_u8 }");
    let extra = parsed(b"module extra; fn helper() -> u8 !{} { 1_u8 }");
    for package in ["pkg:cli", "pkg:lookalike"] {
        let inputs = [
            ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library),
            ModuleInput::new(package, "main", &app),
        ];
        let (resolved, checked, semantic) = frontend(&inputs, true, 64);
        let entry = resolved
            .module(package, "main")
            .unwrap()
            .symbol("main")
            .unwrap()
            .id();
        let limits = CompilationLimits::default().elaboration;
        let result = elaborate_log_stream_module(
            &inputs,
            &resolved,
            &checked,
            &semantic,
            entry,
            TargetPointerWidth::W64,
            limits,
        );
        if package == "pkg:cli" {
            assert!(result.is_ok());
        } else {
            assert_eq!(result.unwrap_err(), ElaborationError::InvalidInput);
        }
        for wrong in [
            vec![inputs[1], inputs[1]],
            vec![inputs[0], ModuleInput::new(package, "main", &changed)],
            vec![
                inputs[0],
                inputs[1],
                ModuleInput::new("pkg:extra", "extra", &extra),
            ],
        ] {
            assert_eq!(
                elaborate_log_stream_module(
                    &wrong,
                    &resolved,
                    &checked,
                    &semantic,
                    entry,
                    TargetPointerWidth::W64,
                    limits
                )
                .unwrap_err(),
                ElaborationError::InvalidInput
            );
        }
    }
    let inputs = [
        ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library),
        ModuleInput::new("pkg:cli", "main", &app),
        ModuleInput::new("pkg:extra", "extra", &extra),
    ];
    let (resolved, checked, semantic) = frontend(&inputs, true, 64);
    let entry = resolved
        .module("pkg:cli", "main")
        .unwrap()
        .symbol("main")
        .unwrap()
        .id();
    assert_eq!(
        elaborate_log_stream_module(
            &inputs,
            &resolved,
            &checked,
            &semantic,
            entry,
            TargetPointerWidth::W64,
            CompilationLimits::default().elaboration
        )
        .unwrap_err(),
        ElaborationError::InvalidInput
    );
}

#[test]
fn graph_owned_operations_are_exact_and_not_name_grants() {
    use anvl_resolve::LogStreamOperation;
    let library = parsed(TYPES);
    let app = parsed(b"module main; fn flush(channel: u8) -> u8 !{} { channel } fn main() -> u8 !{} { flush(1_u8) }");
    let inputs = [
        ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let (resolved, _, semantic) = frontend(&inputs, true, 64);
    let context = semantic.nominal_context().unwrap();
    for (name, op) in [
        ("flush", LogStreamOperation::Flush),
        ("read_chunk", LogStreamOperation::ReadChunk),
        ("write_chunk", LogStreamOperation::WriteChunk),
    ] {
        let symbol = resolved
            .module("pkg:anvl-log-stream-0.1", "log_stream")
            .unwrap()
            .symbol(name)
            .unwrap()
            .id();
        let subject = semantic.subject(symbol).unwrap();
        assert_eq!(context.log_stream_operation(subject), Some(op));
        assert_eq!(context.log_stream_function(op).unwrap().0, subject);
    }
    let ordinary = resolved
        .module("pkg:cli", "main")
        .unwrap()
        .symbol("flush")
        .unwrap()
        .id();
    assert_eq!(
        context.log_stream_operation(semantic.subject(ordinary).unwrap()),
        None
    );
}
