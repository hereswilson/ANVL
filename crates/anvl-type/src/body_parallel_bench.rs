//! Isolated body scheduling experiment; never used by a production build.
use super::*;
use std::{cell::Cell, time::Instant};

thread_local! { pub(super) static WORKERS: Cell<usize> = const { Cell::new(0) }; }

pub(super) fn measure(
    module: &ResolvedModule,
    environment: &SourceEnvironment,
    seed: &TypeChecker,
    functions: &BTreeMap<Box<str>, SourceFunction>,
) {
    let workers = WORKERS.get();
    if workers == 0 {
        return;
    }
    let jobs = module
        .symbols()
        .iter()
        .filter_map(|symbol| functions.get(symbol.id()))
        .collect::<Vec<_>>();
    assert!(jobs.iter().all(|function| function.node.is_some()));
    // Capture only immutable module tables. Scope-local Rc loop exits are built
    // inside each worker and never cross a thread boundary.
    let SourceEnvironment {
        values,
        constant_values,
        constant_symbols,
        functions,
        equality_definitions,
        copy_definitions,
        aliases,
        pattern_definitions,
        pattern_names,
        module_nfc_names,
        pointer_width,
        ..
    } = environment;
    let run = |jobs: &[&SourceFunction]| {
        let environment = SourceEnvironment {
            values: values.clone(),
            constant_values: constant_values.clone(),
            constant_symbols: constant_symbols.clone(),
            functions: functions.clone(),
            equality_definitions: equality_definitions.clone(),
            copy_definitions: copy_definitions.clone(),
            aliases: aliases.clone(),
            pattern_definitions: pattern_definitions.clone(),
            pattern_names: pattern_names.clone(),
            module_nfc_names: module_nfc_names.clone(),
            pointer_width: *pointer_width,
            ..SourceEnvironment::default()
        };
        let mut checker = seed.clone();
        for function in jobs {
            check_source_function_body(function, module, &environment, &mut checker);
        }
        checker
    };
    let started = Instant::now();
    let serial = run(&jobs);
    let serial_ms = started.elapsed().as_secs_f64() * 1000.0;
    let chunk_size = jobs.len().div_ceil(workers);
    let started = Instant::now();
    let results = std::thread::scope(|scope| {
        let handles = jobs
            .chunks(chunk_size)
            .map(|chunk| {
                let run = &run;
                scope.spawn(move || run(chunk))
            })
            .collect::<Vec<_>>();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect::<Vec<_>>()
    });
    let parallel_ms = started.elapsed().as_secs_f64() * 1000.0;
    // Successful, comfortably in-budget input is required. This experiment does
    // not implement the global limit/diagnostic merge needed for a parallel CLI.
    assert!(serial.diagnostics.is_empty() && !serial.exhausted);
    assert!(
        results
            .iter()
            .all(|result| result.diagnostics.is_empty() && !result.exhausted)
    );
    macro_rules! compare_maps { ($($field:ident),+ $(,)?) => { $(
        let mut merged = BTreeMap::new();
        for result in &results {
            for (key, value) in &result.$field {
                if let Some(previous) = merged.insert(key, value) { assert_eq!(previous, value); }
            }
        }
        assert_eq!(merged, serial.$field.iter().collect::<BTreeMap<_, _>>(), stringify!($field));
    )+ }; }
    compare_maps!(
        source_types,
        source_effects,
        source_pattern_bindings,
        source_match_patterns,
        source_literals,
        source_conversions,
        source_text_literals,
        source_record_fields,
        source_field_projections,
        source_binders,
        source_contract_results,
        source_parameter_copy,
        source_local_reads,
        source_constant_reads,
        source_assignment_targets,
        source_index_assignment_targets,
        source_field_assignment_targets,
        source_indexed_places,
        source_direct_calls,
        source_function_uses,
        source_function_values,
        source_builtin_function_values,
        source_function_view_inputs,
        source_indirect_calls,
        source_variant_constructors,
        source_postfix_types,
        source_text_queries,
        source_builtin_calls
    );
    assert!(seed.operators.is_empty() && seed.source_operations.is_empty());
    assert_eq!(
        results
            .iter()
            .flat_map(|result| &result.operators)
            .collect::<Vec<_>>(),
        serial.operators.iter().collect::<Vec<_>>()
    );
    assert_eq!(
        results
            .iter()
            .flat_map(|result| &result.source_operations)
            .collect::<Vec<_>>(),
        serial.source_operations.iter().collect::<Vec<_>>()
    );
    assert_eq!(
        results
            .iter()
            .map(|result| result.metrics.operations - seed.metrics.operations)
            .sum::<usize>(),
        serial.metrics.operations - seed.metrics.operations
    );
    assert_eq!(
        results
            .iter()
            .map(|result| result.metrics.response_bytes - seed.metrics.response_bytes)
            .sum::<usize>(),
        serial.metrics.response_bytes - seed.metrics.response_bytes
    );
    eprintln!(
        "body profile: type check: workers={workers} functions={} serial_ms={serial_ms:.3} parallel_ms={parallel_ms:.3}",
        jobs.len()
    );
}

#[test]
#[ignore = "release-only scheduling measurement; requires ANVL_BODY_PROFILE_INPUT"]
fn measure_body_scheduling() {
    let path = std::env::var("ANVL_BODY_PROFILE_INPUT").expect("set ANVL_BODY_PROFILE_INPUT");
    let bytes = std::fs::read(path).unwrap();
    let source = SourceText::new(bytes);
    let lexical = lex(&source, LexLimits::new(4_194_304)).unwrap();
    let parsed = anvl_syntax::parse(
        &source,
        &lexical,
        anvl_syntax::ParseLimits::new(
            4_194_304,
            4_194_304,
            256,
            anvl_syntax::TreeLimits::new(4_194_304, 4_194_304, 256),
        ),
    )
    .unwrap();
    assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
    let inputs = [ModuleInput::new("pkg:cli", "main", &parsed)];
    let resolved = anvl_resolve::resolve_graph(
        &inputs,
        anvl_resolve::ResolveLimits::new(1, 4096, 0, 100_000, 64, 4_194_304 + 65_536),
    )
    .unwrap();
    assert!(resolved.is_build_accepted(), "{:?}", resolved.diagnostics());
    for _ in 0..5 {
        for workers in [1, 2, 4, 8, 16, 22] {
            WORKERS.set(workers);
            let checked = check_modules(
                &inputs,
                &resolved,
                TypeLimits::new(256, 10_000_000, 65_536, 262_144, 128, 262_144, 64 << 20).unwrap(),
                CheckMode::Build,
                ConstConfig::core0(64).unwrap(),
                PatternConfig::core0(),
            )
            .unwrap();
            assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
        }
    }
    WORKERS.set(0);
}
