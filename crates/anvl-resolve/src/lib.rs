#![forbid(unsafe_code)]

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
    sync::OnceLock,
};

use anvl_diagnostic::{
    Completeness as DiagnosticCompleteness, DiagnosticDraft, DiagnosticError,
    Message as DiagnosticMessage, Phase as DiagnosticPhase, Severity as DiagnosticSeverity,
};
use anvl_spec::{DIAGNOSTICS, KEYWORDS, SyntaxKind, TokenKind};
use anvl_syntax::{ByteSpan, LeafKind, NodeKind, Parsed, SyntaxNodeView as SyntaxNode};
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

const DEFAULT_IGNORABLES: &str =
    include_str!("../../../spec/unicode/DerivedCoreProperties-17.0.0.txt");
const CONFUSABLES: &str = include_str!("../../../spec/unicode/confusables-17.0.0.txt");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolveLimits {
    pub max_modules: usize,
    pub max_declarations: usize,
    pub max_imports: usize,
    pub max_operations: usize,
    pub max_diagnostics: usize,
    pub max_input_bytes: usize,
}

impl ResolveLimits {
    pub const fn new(
        max_modules: usize,
        max_declarations: usize,
        max_imports: usize,
        max_operations: usize,
        max_diagnostics: usize,
        max_input_bytes: usize,
    ) -> Self {
        Self {
            max_modules,
            max_declarations,
            max_imports,
            max_operations,
            max_diagnostics,
            max_input_bytes,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ModuleInput<'a> {
    pub package_id: &'a str,
    pub module_path: &'a str,
    pub parsed: &'a Parsed,
}

impl<'a> ModuleInput<'a> {
    pub const fn new(package_id: &'a str, module_path: &'a str, parsed: &'a Parsed) -> Self {
        Self {
            package_id,
            module_path,
            parsed,
        }
    }
}

/// Closed operation identities for the experimental, fixed log-stream-0.1 profile.
/// Resolver identity is not a host grant or permission to perform I/O.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogStreamOperation {
    ReadChunk,
    WriteChunk,
    Flush,
}

impl LogStreamOperation {
    pub const fn name(self) -> &'static str {
        match self {
            Self::ReadChunk => "read_chunk",
            Self::WriteChunk => "write_chunk",
            Self::Flush => "flush",
        }
    }
}

const LOG_STREAM_PACKAGE: &str = "pkg:anvl-log-stream-0.1";
const LOG_STREAM_MODULE: &str = "log_stream";
const LOG_STREAM_TYPES_BYTES: usize = 300;
const LOG_STREAM_CATALOG_BYTES: usize = 1068;
const LOG_STREAM_TYPES_DIGEST: [u8; 32] = [
    0x89, 0x20, 0xf3, 0xa7, 0x06, 0xbe, 0x69, 0x11, 0xc8, 0x7c, 0x82, 0xaa, 0x37, 0x46, 0x73, 0xe8,
    0x56, 0x22, 0xa8, 0xb7, 0xa6, 0xc0, 0xdd, 0xbb, 0xc2, 0x47, 0x3d, 0x5f, 0x24, 0x87, 0x4c, 0xda,
];
const LOG_STREAM_CATALOG_DIGEST: [u8; 32] = [
    0xd1, 0xed, 0xcd, 0x05, 0x34, 0x43, 0x28, 0xda, 0xa1, 0x0a, 0xfd, 0x5c, 0x61, 0xb8, 0xda, 0xf6,
    0x66, 0x72, 0x5d, 0x22, 0x2d, 0xb2, 0xbf, 0x0c, 0x31, 0x98, 0x2b, 0xea, 0xd5, 0x1b, 0x56, 0xb3,
];

/// Proof that both exact published log-stream-0.1 assets were authenticated.
/// No caller-defined declarations, capabilities, or operation strings are accepted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrustedLogStream {
    types_digest: [u8; 32],
    catalog_digest: [u8; 32],
}

impl TrustedLogStream {
    pub fn authenticate(types_source: &[u8], catalog: &[u8]) -> Result<Self, ResolveError> {
        // Check exact frozen lengths before hashing caller-supplied bytes.
        if types_source.len() != LOG_STREAM_TYPES_BYTES || catalog.len() != LOG_STREAM_CATALOG_BYTES
        {
            return Err(ResolveError::TrustedLogStreamRejected);
        }
        let types_digest: [u8; 32] = Sha256::digest(types_source).into();
        let catalog_digest: [u8; 32] = Sha256::digest(catalog).into();
        if types_digest != LOG_STREAM_TYPES_DIGEST || catalog_digest != LOG_STREAM_CATALOG_DIGEST {
            return Err(ResolveError::TrustedLogStreamRejected);
        }
        Ok(Self {
            types_digest,
            catalog_digest,
        })
    }

    pub const fn types_digest(&self) -> &[u8; 32] {
        &self.types_digest
    }

    pub const fn catalog_digest(&self) -> &[u8; 32] {
        &self.catalog_digest
    }

    /// Digest only: this does not validate the input module or grant host access.
    /// Downstream checked-source bindings use the same fixed-profile identity.
    pub fn source_identity(&self, input: ModuleInput<'_>) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(b"anvl:log-stream-source:0.1\0");
        hash.update(self.types_digest);
        hash.update(self.catalog_digest);
        hash.update(input.parsed.source_identity());
        hash.finalize().into()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolveLimit {
    Modules,
    Declarations,
    Imports,
    Operations,
    Diagnostics,
    InputBytes,
}

impl ResolveLimit {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Modules => "modules",
            Self::Declarations => "declarations",
            Self::Imports => "imports",
            Self::Operations => "operations",
            Self::Diagnostics => "diagnostics",
            Self::InputBytes => "input_bytes",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolveError {
    InvalidPackageId {
        index: usize,
    },
    InvalidModulePath {
        index: usize,
    },
    DuplicateModuleKey {
        package_id: Box<str>,
        module_path: Box<str>,
    },
    SourceRejected {
        module_path: Box<str>,
    },
    AuthorityDataInvalid,
    TrustedLogStreamRejected,
    LimitExceeded(ResolveLimit),
}

impl ResolveError {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::InvalidPackageId { .. } => "invalid_package_id",
            Self::InvalidModulePath { .. } => "invalid_module_path",
            Self::DuplicateModuleKey { .. } => "duplicate_module_key",
            Self::SourceRejected { .. } => "source_rejected",
            Self::AuthorityDataInvalid => "authority_data_invalid",
            Self::TrustedLogStreamRejected => "trusted_log_stream_rejected",
            Self::LimitExceeded(_) => "limit_exceeded",
        }
    }
}

impl fmt::Display for ResolveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LimitExceeded(limit) => write!(formatter, "limit_exceeded:{}", limit.as_str()),
            _ => formatter.write_str(self.as_str()),
        }
    }
}

