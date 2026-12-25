use crate::{
    ElaborationLimits, elaborate_checked_module_with_source_locations,
    elaborate_checked_modules_with_workers, elaborate_log_stream_module, runtime_parameter_mode,
};
use anvl_resolve::{
    ModuleInput, ResolveLimits, TrustedLogStream, imported_module_path, resolve_graph,
    resolve_graph_with_log_stream,
};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{
    DigestDescriptor, HashContext, SemanticLimits, materialize_checked_modules_with_workers,
};
use anvl_spec::{EDITION, RULE_SET_HASH, SEMANTIC_CONFIGURATION_HASH};
use anvl_ssa::{
    LoweringParameter, LoweringSignature, Ownership, SsaLimits, SsaType, lower_program_with_workers,
};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, ConstConfig, PatternConfig, TypeLimits, check_modules_with_workers,
};
use std::collections::BTreeMap;
use std::time::Instant;

struct CompileTimer(Option<Instant>);

impl CompileTimer {
    fn new() -> Self {
        Self(std::env::var_os("ANVL_PROFILE_COMPILE").map(|_| Instant::now()))
    }

    fn finish(&mut self, stage: &str) {
        if let Some(started) = &mut self.0 {
            eprintln!(
                "compile stage: {stage}: {:.3} ms",
                started.elapsed().as_secs_f64() * 1000.0
            );
            *started = Instant::now();
        }
    }
}

/// The same checked pipeline feeds both interpreters and backend lowering.
pub struct Compilation<S = anvl_semantic::BuildGraph> {
    pub semantic: S,
    /// Reporting only; excluded from semantic identities and execution facts.
    pub source_locations: crate::SourceLocations,
    pub interface: anvl_semantic::SourceInterface,
    pub graph: anvl_runtime::ExecutableGraph,
    pub program: anvl_ssa::VerifiedProgram,
    /// Source spellings for provisional CLI presentation, outside semantic identity.
    pub display_names: BTreeMap<DigestDescriptor, NominalDisplay>,
    pub generic_copies: BTreeMap<Box<str>, usize>,
    pub instance_names: BTreeMap<DigestDescriptor, Box<str>>,
    /// Declared functions. A generic copy appears under its origin's subject.
    pub function_places: BTreeMap<DigestDescriptor, FunctionPlace>,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "cli", derive(serde::Serialize, serde::Deserialize))]
pub struct NominalDisplay {
    pub name: Box<str>,
    pub shape: DisplayShape,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "cli", derive(serde::Serialize, serde::Deserialize))]
pub enum DisplayShape {
    Record(Box<[Box<str>]>),
    Enum(Box<[VariantDisplay]>),
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "cli", derive(serde::Serialize, serde::Deserialize))]
pub struct VariantDisplay {
    pub name: Box<str>,
    pub payload: DisplayPayload,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "cli", derive(serde::Serialize, serde::Deserialize))]
pub enum DisplayPayload {
    Unit,
    Tuple(usize),
    Record(Box<[Box<str>]>),
}

/// Presentation facts for the first source error; existing library errors stay intact.
#[derive(Clone, Debug)]
pub struct CompilationDiagnostic {
    pub code: &'static str,
    /// Zero is the program file. Module sources count from one in caller order.
    pub file: usize,
    pub offset: usize,
    pub message: String,
}

/// Program files in one compilation, including the one that defines `main`.
pub const MAX_PROGRAM_FILES: usize = 64;
const MAX_PROGRAM_IMPORTS: usize = 4_096;

/// A module the caller supplies beside the program file. The compiler never
/// looks for one (NAM-006). The path must match any `module` declaration.
#[derive(Clone, Copy, Debug)]
pub struct ModuleSource<'a> {
    pub path: &'a str,
    pub bytes: &'a [u8],
}

/// The CLI shares compilation/admission, retaining a source location on failure.
pub fn compile_source_with_admission_and_diagnostics(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    diagnostic: &mut Option<CompilationDiagnostic>,
) -> Result<Compilation, CheckedCompilationError> {
    compile_source_with_profile(
        bytes,
        target,
        budget,
        CompilationLimits::ordinary_programs(),
        diagnostic,
    )
}

/// Compile with an explicit finite resource profile and readable diagnostics.
pub fn compile_source_with_profile(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    profile: CompilationLimits,
    diagnostic: &mut Option<CompilationDiagnostic>,
) -> Result<Compilation, CheckedCompilationError> {
    compile_source_with_profile_and_workers(
        bytes,
        target,
        budget,
        profile,
        diagnostic,
        std::num::NonZeroUsize::MIN,
    )
}

pub fn compile_source_with_profile_and_workers(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    profile: CompilationLimits,
    diagnostic: &mut Option<CompilationDiagnostic>,
    workers: std::num::NonZeroUsize,
) -> Result<Compilation, CheckedCompilationError> {
    *diagnostic = None;
    let mut compiled = compile_pipeline_inner(
        bytes,
        target,
        profile,
        false,
        diagnostic,
        |graph, _, _, _| Ok(graph),
        workers,
        false,
    )
    .map_err(CheckedCompilationError::Source)?;
    let mut timer = CompileTimer::new();
    compiled.program = compiled
        .program
        .admit(budget)
        .map_err(CheckedCompilationError::Link)?;
    timer.finish("admission");
    Ok(compiled)
}

/// Local edits are compared separately from dependencies. Definition digests
/// include callees and would label callers as edits to their own bodies.
#[cfg(feature = "cli")]
pub struct FunctionImpact {
    pub tokens: Vec<Box<str>>,
    pub public: bool,
    pub generic_arity: usize,
    pub signature: CanonicalType,
    pub contracts: Vec<Vec<Box<str>>>,
    pub calls: std::collections::BTreeSet<String>,
    pub indirect: bool,
}

#[cfg(feature = "cli")]
fn impact_functions(
    parsed: &anvl_syntax::Parsed,
    module: &anvl_resolve::ResolvedModule,
    checked: &anvl_type::CheckedGraph,
) -> Result<BTreeMap<String, FunctionImpact>, String> {
    use anvl_spec::SyntaxKind;
    let tokens = |node: &anvl_syntax::SyntaxNodeView| {
        node.tokens()
            .filter(|t| matches!(t.leaf_kind(), anvl_syntax::LeafKind::Token(_)))
            .map(|t| Box::from(t.text()))
            .collect::<Vec<_>>()
    };
    let nodes = crate::function_nodes(&parsed.root().view());
    let functions = module
        .symbols()
        .iter()
        .filter(|s| s.kind() == anvl_resolve::DeclarationKind::Fn);
    let names = functions
        .clone()
        .map(|s| (s.id(), s.normalized_name()))
        .collect::<BTreeMap<_, _>>();
    let mut report = BTreeMap::new();
    let facts = checked.lowering_facts();
    for symbol in functions {
        let node = crate::function_node(&nodes, symbol.span().start)
            .ok_or("missing source function for impact")?;
        let mut info = FunctionImpact {
            tokens: tokens(node),
            public: symbol.is_public(),
            generic_arity: symbol.generic_arity(),
            signature: checked
                .declaration(symbol.id())
                .and_then(|d| d.ty())
                .ok_or("missing signature for impact")?
                .clone(),
            contracts: crate::children(node, SyntaxKind::ContractClause)
                .map(|c| tokens(&c))
                .collect(),
            calls: Default::default(),
            indirect: false,
        };
        for suffix in crate::descendants(node)
            .iter()
            .filter(|n| crate::syntax_kind(n) == Some(SyntaxKind::CallSuffix))
        {
            let id = anvl_type::source_expression_id(module, suffix);
            if facts.indirect_call(&id).is_some() {
                info.indirect = true;
            } else if let Some(target) = facts.direct_call(&id).and_then(|id| names.get(id)) {
                info.calls.insert((*target).to_owned());
            }
        }
        report.insert(symbol.normalized_name().to_owned(), info);
    }
    Ok(report)
}

/// Retain the source-level review facts only for an explicit impact request.
#[cfg(feature = "cli")]
pub fn compile_source_for_impact(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    diagnostic: &mut Option<CompilationDiagnostic>,
    workers: std::num::NonZeroUsize,
) -> Result<Compilation<BTreeMap<String, FunctionImpact>>, CheckedCompilationError> {
    *diagnostic = None;
    let mut compiled = compile_pipeline_inner(
        bytes,
        target,
        CompilationLimits::ordinary_programs(),
        false,
        diagnostic,
        |_, parsed, module, checked| impact_functions(parsed, module, checked),
        workers,
        false,
    )
    .map_err(CheckedCompilationError::Source)?;
    compiled.program = compiled
        .program
        .admit(budget)
        .map_err(CheckedCompilationError::Link)?;
    Ok(compiled)
}

/// Where a function is declared: its file, 0 for the main one, and an offset.
#[derive(Clone, Debug)]
pub struct FunctionPlace {
    pub name: Box<str>,
    pub file: usize,
    pub offset: usize,
}

/// One-shot CLI compilation; front-end graphs are released before SSA.
/// Resident and library users must use the ordinary compilation entry points.
pub fn compile_source_for_process_exit(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    diagnostic: &mut Option<CompilationDiagnostic>,
) -> Result<Compilation<()>, CheckedCompilationError> {
    compile_source_for_process_exit_with_workers(
        bytes,
        target,
        budget,
        diagnostic,
        std::thread::available_parallelism().unwrap_or(std::num::NonZeroUsize::MIN),
    )
}

/// One-shot CLI compilation with an explicit deterministic worker count.
pub fn compile_source_for_process_exit_with_workers(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    diagnostic: &mut Option<CompilationDiagnostic>,
    workers: std::num::NonZeroUsize,
) -> Result<Compilation<()>, CheckedCompilationError> {
    compile_modules_for_process_exit_with_workers(bytes, &[], target, budget, diagnostic, workers)
}

