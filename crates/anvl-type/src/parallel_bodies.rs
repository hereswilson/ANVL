use super::*;
use std::num::NonZeroUsize;

pub(super) fn check(
    module: &ResolvedModule,
    environment: &SourceEnvironment,
    checker: &mut TypeChecker,
    functions: &BTreeMap<Box<str>, SourceFunction>,
    resolved: &ResolvedGraph,
    workers: NonZeroUsize,
) {
    if checker.exhausted {
        return;
    }
    let jobs = module
        .symbols()
        .iter()
        .filter_map(|symbol| {
            functions.get(symbol.id()).map(|function| {
                (
                    function,
                    checker.effect_state.for_function(symbol.id()),
                    resolved.external_function(symbol.id()).is_some(),
                )
            })
        })
        .collect::<Vec<_>>();
    let limits = checker.limits;
    let mode = checker.mode;
    let pattern_config = checker.pattern_config;
    let source_modules = checker.source_modules.clone();
    // Scope-local Rc loop exits never cross a worker boundary.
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
    let build =
        |_: usize, (function, state, external): &(&SourceFunction, effects::State, bool)| {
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
                return_type: None,
                local_binders: BTreeMap::new(),
                binder_descriptors: function.binders.clone(),
                loop_results: Vec::new(),
            };
            // Every definition gets the same finite local budget, independent of scheduling.
            let mut local = TypeChecker::new(limits, mode).expect("validated type limits");
            local.retain_accepted_types = false;
            local.pattern_config = pattern_config;
            local.source_modules = source_modules.clone();
            local.effect_state = state.clone();
            if *external {
                ownership::check_function(function, module, &environment, &mut local);
            } else {
                check_source_function_body(function, module, &environment, &mut local);
            }
            local
        };
    let _ = parallel::for_each_ordered(&jobs, workers, build, |index, local| {
        let (function, _, external) = &jobs[index];
        if local.exhausted
            || !local.diagnostics.is_empty()
            || !local.holes.is_empty()
            || !fits(checker, &local)
        {
            // Preserve diagnostic tokens and exact stops with the remaining global fuel.
            if *external {
                ownership::check_function(function, module, environment, checker);
            } else {
                check_source_function_body(function, module, environment, checker);
            }
        } else {
            merge(checker, local);
        }
        if checker.exhausted { Err(()) } else { Ok(()) }
    });
}

fn fits(parent: &TypeChecker, local: &TypeChecker) -> bool {
    let a = parent.metrics;
    let b = local.metrics;
    let limits = parent.limits;
    [
        (a.operations, b.operations, limits.max_operations),
        (a.evidence, b.evidence, limits.max_evidence),
        (
            a.response_bytes,
            b.response_bytes,
            limits.max_response_bytes,
        ),
        (a.diagnostics, b.diagnostics, limits.max_diagnostics),
        (
            a.explanation_operations,
            b.explanation_operations,
            limits.max_explanation_operations,
        ),
    ]
    .into_iter()
    .all(|(a, b, max)| a.checked_add(b).is_some_and(|sum| sum <= max))
}

fn merge(parent: &mut TypeChecker, local: TypeChecker) {
    parent.metrics.operations += local.metrics.operations;
    parent.metrics.evidence += local.metrics.evidence;
    parent.metrics.response_bytes += local.metrics.response_bytes;
    parent.metrics.diagnostics += local.metrics.diagnostics;
    parent.metrics.explanation_operations += local.metrics.explanation_operations;
    parent.metrics.inference_variables = parent
        .metrics
        .inference_variables
        .max(local.metrics.inference_variables);
    macro_rules! merge_maps { ($($field:ident),+ $(,)?) => { $(
        // append() would merge the entire growing map once per definition.
        for (key, value) in local.$field { parent.$field.insert(key, value); }
    )+ }; }
    merge_maps!(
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
    parent.operators.extend(local.operators);
    parent.source_operations.extend(local.source_operations);
    parent.effect_state.merge_body(local.effect_state);
    let a = &mut parent.pattern_metrics;
    let b = local.pattern_metrics;
    a.matches = a.matches.saturating_add(b.matches);
    a.arms = a.arms.saturating_add(b.arms);
    a.specialization_steps = a
        .specialization_steps
        .saturating_add(b.specialization_steps);
    a.maximum_live_matrix_cells = a.maximum_live_matrix_cells.max(b.maximum_live_matrix_cells);
    a.maximum_pattern_depth = a.maximum_pattern_depth.max(b.maximum_pattern_depth);
    a.witness_nodes = a.witness_nodes.saturating_add(b.witness_nodes);
    a.witnesses = a.witnesses.saturating_add(b.witnesses);
}
