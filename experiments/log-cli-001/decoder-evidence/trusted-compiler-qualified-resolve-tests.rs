//! Fixed-profile declaration identity only: no host grants or live I/O.
use anvl_resolve::{
    DeclarationKind, LogStreamOperation, ModuleInput, ResolveError, ResolveLimit, ResolveLimits,
    TrustedLogStream, resolve_graph, resolve_graph_analysis, resolve_graph_with_log_stream,
};
use anvl_syntax::{LexLimits, ParseLimits, Parsed, SourceText, TreeLimits, lex, parse};
use sha2::{Digest, Sha256};

const TYPES: &str = include_str!("../../../examples/log-analysis/log-stream-0.1/types.anvl");
const CATALOG: &[u8] =
    include_bytes!("../../../examples/log-analysis/log-stream-0.1/bindings.json");
const PACKAGE: &str = "pkg:anvl-log-stream-0.1";
const LIMITS: ResolveLimits = ResolveLimits::new(8, 64, 32, 100_000, 64, 65_536);

fn parsed(text: &str) -> Parsed {
    let source = SourceText::new(text.as_bytes());
    let lexed = lex(&source, LexLimits::new(text.len())).unwrap();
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
    .unwrap();
    assert!(parsed.is_build_accepted());
    parsed
}

fn profile() -> TrustedLogStream {
    TrustedLogStream::authenticate(TYPES.as_bytes(), CATALOG).unwrap()
}

#[test]
fn authenticated_aliases_target_three_bodyless_fixed_declarations() {
    let types = parsed(TYPES);
    let app = parsed(
        "module main; use log_stream::{read_chunk as receive, write_chunk as send, flush as finish};",
    );
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &types),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let graph = resolve_graph_with_log_stream(&inputs, LIMITS, &profile()).unwrap();
    assert!(
        graph.is_build_accepted(),
        "trusted aliases: {:?}",
        graph.diagnostic_codes()
    );
    let library = graph.module(PACKAGE, "log_stream").unwrap();
    let consumer = graph.module("pkg:cli", "main").unwrap();
    assert_eq!(library.symbols().len(), 7);
    assert_eq!(consumer.symbols().len(), 0);
    for (name, alias, operation) in [
        ("read_chunk", "receive", LogStreamOperation::ReadChunk),
        ("write_chunk", "send", LogStreamOperation::WriteChunk),
        ("flush", "finish", LogStreamOperation::Flush),
    ] {
        let symbol = library.symbol(name).unwrap();
        assert_eq!(symbol.kind(), DeclarationKind::Fn);
        assert_eq!(symbol.generic_arity(), 0);
        assert!(symbol.is_public());
        assert_eq!(symbol.span().start, TYPES.len());
        assert_eq!(symbol.span().end, TYPES.len());
        assert_eq!(library.export(name).unwrap().target_id(), symbol.id());
        assert_eq!(consumer.binding(alias).unwrap().target_id(), symbol.id());
        assert_eq!(graph.external_function(symbol.id()), Some(operation));
        assert_eq!(operation.name(), name);
    }
    assert_eq!(graph.trusted_log_stream(), Some(&profile()));
    assert!(graph.external_function("flush").is_none());
    assert!(
        graph
            .external_function(library.symbol("FlushResult").unwrap().id())
            .is_none()
    );
}

#[test]
fn ordinary_routes_do_not_invent_library_functions() {
    let types = parsed(TYPES);
    let app = parsed("module main; use log_stream::flush as finish;");
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &types),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    for graph in [
        resolve_graph(&inputs, LIMITS).unwrap(),
        resolve_graph_analysis(&inputs, LIMITS).unwrap(),
    ] {
        assert_eq!(graph.diagnostic_codes(), ["N2001"]);
        assert!(!graph.is_build_accepted());
        assert!(
            graph
                .module("pkg:cli", "main")
                .unwrap()
                .binding("finish")
                .is_none()
        );
        assert!(graph.trusted_log_stream().is_none());
        assert_eq!(
            graph.module(PACKAGE, "log_stream").unwrap().symbols().len(),
            4
        );
        for input in inputs {
            let raw: [u8; 32] = Sha256::digest(input.parsed.root().text().as_bytes()).into();
            assert_eq!(graph.source_identity(input), Some(raw));
        }
    }
}