/// The same one-shot compilation for a program split across listed modules.
/// All files together share the single-file source limits.
pub fn compile_modules_for_process_exit_with_workers(
    bytes: &[u8],
    modules: &[ModuleSource<'_>],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    diagnostic: &mut Option<CompilationDiagnostic>,
    workers: std::num::NonZeroUsize,
) -> Result<Compilation<()>, CheckedCompilationError> {
    let limits = CompilationLimits::ordinary_programs();
    compile_modules(bytes, modules, target, limits, budget, diagnostic, workers)
}

/// The compilation behind `anvl check`. It covers every function, so a problem
/// in one that `main` does not reach yet shows before anything calls it.
pub fn compile_modules_for_check_with_workers(
    bytes: &[u8],
    modules: &[ModuleSource<'_>],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    diagnostic: &mut Option<CompilationDiagnostic>,
    workers: std::num::NonZeroUsize,
) -> Result<Compilation<()>, CheckedCompilationError> {
    let limits = CompilationLimits::whole_programs();
    compile_modules(bytes, modules, target, limits, budget, diagnostic, workers)
}

fn compile_modules(
    bytes: &[u8],
    modules: &[ModuleSource<'_>],
    target: TargetPointerWidth,
    limits: CompilationLimits,
    budget: &mut anvl_semantic::AdmissionBudget,
    diagnostic: &mut Option<CompilationDiagnostic>,
    workers: std::num::NonZeroUsize,
) -> Result<Compilation<()>, CheckedCompilationError> {
    *diagnostic = None;
    let mut compiled = compile_pipeline_inner(
        bytes,
        target,
        limits,
        modules,
        diagnostic,
        |_, _, _, _| Ok(()),
        workers,
        false,
    )
    .map_err(CheckedCompilationError::Source)?;
    let mut timer = CompileTimer::new();
    compiled.program = compiled
        .program
        .admit(budget)
        .map_err(CheckedCompilationError::Link)?;
    timer.finish("admission");
    Ok(compiled)
}

/// One-shot native compilation retains source offsets, not the front-end graph.
pub fn compile_source_for_native_with_workers(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    diagnostic: &mut Option<CompilationDiagnostic>,
    workers: std::num::NonZeroUsize,
) -> Result<Compilation<()>, CheckedCompilationError> {
    compile_modules_for_native_with_workers(bytes, &[], target, budget, diagnostic, workers)
}

/// Native compilation for listed modules. Debug lines name one file, so
/// `source_locations` stays empty when any module is supplied.
pub fn compile_modules_for_native_with_workers(
    bytes: &[u8],
    modules: &[ModuleSource<'_>],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    diagnostic: &mut Option<CompilationDiagnostic>,
    workers: std::num::NonZeroUsize,
) -> Result<Compilation<()>, CheckedCompilationError> {
    *diagnostic = None;
    let mut compiled = compile_pipeline_inner(
        bytes,
        target,
        CompilationLimits::ordinary_programs(),
        modules,
        diagnostic,
        |_, _, _, _| Ok(()),
        workers,
        true,
    )
    .map_err(CheckedCompilationError::Source)?;
    let mut timer = CompileTimer::new();
    compiled.program = compiled
        .program
        .admit(budget)
        .map_err(CheckedCompilationError::Link)?;
    timer.finish("admission");
    Ok(compiled)
}

/// Finite compilation limits. Runtime and admission limits remain separate.
/// Explicit diagnostic overrides are not a production capacity guarantee.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompilationLimits {
    pub max_source_bytes: usize,
    pub max_declarations: usize,
    /// Aggregate resolver inputs, including module identities and trusted catalog.
    pub max_resolution_input_bytes: usize,
    pub type_check: TypeLimits,
    pub semantic: SemanticLimits,
    pub elaboration: ElaborationLimits,
    pub ssa: SsaLimits,
}

impl Default for CompilationLimits {
    fn default() -> Self {
        Self {
            max_source_bytes: 65_536,
            max_declarations: 64,
            max_resolution_input_bytes: 65_536,
            type_check: TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 65_536)
                .expect("valid built-in type-checking limits"),
            semantic: default_semantic_limits().expect("valid built-in semantic limits"),
            elaboration: ElaborationLimits::new(64, 1024, 128),
            ssa: SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65_536, 4096, 128)
                .expect("valid built-in SSA limits"),
        }
    }
}

impl CompilationLimits {
    /// The original 4,096-declaration CLI profile, retained for restricted use.
    pub fn restricted_programs() -> Self {
        Self::program_profile(1)
    }

    /// Finite CLI capacity: 16,384 declarations with matching stage headroom.
    pub fn ordinary_programs() -> Self {
        Self::program_profile(4)
    }

    /// The same capacity for `anvl check`, which builds every function.
    pub fn whole_programs() -> Self {
        let mut limits = Self::ordinary_programs();
        limits.elaboration = limits.elaboration.with_every_function();
        limits
    }

    fn program_profile(scale: usize) -> Self {
        Self {
            max_source_bytes: 4_194_304,
            max_declarations: 4096 * scale,
            max_resolution_input_bytes: 4_194_304 + 65_536,
            type_check: TypeLimits::new(
                256,
                10_000_000 * scale,
                65_536 * scale,
                262_144 * scale,
                128,
                262_144 * scale,
                67_108_864 * scale,
            )
            .expect("valid program-profile type limits"),
            semantic: SemanticLimits::new(
                4096 * scale,
                262_144 * scale,
                1_048_576 * scale,
                16_777_216 * scale,
                524_288 * scale,
                2_097_152 * scale,
                4096 * scale,
                1_048_576 * scale,
                67_108_864 * scale,
                67_108_864 * scale,
                256,
                128,
                262_144 * scale,
                134_217_728 * scale,
            )
            .expect("valid program-profile semantic limits"),
            elaboration: ElaborationLimits::new(4096 * scale, 262_144 * scale, 256),
            ssa: SsaLimits::new(
                65_536 * scale,
                65_536 * scale,
                262_144 * scale,
                524_288 * scale,
                262_144 * scale,
                1_048_576 * scale,
                1_048_576 * scale,
                16_777_216 * scale,
                524_288 * scale,
                128,
            )
            .expect("valid program-profile SSA limits"),
        }
    }
}

/// Compile and admit the original source with explicit stage limits.
pub fn compile_source_with_admission_and_compilation_limits(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    limits: CompilationLimits,
) -> Result<Compilation, CheckedCompilationError> {
    let mut compiled = compile_source_with_compilation_limits(bytes, target, limits)
        .map_err(CheckedCompilationError::Source)?;
    let mut timer = CompileTimer::new();
    compiled.program = compiled
        .program
        .admit(budget)
        .map_err(CheckedCompilationError::Link)?;
    timer.finish("admission");
    Ok(compiled)
}

#[derive(Debug)]
pub enum CheckedCompilationError {
    Source(String),
    Link(anvl_ssa::LoweringError),
}

/// `FILE:LINE:COLUMN` of the first source text at or after an offset.
pub fn source_position(path: &std::path::Path, bytes: &[u8], offset: usize) -> String {
    let offset = bytes
        .get(offset..)
        .map_or(offset, |tail| offset + blanks_and_comments(tail));
    let position = SourceText::new(bytes.to_vec())
        .position(offset)
        .map(|position| position.human())
        .unwrap_or(anvl_syntax::HumanPosition { line: 1, column: 1 });
    format!("{}:{}:{}", path.display(), position.line, position.column)
}

/// How many bytes of blanks and complete comments come first. A syntax node
/// starts with those before it, but a reader looks for the code.
fn blanks_and_comments(text: &[u8]) -> usize {
    let mut at = 0;
    loop {
        let rest = &text[at..];
        let Some(blank) = rest.iter().position(|byte| !byte.is_ascii_whitespace()) else {
            return at;
        };
        let rest = &rest[blank..];
        at += blank;
        if rest.starts_with(b"//") {
            let line = rest.iter().position(|byte| matches!(byte, b'\n' | b'\r'));
            at += line.unwrap_or(rest.len());
            continue;
        }
        if !rest.starts_with(b"/*") {
            return at;
        }
        // Block comments nest.
        let (mut depth, mut next) = (0_usize, 0);
        loop {
            match rest.get(next..next + 2) {
                None => return at,
                Some(b"/*") => (depth, next) = (depth + 1, next + 2),
                Some(b"*/") => (depth, next) = (depth - 1, next + 2),
                Some(_) => next += 1,
            }
            if depth == 0 {
                break;
            }
        }
        at += next;
    }
}

impl CheckedCompilationError {
    /// What `anvl check` and the browser compiler print. An error without a
    /// diagnostic has no location, so its debug text is all there is.
    pub fn report(
        &self,
        diagnostic: Option<&CompilationDiagnostic>,
        path: &std::path::Path,
        bytes: &[u8],
    ) -> String {
        diagnostic.map_or_else(
            || format!("source admission failed: {self:?}"),
            |issue| {
                format!(
                    "source admission failed: {}: {}: {}",
                    source_position(path, bytes, issue.offset),
                    issue.code,
                    issue.message
                )
            },
        )
    }
}

/// Produced only by the source-owned reference adapter, not caller observations.
/// Attests this adapter's execution path, not external IO or general graph admission.
#[derive(Debug)]
pub struct SourceReferenceOutput {
    output: anvl_runtime::StructurallyValidatedOutput,
    context: std::sync::Arc<anvl_semantic::CheckedNominalContext>,
    entry: DigestDescriptor,
    target: TargetPointerWidth,
}

impl SourceReferenceOutput {
    pub fn output(&self) -> &anvl_runtime::StructurallyValidatedOutput {
        &self.output
    }
    pub fn context(&self) -> &std::sync::Arc<anvl_semantic::CheckedNominalContext> {
        &self.context
    }
    pub fn entry(&self) -> &DigestDescriptor {
        &self.entry
    }
    pub fn target(&self) -> TargetPointerWidth {
        self.target
    }
    /// Discard this adapter's origin wrapper while retaining all output evidence.
    pub fn into_output(self) -> anvl_runtime::StructurallyValidatedOutput {
        self.output
    }
}

#[derive(Debug)]
// Keep the already-produced observation by value; boxing this failure adds allocation.
#[allow(clippy::large_enum_variant)]
pub enum SourceExecutionError {
    Compilation(CheckedCompilationError),
    Input(anvl_runtime::TypedInputError),
    Binding(anvl_semantic::AdmissionError),
    Output(anvl_runtime::OutputValidationFailure),
}

/// An immutable source-owned graph and program for running multiple inputs.
/// Keep both private so callers cannot substitute a different graph or signature.
pub struct PreparedSourceReference {
    graph: anvl_runtime::ExecutableGraph,
    program: anvl_ssa::VerifiedProgram,
}

impl PreparedSourceReference {
    pub fn compile(
        bytes: &[u8],
        target: TargetPointerWidth,
        limits: CompilationLimits,
    ) -> Result<Self, CheckedCompilationError> {
        let compiled = compile_source_with_compilation_limits(bytes, target, limits)
            .map_err(CheckedCompilationError::Source)?;
        Ok(Self {
            graph: compiled.graph,
            program: compiled.program,
        })
    }

    /// Each execution re-admits the program and inputs on one budget. No
    /// machine state, typed inputs or output validation carry between calls.
    #[allow(clippy::result_large_err)]
    pub fn execute(
        &self,
        arguments: Vec<anvl_runtime::RuntimeValue>,
        limits: anvl_runtime::MachineLimits,
        admission: &mut anvl_semantic::AdmissionBudget,
        output_budget: &mut anvl_semantic::AdmissionBudget,
    ) -> Result<SourceReferenceOutput, SourceExecutionError> {
        let program = self
            .program
            .clone()
            .admit(admission)
            .map_err(CheckedCompilationError::Link)
            .map_err(SourceExecutionError::Compilation)?;
        execute_admitted_reference(
            &self.graph,
            &program,
            arguments,
            limits,
            admission,
            output_budget,
        )
    }
}

/// Fresh source compilation owns the graph/program pair until execution ends.
/// Inputs are untyped host data, validated against this compilation's signature;
/// this is not typed-value reuse. No host or allocation transcripts are supplied.
#[allow(clippy::result_large_err)]
pub fn execute_source_reference(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<anvl_runtime::RuntimeValue>,
    limits: anvl_runtime::MachineLimits,
    admission: &mut anvl_semantic::AdmissionBudget,
    output_budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<SourceReferenceOutput, SourceExecutionError> {
    execute_source_reference_with_limits(
        bytes,
        target,
        arguments,
        limits,
        admission,
        output_budget,
        default_semantic_limits().map_err(|error| {
            SourceExecutionError::Compilation(CheckedCompilationError::Source(error))
        })?,
    )
}

/// Source-owned execution with explicit finite semantic compilation limits.
/// Runtime and input/output admission budgets remain separate and unchanged.
#[allow(clippy::result_large_err)]
pub fn execute_source_reference_with_limits(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<anvl_runtime::RuntimeValue>,
    limits: anvl_runtime::MachineLimits,
    admission: &mut anvl_semantic::AdmissionBudget,
    output_budget: &mut anvl_semantic::AdmissionBudget,
    semantic_limits: SemanticLimits,
) -> Result<SourceReferenceOutput, SourceExecutionError> {
    execute_source_reference_with_compilation_limits(
        bytes,
        target,
        arguments,
        limits,
        admission,
        output_budget,
        CompilationLimits {
            semantic: semantic_limits,
            ..CompilationLimits::default()
        },
    )
}

/// Source-owned execution with explicit compilation limits. The adapter still
/// owns the checked context; runtime and input/output admission are unchanged.
#[allow(clippy::result_large_err)]
pub fn execute_source_reference_with_compilation_limits(
    bytes: &[u8],
    target: TargetPointerWidth,
    arguments: Vec<anvl_runtime::RuntimeValue>,
    limits: anvl_runtime::MachineLimits,
    admission: &mut anvl_semantic::AdmissionBudget,
    output_budget: &mut anvl_semantic::AdmissionBudget,
    compilation_limits: CompilationLimits,
) -> Result<SourceReferenceOutput, SourceExecutionError> {
    let compiled = compile_source_with_admission_and_compilation_limits(
        bytes,
        target,
        admission,
        compilation_limits,
    )
    .map_err(SourceExecutionError::Compilation)?;
    execute_admitted_reference(
        &compiled.graph,
        &compiled.program,
        arguments,
        limits,
        admission,
        output_budget,
    )
}

#[allow(clippy::result_large_err)]
fn execute_admitted_reference(
    graph: &anvl_runtime::ExecutableGraph,
    program: &anvl_ssa::VerifiedProgram,
    arguments: Vec<anvl_runtime::RuntimeValue>,
    limits: anvl_runtime::MachineLimits,
    admission: &mut anvl_semantic::AdmissionBudget,
    output_budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<SourceReferenceOutput, SourceExecutionError> {
    use anvl_runtime::{Interpreter, MachineInput, TypedInputError, ValidatedValue};
    use anvl_semantic::AdmissionError;
    let target = program.target_pointer_width();
    let context = program
        .nominal_context()
        .ok_or(SourceExecutionError::Binding(
            AdmissionError::ContextMismatch,
        ))?;
    let entry = program.entry().clone();
    let Some(CanonicalType::Function { parameters, .. }) = context.function_type(&entry) else {
        return Err(SourceExecutionError::Binding(
            AdmissionError::ContextMismatch,
        ));
    };
    let input_error = |error| SourceExecutionError::Input(TypedInputError::Admission(error));
    if arguments.len() != parameters.len() {
        return Err(input_error(AdmissionError::TypeMismatch));
    }
    let mut values = Vec::new();
    for (value, parameter) in arguments.into_iter().zip(parameters) {
        // Charge/validate the borrowed type before copying its bounded metadata.
        context
            .validate_closed_type(&parameter.ty, u16::from(target.bits()), admission)
            .map_err(input_error)?;
        let value = ValidatedValue::from_untyped(
            value,
            parameter.ty.clone(),
            context.clone(),
            target,
            admission,
        )
        .map_err(input_error)?;
        admission.charge(1, false).map_err(input_error)?;
        values.push(value);
    }
    let input = MachineInput::from_typed(
        values,
        [],
        [],
        limits,
        context.clone(),
        &entry,
        target,
        admission,
    )
    .map_err(SourceExecutionError::Input)?;
    let observation = Interpreter::new_with_admitted_input(graph, input)
        .map_err(SourceExecutionError::Binding)?
        .run()
        .into_semantic_observation();
    let output = observation
        .validate_structure(context.clone(), &entry, target, output_budget)
        .map_err(SourceExecutionError::Output)?;
    Ok(SourceReferenceOutput {
        output,
        context,
        entry,
        target,
    })
}

/// Explicit-budget source admission. No execution input is admitted here.
pub fn compile_source_with_admission(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<Compilation, CheckedCompilationError> {
    compile_source_with_admission_and_limits(
        bytes,
        target,
        budget,
        default_semantic_limits().map_err(CheckedCompilationError::Source)?,
    )
}

/// Explicit semantic compilation limits and separate nominal admission budget.
pub fn compile_source_with_admission_and_limits(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut anvl_semantic::AdmissionBudget,
    semantic_limits: SemanticLimits,
) -> Result<Compilation, CheckedCompilationError> {
    compile_source_with_admission_and_compilation_limits(
        bytes,
        target,
        budget,
        CompilationLimits {
            semantic: semantic_limits,
            ..CompilationLimits::default()
        },
    )
}

pub fn compile_source(bytes: &[u8], target: TargetPointerWidth) -> Result<Compilation, String> {
    compile_source_with_limits(bytes, target, default_semantic_limits()?)
}

/// Experimental trusted profile; compilation is not a live host grant.
pub fn compile_log_stream_source(
    bytes: &[u8],
    target: TargetPointerWidth,
    limits: CompilationLimits,
) -> Result<Compilation, String> {
    compile_pipeline(bytes, target, limits, true, &mut None)
}

pub(super) const SHARED: &[u8] =
    include_bytes!("../../../examples/log-analysis/shared/shared.anvl");

/// Private fixed-source log profile. The caller supplies only pkg:cli/main.
#[doc(hidden)]
pub fn compile_log_stream_source_with_shared(
    bytes: &[u8],
    target: TargetPointerWidth,
    limits: CompilationLimits,
) -> Result<Compilation, String> {
    compile_pipeline(
        bytes,
        target,
        limits,
        SourceMode::LogStreamWithShared,
        &mut None,
    )
}

/// Only the two fixed, reviewed worker controllers may request a stream trace.
/// The resolver authenticates the trusted type source and operation catalog.
#[cfg(feature = "cli")]
#[doc(hidden)]
pub fn compile_native_stream_source_with_shared(
    app: &str,
    bytes: &[u8],
) -> Result<Compilation, String> {
    fn matches_pin(bytes: &[u8], expected: &str) -> bool {
        use std::fmt::Write;
        let mut hash = anvl_semantic::BootstrapSha256::default();
        hash.update(bytes);
        let mut hex = String::with_capacity(64);
        for byte in hash.finish() {
            write!(hex, "{byte:02x}").unwrap();
        }
        hex == expected
    }
    let expected = match (app, bytes.len()) {
        ("csv", 17866) => "16e3d9d12f1ffc44224fb33829ac9d1054d8a1912a849cce771720627db3f591",
        ("log", 70254) => "c67455092808205f08eaa5bf00007c92af21d1310fe755e3ccd1929b9ee8a7bf",
        _ => return Err("unknown native stream source".into()),
    };
    if !matches_pin(bytes, expected)
        || !matches_pin(
            SHARED,
            "a5c5f558503a1fa024cfcc448cf0386f2a8eee43061e88c31f5cb531cb6fee5f",
        )
    {
        return Err("unknown native stream source".into());
    }
    let limits = CompilationLimits {
        max_source_bytes: 131_072,
        max_declarations: 128,
        max_resolution_input_bytes: 131_072,
        type_check: TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 262_144).unwrap(),
        semantic: SemanticLimits::new(
            128, 8192, 8192, 131_072, 8192, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512,
            524_288,
        )
        .unwrap(),
        elaboration: ElaborationLimits::new(64, 8192, 128),
        ..CompilationLimits::default()
    };
    compile_pipeline(
        bytes,
        TargetPointerWidth::W64,
        limits,
        SourceMode::NativeStream,
        &mut None,
    )
}

fn default_semantic_limits() -> Result<SemanticLimits, String> {
    SemanticLimits::new(
        64, 512, 2048, 65_536, 512, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512, 524_288,
    )
    .map_err(debug)
}

/// Compile original source with explicit finite semantic limits. Other stages'
/// limits are unchanged; this is not a resource policy or capacity guarantee.
pub fn compile_source_with_limits(
    bytes: &[u8],
    target: TargetPointerWidth,
    semantic_limits: SemanticLimits,
) -> Result<Compilation, String> {
    compile_source_with_compilation_limits(
        bytes,
        target,
        CompilationLimits {
            semantic: semantic_limits,
            ..CompilationLimits::default()
        },
    )
}

/// The shared source pipeline with explicit finite stage limits.
/// Larger diagnostic profiles still need separate qualification.
pub fn compile_source_with_compilation_limits(
    bytes: &[u8],
    target: TargetPointerWidth,
    limits: CompilationLimits,
) -> Result<Compilation, String> {
    compile_pipeline(bytes, target, limits, false, &mut None)
}

/// Reuse first-pass type and ownership facts and context-independent SSA proofs.
/// Each compilation still resolves, finalizes effects, lowers and links anew.
/// As with `compile_source_with_compilation_limits`, admit before execution.
pub struct ResidentCompiler {
    bodies: anvl_type::BodyCache,
    stats: anvl_type::BodyStats,
    ssa: anvl_ssa::VerificationCache,
    ssa_stats: anvl_ssa::VerificationStats,
}

impl ResidentCompiler {
    /// With verification enabled every hit is compared with a fresh check.
    pub fn new(verify: bool) -> Self {
        Self {
            bodies: anvl_type::BodyCache::new(verify),
            stats: Default::default(),
            ssa: anvl_ssa::VerificationCache::new(verify),
            ssa_stats: Default::default(),
        }
    }

    pub fn stats(&self) -> anvl_type::BodyStats {
        self.stats
    }

    pub fn ssa_stats(&self) -> anvl_ssa::VerificationStats {
        self.ssa_stats
    }

    pub fn compile(
        &mut self,
        bytes: &[u8],
        target: TargetPointerWidth,
        limits: CompilationLimits,
        diagnostic: &mut Option<CompilationDiagnostic>,
    ) -> Result<Compilation, String> {
        *diagnostic = None;
        self.stats = Default::default();
        self.ssa_stats = Default::default();
        compile_pipeline(
            bytes,
            target,
            limits,
            SourceMode::Resident(self),
            diagnostic,
        )
    }

    /// A CLI session needs the verified program for admission, but not the build
    /// graph once its elaboration metadata has been extracted.
    #[cfg(feature = "cli")]
    #[doc(hidden)]
    pub fn compile_for_session_with_workers(
        &mut self,
        bytes: &[u8],
        target: TargetPointerWidth,
        limits: CompilationLimits,
        diagnostic: &mut Option<CompilationDiagnostic>,
        workers: std::num::NonZeroUsize,
        capture_sources: bool,
    ) -> Result<Compilation<()>, String> {
        *diagnostic = None;
        self.stats = Default::default();
        self.ssa_stats = Default::default();
        compile_pipeline_inner(
            bytes,
            target,
            limits,
            SourceMode::Resident(self),
            diagnostic,
            |_, _, _, _| Ok(()),
            workers,
            capture_sources,
        )
    }
}

fn parse_source(
    bytes: &[u8],
    max_source_bytes: usize,
    diagnostic: &mut Option<CompilationDiagnostic>,
) -> Result<anvl_syntax::Parsed, String> {
    if bytes.len() > max_source_bytes {
        return Err(format!("source exceeds {max_source_bytes} bytes"));
    }
    let source = SourceText::new(bytes.to_vec());
    let lexed = lex(&source, LexLimits::new(max_source_bytes)).map_err(debug)?;
    let syntax_elements = max_source_bytes.max(100_000);
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            syntax_elements,
            syntax_elements,
            256,
            TreeLimits::new(max_source_bytes, syntax_elements, 256),
        ),
    )
    .map_err(|error| {
        use anvl_syntax::{ParseError, TreeError, TreeLimit::OpenNodeDepth};
        if error == ParseError::Tree(TreeError::LimitExceeded(OpenNodeDepth)) {
            *diagnostic = Some(CompilationDiagnostic {
                message: "The code nests too deeply for the compiler here. Give an inner part its own `let` or function.".into(),
                ..source_diagnostic("CLI0001", deepest_bracket(&lexed))
            });
        }
        debug(error)
    })?;
    if !parsed.is_build_accepted() {
        if let Some(issue) = source
            .diagnostics()
            .iter()
            .chain(lexed.diagnostics())
            .find(|issue| issue.severity == anvl_syntax::Severity::Error)
        {
            *diagnostic = Some(source_diagnostic(issue.code, issue.span.start));
        } else if let Some(issue) = parsed.diagnostics().first() {
            let mut report = source_diagnostic(issue.code, issue.span.start);
            if let Some(expected) = issue.expected {
                report.message = format!("Expected {}.", expected.as_str());
                // Other languages put a list here.
                if expected == anvl_spec::TokenKind::DotDot {
                    report.message =
                        "Expected `..`. A `for` loop counts over a range, such as `0..n`.".into();
                }
            }
            *diagnostic = Some(report);
        }
        if diagnostic.is_none() {
            let mut pending = vec![parsed.root().view()];
            let mut hole = None;
            while let Some(node) = pending.pop() {
                if matches!(
                    node.kind(),
                    anvl_syntax::NodeKind::Syntax(anvl_spec::SyntaxKind::TypedHole)
                ) {
                    hole = Some(hole.map_or(node.text_range().start, |previous: usize| {
                        previous.min(node.text_range().start)
                    }));
                }
                pending.extend(node.children());
            }
            if let Some(offset) = hole {
                *diagnostic = Some(source_diagnostic("A7001", offset));
            }
        }
        return Err(format!("source rejected: {:?}", parsed.diagnostics()));
    }
    Ok(parsed)
}

/// Where the most brackets are open at once.
fn deepest_bracket(lexed: &anvl_syntax::Lexed) -> usize {
    use anvl_spec::TokenKind as T;
    let (mut depth, mut deepest, mut offset) = (0_usize, 0, 0);
    for item in lexed.items() {
        match item.kind {
            anvl_syntax::LexicalKind::Token(T::LeftParen | T::LeftBracket | T::LeftBrace) => {
                depth += 1;
                if depth > deepest {
                    (deepest, offset) = (depth, item.span.start);
                }
            }
            anvl_syntax::LexicalKind::Token(T::RightParen | T::RightBracket | T::RightBrace) => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
    }
    offset
}

// Reuse is confined to ordinary single-module inputs. A trusted multi-module
// log stream cannot carry a cache, even accidentally.
enum SourceMode<'a> {
    Standalone,
    Modules(&'a [ModuleSource<'a>]),
    LogStream,
    LogStreamWithShared,
    #[cfg(feature = "cli")]
    NativeStream,
    Resident(&'a mut ResidentCompiler),
}

impl From<bool> for SourceMode<'_> {
    fn from(log_stream: bool) -> Self {
        if log_stream {
            Self::LogStream
        } else {
            Self::Standalone
        }
    }
}