impl Error for ResolveError {}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DeclarationKind {
    Struct,
    Enum,
    Type,
    Const,
    Fn,
}

impl DeclarationKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Type => "type",
            Self::Const => "const",
            Self::Fn => "fn",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Symbol {
    id: Box<str>,
    name: Box<str>,
    normalized_name: Box<str>,
    kind: DeclarationKind,
    generic_arity: usize,
    public: bool,
    span: ByteSpan,
}

impl Symbol {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn normalized_name(&self) -> &str {
        &self.normalized_name
    }

    pub const fn kind(&self) -> DeclarationKind {
        self.kind
    }

    pub const fn generic_arity(&self) -> usize {
        self.generic_arity
    }

    pub const fn is_public(&self) -> bool {
        self.public
    }

    pub const fn span(&self) -> ByteSpan {
        self.span
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Binding {
    name: Box<str>,
    normalized_name: Box<str>,
    path: Box<str>,
    target_id: Box<str>,
    declaration_public: bool,
    public: bool,
    span: ByteSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VariantField {
    name: Box<str>,
    normalized_name: Box<str>,
}

impl VariantField {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn normalized_name(&self) -> &str {
        &self.normalized_name
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VariantShape {
    Unit,
    Tuple { arity: usize },
    Record { fields: Box<[VariantField]> },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Variant {
    parent_id: Box<str>,
    name: Box<str>,
    normalized_name: Box<str>,
    ordinal: usize,
    shape: VariantShape,
    span: ByteSpan,
}

impl Variant {
    pub fn parent_id(&self) -> &str {
        &self.parent_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn normalized_name(&self) -> &str {
        &self.normalized_name
    }

    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    pub const fn shape(&self) -> &VariantShape {
        &self.shape
    }

    pub const fn span(&self) -> ByteSpan {
        self.span
    }
}

impl Binding {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn normalized_name(&self) -> &str {
        &self.normalized_name
    }

    /// The whole normalized path that a `use` names, as in `lib::value`. For an
    /// export it is the path of the declaration in its own module.
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn target_id(&self) -> &str {
        &self.target_id
    }

    pub const fn is_public(&self) -> bool {
        self.public
    }

    pub const fn span(&self) -> ByteSpan {
        self.span
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolveDiagnostic {
    code: &'static str,
    severity: Severity,
    module_path: Box<str>,
    span: ByteSpan,
}

impl ResolveDiagnostic {
    pub const fn code(&self) -> &'static str {
        self.code
    }

    pub const fn severity(&self) -> Severity {
        self.severity
    }

    pub fn module_path(&self) -> &str {
        &self.module_path
    }

    pub const fn span(&self) -> ByteSpan {
        self.span
    }

    pub fn diagnostic_draft(
        &self,
        key: &str,
        origin: usize,
        rule_id: &str,
        completeness: DiagnosticCompleteness,
    ) -> Result<DiagnosticDraft, DiagnosticError> {
        let category = DIAGNOSTICS
            .iter()
            .find(|diagnostic| diagnostic.code == self.code)
            .map(|diagnostic| diagnostic.category)
            .ok_or_else(|| DiagnosticError::producer("unknown_diagnostic_code"))?;
        DiagnosticDraft::new(
            key,
            self.code,
            match self.severity {
                Severity::Error => DiagnosticSeverity::Error,
                Severity::Warning => DiagnosticSeverity::Warning,
            },
            DiagnosticPhase::Resolver,
            category,
            [rule_id],
            origin,
            DiagnosticMessage::new(category, [])?,
            completeness,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedModule {
    source_ordinal: usize,
    package_id: Box<str>,
    module_path: Box<str>,
    symbols: Box<[Symbol]>,
    bindings: Box<[Binding]>,
    exports: Box<[Binding]>,
    variants: Box<[Variant]>,
}

impl ResolvedModule {
    /// Deterministic build-local module ordinal, not a semantic identity.
    pub const fn source_ordinal(&self) -> usize {
        self.source_ordinal
    }

    pub fn package_id(&self) -> &str {
        &self.package_id
    }

    pub fn module_path(&self) -> &str {
        &self.module_path
    }

    pub fn symbols(&self) -> &[Symbol] {
        &self.symbols
    }

    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    pub fn exports(&self) -> &[Binding] {
        &self.exports
    }

    pub fn variants(&self, parent_id: &str) -> &[Variant] {
        let start = self
            .variants
            .partition_point(|variant| variant.parent_id() < parent_id);
        let end = self.variants[start..]
            .partition_point(|variant| variant.parent_id() == parent_id)
            + start;
        &self.variants[start..end]
    }

    pub fn variant(&self, parent_id: &str, name: &str) -> Option<&Variant> {
        let normalized = nfc(name);
        self.variants(parent_id)
            .iter()
            .find(|variant| variant.normalized_name() == normalized)
    }

    // Symbols, bindings and exports come from maps keyed by normalized name,
    // so each list is strictly sorted by it (checked where the module is
    // built) and a binary search finds the same entry as a linear scan.
    pub fn symbol(&self, name: &str) -> Option<&Symbol> {
        let normalized = nfc(name);
        self.symbols
            .binary_search_by(|symbol| symbol.normalized_name().cmp(normalized.as_str()))
            .ok()
            .map(|index| &self.symbols[index])
    }

    pub fn binding(&self, name: &str) -> Option<&Binding> {
        let normalized = nfc(name);
        self.bindings
            .binary_search_by(|binding| binding.normalized_name().cmp(normalized.as_str()))
            .ok()
            .map(|index| &self.bindings[index])
    }

    pub fn export(&self, name: &str) -> Option<&Binding> {
        let normalized = nfc(name);
        self.exports
            .binary_search_by(|binding| binding.normalized_name().cmp(normalized.as_str()))
            .ok()
            .map(|index| &self.exports[index])
    }

    pub fn symbol_ids(&self) -> Vec<(&str, &str)> {
        self.symbols
            .iter()
            .map(|symbol| (symbol.normalized_name(), symbol.id()))
            .collect()
    }

    pub fn binding_targets(&self) -> Vec<(&str, &str)> {
        self.bindings
            .iter()
            .map(|binding| (binding.normalized_name(), binding.target_id()))
            .collect()
    }

    pub fn export_targets(&self) -> Vec<(&str, &str)> {
        self.exports
            .iter()
            .map(|binding| (binding.normalized_name(), binding.target_id()))
            .collect()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedGraph {
    source_snapshots: BTreeMap<ModuleKey, [u8; 32]>,
    trusted_log_stream: Option<TrustedLogStream>,
    external_functions: BTreeMap<Box<str>, LogStreamOperation>,
    modules: Box<[ResolvedModule]>,
    diagnostics: Box<[ResolveDiagnostic]>,
    build_accepted: bool,
}

impl ResolvedGraph {
    /// The resolver-minted source identity, available only for the same input.
    /// Opt-in profiles also bind authenticated declaration assets to this identity.
    pub fn source_identity(&self, input: ModuleInput<'_>) -> Option<[u8; 32]> {
        self.source_snapshots
            .get(&(input.package_id.into(), input.module_path.into()))
            .copied()
            .filter(|expected| {
                *expected == source_snapshot(input, self.trusted_log_stream.as_ref())
            })
    }

    pub fn trusted_log_stream(&self) -> Option<&TrustedLogStream> {
        self.trusted_log_stream.as_ref()
    }

    /// Classification is graph-owned; source spelling alone is never authority.
    pub fn external_function(&self, symbol: &str) -> Option<LogStreamOperation> {
        self.is_build_accepted()
            .then(|| self.external_functions.get(symbol).copied())
            .flatten()
    }

    pub fn matches_source(&self, input: ModuleInput<'_>) -> bool {
        self.source_identity(input).is_some()
    }

    pub fn modules(&self) -> &[ResolvedModule] {
        &self.modules
    }

    pub fn module(&self, package_id: &str, module_path: &str) -> Option<&ResolvedModule> {
        self.modules
            .binary_search_by(|module| {
                (module.package_id(), module.module_path()).cmp(&(package_id, module_path))
            })
            .ok()
            .map(|index| &self.modules[index])
    }

    pub fn diagnostics(&self) -> &[ResolveDiagnostic] {
        &self.diagnostics
    }

    pub fn diagnostic_codes(&self) -> Vec<&'static str> {
        self.diagnostics
            .iter()
            .map(ResolveDiagnostic::code)
            .collect()
    }

    pub const fn is_build_accepted(&self) -> bool {
        self.build_accepted
    }
}

#[derive(Clone, Debug)]
struct Import {
    target_module: Box<str>,
    target_name: Box<str>,
    local_name: Box<str>,
    local_normalized: Box<str>,
    public: bool,
    span: ByteSpan,
    conflicted: bool,
}

#[derive(Clone, Debug)]
struct WorkModule {
    package_id: Box<str>,
    module_path: Box<str>,
    symbols: BTreeMap<Box<str>, Symbol>,
    imports: Vec<Import>,
    bindings: BTreeMap<Box<str>, Binding>,
    exports: BTreeMap<Box<str>, Binding>,
    variants: Vec<Variant>,
}

type ModuleKey = (Box<str>, Box<str>);

#[derive(Default)]
struct Counts {
    declarations: usize,
    imports: usize,
    operations: usize,
    input_bytes: usize,
}

pub fn resolve_graph(
    inputs: &[ModuleInput<'_>],
    limits: ResolveLimits,
) -> Result<ResolvedGraph, ResolveError> {
    resolve_graph_internal(inputs, limits, false, None)
}

pub fn resolve_graph_analysis(
    inputs: &[ModuleInput<'_>],
    limits: ResolveLimits,
) -> Result<ResolvedGraph, ResolveError> {
    resolve_graph_internal(inputs, limits, true, None)
}

/// Opt in to the three fixed authenticated library declarations; this does not
/// grant host access. The ordinary build and analysis routes remain pure.
pub fn resolve_graph_with_log_stream(
    inputs: &[ModuleInput<'_>],
    limits: ResolveLimits,
    profile: &TrustedLogStream,
) -> Result<ResolvedGraph, ResolveError> {
    resolve_graph_internal(inputs, limits, false, Some(profile))
}

fn resolve_graph_internal(
    inputs: &[ModuleInput<'_>],
    limits: ResolveLimits,
    allow_incomplete_analysis: bool,
    profile: Option<&TrustedLogStream>,
) -> Result<ResolvedGraph, ResolveError> {
    if inputs.len() > limits.max_modules {
        return Err(ResolveError::LimitExceeded(ResolveLimit::Modules));
    }
    let security = security_data()?;
    let mut counts = Counts::default();
    let mut diagnostics = Vec::new();
    let mut work = BTreeMap::<ModuleKey, WorkModule>::new();
    let mut source_snapshots = BTreeMap::new();
    if profile.is_some() {
        // The type source is charged as an ordinary module below. Charge the
        // additional authenticated catalog once, without changing any limit.
        charge(
            &mut counts.input_bytes,
            LOG_STREAM_CATALOG_BYTES,
            limits.max_input_bytes,
            ResolveLimit::InputBytes,
        )?;
    }

    for (index, input) in inputs.iter().enumerate() {
        charge(
            &mut counts.operations,
            1,
            limits.max_operations,
            ResolveLimit::Operations,
        )?;
        if input.package_id.is_empty() || input.package_id.contains('\0') {
            return Err(ResolveError::InvalidPackageId { index });
        }
        if !valid_module_path(input.module_path) {
            return Err(ResolveError::InvalidModulePath { index });
        }
        let analysis_accepted = allow_incomplete_analysis
            && input.parsed.is_lexically_accepted()
            && input.parsed.is_complete()
            && !input.parsed.recovered()
            && input.parsed.diagnostics().is_empty();
        if !input.parsed.is_build_accepted() && !analysis_accepted {
            return Err(ResolveError::SourceRejected {
                module_path: input.module_path.into(),
            });
        }
        for bytes in [
            input.package_id.len(),
            input.module_path.len(),
            input.parsed.root().view().text_range().end,
        ] {
            charge(
                &mut counts.input_bytes,
                bytes,
                limits.max_input_bytes,
                ResolveLimit::InputBytes,
            )?;
        }
        let key = (input.package_id.into(), input.module_path.into());
        if work.contains_key(&key) {
            return Err(ResolveError::DuplicateModuleKey {
                package_id: input.package_id.into(),
                module_path: input.module_path.into(),
            });
        }
        let module = collect_module(input, security, &mut counts, &mut diagnostics, limits)?;
        source_snapshots.insert(key.clone(), source_snapshot(*input, profile));
        work.insert(key, module);
    }

    let external_functions = if let Some(profile) = profile {
        install_log_stream(inputs, profile, &mut work, &mut counts, limits)?
    } else {
        BTreeMap::new()
    };
    mark_import_conflicts(&mut work, &mut diagnostics, limits)?;
    settle_imports(&mut work, &mut counts, &mut diagnostics, limits)?;
    diagnostics.sort_by(|left, right| {
        (
            left.module_path.as_ref(),
            left.span.start,
            left.code,
            left.span.end,
        )
            .cmp(&(
                right.module_path.as_ref(),
                right.span.start,
                right.code,
                right.span.end,
            ))
    });

    let modules = work
        .into_values()
        .enumerate()
        .map(|(source_ordinal, mut module)| {
            module.variants.sort_by(|left, right| {
                (left.parent_id.as_ref(), left.ordinal)
                    .cmp(&(right.parent_id.as_ref(), right.ordinal))
            });
            let module = ResolvedModule {
                source_ordinal,
                package_id: module.package_id,
                module_path: module.module_path,
                symbols: module.symbols.into_values().collect(),
                bindings: module.bindings.into_values().collect(),
                exports: module.exports.into_values().collect(),
                variants: module.variants.into_boxed_slice(),
            };
            debug_assert!(
                module
                    .symbols
                    .windows(2)
                    .all(|pair| pair[0].normalized_name() < pair[1].normalized_name())
                    && module
                        .bindings
                        .windows(2)
                        .all(|pair| pair[0].normalized_name() < pair[1].normalized_name())
                    && module
                        .exports
                        .windows(2)
                        .all(|pair| pair[0].normalized_name() < pair[1].normalized_name()),
                "resolved names are keyed by their normalized form"
            );
            module
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let build_accepted = diagnostics
        .iter()
        .all(|diagnostic| diagnostic.severity != Severity::Error);
    Ok(ResolvedGraph {
        source_snapshots,
        trusted_log_stream: profile.cloned(),
        external_functions,
        modules,
        diagnostics: diagnostics.into_boxed_slice(),
        build_accepted,
    })
}

fn source_snapshot(input: ModuleInput<'_>, profile: Option<&TrustedLogStream>) -> [u8; 32] {
    profile.map_or_else(
        || input.parsed.source_identity(),
        |profile| profile.source_identity(input),
    )
}

fn install_log_stream(
    inputs: &[ModuleInput<'_>],
    profile: &TrustedLogStream,
    work: &mut BTreeMap<ModuleKey, WorkModule>,
    counts: &mut Counts,
    limits: ResolveLimits,
) -> Result<BTreeMap<Box<str>, LogStreamOperation>, ResolveError> {
    let input = inputs
        .iter()
        .find(|input| {
            input.package_id == LOG_STREAM_PACKAGE && input.module_path == LOG_STREAM_MODULE
        })
        .ok_or(ResolveError::TrustedLogStreamRejected)?;
    let actual: [u8; 32] = input.parsed.source_identity();
    if actual != profile.types_digest {
        return Err(ResolveError::TrustedLogStreamRejected);
    }
    let module = work
        .get_mut(&(LOG_STREAM_PACKAGE.into(), LOG_STREAM_MODULE.into()))
        .ok_or(ResolveError::TrustedLogStreamRejected)?;
    // Empty end-of-source span: these declarations have no syntax body. Later
    // stages must use graph-owned classification, never treat this as source.
    let span = ByteSpan {
        start: LOG_STREAM_TYPES_BYTES,
        end: LOG_STREAM_TYPES_BYTES,
    };
    let mut external = BTreeMap::new();
    for operation in [
        LogStreamOperation::ReadChunk,
        LogStreamOperation::WriteChunk,
        LogStreamOperation::Flush,
    ] {
        charge(
            &mut counts.operations,
            1,
            limits.max_operations,
            ResolveLimit::Operations,
        )?;
        charge(
            &mut counts.declarations,
            1,
            limits.max_declarations,
            ResolveLimit::Declarations,
        )?;
        let name = operation.name();
        if module.symbols.contains_key(name) {
            return Err(ResolveError::TrustedLogStreamRejected);
        }
        let symbol = Symbol {
            id: symbol_id(
                LOG_STREAM_PACKAGE,
                LOG_STREAM_MODULE,
                DeclarationKind::Fn,
                name,
                0,
            )
            .into(),
            name: name.into(),
            normalized_name: name.into(),
            kind: DeclarationKind::Fn,
            generic_arity: 0,
            public: true,
            span,
        };
        module.exports.insert(
            name.into(),
            Binding {
                name: name.into(),
                normalized_name: name.into(),
                path: format!("{}::{name}", module.module_path).into(),
                target_id: symbol.id.clone(),
                declaration_public: true,
                public: true,
                span,
            },
        );
        external.insert(symbol.id.clone(), operation);
        module.symbols.insert(name.into(), symbol);
    }
    Ok(external)
}

fn collect_module(
    input: &ModuleInput<'_>,
    security: &SecurityData,
    counts: &mut Counts,
    diagnostics: &mut Vec<ResolveDiagnostic>,
    limits: ResolveLimits,
) -> Result<WorkModule, ResolveError> {
    let root = input.parsed.root().view();
    let mut symbols = BTreeMap::new();
    let mut imports = Vec::new();
    let mut variants = Vec::new();
    let mut variant_keys = BTreeSet::new();
    let mut skeletons = BTreeMap::<String, (Box<str>, Box<str>)>::new();

    for node in root.children() {
        charge(
            &mut counts.operations,
            1,
            limits.max_operations,
            ResolveLimit::Operations,
        )?;
        match syntax_kind(&node) {
            Some(SyntaxKind::ModuleDecl) => {
                let declared = node
                    .children()
                    .find(|child| syntax_kind(child) == Some(SyntaxKind::Path))
                    .map(|path| path_identifiers(&path).join("::"))
                    .unwrap_or_default();
                if declared != input.module_path {
                    push_diagnostic(
                        diagnostics,
                        limits,
                        "N2004",
                        Severity::Error,
                        input.module_path,
                        node.text_range(),
                    )?;
                }
            }
            Some(SyntaxKind::UseDecl) => {
                let mut found = collect_imports(&node);
                charge(
                    &mut counts.imports,
                    found.len(),
                    limits.max_imports,
                    ResolveLimit::Imports,
                )?;
                imports.append(&mut found);
            }
            Some(SyntaxKind::Item) => {
                charge(
                    &mut counts.declarations,
                    1,
                    limits.max_declarations,
                    ResolveLimit::Declarations,
                )?;
                if let Some(symbol) = collect_symbol(input, &node) {
                    let normalized = symbol.normalized_name.clone();
                    if symbols.contains_key(normalized.as_ref()) {
                        push_diagnostic(
                            diagnostics,
                            limits,
                            "N2002",
                            Severity::Error,
                            input.module_path,
                            symbol.span,
                        )?;
                        continue;
                    }
                    charge(
                        &mut counts.operations,
                        1,
                        limits.max_operations,
                        ResolveLimit::Operations,
                    )?;
                    let skeleton = security.skeleton(symbol.name());
                    if let Some((other_normalized, _)) = skeletons.get(&skeleton) {
                        if other_normalized.as_ref() != normalized.as_ref() {
                            push_diagnostic(
                                diagnostics,
                                limits,
                                "N2006",
                                Severity::Warning,
                                input.module_path,
                                symbol.span,
                            )?;
                        }
                    } else {
                        skeletons.insert(skeleton, (normalized.clone(), symbol.name.clone()));
                    }
                    if symbol.kind == DeclarationKind::Enum {
                        for variant in collect_variants(&node, &symbol) {
                            let key = (variant.parent_id.clone(), variant.normalized_name.clone());
                            if !variant_keys.insert(key) {
                                push_diagnostic(
                                    diagnostics,
                                    limits,
                                    "N2002",
                                    Severity::Error,
                                    input.module_path,
                                    variant.span,
                                )?;
                            } else {
                                variants.push(variant);
                            }
                        }
                    }
                    symbols.insert(normalized, symbol);
                }
            }
            _ => {}
        }
    }

    // Messages keep the module path as written, so normalize it to compare.
    imports.sort_by(|left, right| {
        left.local_normalized
            .cmp(&right.local_normalized)
            .then_with(|| nfc(&left.target_module).cmp(&nfc(&right.target_module)))
            .then_with(|| left.target_name.cmp(&right.target_name))
            .then_with(|| left.span.start.cmp(&right.span.start))
    });
    let exports = symbols
        .iter()
        .filter(|(_, symbol)| symbol.public)
        .map(|(normalized, symbol)| {
            (
                normalized.clone(),
                Binding {
                    name: symbol.name.clone(),
                    normalized_name: normalized.clone(),
                    path: format!("{}::{normalized}", input.module_path).into(),
                    target_id: symbol.id.clone(),
                    declaration_public: true,
                    public: true,
                    span: symbol.span,
                },
            )
        })
        .collect();
    Ok(WorkModule {
        package_id: input.package_id.into(),
        module_path: input.module_path.into(),
        symbols,
        imports,
        bindings: BTreeMap::new(),
        exports,
        variants,
    })
}

fn collect_variants(item: &SyntaxNode, parent: &Symbol) -> Vec<Variant> {
    let Some(declaration) = item
        .children()
        .find(|node| syntax_kind(node) == Some(SyntaxKind::EnumDecl))
    else {
        return Vec::new();
    };
    declaration
        .children()
        .filter(|node| syntax_kind(node) == Some(SyntaxKind::VariantDecl))
        .enumerate()
        .filter_map(|(ordinal, node)| {
            let identifier = node
                .children()
                .find(|child| syntax_kind(child) == Some(SyntaxKind::Identifier))?;
            let name = identifier_text(&identifier)?;
            let normalized_name = nfc(&name);
            let shape = if direct_has_token(&node, TokenKind::LeftParen) {
                let arity = node
                    .children()
                    .find(|child| syntax_kind(child) == Some(SyntaxKind::TypeList))
                    .map_or(0, |types| {
                        types
                            .children()
                            .filter(|child| syntax_kind(child) == Some(SyntaxKind::Type))
                            .count()
                    });
                VariantShape::Tuple { arity }
            } else if direct_has_token(&node, TokenKind::LeftBrace) {
                let fields = node
                    .children()
                    .filter(|child| syntax_kind(child) == Some(SyntaxKind::FieldDecl))
                    .filter_map(|field| {
                        let identifier = field
                            .children()
                            .find(|child| syntax_kind(child) == Some(SyntaxKind::Identifier))?;
                        let name = identifier_text(&identifier)?;
                        Some(VariantField {
                            normalized_name: nfc(&name).into_boxed_str(),
                            name: name.into_boxed_str(),
                        })
                    })
                    .collect();
                VariantShape::Record { fields }
            } else {
                VariantShape::Unit
            };
            Some(Variant {
                parent_id: parent.id.clone(),
                name: name.into_boxed_str(),
                normalized_name: normalized_name.into_boxed_str(),
                ordinal,
                shape,
                span: identifier.text_range(),
            })
        })
        .collect()
}

fn collect_symbol(input: &ModuleInput<'_>, item: &SyntaxNode) -> Option<Symbol> {
    let public = direct_has_token(item, TokenKind::KwPub);
    let declaration = item.children().next()?;
    let kind = match syntax_kind(&declaration)? {
        SyntaxKind::StructDecl => DeclarationKind::Struct,
        SyntaxKind::EnumDecl => DeclarationKind::Enum,
        SyntaxKind::TypeAlias => DeclarationKind::Type,
        SyntaxKind::ConstDecl => DeclarationKind::Const,
        SyntaxKind::FunctionDecl => DeclarationKind::Fn,
        _ => return None,
    };
    let identifier = declaration
        .children()
        .find(|child| syntax_kind(child) == Some(SyntaxKind::Identifier))?;
    let name = identifier_text(&identifier)?;
    let normalized = nfc(&name);
    let generic_arity = declaration
        .children()
        .find(|child| syntax_kind(child) == Some(SyntaxKind::GenericParams))
        .map(|generics| {
            generics
                .children()
                .filter(|child| syntax_kind(child) == Some(SyntaxKind::Identifier))
                .count()
        })
        .unwrap_or(0);
    Some(Symbol {
        id: symbol_id(
            input.package_id,
            input.module_path,
            kind,
            &normalized,
            generic_arity,
        )
        .into_boxed_str(),
        name: name.into_boxed_str(),
        normalized_name: normalized.into_boxed_str(),
        kind,
        generic_arity,
        public,
        span: identifier.text_range(),
    })
}

/// The module named by the `use` declaration at a source offset, if it names one.
pub fn imported_module_path(parsed: &Parsed, offset: usize) -> Option<Box<str>> {
    let declaration = parsed.root().view().children().find(|node| {
        let span = node.text_range();
        syntax_kind(node) == Some(SyntaxKind::UseDecl) && (span.start..span.end).contains(&offset)
    })?;
    collect_imports(&declaration)
        .into_iter()
        .map(|import| import.target_module)
        .find(|path| !path.is_empty())
}

fn collect_imports(node: &SyntaxNode) -> Vec<Import> {
    let public = direct_has_token(node, TokenKind::KwPub);
    let path = node
        .children()
        .find(|child| syntax_kind(child) == Some(SyntaxKind::Path));
    let Some(path) = path else {
        return Vec::new();
    };
    let segments = path_identifiers(&path);
    let items = node
        .children()
        .filter(|child| syntax_kind(child) == Some(SyntaxKind::UseItem))
        .collect::<Vec<_>>();
    if items.is_empty() {
        let target_name = segments.last().cloned().unwrap_or_default();
        let target_module = if segments.len() > 1 {
            segments[..segments.len() - 1].join("::")
        } else {
            String::new()
        };
        let alias = node
            .children()
            .filter(|child| syntax_kind(child) == Some(SyntaxKind::Identifier))
            .filter_map(|child| identifier_text(&child))
            .next();
        let local_name = alias.unwrap_or_else(|| target_name.clone());
        return vec![new_import(
            target_module,
            target_name,
            local_name,
            public,
            node.text_range(),
        )];
    }

    let target_module = segments.join("::");
    items
        .into_iter()
        .filter_map(|item| {
            let names = item
                .children()
                .filter(|child| syntax_kind(child) == Some(SyntaxKind::Identifier))
                .filter_map(|child| identifier_text(&child))
                .collect::<Vec<_>>();
            let target = names.first()?.clone();
            let local = names.get(1).cloned().unwrap_or_else(|| target.clone());
            Some(new_import(
                target_module.clone(),
                target,
                local,
                public,
                item.text_range(),
            ))
        })
        .collect()
}

fn new_import(
    target_module: String,
    target_name: String,
    local_name: String,
    public: bool,
    span: ByteSpan,
) -> Import {
    Import {
        target_module: target_module.into_boxed_str(),
        target_name: nfc(&target_name).into_boxed_str(),
        local_normalized: nfc(&local_name).into_boxed_str(),
        local_name: local_name.into_boxed_str(),
        public,
        span,
        conflicted: false,
    }
}

fn mark_import_conflicts(
    work: &mut BTreeMap<ModuleKey, WorkModule>,
    diagnostics: &mut Vec<ResolveDiagnostic>,
    limits: ResolveLimits,
) -> Result<(), ResolveError> {
    for module in work.values_mut() {
        let mut groups = BTreeMap::<Box<str>, Vec<usize>>::new();
        for (index, import) in module.imports.iter().enumerate() {
            groups
                .entry(import.local_normalized.clone())
                .or_default()
                .push(index);
        }
        for (normalized, indexes) in groups {
            for &index in &indexes {
                module.imports[index].conflicted =
                    indexes.len() > 1 || module.symbols.contains_key(normalized.as_ref());
            }
            if indexes.len() > 1 {
                for &index in &indexes {
                    module.imports[index].conflicted = true;
                }
                push_diagnostic(
                    diagnostics,
                    limits,
                    "N2003",
                    Severity::Error,
                    &module.module_path,
                    module.imports[indexes[1]].span,
                )?;
            }
            if let Some(symbol) = module.symbols.get(normalized.as_ref()) {
                push_diagnostic(
                    diagnostics,
                    limits,
                    "N2002",
                    Severity::Error,
                    &module.module_path,
                    symbol.span,
                )?;
            }
        }
    }
    Ok(())
}

fn settle_imports(
    work: &mut BTreeMap<ModuleKey, WorkModule>,
    counts: &mut Counts,
    diagnostics: &mut Vec<ResolveDiagnostic>,
    limits: ResolveLimits,
) -> Result<(), ResolveError> {
    let module_keys = work.keys().cloned().collect::<Vec<_>>();
    let mut modules_by_path = BTreeMap::<Box<str>, Vec<ModuleKey>>::new();
    for key in &module_keys {
        modules_by_path
            .entry(key.1.clone())
            .or_default()
            .push(key.clone());
    }
    let mut waiters = BTreeMap::<(ModuleKey, Box<str>), Vec<(ModuleKey, usize)>>::new();
    let mut ready_bindings = BTreeSet::<(ModuleKey, Box<str>)>::new();

    for module_key in &module_keys {
        let import_count = work[module_key].imports.len();
        for index in 0..import_count {
            charge(
                &mut counts.operations,
                1,
                limits.max_operations,
                ResolveLimit::Operations,
            )?;
            let import = work[module_key].imports[index].clone();
            if import.conflicted {
                continue;
            }
            if let Some(target_key) =
                import_module_key(&modules_by_path, module_key, &import.target_module)
            {
                if let Some(target_id) = lookup_target(work, module_key, &target_key, &import) {
                    if let Some(export) = install_binding(work, module_key, &import, target_id) {
                        ready_bindings.insert(export);
                    }
                } else {
                    waiters
                        .entry((target_key, import.target_name.clone()))
                        .or_default()
                        .push((module_key.clone(), index));
                }
            }
        }
    }

    while let Some(export) = ready_bindings.pop_first() {
        let Some(pending) = waiters.remove(&export) else {
            continue;
        };
        for (module_key, index) in pending {
            charge(
                &mut counts.operations,
                1,
                limits.max_operations,
                ResolveLimit::Operations,
            )?;
            let import = work[&module_key].imports[index].clone();
            let target_key = &export.0;
            if let Some(target_id) = lookup_target(work, &module_key, target_key, &import)
                && let Some(export) = install_binding(work, &module_key, &import, target_id)
            {
                ready_bindings.insert(export);
            }
        }
    }

    for module_key in &module_keys {
        let unresolved = work[module_key]
            .imports
            .iter()
            .filter(|import| {
                !import.conflicted
                    && !work[module_key]
                        .bindings
                        .contains_key(import.local_normalized.as_ref())
            })
            .cloned()
            .collect::<Vec<_>>();
        for import in unresolved {
            let target_key = import_module_key(&modules_by_path, module_key, &import.target_module);
            let code = target_key
                .as_ref()
                .filter(|target_key| *target_key != module_key || import.public)
                .and_then(|target_key| work.get(target_key))
                .filter(|target| {
                    target.symbols.contains_key(import.target_name.as_ref())
                        || import.public
                            && target
                                .bindings
                                .get(import.target_name.as_ref())
                                .is_some_and(|binding| !binding.declaration_public)
                })
                .map_or("N2001", |_| "N2005");
            push_diagnostic(
                diagnostics,
                limits,
                code,
                Severity::Error,
                &module_key.1,
                import.span,
            )?;
        }
    }
    Ok(())
}

fn install_binding(
    work: &mut BTreeMap<ModuleKey, WorkModule>,
    module_key: &ModuleKey,
    import: &Import,
    target: (Box<str>, bool),
) -> Option<(ModuleKey, Box<str>)> {
    let (target_id, declaration_public) = target;
    let binding = Binding {
        name: import.local_name.clone(),
        normalized_name: import.local_normalized.clone(),
        path: format!("{}::{}", nfc(&import.target_module), import.target_name).into(),
        target_id,
        declaration_public,
        public: import.public,
        span: import.span,
    };
    let module = work.get_mut(module_key).expect("key came from graph");
    let is_new = module
        .bindings
        .insert(import.local_normalized.clone(), binding.clone())
        .is_none();
    if import.public {
        module
            .exports
            .insert(import.local_normalized.clone(), binding);
    }
    is_new.then(|| (module_key.clone(), import.local_normalized.clone()))
}

fn lookup_target(
    work: &BTreeMap<ModuleKey, WorkModule>,
    current_module: &ModuleKey,
    target_module: &ModuleKey,
    import: &Import,
) -> Option<(Box<str>, bool)> {
    let target = work.get(target_module)?;
    if target_module == current_module {
        if let Some(symbol) = target.symbols.get(import.target_name.as_ref()) {
            return (!import.public || symbol.public).then(|| (symbol.id.clone(), symbol.public));
        }
        if let Some(binding) = target.bindings.get(import.target_name.as_ref()) {
            return (!import.public || binding.declaration_public)
                .then(|| (binding.target_id.clone(), binding.declaration_public));
        }
    }
    target
        .exports
        .get(import.target_name.as_ref())
        .filter(|binding| !import.public || binding.declaration_public)
        .map(|binding| (binding.target_id.clone(), binding.declaration_public))
}

fn import_module_key(
    modules_by_path: &BTreeMap<Box<str>, Vec<ModuleKey>>,
    current_module: &ModuleKey,
    target_path: &str,
) -> Option<ModuleKey> {
    if target_path.is_empty() {
        return None;
    }
    let candidates = modules_by_path.get(target_path)?;
    candidates
        .iter()
        .find(|candidate| candidate.0 == current_module.0)
        .cloned()
        .or_else(|| (candidates.len() == 1).then(|| candidates[0].clone()))
}

fn push_diagnostic(
    diagnostics: &mut Vec<ResolveDiagnostic>,
    limits: ResolveLimits,
    code: &'static str,
    severity: Severity,
    module_path: &str,
    span: ByteSpan,
) -> Result<(), ResolveError> {
    if diagnostics.len() >= limits.max_diagnostics {
        return Err(ResolveError::LimitExceeded(ResolveLimit::Diagnostics));
    }
    diagnostics.push(ResolveDiagnostic {
        code,
        severity,
        module_path: module_path.into(),
        span,
    });
    Ok(())
}

fn charge(
    value: &mut usize,
    amount: usize,
    maximum: usize,
    limit: ResolveLimit,
) -> Result<(), ResolveError> {
    *value = value
        .checked_add(amount)
        .ok_or(ResolveError::LimitExceeded(limit))?;
    if *value > maximum {
        return Err(ResolveError::LimitExceeded(limit));
    }
    Ok(())
}

fn syntax_kind(node: &SyntaxNode) -> Option<SyntaxKind> {
    match node.kind() {
        NodeKind::Syntax(kind) => Some(kind),
        NodeKind::Error => None,
    }
}

fn identifier_text(node: &SyntaxNode) -> Option<String> {
    node.tokens().find_map(|token| match token.leaf_kind() {
        LeafKind::Token(TokenKind::Identifier) => Some(token.text().to_owned()),
        _ => None,
    })
}

fn path_identifiers(path: &SyntaxNode) -> Vec<String> {
    path.children()
        .filter(|child| syntax_kind(child) == Some(SyntaxKind::Identifier))
        .filter_map(|child| identifier_text(&child))
        .collect()
}

fn direct_has_token(node: &SyntaxNode, expected: TokenKind) -> bool {
    node.children_with_tokens().any(|element| {
        element.into_token().is_some_and(
            |token| matches!(token.leaf_kind(), LeafKind::Token(kind) if kind == expected),
        )
    })
}

/// Whether every `::` segment is a lowercase ASCII identifier that is not a keyword.
pub fn valid_module_path(path: &str) -> bool {
    !path.is_empty()
        && path.split("::").all(|segment| {
            let mut bytes = segment.bytes();
            matches!(bytes.next(), Some(b'a'..=b'z'))
                && bytes
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
                && !KEYWORDS.contains(&segment)
        })
}

pub fn normalize_identifier(text: &str) -> String {
    text.nfc().collect()
}

fn nfc(text: &str) -> String {
    normalize_identifier(text)
}

fn symbol_id(
    package_id: &str,
    module_path: &str,
    kind: DeclarationKind,
    normalized_name: &str,
    generic_arity: usize,
) -> String {
    let mut hash = Sha256::new();
    for (index, field) in [
        package_id,
        module_path,
        kind.as_str(),
        normalized_name,
        &generic_arity.to_string(),
    ]
    .into_iter()
    .enumerate()
    {
        if index != 0 {
            hash.update([0]);
        }
        hash.update(field.as_bytes());
    }
    let digest = hash.finalize();
    let mut result = String::with_capacity(9 + digest.len() * 2);
    result.push_str("s:sha256:");
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for byte in digest {
        result.push(HEX[usize::from(byte >> 4)] as char);
        result.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    result
}

struct SecurityData {
    default_ignorables: Box<[(u32, u32)]>,
    confusables: BTreeMap<char, Box<str>>,
}

impl SecurityData {
    fn parse() -> Option<Self> {
        let mut default_ignorables = Vec::new();
        for line in DEFAULT_IGNORABLES.lines() {
            let data = line.split('#').next()?.trim();
            if data.is_empty() {
                continue;
            }
            let mut fields = data.split(';').map(str::trim);
            let range = fields.next()?;
            if fields.next()? != "Default_Ignorable_Code_Point" {
                continue;
            }
            let mut bounds = range.split("..");
            let start = u32::from_str_radix(bounds.next()?, 16).ok()?;
            let end = bounds
                .next()
                .map(|value| u32::from_str_radix(value, 16).ok())
                .unwrap_or(Some(start))?;
            default_ignorables.push((start, end));
        }

        let mut confusables = BTreeMap::new();
        for line in CONFUSABLES.lines() {
            let data = line.split('#').next()?.trim();
            if data.is_empty() {
                continue;
            }
            let fields = data.split(';').map(str::trim).collect::<Vec<_>>();
            if fields.len() < 3 || fields[2] != "MA" {
                continue;
            }
            let source = char::from_u32(u32::from_str_radix(fields[0], 16).ok()?)?;
            let target = fields[1]
                .split_whitespace()
                .map(|value| u32::from_str_radix(value, 16).ok().and_then(char::from_u32))
                .collect::<Option<String>>()?;
            confusables.insert(source, target.into_boxed_str());
        }
        Some(Self {
            default_ignorables: default_ignorables.into_boxed_slice(),
            confusables,
        })
    }

    fn skeleton(&self, text: &str) -> String {
        let mut mapped = String::with_capacity(text.len());
        for character in text
            .nfd()
            .filter(|character| !self.is_default_ignorable(*character))
        {
            if let Some(prototype) = self.confusables.get(&character) {
                mapped.push_str(prototype);
            } else {
                mapped.push(character);
            }
        }
        mapped.nfd().collect()
    }

    fn is_default_ignorable(&self, character: char) -> bool {
        let value = u32::from(character);
        self.default_ignorables
            .binary_search_by(|(start, end)| {
                if value < *start {
                    std::cmp::Ordering::Greater
                } else if value > *end {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .is_ok()
    }
}

fn security_data() -> Result<&'static SecurityData, ResolveError> {
    static DATA: OnceLock<Option<SecurityData>> = OnceLock::new();
    DATA.get_or_init(SecurityData::parse)
        .as_ref()
        .ok_or(ResolveError::AuthorityDataInvalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_unicode_security_data_applies_uts39_internal_skeleton_steps() {
        let data = security_data().unwrap();
        assert_eq!(data.skeleton("scope"), data.skeleton("scοpe"));
        assert_eq!(data.skeleton("a\u{200c}b"), data.skeleton("ab"));
        assert_ne!(data.skeleton("scope"), data.skeleton("shape"));
    }

    #[test]
    fn resolver_diagnostics_normalize_into_the_shared_contract() {
        let diagnostic = ResolveDiagnostic {
            code: "N2001",
            severity: Severity::Error,
            module_path: "main".into(),
            span: ByteSpan { start: 0, end: 1 },
        };
        assert!(
            diagnostic
                .diagnostic_draft(
                    "unresolved",
                    0,
                    "NAM-008",
                    DiagnosticCompleteness::complete("resolution_finished").unwrap(),
                )
                .is_ok()
        );
    }
}