#[test]
fn exact_assets_are_required_before_a_profile_can_be_minted() {
    let trusted = profile();
    let hex = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    assert_eq!(
        hex(trusted.types_digest()),
        "8920f3a706be6911c87c82aa374673e85622a8b7a6c0ddbbc2473d5f24874cda"
    );
    assert_eq!(
        hex(trusted.catalog_digest()),
        "d1edcd05344328daa10afd5c61b8daf666725d222db2bf0c31982bead51b56b3"
    );
    let changed_types = TYPES.replace("Unavailable", "unavailable");
    let changed_catalog = String::from_utf8(CATALOG.to_vec())
        .unwrap()
        .replace("\"io\"", "\"IO\"");
    for (types, catalog) in [
        (changed_types.as_bytes(), CATALOG),
        (TYPES.as_bytes(), changed_catalog.as_bytes()),
        (&TYPES.as_bytes()[..TYPES.len() - 1], CATALOG),
        (TYPES.as_bytes(), &CATALOG[..CATALOG.len() - 1]),
        (TYPES.as_bytes(), b"{}".as_slice()),
    ] {
        assert_eq!(
            TrustedLogStream::authenticate(types, catalog),
            Err(ResolveError::TrustedLogStreamRejected)
        );
    }
}

#[test]
fn authenticated_profile_cannot_be_attached_to_changed_or_missing_types() {
    let trusted = profile();
    let app = parsed("module main; use log_stream::flush;");
    let types = parsed(TYPES);
    let changed = parsed(&TYPES.replace("Unavailable", "unavailable"));
    let body = parsed(&format!(
        "{TYPES}\npub fn flush(channel:u8) -> u8 {{ channel }}"
    ));
    let renamed = parsed(&TYPES.replace("module log_stream", "module impostor"));
    for input in [
        ModuleInput::new(PACKAGE, "log_stream", &changed),
        ModuleInput::new(PACKAGE, "log_stream", &body),
        ModuleInput::new("pkg:impostor", "log_stream", &types),
        ModuleInput::new(PACKAGE, "impostor", &renamed),
    ] {
        assert_eq!(
            resolve_graph_with_log_stream(
                &[input, ModuleInput::new("pkg:cli", "main", &app)],
                LIMITS,
                &trusted
            ),
            Err(ResolveError::TrustedLogStreamRejected)
        );
    }
    assert_eq!(
        resolve_graph_with_log_stream(
            &[ModuleInput::new("pkg:cli", "main", &app)],
            LIMITS,
            &trusted
        ),
        Err(ResolveError::TrustedLogStreamRejected)
    );
}

#[test]
fn source_names_and_import_collisions_never_become_external_authority() {
    let trusted = profile();
    let types = parsed(TYPES);
    let ordinary = parsed("module main; fn flush(channel:u8) -> u8 { channel }");
    let collision =
        parsed("module main; use log_stream::flush; fn flush(channel:u8) -> u8 { channel }");
    let lookalike = parsed("module log_stream; pub fn flush(channel:u8) -> u8 { channel }");
    let no_import = resolve_graph_with_log_stream(
        &[
            ModuleInput::new(PACKAGE, "log_stream", &types),
            ModuleInput::new("pkg:cli", "main", &ordinary),
        ],
        LIMITS,
        &trusted,
    )
    .unwrap();
    assert!(no_import.is_build_accepted());
    assert!(
        no_import
            .external_function(
                no_import
                    .module("pkg:cli", "main")
                    .unwrap()
                    .symbol("flush")
                    .unwrap()
                    .id()
            )
            .is_none()
    );
    let collision = resolve_graph_with_log_stream(
        &[
            ModuleInput::new(PACKAGE, "log_stream", &types),
            ModuleInput::new("pkg:cli", "main", &collision),
        ],
        LIMITS,
        &trusted,
    )
    .unwrap();
    assert_eq!(collision.diagnostic_codes(), ["N2002"]);
    assert!(!collision.is_build_accepted());
    assert!(
        collision
            .module("pkg:cli", "main")
            .unwrap()
            .binding("flush")
            .is_none()
    );
    assert!(
        collision
            .external_function(
                collision
                    .module(PACKAGE, "log_stream")
                    .unwrap()
                    .symbol("flush")
                    .unwrap()
                    .id()
            )
            .is_none()
    );
    let ordinary = resolve_graph(
        &[ModuleInput::new(PACKAGE, "log_stream", &lookalike)],
        LIMITS,
    )
    .unwrap();
    assert!(ordinary.is_build_accepted());
    assert!(
        ordinary
            .external_function(
                ordinary
                    .module(PACKAGE, "log_stream")
                    .unwrap()
                    .symbol("flush")
                    .unwrap()
                    .id()
            )
            .is_none()
    );
}