impl<'a> From<&'a [ModuleSource<'a>]> for SourceMode<'a> {
    fn from(modules: &'a [ModuleSource<'a>]) -> Self {
        if modules.is_empty() {
            Self::Standalone
        } else {
            Self::Modules(modules)
        }
    }
}

fn compile_pipeline<'a>(
    bytes: &[u8],
    target: TargetPointerWidth,
    limits: CompilationLimits,
    log_stream: impl Into<SourceMode<'a>>,
    diagnostic: &mut Option<CompilationDiagnostic>,
) -> Result<Compilation, String> {
    compile_pipeline_inner(
        bytes,
        target,
        limits,
        log_stream,
        diagnostic,
        |graph, _, _, _| Ok(graph),
        std::num::NonZeroUsize::MIN,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn compile_pipeline_inner<'a, S>(
    bytes: &[u8],
    target: TargetPointerWidth,
    limits: CompilationLimits,
    mode: impl Into<SourceMode<'a>>,
    diagnostic: &mut Option<CompilationDiagnostic>,
    retain_semantic: impl FnOnce(
        anvl_semantic::BuildGraph,
        &anvl_syntax::Parsed,
        &anvl_resolve::ResolvedModule,
        &anvl_type::CheckedGraph,
    ) -> Result<S, String>,
    workers: std::num::NonZeroUsize,
    capture_sources: bool,
) -> Result<Compilation<S>, String> {
    let mut mode = mode.into();
    let with_shared = matches!(mode, SourceMode::LogStreamWithShared);
    #[cfg(feature = "cli")]
    let with_shared = with_shared || matches!(mode, SourceMode::NativeStream);
    let log_stream = with_shared || matches!(mode, SourceMode::LogStream);
    if with_shared
        && bytes
            .len()
            .checked_add(SHARED.len())
            .is_none_or(|n| n > limits.max_source_bytes)
    {
        return Err(format!(
            "main and shared exceed {} source bytes",
            limits.max_source_bytes
        ));
    }
    let modules = match &mode {
        SourceMode::Modules(modules) => *modules,
        _ => &[],
    };
    if !modules.is_empty()
        && modules
            .iter()
            .try_fold(bytes.len(), |total, module| {
                total.checked_add(module.bytes.len())
            })
            .is_none_or(|total| total > limits.max_source_bytes)
    {
        return Err(format!(
            "source files exceed {} bytes in total",
            limits.max_source_bytes
        ));
    }
    let mut timer = CompileTimer::new();
    let parsed = parse_source(bytes, limits.max_source_bytes, diagnostic)?;
    let mut parsed_modules = Vec::with_capacity(modules.len());
    for (index, module) in modules.iter().enumerate() {
        parsed_modules.push(
            parse_source(module.bytes, limits.max_source_bytes, diagnostic).inspect_err(|_| {
                if let Some(issue) = diagnostic {
                    issue.file = index + 1;
                }
            })?,
        );
    }
    timer.finish("parse");
    // Resolver and checker facts name a module. Reports need the caller's file.
    let file_of = |path: &str| {
        modules
            .iter()
            .position(|module| module.path == path)
            .map_or(0, |index| index + 1)
    };
    let syntax_of = |file: usize| match file {
        0 => &parsed,
        _ => &parsed_modules[file - 1],
    };
    let unlisted_module = |file: usize, offset: usize| {
        imported_module_path(syntax_of(file), offset)
            .filter(|path| {
                path.as_ref() != "main" && modules.iter().all(|m| m.path != path.as_ref())
            })
            .map(|path| {
                format!(
                    "Module `{path}` was not supplied. Add --module {path}=FILE to check or run."
                )
            })
    };
    let diagnostic_offset = |code: &str, file: usize, offset: usize| {
        if code != "N2002" {
            return offset;
        }
        syntax_of(file)
            .root()
            .tokens()
            .find(|token| {
                token.text_range().start >= offset
                    && matches!(token.leaf_kind(), anvl_syntax::LeafKind::Token(_))
            })
            .map_or(offset, |token| token.text_range().start)
    };
    let input = ModuleInput::new("pkg:cli", "main", &parsed);
    const TYPES: &[u8] = include_bytes!("../../../examples/log-analysis/log-stream-0.1/types.anvl");
    const CATALOG: &[u8] =
        include_bytes!("../../../examples/log-analysis/log-stream-0.1/bindings.json");
    let library = log_stream
        .then(|| parse_source(TYPES, limits.max_source_bytes, &mut None))
        .transpose()?;
    let shared = with_shared
        .then(|| parse_source(SHARED, limits.max_source_bytes, &mut None))
        .transpose()?;
    let mut inputs = vec![input];
    if let Some(shared) = &shared {
        inputs.push(ModuleInput::new("pkg:cli", "shared", shared));
    }
    for (module, parsed) in modules.iter().zip(&parsed_modules) {
        inputs.push(ModuleInput::new("pkg:cli", module.path, parsed));
    }
    let trusted = library
        .as_ref()
        .map(|_| TrustedLogStream::authenticate(TYPES, CATALOG))
        .transpose()
        .map_err(debug)?;
    let resolved = if let Some(library) = &library {
        let trusted = trusted.as_ref().expect("authenticated library profile");
        inputs.push(ModuleInput::new(
            "pkg:anvl-log-stream-0.1",
            "log_stream",
            library,
        ));
        resolve_graph_with_log_stream(
            &inputs,
            ResolveLimits::new(
                if with_shared { 3 } else { 2 },
                limits.max_declarations,
                64,
                100_000,
                64,
                limits.max_resolution_input_bytes,
            ),
            trusted,
        )
    } else {
        resolve_graph(
            &inputs,
            ResolveLimits::new(
                if modules.is_empty() {
                    1
                } else {
                    MAX_PROGRAM_FILES
                },
                limits.max_declarations,
                if modules.is_empty() {
                    0
                } else {
                    MAX_PROGRAM_IMPORTS
                },
                100_000,
                64,
                limits.max_resolution_input_bytes,
            ),
        )
    }
    .map_err(|error| {
        if matches!(
            error,
            anvl_resolve::ResolveError::LimitExceeded(anvl_resolve::ResolveLimit::Declarations)
        ) {
            *diagnostic = Some(CompilationDiagnostic {
                code: "CLI0001",
                file: 0,
                offset: 0,
                message: format!(
                    "Source exceeds the limit of {} declarations.",
                    limits.max_declarations
                ),
            });
        } else if matches!(mode, SourceMode::Standalone)
            && matches!(
                error,
                anvl_resolve::ResolveError::LimitExceeded(anvl_resolve::ResolveLimit::Imports)
            )
            && let Some(token) = parsed.root().tokens().find(|token| {
                token.leaf_kind() == anvl_syntax::LeafKind::Token(anvl_spec::TokenKind::KwUse)
            })
        {
            let offset = token.text_range().start;
            *diagnostic = Some(CompilationDiagnostic {
                code: "CLI0001",
                file: 0,
                offset,
                message: unlisted_module(0, offset).unwrap_or_else(|| {
                    "An import must name a module, as in use module::name.".into()
                }),
            });
        }
        debug(error)
    })?;
    timer.finish("resolve");
    if !resolved.is_build_accepted() {
        if let Some(issue) = resolved
            .diagnostics()
            .iter()
            .find(|issue| issue.severity() == anvl_resolve::Severity::Error)
        {
            let file = file_of(issue.module_path());
            let offset = diagnostic_offset(issue.code(), file, issue.span().start);
            let mut report = source_diagnostic(issue.code(), offset);
            report.file = file;
            if issue.code() == "N2001"
                && let Some(message) = unlisted_module(file, offset)
            {
                report.message = message;
            }
            *diagnostic = Some(report);
        }
        return Err("source name resolution rejected the program".into());
    }

    let const_config = ConstConfig::core0(u16::from(target.bits())).map_err(debug)?;
    let checked = if let SourceMode::Resident(compiler) = &mut mode {
        let result =
            compiler
                .bodies
                .check(input, &resolved, limits.type_check, const_config, workers);
        compiler.stats = compiler.bodies.stats();
        result
    } else {
        check_modules_with_workers(
            &inputs,
            &resolved,
            limits.type_check,
            CheckMode::Build,
            const_config,
            PatternConfig::core0(),
            workers,
        )
    }
    .map_err(debug)?;
    timer.finish("type check");
    if !checked.is_build_accepted() {
        if let Some(issue) = checked.diagnostics().first() {
            let (file, offset) = source_label(issue.expression())
                .map(|(path, offset)| (file_of(path), offset))
                .or_else(|| {
                    resolved.modules().iter().find_map(|module| {
                        module
                            .symbols()
                            .iter()
                            .find(|symbol| {
                                symbol.id() == issue.expression()
                                    || Some(symbol.id()) == issue.declaration()
                            })
                            .map(|symbol| (file_of(module.module_path()), symbol.span().start))
                    })
                })
                .unwrap_or((0, 0));
            let mut report =
                source_diagnostic(issue.code(), diagnostic_offset(issue.code(), file, offset));
            report.file = file;
            if let Some(name) = issue.suggested_name() {
                report
                    .message
                    .push_str(&format!(" Choose a distinct name, for example `{name}`."));
            }
            if issue.reason() == Some("use_trunc_from_round_from_floor_from_or_ceil_from") {
                report.message = "float-to-integer conversion requires trunc_from, round_from, floor_from, or ceil_from".into();
            }
            if let Some(message) = match issue.reason() {
                Some("private_field") => {
                    Some("This field is private to the file that declares its struct.")
                }
                Some("private_field_build") => Some(
                    "This struct has a private field, so only the file that declares it can build one.",
                ),
                Some("private_field_rest") => {
                    Some("This struct has a private field. End the pattern with `..` to skip it.")
                }
                Some("type_parts") => Some(TYPE_TOO_LARGE),
                Some("range_of_integers") => {
                    Some("A `for` loop counts, so both ends of its range must be integers.")
                }
                Some("branch_value") => Some(
                    "A branch hands its value on, so it cannot end by only reading an owned value. Read it inside each branch, or move a whole variable with `take`.",
                ),
                Some("inout_not_given_back") => Some(
                    "An `inout` value was taken and has no new value here. Assign it one before this function returns.",
                ),
                _ => None,
            } {
                report.message = message.into();
            }
            if let Some(conflict) = issue.access_conflict() {
                // Both places start at one variable. Show only that, because a field
                // inside a pattern may have no name.
                let place = conflict.prior_place();
                let root = place.split(['.', '[']).next().unwrap_or(place);
                report.message = if conflict.prior_mode() == "read" {
                    format!(
                        "`{root}` is still being read here, so it cannot be changed, taken or passed as `inout` yet."
                    )
                } else {
                    format!(
                        "`{root}` is already passed as `inout` here, so nothing else can use it yet."
                    )
                };
            }
            if issue.reason() == Some("alias_cycle") {
                report.message = "Type alias cycle has no finite expansion.".into();
            } else if issue.reason() == Some("constant_requires_closed_type") {
                report.message = "A constant requires an explicit, closed type.".into();
            }
            if issue.code() == "T3020"
                && let Some(witness) = issue.pattern_witness()
            {
                report.message = format!(
                    "This match does not handle every possible value. Missing case: {witness}"
                );
            }
            *diagnostic = Some(report);
        }
        return Err(format!("program rejected: {:?}", checked.diagnostics()));
    }
    let semantic_context = hash_context()?;
    let semantic = materialize_checked_modules_with_workers(
        &inputs,
        &resolved,
        &checked,
        semantic_context,
        limits.semantic,
        u16::from(target.bits()),
        1,
        workers,
    )
    .map_err(debug)?;
    timer.finish("semantic graph");
    if timer.0.is_some() {
        eprintln!(
            "compile storage: {} expressions, {} operators, {} operations, {} semantic nodes, {} origins",
            checked.expressions().len(),
            checked.operators().len(),
            checked.operations().len(),
            semantic.nodes().len(),
            semantic.provenance().len()
        );
    }
    let module = resolved
        .module("pkg:cli", "main")
        .ok_or("missing application module")?;
    let entry = module
        .symbol("main")
        .ok_or("program must define fn main".to_owned())?
        .id();
    // Where to point when one function outgrows a limit after the source is gone.
    let function_places = resolved
        .modules()
        .iter()
        .flat_map(|module| {
            let file = file_of(module.module_path());
            let symbols = module.symbols().iter();
            symbols
                .filter(|symbol| symbol.kind() == anvl_resolve::DeclarationKind::Fn)
                .filter_map({
                    let semantic = &semantic;
                    move |symbol| {
                        let place = FunctionPlace {
                            name: symbol.name().into(),
                            file,
                            offset: symbol.span().start,
                        };
                        Some((semantic.subject(symbol.id())?.clone(), place))
                    }
                })
        })
        .collect::<BTreeMap<_, _>>();
    // Compute presentation/interface data while the arena is live, but defer
    // errors until after elaboration to preserve the pipeline's error priority.
    let source_metadata = (|| {
        let function_nodes = crate::function_nodes(&parsed.root().view());
        let mut contract_ranges = std::collections::BTreeSet::new();
        for symbol in module.symbols().iter().filter(|symbol| {
            symbol.is_public() && symbol.kind() == anvl_resolve::DeclarationKind::Fn
        }) {
            if let Some(function) = crate::function_node(&function_nodes, symbol.span().start) {
                for clause in crate::children(function, anvl_spec::SyntaxKind::ContractClause) {
                    if let Some(condition) =
                        crate::child(&clause, anvl_spec::SyntaxKind::ContractExpression)
                    {
                        let range = condition.text_range();
                        contract_ranges.insert((range.start, range.end));
                    }
                }
            }
        }
        let document = format!("{}:{}", input.package_id, input.module_path);
        let expression_hashes = semantic
            .nodes()
            .iter()
            .filter_map(|node| {
                let anvl_semantic::ProvenanceOrigin::Source(origin) =
                    semantic.provenance().get(node.provenance().get())?
                else {
                    return None;
                };
                let range = (origin.byte_start(), origin.byte_end());
                (origin.document() == document && contract_ranges.contains(&range))
                    .then(|| (range, node.content_hash()))
            })
            .collect::<BTreeMap<_, _>>();
        let nominal_context = semantic
            .nominal_context()
            .ok_or("missing interface nominal context")?;
        let interface_entries = module
            .symbols()
            .iter()
            .map(|symbol| {
                let ty = checked
                    .declaration(symbol.id())
                    .and_then(|decl| decl.ty())
                    .ok_or("missing interface type")?;
                let mut entry = anvl_semantic::SourceInterfaceEntry::new(
                    symbol.is_public(),
                    symbol.normalized_name(),
                    symbol.id(),
                    match symbol.kind() {
                        anvl_resolve::DeclarationKind::Fn => {
                            anvl_semantic::DeclarationKind::Function
                        }
                        anvl_resolve::DeclarationKind::Struct => {
                            anvl_semantic::DeclarationKind::Struct
                        }
                        anvl_resolve::DeclarationKind::Enum => anvl_semantic::DeclarationKind::Enum,
                        anvl_resolve::DeclarationKind::Const => {
                            anvl_semantic::DeclarationKind::Const
                        }
                        anvl_resolve::DeclarationKind::Type => anvl_semantic::DeclarationKind::Type,
                    },
                    symbol.generic_arity() as u32,
                    ty.clone(),
                );
                if symbol.is_public() && symbol.kind() == anvl_resolve::DeclarationKind::Const {
                    let constant = checked
                        .constant(symbol.id())
                        .ok_or("missing interface constant")?;
                    entry = entry.constant_value(
                        anvl_semantic::checked_constant_transcript(constant, limits.semantic)
                            .map_err(debug)?,
                    );
                }
                if symbol.is_public()
                    && matches!(
                        symbol.kind(),
                        anvl_resolve::DeclarationKind::Struct | anvl_resolve::DeclarationKind::Enum
                    )
                {
                    let declaration = nominal_context
                        .declaration(symbol.id())
                        .ok_or("missing interface nominal declaration")?;
                    entry = entry.public_shape(
                        anvl_semantic::checked_nominal_shape_transcript(
                            declaration,
                            limits.semantic,
                        )
                        .map_err(debug)?,
                    );
                }
                if symbol.is_public() && symbol.kind() == anvl_resolve::DeclarationKind::Fn {
                    let function = crate::function_node(&function_nodes, symbol.span().start)
                        .ok_or("missing interface function")?;
                    for clause in crate::children(function, anvl_spec::SyntaxKind::ContractClause) {
                        let fact = checked
                            .lowering_facts()
                            .contract(&anvl_type::source_expression_id(module, &clause))
                            .ok_or("missing interface contract")?;
                        let phase = match fact.phase() {
                            anvl_type::CheckedContractPhase::Requires => "requires",
                            anvl_type::CheckedContractPhase::Ensures => "ensures",
                        };
                        let condition =
                            crate::child(&clause, anvl_spec::SyntaxKind::ContractExpression)
                                .ok_or("missing interface condition")?;
                        let range = condition.text_range();
                        let hash = expression_hashes
                            .get(&(range.start, range.end))
                            .ok_or("missing interface contract hash")?;
                        entry =
                            entry.contract(format!("{phase}:{}", hash.qualified()).into_bytes());
                    }
                }
                Ok(entry)
            })
            .collect::<Result<Vec<_>, String>>()?;
        let interface =
            anvl_semantic::source_interface(&hash_context()?, &interface_entries, limits.semantic)
                .map_err(debug)?;
        let display_names = collect_display_names(&inputs, &resolved, &semantic);
        let mut generic_copies = BTreeMap::new();
        let mut generic_names = BTreeMap::new();
        let mut type_names = anvl_spec::PRELUDE_NOMINAL_TYPES
            .iter()
            .map(|ty| (Box::<str>::from(ty.symbol), Box::<str>::from(ty.name)))
            .collect::<BTreeMap<_, _>>();
        for symbol in resolved
            .modules()
            .iter()
            .flat_map(|module| module.symbols())
        {
            type_names.insert(
                Box::<str>::from(symbol.id()),
                Box::<str>::from(symbol.name()),
            );
            if symbol.kind() == anvl_resolve::DeclarationKind::Fn && symbol.generic_arity() != 0 {
                generic_copies.insert(Box::<str>::from(symbol.name()), 0);
                if let Some(subject) = semantic.subject(symbol.id()) {
                    generic_names.insert(subject.clone(), Box::<str>::from(symbol.name()));
                }
            }
        }
        Ok::<_, String>((
            interface,
            display_names,
            generic_copies,
            generic_names,
            type_names,
        ))
    })();
    let elaboration = semantic.elaboration_metadata();
    let semantic = retain_semantic(semantic, &parsed, module, &checked)?;
    timer.finish("source metadata");
    let mut source_locations = Vec::new();
    let graph = if with_shared {
        crate::elaborate_log_stream_with_shared(
            &inputs, &resolved, &checked, &elaboration, entry, target, limits.elaboration,
        )
    } else if log_stream {
        elaborate_log_stream_module(
            &inputs,
            &resolved,
            &checked,
            &elaboration,
            entry,
            target,
            limits.elaboration,
        )
    } else if !modules.is_empty() {
        elaborate_checked_modules_with_workers(
            &inputs,
            &resolved,
            &checked,
            &elaboration,
            entry,
            target,
            limits.elaboration,
            workers,
        )
    } else {
        elaborate_checked_module_with_source_locations(
            input,
            &resolved,
            &checked,
            &elaboration,
            entry,
            target,
            limits.elaboration,
            workers,
            capture_sources.then_some(&mut source_locations),
        )
    }
    .map_err(|error| {
        if let crate::ElaborationError::Rejected { expression, code, message } = &error {
            let (path, offset) = source_label(expression).unwrap_or(("main", 0));
            let mut issue = source_diagnostic(code, offset);
            issue.file = file_of(path);
            issue.message = (*message).into();
            *diagnostic = Some(issue);
        }
        if let crate::ElaborationError::GenericLimit { definition, expression, count, total } = &error {
            let (path, offset) = source_label(expression).unwrap_or(("main", 0));
            let mut issue = source_diagnostic("T3009", offset);
            issue.file = file_of(path);
            issue.message = format!("generic instantiation limit reached for {definition}: {count} copies (8,192 per definition; {total} total, limit {}).", limits.elaboration.max_instantiations);
            *diagnostic = Some(issue);
        }
        if let crate::ElaborationError::Unsupported(feature) = &error {
            let locate = |parsed: &anvl_syntax::Parsed, module: &anvl_resolve::ResolvedModule| {
                let mut pending = vec![parsed.root().view()];
                let mut offset: Option<usize> = None;
                while let Some(node) = pending.pop() {
                    let guarded_match = *feature == "guarded_match"
                        && node.kind()
                            == anvl_syntax::NodeKind::Syntax(anvl_spec::SyntaxKind::MatchExpression)
                        && node.children().any(|arm| {
                            arm.kind()
                                == anvl_syntax::NodeKind::Syntax(anvl_spec::SyntaxKind::MatchArm)
                                && arm
                                    .children()
                                    .filter(|part| {
                                        part.kind()
                                            == anvl_syntax::NodeKind::Syntax(
                                                anvl_spec::SyntaxKind::Expression,
                                            )
                                    })
                                    .count()
                                    > 1
                        });
                    let unsupported_call = *feature == "call_result_type"
                        && node.kind() == anvl_syntax::NodeKind::Syntax(anvl_spec::SyntaxKind::Postfix)
                        && checked
                            .source_expression(&anvl_type::source_expression_id(module, &node))
                            .is_some_and(|expression| {
                                matches!(expression.ty(), CanonicalType::Nominal { .. })
                                    && crate::supported_copy_type(
                                        expression.ty(),
                                        &elaboration,
                                        limits.elaboration.max_nodes,
                                        limits.elaboration.max_depth,
                                    ).is_ok_and(|supported| !supported)
                            });
                    if matches!(node.kind(), anvl_syntax::NodeKind::Syntax(kind)
                        if kind.as_str() == *feature || (*feature == "tuple" && kind == anvl_spec::SyntaxKind::TupleOrGroup
                            && node.tokens().any(|token| token.leaf_kind() == anvl_syntax::LeafKind::Token(anvl_spec::TokenKind::Comma)))) || unsupported_call || guarded_match {
                        let start = node.text_range().start;
                        offset = Some(offset.map_or(start, |previous| previous.min(start)));
                    }
                    pending.extend(node.children());
                }
                offset
            };
            let (file, offset) = (0..=modules.len())
                .find_map(|file| {
                    let path = if file == 0 { "main" } else { modules[file - 1].path };
                    let module = resolved.module("pkg:cli", path)?;
                    Some((file, locate(syntax_of(file), module)?))
                })
                .unwrap_or((0, 0));
            *diagnostic = Some(CompilationDiagnostic {
                // CLI presentation code, not a new Core language diagnostic.
                code: "CLI0001",
                file,
                offset,
                message: format!("{} is not yet supported by source execution.", feature.replace('_', " ")),
            });
        }
        debug(error)
    })?;
    timer.finish("elaboration");
    let (interface, display_names, mut generic_copies, generic_names, type_names) =
        source_metadata?;

    let context = graph
        .nominal_context()
        .ok_or("missing executable type context")?;
    let mut instance_names = BTreeMap::new();
    for (subject, origin, arguments) in context.function_instantiations() {
        if let Some(name) = generic_names.get(origin) {
            *generic_copies
                .get_mut(name.as_ref())
                .ok_or("missing generic definition")? += 1;
            instance_names.insert(
                subject.clone(),
                format!(
                    "{name}<{}>",
                    arguments
                        .iter()
                        .map(|ty| instance_type_name(ty, &type_names))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
                .into(),
            );
        }
    }
    timer.finish("metadata");
    drop(type_names);
    drop(generic_names);
    drop(elaboration);
    drop(inputs);
    drop(shared);
    drop(library);
    drop(parsed);
    drop(parsed_modules);
    drop(checked);
    drop(resolved);
    let signature =
        |(index, definition): (usize, &anvl_runtime::ExecutableDefinition)| -> Result<_, &str> {
            let declaration = context
                .function_type(definition.subject())
                .ok_or("missing checked function signature")?;
            let CanonicalType::Function {
                parameters,
                result,
                effects,
            } = declaration
            else {
                return Err("the executable slice supports functions only");
            };
            if parameters.len() != definition.parameters().len()
                || parameters
                    .iter()
                    .zip(definition.parameters())
                    .any(|(checked, runtime)| {
                        runtime_parameter_mode(checked.mode).ok() != Some(runtime.mode())
                    })
            {
                return Err("checked and executable parameter modes disagree");
            }
            let parameter_copy = context
                .function_parameter_copy(definition.subject())
                .ok_or("missing checked parameter ownership")?;
            if parameter_copy.len() != parameters.len() {
                return Err("checked parameter ownership arity disagrees");
            }
            let lowered_parameters = definition
                .parameters()
                .iter()
                .zip(parameters)
                .zip(parameter_copy)
                .map(|((runtime, checked), copy)| {
                    LoweringParameter::new(
                        runtime.binder().clone(),
                        SsaType::Language(checked.ty.clone()),
                        if *copy {
                            Ownership::Copy
                        } else {
                            Ownership::Affine
                        },
                    )
                    .with_mode(runtime.mode())
                });
            Ok((
                anvl_runtime::DefinitionIndex::new(index as u32),
                LoweringSignature::new(
                    lowered_parameters,
                    SsaType::Language((**result).clone()),
                    effects.iter().copied(),
                ),
            ))
        };
    let signatures = || {
        let definitions = graph.definitions().iter().enumerate();
        definitions.map(signature).collect::<Result<Vec<_>, _>>()
    };
    let mut unbuilt = |error: anvl_ssa::LoweringError| {
        *diagnostic = signatures().ok().and_then(|signatures| {
            unbuilt_function(&graph, signatures, limits.ssa, &function_places)
        });
        debug(error)
    };
    let program = match mode {
        SourceMode::Resident(compiler) => {
            let (program, stats) = compiler
                .ssa
                .lower_program(&graph, signatures()?, limits.ssa, workers)
                .map_err(&mut unbuilt)?;
            compiler.ssa_stats = stats;
            program
        }
        #[cfg(feature = "cli")]
        SourceMode::NativeStream => {
            anvl_ssa::lower_stream_program(&graph, signatures()?, limits.ssa)
                .map_err(&mut unbuilt)?
        }
        _ => lower_program_with_workers(&graph, signatures()?, limits.ssa, workers)
            .map_err(&mut unbuilt)?,
    };
    timer.finish("SSA");
    Ok(Compilation {
        semantic,
        source_locations,
        interface,
        graph,
        program,
        display_names,
        generic_copies,
        instance_names,
        function_places,
    })
}

/// Find the function that lowering stopped at, by lowering each on its own.
fn unbuilt_function(
    graph: &anvl_runtime::ExecutableGraph,
    signatures: Vec<(anvl_runtime::DefinitionIndex, LoweringSignature)>,
    limits: SsaLimits,
    places: &BTreeMap<DigestDescriptor, FunctionPlace>,
) -> Option<CompilationDiagnostic> {
    use anvl_ssa::{LoweringError, SsaLimit, VerificationError, lower_definition};
    signatures.into_iter().find_map(|(index, signature)| {
        let error = lower_definition(graph, index, signature, limits).err()?;
        let subject = graph.definitions()[index.get() as usize].subject();
        let context = graph.nominal_context()?;
        let origin = context
            .function_instantiations()
            .find_map(|(instance, origin, _)| (instance == subject).then_some(origin))
            .unwrap_or(subject);
        let FunctionPlace { name, file, offset } = places.get(origin)?;
        Some(CompilationDiagnostic {
            // CLI presentation code, not a new Core language diagnostic.
            code: "CLI0001",
            file: *file,
            offset: *offset,
            message: match error {
                LoweringError::Verification(VerificationError::Incomplete(SsaLimit::Depth)) => {
                    format!("`{name}` nests too deeply for the compiler. Move an inner part into its own function.")
                }
                LoweringError::Verification(VerificationError::Incomplete(limit)) => {
                    format!("`{name}` is too large for the compiler ({limit:?} limit). Split it into smaller functions.")
                }
                // The checks accepted this function, so its author is not at fault.
                error => format!("The compiler cannot build `{name}` yet ({error:?}). This is a gap in the compiler."),
            },
        })
    })
}

fn instance_type_name(ty: &CanonicalType, names: &BTreeMap<Box<str>, Box<str>>) -> String {
    match ty {
        CanonicalType::Primitive(ty) => ty.as_str().into(),
        CanonicalType::Nominal { symbol, arguments } => {
            let name = names.get(symbol).map_or_else(
                || symbol.rsplit(':').next().unwrap_or(symbol),
                |name| name.as_ref(),
            );
            if arguments.is_empty() {
                name.into()
            } else {
                format!(
                    "{name}<{}>",
                    arguments
                        .iter()
                        .map(|ty| instance_type_name(ty, names))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        }
        CanonicalType::Array { element, length } => {
            format!("[{}; {length}]", instance_type_name(element, names))
        }
        CanonicalType::Tuple(types) => format!(
            "({})",
            types
                .iter()
                .map(|ty| instance_type_name(ty, names))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        CanonicalType::Function {
            parameters, result, ..
        } => format!(
            "fn({})->{}",
            parameters
                .iter()
                .map(|p| format!(
                    "{} {}",
                    match p.mode {
                        anvl_type::ParameterMode::Read => "read",
                        anvl_type::ParameterMode::Take => "take",
                        anvl_type::ParameterMode::Write => "inout",
                    },
                    instance_type_name(&p.ty, names)
                ))
                .collect::<Vec<_>>()
                .join(", "),
            instance_type_name(result, names)
        ),
        CanonicalType::Parameter { ordinal } => format!("T{ordinal}"),
    }
}

fn collect_display_names(
    inputs: &[ModuleInput<'_>],
    resolved: &anvl_resolve::ResolvedGraph,
    semantic: &anvl_semantic::BuildGraph,
) -> BTreeMap<DigestDescriptor, NominalDisplay> {
    use anvl_spec::SyntaxKind as K;
    use anvl_syntax::NodeKind;
    use anvl_type::{CheckedDeclarationPayload as Payload, CheckedDeclarationShape as Shape};
    let Some(context) = semantic.nominal_context() else {
        return BTreeMap::new();
    };
    let mut output = BTreeMap::new();
    for nominal in anvl_spec::PRELUDE_NOMINAL_TYPES {
        if let Some(declaration) = context.declaration(nominal.symbol)
            && matches!(declaration.shape(), Shape::Enum(_))
        {
            output.insert(
                declaration.subject().clone(),
                NominalDisplay {
                    name: nominal.name.into(),
                    shape: DisplayShape::Enum(
                        nominal
                            .variants
                            .iter()
                            .map(|variant| VariantDisplay {
                                name: variant.name.into(),
                                payload: match variant.shape {
                                    anvl_spec::PreludeVariantShape::Unit => DisplayPayload::Unit,
                                    anvl_spec::PreludeVariantShape::Tuple => {
                                        DisplayPayload::Tuple(variant.parameter_ordinals.len())
                                    }
                                },
                            })
                            .collect(),
                    ),
                },
            );
        }
    }
    for module in resolved.modules() {
        let nominals = module
            .symbols()
            .iter()
            .filter(|symbol| {
                matches!(
                    symbol.kind(),
                    anvl_resolve::DeclarationKind::Struct | anvl_resolve::DeclarationKind::Enum
                )
            })
            .collect::<Vec<_>>();
        if nominals.is_empty() {
            continue;
        }
        let mut original_fields = BTreeMap::new();
        if let Some(input) = inputs.iter().find(|input| {
            input.package_id == module.package_id() && input.module_path == module.module_path()
        }) {
            let mut pending = vec![input.parsed.root().view()];
            while let Some(node) = pending.pop() {
                if matches!(
                    node.kind(),
                    NodeKind::Syntax(K::StructDecl | K::VariantDecl)
                ) && let Some(identifier) = node
                    .children()
                    .find(|child| child.kind() == NodeKind::Syntax(K::Identifier))
                {
                    let names = node
                        .children()
                        .filter(|child| child.kind() == NodeKind::Syntax(K::FieldDecl))
                        .filter_map(|field| {
                            let identifier = field
                                .children()
                                .find(|child| child.kind() == NodeKind::Syntax(K::Identifier))?;
                            identifier
                                .tokens()
                                .find(|token| {
                                    token.leaf_kind()
                                        == anvl_syntax::LeafKind::Token(
                                            anvl_spec::TokenKind::Identifier,
                                        )
                                })
                                .map(|token| token.text().into())
                        })
                        .collect::<Box<[Box<str>]>>();
                    original_fields.insert(identifier.text_range().start, names);
                }
                pending.extend(node.children());
            }
        }
        for symbol in nominals {
            let Some(declaration) = context.declaration(symbol.id()) else {
                continue;
            };
            let field_names = |offset, fields: &[(Box<str>, CanonicalType)]| {
                original_fields
                    .get(&offset)
                    .filter(|names| names.len() == fields.len())
                    .cloned()
                    .unwrap_or_else(|| fields.iter().map(|(name, _)| name.clone()).collect())
            };
            let shape = match declaration.shape() {
                Shape::Record(fields) => {
                    DisplayShape::Record(field_names(symbol.span().start, fields))
                }
                Shape::Enum(variants) => DisplayShape::Enum(
                    variants
                        .iter()
                        .enumerate()
                        .map(|(ordinal, (name, payload))| {
                            let source = module
                                .variants(symbol.id())
                                .iter()
                                .find(|variant| variant.ordinal() == ordinal);
                            let payload = match payload {
                                Payload::Unit => DisplayPayload::Unit,
                                Payload::Tuple(fields) => DisplayPayload::Tuple(fields.len()),
                                Payload::Record(fields) => DisplayPayload::Record(field_names(
                                    source.map_or(usize::MAX, |variant| variant.span().start),
                                    fields,
                                )),
                            };
                            VariantDisplay {
                                name: source
                                    .map_or_else(|| name.clone(), |variant| variant.name().into()),
                                payload,
                            }
                        })
                        .collect(),
                ),
                Shape::Opaque => continue,
            };
            output.insert(
                declaration.subject().clone(),
                NominalDisplay {
                    name: symbol.name().into(),
                    shape,
                },
            );
        }
    }
    output
}

fn hash_context() -> Result<HashContext, String> {
    let descriptor = |domain: &str, qualified: &str| {
        DigestDescriptor::parse(
            "anvl-digest/1",
            domain,
            "sha256",
            qualified.strip_prefix("sha256:").unwrap_or_default(),
        )
        .map_err(debug)
    };
    HashContext::new(
        EDITION,
        "anvl-semantic/1",
        descriptor("anvl-rule-set-v1", RULE_SET_HASH)?,
        descriptor(
            "anvl-semantic-configuration-v1",
            SEMANTIC_CONFIGURATION_HASH,
        )?,
    )
    .map_err(debug)
}

fn debug(error: impl std::fmt::Debug) -> String {
    format!("{error:?}")
}

/// Split a checker label, `module::path:start:end`, into its module and start.
fn source_label(label: &str) -> Option<(&str, usize)> {
    let mut parts = label.rsplitn(3, ':');
    let _end = parts.next()?;
    let start = parts.next()?.parse().ok()?;
    Some((parts.next()?, start))
}

pub(crate) const TYPE_TOO_LARGE: &str = "A type here has more than 65,536 parts. A type that holds another one twice, as in `(T, T)`, doubles in size at every step.";
const _: () = assert!(anvl_type::MAX_TYPE_PARTS == 65_536);

fn source_diagnostic(code: &'static str, offset: usize) -> CompilationDiagnostic {
    CompilationDiagnostic {
        code,
        file: 0,
        offset,
        message: anvl_spec::DIAGNOSTICS
            .iter()
            .find(|issue| issue.code == code)
            .map_or("Source was rejected.", |issue| issue.summary)
            .to_owned(),
    }
}

#[test]
fn a_function_that_lowering_refuses_is_named() {
    use anvl_type::PrimitiveType;
    // Every program that passes the checks and stops here is a bug, and none is
    // known. Give `pick` a result that its body does not have.
    let source = b"module main; fn pick() -> u8 { 3_u8 } fn main() -> u8 { pick() }";
    let compiled = compile_source(source, TargetPointerWidth::W64).unwrap();
    let places = &compiled.function_places;
    let signatures = compiled.graph.definitions().iter().enumerate();
    let signatures = signatures
        .map(|(index, definition)| {
            let result = match places[definition.subject()].name.as_ref() {
                "pick" => PrimitiveType::Bool,
                _ => PrimitiveType::U8,
            };
            (
                anvl_runtime::DefinitionIndex::new(index as u32),
                LoweringSignature::new([], SsaType::Language(CanonicalType::Primitive(result)), []),
            )
        })
        .collect();
    let limits = CompilationLimits::default().ssa;
    let issue = unbuilt_function(&compiled.graph, signatures, limits, places).unwrap();
    assert_eq!((issue.code, issue.file), ("CLI0001", 0));
    assert!(
        source[issue.offset..]
            .trim_ascii_start()
            .starts_with(b"pick()")
    );
    assert!(
        issue
            .message
            .starts_with("The compiler cannot build `pick` yet (")
            && issue.message.ends_with("). This is a gap in the compiler."),
        "{}",
        issue.message
    );
}

#[test]
fn shared_stream_requires_exact_sources_profile_and_main() {
    use crate::{ElaborationError, elaborate_log_stream_with_shared};
    const TYPES: &[u8] = include_bytes!("../../../examples/log-analysis/log-stream-0.1/types.anvl");
    const CATALOG: &[u8] =
        include_bytes!("../../../examples/log-analysis/log-stream-0.1/bindings.json");
    let limits = CompilationLimits::default();
    let parse = |bytes: &[u8]| parse_source(bytes, limits.max_source_bytes, &mut None).unwrap();
    let app = parse(b"module main; fn main() -> u8 !{} { 7_u8 }");
    let shared = parse(SHARED);
    let changed = parse(b"module shared; pub fn flush() -> u8 !{} { 7_u8 }");
    // Independently checked substitutes distinguish exact bytes from a
    // matching source snapshot. Neither may act as the embedded helper.
    let other = parse(b"module shared; pub fn decimal_begin() -> u8 !{} { 7_u8 }");
    let bound = parse(
        b"module shared; use log_stream::{flush, FlushResult};
        pub fn decimal_begin() -> FlushResult !{io} { flush(1_u8) }",
    );
    let library = parse(TYPES);
    let main = ModuleInput::new("pkg:cli", "main", &app);
    let fixed = ModuleInput::new("pkg:cli", "shared", &shared);
    let stream = ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library);
    let profile = TrustedLogStream::authenticate(TYPES, CATALOG).unwrap();
    let resolve = ResolveLimits::new(
        3,
        limits.max_declarations,
        64,
        100_000,
        64,
        limits.max_resolution_input_bytes,
    );
    let workers = std::num::NonZeroUsize::MIN;
    let target = TargetPointerWidth::W64;
    for (trusted, source) in [
        (true, &shared),
        (false, &shared),
        (true, &other),
        (true, &bound),
    ] {
        let inputs = [main, ModuleInput::new("pkg:cli", "shared", source), stream];
        let resolved = if trusted {
            resolve_graph_with_log_stream(&inputs, resolve, &profile)
        } else {
            resolve_graph(&inputs, resolve)
        }
        .unwrap();
        let checked = check_modules_with_workers(
            &inputs,
            &resolved,
            limits.type_check,
            CheckMode::Build,
            ConstConfig::core0(64).unwrap(),
            PatternConfig::core0(),
            workers,
        )
        .unwrap();
        assert!(checked.is_build_accepted());
        let semantic = materialize_checked_modules_with_workers(
            &inputs,
            &resolved,
            &checked,
            hash_context().unwrap(),
            limits.semantic,
            64,
            1,
            workers,
        )
        .unwrap();
        let entry = resolved
            .module("pkg:cli", "main")
            .unwrap()
            .symbol("main")
            .unwrap()
            .id();
        let helper = resolved
            .module("pkg:cli", "shared")
            .unwrap()
            .symbol("decimal_begin")
            .unwrap()
            .id();
        let lower = |set: &[ModuleInput<'_>], id: &str| {
            elaborate_log_stream_with_shared(
                set,
                &resolved,
                &checked,
                semantic.as_ref(),
                id,
                target,
                limits.elaboration,
            )
        };
        if !trusted || source.source_identity() != shared.source_identity() {
            assert_eq!(
                lower(&inputs, entry).unwrap_err(),
                ElaborationError::InvalidInput
            );
            continue;
        }
        let graph = lower(&inputs, entry).unwrap();
        assert_eq!(graph.definitions().len(), 6);
        assert_eq!(
            graph.definitions()[graph.entry().get() as usize].subject(),
            semantic.subject(entry).unwrap()
        );
        assert_eq!(
            lower(&inputs, helper).unwrap_err(),
            ElaborationError::InvalidInput
        );
        for bad in [
            &[main, stream][..],
            &[main, main, stream],
            &[main, fixed, stream, stream],
            &[
                main,
                ModuleInput::new("pkg:other", "shared", &shared),
                stream,
            ],
            &[
                main,
                ModuleInput::new("pkg:cli", "shared", &changed),
                stream,
            ],
            &[
                main,
                fixed,
                ModuleInput::new("pkg:cli", "log_stream", &library),
            ],
        ] {
            assert_eq!(
                lower(bad, entry).unwrap_err(),
                ElaborationError::InvalidInput
            );
        }
        assert_eq!(
            elaborate_log_stream_module(
                &inputs,
                &resolved,
                &checked,
                &semantic,
                entry,
                target,
                limits.elaboration
            )
            .unwrap_err(),
            ElaborationError::InvalidInput
        );
        assert_eq!(
            crate::elaborate_checked_modules(
                &inputs,
                &resolved,
                &checked,
                &semantic,
                entry,
                target,
                limits.elaboration
            )
            .unwrap_err(),
            ElaborationError::InvalidInput
        );
    }
}
