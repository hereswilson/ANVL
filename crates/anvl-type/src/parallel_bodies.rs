use super::*;
use std::num::NonZeroUsize;

/// First-pass definition counts, excluding mandatory effect fixed-point passes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BodyStats {
    pub checked: usize,
    pub reused: usize,
    pub compared: usize,
    /// Textually unchanged bodies rechecked after an interface, location or profile change.
    pub invalidated_unchanged: usize,
}

#[derive(PartialEq)]
struct Interface {
    package: Box<str>,
    module: Box<str>,
    limits: TypeLimits,
    constants: ConstConfig,
    // Keep separate pieces so moving a body boundary cannot create a false match.
    outside_bodies: Vec<Box<str>>,
}

struct Entry {
    start: usize,
    body: Box<str>,
    facts: Option<TypeChecker>,
}

/// Caller-owned, single-revision body results for an ordinary single-module build.
/// The resolver, declaration and constant checks always run before lookup.
pub struct BodyCache {
    verify: bool,
    interface: Option<Interface>,
    entries: BTreeMap<Box<str>, Entry>,
    stats: BodyStats,
}

impl BodyCache {
    pub fn new(verify: bool) -> Self {
        Self {
            verify,
            interface: None,
            entries: BTreeMap::new(),
            stats: BodyStats::default(),
        }
    }

    pub fn stats(&self) -> BodyStats {
        self.stats
    }

    pub fn check(
        &mut self,
        input: ModuleInput<'_>,
        resolved: &ResolvedGraph,
        limits: TypeLimits,
        constants: ConstConfig,
        workers: NonZeroUsize,
    ) -> Result<CheckedGraph, TypeError> {
        self.stats = BodyStats::default();
        if resolved.trusted_log_stream().is_some() {
            self.entries.clear();
            self.interface = None;
            return Err(TypeError::RejectedInput);
        }
        let result = check_modules_inner(
            &[input],
            resolved,
            limits,
            CheckMode::Build,
            constants,
            PatternConfig::core0(),
            workers,
            Some(self),
        );
        if !matches!(&result, Ok(graph) if graph.is_build_accepted()) {
            self.entries.clear();
            self.interface = None;
        }
        result
    }

    pub(super) fn prepare(
        &mut self,
        input: ModuleInput<'_>,
        limits: TypeLimits,
        constants: ConstConfig,
        functions: &BTreeMap<Box<str>, SourceFunction>,
    ) {
        let source = input.parsed.root().view().text();
        let mut blocks = functions
            .iter()
            .filter_map(|(id, function)| {
                let node = function.node.as_ref()?;
                let body = child(node, SyntaxKind::Block)?;
                Some((id, node.text_range().start, body.text_range()))
            })
            .collect::<Vec<_>>();
        blocks.sort_unstable_by_key(|(_, _, span)| span.start);
        let mut outside_bodies = Vec::with_capacity(blocks.len() + 1);
        let mut cursor = 0;
        for (_, _, span) in &blocks {
            outside_bodies.push(source[cursor..span.start].into());
            cursor = span.end;
        }
        outside_bodies.push(source[cursor..].into());
        let interface = Interface {
            package: input.package_id.into(),
            module: input.module_path.into(),
            limits,
            constants,
            outside_bodies,
        };
        let compatible = self.interface.as_ref() == Some(&interface);
        self.interface = Some(interface);
        let mut previous = std::mem::take(&mut self.entries);
        for (id, start, span) in blocks {
            let body = &source[span.start..span.end];
            let reusable = previous.remove(id).filter(|old| old.body.as_ref() == body);
            let entry = match reusable {
                // Expression and binder IDs depend on absolute source offsets.
                Some(old) if compatible && old.start == start => old,
                other => {
                    self.stats.invalidated_unchanged += usize::from(other.is_some());
                    Entry {
                        start,
                        body: body.into(),
                        facts: None,
                    }
                }
            };
            self.entries.insert(id.clone(), entry);
        }
    }
}

pub(super) fn check(
    module: &ResolvedModule,
    environment: &SourceEnvironment,
    checker: &mut TypeChecker,
    functions: &BTreeMap<Box<str>, SourceFunction>,
    resolved: &ResolvedGraph,
    workers: NonZeroUsize,
    cache: Option<&mut BodyCache>,
) -> Result<(), TypeError> {
    if checker.exhausted {
        return Ok(());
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
    let verify = cache.as_ref().is_some_and(|c| c.verify);
    let lookup = |function: &SourceFunction| {
        cache
            .as_ref()
            .and_then(|c| c.entries.get(function.generic.symbol()))
            .and_then(|entry| entry.facts.as_ref())
    };
    let evaluate = |index, job: &(&SourceFunction, effects::State, bool)| {
        if let Some(saved) = lookup(job.0) {
            if verify && build(index, job) != *saved {
                return Err(TypeError::BodyCacheMismatch);
            }
            return Ok((saved.clone(), true));
        }
        Ok((build(index, job), false))
    };
    let mut added = Vec::new();
    let mut reused = 0;
    let mut checked = 0;
    let result = parallel::for_each_ordered(&jobs, workers, evaluate, |index, result| {
        let (local, hit) = result.map_err(Some)?;
        let (function, _, external) = &jobs[index];
        if local.exhausted
            || !local.diagnostics.is_empty()
            || !local.holes.is_empty()
            || !fits(checker, &local)
        {
            // Preserve diagnostic tokens and exact stops with the remaining global fuel.
            checked += 1;
            if *external {
                ownership::check_function(function, module, environment, checker);
            } else {
                check_source_function_body(function, module, environment, checker);
            }
        } else {
            if hit {
                reused += 1;
            } else {
                checked += 1;
            }
            if cache.is_some() && !hit {
                added.push((function.generic.symbol(), local.clone()));
            }
            merge(checker, local);
        }
        if checker.exhausted { Err(None) } else { Ok(()) }
    });
    if let Err(Some(error)) = result {
        return Err(error);
    }
    if let Some(cache) = cache {
        for (id, facts) in added {
            if let Some(entry) = cache.entries.get_mut(id) {
                entry.facts = Some(facts);
            }
        }
        cache.stats.checked = checked;
        cache.stats.reused = reused;
        cache.stats.compared = if verify { reused } else { 0 };
    }
    Ok(())
}

#[cfg(test)]
impl BodyCache {
    pub(super) fn corrupt_first_body(&mut self) {
        let facts = self
            .entries
            .values_mut()
            .find_map(|e| e.facts.as_mut())
            .unwrap();
        facts.metrics.operations += 1;
    }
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
