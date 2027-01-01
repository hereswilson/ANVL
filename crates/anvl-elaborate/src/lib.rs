#![forbid(unsafe_code)]

#[cfg(test)]
mod body_parallel_bench;
mod explain;
mod instantiation;
pub mod library;
mod log_stream;
mod pipeline;
pub use log_stream::{
    LiveBoundaryFailure, LiveBoundaryPhase, ReplayEngine, SourceLiveOutput,
    execute_log_stream_source, execute_log_stream_source_with_cost_policy,
    replay_log_stream_flush_source, replay_log_stream_source,
};
#[doc(hidden)]
pub use log_stream::{
    PreparedLogStreamReplay, execute_log_stream_source_with_shared,
    execute_log_stream_source_with_shared_buffers, replay_log_stream_source_with_shared,
};
#[doc(hidden)]
pub use pipeline::compile_log_stream_source_with_shared;
#[cfg(feature = "cli")]
#[doc(hidden)]
pub use pipeline::compile_native_stream_source_with_shared;
pub use pipeline::{
    CheckedCompilationError, Compilation, CompilationDiagnostic, CompilationLimits, DisplayPayload,
    DisplayShape, FunctionPlace, MAX_PROGRAM_FILES, ModuleSource, NominalDisplay,
    PreparedSourceReference, ResidentCompiler, SourceExecutionError, SourceReferenceOutput,
    VariantDisplay, compile_log_stream_source, compile_modules_for_check_with_workers,
    compile_modules_for_native_with_workers, compile_modules_for_process_exit_with_workers,
    compile_source, compile_source_for_native_with_workers, compile_source_for_process_exit,
    compile_source_for_process_exit_with_workers, compile_source_with_admission,
    compile_source_with_admission_and_compilation_limits,
    compile_source_with_admission_and_diagnostics, compile_source_with_admission_and_limits,
    compile_source_with_compilation_limits, compile_source_with_limits,
    compile_source_with_profile, compile_source_with_profile_and_workers, execute_source_reference,
    execute_source_reference_with_compilation_limits, execute_source_reference_with_limits,
    source_position,
};
#[cfg(feature = "cli")]
pub use pipeline::{FunctionImpact, compile_source_for_impact};

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use anvl_resolve::{DeclarationKind, ModuleInput, ResolvedGraph, ResolvedModule, Symbol};
use anvl_runtime::{
    BinaryOperator, BinderId, CallArgument, CheckedPattern, ContractPhase, ContractProofStatus,
    DefinitionIndex, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraph,
    ExecutableGraphBuilder, ExecutableNodeFacts, GraphError, IntegerWidth, MatchArm, NodeIndex,
    Parameter, ParameterMode as RuntimeParameterMode, PlaceProjection, RuntimeValue, SemanticOp,
    ShortCircuitOperator, TargetPointerWidth, UnaryOperator,
};
use anvl_semantic::{AccessTransition, BuildMetadata, DigestDescriptor, ValueCategory};
use anvl_spec::{SyntaxKind, TokenKind};
use anvl_syntax::{LeafKind, NodeKind, SyntaxNodeView as SyntaxNode};
use anvl_type::{
    CanonicalType, CheckedBinderDescriptor, CheckedContractPhase, CheckedGraph,
    CheckedMatchPattern, CheckedScalarLiteral, ConstValue, Effect, ParameterMode, PrimitiveType,
    SourceExpressionId, source_expression_id,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ElaborationLimits {
    max_definitions: usize,
    max_nodes: usize,
    max_depth: usize,
    max_instantiations: usize,
    every_function: bool,
}

impl ElaborationLimits {
    pub const fn new(max_definitions: usize, max_nodes: usize, max_depth: usize) -> Self {
        Self {
            max_definitions,
            max_nodes,
            max_depth,
            max_instantiations: 250_000,
            every_function: false,
        }
    }

    /// Package configuration may raise the total backstop, never the per-definition cap.
    pub const fn with_max_instantiations(mut self, total: usize) -> Self {
        self.max_instantiations = total;
        self
    }

    /// Also build the functions that the entry never reaches. Without a generic
    /// function in the program, they are always built.
    pub const fn with_every_function(mut self) -> Self {
        self.every_function = true;
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ElaborationError {
    InvalidInput,
    Unsupported(&'static str),
    MissingFact(&'static str),
    LimitExceeded(&'static str),
    InvalidGraph(GraphError),
    /// The program cannot be built, for a reason that no earlier check reports.
    /// `expression` is a module path with the start and end of the source text.
    Rejected {
        expression: Box<str>,
        code: &'static str,
        message: Box<str>,
    },
    GenericLimit {
        definition: Box<str>,
        expression: Box<str>,
        count: usize,
        total: usize,
    },
}

impl From<GraphError> for ElaborationError {
    fn from(value: GraphError) -> Self {
        Self::InvalidGraph(value)
    }
}

pub fn elaborate_checked_module(
    input: ModuleInput<'_>,
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    semantic: &(impl AsRef<BuildMetadata> + ?Sized),
    entry_symbol: &str,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
) -> Result<ExecutableGraph, ElaborationError> {
    let semantic = semantic.as_ref();
    elaborate_checked_module_with_workers(
        input,
        resolved,
        checked,
        semantic,
        entry_symbol,
        target,
        limits,
        std::num::NonZeroUsize::MIN,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn elaborate_checked_module_with_workers(
    input: ModuleInput<'_>,
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    semantic: &(impl AsRef<BuildMetadata> + ?Sized),
    entry_symbol: &str,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
    workers: std::num::NonZeroUsize,
) -> Result<ExecutableGraph, ElaborationError> {
    elaborate_checked_module_with_source_locations(
        input,
        resolved,
        checked,
        semantic,
        entry_symbol,
        target,
        limits,
        workers,
        None,
    )
}

/// Reporting offsets indexed by definition and executable structural ordinal.
pub type SourceLocations = Vec<(DigestDescriptor, Vec<Option<usize>>)>;

#[allow(clippy::too_many_arguments)]
pub fn elaborate_checked_module_with_source_locations(
    input: ModuleInput<'_>,
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    semantic: &(impl AsRef<BuildMetadata> + ?Sized),
    entry_symbol: &str,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
    workers: std::num::NonZeroUsize,
    reports: Option<&mut SourceLocations>,
) -> Result<ExecutableGraph, ElaborationError> {
    let semantic = semantic.as_ref();
    if resolved.modules().len() != 1 || checked.trusted_log_stream().is_some() {
        return Err(ElaborationError::InvalidInput);
    }
    elaborate_modules(
        &[input],
        resolved,
        checked,
        semantic,
        entry_symbol,
        target,
        limits,
        workers,
        reports,
    )
}

/// Elaborate an ordinary same-package module graph. The single-source and
/// authenticated log-stream entry points remain separate.
pub fn elaborate_checked_modules(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    semantic: &(impl AsRef<BuildMetadata> + ?Sized),
    entry_symbol: &str,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
) -> Result<ExecutableGraph, ElaborationError> {
    elaborate_checked_modules_with_workers(
        inputs,
        resolved,
        checked,
        semantic.as_ref(),
        entry_symbol,
        target,
        limits,
        std::num::NonZeroUsize::MIN,
    )
}

#[allow(clippy::too_many_arguments)]
fn elaborate_checked_modules_with_workers(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    semantic: &BuildMetadata,
    entry_symbol: &str,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
    workers: std::num::NonZeroUsize,
) -> Result<ExecutableGraph, ElaborationError> {
    if inputs.len() < 2
        || inputs.len() != resolved.modules().len()
        || inputs.len() != checked.source_count()
        || checked.trusted_log_stream().is_some()
        || resolved.trusted_log_stream().is_some()
    {
        return Err(ElaborationError::InvalidInput);
    }
    // Canonical module order, then source order within each module. Together
    // with the snapshot checks below this requires each source exactly once.
    let mut ordered = inputs.to_vec();
    ordered.sort_unstable_by_key(|input| input.module_path);
    if ordered.windows(2).any(|pair| {
        pair[0].package_id != pair[1].package_id || pair[0].module_path == pair[1].module_path
    }) {
        return Err(ElaborationError::InvalidInput);
    }
    elaborate_modules(
        &ordered,
        resolved,
        checked,
        semantic,
        entry_symbol,
        target,
        limits,
        workers,
        None,
    )
}

/// Narrow two-module executable bridge. Bodyless trusted declarations never
/// become executable definitions; the application must be exactly pkg:cli/main.
pub fn elaborate_log_stream_module(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    semantic: &(impl AsRef<BuildMetadata> + ?Sized),
    entry_symbol: &str,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
) -> Result<ExecutableGraph, ElaborationError> {
    let semantic = semantic.as_ref();
    if inputs.len() != 2
        || resolved.modules().len() != 2
        || checked.source_count() != 2
        || checked.trusted_log_stream().is_none()
        || resolved.trusted_log_stream() != checked.trusted_log_stream()
        || !inputs
            .iter()
            .all(|input| resolved.matches_source(*input) && checked.matches_source(*input))
    {
        return Err(ElaborationError::InvalidInput);
    }
    let app = inputs
        .iter()
        .find(|input| input.package_id == "pkg:cli" && input.module_path == "main")
        .ok_or(ElaborationError::InvalidInput)?;
    if !inputs.iter().any(|input| {
        input.package_id == "pkg:anvl-log-stream-0.1" && input.module_path == "log_stream"
    }) {
        return Err(ElaborationError::InvalidInput);
    }
    elaborate_modules(
        std::slice::from_ref(app),
        resolved,
        checked,
        semantic,
        entry_symbol,
        target,
        limits,
        std::num::NonZeroUsize::MIN,
        None,
    )
}

// Only the private pipeline can construct these inputs. The authenticated
// catalog supplies types and operations, never executable function bodies.
fn elaborate_log_stream_with_shared(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    semantic: &BuildMetadata,
    entry: &str,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
) -> Result<ExecutableGraph, ElaborationError> {
    let [app, shared, stream] = inputs else {
        return Err(ElaborationError::InvalidInput);
    };
    if (app.package_id, app.module_path) != ("pkg:cli", "main")
        || (shared.package_id, shared.module_path) != ("pkg:cli", "shared")
        || (stream.package_id, stream.module_path) != ("pkg:anvl-log-stream-0.1", "log_stream")
        || resolved.modules().len() != 3
        || checked.source_count() != 3
        || checked.trusted_log_stream().is_none()
        || resolved.trusted_log_stream() != checked.trusted_log_stream()
        || !inputs.iter().all(|&input| {
            resolved.matches_source(input)
                && checked.matches_source(input)
                && semantic.matches_checked_source(input, u16::from(target.bits()))
        })
        || shared.parsed.root().view().text().as_bytes() != pipeline::SHARED
        || resolved
            .module("pkg:cli", "shared")
            .is_none_or(|m| !m.bindings().is_empty())
        || resolved
            .module("pkg:cli", "main")
            .and_then(|m| m.symbol("main"))
            .is_none_or(|s| s.kind() != DeclarationKind::Fn || s.id() != entry)
    {
        return Err(ElaborationError::InvalidInput);
    }
    elaborate_modules(
        &[*app, *shared],
        resolved,
        checked,
        semantic,
        entry,
        target,
        limits,
        std::num::NonZeroUsize::MIN,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn elaborate_modules(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    semantic: &BuildMetadata,
    entry_symbol: &str,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
    workers: std::num::NonZeroUsize,
    mut reports: Option<&mut SourceLocations>,
) -> Result<ExecutableGraph, ElaborationError> {
    if limits.max_definitions == 0
        || limits.max_nodes == 0
        || limits.max_depth == 0
        || limits.max_instantiations == 0
    {
        return Err(ElaborationError::InvalidInput);
    }
    if !resolved.is_build_accepted()
        || !checked.is_build_accepted()
        || u16::from(target.bits()) != checked.target_pointer_width()
        || !semantic.is_elaborated()
        || !semantic.matches_checker(checked)
        || resolved.trusted_log_stream() != checked.trusted_log_stream()
    {
        return Err(ElaborationError::InvalidInput);
    }
    let mut functions = Vec::new();
    let mut owners = BTreeMap::new();
    let mut single_module = None;
    for &input in inputs {
        if !input.parsed.is_build_accepted()
            || !resolved.matches_source(input)
            || !checked.matches_source(input)
            || !semantic.matches_checked_source(input, u16::from(target.bits()))
        {
            return Err(ElaborationError::InvalidInput);
        }
        let module = resolved
            .module(input.package_id, input.module_path)
            .ok_or(ElaborationError::InvalidInput)?;
        if inputs.len() == 1 {
            if !module.bindings().is_empty() && checked.trusted_log_stream().is_none() {
                return Err(ElaborationError::Unsupported("module_shape"));
            }
            single_module = Some(module);
        }
        if module.package_id() != input.package_id
            || module.module_path() != input.module_path
            || module.symbols().iter().any(|symbol| {
                !matches!(
                    symbol.kind(),
                    DeclarationKind::Fn
                        | DeclarationKind::Struct
                        | DeclarationKind::Enum
                        | DeclarationKind::Const
                        | DeclarationKind::Type
                )
            })
        {
            return Err(ElaborationError::Unsupported("module_shape"));
        }
        let mut declarations = module
            .symbols()
            .iter()
            .filter(|symbol| symbol.kind() == DeclarationKind::Fn)
            .collect::<Vec<_>>();
        if declarations.len() > limits.max_definitions - functions.len() {
            return Err(ElaborationError::LimitExceeded("definitions"));
        }
        declarations.sort_by_key(|symbol| symbol.span().start);
        let nodes = function_nodes(&input.parsed.root().view());
        for symbol in declarations {
            let node = function_node(&nodes, symbol.span().start)
                .cloned()
                .ok_or(ElaborationError::InvalidInput)?;
            if inputs.len() > 1 && owners.insert(symbol.id(), module).is_some() {
                return Err(ElaborationError::InvalidInput);
            }
            functions.push((symbol, node));
        }
    }
    if functions.is_empty() {
        return Err(ElaborationError::LimitExceeded("definitions"));
    }
    // Every module of an ordinary graph is an input here, and resolution has
    // already rejected missing and private targets. Only the authenticated
    // three-source route needs this narrower list of importable declarations.
    if inputs.len() > 1 && resolved.trusted_log_stream().is_some() {
        // It may also refer to bodyless stream declarations. Its shared
        // module has no imports.
        let stream = resolved.module("pkg:anvl-log-stream-0.1", "log_stream");
        let public_records = resolved
            .modules()
            .iter()
            .flat_map(ResolvedModule::symbols)
            .filter(|symbol| {
                symbol.kind() == DeclarationKind::Struct
                    && symbol.is_public()
                    && symbol.generic_arity() == 0
            })
            .map(Symbol::id)
            .collect::<HashSet<_>>();
        if resolved
            .modules()
            .iter()
            .flat_map(ResolvedModule::bindings)
            .any(|binding| {
                let id = binding.target_id();
                !owners.contains_key(id)
                    && !public_records.contains(id)
                    && !stream.is_some_and(|m| m.symbols().iter().any(|s| s.id() == id))
            })
        {
            return Err(ElaborationError::Unsupported("module_shape"));
        }
    }
    // Instantiation can reorder bodies. Expression and binder IDs use the
    // declaring module's ordinal even when the caller imported an alias.
    let module_for = |id: &str| {
        single_module
            .or_else(|| owners.get(id).copied())
            .ok_or(ElaborationError::InvalidInput)
    };
    let module = module_for(entry_symbol)?;
    let plan = instantiation::plan(&functions, checked, semantic, entry_symbol, limits)?;
    let instantiation::InstancePlan {
        functions,
        indexes,
        subjects,
        context,
    } = plan;
    let builtin_functions = checked
        .lowering_facts()
        .builtin_function_values()
        .collect::<Vec<_>>();
    let entry = indexes
        .get(&(entry_symbol.into(), Box::new([])))
        .copied()
        .ok_or(ElaborationError::InvalidInput)?;
    let operators = checked
        .operators()
        .iter()
        .filter_map(|operator| operator.source_id().map(|id| (id, operator.symbol())))
        .collect::<HashSet<_>>();
    #[cfg(test)]
    body_parallel_bench::measure(
        module, checked, semantic, &functions, &subjects, &indexes, &context, &operators, target,
        limits,
    );
    let preflight = |index: usize, max_nodes: usize| {
        let (symbol, node, arguments) = &functions[index];
        let subject = &subjects[index];
        preflight_function(
            Lowerer {
                module: module_for(symbol.id())?,
                checked,
                operators: &operators,
                semantic,
                indexes: &indexes,
                subjects: &subjects,
                source_symbol: symbol.id(),
                type_arguments: arguments,
                context: &context,
                builder: None,
                owner: subject.clone(),
                ordinal: 0,
                temp_binder: 0,
                source_offset: None,
                source_offsets: None,
                max_nodes,
                max_depth: limits.max_depth,
                constants: BTreeMap::new(),
                cache_constants: false,
                loops: 0,
                has_fallible_allocation: false,
            },
            node,
        )
    };
    let mut preflight_nodes = 0;
    let mut has_fallible_allocation = false;
    let mut counts = Vec::with_capacity(functions.len());
    let mut offsets = Vec::with_capacity(functions.len());
    anvl_type::parallel::for_each_ordered(
        &functions,
        workers,
        |index, _| preflight(index, limits.max_nodes),
        |index, result| {
            let remaining = limits.max_nodes - preflight_nodes;
            let (count, fallible) = match result {
                Ok((count, fallible)) if count <= remaining => (count, fallible),
                _ => preflight(index, remaining)?,
            };
            has_fallible_allocation |= fallible;
            offsets.push(u32::try_from(preflight_nodes).map_err(|_| GraphError::TooManyNodes)?);
            preflight_nodes += count;
            counts.push(count);
            Ok::<_, ElaborationError>(())
        },
    )?;
    let prelude_subject = |name: &str| {
        let symbol = anvl_spec::PRELUDE_NOMINAL_TYPES
            .iter()
            .find(|nominal| nominal.name == name)?
            .symbol;
        Some(context.declaration(symbol)?.subject().clone())
    };
    let runtime_nominals = if has_fallible_allocation {
        match (prelude_subject("Result"), prelude_subject("AllocError")) {
            (Some(result), Some(alloc_error)) => Some(anvl_runtime::RuntimeNominalSubjects::new(
                result,
                alloc_error,
            )),
            _ => return Err(ElaborationError::MissingFact("runtime_nominals")),
        }
    } else {
        None
    };
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
        .target_pointer_width(target)
        .nominal_context(context.clone());
    if let Some(nominals) = &runtime_nominals {
        builder = builder.runtime_nominals(nominals.clone());
    }
    builder.reserve_nodes(preflight_nodes);
    let mut definitions = Vec::with_capacity(functions.len());
    let mut total_nodes = preflight_nodes;
    let capture_sources = reports.is_some();
    anvl_type::parallel::for_each_ordered(
        &functions,
        workers,
        |index, (symbol, node, type_arguments)| {
            let module = module_for(symbol.id())?;
            let owner = subjects[index].clone();
            let mut fragment = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
                .target_pointer_width(target)
                .nominal_context(context.clone())
                .node_offset(offsets[index]);
            if let Some(nominals) = &runtime_nominals {
                fragment = fragment.runtime_nominals(nominals.clone());
            }
            fragment.reserve_nodes(counts[index]);
            let mut lowerer = Lowerer {
                module,
                checked,
                operators: &operators,
                semantic,
                indexes: &indexes,
                subjects: &subjects,
                builder: Some(&mut fragment),
                owner: owner.clone(),
                source_symbol: symbol.id(),
                type_arguments,
                context: &context,
                ordinal: 0,
                temp_binder: 0,
                source_offset: None,
                source_offsets: capture_sources.then(|| Vec::with_capacity(counts[index])),
                max_nodes: limits.max_nodes,
                max_depth: limits.max_depth,
                constants: BTreeMap::new(),
                cache_constants: false,
                loops: 0,
                has_fallible_allocation: false,
            };
            let requires = lowerer.lower_contracts(node, CheckedContractPhase::Requires, 1)?;
            let body = lowerer.lower_body(
                &child(node, SyntaxKind::Block).ok_or(ElaborationError::InvalidInput)?,
                1,
            )?;
            let ensures = lowerer.lower_contracts(node, CheckedContractPhase::Ensures, 1)?;
            let result_binder = checked
                .lowering_facts()
                .contract_result(symbol.id())
                .map(|descriptor| lowerer.binder(descriptor))
                .transpose()?;
            let emitted = lowerer.ordinal as usize;
            let CanonicalType::Function {
                parameters: typed_parameters,
                ..
            } = context
                .function_type(&owner)
                .ok_or(ElaborationError::MissingFact("function_type"))?
            else {
                return Err(ElaborationError::Unsupported("function_type"));
            };
            let parameters = parameters(node)
                .into_iter()
                .enumerate()
                .map(|(ordinal, parameter)| {
                    let descriptor = checked
                        .lowering_facts()
                        .binder(&source_expression_id(module, &parameter))
                        .ok_or(ElaborationError::MissingFact("parameter_binder"))?;
                    Ok(Parameter::new(
                        lowerer.binder(descriptor)?,
                        runtime_parameter_mode(typed_parameters[ordinal].mode)?,
                    ))
                })
                .collect::<Result<Vec<_>, ElaborationError>>()?;
            let definition = ExecutableDefinition::new(owner, parameters, body.index).contracts(
                requires,
                ensures,
                result_binder,
            );
            if emitted != counts[index] {
                return Err(ElaborationError::InvalidInput);
            }
            let source_offsets = lowerer.source_offsets.take();
            Ok::<_, ElaborationError>((fragment, definition, source_offsets))
        },
        |_, result| {
            let (fragment, definition, source_offsets) = result?;
            if let (Some(reports), Some(offsets)) = (reports.as_deref_mut(), source_offsets) {
                reports.push((definition.subject().clone(), offsets));
            }
            builder.append_fragment(fragment)?;
            definitions.push(definition);
            Ok::<_, ElaborationError>(())
        },
    )?;
    for (symbol, signature, query) in builtin_functions {
        let CanonicalType::Function {
            parameters,
            result,
            effects,
        } = signature
        else {
            return Err(ElaborationError::InvalidInput);
        };
        let owner = semantic
            .subject(symbol)
            .ok_or(ElaborationError::MissingFact("function_value_target"))?
            .clone();
        let mut lowerer = Lowerer {
            module,
            checked,
            operators: &operators,
            semantic,
            indexes: &indexes,
            subjects: &subjects,
            builder: Some(&mut builder),
            owner: owner.clone(),
            source_symbol: symbol,
            type_arguments: &[],
            context: &context,
            ordinal: 0,
            temp_binder: 0,
            source_offset: None,
            source_offsets: None,
            max_nodes: limits.max_nodes - total_nodes,
            max_depth: limits.max_depth,
            constants: BTreeMap::new(),
            cache_constants: false,
            loops: 0,
            has_fallible_allocation: false,
        };
        let mut runtime_parameters = Vec::new();
        let mut reads = Vec::new();
        for (ordinal, parameter) in parameters.iter().enumerate() {
            let binder = BinderId::new(owner.clone(), 0, ordinal as u32);
            runtime_parameters.push(Parameter::new(
                binder.clone(),
                runtime_parameter_mode(parameter.mode)?,
            ));
            reads.push(
                lowerer
                    .emit(
                        parameter.ty.clone(),
                        Box::new([]),
                        AccessTransition::Read,
                        SemanticOp::LocalRead { binder },
                    )?
                    .index,
            );
        }
        let operation = match query {
            anvl_type::CheckedTextQuery::ByteLen => anvl_runtime::TextQuery::ByteLen,
            anvl_type::CheckedTextQuery::ScalarCount => anvl_runtime::TextQuery::ScalarCount,
            anvl_type::CheckedTextQuery::ScalarAt => {
                let nominal = anvl_spec::PRELUDE_NOMINAL_TYPES
                    .iter()
                    .find(|nominal| nominal.name == "Option")
                    .ok_or(ElaborationError::InvalidInput)?;
                anvl_runtime::TextQuery::ScalarAt {
                    definition: semantic
                        .subject(nominal.symbol)
                        .ok_or(ElaborationError::MissingFact("option_definition"))?
                        .clone(),
                }
            }
        };
        let body = lowerer.emit(
            (**result).clone(),
            effects.clone(),
            AccessTransition::None,
            SemanticOp::TextQuery {
                operation,
                text: reads[0],
                index: reads.get(1).copied(),
            },
        )?;
        total_nodes += lowerer.ordinal as usize;
        definitions.push(ExecutableDefinition::new(
            owner,
            runtime_parameters,
            body.index,
        ));
    }
    for (expected, definition) in definitions.into_iter().enumerate() {
        let actual = builder.add_definition(definition)?;
        if actual != DefinitionIndex::new(expected as u32) {
            return Err(ElaborationError::InvalidInput);
        }
    }
    let mut admission = anvl_semantic::AdmissionBudget::new(
        anvl_semantic::AdmissionLimits::new(limits.max_nodes, limits.max_nodes, limits.max_depth)
            .ok_or(ElaborationError::InvalidInput)?,
    );
    Ok(builder.finish_with_admission_budget(entry, &mut admission)?)
}

fn preflight_function(
    mut lowerer: Lowerer<'_>,
    node: &SyntaxNode,
) -> Result<(usize, bool), ElaborationError> {
    let name = child(node, SyntaxKind::Identifier).unwrap_or_else(|| node.clone());
    count_nodes(&mut lowerer, node)
        .map(|count| (count, lowerer.has_fallible_allocation))
        .map_err(|error| lowerer.placed(&name, error))
}

fn count_nodes(lowerer: &mut Lowerer<'_>, node: &SyntaxNode) -> Result<usize, ElaborationError> {
    let CanonicalType::Function {
        parameters: types,
        result,
        effects,
    } = lowerer
        .context
        .function_type(&lowerer.owner)
        .ok_or(ElaborationError::MissingFact("function_type"))?
    else {
        return Err(ElaborationError::Unsupported("function_type"));
    };
    if types.len() != parameters(node).len() {
        return Err(ElaborationError::Unsupported("signature"));
    }
    for parameter in types {
        if runtime_parameter_mode(parameter.mode).is_err()
            || !lowerer.supports_value(&parameter.ty)?
        {
            return Err(ElaborationError::Unsupported("signature"));
        }
    }
    if !(lowerer.supports_value(result)?
        || matches!(
            **result,
            CanonicalType::Primitive(PrimitiveType::Text | PrimitiveType::Unit)
        ))
        || effects.iter().any(|effect| {
            *effect != Effect::Panic
                && *effect != Effect::Alloc
                && !(*effect == Effect::Io && lowerer.checked.trusted_log_stream().is_some())
        })
    {
        return Err(ElaborationError::Unsupported("signature"));
    }
    for (ordinal, parameter) in parameters(node).into_iter().enumerate() {
        let descriptor = lowerer
            .checked
            .lowering_facts()
            .binder(&source_expression_id(lowerer.module, &parameter))
            .ok_or(ElaborationError::MissingFact("parameter_binder"))?;
        if descriptor.owner_symbol() != lowerer.source_symbol
            || descriptor.scope_ordinal() != 0
            || descriptor.binder_ordinal() != ordinal as u32
        {
            return Err(ElaborationError::InvalidInput);
        }
    }
    lowerer.lower_contracts(node, CheckedContractPhase::Requires, 1)?;
    lowerer.lower_body(
        &child(node, SyntaxKind::Block).ok_or(ElaborationError::InvalidInput)?,
        1,
    )?;
    lowerer.lower_contracts(node, CheckedContractPhase::Ensures, 1)?;
    Ok(lowerer.ordinal as usize)
}

struct Lowered {
    index: NodeIndex,
    ty: CanonicalType,
    effects: Box<[Effect]>,
}

struct Lowerer<'a> {
    module: &'a ResolvedModule,
    checked: &'a CheckedGraph,
    operators: &'a HashSet<(SourceExpressionId, &'a str)>,
    semantic: &'a BuildMetadata,
    indexes: &'a std::collections::HashMap<instantiation::InstanceKey, DefinitionIndex>,
    subjects: &'a [DigestDescriptor],
    source_symbol: &'a str,
    type_arguments: &'a [CanonicalType],
    context: &'a anvl_semantic::CheckedNominalContext,
    builder: Option<&'a mut ExecutableGraphBuilder>,
    owner: DigestDescriptor,
    ordinal: u32,
    temp_binder: u32,
    source_offset: Option<usize>,
    source_offsets: Option<Vec<Option<usize>>>,
    max_nodes: usize,
    max_depth: usize,
    constants: BTreeMap<Box<str>, (BinderId, Lowered)>,
    cache_constants: bool,
    // How many loop bodies surround the current statement.
    loops: usize,
    has_fallible_allocation: bool,
}

const PART_LENT: &str =
    "Only a whole variable can be passed as `inout` for now, not a field or an element.";
const PART_OF_OWNED: &str = "A field or an element cannot be changed yet if the whole also holds a text, a box or another owned value. Build a new one instead.";

fn unsupported(feature: &str) -> String {
    let feature = feature.replace('_', " ");
    format!("{feature} is not yet supported by source execution.")
}

impl Lowerer<'_> {
    /// Say where the source has what cannot be built yet, unless the error does.
    fn placed(&self, node: &SyntaxNode, error: ElaborationError) -> ElaborationError {
        let ElaborationError::Unsupported(feature) = error else {
            return error;
        };
        self.rejected(node, unsupported(feature))
    }

    fn rejected(&self, node: &SyntaxNode, message: impl Into<Box<str>>) -> ElaborationError {
        let (path, range) = (self.module.module_path(), node.text_range());
        ElaborationError::Rejected {
            expression: format!("{path}:{}:{}", range.start, range.end).into(),
            code: "CLI0001",
            message: message.into(),
        }
    }

    fn lower_loop_body(
        &mut self,
        node: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        let body = child(node, SyntaxKind::Block).ok_or(ElaborationError::InvalidInput)?;
        self.loops += 1;
        let body = self.lower_block(&body, depth + 1);
        self.loops -= 1;
        body
    }

    fn lower_body(
        &mut self,
        block: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        self.cache_constants = true;
        let mut body = self.lower_block(block, depth)?;
        for (_, (binder, initializer)) in std::mem::take(&mut self.constants).into_iter().rev() {
            body = self.emit(
                body.ty,
                body.effects,
                AccessTransition::Initialize,
                SemanticOp::Let {
                    binder,
                    initializer: initializer.index,
                    body: body.index,
                    affine: false,
                },
            )?;
        }
        Ok(body)
    }
    fn lower_contracts(
        &mut self,
        function: &SyntaxNode,
        phase: CheckedContractPhase,
        depth: usize,
    ) -> Result<Vec<NodeIndex>, ElaborationError> {
        self.cache_constants = false;
        let mut contracts = Vec::new();
        for clause in children(function, SyntaxKind::ContractClause) {
            if self.source_offsets.is_some() {
                self.source_offset = Some(clause.text_range().start);
            }
            let fact = self
                .checked
                .lowering_facts()
                .contract(&source_expression_id(self.module, &clause))
                .ok_or(ElaborationError::MissingFact("contract"))?;
            if fact.phase() != phase {
                continue;
            }
            let condition = self.lower_expression(
                &child(&clause, SyntaxKind::ContractExpression)
                    .ok_or(ElaborationError::InvalidInput)?,
                depth + 1,
            )?;
            if condition.ty != CanonicalType::Primitive(PrimitiveType::Bool) {
                return Err(ElaborationError::InvalidInput);
            }
            let ordinal = u32::try_from(contracts.len())
                .map_err(|_| ElaborationError::LimitExceeded("nodes"))?;
            contracts.push(
                self.emit(
                    CanonicalType::Primitive(PrimitiveType::Unit),
                    vec![Effect::Panic].into(),
                    AccessTransition::None,
                    SemanticOp::ContractCheck {
                        phase: match phase {
                            CheckedContractPhase::Requires => ContractPhase::Requires,
                            CheckedContractPhase::Ensures => ContractPhase::Ensures,
                        },
                        ordinal,
                        proof_status: if fact.proved() {
                            ContractProofStatus::Discharged
                        } else {
                            ContractProofStatus::Unknown
                        },
                        condition: condition.index,
                    },
                )?
                .index,
            );
        }
        Ok(contracts)
    }

    fn lower_block(
        &mut self,
        block: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        enum BlockStep {
            Statement,
            Bind(BinderId),
            Pattern(CheckedPattern),
        }
        let mut bindings = Vec::<(BlockStep, Lowered)>::new();
        let mut tail = None;
        let mut terminal = None;
        for node in block.children() {
            if syntax_kind(&node) == Some(SyntaxKind::Statement) {
                let binding_node = node
                    .children()
                    .next()
                    .ok_or(ElaborationError::InvalidInput)?;
                if self.source_offsets.is_some() {
                    self.source_offset = Some(binding_node.text_range().start);
                }
                if matches!(
                    syntax_kind(&binding_node),
                    Some(
                        SyntaxKind::ReturnStatement
                            | SyntaxKind::BreakStatement
                            | SyntaxKind::ContinueStatement
                    )
                ) {
                    terminal = Some(self.lower_control_statement(&binding_node, depth + 1)?);
                    break;
                }
                let unnamed = child(&binding_node, SyntaxKind::Pattern)
                    .is_some_and(|pattern| anvl_type::is_wildcard_pattern(&pattern));
                // `let _ = value;` drops its value at once, like a statement.
                if unnamed || syntax_kind(&binding_node) == Some(SyntaxKind::ExpressionStatement) {
                    let value = self.lower_expression(
                        &child(&binding_node, SyntaxKind::Expression)
                            .ok_or(ElaborationError::InvalidInput)?,
                        depth + 1,
                    )?;
                    if value.ty == CanonicalType::Primitive(PrimitiveType::Never) {
                        terminal = Some(value);
                        break;
                    }
                    bindings.push((BlockStep::Statement, value));
                    continue;
                }
                if syntax_kind(&binding_node) == Some(SyntaxKind::AssignmentStatement) {
                    if let Some(place) = self
                        .checked
                        .lowering_facts()
                        .indexed_place(&source_expression_id(self.module, &binding_node))
                        .cloned()
                    {
                        let assignment =
                            self.lower_indexed_place_assignment(&binding_node, &place, depth + 1)?;
                        bindings.push((BlockStep::Statement, assignment));
                        continue;
                    }
                    if let Some(place) = self
                        .checked
                        .lowering_facts()
                        .field_assignment_target(&source_expression_id(self.module, &binding_node))
                        .cloned()
                    {
                        let value =
                            self.lower_field_assignment(&binding_node, &place, depth + 1)?;
                        bindings.push((BlockStep::Statement, value));
                        continue;
                    }
                    if let Some((descriptor, bounds_panic)) = self
                        .checked
                        .lowering_facts()
                        .index_assignment_target(&source_expression_id(self.module, &binding_node))
                    {
                        let target = self.binder(descriptor)?;
                        if target.owner() != &self.owner {
                            return Err(ElaborationError::InvalidInput);
                        }
                        let value = child(&binding_node, SyntaxKind::Expression)
                            .ok_or(ElaborationError::InvalidInput)?;
                        let ty = self
                            .checked
                            .source_expression(&source_expression_id(self.module, &value))
                            .ok_or(ElaborationError::MissingFact("assigned_type"))?
                            .ty();
                        if !self.supports_copy(ty)? {
                            return Err(self.rejected(&binding_node, PART_OF_OWNED));
                        }
                        let value = self.lower_expression(&value, depth + 1)?;
                        let place = child(&binding_node, SyntaxKind::Place)
                            .ok_or(ElaborationError::InvalidInput)?;
                        let index = self.lower_expression(
                            &child(&place, SyntaxKind::Expression)
                                .ok_or(ElaborationError::InvalidInput)?,
                            depth + 1,
                        )?;
                        let mut effects = value
                            .effects
                            .iter()
                            .chain(index.effects.iter())
                            .copied()
                            .collect::<Vec<_>>();
                        if *bounds_panic {
                            effects.push(Effect::Panic);
                        }
                        effects.sort();
                        effects.dedup();
                        let assignment = self.emit(
                            CanonicalType::Primitive(PrimitiveType::Unit),
                            effects.into_boxed_slice(),
                            AccessTransition::Assign,
                            SemanticOp::IndexWrite {
                                binder: target,
                                value: value.index,
                                index: index.index,
                            },
                        )?;
                        bindings.push((BlockStep::Statement, assignment));
                        continue;
                    }
                    let descriptor = self
                        .checked
                        .lowering_facts()
                        .assignment_target(&source_expression_id(self.module, &binding_node))
                        .ok_or(ElaborationError::Unsupported("assignment_place"))?;
                    let target = self.binder(descriptor)?;
                    if target.owner() != &self.owner {
                        return Err(ElaborationError::InvalidInput);
                    }
                    let value = self.lower_expression(
                        &child(&binding_node, SyntaxKind::Expression)
                            .ok_or(ElaborationError::InvalidInput)?,
                        depth + 1,
                    )?;
                    if !self.supports_value(&value.ty)? {
                        return Err(ElaborationError::Unsupported("assignment_type"));
                    }
                    let operation = if self.supports_copy(&value.ty)? {
                        SemanticOp::LocalWrite {
                            binder: target,
                            value: value.index,
                        }
                    } else {
                        SemanticOp::ReplaceDrop {
                            binder: target,
                            value: value.index,
                        }
                    };
                    let assignment = self.emit(
                        CanonicalType::Primitive(PrimitiveType::Unit),
                        value.effects,
                        AccessTransition::Assign,
                        operation,
                    )?;
                    bindings.push((BlockStep::Statement, assignment));
                    continue;
                }
                if !matches!(
                    syntax_kind(&binding_node),
                    Some(SyntaxKind::LetStatement | SyntaxKind::VarStatement)
                ) {
                    return Err(ElaborationError::Unsupported("statement"));
                }
                let pattern = child(&binding_node, SyntaxKind::Pattern)
                    .ok_or(ElaborationError::Unsupported("pattern"))?;
                let initializer = self.lower_expression(
                    &child(&binding_node, SyntaxKind::Expression)
                        .ok_or(ElaborationError::InvalidInput)?,
                    depth + 1,
                )?;
                if child(&pattern, SyntaxKind::Identifier).is_some() {
                    let descriptor = self
                        .checked
                        .lowering_facts()
                        .binder(&source_expression_id(self.module, &binding_node))
                        .ok_or(ElaborationError::MissingFact("local_binder"))?;
                    let binder = self.binder(descriptor)?;
                    if binder.owner() != &self.owner {
                        return Err(ElaborationError::InvalidInput);
                    }
                    bindings.push((BlockStep::Bind(binder), initializer));
                } else {
                    let checked = self.lower_pattern(&pattern, depth + 1)?;
                    bindings.push((BlockStep::Pattern(checked), initializer));
                }
            } else if syntax_kind(&node) == Some(SyntaxKind::Expression) {
                if tail.is_some() {
                    return Err(ElaborationError::Unsupported("block_item"));
                }
                tail = Some(node);
            } else {
                return Err(ElaborationError::Unsupported("block_item"));
            }
        }
        let mut body = match (terminal, tail) {
            (Some(terminal), _) => terminal,
            (None, Some(tail)) => self.lower_expression(&tail, depth + 1)?,
            (None, None) => self.emit(
                CanonicalType::Primitive(PrimitiveType::Unit),
                Box::new([]),
                AccessTransition::None,
                SemanticOp::Literal(RuntimeValue::Unit),
            )?,
        };
        for (step, initializer) in bindings.into_iter().rev() {
            let effects = merge_effects(&initializer.effects, &body.effects);
            let ty = body.ty.clone();
            let (access, operation) = match step {
                BlockStep::Bind(binder) => (
                    AccessTransition::Initialize,
                    SemanticOp::Let {
                        binder,
                        initializer: initializer.index,
                        body: body.index,
                        affine: !self.supports_copy(&initializer.ty)?,
                    },
                ),
                BlockStep::Pattern(pattern) => (
                    AccessTransition::None,
                    SemanticOp::Match {
                        scrutinee: initializer.index,
                        arms: Box::new([MatchArm::new(pattern, None, body.index)]),
                    },
                ),
                BlockStep::Statement => (
                    AccessTransition::None,
                    SemanticOp::Block {
                        statements: Box::new([initializer.index]),
                        tail: Some(body.index),
                    },
                ),
            };
            body = self.emit(ty, effects, access, operation)?;
        }
        Ok(body)
    }

    fn fresh_temp_binder(&mut self) -> Result<BinderId, ElaborationError> {
        let ordinal = self.temp_binder;
        self.temp_binder = self
            .temp_binder
            .checked_add(1)
            .ok_or(ElaborationError::LimitExceeded("nodes"))?;
        Ok(BinderId::new(self.owner.clone(), u32::MAX - 2, ordinal))
    }

    fn lower_indexed_place_assignment(
        &mut self,
        binding_node: &SyntaxNode,
        place: &anvl_type::CheckedIndexedPlace,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let target = self.binder(&place.root)?;
        if target.owner() != &self.owner {
            return Err(ElaborationError::InvalidInput);
        }
        if self.supports_copy(&place.root_type)? {
            let value = self.lower_expression(
                &child(binding_node, SyntaxKind::Expression)
                    .ok_or(ElaborationError::InvalidInput)?,
                depth + 1,
            )?;
            if !self.supports_copy(&value.ty)? {
                return Err(ElaborationError::Unsupported("assignment_type"));
            }
            let syntax_place =
                child(binding_node, SyntaxKind::Place).ok_or(ElaborationError::InvalidInput)?;
            let expressions = children_vec(&syntax_place, SyntaxKind::Expression);
            let mut effects = value.effects.to_vec();
            let mut projections = Vec::new();
            for step in &place.projections {
                match step {
                    anvl_type::CheckedPlaceProjection::Field(ordinal) => {
                        projections.push(PlaceProjection::Field(*ordinal))
                    }
                    anvl_type::CheckedPlaceProjection::Index(id) => {
                        let source = expressions
                            .iter()
                            .find(|source| source_expression_id(self.module, source) == *id)
                            .ok_or(ElaborationError::MissingFact("place_index"))?;
                        let index = self.lower_expression(source, depth + 1)?;
                        effects.extend(index.effects.iter().copied());
                        projections.push(PlaceProjection::Index(index.index));
                    }
                }
            }
            if place.bounds_panic {
                effects.push(Effect::Panic);
            }
            effects.sort();
            effects.dedup();
            return self.emit(
                CanonicalType::Primitive(PrimitiveType::Unit),
                effects.into(),
                AccessTransition::Assign,
                SemanticOp::ProjectedWrite {
                    binder: target,
                    value: value.index,
                    projections: projections.into(),
                },
            );
        }
        // Owned record containing a Copy indexed field (e.g. `holder.counts[i] = v`).
        let Some(first_index) = place
            .projections
            .iter()
            .position(|step| matches!(step, anvl_type::CheckedPlaceProjection::Index(_)))
        else {
            return Err(self.rejected(binding_node, PART_OF_OWNED));
        };
        if first_index == 0 {
            return Err(self.rejected(binding_node, PART_OF_OWNED));
        }
        let field_prefix = place.projections[..first_index]
            .iter()
            .map(|step| match step {
                anvl_type::CheckedPlaceProjection::Field(ordinal) => Ok(*ordinal),
                anvl_type::CheckedPlaceProjection::Index(_) => Err(ElaborationError::InvalidInput),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut prefix_ty = self.close_type(&place.root_type)?;
        for ordinal in &field_prefix {
            let fields = self.record_fields(&prefix_ty)?;
            prefix_ty = fields
                .get(*ordinal as usize)
                .ok_or(ElaborationError::InvalidInput)?
                .1
                .clone();
        }
        if !self.supports_value(&place.root_type)? || !self.supports_copy(&prefix_ty)? {
            return Err(self.rejected(binding_node, PART_OF_OWNED));
        }
        let value = self.lower_expression(
            &child(binding_node, SyntaxKind::Expression).ok_or(ElaborationError::InvalidInput)?,
            depth + 1,
        )?;
        if value.ty == CanonicalType::Primitive(PrimitiveType::Never) {
            return Ok(value);
        }
        if !self.supports_copy(&value.ty)? {
            return Err(ElaborationError::Unsupported("assignment_type"));
        }
        let syntax_place =
            child(binding_node, SyntaxKind::Place).ok_or(ElaborationError::InvalidInput)?;
        let expressions = children_vec(&syntax_place, SyntaxKind::Expression);
        let value_binder = self.fresh_temp_binder()?;
        let mut index_bindings = Vec::new();
        let mut tail_steps = Vec::new();
        for step in &place.projections[first_index..] {
            match step {
                anvl_type::CheckedPlaceProjection::Field(ordinal) => {
                    tail_steps.push(PlaceProjection::Field(*ordinal));
                }
                anvl_type::CheckedPlaceProjection::Index(id) => {
                    let source = expressions
                        .iter()
                        .find(|source| source_expression_id(self.module, source) == *id)
                        .ok_or(ElaborationError::MissingFact("place_index"))?;
                    let index = self.lower_expression(source, depth + 1)?;
                    let index_binder = self.fresh_temp_binder()?;
                    let read = self.emit(
                        index.ty.clone(),
                        Box::new([]),
                        AccessTransition::Read,
                        SemanticOp::LocalRead {
                            binder: index_binder.clone(),
                        },
                    )?;
                    index_bindings.push((index_binder, index));
                    tail_steps.push(PlaceProjection::Index(read.index));
                }
            }
        }
        // Snapshot the Copy field, run the bounds-checked write before moving
        // the owned root (so any bounds panic leaves the root intact), then
        // rebuild and replace the owned root.
        let mut current_field = self.emit(
            place.root_type.clone(),
            Box::new([]),
            AccessTransition::Read,
            SemanticOp::LocalRead {
                binder: target.clone(),
            },
        )?;
        for ordinal in &field_prefix {
            let fields = self.record_fields(&current_field.ty)?;
            let next_ty = fields
                .get(*ordinal as usize)
                .ok_or(ElaborationError::InvalidInput)?
                .1
                .clone();
            current_field = self.emit(
                next_ty,
                Box::new([]),
                AccessTransition::None,
                SemanticOp::ProjectField {
                    base: current_field.index,
                    field_ordinal: *ordinal,
                },
            )?;
        }
        let field_binder = self.fresh_temp_binder()?;
        let value_read = self.emit(
            value.ty.clone(),
            Box::new([]),
            AccessTransition::Read,
            SemanticOp::LocalRead {
                binder: value_binder.clone(),
            },
        )?;
        let write_effects: Box<[Effect]> = if place.bounds_panic {
            Box::new([Effect::Panic])
        } else {
            Box::new([])
        };
        let field_write = match tail_steps.as_slice() {
            [PlaceProjection::Index(index)] => self.emit(
                CanonicalType::Primitive(PrimitiveType::Unit),
                write_effects,
                AccessTransition::Assign,
                SemanticOp::IndexWrite {
                    binder: field_binder.clone(),
                    value: value_read.index,
                    index: *index,
                },
            )?,
            _ => self.emit(
                CanonicalType::Primitive(PrimitiveType::Unit),
                write_effects,
                AccessTransition::Assign,
                SemanticOp::ProjectedWrite {
                    binder: field_binder.clone(),
                    value: value_read.index,
                    projections: tail_steps.into(),
                },
            )?,
        };
        let replace_root = self.emit_owned_record_field_update(
            &target,
            &place.root_type,
            &field_prefix,
            &field_binder,
            &prefix_ty,
            true,
            depth + 1,
        )?;
        let seq = self.emit(
            CanonicalType::Primitive(PrimitiveType::Unit),
            merge_effects(&field_write.effects, &replace_root.effects),
            AccessTransition::None,
            SemanticOp::Block {
                statements: Box::new([field_write.index]),
                tail: Some(replace_root.index),
            },
        )?;
        let mut body = self.emit(
            seq.ty.clone(),
            merge_effects(&current_field.effects, &seq.effects),
            AccessTransition::Initialize,
            SemanticOp::Let {
                binder: field_binder,
                initializer: current_field.index,
                body: seq.index,
                affine: false,
            },
        )?;
        for (binder, initializer) in index_bindings.into_iter().rev() {
            let effects = merge_effects(&initializer.effects, &body.effects);
            body = self.emit(
                body.ty.clone(),
                effects,
                AccessTransition::Initialize,
                SemanticOp::Let {
                    binder,
                    initializer: initializer.index,
                    body: body.index,
                    affine: false,
                },
            )?;
        }
        let effects = merge_effects(&value.effects, &body.effects);
        self.emit(
            body.ty.clone(),
            effects,
            AccessTransition::Initialize,
            SemanticOp::Let {
                binder: value_binder,
                initializer: value.index,
                body: body.index,
                affine: false,
            },
        )
    }

    fn lower_field_assignment(
        &mut self,
        node: &SyntaxNode,
        place: &anvl_type::CheckedFieldAssignment,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let root = self.binder(&place.root)?;
        if root.owner() != &self.owner {
            return Err(ElaborationError::InvalidInput);
        }
        if !self.supports_copy(&place.root_type)? {
            return self.lower_owned_field_assignment(node, root, place, depth + 1);
        }
        let value = self.lower_expression(
            &child(node, SyntaxKind::Expression).ok_or(ElaborationError::InvalidInput)?,
            depth + 1,
        )?;
        if !self.supports_copy(&value.ty)? {
            return Err(ElaborationError::Unsupported("assignment_type"));
        }
        // Reserve a disjoint compiler-only scope; evaluate the RHS exactly once first.
        let temporary = BinderId::new(self.owner.clone(), u32::MAX, self.ordinal);
        let replacement = self.emit(
            value.ty.clone(),
            Box::new([]),
            AccessTransition::Read,
            SemanticOp::LocalRead {
                binder: temporary.clone(),
            },
        )?;
        let base =
            if self.field_update_needs_base(&place.root_type, &place.field_ordinals, depth + 1)? {
                Some(self.emit(
                    place.root_type.clone(),
                    Box::new([]),
                    AccessTransition::Read,
                    SemanticOp::LocalRead {
                        binder: root.clone(),
                    },
                )?)
            } else {
                None
            };
        let updated = self.rebuild_record(
            &place.root_type,
            base.as_ref(),
            &place.field_ordinals,
            &replacement,
            depth + 1,
        )?;
        let assignment = self.emit(
            CanonicalType::Primitive(PrimitiveType::Unit),
            updated.effects.clone(),
            AccessTransition::Assign,
            SemanticOp::LocalWrite {
                binder: root,
                value: updated.index,
            },
        )?;
        self.emit(
            assignment.ty.clone(),
            merge_effects(&value.effects, &assignment.effects),
            AccessTransition::Initialize,
            SemanticOp::Let {
                binder: temporary,
                initializer: value.index,
                body: assignment.index,
                affine: false,
            },
        )
    }

    fn lower_owned_field_assignment(
        &mut self,
        node: &SyntaxNode,
        root: BinderId,
        place: &anvl_type::CheckedFieldAssignment,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        if !self.supports_value(&place.root_type)? {
            return Err(self.rejected(node, PART_OF_OWNED));
        }
        let value = self.lower_expression(
            &child(node, SyntaxKind::Expression).ok_or(ElaborationError::InvalidInput)?,
            depth + 1,
        )?;
        if value.ty == CanonicalType::Primitive(PrimitiveType::Never) {
            return Ok(value);
        }
        if !self.supports_value(&value.ty)? {
            return Err(ElaborationError::Unsupported("assignment_type"));
        }
        let value_copy = self.supports_copy(&value.ty)?;
        let temporary = self.fresh_temp_binder()?;
        let update = self.emit_owned_record_field_update(
            &root,
            &place.root_type,
            &place.field_ordinals,
            &temporary,
            &value.ty,
            value_copy,
            depth + 1,
        )?;
        self.emit(
            update.ty.clone(),
            merge_effects(&value.effects, &update.effects),
            AccessTransition::Initialize,
            SemanticOp::Let {
                binder: temporary,
                initializer: value.index,
                body: update.index,
                affine: !value_copy,
            },
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_owned_record_field_update(
        &mut self,
        root: &BinderId,
        root_type: &CanonicalType,
        path: &[u32],
        replacement: &BinderId,
        replacement_type: &CanonicalType,
        replacement_copy: bool,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        let moved = self.emit(
            root_type.clone(),
            Box::new([]),
            AccessTransition::Take,
            SemanticOp::Move {
                binder: root.clone(),
            },
        )?;
        let (pattern, rebuilt) = self.rebuild_owned_record(
            root_type,
            path,
            replacement,
            replacement_type,
            replacement_copy,
            depth + 1,
        )?;
        let write = self.emit(
            CanonicalType::Primitive(PrimitiveType::Unit),
            rebuilt.effects.clone(),
            AccessTransition::Assign,
            SemanticOp::ReplaceDrop {
                binder: root.clone(),
                value: rebuilt.index,
            },
        )?;
        self.emit(
            write.ty.clone(),
            write.effects.clone(),
            AccessTransition::None,
            SemanticOp::Match {
                scrutinee: moved.index,
                arms: Box::new([MatchArm::new(pattern, None, write.index)]),
            },
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn rebuild_owned_record(
        &mut self,
        root_type: &CanonicalType,
        path: &[u32],
        replacement: &BinderId,
        replacement_type: &CanonicalType,
        replacement_copy: bool,
        depth: usize,
    ) -> Result<(CheckedPattern, Lowered), ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let closed_root = self.close_type(root_type)?;
        let CanonicalType::Nominal { symbol, .. } = &closed_root else {
            return Err(ElaborationError::InvalidInput);
        };
        let context = self
            .semantic
            .nominal_context()
            .ok_or(ElaborationError::MissingFact("record_context"))?;
        let declaration = context
            .declaration(symbol)
            .ok_or(ElaborationError::MissingFact("record_type"))?;
        let anvl_type::CheckedDeclarationShape::Record(_) = declaration.shape() else {
            return Err(ElaborationError::InvalidInput);
        };
        let fields = self.record_fields(&closed_root)?;
        let selected = usize::try_from(*path.first().ok_or(ElaborationError::InvalidInput)?)
            .map_err(|_| ElaborationError::InvalidInput)?;
        if selected >= fields.len() {
            return Err(ElaborationError::InvalidInput);
        }
        let definition = self
            .semantic
            .subject(symbol)
            .ok_or(ElaborationError::MissingFact("record_definition"))?
            .clone();
        let mut pattern_fields = Vec::with_capacity(fields.len());
        let mut values = Vec::with_capacity(fields.len());
        for (ordinal, (_, ty)) in fields.iter().enumerate() {
            let field_ordinal = ordinal as u32;
            if ordinal == selected && path.len() == 1 {
                if *ty != *replacement_type {
                    return Err(ElaborationError::InvalidInput);
                }
                pattern_fields.push((field_ordinal, CheckedPattern::Wildcard));
                let node = if replacement_copy {
                    self.emit(
                        ty.clone(),
                        Box::new([]),
                        AccessTransition::Read,
                        SemanticOp::LocalRead {
                            binder: replacement.clone(),
                        },
                    )?
                } else {
                    self.emit(
                        ty.clone(),
                        Box::new([]),
                        AccessTransition::Take,
                        SemanticOp::Move {
                            binder: replacement.clone(),
                        },
                    )?
                };
                values.push((field_ordinal, node.index));
            } else if ordinal == selected {
                let (sub_pattern, sub_value) = self.rebuild_owned_record(
                    ty,
                    &path[1..],
                    replacement,
                    replacement_type,
                    replacement_copy,
                    depth + 1,
                )?;
                pattern_fields.push((field_ordinal, sub_pattern));
                values.push((field_ordinal, sub_value.index));
            } else {
                let sibling = self.fresh_temp_binder()?;
                pattern_fields.push((field_ordinal, CheckedPattern::Bind(sibling.clone())));
                let node = if self.supports_copy(ty)? {
                    self.emit(
                        ty.clone(),
                        Box::new([]),
                        AccessTransition::Read,
                        SemanticOp::LocalRead { binder: sibling },
                    )?
                } else {
                    self.emit(
                        ty.clone(),
                        Box::new([]),
                        AccessTransition::Take,
                        SemanticOp::Move { binder: sibling },
                    )?
                };
                values.push((field_ordinal, node.index));
            }
        }
        let rebuilt = self.emit(
            closed_root,
            Box::new([]),
            AccessTransition::None,
            SemanticOp::ConstructRecord {
                definition: definition.clone(),
                field_count: fields.len() as u32,
                fields_in_evaluation_order: values.into_boxed_slice(),
            },
        )?;
        Ok((
            CheckedPattern::Record {
                definition,
                fields_by_ordinal: pattern_fields.into_boxed_slice(),
            },
            rebuilt,
        ))
    }

    fn rebuild_record(
        &mut self,
        root_type: &CanonicalType,
        base: Option<&Lowered>,
        path: &[u32],
        replacement: &Lowered,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let CanonicalType::Nominal { symbol, .. } = root_type else {
            return Err(ElaborationError::InvalidInput);
        };
        let context = self
            .semantic
            .nominal_context()
            .ok_or(ElaborationError::MissingFact("record_context"))?;
        let declaration = context
            .declaration(symbol)
            .ok_or(ElaborationError::MissingFact("record_type"))?;
        let anvl_type::CheckedDeclarationShape::Record(_) = declaration.shape() else {
            return Err(ElaborationError::InvalidInput);
        };
        let fields = self.record_fields(root_type)?;
        let selected = usize::try_from(*path.first().ok_or(ElaborationError::InvalidInput)?)
            .map_err(|_| ElaborationError::InvalidInput)?;
        if selected >= fields.len() {
            return Err(ElaborationError::InvalidInput);
        }
        let definition = self
            .semantic
            .subject(symbol)
            .ok_or(ElaborationError::MissingFact("record_definition"))?
            .clone();
        let mut values = Vec::new();
        for (ordinal, (_, ty)) in fields.iter().enumerate() {
            let index = if ordinal == selected && path.len() == 1 {
                if *ty != replacement.ty {
                    return Err(ElaborationError::InvalidInput);
                }
                replacement.index
            } else {
                let needs_projection = ordinal != selected
                    || self.field_update_needs_base(ty, &path[1..], depth + 1)?;
                let projected = if needs_projection {
                    Some(
                        self.emit(
                            ty.clone(),
                            Box::new([]),
                            AccessTransition::None,
                            SemanticOp::ProjectField {
                                base: base
                                    .ok_or(ElaborationError::MissingFact("field_base"))?
                                    .index,
                                field_ordinal: ordinal as u32,
                            },
                        )?,
                    )
                } else {
                    None
                };
                if ordinal == selected {
                    self.rebuild_record(ty, projected.as_ref(), &path[1..], replacement, depth + 1)?
                        .index
                } else {
                    projected
                        .ok_or(ElaborationError::MissingFact("field_base"))?
                        .index
                }
            };
            values.push((ordinal as u32, index));
        }
        self.emit(
            root_type.clone(),
            Box::new([]),
            AccessTransition::None,
            SemanticOp::ConstructRecord {
                definition,
                field_count: fields.len() as u32,
                fields_in_evaluation_order: values.into_boxed_slice(),
            },
        )
    }

    fn field_update_needs_base(
        &self,
        ty: &CanonicalType,
        path: &[u32],
        depth: usize,
    ) -> Result<bool, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let CanonicalType::Nominal { symbol, .. } = ty else {
            return Err(ElaborationError::InvalidInput);
        };
        let context = self
            .semantic
            .nominal_context()
            .ok_or(ElaborationError::MissingFact("record_context"))?;
        let declaration = context
            .declaration(symbol)
            .ok_or(ElaborationError::MissingFact("record_type"))?;
        let anvl_type::CheckedDeclarationShape::Record(_) = declaration.shape() else {
            return Err(ElaborationError::InvalidInput);
        };
        let fields = self.record_fields(ty)?;
        let selected = *path.first().ok_or(ElaborationError::InvalidInput)? as usize;
        let field = fields.get(selected).ok_or(ElaborationError::InvalidInput)?;
        if fields.len() > 1 {
            return Ok(true);
        }
        if path.len() == 1 {
            return Ok(false);
        }
        self.field_update_needs_base(&field.1, &path[1..], depth + 1)
    }

    fn lower_control_statement(
        &mut self,
        node: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        let kind = syntax_kind(node).ok_or(ElaborationError::InvalidInput)?;
        if self.loops == 0 && kind != SyntaxKind::ReturnStatement {
            return Err(self.rejected(node, "`break` and `continue` need a loop around them."));
        }
        let value = child(node, SyntaxKind::Expression)
            .map(|value| self.lower_expression(&value, depth + 1))
            .transpose()?;
        let effects = value.as_ref().map_or_else(
            || Box::new([]) as Box<[Effect]>,
            |value| value.effects.clone(),
        );
        let operation = match kind {
            SyntaxKind::ReturnStatement => {
                let value = match value {
                    Some(value) => value,
                    None => self.emit(
                        CanonicalType::Primitive(PrimitiveType::Unit),
                        Box::new([]),
                        AccessTransition::None,
                        SemanticOp::Literal(RuntimeValue::Unit),
                    )?,
                };
                SemanticOp::Return(value.index)
            }
            SyntaxKind::BreakStatement => SemanticOp::Break(value.map(|value| value.index)),
            SyntaxKind::ContinueStatement => SemanticOp::Continue,
            _ => return Err(ElaborationError::InvalidInput),
        };
        self.emit(
            CanonicalType::Primitive(PrimitiveType::Never),
            effects,
            AccessTransition::None,
            operation,
        )
    }

    fn lower_expression(
        &mut self,
        node: &SyntaxNode,
        mut depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        // Grammar precedence wrappers must not multiply the recursive lowering frame.
        let mut current = node.clone();
        loop {
            if depth > self.max_depth {
                return Err(ElaborationError::LimitExceeded("depth"));
            }
            if !matches!(
                syntax_kind(&current),
                Some(
                    SyntaxKind::Expression
                        | SyntaxKind::ContractExpression
                        | SyntaxKind::LogicalOr
                        | SyntaxKind::LogicalAnd
                        | SyntaxKind::Equality
                        | SyntaxKind::Comparison
                        | SyntaxKind::BitOr
                        | SyntaxKind::BitXor
                        | SyntaxKind::BitAnd
                        | SyntaxKind::Shift
                        | SyntaxKind::Additive
                        | SyntaxKind::Multiplicative
                        | SyntaxKind::Unary
                        | SyntaxKind::Postfix
                        | SyntaxKind::Primary
                        | SyntaxKind::Literal
                )
            ) || current
                .direct_tokens()
                .any(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
            {
                break;
            }
            let mut children = current.children();
            let Some(next) = children.next() else { break };
            if children.next().is_some() {
                break;
            }
            current = next;
            depth += 1;
        }
        let capture = self.source_offsets.is_some();
        let offset = capture.then(|| current.text_range().start);
        let previous = std::mem::replace(&mut self.source_offset, offset);
        let result = self.lower_expression_inner(&current, depth);
        self.source_offset = previous;
        result.map_err(|error| self.placed(&current, error))
    }

    fn lower_expression_inner(
        &mut self,
        node: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let id = source_expression_id(self.module, node);
        let kind = syntax_kind(node).ok_or(ElaborationError::InvalidInput)?;
        if let Some(literal) = self.checked.lowering_facts().literal(&id) {
            return self.emit_checked(
                node,
                AccessTransition::None,
                SemanticOp::Literal(scalar_literal(literal)),
            );
        }
        if matches!(kind, SyntaxKind::PathPrimary | SyntaxKind::Postfix)
            && child(node, SyntaxKind::TrySuffix).is_none()
            && let Some(constructor) = self
                .checked
                .lowering_facts()
                .variant_constructor(&id)
                .cloned()
        {
            return self.lower_variant(node, &constructor, depth);
        }
        match kind {
            SyntaxKind::Primary
                if node.direct_tokens().any(|token| {
                    matches!(
                        token.leaf_kind(),
                        LeafKind::Token(TokenKind::KwAssert | TokenKind::KwPanic)
                    )
                }) =>
            {
                let argument = self.lower_expression(
                    &child(node, SyntaxKind::Expression).ok_or(ElaborationError::InvalidInput)?,
                    depth + 1,
                )?;
                let is_assert = node
                    .direct_tokens()
                    .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwAssert));
                let operation = if is_assert {
                    SemanticOp::Assert {
                        condition: argument.index,
                    }
                } else {
                    SemanticOp::PanicExplicit {
                        message: argument.index,
                    }
                };
                self.emit_checked(node, AccessTransition::None, operation)
            }
            SyntaxKind::Postfix if node.children().count() > 1 => {
                self.lower_propagation(node, depth)
            }
            SyntaxKind::Block => self.lower_block(node, depth + 1),
            SyntaxKind::TupleOrGroup if children_vec(node, SyntaxKind::Expression).is_empty() => {
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::Literal(RuntimeValue::Unit),
                )
            }
            SyntaxKind::IntegerLiteral | SyntaxKind::FloatLiteral | SyntaxKind::CharLiteral => {
                self.lower_integer_literal(node, &id)
            }
            SyntaxKind::Literal if bool_token(node).is_some() => {
                let CheckedScalarLiteral::Bool(value) = self
                    .checked
                    .lowering_facts()
                    .literal(&id)
                    .ok_or(ElaborationError::MissingFact("bool_literal"))?
                else {
                    return Err(ElaborationError::MissingFact("bool_literal"));
                };
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::Literal(RuntimeValue::Bool(value)),
                )
            }
            SyntaxKind::TextLiteral => {
                let value = self
                    .checked
                    .lowering_facts()
                    .text_literal(&id)
                    .ok_or(ElaborationError::MissingFact("text_literal"))?;
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::Literal(RuntimeValue::Text(value.into())),
                )
            }
            SyntaxKind::PathPrimary if child(node, SyntaxKind::RecordInitializer).is_some() => {
                let ordinals = self
                    .checked
                    .lowering_facts()
                    .record_fields(&id)
                    .ok_or(ElaborationError::MissingFact("record_fields"))?
                    .to_vec();
                let ty = self
                    .checked
                    .source_expression(&id)
                    .ok_or(ElaborationError::MissingFact("record_type"))?
                    .ty();
                let CanonicalType::Nominal { symbol, .. } = ty else {
                    return Err(ElaborationError::InvalidInput);
                };
                let definition = self
                    .semantic
                    .subject(symbol)
                    .ok_or(ElaborationError::MissingFact("record_definition"))?
                    .clone();
                let initializer = child(node, SyntaxKind::RecordInitializer)
                    .ok_or(ElaborationError::InvalidInput)?;
                let fields = children_vec(&initializer, SyntaxKind::FieldInit);
                if fields.len() != ordinals.len() {
                    return Err(ElaborationError::InvalidInput);
                }
                let mut lowered = Vec::new();
                for (field, ordinal) in fields.iter().zip(&ordinals) {
                    let value = self.lower_expression(
                        &child(field, SyntaxKind::Expression).unwrap_or_else(|| field.clone()),
                        depth + 1,
                    )?;
                    if !self.supports_value(&value.ty)? {
                        return Err(ElaborationError::Unsupported("record_field_type"));
                    }
                    lowered.push((*ordinal, value.index));
                }
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::ConstructRecord {
                        definition,
                        field_count: ordinals.len() as u32,
                        fields_in_evaluation_order: lowered.into_boxed_slice(),
                    },
                )
            }
            SyntaxKind::PathPrimary | SyntaxKind::FieldInit => {
                if let Some(target) = self.checked.lowering_facts().function_value(&id) {
                    let signature = self
                        .checked
                        .source_expression(&id)
                        .ok_or(ElaborationError::MissingFact("function_value_type"))?
                        .ty()
                        .clone();
                    let signature = self.close_type(&signature)?;
                    let definition = self.function_subject(&id, target);
                    let definition = definition.map_err(|error| match error {
                        // A generic function that is built in has no definition to name.
                        ElaborationError::MissingFact("function_value_target") => self.rejected(
                            node,
                            "This function cannot be used as a value for now. Write a function that calls it.",
                        ),
                        error => error,
                    })?;
                    return self.emit_checked(
                        node,
                        AccessTransition::None,
                        SemanticOp::Literal(RuntimeValue::Function {
                            definition,
                            signature: signature.into(),
                            target: match self.checked.target_pointer_width() {
                                32 => TargetPointerWidth::W32,
                                64 => TargetPointerWidth::W64,
                                _ => return Err(ElaborationError::InvalidInput),
                            },
                        }),
                    );
                }
                if let Some(symbol) = self.checked.lowering_facts().constant_read(&id) {
                    let constant = self
                        .checked
                        .constant(symbol)
                        .ok_or(ElaborationError::MissingFact("constant_value"))?
                        .clone();
                    let ty = constant
                        .ty()
                        .ok_or(ElaborationError::MissingFact("constant_type"))?;
                    if self.cache_constants && !matches!(ty, CanonicalType::Primitive(_)) {
                        if !self.constants.contains_key(symbol) {
                            let target =
                                BinderId::new(self.owner.clone(), u32::MAX - 1, self.ordinal);
                            let initializer =
                                self.lower_constant(constant.value(), ty, depth + 1)?;
                            self.constants.insert(symbol.into(), (target, initializer));
                        }
                        let target = self.constants[symbol].0.clone();
                        return self.emit(
                            ty.clone(),
                            Box::new([]),
                            AccessTransition::Read,
                            SemanticOp::LocalRead { binder: target },
                        );
                    }
                    return self.lower_constant(constant.value(), ty, depth + 1);
                }
                let descriptor = self
                    .checked
                    .lowering_facts()
                    .local_read(&id)
                    .ok_or(ElaborationError::MissingFact("local_read"))?;
                let binder = self.binder(descriptor)?;
                if binder.owner() != &self.owner {
                    return Err(ElaborationError::InvalidInput);
                }
                if let Some(input_type) = self
                    .checked
                    .lowering_facts()
                    .function_view_input(&id)
                    .cloned()
                {
                    let read = self.emit(
                        input_type,
                        Box::new([]),
                        AccessTransition::Read,
                        SemanticOp::LocalRead { binder },
                    )?;
                    return self.emit_checked(
                        node,
                        AccessTransition::Read,
                        SemanticOp::FunctionView {
                            operand: read.index,
                        },
                    );
                }
                self.emit_checked(
                    node,
                    AccessTransition::Read,
                    SemanticOp::LocalRead { binder },
                )
            }
            SyntaxKind::Additive
            | SyntaxKind::BitOr
            | SyntaxKind::BitXor
            | SyntaxKind::BitAnd
            | SyntaxKind::Multiplicative
            | SyntaxKind::Shift
            | SyntaxKind::Equality
            | SyntaxKind::Comparison => {
                let operands = node.children().collect::<Vec<_>>();
                let operators = binary_operators(node, kind)?;
                if operators.is_empty() {
                    return self.lower_single(node, depth);
                }
                if operands.len() != operators.len() + 1
                    || !operators
                        .iter()
                        .all(|(_, spelling)| self.operators.contains(&(id, *spelling)))
                {
                    return Err(ElaborationError::MissingFact("typed_operator"));
                }
                let mut current = self.lower_expression(&operands[0], depth + 1)?;
                for ((operator, _), right) in operators.into_iter().zip(&operands[1..]) {
                    let right = self.lower_expression(right, depth + 1)?;
                    current = self.emit_checked(
                        node,
                        AccessTransition::None,
                        SemanticOp::Binary {
                            operator,
                            left: current.index,
                            right: right.index,
                        },
                    )?;
                }
                Ok(current)
            }
            SyntaxKind::LogicalAnd | SyntaxKind::LogicalOr => {
                let operands = node.children().collect::<Vec<_>>();
                if operands.len() == 1 {
                    return self.lower_single(node, depth);
                }
                let (token_kind, spelling, operator) = if kind == SyntaxKind::LogicalAnd {
                    (TokenKind::LogicalAnd, "&&", ShortCircuitOperator::And)
                } else {
                    (TokenKind::LogicalOr, "||", ShortCircuitOperator::Or)
                };
                let tokens = node
                    .direct_tokens()
                    .filter(|token| !matches!(token.leaf_kind(), LeafKind::Trivia(_)))
                    .collect::<Vec<_>>();
                if operands.len() < 2
                    || tokens.len() + 1 != operands.len()
                    || !tokens
                        .iter()
                        .all(|token| token.leaf_kind() == LeafKind::Token(token_kind))
                    || !self.operators.contains(&(id, spelling))
                {
                    return Err(ElaborationError::MissingFact("typed_operator"));
                }
                let mut current = self.lower_expression(&operands[0], depth + 1)?;
                for right in &operands[1..] {
                    let right = self.lower_expression(right, depth + 1)?;
                    // Constructing the RHS graph does not evaluate it. The existing
                    // semantic operation owns laziness and SSA owns branch lowering.
                    current = self.emit_checked(
                        node,
                        AccessTransition::None,
                        SemanticOp::ShortCircuit {
                            operator,
                            left: current.index,
                            right: right.index,
                        },
                    )?;
                }
                Ok(current)
            }
            SyntaxKind::Unary
                if node
                    .direct_tokens()
                    .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwTake)) =>
            {
                let tokens = node
                    .direct_tokens()
                    .filter(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
                    .collect::<Vec<_>>();
                if tokens.len() != 1 {
                    return Err(ElaborationError::Unsupported("take_shape"));
                }
                let descriptor = self.root_read(node).ok_or_else(|| {
                    self.rejected(
                        node,
                        "`take` moves a variable. This is already a value of its own, so leave out `take`.",
                    )
                })?;
                let target = self.binder(descriptor)?;
                let ty = self
                    .checked
                    .source_expression(&id)
                    .ok_or(ElaborationError::MissingFact("take_type"))?
                    .ty();
                let operation = if !self.supports_copy(ty)? && self.supports_value(ty)? {
                    SemanticOp::Move { binder: target }
                } else if self.supports_copy(ty)? {
                    SemanticOp::LocalRead { binder: target }
                } else {
                    return Err(ElaborationError::Unsupported("take_type"));
                };
                let access = if matches!(operation, SemanticOp::Move { .. }) {
                    AccessTransition::Take
                } else {
                    AccessTransition::Read
                };
                self.emit_checked(node, access, operation)
            }
            SyntaxKind::Unary
                if node.direct_tokens().any(|token| {
                    matches!(
                        token.leaf_kind(),
                        LeafKind::Token(TokenKind::Minus | TokenKind::Bang | TokenKind::Tilde)
                    )
                }) =>
            {
                self.lower_unary(node, &id, depth)
            }
            SyntaxKind::ArrayRepeatExpression => {
                let ty = self
                    .checked
                    .source_expression(&id)
                    .ok_or(ElaborationError::MissingFact("array_type"))?
                    .ty();
                if !self.supports_copy(ty)? {
                    return Err(self.rejected(
                        node,
                        "An array can only hold values that are copied, such as numbers. Keep text and boxes in a Vec.",
                    ));
                }
                let CanonicalType::Array { length, .. } = ty else {
                    return Err(ElaborationError::InvalidInput);
                };
                let length = *length;
                let seed = self.lower_expression(
                    &child(node, SyntaxKind::Expression).ok_or(ElaborationError::InvalidInput)?,
                    depth + 1,
                )?;
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::ArrayRepeat {
                        seed: seed.index,
                        length,
                    },
                )
            }
            SyntaxKind::ArrayExpression => {
                let ty = self
                    .checked
                    .source_expression(&id)
                    .ok_or(ElaborationError::MissingFact("array_type"))?
                    .ty();
                let function_elements = matches!(ty, CanonicalType::Array { element, .. }
                    if matches!(element.as_ref(), CanonicalType::Function { .. }));
                if !self.supports_value(ty)? || (!self.supports_copy(ty)? && !function_elements) {
                    return Err(self.rejected(
                        node,
                        "An array can only hold values that are copied, such as numbers. Keep text and boxes in a Vec.",
                    ));
                }
                let elements = children_vec(node, SyntaxKind::Expression)
                    .iter()
                    .map(|element| {
                        self.lower_expression(element, depth + 1)
                            .map(|value| value.index)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::Array(elements.into_boxed_slice()),
                )
            }
            SyntaxKind::Postfix
                if child(node, SyntaxKind::IndexSuffix).is_some()
                    || child(node, SyntaxKind::FieldSuffix).is_some() =>
            {
                let parts = node.children().collect::<Vec<_>>();
                if parts.len() < 2
                    || parts[1..].iter().any(|part| {
                        !matches!(
                            syntax_kind(part),
                            Some(SyntaxKind::IndexSuffix | SyntaxKind::FieldSuffix)
                        )
                    })
                {
                    return Err(ElaborationError::Unsupported("index_shape"));
                }
                let mut base = self.lower_expression(&parts[0], depth + 1)?;
                for suffix in &parts[1..] {
                    if syntax_kind(suffix) == Some(SyntaxKind::FieldSuffix) {
                        let ordinal = self
                            .checked
                            .lowering_facts()
                            .field_projection(&source_expression_id(self.module, suffix))
                            .ok_or(ElaborationError::MissingFact("field_projection"))?;
                        let CanonicalType::Nominal { symbol, .. } = &base.ty else {
                            return Err(ElaborationError::InvalidInput);
                        };
                        let context = self
                            .semantic
                            .nominal_context()
                            .ok_or(ElaborationError::InvalidInput)?;
                        let declaration = context
                            .declaration(symbol)
                            .ok_or(ElaborationError::MissingFact("record_definition"))?;
                        let anvl_type::CheckedDeclarationShape::Record(_) = declaration.shape()
                        else {
                            return Err(ElaborationError::InvalidInput);
                        };
                        let fields = self.record_fields(&base.ty)?;
                        let ty = fields
                            .get(ordinal as usize)
                            .ok_or(ElaborationError::InvalidInput)?
                            .1
                            .clone();
                        base = self.emit(
                            ty,
                            base.effects,
                            AccessTransition::None,
                            SemanticOp::ProjectField {
                                base: base.index,
                                field_ordinal: ordinal,
                            },
                        )?;
                        continue;
                    }
                    let index = self.lower_expression(
                        &child(suffix, SyntaxKind::Expression)
                            .ok_or(ElaborationError::InvalidInput)?,
                        depth + 1,
                    )?;
                    base = self.emit_checked(
                        suffix,
                        AccessTransition::None,
                        SemanticOp::Index {
                            base: base.index,
                            index: index.index,
                        },
                    )?;
                }
                Ok(base)
            }
            SyntaxKind::Postfix if child(node, SyntaxKind::CallSuffix).is_some() => {
                let suffix =
                    child(node, SyntaxKind::CallSuffix).ok_or(ElaborationError::InvalidInput)?;
                self.lower_call(node, &suffix, depth)
            }
            SyntaxKind::MatchExpression => {
                let scrutinee = self.lower_expression(
                    &child(node, SyntaxKind::Expression).ok_or(ElaborationError::InvalidInput)?,
                    depth + 1,
                )?;
                if !self.supports_value(&scrutinee.ty)? {
                    return Err(ElaborationError::Unsupported("affine_match"));
                }
                let mut arms = Vec::new();
                for arm in children(node, SyntaxKind::MatchArm) {
                    let expressions = children_vec(&arm, SyntaxKind::Expression);
                    let (guard, body) = match expressions.as_slice() {
                        [body] => (None, body),
                        [guard, body] => {
                            (Some(self.lower_expression(guard, depth + 1)?.index), body)
                        }
                        _ => return Err(ElaborationError::InvalidInput),
                    };
                    let pattern = self.lower_pattern(
                        &child(&arm, SyntaxKind::Pattern).ok_or(ElaborationError::InvalidInput)?,
                        depth + 1,
                    )?;
                    let body = self.lower_expression(body, depth + 1)?;
                    arms.push(MatchArm::new(pattern, guard, body.index));
                }
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::Match {
                        scrutinee: scrutinee.index,
                        arms: arms.into_boxed_slice(),
                    },
                )
            }
            SyntaxKind::LoopExpression => {
                let body = self.lower_loop_body(node, depth)?;
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::Loop { body: body.index },
                )
            }
            SyntaxKind::WhileExpression => {
                let condition = self.lower_expression(
                    &child(node, SyntaxKind::Expression).ok_or(ElaborationError::InvalidInput)?,
                    depth + 1,
                )?;
                // The condition is not part of the loop, so a `break` there
                // leaves the loop outside this one.
                let body = self.lower_loop_body(node, depth)?;
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::While {
                        condition: condition.index,
                        body: body.index,
                    },
                )
            }
            SyntaxKind::ForExpression => {
                let ends = children_vec(node, SyntaxKind::Expression);
                let [start, end] = ends.as_slice() else {
                    return Err(ElaborationError::InvalidInput);
                };
                // As in `while`, a `break` in either end leaves the loop
                // outside this one.
                let start = self.lower_expression(start, depth + 1)?;
                let end = self.lower_expression(end, depth + 1)?;
                let binder = match child(node, SyntaxKind::Identifier) {
                    Some(name) => {
                        let id = source_expression_id(self.module, &name);
                        let facts = self.checked.lowering_facts();
                        let missing = ElaborationError::MissingFact("local_binder");
                        Some(self.binder(facts.binder(&id).ok_or(missing)?)?)
                    }
                    None => None,
                };
                let body = self.lower_loop_body(node, depth)?;
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::For {
                        binder,
                        start: start.index,
                        end: end.index,
                        body: body.index,
                    },
                )
            }
            SyntaxKind::IfExpression => {
                let blocks = children_vec(node, SyntaxKind::Block);
                if !(1..=2).contains(&blocks.len()) {
                    return Err(ElaborationError::Unsupported("if_shape"));
                }
                let condition = self.lower_expression(
                    &child(node, SyntaxKind::Expression).ok_or(ElaborationError::InvalidInput)?,
                    depth + 1,
                )?;
                let then_node = self.lower_block(&blocks[0], depth + 1)?;
                let else_node = if let Some(block) = blocks.get(1) {
                    self.lower_block(block, depth + 1)?
                } else if let Some(else_if) = child(node, SyntaxKind::IfExpression) {
                    self.lower_expression(&else_if, depth + 1)?
                } else {
                    self.emit(
                        CanonicalType::Primitive(PrimitiveType::Unit),
                        Box::new([]),
                        AccessTransition::None,
                        SemanticOp::Literal(RuntimeValue::Unit),
                    )?
                };
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::If {
                        condition: condition.index,
                        then_node: then_node.index,
                        else_node: else_node.index,
                    },
                )
            }
            SyntaxKind::Expression
            | SyntaxKind::ContractExpression
            | SyntaxKind::Unary
            | SyntaxKind::Postfix
            | SyntaxKind::Primary
            | SyntaxKind::Literal => self.lower_single(node, depth),
            SyntaxKind::TupleOrGroup => {
                if node
                    .direct_tokens()
                    .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Comma))
                {
                    let elements = children_vec(node, SyntaxKind::Expression)
                        .iter()
                        .map(|element| {
                            self.lower_expression(element, depth + 1)
                                .map(|value| value.index)
                        })
                        .collect::<Result<_, _>>()?;
                    return self.emit_checked(
                        node,
                        AccessTransition::None,
                        SemanticOp::Tuple(elements),
                    );
                }
                self.lower_single(node, depth)
            }
            _ => Err(ElaborationError::Unsupported(kind.as_str())),
        }
    }

    fn emit_postfix_step(
        &mut self,
        node: &SyntaxNode,
        suffix: &SyntaxNode,
        operation: SemanticOp,
    ) -> Result<Lowered, ElaborationError> {
        let ty = self
            .checked
            .lowering_facts()
            .postfix_type(&source_expression_id(self.module, suffix))
            .ok_or(ElaborationError::MissingFact("postfix_type"))?
            .clone();
        let effects = self
            .checked
            .source_expression(&source_expression_id(self.module, node))
            .ok_or(ElaborationError::MissingFact("postfix_effects"))?
            .effects()
            .into();
        self.emit(ty, effects, AccessTransition::None, operation)
    }

    fn lower_propagation(
        &mut self,
        node: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        let primary = child(node, SyntaxKind::Primary).ok_or(ElaborationError::InvalidInput)?;
        let mut value = None;
        for suffix in node.children().skip(1) {
            if syntax_kind(&suffix) == Some(SyntaxKind::CallSuffix) {
                if let Some(signature) = self
                    .checked
                    .lowering_facts()
                    .indirect_call(&source_expression_id(self.module, &suffix))
                    .cloned()
                {
                    let callee = match value.take() {
                        Some(callee) => callee,
                        None => self.lower_expression(&primary, depth + 1)?,
                    };
                    let CanonicalType::Function { parameters, .. } = signature else {
                        return Err(ElaborationError::InvalidInput);
                    };
                    let arguments = self.lower_call_arguments(&suffix, &parameters, depth)?;
                    value = Some(self.emit_postfix_step(
                        node,
                        &suffix,
                        SemanticOp::IndirectCall {
                            callee: callee.index,
                            arguments: arguments.into_boxed_slice(),
                        },
                    )?);
                    continue;
                }
                value = Some(
                    if let Some(constructor) = self
                        .checked
                        .lowering_facts()
                        .variant_constructor(&source_expression_id(self.module, node))
                        .cloned()
                    {
                        self.lower_variant(node, &constructor, depth)?
                    } else {
                        self.lower_call(node, &suffix, depth)?
                    },
                );
                continue;
            }
            let base = match value.take() {
                Some(value) => value,
                None => self.lower_expression(&primary, depth + 1)?,
            };
            let operation = match syntax_kind(&suffix) {
                Some(SyntaxKind::TrySuffix) => {
                    let CanonicalType::Nominal { symbol, .. } = &base.ty else {
                        return Err(ElaborationError::InvalidInput);
                    };
                    let nominal = anvl_spec::PRELUDE_NOMINAL_TYPES
                        .iter()
                        .find(|nominal| nominal.symbol == symbol.as_ref())
                        .ok_or(ElaborationError::InvalidInput)?;
                    let definition = self
                        .semantic
                        .subject(symbol)
                        .ok_or(ElaborationError::MissingFact("propagation_definition"))?
                        .clone();
                    let family = match nominal.name {
                        "Option" => anvl_runtime::PropagationFamily::Option {
                            definition,
                            success_ordinal: 0,
                            failure_ordinal: 1,
                        },
                        "Result" => anvl_runtime::PropagationFamily::Result {
                            definition,
                            success_ordinal: 0,
                            failure_ordinal: 1,
                        },
                        _ => return Err(ElaborationError::InvalidInput),
                    };
                    SemanticOp::Propagate {
                        family,
                        operand: base.index,
                    }
                }
                Some(SyntaxKind::IndexSuffix) => {
                    let index = self.lower_expression(
                        &child(&suffix, SyntaxKind::Expression)
                            .ok_or(ElaborationError::InvalidInput)?,
                        depth + 1,
                    )?;
                    SemanticOp::Index {
                        base: base.index,
                        index: index.index,
                    }
                }
                Some(SyntaxKind::FieldSuffix) => SemanticOp::ProjectField {
                    base: base.index,
                    field_ordinal: self
                        .checked
                        .lowering_facts()
                        .field_projection(&source_expression_id(self.module, &suffix))
                        .ok_or(ElaborationError::MissingFact("field_ordinal"))?,
                },
                _ => return Err(ElaborationError::Unsupported("postfix")),
            };
            value = Some(self.emit_postfix_step(node, &suffix, operation)?);
        }
        value.ok_or(ElaborationError::InvalidInput)
    }
    fn lower_text_query(
        &mut self,
        node: &SyntaxNode,
        suffix: &SyntaxNode,
        query: anvl_type::CheckedTextQuery,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        let arguments = arguments(suffix);
        let expected = if query == anvl_type::CheckedTextQuery::ScalarAt {
            2
        } else {
            1
        };
        if arguments.len() != expected {
            return Err(ElaborationError::InvalidInput);
        }
        let text = self.lower_expression(&arguments[0], depth + 1)?;
        let index = arguments
            .get(1)
            .map(|index| {
                self.lower_expression(index, depth + 1)
                    .map(|value| value.index)
            })
            .transpose()?;
        let operation = match query {
            anvl_type::CheckedTextQuery::ByteLen => anvl_runtime::TextQuery::ByteLen,
            anvl_type::CheckedTextQuery::ScalarCount => anvl_runtime::TextQuery::ScalarCount,
            anvl_type::CheckedTextQuery::ScalarAt => {
                let nominal = anvl_spec::PRELUDE_NOMINAL_TYPES
                    .iter()
                    .find(|nominal| nominal.name == "Option")
                    .ok_or(ElaborationError::InvalidInput)?;
                anvl_runtime::TextQuery::ScalarAt {
                    definition: self
                        .semantic
                        .subject(nominal.symbol)
                        .ok_or(ElaborationError::MissingFact("option_definition"))?
                        .clone(),
                }
            }
        };
        self.emit_postfix_step(
            node,
            suffix,
            SemanticOp::TextQuery {
                operation,
                text: text.index,
                index,
            },
        )
    }
    fn lower_call(
        &mut self,
        node: &SyntaxNode,
        suffix: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if let Some(conversion) = self
            .checked
            .lowering_facts()
            .conversion(&source_expression_id(self.module, suffix))
            .copied()
        {
            let argument_nodes = arguments(suffix);
            let [argument] = argument_nodes.as_slice() else {
                return Err(ElaborationError::InvalidInput);
            };
            let operand = self.lower_expression(argument, depth + 1)?;
            let option_definition = if conversion.policy == anvl_type::ConversionPolicy::Checked {
                let CanonicalType::Nominal { symbol, .. } =
                    anvl_type::conversion_result_type(conversion.target, conversion.policy)
                else {
                    return Err(ElaborationError::InvalidInput);
                };
                Some(
                    self.semantic
                        .subject(&symbol)
                        .ok_or(ElaborationError::MissingFact("conversion_option"))?
                        .clone(),
                )
            } else {
                None
            };
            return self.emit_postfix_step(
                node,
                suffix,
                SemanticOp::Convert {
                    conversion: anvl_runtime::NumericConversion {
                        source: conversion.source,
                        target: conversion.target,
                        policy: conversion.policy,
                        option_definition,
                    },
                    operand: operand.index,
                },
            );
        }
        if let Some(call) = self
            .checked
            .lowering_facts()
            .builtin_call(&source_expression_id(self.module, node))
        {
            return self.lower_builtin_call(node, suffix, call, depth);
        }
        if let Some(query) = self
            .checked
            .lowering_facts()
            .text_query(&source_expression_id(self.module, node))
        {
            return self.lower_text_query(node, suffix, query, depth);
        }
        let suffix_id = source_expression_id(self.module, suffix);
        let result = self
            .checked
            .lowering_facts()
            .postfix_type(&suffix_id)
            .ok_or(ElaborationError::MissingFact("call_result_type"))?;
        if matches!(result, CanonicalType::Nominal { .. }) && !self.supports_value(result)? {
            return Err(ElaborationError::Unsupported("call_result_type"));
        }
        let target = self
            .checked
            .lowering_facts()
            .direct_call(&suffix_id)
            .or_else(|| {
                self.checked
                    .lowering_facts()
                    .direct_call(&source_expression_id(self.module, node))
            })
            .ok_or(ElaborationError::MissingFact("direct_call"))?;
        let subject = self
            .semantic
            .subject(target)
            .ok_or(ElaborationError::MissingFact("call_target"))?;
        let operation = self
            .semantic
            .nominal_context()
            .and_then(|context| context.log_stream_operation(subject));
        if operation != self.checked.external_function(target) {
            return Err(ElaborationError::InvalidInput);
        }
        let CanonicalType::Function { parameters, .. } = self
            .checked
            .declaration(target)
            .and_then(|declaration| declaration.ty())
            .ok_or(ElaborationError::MissingFact("call_signature"))?
        else {
            return Err(ElaborationError::Unsupported("call_signature"));
        };
        let argument_nodes = arguments(suffix);
        if argument_nodes.len() != parameters.len() {
            return Err(ElaborationError::InvalidInput);
        }
        let arguments = argument_nodes
            .into_iter()
            .zip(parameters)
            .map(|(argument, parameter)| {
                let mode = runtime_parameter_mode(parameter.mode)?;
                if mode == RuntimeParameterMode::Inout {
                    return self.lower_inout_argument(&argument, depth);
                }
                let value = self.lower_expression(&argument, depth + 1)?;
                // Read arguments carry values, not copyback places. The
                // checked source has already enforced whole-call access.
                Ok::<_, ElaborationError>(CallArgument::new(value.index, mode, None))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let call = if let Some(operation) = operation {
            if arguments
                .iter()
                .any(|arg| arg.mode() != RuntimeParameterMode::Read)
            {
                return Err(ElaborationError::InvalidInput);
            }
            SemanticOp::HostCall {
                capability: "log-stream-0.1".into(),
                operation: operation.name().into(),
                arguments: arguments.iter().map(CallArgument::value).collect(),
            }
        } else {
            SemanticOp::Call {
                definition: self.instance(target, self.instance_arguments(&suffix_id))?,
                arguments: arguments.into_boxed_slice(),
            }
        };
        self.emit_postfix_step(node, suffix, call)
    }

    fn lower_call_arguments(
        &mut self,
        suffix: &SyntaxNode,
        parameters: &[anvl_type::FunctionParameter],
        depth: usize,
    ) -> Result<Vec<CallArgument>, ElaborationError> {
        let argument_nodes = arguments(suffix);
        if argument_nodes.len() != parameters.len() {
            return Err(ElaborationError::InvalidInput);
        }
        argument_nodes
            .into_iter()
            .zip(parameters)
            .map(|(argument, parameter)| {
                let mode = runtime_parameter_mode(parameter.mode)?;
                if mode == RuntimeParameterMode::Inout {
                    return self.lower_inout_argument(&argument, depth);
                }
                let value = self.lower_expression(&argument, depth + 1)?;
                Ok(CallArgument::new(value.index, mode, None))
            })
            .collect()
    }

    fn lower_inout_argument(
        &mut self,
        argument: &SyntaxNode,
        depth: usize,
    ) -> Result<CallArgument, ElaborationError> {
        if let Some(descriptor) = self.root_read(argument) {
            let place = self.binder(descriptor)?;
            let value = self.lower_expression(argument, depth + 1)?;
            return Ok(CallArgument::new(
                value.index,
                RuntimeParameterMode::Inout,
                Some(place),
            ));
        }
        // Unwrap transparent expression wrappers down to a projected postfix place
        // (`state.count`, `items[i]`, `a.b[i].c`, etc.).
        let mut current = argument.clone();
        loop {
            match syntax_kind(&current) {
                Some(SyntaxKind::Postfix) => break,
                Some(SyntaxKind::TupleOrGroup)
                    if current
                        .direct_tokens()
                        .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Comma)) =>
                {
                    return Err(self.rejected(argument, PART_LENT));
                }
                Some(
                    SyntaxKind::Expression
                    | SyntaxKind::LogicalOr
                    | SyntaxKind::LogicalAnd
                    | SyntaxKind::Equality
                    | SyntaxKind::Comparison
                    | SyntaxKind::BitOr
                    | SyntaxKind::BitXor
                    | SyntaxKind::BitAnd
                    | SyntaxKind::Shift
                    | SyntaxKind::Additive
                    | SyntaxKind::Multiplicative
                    | SyntaxKind::Unary
                    | SyntaxKind::Primary
                    | SyntaxKind::TupleOrGroup,
                ) => {
                    let mut children = current.children();
                    let Some(next) = children.next() else {
                        return Err(self.rejected(argument, PART_LENT));
                    };
                    if children.next().is_some() {
                        return Err(self.rejected(argument, PART_LENT));
                    }
                    current = next;
                }
                _ => return Err(self.rejected(argument, PART_LENT)),
            }
        }
        let parts = current.children().collect::<Vec<_>>();
        if parts.len() < 2 {
            return Err(self.rejected(argument, PART_LENT));
        }
        let descriptor = self
            .root_read(&parts[0])
            .ok_or_else(|| self.rejected(argument, PART_LENT))?;
        let place = self.binder(descriptor)?;
        if place.owner() != &self.owner {
            return Err(ElaborationError::InvalidInput);
        }
        let root_type = self
            .checked
            .source_expression(&source_expression_id(self.module, &parts[0]))
            .ok_or(ElaborationError::MissingFact("inout_root_type"))?
            .ty()
            .clone();
        let root_read = self.emit(
            root_type,
            Box::new([]),
            AccessTransition::Read,
            SemanticOp::LocalRead {
                binder: place.clone(),
            },
        )?;
        let mut projections = Vec::with_capacity(parts.len() - 1);
        for suffix in &parts[1..] {
            match syntax_kind(suffix) {
                Some(SyntaxKind::FieldSuffix) => {
                    let ordinal = self
                        .checked
                        .lowering_facts()
                        .field_projection(&source_expression_id(self.module, suffix))
                        .ok_or(ElaborationError::MissingFact("field_projection"))?;
                    projections.push(PlaceProjection::Field(ordinal));
                }
                Some(SyntaxKind::IndexSuffix) => {
                    let index = self.lower_expression(
                        &child(suffix, SyntaxKind::Expression)
                            .ok_or(ElaborationError::InvalidInput)?,
                        depth + 1,
                    )?;
                    projections.push(PlaceProjection::Index(index.index));
                }
                _ => return Err(self.rejected(argument, PART_LENT)),
            }
        }
        Ok(CallArgument::projected_inout(
            root_read.index,
            place,
            projections.into_boxed_slice(),
        ))
    }

    fn lower_builtin_call(
        &mut self,
        node: &SyntaxNode,
        suffix: &SyntaxNode,
        call: anvl_type::CheckedBuiltinCall,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        let operation = match call {
            anvl_type::CheckedBuiltinCall::TextClone => {
                anvl_runtime::AllocationOperation::TextClone
            }
            anvl_type::CheckedBuiltinCall::TryTextClone => {
                anvl_runtime::AllocationOperation::TryTextClone
            }
            anvl_type::CheckedBuiltinCall::TextFromChar => {
                anvl_runtime::AllocationOperation::TextFromChar
            }
            anvl_type::CheckedBuiltinCall::TextConcat => {
                anvl_runtime::AllocationOperation::TextConcat
            }
            anvl_type::CheckedBuiltinCall::TryTextConcat => {
                anvl_runtime::AllocationOperation::TryTextConcat
            }
            anvl_type::CheckedBuiltinCall::TextSlice => {
                anvl_runtime::AllocationOperation::TextSlice
            }
            anvl_type::CheckedBuiltinCall::Box => anvl_runtime::AllocationOperation::Box,
            anvl_type::CheckedBuiltinCall::TryBox => anvl_runtime::AllocationOperation::TryBox,
            anvl_type::CheckedBuiltinCall::Unbox | anvl_type::CheckedBuiltinCall::Contents => {
                let values = arguments(suffix);
                let [value] = values.as_slice() else {
                    return Err(ElaborationError::InvalidInput);
                };
                let value = self.lower_expression(value, depth + 1)?;
                return self.emit_postfix_step(
                    node,
                    suffix,
                    if call == anvl_type::CheckedBuiltinCall::Contents {
                        SemanticOp::Contents {
                            operand: value.index,
                        }
                    } else {
                        SemanticOp::Unbox {
                            operand: value.index,
                        }
                    },
                );
            }
        };
        if operation.is_fallible() {
            self.has_fallible_allocation = true;
        }
        let arguments = arguments(suffix)
            .iter()
            .map(|argument| {
                self.lower_expression(argument, depth + 1)
                    .map(|value| value.index)
            })
            .collect::<Result<_, _>>()?;
        self.emit_postfix_step(
            node,
            suffix,
            SemanticOp::Allocate {
                operation,
                arguments,
            },
        )
    }

    fn lower_constant(
        &mut self,
        value: &ConstValue,
        ty: &CanonicalType,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let context = self
            .semantic
            .nominal_context()
            .ok_or(ElaborationError::MissingFact("constant_context"))?;
        let operation = match value {
            ConstValue::Unit => SemanticOp::Literal(RuntimeValue::Unit),
            ConstValue::Bool(value) => SemanticOp::Literal(RuntimeValue::Bool(*value)),
            ConstValue::Char(value) => SemanticOp::Literal(RuntimeValue::Character(*value)),
            ConstValue::F32(value) => SemanticOp::Literal(RuntimeValue::Float32(*value)),
            ConstValue::F64(value) => SemanticOp::Literal(RuntimeValue::Float64(*value)),
            ConstValue::Signed(value) => SemanticOp::Literal(RuntimeValue::Signed {
                width: constant_integer_width(ty, context.target_pointer_width())
                    .ok_or(ElaborationError::InvalidInput)?,
                value: *value,
            }),
            ConstValue::Unsigned(value) => SemanticOp::Literal(RuntimeValue::Unsigned {
                width: constant_integer_width(ty, context.target_pointer_width())
                    .ok_or(ElaborationError::InvalidInput)?,
                value: *value,
            }),
            ConstValue::Tuple(values) => {
                let CanonicalType::Tuple(types) = ty else {
                    return Err(ElaborationError::InvalidInput);
                };
                if values.len() != types.len() {
                    return Err(ElaborationError::InvalidInput);
                }
                SemanticOp::Tuple(
                    values
                        .iter()
                        .zip(types)
                        .map(|(value, ty)| {
                            self.lower_constant(value, ty, depth + 1)
                                .map(|value| value.index)
                        })
                        .collect::<Result<_, _>>()?,
                )
            }
            ConstValue::Array(values) => {
                let CanonicalType::Array { element, length } = ty else {
                    return Err(ElaborationError::InvalidInput);
                };
                if *length != values.len() as u64 {
                    return Err(ElaborationError::InvalidInput);
                }
                if let Some(seed) = values.first()
                    && values.iter().all(|value| Arc::ptr_eq(seed, value))
                {
                    // Constant evaluation shares the immutable seed of a repeat.
                    SemanticOp::ArrayRepeat {
                        seed: self.lower_constant(seed, element, depth + 1)?.index,
                        length: *length,
                    }
                } else {
                    SemanticOp::Array(
                        values
                            .iter()
                            .map(|value| {
                                self.lower_constant(value, element, depth + 1)
                                    .map(|value| value.index)
                            })
                            .collect::<Result<_, _>>()?,
                    )
                }
            }
            ConstValue::Record { symbol, fields } => {
                let CanonicalType::Nominal {
                    symbol: expected,
                    arguments,
                } = ty
                else {
                    return Err(ElaborationError::InvalidInput);
                };
                if symbol != expected {
                    return Err(ElaborationError::InvalidInput);
                }
                let anvl_type::CheckedDeclarationShape::Record(types) = context
                    .declaration(symbol)
                    .ok_or(ElaborationError::MissingFact("constant_record"))?
                    .shape()
                else {
                    return Err(ElaborationError::InvalidInput);
                };
                if fields.len() != types.len() {
                    return Err(ElaborationError::InvalidInput);
                }
                let mut lowered = Vec::new();
                for (ordinal, (name, template)) in types.iter().enumerate() {
                    let value = &fields
                        .iter()
                        .find(|(field, _)| field == name)
                        .ok_or(ElaborationError::InvalidInput)?
                        .1;
                    let ty = self.constant_field_type(template, arguments, depth)?;
                    lowered.push((
                        ordinal as u32,
                        self.lower_constant(value, &ty, depth + 1)?.index,
                    ));
                }
                SemanticOp::ConstructRecord {
                    definition: self
                        .semantic
                        .subject(symbol)
                        .ok_or(ElaborationError::MissingFact("constant_definition"))?
                        .clone(),
                    field_count: types.len() as u32,
                    fields_in_evaluation_order: lowered.into_boxed_slice(),
                }
            }
            ConstValue::Variant {
                symbol,
                name,
                fields,
            } => {
                let CanonicalType::Nominal {
                    symbol: expected,
                    arguments,
                } = ty
                else {
                    return Err(ElaborationError::InvalidInput);
                };
                if symbol != expected {
                    return Err(ElaborationError::InvalidInput);
                }
                let anvl_type::CheckedDeclarationShape::Enum(variants) = context
                    .declaration(symbol)
                    .ok_or(ElaborationError::MissingFact("constant_enum"))?
                    .shape()
                else {
                    return Err(ElaborationError::InvalidInput);
                };
                let (ordinal, (_, shape)) = variants
                    .iter()
                    .enumerate()
                    .find(|(_, (variant, _))| variant == name)
                    .ok_or(ElaborationError::InvalidInput)?;
                let mut lowered = Vec::new();
                let mut types = Vec::new();
                match shape {
                    anvl_type::CheckedDeclarationPayload::Unit => {
                        if !fields.is_empty() {
                            return Err(ElaborationError::InvalidInput);
                        }
                    }
                    anvl_type::CheckedDeclarationPayload::Tuple(templates) => {
                        if fields.len() != templates.len() {
                            return Err(ElaborationError::InvalidInput);
                        }
                        for ((name, value), template) in fields.iter().zip(templates) {
                            if name.is_some() {
                                return Err(ElaborationError::InvalidInput);
                            }
                            let ty = self.constant_field_type(template, arguments, depth)?;
                            lowered.push(self.lower_constant(value, &ty, depth + 1)?.index);
                            types.push(ty);
                        }
                    }
                    anvl_type::CheckedDeclarationPayload::Record(templates) => {
                        if fields.len() != templates.len() {
                            return Err(ElaborationError::InvalidInput);
                        }
                        for (name, template) in templates {
                            let value = &fields
                                .iter()
                                .find(|(field, _)| field.as_ref() == Some(name))
                                .ok_or(ElaborationError::InvalidInput)?
                                .1;
                            let ty = self.constant_field_type(template, arguments, depth)?;
                            lowered.push(self.lower_constant(value, &ty, depth + 1)?.index);
                            types.push(ty);
                        }
                    }
                }
                let payload = match shape {
                    anvl_type::CheckedDeclarationPayload::Unit => None,
                    anvl_type::CheckedDeclarationPayload::Tuple(_) if lowered.len() == 1 => {
                        Some(lowered[0])
                    }
                    _ => Some(
                        self.emit(
                            CanonicalType::Tuple(types.into_boxed_slice()),
                            Box::new([]),
                            AccessTransition::None,
                            SemanticOp::Tuple(lowered.into_boxed_slice()),
                        )?
                        .index,
                    ),
                };
                SemanticOp::ConstructVariant {
                    definition: self
                        .semantic
                        .subject(symbol)
                        .ok_or(ElaborationError::MissingFact("constant_definition"))?
                        .clone(),
                    variant_ordinal: ordinal as u32,
                    payload,
                }
            }
        };
        self.emit(ty.clone(), Box::new([]), AccessTransition::None, operation)
    }

    fn constant_field_type(
        &self,
        template: &CanonicalType,
        arguments: &[CanonicalType],
        depth: usize,
    ) -> Result<CanonicalType, ElaborationError> {
        let context = self
            .semantic
            .nominal_context()
            .ok_or(ElaborationError::MissingFact("constant_context"))?;
        let limits =
            anvl_semantic::AdmissionLimits::new(self.max_nodes, self.max_nodes, self.max_depth)
                .ok_or(ElaborationError::InvalidInput)?;
        context
            .instantiate_closed_type_at_depth(
                template,
                arguments,
                context.target_pointer_width(),
                &mut anvl_semantic::AdmissionBudget::new(limits),
                depth + 1,
            )
            .map_err(|_| ElaborationError::InvalidInput)
    }

    fn lower_record_payload(
        &mut self,
        node: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        let ordinals = self
            .checked
            .lowering_facts()
            .record_fields(&source_expression_id(self.module, node))
            .ok_or(ElaborationError::MissingFact("record_fields"))?
            .to_vec();
        let initializer =
            child(node, SyntaxKind::RecordInitializer).ok_or(ElaborationError::InvalidInput)?;
        let fields = children_vec(&initializer, SyntaxKind::FieldInit);
        if fields.len() != ordinals.len() {
            return Err(ElaborationError::InvalidInput);
        }
        let mut bindings = Vec::<(BinderId, Lowered, bool)>::new();
        let mut values = (0..fields.len()).map(|_| None).collect::<Vec<_>>();
        for (field, ordinal) in fields.iter().zip(&ordinals) {
            let initializer = self.lower_expression(
                &child(field, SyntaxKind::Expression).unwrap_or_else(|| field.clone()),
                depth + 1,
            )?;
            if initializer.ty == CanonicalType::Primitive(PrimitiveType::Never) {
                let mut body = initializer;
                for (binder, initializer, affine) in bindings.into_iter().rev() {
                    body = self.emit(
                        body.ty.clone(),
                        merge_effects(&initializer.effects, &body.effects),
                        AccessTransition::Initialize,
                        SemanticOp::Let {
                            binder,
                            initializer: initializer.index,
                            body: body.index,
                            affine,
                        },
                    )?;
                }
                return Ok(body);
            }
            let affine = !self.supports_copy(&initializer.ty)?;
            // Source scopes are bounded; this private scope cannot overlap a source binder.
            let binder = BinderId::new(self.owner.clone(), u32::MAX, self.ordinal);
            let read = self.emit(
                initializer.ty.clone(),
                Box::new([]),
                if affine {
                    AccessTransition::Take
                } else {
                    AccessTransition::Read
                },
                if affine {
                    SemanticOp::Move {
                        binder: binder.clone(),
                    }
                } else {
                    SemanticOp::LocalRead {
                        binder: binder.clone(),
                    }
                },
            )?;
            values[*ordinal as usize] = Some(read);
            bindings.push((binder, initializer, affine));
        }
        let values = values
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or(ElaborationError::InvalidInput)?;
        let mut body = self.emit(
            CanonicalType::Tuple(values.iter().map(|value| value.ty.clone()).collect()),
            Box::new([]),
            AccessTransition::None,
            SemanticOp::Tuple(values.iter().map(|value| value.index).collect()),
        )?;
        for (binder, initializer, affine) in bindings.into_iter().rev() {
            body = self.emit(
                body.ty.clone(),
                merge_effects(&initializer.effects, &body.effects),
                AccessTransition::Initialize,
                SemanticOp::Let {
                    binder,
                    initializer: initializer.index,
                    body: body.index,
                    affine,
                },
            )?;
        }
        Ok(body)
    }

    fn lower_variant(
        &mut self,
        node: &SyntaxNode,
        constructor: &anvl_type::CheckedVariantConstructor,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        let definition = self
            .semantic
            .subject(&constructor.symbol)
            .ok_or(ElaborationError::MissingFact("variant_definition"))?
            .clone();
        let payload = if child(node, SyntaxKind::RecordInitializer).is_some() {
            let payload = self.lower_record_payload(node, depth)?;
            if payload.ty == CanonicalType::Primitive(PrimitiveType::Never) {
                return Ok(payload);
            }
            Some(payload.index)
        } else if constructor.tuple_payload {
            let suffix =
                child(node, SyntaxKind::CallSuffix).ok_or(ElaborationError::InvalidInput)?;
            let fields = arguments(&suffix)
                .iter()
                .map(|field| self.lower_expression(field, depth + 1))
                .collect::<Result<Vec<_>, _>>()?;
            Some(if fields.len() == 1 {
                fields[0].index
            } else {
                self.emit(
                    CanonicalType::Tuple(fields.iter().map(|field| field.ty.clone()).collect()),
                    fields
                        .iter()
                        .fold(Box::new([]) as Box<[Effect]>, |effects, field| {
                            merge_effects(&effects, &field.effects)
                        }),
                    AccessTransition::None,
                    SemanticOp::Tuple(fields.iter().map(|field| field.index).collect()),
                )?
                .index
            })
        } else {
            None
        };
        let operation = SemanticOp::ConstructVariant {
            definition,
            variant_ordinal: constructor.ordinal,
            payload,
        };
        if constructor.tuple_payload {
            self.emit_postfix_step(
                node,
                &child(node, SyntaxKind::CallSuffix).ok_or(ElaborationError::InvalidInput)?,
                operation,
            )
        } else {
            self.emit_checked(node, AccessTransition::None, operation)
        }
    }

    // Keep literal/operator temporaries off every recursive expression frame.
    fn lower_integer_literal(
        &mut self,
        node: &SyntaxNode,
        id: &SourceExpressionId,
    ) -> Result<Lowered, ElaborationError> {
        let literal = self
            .checked
            .lowering_facts()
            .literal(id)
            .ok_or(ElaborationError::MissingFact("integer_literal"))?;
        self.emit_checked(
            node,
            AccessTransition::None,
            SemanticOp::Literal(scalar_literal(literal)),
        )
    }

    fn lower_unary(
        &mut self,
        node: &SyntaxNode,
        id: &SourceExpressionId,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        let tokens = node
            .direct_tokens()
            .filter(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
            .collect::<Vec<_>>();
        if tokens.is_empty() {
            return self.lower_single(node, depth);
        }
        let operand = node
            .children()
            .next()
            .ok_or(ElaborationError::InvalidInput)?;
        let mut value = self.lower_expression(&operand, depth + 1)?;
        for token in tokens.into_iter().rev() {
            let (operator, spelling) = match token.leaf_kind() {
                LeafKind::Token(TokenKind::Minus) => (UnaryOperator::Negate, "-"),
                LeafKind::Token(TokenKind::Bang) => (UnaryOperator::LogicalNot, "!"),
                LeafKind::Token(TokenKind::Tilde) => (UnaryOperator::BitwiseNot, "~"),
                _ => return Err(ElaborationError::Unsupported("unary_operator")),
            };
            if !self.operators.contains(&(*id, spelling)) {
                return Err(ElaborationError::MissingFact("typed_operator"));
            }
            value = self.emit_checked(
                node,
                AccessTransition::None,
                SemanticOp::Unary {
                    operator,
                    operand: value.index,
                },
            )?;
        }
        Ok(value)
    }

    fn lower_pattern(
        &self,
        node: &SyntaxNode,
        depth: usize,
    ) -> Result<CheckedPattern, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let fact = self
            .checked
            .lowering_facts()
            .match_pattern(&source_expression_id(self.module, node));
        // Transparent Pattern and its child may have the same source span/id.
        // Inspect fields on the constructor node, not that wrapper.
        if syntax_kind(node) == Some(SyntaxKind::Pattern)
            && let Some(nested) = node.children().next()
        {
            return self.lower_pattern(&nested, depth + 1);
        }
        let fact = fact.ok_or_else(|| {
            self.rejected(
                node,
                "A pattern cannot compare fractions yet. Use a guard, as in `x if x == 1.0 => ...`.",
            )
        })?;
        match fact {
            CheckedMatchPattern::Wildcard => Ok(CheckedPattern::Wildcard),
            CheckedMatchPattern::Literal(value) => {
                Ok(CheckedPattern::Literal(scalar_literal(*value)))
            }
            CheckedMatchPattern::Text(value) => {
                Ok(CheckedPattern::Literal(RuntimeValue::Text(value.clone())))
            }
            CheckedMatchPattern::Bind(descriptor) => {
                let bound = self.binder(descriptor)?;
                if bound.owner() != &self.owner {
                    return Err(ElaborationError::InvalidInput);
                }
                Ok(CheckedPattern::Bind(bound))
            }
            CheckedMatchPattern::Unit => Ok(CheckedPattern::Literal(RuntimeValue::Unit)),
            CheckedMatchPattern::Tuple => Ok(CheckedPattern::Tuple(
                children_vec(node, SyntaxKind::Pattern)
                    .iter()
                    .map(|pattern| self.lower_pattern(pattern, depth + 1))
                    .collect::<Result<_, _>>()?,
            )),
            CheckedMatchPattern::Record {
                symbol,
                variant,
                field_count,
                ordinals,
            } => {
                let definition = self
                    .semantic
                    .subject(symbol)
                    .ok_or(ElaborationError::MissingFact("pattern_definition"))?
                    .clone();
                let fields = children_vec(node, SyntaxKind::FieldPattern);
                if fields.len() != ordinals.len() {
                    return Err(ElaborationError::InvalidInput);
                }
                let fields = fields
                    .iter()
                    .zip(ordinals)
                    .map(|(field, ordinal)| {
                        let nested =
                            child(field, SyntaxKind::Pattern).unwrap_or_else(|| field.clone());
                        self.lower_pattern(&nested, depth + 1)
                            .map(|pattern| (*ordinal, pattern))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                if let Some(ordinal) = variant {
                    let mut payload = vec![CheckedPattern::Wildcard; *field_count as usize];
                    for (index, pattern) in fields {
                        payload[index as usize] = pattern;
                    }
                    Ok(CheckedPattern::Variant {
                        definition,
                        variant_ordinal: *ordinal,
                        payload: Some(Box::new(CheckedPattern::Tuple(payload.into_boxed_slice()))),
                    })
                } else {
                    Ok(CheckedPattern::Record {
                        definition,
                        fields_by_ordinal: fields.into_boxed_slice(),
                    })
                }
            }
            CheckedMatchPattern::Variant {
                symbol,
                ordinal,
                tuple_payload,
            } => {
                let definition = self
                    .semantic
                    .subject(symbol)
                    .ok_or(ElaborationError::MissingFact("pattern_definition"))?
                    .clone();
                let mut fields = children_vec(node, SyntaxKind::Pattern)
                    .iter()
                    .map(|pattern| self.lower_pattern(pattern, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?;
                let payload = if *tuple_payload {
                    Some(Box::new(if fields.len() == 1 {
                        fields.pop().ok_or(ElaborationError::InvalidInput)?
                    } else {
                        CheckedPattern::Tuple(fields.into_boxed_slice())
                    }))
                } else {
                    None
                };
                Ok(CheckedPattern::Variant {
                    definition,
                    variant_ordinal: *ordinal,
                    payload,
                })
            }
        }
    }

    fn record_fields(
        &self,
        ty: &CanonicalType,
    ) -> Result<Vec<(Box<str>, CanonicalType)>, ElaborationError> {
        let CanonicalType::Nominal { symbol, arguments } = self.close_type(ty)? else {
            return Err(ElaborationError::InvalidInput);
        };
        let declaration = self
            .context
            .declaration(&symbol)
            .ok_or(ElaborationError::MissingFact("record_type"))?;
        let anvl_type::CheckedDeclarationShape::Record(fields) = declaration.shape() else {
            return Err(ElaborationError::InvalidInput);
        };
        let mut budget = anvl_semantic::AdmissionBudget::new(
            anvl_semantic::AdmissionLimits::new(self.max_nodes, self.max_nodes, self.max_depth)
                .ok_or(ElaborationError::InvalidInput)?,
        );
        fields
            .iter()
            .map(|(name, ty)| {
                self.context
                    .instantiate_closed_type(
                        ty,
                        &arguments,
                        self.checked.target_pointer_width(),
                        &mut budget,
                    )
                    .map(|ty| (name.clone(), ty))
                    .map_err(|_| ElaborationError::LimitExceeded("instantiation_types"))
            })
            .collect()
    }

    fn close_type(&self, ty: &CanonicalType) -> Result<CanonicalType, ElaborationError> {
        if self.type_arguments.is_empty() {
            return Ok(ty.clone());
        }
        let mut budget = anvl_semantic::AdmissionBudget::new(
            anvl_semantic::AdmissionLimits::new(self.max_nodes, self.max_nodes, self.max_depth)
                .ok_or(ElaborationError::LimitExceeded("nodes"))?,
        );
        self.context
            .instantiate_closed_type(
                ty,
                self.type_arguments,
                self.checked.target_pointer_width(),
                &mut budget,
            )
            .map_err(|_| ElaborationError::LimitExceeded("instantiation_types"))
    }

    fn binder(&self, descriptor: &CheckedBinderDescriptor) -> Result<BinderId, ElaborationError> {
        if descriptor.owner_symbol() == self.source_symbol {
            Ok(BinderId::new(
                self.owner.clone(),
                descriptor.scope_ordinal(),
                descriptor.binder_ordinal(),
            ))
        } else {
            binder(descriptor, self.semantic)
        }
    }

    fn function_subject(
        &self,
        expression: &SourceExpressionId,
        target: &str,
    ) -> Result<DigestDescriptor, ElaborationError> {
        let origin = self
            .semantic
            .subject(target)
            .ok_or(ElaborationError::MissingFact("function_value_target"))?;
        let arguments = self.instance_arguments(expression);
        if arguments.is_empty() {
            return Ok(origin.clone());
        }
        // InstancePlan stores subjects in definition order. Use the direct call
        // index instead of scanning every specialization for each callback.
        let index = self.instance(target, arguments)?;
        self.subjects
            .get(index.get() as usize)
            .cloned()
            .ok_or(ElaborationError::MissingFact("function_instantiation"))
    }

    fn instance_arguments(&self, expression: &SourceExpressionId) -> &[CanonicalType] {
        self.checked
            .lowering_facts()
            .function_use(expression)
            .map(|usage| usage.arguments())
            .unwrap_or(&[])
    }

    fn instance(
        &self,
        target: &str,
        arguments: &[CanonicalType],
    ) -> Result<DefinitionIndex, ElaborationError> {
        let arguments = arguments
            .iter()
            .map(|ty| self.close_type(ty))
            .collect::<Result<Box<[_]>, _>>()?;
        self.indexes
            .get(&(target.into(), arguments))
            .copied()
            .ok_or(ElaborationError::MissingFact("function_instantiation"))
    }

    fn supports_copy(&self, ty: &CanonicalType) -> Result<bool, ElaborationError> {
        supported_copy_type(
            &self.close_type(ty)?,
            self.semantic,
            self.max_nodes,
            self.max_depth,
        )
    }
    fn supports_value(&self, ty: &CanonicalType) -> Result<bool, ElaborationError> {
        supported_value_type(
            &self.close_type(ty)?,
            self.semantic,
            self.max_nodes,
            self.max_depth,
        )
    }

    fn lower_single(
        &mut self,
        node: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if node.direct_tokens().any(|token| {
            matches!(
                token.leaf_kind(),
                LeafKind::Token(
                    TokenKind::LogicalOr
                        | TokenKind::LogicalAnd
                        | TokenKind::EqualEqual
                        | TokenKind::BangEqual
                        | TokenKind::Less
                        | TokenKind::LessEqual
                        | TokenKind::Greater
                        | TokenKind::GreaterEqual
                        | TokenKind::Pipe
                        | TokenKind::Caret
                        | TokenKind::Ampersand
                        | TokenKind::ShiftLeft
                        | TokenKind::ShiftRight
                        | TokenKind::Plus
                        | TokenKind::Minus
                        | TokenKind::Star
                        | TokenKind::Slash
                        | TokenKind::Percent
                        | TokenKind::Bang
                        | TokenKind::Tilde
                )
            )
        }) {
            return Err(ElaborationError::Unsupported("operator"));
        }
        let children = node.children().collect::<Vec<_>>();
        if children.len() != 1 {
            return Err(ElaborationError::Unsupported("expression_shape"));
        }
        self.lower_expression(&children[0], depth + 1)
    }

    fn root_read(&self, node: &SyntaxNode) -> Option<&CheckedBinderDescriptor> {
        // Only transparent expression wrappers ending in one checked root read.
        // Ordinary lowering already rejects unsupported operators and projections.
        let mut current = node.clone();
        loop {
            if syntax_kind(&current) == Some(SyntaxKind::PathPrimary) {
                return self
                    .checked
                    .lowering_facts()
                    .local_read(&source_expression_id(self.module, &current));
            }
            let mut children = current.children();
            let next = children.next()?;
            if children.next().is_some() {
                return None;
            }
            current = next;
        }
    }

    fn emit_checked(
        &mut self,
        source: &SyntaxNode,
        access: AccessTransition,
        operation: SemanticOp,
    ) -> Result<Lowered, ElaborationError> {
        let expression = self
            .checked
            .source_expression(&source_expression_id(self.module, source))
            .ok_or(ElaborationError::MissingFact("expression"))?;
        self.emit(
            expression.ty().clone(),
            expression.effects().into(),
            access,
            operation,
        )
    }

    fn emit(
        &mut self,
        ty: CanonicalType,
        effects: Box<[Effect]>,
        access: AccessTransition,
        operation: SemanticOp,
    ) -> Result<Lowered, ElaborationError> {
        if self.ordinal as usize >= self.max_nodes {
            return Err(ElaborationError::LimitExceeded("nodes"));
        }
        let ty = self.close_type(&ty)?;
        let provenance = self.ordinal;
        if let Some(offsets) = &mut self.source_offsets {
            offsets.push(self.source_offset);
        }
        let index = match self.builder.as_deref_mut() {
            Some(builder) => builder.add_typed_node(
                self.owner.clone(),
                ExecutableNodeFacts::new(
                    ty.clone(),
                    effects.iter().copied(),
                    ValueCategory::Value,
                    access,
                    provenance,
                ),
                operation,
            )?,
            None => NodeIndex::new(provenance),
        };
        self.ordinal += 1;
        Ok(Lowered { index, ty, effects })
    }
}

fn syntax_kind(node: &SyntaxNode) -> Option<SyntaxKind> {
    match node.kind() {
        NodeKind::Syntax(kind) => Some(kind),
        NodeKind::Error => None,
    }
}

fn child(node: &SyntaxNode, kind: SyntaxKind) -> Option<SyntaxNode> {
    node.children()
        .find(|child| syntax_kind(child) == Some(kind))
}

fn children_vec(node: &SyntaxNode, kind: SyntaxKind) -> Vec<SyntaxNode> {
    children(node, kind).collect()
}

fn children(node: &SyntaxNode, kind: SyntaxKind) -> impl Iterator<Item = SyntaxNode> + '_ {
    node.children()
        .filter(move |child| syntax_kind(child) == Some(kind))
}

#[cfg(any(test, feature = "cli"))]
fn descendants(node: &SyntaxNode) -> Vec<SyntaxNode> {
    let mut output = Vec::new();
    let mut pending = node.children().collect::<Vec<_>>();
    while let Some(node) = pending.pop() {
        pending.extend(node.children());
        output.push(node);
    }
    output
}

fn function_nodes(root: &SyntaxNode) -> Vec<SyntaxNode> {
    let mut nodes = Vec::new();
    let mut pending = root.children().collect::<Vec<_>>();
    while let Some(node) = pending.pop() {
        if syntax_kind(&node) == Some(SyntaxKind::FunctionDecl) {
            nodes.push(node);
        } else {
            pending.extend(node.children());
        }
    }
    nodes.sort_by_key(|node| node.text_range().start);
    nodes
}

fn function_node(nodes: &[SyntaxNode], offset: usize) -> Option<&SyntaxNode> {
    let after = nodes.partition_point(|node| node.text_range().start <= offset);
    let node = nodes.get(after.checked_sub(1)?)?;
    (offset < node.text_range().end).then_some(node)
}

fn parameters(node: &SyntaxNode) -> Vec<SyntaxNode> {
    child(node, SyntaxKind::ParameterList)
        .map(|list| children_vec(&list, SyntaxKind::Parameter))
        .unwrap_or_default()
}

fn arguments(suffix: &SyntaxNode) -> Vec<SyntaxNode> {
    child(suffix, SyntaxKind::ArgumentList)
        .map(|list| {
            children(&list, SyntaxKind::Argument)
                .filter_map(|argument| child(&argument, SyntaxKind::Expression))
                .collect()
        })
        .unwrap_or_default()
}

fn bool_token(node: &SyntaxNode) -> Option<bool> {
    node.tokens().find_map(|token| match token.leaf_kind() {
        LeafKind::Token(TokenKind::KwTrue) => Some(true),
        LeafKind::Token(TokenKind::KwFalse) => Some(false),
        _ => None,
    })
}

fn binary_operators(
    node: &SyntaxNode,
    kind: SyntaxKind,
) -> Result<Vec<(BinaryOperator, &'static str)>, ElaborationError> {
    node.direct_tokens()
        .filter_map(|token| match token.leaf_kind() {
            LeafKind::Trivia(_) => None,
            LeafKind::Token(token) => Some(match (kind, token) {
                (SyntaxKind::BitAnd, TokenKind::Ampersand) => Ok((BinaryOperator::BitAnd, "&")),
                (SyntaxKind::BitOr, TokenKind::Pipe) => Ok((BinaryOperator::BitOr, "|")),
                (SyntaxKind::BitXor, TokenKind::Caret) => Ok((BinaryOperator::BitXor, "^")),
                (SyntaxKind::Additive, TokenKind::Plus) => Ok((BinaryOperator::Add, "+")),
                (SyntaxKind::Additive, TokenKind::Minus) => Ok((BinaryOperator::Subtract, "-")),
                (SyntaxKind::Shift, TokenKind::ShiftLeft) => Ok((BinaryOperator::ShiftLeft, "<<")),
                (SyntaxKind::Shift, TokenKind::ShiftRight) => {
                    Ok((BinaryOperator::ShiftRight, ">>"))
                }
                (SyntaxKind::Multiplicative, TokenKind::Star) => {
                    Ok((BinaryOperator::Multiply, "*"))
                }
                (SyntaxKind::Multiplicative, TokenKind::Slash) => Ok((BinaryOperator::Divide, "/")),
                (SyntaxKind::Multiplicative, TokenKind::Percent) => {
                    Ok((BinaryOperator::Remainder, "%"))
                }
                (SyntaxKind::Equality, TokenKind::EqualEqual) => Ok((BinaryOperator::Equal, "==")),
                (SyntaxKind::Equality, TokenKind::BangEqual) => {
                    Ok((BinaryOperator::NotEqual, "!="))
                }
                (SyntaxKind::Comparison, TokenKind::Less) => Ok((BinaryOperator::Less, "<")),
                (SyntaxKind::Comparison, TokenKind::LessEqual) => {
                    Ok((BinaryOperator::LessEqual, "<="))
                }
                (SyntaxKind::Comparison, TokenKind::Greater) => Ok((BinaryOperator::Greater, ">")),
                (SyntaxKind::Comparison, TokenKind::GreaterEqual) => {
                    Ok((BinaryOperator::GreaterEqual, ">="))
                }
                _ => Err(ElaborationError::Unsupported("operator")),
            }),
            LeafKind::Missing(_) | LeafKind::Skipped(_) => {
                Some(Err(ElaborationError::InvalidInput))
            }
        })
        .collect()
}

fn binder(
    descriptor: &CheckedBinderDescriptor,
    semantic: &BuildMetadata,
) -> Result<BinderId, ElaborationError> {
    let owner = semantic
        .subject(descriptor.owner_symbol())
        .ok_or(ElaborationError::MissingFact("binder_owner"))?
        .clone();
    Ok(BinderId::new(
        owner,
        descriptor.scope_ordinal(),
        descriptor.binder_ordinal(),
    ))
}

fn scalar_literal(literal: CheckedScalarLiteral) -> RuntimeValue {
    if let CheckedScalarLiteral::Character(value) = literal {
        return RuntimeValue::Character(value);
    }
    if let CheckedScalarLiteral::Bool(value) = literal {
        return RuntimeValue::Bool(value);
    }
    if let CheckedScalarLiteral::F32(bits) = literal {
        return RuntimeValue::Float32(bits);
    }
    if let CheckedScalarLiteral::F64(bits) = literal {
        return RuntimeValue::Float64(bits);
    }
    let signed = match literal {
        CheckedScalarLiteral::I8(value) => Some((IntegerWidth::W8, i128::from(value))),
        CheckedScalarLiteral::I16(value) => Some((IntegerWidth::W16, i128::from(value))),
        CheckedScalarLiteral::I32(value) => Some((IntegerWidth::W32, i128::from(value))),
        CheckedScalarLiteral::I64(value) => Some((IntegerWidth::W64, i128::from(value))),
        CheckedScalarLiteral::I128(value) => Some((IntegerWidth::W128, value)),
        _ => None,
    };
    if let Some((width, value)) = signed {
        return RuntimeValue::Signed { width, value };
    }
    let (width, value) = match literal {
        CheckedScalarLiteral::U8(value) => (IntegerWidth::W8, u128::from(value)),
        CheckedScalarLiteral::U16(value) => (IntegerWidth::W16, u128::from(value)),
        CheckedScalarLiteral::U32(value) => (IntegerWidth::W32, u128::from(value)),
        CheckedScalarLiteral::U64(value) => (IntegerWidth::W64, u128::from(value)),
        CheckedScalarLiteral::U128(value) => (IntegerWidth::W128, value),
        CheckedScalarLiteral::Usize32(value) => (IntegerWidth::Pointer32, u128::from(value)),
        CheckedScalarLiteral::Usize64(value) => (IntegerWidth::Pointer64, u128::from(value)),
        _ => unreachable!("signed and boolean literals handled above"),
    };
    RuntimeValue::Unsigned { width, value }
}

fn constant_integer_width(ty: &CanonicalType, target: u16) -> Option<IntegerWidth> {
    let CanonicalType::Primitive(primitive) = ty else {
        return None;
    };
    Some(match primitive {
        PrimitiveType::I8 | PrimitiveType::U8 => IntegerWidth::W8,
        PrimitiveType::I16 | PrimitiveType::U16 => IntegerWidth::W16,
        PrimitiveType::I32 | PrimitiveType::U32 => IntegerWidth::W32,
        PrimitiveType::I64 | PrimitiveType::U64 => IntegerWidth::W64,
        PrimitiveType::I128 | PrimitiveType::U128 => IntegerWidth::W128,
        PrimitiveType::Usize if target == 32 => IntegerWidth::Pointer32,
        PrimitiveType::Usize if target == 64 => IntegerWidth::Pointer64,
        _ => return None,
    })
}

// Unsupported types remain a feature result; admission exhaustion is a
// resource error and must survive preflight and the ordered fallback.
fn admitted_support(
    result: Result<bool, anvl_semantic::AdmissionError>,
) -> Result<bool, ElaborationError> {
    use anvl_semantic::{AdmissionError, AdmissionLimit};
    match result {
        Ok(supported) => Ok(supported),
        Err(AdmissionError::Limit(AdmissionLimit::Depth)) => {
            Err(ElaborationError::LimitExceeded("depth"))
        }
        Err(AdmissionError::Limit(_)) => Err(ElaborationError::LimitExceeded("nodes")),
        Err(AdmissionError::ContextMismatch | AdmissionError::TypeMismatch) => Ok(false),
    }
}

fn support_budget(
    max_nodes: usize,
    max_depth: usize,
) -> Result<anvl_semantic::AdmissionBudget, ElaborationError> {
    let limits = anvl_semantic::AdmissionLimits::new(max_nodes, max_nodes, max_depth).ok_or(
        ElaborationError::LimitExceeded(if max_depth == 0 { "depth" } else { "nodes" }),
    )?;
    Ok(anvl_semantic::AdmissionBudget::new(limits))
}

fn supported_value_type(
    ty: &CanonicalType,
    semantic: &BuildMetadata,
    max_nodes: usize,
    max_depth: usize,
) -> Result<bool, ElaborationError> {
    let Some(context) = semantic.nominal_context() else {
        return Ok(false);
    };
    if matches!(ty, CanonicalType::Parameter { .. }) {
        return Ok(false);
    }
    admitted_support(
        context
            .validate_closed_type(
                ty,
                context.target_pointer_width(),
                &mut support_budget(max_nodes, max_depth)?,
            )
            .map(|()| true),
    )
}

fn supported_copy_type(
    ty: &CanonicalType,
    semantic: &BuildMetadata,
    max_nodes: usize,
    max_depth: usize,
) -> Result<bool, ElaborationError> {
    let Some(context) = semantic.nominal_context() else {
        return Ok(false);
    };
    admitted_support(context.is_copy_type_at_depth(
        ty,
        context.target_pointer_width(),
        &mut support_budget(max_nodes, max_depth)?,
        1,
    ))
}

fn runtime_parameter_mode(mode: ParameterMode) -> Result<RuntimeParameterMode, ElaborationError> {
    match mode {
        ParameterMode::Read => Ok(RuntimeParameterMode::Read),
        ParameterMode::Take => Ok(RuntimeParameterMode::Take),
        ParameterMode::Write => Ok(RuntimeParameterMode::Inout),
    }
}

fn merge_effects(left: &[Effect], right: &[Effect]) -> Box<[Effect]> {
    let mut effects = left.iter().chain(right).copied().collect::<Vec<_>>();
    effects.sort();
    effects.dedup();
    effects.into_boxed_slice()
}

#[cfg(test)]
mod tests {
    use super::*;
    use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};

    #[test]
    fn indexed_function_syntax_matches_a_full_scan_at_every_byte() {
        let text = "module main;\n// before the declaration\npub fn alpha(x:u32)->u32 { if true { x } else { 0_u32 } }\nstruct Marker { value:u32, }\nfn café()->u32 { 2_u32 }\nfn main()->u32 { alpha(café()) }\n";
        let source = SourceText::new(text.as_bytes());
        let lexed = lex(&source, LexLimits::new(text.len())).unwrap();
        let parsed = parse(
            &source,
            &lexed,
            ParseLimits::new(
                10_000,
                10_000,
                256,
                TreeLimits::new(text.len(), 10_000, 256),
            ),
        )
        .unwrap();
        assert!(parsed.is_build_accepted());
        let scanned = descendants(&parsed.root().view())
            .into_iter()
            .filter(|node| syntax_kind(node) == Some(SyntaxKind::FunctionDecl))
            .collect::<Vec<_>>();
        let indexed = function_nodes(&parsed.root().view());
        assert_eq!(indexed.len(), 3);
        for offset in 0..=text.len() {
            let expected = scanned
                .iter()
                .find(|node| {
                    let span = node.text_range();
                    span.start <= offset && offset < span.end
                })
                .map(SyntaxNode::text_range);
            assert_eq!(
                function_node(&indexed, offset).map(SyntaxNode::text_range),
                expected,
                "{offset}"
            );
        }
        assert!(function_node(&[], 0).is_none());
    }
}
