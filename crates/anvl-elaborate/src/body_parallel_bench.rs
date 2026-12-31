//! Isolated body scheduling experiment; never used by a production build.
use super::*;
use std::{cell::Cell, time::Instant};

thread_local! { pub(super) static WORKERS: Cell<usize> = const { Cell::new(0) }; }

type Instance<'a> = (&'a Symbol, SyntaxNode, Box<[CanonicalType]>);
type BodyJob<'a> = (&'a Instance<'a>, &'a DigestDescriptor);

#[allow(clippy::too_many_arguments)]
pub(super) fn measure(
    module: &ResolvedModule,
    checked: &CheckedGraph,
    semantic: &BuildMetadata,
    functions: &[Instance<'_>],
    subjects: &[DigestDescriptor],
    indexes: &std::collections::HashMap<instantiation::InstanceKey, DefinitionIndex>,
    context: &Arc<anvl_semantic::CheckedNominalContext>,
    operators: &HashSet<(SourceExpressionId, &str)>,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
) {
    let workers = WORKERS.get();
    if workers == 0 {
        return;
    }
    let jobs = functions.iter().zip(subjects).collect::<Vec<_>>();
    let run = |jobs: &[BodyJob<'_>]| {
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
            .target_pointer_width(target)
            .nominal_context(context.clone());
        let mut count = 0;
        for ((symbol, node, arguments), owner) in jobs.iter().copied() {
            let lowerer = Lowerer {
                module,
                checked,
                operators,
                semantic,
                indexes,
                subjects,
                source_symbol: symbol.id(),
                type_arguments: arguments,
                context,
                builder: None,
                owner: owner.clone(),
                ordinal: 0,
                temp_binder: 0,
                source_offset: None,
                source_offsets: None,
                max_nodes: limits.max_nodes - count,
                max_depth: limits.max_depth,
                constants: BTreeMap::new(),
                cache_constants: false,
                loops: 0,
                has_fallible_allocation: false,
            };
            count += preflight_function(lowerer, node).unwrap().0;
            let mut lowerer = Lowerer {
                module,
                checked,
                operators,
                semantic,
                indexes,
                subjects,
                source_symbol: symbol.id(),
                type_arguments: arguments,
                context,
                builder: Some(&mut builder),
                owner: owner.clone(),
                ordinal: 0,
                temp_binder: 0,
                source_offset: None,
                source_offsets: None,
                max_nodes: limits.max_nodes,
                max_depth: limits.max_depth,
                constants: BTreeMap::new(),
                cache_constants: false,
                loops: 0,
                has_fallible_allocation: false,
            };
            lowerer
                .lower_contracts(node, CheckedContractPhase::Requires, 1)
                .unwrap();
            lowerer
                .lower_body(&child(node, SyntaxKind::Block).unwrap(), 1)
                .unwrap();
            lowerer
                .lower_contracts(node, CheckedContractPhase::Ensures, 1)
                .unwrap();
        }
        (builder, count)
    };
    let chunk_size = jobs.len().div_ceil(workers);
    let started = Instant::now();
    let serial = jobs.chunks(chunk_size).map(run).collect::<Vec<_>>();
    let serial_ms = started.elapsed().as_secs_f64() * 1000.0;
    let started = Instant::now();
    let parallel = std::thread::scope(|scope| {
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
    assert_eq!(serial, parallel, "ordered body fragments must be identical");
    assert!(serial.iter().map(|(_, count)| count).sum::<usize>() < limits.max_nodes);
    eprintln!(
        "body profile: elaboration: workers={workers} functions={} serial_ms={serial_ms:.3} parallel_ms={parallel_ms:.3}",
        jobs.len()
    );
}

#[test]
#[ignore = "release-only scheduling measurement; requires ANVL_BODY_PROFILE_INPUT"]
fn measure_body_scheduling() {
    let path = std::env::var("ANVL_BODY_PROFILE_INPUT").expect("set ANVL_BODY_PROFILE_INPUT");
    let bytes = std::fs::read(path).unwrap();
    for _ in 0..5 {
        for workers in [1, 2, 4, 8, 16, 22] {
            WORKERS.set(workers);
            // The ordinary compiler still builds and admits its serial graph.
            compile_source_with_compilation_limits(
                &bytes,
                TargetPointerWidth::W64,
                CompilationLimits::ordinary_programs(),
            )
            .unwrap();
        }
    }
    WORKERS.set(0);
}