#[test]
fn same_package_log_stream_shadow_keeps_ordinary_function_identity() {
    let types = parsed(TYPES);
    let shadow = parsed("module log_stream; pub fn flush(channel:u8) -> u8 { channel }");
    let app = parsed("module main; use log_stream::flush as finish;");
    let graph = resolve_graph_with_log_stream(
        &[
            ModuleInput::new(PACKAGE, "log_stream", &types),
            ModuleInput::new("pkg:cli", "log_stream", &shadow),
            ModuleInput::new("pkg:cli", "main", &app),
        ],
        LIMITS,
        &profile(),
    )
    .unwrap();
    assert!(graph.is_build_accepted(), "{:?}", graph.diagnostic_codes());
    let trusted = graph
        .module(PACKAGE, "log_stream")
        .unwrap()
        .symbol("flush")
        .unwrap()
        .id();
    let ordinary = graph
        .module("pkg:cli", "log_stream")
        .unwrap()
        .symbol("flush")
        .unwrap()
        .id();
    let imported = graph
        .module("pkg:cli", "main")
        .unwrap()
        .binding("finish")
        .unwrap()
        .target_id();
    assert_eq!(imported, ordinary);
    assert_ne!(imported, trusted);
    assert_eq!(graph.external_function(imported), None);
    assert_eq!(
        graph.external_function(trusted),
        Some(LogStreamOperation::Flush)
    );
}

#[test]
fn two_foreign_log_stream_candidates_do_not_prefer_the_trusted_one() {
    let types = parsed(TYPES);
    let other = parsed("module log_stream; pub fn flush(channel:u8) -> u8 { channel }");
    let app = parsed("module main; use log_stream::flush as finish;");
    let graph = resolve_graph_with_log_stream(
        &[
            ModuleInput::new(PACKAGE, "log_stream", &types),
            ModuleInput::new("pkg:other", "log_stream", &other),
            ModuleInput::new("pkg:cli", "main", &app),
        ],
        LIMITS,
        &profile(),
    )
    .unwrap();
    assert_eq!(graph.diagnostic_codes(), ["N2001"]);
    assert!(!graph.is_build_accepted());
    assert!(
        graph
            .module("pkg:cli", "main")
            .unwrap()
            .binding("finish")
            .is_none()
    );
    let trusted = graph
        .module(PACKAGE, "log_stream")
        .unwrap()
        .symbol("flush")
        .unwrap()
        .id();
    assert_eq!(graph.external_function(trusted), None);
}

#[test]
fn legitimate_reexport_preserves_the_authenticated_target_identity() {
    let types = parsed(TYPES);
    let relay = parsed("module relay; pub use log_stream::flush as forward;");
    let app = parsed("module main; use relay::forward as finish;");
    let graph = resolve_graph_with_log_stream(
        &[
            ModuleInput::new(PACKAGE, "log_stream", &types),
            ModuleInput::new("pkg:cli", "relay", &relay),
            ModuleInput::new("pkg:cli", "main", &app),
        ],
        LIMITS,
        &profile(),
    )
    .unwrap();
    assert!(graph.is_build_accepted(), "{:?}", graph.diagnostic_codes());
    let trusted = graph
        .module(PACKAGE, "log_stream")
        .unwrap()
        .symbol("flush")
        .unwrap()
        .id();
    let relay = graph.module("pkg:cli", "relay").unwrap();
    let app = graph.module("pkg:cli", "main").unwrap();
    assert_eq!(relay.binding("forward").unwrap().target_id(), trusted);
    assert_eq!(relay.export("forward").unwrap().target_id(), trusted);
    assert_eq!(app.binding("finish").unwrap().target_id(), trusted);
    assert_eq!(
        graph.external_function(trusted),
        Some(LogStreamOperation::Flush)
    );
}

#[test]
fn profile_source_identity_matches_an_independently_frozen_vector() {
    // Computed independently with .NET SHA256, not either production identity
    // helper: ASCII domain + NUL + literal types/catalog digests + source digest.
    // Source is exactly UTF-8 "module main;" (no newline), SHA256
    // 7ae88b0306e9f459a351d75471f533af19dc12f477c5afdf4773d56d15cb2ce4.
    // The full domain-separated transcript has 123 bytes.
    let types = parsed(TYPES);
    let app = parsed("module main;");
    let input = ModuleInput::new("pkg:cli", "main", &app);
    let trusted = profile();
    let graph = resolve_graph_with_log_stream(
        &[ModuleInput::new(PACKAGE, "log_stream", &types), input],
        LIMITS,
        &trusted,
    )
    .unwrap();
    assert!(graph.is_build_accepted());
    for identity in [
        trusted.source_identity(input),
        graph.source_identity(input).unwrap(),
    ] {
        let hex = identity
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert_eq!(
            hex,
            "6bfdf0b8e2b6ff86615146ea50bc48e416ffa23957d18c653beffe0b5272bc0a"
        );
    }
}

