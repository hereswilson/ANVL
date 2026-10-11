//! Fixed external declarations: checking is neither execution nor an I/O grant.
use anvl_resolve::{
    LogStreamOperation, ModuleInput, ResolveLimits, TrustedLogStream, resolve_graph,
    resolve_graph_with_log_stream,
};
use anvl_syntax::{LexLimits, ParseLimits, Parsed, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, CheckedGraph, ConstConfig, Effect, FunctionParameter, ParameterMode,
    PatternConfig, PrimitiveType, TypeError, TypeLimits, check_modules,
};

const TYPES: &str = include_str!("../../../examples/log-analysis/log-stream-0.1/types.anvl");
const CATALOG: &[u8] =
    include_bytes!("../../../examples/log-analysis/log-stream-0.1/bindings.json");
const PACKAGE: &str = "pkg:anvl-log-stream-0.1";
const RESOLVE: ResolveLimits = ResolveLimits::new(8, 64, 64, 100_000, 64, 65_536);
const APP: &str = "module main;
use log_stream::{read_chunk as receive, write_chunk as send, flush as finish,
    ReadResult, WriteResult, FlushResult};
fn main() -> FlushResult !{io} { finish(1_u8) }
fn fetch() -> ReadResult !{io} { receive(4096_u32) }
fn emit(bytes:[u8;4096]) -> WriteResult !{io} { send(1_u8, bytes, 4096_u32) }";

fn parsed(text: &str) -> Parsed {
    let source = SourceText::new(text.as_bytes());
    let tokens = lex(&source, LexLimits::new(16_384)).unwrap();
    let parsed = parse(
        &source,
        &tokens,
        ParseLimits::new(10_000, 10_000, 128, TreeLimits::new(16_384, 10_000, 128)),
    )
    .unwrap();
    assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
    parsed
}

fn limits(operations: usize) -> TypeLimits {
    TypeLimits::new(64, operations, 64, 256, 128, 2_000, 65_536).unwrap()
}

fn check(
    app: &str,
    width: u16,
    trusted: bool,
    operations: usize,
) -> Result<CheckedGraph, TypeError> {
    let types = parsed(TYPES);
    let app = parsed(app);
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &types),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let resolved = if trusted {
        resolve_graph_with_log_stream(
            &inputs,
            RESOLVE,
            &TrustedLogStream::authenticate(TYPES.as_bytes(), CATALOG).unwrap(),
        )
    } else {
        resolve_graph(&inputs, RESOLVE)
    }
    .unwrap();
    check_modules(
        &inputs,
        &resolved,
        limits(operations),
        CheckMode::Build,
        ConstConfig::core0(width).unwrap(),
        PatternConfig::core0(),
    )
}

fn primitive(ty: PrimitiveType) -> CanonicalType {
    CanonicalType::Primitive(ty)
}

#[test]
fn authenticated_aliases_have_exact_signatures_copy_and_io_facts() {
    let types = parsed(TYPES);
    let app = parsed(APP);
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &types),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let resolved = resolve_graph_with_log_stream(
        &inputs,
        RESOLVE,
        &TrustedLogStream::authenticate(TYPES.as_bytes(), CATALOG).unwrap(),
    )
    .unwrap();
    let library = resolved.module(PACKAGE, "log_stream").unwrap();
    for width in [32, 64] {
        let checked = check(APP, width, true, 10_000).expect("authenticated external declarations");
        assert!(checked.trusted_log_stream().is_some());
        assert!(
            checked.is_build_accepted(),
            "{:?}",
            checked.diagnostic_codes()
        );
        let calls = checked
            .expressions()
            .iter()
            .filter_map(|expression| {
                checked
                    .lowering_facts()
                    .direct_call(expression.id())
                    .map(|callee| {
                        assert_eq!(expression.effects(), [Effect::Io]);
                        callee
                    })
            })
            .collect::<Vec<_>>();
        assert_eq!(calls.len(), 3);
        for (name, result, parameters) in [
            (
                "read_chunk",
                "ReadResult",
                vec![primitive(PrimitiveType::U32)],
            ),
            (
                "write_chunk",
                "WriteResult",
                vec![
                    primitive(PrimitiveType::U8),
                    CanonicalType::Array {
                        element: Box::new(primitive(PrimitiveType::U8)),
                        length: 4096,
                    },
                    primitive(PrimitiveType::U32),
                ],
            ),
            ("flush", "FlushResult", vec![primitive(PrimitiveType::U8)]),
        ] {
            let symbol = library.symbol(name).unwrap().id();
            assert_eq!(
                checked.external_function(symbol),
                Some(match name {
                    "read_chunk" => LogStreamOperation::ReadChunk,
                    "write_chunk" => LogStreamOperation::WriteChunk,
                    "flush" => LogStreamOperation::Flush,
                    _ => unreachable!(),
                })
            );
            let parameter_count = parameters.len();
            assert_eq!(calls.iter().filter(|callee| **callee == symbol).count(), 1);
            let expected = CanonicalType::Function {
                parameters: parameters
                    .into_iter()
                    .map(|ty| FunctionParameter {
                        mode: ParameterMode::Read,
                        ty,
                    })
                    .collect(),
                result: Box::new(CanonicalType::Nominal {
                    symbol: library.symbol(result).unwrap().id().into(),
                    arguments: Box::new([]),
                }),
                effects: Box::new([Effect::Io]),
            };
            assert_eq!(checked.declaration(symbol).unwrap().ty(), Some(&expected));
            assert_eq!(
                checked.lowering_facts().parameter_copy(symbol),
                Some(vec![true; parameter_count].as_slice())
            );
        }
    }
}

#[test]
fn ordinary_resolution_and_unqualified_names_do_not_grant_functions() {
    assert!(matches!(
        check(APP, 32, false, 10_000),
        Err(TypeError::RejectedInput)
    ));
    let missing = "module main; fn main() !{io} { flush(1_u8); }";
    let checked = check(missing, 32, true, 10_000).unwrap();
    assert!(!checked.is_build_accepted());
    assert!(checked.diagnostic_codes().contains(&"N2001"));
    let ordinary = "module main; fn flush(channel:u8) -> u8 !{} { channel } fn main() -> u8 !{} { flush(1_u8) }";
    assert!(
        check(ordinary, 32, false, 10_000)
            .unwrap()
            .is_build_accepted()
    );
}

#[test]
fn io_effects_cannot_be_hidden_by_an_alias_or_inference() {
    for width in [32, 64] {
        let pure = check(
            &APP.replace(
                "fn main() -> FlushResult !{io}",
                "fn main() -> FlushResult !{}",
            ),
            width,
            true,
            10_000,
        )
        .unwrap();
        assert!(!pure.is_build_accepted());
        assert_eq!(pure.diagnostic_codes(), ["E5001"]);
        assert_eq!(pure.diagnostics()[0].reason(), Some("declared_upper_bound"));
        let inferred = check(
            &APP.replace("-> FlushResult !{io}", "-> FlushResult"),
            width,
            true,
            10_000,
        )
        .unwrap();
        assert!(
            inferred.is_build_accepted(),
            "{:?}",
            inferred.diagnostic_codes()
        );
        assert_eq!(
            inferred
                .expressions()
                .iter()
                .filter(|expression| expression.effects() == [Effect::Io])
                .count(),
            3
        );
    }
}

#[test]
fn external_argument_type_and_buffer_length_are_checked() {
    for (old, new, code) in [
        ("finish(1_u8)", "finish(true)", "T3001"),
        ("bytes:[u8;4096]", "bytes:[u8;4095]", "T3001"),
        ("receive(4096_u32)", "receive(4096_u64)", "T3003"),
    ] {
        let checked = check(&APP.replace(old, new), 64, true, 10_000).unwrap();
        assert!(!checked.is_build_accepted());
        assert_eq!(
            checked.diagnostic_codes(),
            [code],
            "{old}: {:?}",
            checked.diagnostic_codes()
        );
    }
}

#[test]
fn external_copy_reads_reserve_access_until_all_arguments_finish() {
    let conflicting = "module main;
use log_stream::{write_chunk as send, WriteResult};
fn touch(inout bytes:[u8;4096]) -> u32 !{} { 0_u32 }
fn main(inout bytes:[u8;4096], inout other:[u8;4096]) -> WriteResult !{io} {
    send(1_u8, bytes, touch(inout bytes))
}";
    for width in [32, 64] {
        let rejected = check(conflicting, width, true, 10_000).unwrap();
        assert_eq!(rejected.diagnostic_codes(), ["O4004"]);
        let fact = rejected.diagnostics()[0].access_conflict().unwrap();
        assert_eq!(fact.prior_mode(), "read");
        assert_eq!(fact.later_mode(), "inout");
        assert_eq!(fact.prior_place(), "bytes");
        assert_eq!(fact.later_place(), "bytes");
        assert!(rejected.trusted_log_stream().is_none());
        let distinct = conflicting.replace("touch(inout bytes))", "touch(inout other))");
        let accepted = check(&distinct, width, true, 10_000).unwrap();
        assert!(
            accepted.is_build_accepted(),
            "{:?}",
            accepted.diagnostic_codes()
        );
    }
}

#[test]
fn checked_bindings_distinguish_profile_and_reject_changed_source_or_target() {
    let text = "module main; fn main() -> u8 !{} { 1_u8 }";
    let trusted = check(text, 32, true, 10_000)
        .unwrap()
        .source_binding()
        .unwrap();
    let ordinary = check(text, 32, false, 10_000)
        .unwrap()
        .source_binding()
        .unwrap();
    assert_ne!(
        trusted, ordinary,
        "catalog identity must be in checked bindings"
    );
    let app = parsed(text);
    let input = ModuleInput::new("pkg:cli", "main", &app);
    assert!(trusted.matches(input, 32));
    assert!(ordinary.matches(input, 32));
    assert!(!trusted.matches(input, 64));
    assert!(!trusted.matches(ModuleInput::new("pkg:other", "main", &app), 32));
    let changed = parsed(&text.replace("1_u8", "2_u8"));
    assert!(!trusted.matches(ModuleInput::new("pkg:cli", "main", &changed), 32));
}

#[test]
fn external_checking_honors_exact_and_one_below_operation_budget() {
    let checked = check(APP, 32, true, 10_000).unwrap();
    assert!(checked.is_build_accepted());
    let used = checked.metrics().operations;
    assert!(used > 3);
    assert!(check(APP, 32, true, used).unwrap().is_build_accepted());
    let below = check(APP, 32, true, used - 1).unwrap();
    assert!(!below.is_build_accepted());
    assert!(below.source_binding().is_none());
    assert_eq!(below.diagnostic_codes(), ["T3007"]);
}