#[test]
fn installing_three_declarations_charges_exactly_three_extra_operations() {
    let types = parsed(TYPES);
    let app = parsed("module main;");
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &types),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let trusted = profile();
    // No imports: the only extra resolver operations are the three fixed
    // declarations. The measured ordinary threshold is an independent baseline.
    let minimum = |with_profile| {
        for operations in 0..100 {
            let limits = ResolveLimits {
                max_operations: operations,
                ..LIMITS
            };
            let result = if with_profile {
                resolve_graph_with_log_stream(&inputs, limits, &trusted)
            } else {
                resolve_graph(&inputs, limits)
            };
            match result {
                Ok(graph) => {
                    assert!(graph.is_build_accepted(), "{:?}", graph.diagnostic_codes());
                    return operations;
                }
                Err(ResolveError::LimitExceeded(ResolveLimit::Operations)) => {}
                other => panic!("unexpected operation-boundary result: {other:?}"),
            }
        }
        panic!("operation probe exceeded its fixed 100-attempt bound");
    };
    let ordinary = minimum(false);
    let authenticated = minimum(true);
    assert_eq!(authenticated, ordinary + 3);
}

#[test]
fn snapshots_bind_the_same_source_to_both_authenticated_assets() {
    let trusted = profile();
    let types = parsed(TYPES);
    let app = parsed("module main;");
    let changed = parsed("module main; fn innocent() -> u8 { 1_u8 }");
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &types),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let ordinary = resolve_graph(&inputs, LIMITS).unwrap();
    let graph = resolve_graph_with_log_stream(&inputs, LIMITS, &trusted).unwrap();
    for input in inputs {
        assert!(graph.matches_source(input));
        let identity = graph.source_identity(input).unwrap();
        assert_eq!(identity, trusted.source_identity(input));
        assert_ne!(Some(identity), ordinary.source_identity(input));
    }
    let changed = ModuleInput::new("pkg:cli", "main", &changed);
    assert!(!graph.matches_source(changed));
    assert!(graph.source_identity(changed).is_none());
    assert!(
        graph
            .source_identity(ModuleInput::new("pkg:other", "main", &app))
            .is_none()
    );
}

#[test]
fn trusted_declarations_and_catalog_are_charged_to_existing_bounds() {
    let types = parsed(TYPES);
    let app = parsed("module main; use log_stream::flush as finish;");
    let inputs = [
        ModuleInput::new(PACKAGE, "log_stream", &types),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let bytes = inputs
        .iter()
        .map(|input| {
            input.package_id.len() + input.module_path.len() + input.parsed.root().text_range().end
        })
        .sum::<usize>()
        + CATALOG.len();
    let exact = ResolveLimits {
        max_modules: 2,
        max_declarations: 7,
        max_imports: 1,
        max_input_bytes: bytes,
        ..LIMITS
    };
    assert!(
        resolve_graph_with_log_stream(&inputs, exact, &profile())
            .unwrap()
            .is_build_accepted()
    );
    for (limits, limit) in [
        (
            ResolveLimits {
                max_modules: 1,
                ..exact
            },
            ResolveLimit::Modules,
        ),
        (
            ResolveLimits {
                max_declarations: 6,
                ..exact
            },
            ResolveLimit::Declarations,
        ),
        (
            ResolveLimits {
                max_imports: 0,
                ..exact
            },
            ResolveLimit::Imports,
        ),
        (
            ResolveLimits {
                max_input_bytes: bytes - 1,
                ..exact
            },
            ResolveLimit::InputBytes,
        ),
        (
            ResolveLimits {
                max_operations: 0,
                ..exact
            },
            ResolveLimit::Operations,
        ),
    ] {
        assert_eq!(
            resolve_graph_with_log_stream(&inputs, limits, &profile()),
            Err(ResolveError::LimitExceeded(limit))
        );
    }
    let mut operations = 0;
    loop {
        let limited = ResolveLimits {
            max_operations: operations,
            ..exact
        };
        match resolve_graph_with_log_stream(&inputs, limited, &profile()) {
            Ok(graph) => {
                assert!(graph.is_build_accepted());
                break;
            }
            Err(ResolveError::LimitExceeded(ResolveLimit::Operations)) => operations += 1,
            other => panic!("unexpected operation-boundary result: {other:?}"),
        }
        assert!(operations < 100, "bounded resolver witness");
    }
    assert!(operations > 3);
    assert_eq!(
        resolve_graph_with_log_stream(
            &inputs,
            ResolveLimits {
                max_operations: operations - 1,
                ..exact
            },
            &profile()
        ),
        Err(ResolveError::LimitExceeded(ResolveLimit::Operations))
    );
}
