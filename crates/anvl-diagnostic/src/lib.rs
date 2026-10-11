#![forbid(unsafe_code)]

use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

use anvl_spec::{DIAGNOSTICS, RULES};
use sha2::{Digest, Sha256};

pub const DIAGNOSTIC_SCHEMA: &str = "anvl-diagnostic/1";
pub const REPORT_SCHEMA: &str = "anvl-diagnostic-report/1";
pub const REPAIR_SCHEMA: &str = "anvl-repair-claim/1";
pub const COMPLETENESS_SCHEMA: &str = "anvl-semantic-completeness/2";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticError(&'static str);

impl DiagnosticError {
    const fn new(code: &'static str) -> Self {
        Self(code)
    }

    pub const fn code(&self) -> &'static str {
        self.0
    }

    pub const fn producer(code: &'static str) -> Self {
        Self(code)
    }
}

impl fmt::Display for DiagnosticError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

impl Error for DiagnosticError {}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct HashValue([u8; 32]);

impl HashValue {
    pub fn parse(value: &str) -> Result<Self, DiagnosticError> {
        let hexadecimal = value
            .strip_prefix("sha256:")
            .ok_or_else(|| DiagnosticError::new("invalid_hash"))?;
        if hexadecimal.len() != 64 {
            return Err(DiagnosticError::new("invalid_hash"));
        }
        let mut bytes = [0; 32];
        for (index, pair) in hexadecimal.as_bytes().as_chunks::<2>().0.iter().enumerate() {
            bytes[index] = (hex_digit(pair[0])? << 4) | hex_digit(pair[1])?;
        }
        Ok(Self(bytes))
    }

    pub fn of_bytes(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }

    pub fn as_prefixed_hex(self) -> String {
        let mut result = String::with_capacity(71);
        result.push_str("sha256:");
        for byte in self.0 {
            use fmt::Write as _;
            let _ = write!(result, "{byte:02x}");
        }
        result
    }

    fn bytes(self) -> [u8; 32] {
        self.0
    }
}

impl fmt::Display for HashValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.as_prefixed_hex())
    }
}

fn hex_digit(byte: u8) -> Result<u8, DiagnosticError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        _ => Err(DiagnosticError::new("invalid_hash")),
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SafeToken(Box<str>);

impl SafeToken {
    pub fn new(value: impl AsRef<str>) -> Result<Self, DiagnosticError> {
        let value = value.as_ref();
        let invalid = value.is_empty()
            || value.len() > 256
            || value.starts_with('/')
            || value.starts_with("\\\\")
            || (value.len() >= 3
                && value.as_bytes()[0].is_ascii_alphabetic()
                && value.as_bytes()[1] == b':'
                && matches!(value.as_bytes()[2], b'/' | b'\\'))
            || value.bytes().any(|byte| {
                !(byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b':' | b'/'))
            });
        if invalid {
            return Err(DiagnosticError::new("unsafe_token"));
        }
        Ok(Self(value.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthorityContext {
    specification_graph: HashValue,
    rule_set: HashValue,
    diagnostic_registry: HashValue,
    schema_set: HashValue,
    edition: SafeToken,
}

impl AuthorityContext {
    pub fn new(
        specification_graph: HashValue,
        rule_set: HashValue,
        diagnostic_registry: HashValue,
        schema_set: HashValue,
        edition: impl AsRef<str>,
    ) -> Result<Self, DiagnosticError> {
        Ok(Self {
            specification_graph,
            rule_set,
            diagnostic_registry,
            schema_set,
            edition: SafeToken::new(edition)?,
        })
    }

    pub const fn specification_graph(&self) -> HashValue {
        self.specification_graph
    }

    pub const fn rule_set(&self) -> HashValue {
        self.rule_set
    }

    pub const fn diagnostic_registry(&self) -> HashValue {
        self.diagnostic_registry
    }

    pub const fn schema_set(&self) -> HashValue {
        self.schema_set
    }

    pub fn edition(&self) -> &str {
        self.edition.as_str()
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ByteSpan {
    pub start: u64,
    pub end: u64,
}

impl ByteSpan {
    pub const fn new(start: u64, end: u64) -> Result<Self, DiagnosticError> {
        if end < start {
            Err(DiagnosticError::new("invalid_span"))
        } else {
            Ok(Self { start, end })
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentSnapshot {
    identity: SafeToken,
    version: u64,
    content_hash: HashValue,
    byte_length: u64,
}

impl DocumentSnapshot {
    pub fn identity(&self) -> &str {
        self.identity.as_str()
    }

    pub const fn version(&self) -> u64 {
        self.version
    }

    pub const fn content_hash(&self) -> HashValue {
        self.content_hash
    }

    pub const fn byte_length(&self) -> u64 {
        self.byte_length
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentInput {
    snapshot: DocumentSnapshot,
    bytes: Box<[u8]>,
}

impl DocumentInput {
    pub fn new(
        identity: impl AsRef<str>,
        version: u64,
        bytes: impl AsRef<[u8]>,
    ) -> Result<Self, DiagnosticError> {
        let bytes = bytes.as_ref();
        let byte_length =
            u64::try_from(bytes.len()).map_err(|_| DiagnosticError::new("document_too_large"))?;
        Ok(Self {
            snapshot: DocumentSnapshot {
                identity: SafeToken::new(identity)?,
                version,
                content_hash: HashValue::of_bytes(bytes),
                byte_length,
            },
            bytes: bytes.into(),
        })
    }

    pub fn snapshot(&self) -> DocumentSnapshot {
        self.snapshot.clone()
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Phase {
    Source,
    Lexer,
    Parser,
    Resolver,
    Type,
    Constant,
    Pattern,
    Ownership,
    Access,
    Effect,
    Contract,
    Semantic,
    Lowering,
    Verifier,
    Internal,
}

impl Phase {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Lexer => "lexer",
            Self::Parser => "parser",
            Self::Resolver => "resolver",
            Self::Type => "type",
            Self::Constant => "constant",
            Self::Pattern => "pattern",
            Self::Ownership => "ownership",
            Self::Access => "access",
            Self::Effect => "effect",
            Self::Contract => "contract",
            Self::Semantic => "semantic",
            Self::Lowering => "lowering",
            Self::Verifier => "verifier",
            Self::Internal => "internal",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Severity {
    Error,
    Warning,
    Information,
    Hint,
}

impl Severity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Information => "information",
            Self::Hint => "hint",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AnalysisMode {
    Interactive,
    Build,
    Audit,
}

impl AnalysisMode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Interactive => "interactive",
            Self::Build => "build",
            Self::Audit => "audit",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SemanticView {
    Surface,
    Elaborated,
}

impl SemanticView {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Surface => "surface",
            Self::Elaborated => "elaborated",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalysisScope {
    mode: AnalysisMode,
    view: SemanticView,
    phases: Box<[Phase]>,
    roots: Box<[SafeToken]>,
}

impl AnalysisScope {
    pub fn new<I, R, S>(
        mode: AnalysisMode,
        view: SemanticView,
        phases: I,
        roots: R,
    ) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = Phase>,
        R: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut phases = phases.into_iter().collect::<Vec<_>>();
        phases.sort_unstable();
        phases.dedup();
        if phases.is_empty() {
            return Err(DiagnosticError::new("empty_phase_scope"));
        }
        let mut roots = roots
            .into_iter()
            .map(SafeToken::new)
            .collect::<Result<Vec<_>, _>>()?;
        roots.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        roots.dedup_by(|left, right| left.as_str() == right.as_str());
        if roots.is_empty() {
            return Err(DiagnosticError::new("empty_root_scope"));
        }
        Ok(Self {
            mode,
            view,
            phases: phases.into_boxed_slice(),
            roots: roots.into_boxed_slice(),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CompletenessStatus {
    Complete,
    Approximate,
    BudgetLimited,
}

impl CompletenessStatus {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Approximate => "approximate",
            Self::BudgetLimited => "budget_limited",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Minimality {
    NotClaimed,
    LocallySufficient,
    Certified(SafeToken),
}

impl Minimality {
    fn as_str(&self) -> &str {
        match self {
            Self::NotClaimed => "not_claimed",
            Self::LocallySufficient => "locally_sufficient",
            Self::Certified(_) => "certified",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Completeness {
    status: CompletenessStatus,
    reason: SafeToken,
    minimality: Minimality,
    limit: Option<SafeToken>,
    limit_value: Option<u64>,
    used: Option<u64>,
    omissions: Box<[SafeToken]>,
}

impl Completeness {
    pub fn complete(reason: impl AsRef<str>) -> Result<Self, DiagnosticError> {
        Ok(Self {
            status: CompletenessStatus::Complete,
            reason: SafeToken::new(reason)?,
            minimality: Minimality::NotClaimed,
            limit: None,
            limit_value: None,
            used: None,
            omissions: Box::new([]),
        })
    }

    pub fn approximate<I, S>(
        reason: impl AsRef<str>,
        minimality: Minimality,
        omissions: I,
    ) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let omissions = tokens(omissions)?;
        if omissions.is_empty() || matches!(minimality, Minimality::Certified(_)) {
            return Err(DiagnosticError::new("invalid_approximate_completeness"));
        }
        Ok(Self {
            status: CompletenessStatus::Approximate,
            reason: SafeToken::new(reason)?,
            minimality,
            limit: None,
            limit_value: None,
            used: None,
            omissions,
        })
    }

    pub fn budget_limited<I, S>(
        reason: impl AsRef<str>,
        limit: impl AsRef<str>,
        limit_value: u64,
        used: u64,
        omissions: I,
    ) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let omissions = tokens(omissions)?;
        if limit_value == 0 || used < limit_value || omissions.is_empty() {
            return Err(DiagnosticError::new("invalid_budget_completeness"));
        }
        Ok(Self {
            status: CompletenessStatus::BudgetLimited,
            reason: SafeToken::new(reason)?,
            minimality: Minimality::NotClaimed,
            limit: Some(SafeToken::new(limit)?),
            limit_value: Some(limit_value),
            used: Some(used),
            omissions,
        })
    }

    pub fn certified(
        reason: impl AsRef<str>,
        certificate_kind: impl AsRef<str>,
    ) -> Result<Self, DiagnosticError> {
        Ok(Self {
            status: CompletenessStatus::Complete,
            reason: SafeToken::new(reason)?,
            minimality: Minimality::Certified(SafeToken::new(certificate_kind)?),
            limit: None,
            limit_value: None,
            used: None,
            omissions: Box::new([]),
        })
    }

    pub const fn status(&self) -> CompletenessStatus {
        self.status
    }

    pub const fn is_complete(&self) -> bool {
        matches!(self.status, CompletenessStatus::Complete)
    }
}

fn tokens<I, S>(values: I) -> Result<Box<[SafeToken]>, DiagnosticError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    values
        .into_iter()
        .map(SafeToken::new)
        .collect::<Result<Vec<_>, _>>()
        .map(Vec::into_boxed_slice)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SemanticAnchor {
    Syntax(HashValue),
    Expression(HashValue),
    Binder(HashValue),
    Declaration(u64),
    Symbol(HashValue),
    Subject(HashValue),
    VerifiedOperation(HashValue),
}

impl SemanticAnchor {
    fn tag(&self) -> &'static str {
        match self {
            Self::Syntax(_) => "syntax",
            Self::Expression(_) => "expression",
            Self::Binder(_) => "binder",
            Self::Declaration(_) => "declaration",
            Self::Symbol(_) => "symbol",
            Self::Subject(_) => "subject",
            Self::VerifiedOperation(_) => "verified_operation",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum OriginKind {
    Primary {
        document: SafeToken,
        span: ByteSpan,
        anchor: Option<SemanticAnchor>,
    },
    Derived {
        rule: SafeToken,
        inputs: Box<[usize]>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Origin(OriginKind);

impl Origin {
    pub fn primary(
        document: impl AsRef<str>,
        span: ByteSpan,
        anchor: Option<SemanticAnchor>,
    ) -> Result<Self, DiagnosticError> {
        ByteSpan::new(span.start, span.end)?;
        Ok(Self(OriginKind::Primary {
            document: SafeToken::new(document)?,
            span,
            anchor,
        }))
    }

    pub fn derived<I>(rule: impl AsRef<str>, inputs: I) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = usize>,
    {
        let inputs = inputs.into_iter().collect::<Vec<_>>();
        if inputs.is_empty() {
            return Err(DiagnosticError::new("empty_derived_origin"));
        }
        Ok(Self(OriginKind::Derived {
            rule: SafeToken::new(rule)?,
            inputs: inputs.into_boxed_slice(),
        }))
    }

    pub fn anchor(&self) -> Option<&SemanticAnchor> {
        match &self.0 {
            OriginKind::Primary { anchor, .. } => anchor.as_ref(),
            OriginKind::Derived { .. } => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FactKind {
    Complete,
    ParameterOrdinal,
    CausalCount,
    ExpectedType,
    ActualType,
    ExpectedToken,
    FoundToken,
    EffectExcess,
    AccessMode,
    Place,
    Symbol,
    Subject,
    RelatedOrigin,
    VariantWitness,
    Limit,
    Incident,
    Reason,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FactValue {
    Boolean(bool),
    Integer(i64),
    StableToken(SafeToken),
    DiagnosticCode(SafeToken),
    TokenKind(SafeToken),
    CanonicalType(Box<str>),
    EffectSet(Box<[SafeToken]>),
    AccessMode(SafeToken),
    Place(SafeToken),
    Symbol(HashValue),
    Subject(HashValue),
    Origin(usize),
    VariantWitness(SafeToken),
    Limit {
        resource: SafeToken,
        limit: u64,
        used: u64,
    },
    List(Box<[FactValue]>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fact {
    kind: FactKind,
    value: FactValue,
}

impl Fact {
    pub fn new(kind: FactKind, value: FactValue) -> Result<Self, DiagnosticError> {
        let valid = matches!(
            (&kind, &value),
            (FactKind::Complete, FactValue::Boolean(_))
                | (
                    FactKind::ParameterOrdinal | FactKind::CausalCount,
                    FactValue::Integer(_)
                )
                | (
                    FactKind::ExpectedType | FactKind::ActualType,
                    FactValue::CanonicalType(_)
                )
                | (
                    FactKind::ExpectedToken | FactKind::FoundToken,
                    FactValue::TokenKind(_)
                )
                | (FactKind::EffectExcess, FactValue::EffectSet(_))
                | (FactKind::AccessMode, FactValue::AccessMode(_))
                | (FactKind::Place, FactValue::Place(_))
                | (FactKind::Symbol, FactValue::Symbol(_))
                | (FactKind::Subject, FactValue::Subject(_))
                | (FactKind::RelatedOrigin, FactValue::Origin(_))
                | (FactKind::VariantWitness, FactValue::VariantWitness(_))
                | (FactKind::Limit, FactValue::Limit { .. })
                | (FactKind::Incident, FactValue::Subject(_))
                | (FactKind::Reason, FactValue::StableToken(_))
        );
        if !valid || fact_depth(&value, 0)? > 8 {
            return Err(DiagnosticError::new("fact_kind_mismatch"));
        }
        Ok(Self { kind, value })
    }
}

fn fact_depth(value: &FactValue, depth: usize) -> Result<usize, DiagnosticError> {
    let next = depth
        .checked_add(1)
        .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
    if let FactValue::List(values) = value {
        values.iter().try_fold(next, |maximum, value| {
            Ok(maximum.max(fact_depth(value, next)?))
        })
    } else {
        Ok(next)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    template: SafeToken,
    arguments: Box<[FactValue]>,
}

impl Message {
    pub fn new<I>(template: impl AsRef<str>, arguments: I) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = FactValue>,
    {
        let arguments = arguments.into_iter().collect::<Vec<_>>();
        for argument in &arguments {
            fact_depth(argument, 0)?;
        }
        Ok(Self {
            template: SafeToken::new(template)?,
            arguments: arguments.into_boxed_slice(),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RelatedOrigin {
    role: SafeToken,
    origin: usize,
}

impl RelatedOrigin {
    pub fn new(role: impl AsRef<str>, origin: usize) -> Result<Self, DiagnosticError> {
        Ok(Self {
            role: SafeToken::new(role)?,
            origin,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticDraft {
    key: SafeToken,
    code: SafeToken,
    severity: Severity,
    phase: Phase,
    category: SafeToken,
    rules: Box<[SafeToken]>,
    primary: usize,
    related: Box<[RelatedOrigin]>,
    facts: Box<[Fact]>,
    cause_keys: Box<[SafeToken]>,
    explanation: Completeness,
    repair_keys: Box<[SafeToken]>,
    message: Message,
}

impl DiagnosticDraft {
    #[allow(clippy::too_many_arguments)]
    pub fn new<I, S>(
        key: impl AsRef<str>,
        code: impl AsRef<str>,
        severity: Severity,
        phase: Phase,
        category: impl AsRef<str>,
        rules: I,
        primary: usize,
        message: Message,
        explanation: Completeness,
    ) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let rules = tokens(rules)?;
        if rules.is_empty() {
            return Err(DiagnosticError::new("missing_governing_rule"));
        }
        Ok(Self {
            key: SafeToken::new(key)?,
            code: SafeToken::new(code)?,
            severity,
            phase,
            category: SafeToken::new(category)?,
            rules,
            primary,
            related: Box::new([]),
            facts: Box::new([]),
            cause_keys: Box::new([]),
            explanation,
            repair_keys: Box::new([]),
            message,
        })
    }

    pub fn with_causes<I, S>(mut self, causes: I) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.cause_keys = tokens(causes)?;
        Ok(self)
    }

    pub fn with_explanation(mut self, explanation: Completeness) -> Self {
        self.explanation = explanation;
        self
    }

    pub fn with_related<I>(mut self, related: I) -> Self
    where
        I: IntoIterator<Item = RelatedOrigin>,
    {
        self.related = related.into_iter().collect::<Vec<_>>().into_boxed_slice();
        self
    }

    pub fn with_facts<I>(mut self, facts: I) -> Self
    where
        I: IntoIterator<Item = Fact>,
    {
        self.facts = facts.into_iter().collect::<Vec<_>>().into_boxed_slice();
        self
    }

    pub fn with_repairs<I, S>(mut self, repairs: I) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.repair_keys = tokens(repairs)?;
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SuppressedDraft {
    code: SafeToken,
    origin: usize,
    cause_key: SafeToken,
}

impl SuppressedDraft {
    pub fn new(
        code: impl AsRef<str>,
        origin: usize,
        cause_key: impl AsRef<str>,
    ) -> Result<Self, DiagnosticError> {
        Ok(Self {
            code: SafeToken::new(code)?,
            origin,
            cause_key: SafeToken::new(cause_key)?,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ExportPolicy {
    Canonical,
    Presentation,
    Redacted,
    Lsp,
    Sarif,
}

impl ExportPolicy {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Canonical => "canonical",
            Self::Presentation => "presentation",
            Self::Redacted => "redacted",
            Self::Lsp => "lsp",
            Self::Sarif => "sarif",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReportLimits {
    documents: u64,
    diagnostics: u64,
    origins: u64,
    edges: u64,
    suppressions: u64,
    facts: u64,
    repairs: u64,
    operations: u64,
    validations: u64,
    message_arguments: u64,
    nesting_depth: u64,
    canonical_bytes: u64,
    projected_bytes: u64,
}

impl ReportLimits {
    pub const fn uniform(value: u64) -> Result<Self, DiagnosticError> {
        if value == 0 {
            return Err(DiagnosticError::new("nonpositive_limit"));
        }
        Ok(Self {
            documents: value,
            diagnostics: value,
            origins: value,
            edges: value,
            suppressions: value,
            facts: value,
            repairs: value,
            operations: value,
            validations: value,
            message_arguments: value,
            nesting_depth: value,
            canonical_bytes: value.saturating_mul(1024),
            projected_bytes: value.saturating_mul(1024),
        })
    }

    pub const fn with_byte_limits(
        mut self,
        canonical_bytes: u64,
        projected_bytes: u64,
    ) -> Result<Self, DiagnosticError> {
        if canonical_bytes == 0 || projected_bytes == 0 {
            return Err(DiagnosticError::new("nonpositive_limit"));
        }
        self.canonical_bytes = canonical_bytes;
        self.projected_bytes = projected_bytes;
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WorkUsed {
    pub documents: u64,
    pub diagnostics: u64,
    pub origins: u64,
    pub edges: u64,
    pub suppressions: u64,
    pub facts: u64,
    pub repairs: u64,
    pub operations: u64,
    pub validations: u64,
    pub message_arguments: u64,
    pub maximum_nesting_depth: u64,
    pub canonical_bytes: u64,
}

fn checked_count(value: usize) -> Result<u64, DiagnosticError> {
    u64::try_from(value).map_err(|_| DiagnosticError::new("counter_overflow"))
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AutomationClass {
    MachineSafe,
    RequiresChoice,
    Unsafe,
}

impl AutomationClass {
    const fn as_str(self) -> &'static str {
        match self {
            Self::MachineSafe => "machine_safe",
            Self::RequiresChoice => "requires_choice",
            Self::Unsafe => "unsafe",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SemanticImpact {
    Preserving,
    InterfaceChange,
    BehaviorChange,
    AuthorityChange,
}

impl SemanticImpact {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Preserving => "preserving",
            Self::InterfaceChange => "interface_change",
            Self::BehaviorChange => "behavior_change",
            Self::AuthorityChange => "authority_change",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RepairState {
    Ready,
    Stale,
    Unvalidated,
    Unavailable,
}

impl RepairState {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Stale => "stale",
            Self::Unvalidated => "unvalidated",
            Self::Unavailable => "unavailable",
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ValidationKind {
    Parse,
    Analyze,
    Build,
    NoNewEffects,
    PublicApiUnchanged,
    BehaviorEquivalent,
    NamedTest(SafeToken),
}

impl ValidationKind {
    fn label(&self) -> &str {
        match self {
            Self::Parse => "parse",
            Self::Analyze => "analyze",
            Self::Build => "build",
            Self::NoNewEffects => "no_new_effects",
            Self::PublicApiUnchanged => "public_api_unchanged",
            Self::BehaviorEquivalent => "behavior_equivalent",
            Self::NamedTest(name) => name.as_str(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationReceipt {
    kind: ValidationKind,
    authority: AuthorityContext,
    documents: Box<[DocumentSnapshot]>,
    completeness: Completeness,
    accepted: bool,
    id: HashValue,
}

impl ValidationReceipt {
    pub fn success<I>(
        kind: ValidationKind,
        authority: AuthorityContext,
        documents: I,
        completeness: Completeness,
    ) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = DocumentSnapshot>,
    {
        Self::new(kind, authority, documents, completeness, true)
    }

    pub fn failure<I>(
        kind: ValidationKind,
        authority: AuthorityContext,
        documents: I,
        completeness: Completeness,
    ) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = DocumentSnapshot>,
    {
        Self::new(kind, authority, documents, completeness, false)
    }

    fn new<I>(
        kind: ValidationKind,
        authority: AuthorityContext,
        documents: I,
        completeness: Completeness,
        accepted: bool,
    ) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = DocumentSnapshot>,
    {
        let mut documents = documents.into_iter().collect::<Vec<_>>();
        documents.sort_by(|left, right| left.identity().cmp(right.identity()));
        if documents.is_empty() {
            return Err(DiagnosticError::new("validation_without_document"));
        }
        let mut transcript = Transcript::new("anvl-validation-receipt-v1")?;
        transcript.authority(&authority)?;
        transcript.text(kind.label())?;
        transcript.bool(accepted)?;
        transcript.text(completeness.status.as_str())?;
        for document in &documents {
            transcript.document(document)?;
        }
        Ok(Self {
            kind,
            authority,
            documents: documents.into_boxed_slice(),
            completeness,
            accepted,
            id: transcript.finish(),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Replacement {
    document: DocumentSnapshot,
    span: ByteSpan,
    original_hash: HashValue,
    replacement: Box<[u8]>,
}

impl Replacement {
    pub fn new(
        document: DocumentSnapshot,
        span: ByteSpan,
        original: impl AsRef<[u8]>,
        replacement: impl AsRef<[u8]>,
    ) -> Result<Self, DiagnosticError> {
        let original = original.as_ref();
        let replacement = replacement.as_ref();
        if span.start > span.end
            || span.end > document.byte_length
            || span.end - span.start
                != u64::try_from(original.len())
                    .map_err(|_| DiagnosticError::new("operation_too_large"))?
            || std::str::from_utf8(replacement).is_err()
        {
            return Err(DiagnosticError::new("invalid_replacement"));
        }
        Ok(Self {
            document,
            span,
            original_hash: HashValue::of_bytes(original),
            replacement: replacement.into(),
        })
    }

    pub fn document(&self) -> &DocumentSnapshot {
        &self.document
    }

    pub const fn span(&self) -> ByteSpan {
        self.span
    }

    pub fn replacement(&self) -> &[u8] {
        &self.replacement
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepairDraft {
    key: SafeToken,
    class: AutomationClass,
    impact: SemanticImpact,
    authority: AuthorityContext,
    target_origin: Option<usize>,
    operations: Box<[Replacement]>,
    required: Box<[ValidationKind]>,
    receipts: Box<[ValidationReceipt]>,
    rank: u32,
}

impl RepairDraft {
    #[allow(clippy::too_many_arguments)]
    pub fn new<O, K, V>(
        key: impl AsRef<str>,
        class: AutomationClass,
        impact: SemanticImpact,
        authority: AuthorityContext,
        target_origin: Option<usize>,
        operations: O,
        required: K,
        receipts: V,
        rank: u32,
    ) -> Result<Self, DiagnosticError>
    where
        O: IntoIterator<Item = Replacement>,
        K: IntoIterator<Item = ValidationKind>,
        V: IntoIterator<Item = ValidationReceipt>,
    {
        if class == AutomationClass::MachineSafe && impact != SemanticImpact::Preserving {
            return Err(DiagnosticError::new("machine_safe_nonpreserving"));
        }
        let mut operations = operations.into_iter().collect::<Vec<_>>();
        if operations.is_empty() {
            return Err(DiagnosticError::new("empty_repair"));
        }
        operations.sort_by(|left, right| {
            (left.document.identity(), left.span.start, left.span.end).cmp(&(
                right.document.identity(),
                right.span.start,
                right.span.end,
            ))
        });
        for pair in operations.windows(2) {
            if pair[0].document.identity() == pair[1].document.identity()
                && pair[0].span.end > pair[1].span.start
            {
                return Err(DiagnosticError::new("overlapping_operations"));
            }
        }
        let mut required = required.into_iter().collect::<Vec<_>>();
        required.sort();
        required.dedup();
        let mut receipts = receipts.into_iter().collect::<Vec<_>>();
        receipts.sort_by(|left, right| left.kind.cmp(&right.kind));
        if receipts.windows(2).any(|pair| pair[0].kind == pair[1].kind) {
            return Err(DiagnosticError::new("duplicate_validation"));
        }
        Ok(Self {
            key: SafeToken::new(key)?,
            class,
            impact,
            authority,
            target_origin,
            operations: operations.into_boxed_slice(),
            required: required.into_boxed_slice(),
            receipts: receipts.into_boxed_slice(),
            rank,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepairClaim {
    id: String,
    key: SafeToken,
    class: AutomationClass,
    impact: SemanticImpact,
    state: RepairState,
    target_origin: Option<usize>,
    operations: Box<[Replacement]>,
    required: Box<[ValidationKind]>,
    receipts: Box<[ValidationReceipt]>,
    rank: u32,
}

impl RepairClaim {
    pub fn key(&self) -> &str {
        self.key.as_str()
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn class(&self) -> AutomationClass {
        self.class
    }

    pub const fn impact(&self) -> SemanticImpact {
        self.impact
    }

    pub const fn state(&self) -> RepairState {
        self.state
    }

    pub const fn is_machine_applicable(&self) -> bool {
        matches!(self.class, AutomationClass::MachineSafe)
            && matches!(self.impact, SemanticImpact::Preserving)
            && matches!(self.state, RepairState::Ready)
    }

    pub fn operations(&self) -> &[Replacement] {
        &self.operations
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    id: String,
    key: SafeToken,
    code: SafeToken,
    severity: Severity,
    phase: Phase,
    category: SafeToken,
    rules: Box<[SafeToken]>,
    primary: usize,
    related: Box<[RelatedOrigin]>,
    facts: Box<[Fact]>,
    causes: Box<[String]>,
    explanation: Completeness,
    repair_ids: Box<[String]>,
    message: Message,
}

impl Diagnostic {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn key(&self) -> &str {
        self.key.as_str()
    }

    pub fn code(&self) -> &str {
        self.code.as_str()
    }

    pub const fn severity(&self) -> Severity {
        self.severity
    }

    pub const fn phase(&self) -> Phase {
        self.phase
    }

    pub const fn primary_origin(&self) -> usize {
        self.primary
    }

    pub fn causes(&self) -> &[String] {
        &self.causes
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SuppressedCascade {
    code: SafeToken,
    origin: usize,
    cause_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticReport {
    id: String,
    authority: AuthorityContext,
    scope: AnalysisScope,
    documents: Box<[DocumentSnapshot]>,
    limits: ReportLimits,
    work_used: WorkUsed,
    completeness: Completeness,
    origins: Box<[Origin]>,
    diagnostics: Box<[Diagnostic]>,
    suppressions: Box<[SuppressedCascade]>,
    repairs: Box<[RepairClaim]>,
    export_policy: ExportPolicy,
}

impl DiagnosticReport {
    pub const fn schema(&self) -> &'static str {
        REPORT_SCHEMA
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn authority(&self) -> &AuthorityContext {
        &self.authority
    }

    pub fn documents(&self) -> &[DocumentSnapshot] {
        &self.documents
    }

    pub fn completeness(&self) -> &Completeness {
        &self.completeness
    }

    pub fn origins(&self) -> &[Origin] {
        &self.origins
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub fn suppressions(&self) -> &[SuppressedCascade] {
        &self.suppressions
    }

    pub fn repairs(&self) -> &[RepairClaim] {
        &self.repairs
    }

    pub fn repair(&self, key: &str) -> Option<&RepairClaim> {
        self.repairs.iter().find(|repair| repair.key() == key)
    }

    pub const fn work_used(&self) -> WorkUsed {
        self.work_used
    }

    pub fn implies_no_more_diagnostics(&self) -> bool {
        self.completeness.is_complete()
    }
}

#[derive(Clone, Debug)]
pub struct ReportBuilder {
    authority: AuthorityContext,
    scope: AnalysisScope,
    documents: Box<[DocumentInput]>,
    completeness: Completeness,
    limits: ReportLimits,
    export_policy: ExportPolicy,
    origins: Vec<Origin>,
    diagnostics: Vec<DiagnosticDraft>,
    suppressions: Vec<SuppressedDraft>,
    repairs: Vec<RepairDraft>,
}

impl ReportBuilder {
    pub fn new<I>(
        authority: AuthorityContext,
        scope: AnalysisScope,
        documents: I,
        completeness: Completeness,
        limits: ReportLimits,
        export_policy: ExportPolicy,
    ) -> Result<Self, DiagnosticError>
    where
        I: IntoIterator<Item = DocumentInput>,
    {
        let mut documents = documents.into_iter().collect::<Vec<_>>();
        documents.sort_by(|left, right| left.snapshot.identity().cmp(right.snapshot.identity()));
        if documents.is_empty()
            || documents.len() as u64 > limits.documents
            || documents
                .windows(2)
                .any(|pair| pair[0].snapshot.identity() == pair[1].snapshot.identity())
        {
            return Err(DiagnosticError::new("invalid_document_scope"));
        }
        Ok(Self {
            authority,
            scope,
            documents: documents.into_boxed_slice(),
            completeness,
            limits,
            export_policy,
            origins: Vec::new(),
            diagnostics: Vec::new(),
            suppressions: Vec::new(),
            repairs: Vec::new(),
        })
    }

    pub fn push_origin(&mut self, origin: Origin) -> Result<usize, DiagnosticError> {
        charge(self.origins.len(), self.limits.origins, "origin_limit")?;
        match &origin.0 {
            OriginKind::Primary { document, span, .. } => {
                let snapshot = self
                    .documents
                    .iter()
                    .find(|input| input.snapshot.identity() == document.as_str())
                    .ok_or_else(|| DiagnosticError::new("unknown_origin_document"))?;
                if span.end > snapshot.snapshot.byte_length {
                    return Err(DiagnosticError::new("origin_out_of_bounds"));
                }
            }
            OriginKind::Derived { rule, inputs } => {
                if !known_rule(rule.as_str())
                    || inputs.iter().any(|input| *input >= self.origins.len())
                {
                    return Err(DiagnosticError::new("invalid_derived_origin"));
                }
            }
        }
        let index = self.origins.len();
        self.origins.push(origin);
        Ok(index)
    }

    pub fn push_diagnostic(&mut self, diagnostic: DiagnosticDraft) -> Result<(), DiagnosticError> {
        charge(
            self.diagnostics.len(),
            self.limits.diagnostics,
            "diagnostic_limit",
        )?;
        if self
            .diagnostics
            .iter()
            .any(|other| other.key == diagnostic.key)
        {
            return Err(DiagnosticError::new("duplicate_diagnostic_key"));
        }
        self.diagnostics.push(diagnostic);
        Ok(())
    }

    pub fn push_suppression(
        &mut self,
        suppression: SuppressedDraft,
    ) -> Result<(), DiagnosticError> {
        charge(
            self.suppressions.len(),
            self.limits.suppressions,
            "suppression_limit",
        )?;
        self.suppressions.push(suppression);
        Ok(())
    }

    pub fn push_repair(&mut self, repair: RepairDraft) -> Result<(), DiagnosticError> {
        charge(self.repairs.len(), self.limits.repairs, "repair_limit")?;
        if self.repairs.iter().any(|other| other.key == repair.key) {
            return Err(DiagnosticError::new("duplicate_repair_key"));
        }
        self.repairs.push(repair);
        Ok(())
    }

    pub fn publish(self) -> Result<DiagnosticReport, DiagnosticError> {
        validate_origins(&self.origins, &self.limits)?;
        let repairs = build_repairs(
            self.repairs,
            &self.authority,
            &self.documents,
            &self.origins,
            &self.completeness,
            &self.limits,
        )?;
        let (diagnostics, by_key) = build_diagnostics(
            self.diagnostics,
            &self.authority,
            &self.documents,
            &self.origins,
            &repairs,
            &self.limits,
        )?;
        let suppressions =
            build_suppressions(self.suppressions, &self.origins, &by_key, &self.limits)?;
        let work_used = calculate_work(
            &self.documents,
            &self.origins,
            &diagnostics,
            &suppressions,
            &repairs,
            &self.limits,
        )?;
        let snapshots = self
            .documents
            .iter()
            .map(DocumentInput::snapshot)
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let id = report_identity(
            &self.authority,
            &self.scope,
            &snapshots,
            &self.completeness,
            &diagnostics,
            &suppressions,
            &repairs,
            self.export_policy,
        )?;
        Ok(DiagnosticReport {
            id,
            authority: self.authority,
            scope: self.scope,
            documents: snapshots,
            limits: self.limits,
            work_used,
            completeness: self.completeness,
            origins: self.origins.into_boxed_slice(),
            diagnostics: diagnostics.into_boxed_slice(),
            suppressions: suppressions.into_boxed_slice(),
            repairs: repairs.into_boxed_slice(),
            export_policy: self.export_policy,
        })
    }
}

fn charge(current: usize, limit: u64, error: &'static str) -> Result<(), DiagnosticError> {
    let attempted = checked_count(current)?
        .checked_add(1)
        .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
    if attempted > limit {
        Err(DiagnosticError::new(error))
    } else {
        Ok(())
    }
}

fn known_rule(id: &str) -> bool {
    RULES.iter().any(|rule| rule.id == id)
}

fn known_diagnostic(code: &str) -> bool {
    DIAGNOSTICS.iter().any(|diagnostic| diagnostic.code == code)
}

fn validate_origins(origins: &[Origin], limits: &ReportLimits) -> Result<(), DiagnosticError> {
    let mut edges = 0_u64;
    let mut depth = Vec::<u64>::with_capacity(origins.len());
    for (index, origin) in origins.iter().enumerate() {
        match &origin.0 {
            OriginKind::Primary { .. } => depth.push(1),
            OriginKind::Derived { inputs, .. } => {
                let mut maximum = 0;
                for input in inputs {
                    if *input >= index {
                        return Err(DiagnosticError::new("origin_cycle"));
                    }
                    maximum = maximum.max(depth[*input]);
                    edges = edges
                        .checked_add(1)
                        .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
                }
                let current = maximum
                    .checked_add(1)
                    .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
                if current > limits.nesting_depth || edges > limits.edges {
                    return Err(DiagnosticError::new("origin_limit"));
                }
                depth.push(current);
            }
        }
    }
    Ok(())
}

fn build_repairs(
    drafts: Vec<RepairDraft>,
    authority: &AuthorityContext,
    documents: &[DocumentInput],
    origins: &[Origin],
    report_completeness: &Completeness,
    limits: &ReportLimits,
) -> Result<Vec<RepairClaim>, DiagnosticError> {
    let mut claims = Vec::with_capacity(drafts.len());
    for draft in drafts {
        if draft
            .target_origin
            .is_some_and(|origin| origin >= origins.len())
        {
            return Err(DiagnosticError::new("unknown_repair_target"));
        }
        if checked_count(draft.operations.len())? > limits.operations
            || checked_count(draft.receipts.len())? > limits.validations
        {
            return Err(DiagnosticError::new("repair_limit"));
        }
        let authority_current = draft.authority == *authority;
        let operations_current = draft
            .operations
            .iter()
            .all(|operation| operation_current(operation, documents));
        let receipts_current = draft.receipts.iter().all(|receipt| {
            receipt.authority == *authority
                && receipt
                    .documents
                    .iter()
                    .all(|snapshot| snapshot_current(snapshot, documents))
        });
        let validations_complete = draft.required.iter().all(|required| {
            draft.receipts.iter().any(|receipt| {
                receipt.kind == *required && receipt.accepted && receipt.completeness.is_complete()
            })
        });
        let state = if draft.class == AutomationClass::Unsafe {
            RepairState::Unavailable
        } else if !authority_current || !operations_current || !receipts_current {
            RepairState::Stale
        } else if !report_completeness.is_complete() || !validations_complete {
            RepairState::Unvalidated
        } else {
            RepairState::Ready
        };
        let id = repair_identity(&draft, state)?;
        claims.push(RepairClaim {
            id,
            key: draft.key,
            class: draft.class,
            impact: draft.impact,
            state,
            target_origin: draft.target_origin,
            operations: draft.operations,
            required: draft.required,
            receipts: draft.receipts,
            rank: draft.rank,
        });
    }
    claims.sort_by(|left, right| {
        (left.rank, left.id.as_str(), left.key.as_str()).cmp(&(
            right.rank,
            right.id.as_str(),
            right.key.as_str(),
        ))
    });
    Ok(claims)
}

fn snapshot_current(snapshot: &DocumentSnapshot, documents: &[DocumentInput]) -> bool {
    documents
        .iter()
        .any(|document| document.snapshot == *snapshot)
}

fn operation_current(operation: &Replacement, documents: &[DocumentInput]) -> bool {
    let Some(document) = documents
        .iter()
        .find(|document| document.snapshot.identity() == operation.document.identity())
    else {
        return false;
    };
    if document.snapshot != operation.document {
        return false;
    }
    let Ok(start) = usize::try_from(operation.span.start) else {
        return false;
    };
    let Ok(end) = usize::try_from(operation.span.end) else {
        return false;
    };
    document
        .bytes
        .get(start..end)
        .is_some_and(|bytes| HashValue::of_bytes(bytes) == operation.original_hash)
}

fn repair_identity(draft: &RepairDraft, state: RepairState) -> Result<String, DiagnosticError> {
    let mut transcript = Transcript::new("anvl-repair-claim-v1")?;
    transcript.authority(&draft.authority)?;
    transcript.text(draft.key.as_str())?;
    transcript.text(draft.class.as_str())?;
    transcript.text(draft.impact.as_str())?;
    transcript.text(state.as_str())?;
    transcript.optional_u64(draft.target_origin.map(|value| value as u64))?;
    for operation in &draft.operations {
        transcript.document(&operation.document)?;
        transcript.u64(operation.span.start)?;
        transcript.u64(operation.span.end)?;
        transcript.hash(operation.original_hash)?;
        transcript.bytes(&operation.replacement)?;
    }
    for required in &draft.required {
        transcript.text(required.label())?;
    }
    for receipt in &draft.receipts {
        transcript.hash(receipt.id)?;
    }
    Ok(transcript.finish().to_string())
}

fn build_diagnostics(
    drafts: Vec<DiagnosticDraft>,
    authority: &AuthorityContext,
    documents: &[DocumentInput],
    origins: &[Origin],
    repairs: &[RepairClaim],
    limits: &ReportLimits,
) -> Result<(Vec<Diagnostic>, BTreeMap<String, String>), DiagnosticError> {
    let mut indexes = BTreeMap::<String, usize>::new();
    for (index, draft) in drafts.iter().enumerate() {
        if !known_diagnostic(draft.code.as_str())
            || draft.rules.iter().any(|rule| !known_rule(rule.as_str()))
            || draft.primary >= origins.len()
            || draft
                .related
                .iter()
                .any(|related| related.origin >= origins.len())
            || draft
                .repair_keys
                .iter()
                .any(|key| !repairs.iter().any(|repair| repair.key == *key))
        {
            return Err(DiagnosticError::new("invalid_diagnostic_reference"));
        }
        for fact in &draft.facts {
            validate_fact_origins(fact, origins.len())?;
        }
        if checked_count(draft.facts.len())? > limits.facts
            || checked_count(draft.message.arguments.len())? > limits.message_arguments
        {
            return Err(DiagnosticError::new("diagnostic_limit"));
        }
        indexes.insert(draft.key.as_str().to_owned(), index);
    }

    let mut indegree = vec![0_usize; drafts.len()];
    let mut dependents = vec![Vec::<usize>::new(); drafts.len()];
    let mut edge_count = 0_u64;
    for (dependent, draft) in drafts.iter().enumerate() {
        let mut seen = BTreeSet::new();
        for cause in &draft.cause_keys {
            let cause = *indexes
                .get(cause.as_str())
                .ok_or_else(|| DiagnosticError::new("unknown_diagnostic_cause"))?;
            if !seen.insert(cause) {
                return Err(DiagnosticError::new("duplicate_diagnostic_cause"));
            }
            indegree[dependent] = indegree[dependent]
                .checked_add(1)
                .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
            dependents[cause].push(dependent);
            edge_count = edge_count
                .checked_add(1)
                .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
        }
    }
    if edge_count > limits.edges {
        return Err(DiagnosticError::new("causal_edge_limit"));
    }

    let mut order = Vec::with_capacity(drafts.len());
    let mut ready = (0..drafts.len())
        .filter(|index| indegree[*index] == 0)
        .collect::<Vec<_>>();
    while !ready.is_empty() {
        ready.sort_by(|left, right| diagnostic_order(&drafts[*right], &drafts[*left], origins));
        let current = ready.pop().expect("ready is nonempty");
        order.push(current);
        for dependent in &dependents[current] {
            indegree[*dependent] -= 1;
            if indegree[*dependent] == 0 {
                ready.push(*dependent);
            }
        }
    }
    if order.len() != drafts.len() {
        return Err(DiagnosticError::new("diagnostic_cause_cycle"));
    }

    let mut identities = BTreeMap::<String, String>::new();
    let mut result = Vec::with_capacity(drafts.len());
    for index in order {
        let draft = &drafts[index];
        let causes = draft
            .cause_keys
            .iter()
            .map(|key| {
                identities
                    .get(key.as_str())
                    .cloned()
                    .ok_or_else(|| DiagnosticError::new("cause_order_failure"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let repair_ids = draft
            .repair_keys
            .iter()
            .map(|key| {
                repairs
                    .iter()
                    .find(|repair| repair.key == *key)
                    .map(|repair| repair.id.clone())
                    .ok_or_else(|| DiagnosticError::new("unknown_repair"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let id = diagnostic_identity(draft, authority, documents, origins, &causes)?;
        identities.insert(draft.key.as_str().to_owned(), id.clone());
        result.push(Diagnostic {
            id,
            key: draft.key.clone(),
            code: draft.code.clone(),
            severity: draft.severity,
            phase: draft.phase,
            category: draft.category.clone(),
            rules: draft.rules.clone(),
            primary: draft.primary,
            related: draft.related.clone(),
            facts: draft.facts.clone(),
            causes: causes.into_boxed_slice(),
            explanation: draft.explanation.clone(),
            repair_ids: repair_ids.into_boxed_slice(),
            message: draft.message.clone(),
        });
    }
    Ok((result, identities))
}

fn validate_fact_origins(fact: &Fact, origin_count: usize) -> Result<(), DiagnosticError> {
    fn visit(value: &FactValue, origin_count: usize) -> Result<(), DiagnosticError> {
        match value {
            FactValue::Origin(index) if *index >= origin_count => {
                Err(DiagnosticError::new("unknown_fact_origin"))
            }
            FactValue::List(values) => {
                for value in values {
                    visit(value, origin_count)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
    visit(&fact.value, origin_count)
}

fn diagnostic_order(
    left: &DiagnosticDraft,
    right: &DiagnosticDraft,
    origins: &[Origin],
) -> Ordering {
    let left_origin = primary_sort_key(left.primary, origins);
    let right_origin = primary_sort_key(right.primary, origins);
    (left_origin, left.code.as_str(), left.key.as_str()).cmp(&(
        right_origin,
        right.code.as_str(),
        right.key.as_str(),
    ))
}

fn primary_sort_key(index: usize, origins: &[Origin]) -> (&str, u64, u64) {
    let mut index = index;
    loop {
        match &origins[index].0 {
            OriginKind::Primary { document, span, .. } => {
                return (document.as_str(), span.start, span.end);
            }
            OriginKind::Derived { inputs, .. } => index = inputs[0],
        }
    }
}

fn diagnostic_identity(
    draft: &DiagnosticDraft,
    authority: &AuthorityContext,
    documents: &[DocumentInput],
    origins: &[Origin],
    causes: &[String],
) -> Result<String, DiagnosticError> {
    let mut transcript = Transcript::new("anvl-diagnostic-v1")?;
    transcript.authority(authority)?;
    for document in documents {
        transcript.document(&document.snapshot)?;
    }
    transcript.text(draft.code.as_str())?;
    transcript.text(draft.phase.as_str())?;
    for rule in &draft.rules {
        transcript.text(rule.as_str())?;
    }
    transcript.origin(draft.primary, origins)?;
    for fact in &draft.facts {
        transcript.fact(fact)?;
    }
    for cause in causes {
        transcript.text(cause)?;
    }
    Ok(transcript.finish().to_string())
}

fn build_suppressions(
    drafts: Vec<SuppressedDraft>,
    origins: &[Origin],
    identities: &BTreeMap<String, String>,
    limits: &ReportLimits,
) -> Result<Vec<SuppressedCascade>, DiagnosticError> {
    if checked_count(drafts.len())? > limits.suppressions {
        return Err(DiagnosticError::new("suppression_limit"));
    }
    let mut result = Vec::with_capacity(drafts.len());
    for draft in drafts {
        if !known_diagnostic(draft.code.as_str()) || draft.origin >= origins.len() {
            return Err(DiagnosticError::new("invalid_suppression"));
        }
        let cause_id = identities
            .get(draft.cause_key.as_str())
            .cloned()
            .ok_or_else(|| DiagnosticError::new("unknown_suppression_cause"))?;
        result.push(SuppressedCascade {
            code: draft.code,
            origin: draft.origin,
            cause_id,
        });
    }
    result.sort_by(|left, right| {
        (
            primary_sort_key(left.origin, origins),
            left.code.as_str(),
            &left.cause_id,
        )
            .cmp(&(
                primary_sort_key(right.origin, origins),
                right.code.as_str(),
                &right.cause_id,
            ))
    });
    Ok(result)
}

fn calculate_work(
    documents: &[DocumentInput],
    origins: &[Origin],
    diagnostics: &[Diagnostic],
    suppressions: &[SuppressedCascade],
    repairs: &[RepairClaim],
    limits: &ReportLimits,
) -> Result<WorkUsed, DiagnosticError> {
    let mut work = WorkUsed {
        documents: checked_count(documents.len())?,
        diagnostics: checked_count(diagnostics.len())?,
        origins: checked_count(origins.len())?,
        suppressions: checked_count(suppressions.len())?,
        repairs: checked_count(repairs.len())?,
        ..WorkUsed::default()
    };
    let mut depths = Vec::with_capacity(origins.len());
    for origin in origins {
        match &origin.0 {
            OriginKind::Primary { .. } => depths.push(1_u64),
            OriginKind::Derived { inputs, .. } => {
                work.edges = work
                    .edges
                    .checked_add(checked_count(inputs.len())?)
                    .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
                depths.push(1 + inputs.iter().map(|index| depths[*index]).max().unwrap_or(0));
            }
        }
    }
    work.maximum_nesting_depth = depths.into_iter().max().unwrap_or(0);
    for diagnostic in diagnostics {
        for value in diagnostic
            .facts
            .iter()
            .map(|fact| &fact.value)
            .chain(diagnostic.message.arguments.iter())
        {
            work.maximum_nesting_depth = work
                .maximum_nesting_depth
                .max(checked_count(fact_depth(value, 0)?)?);
        }
        work.edges = work
            .edges
            .checked_add(checked_count(diagnostic.causes.len())?)
            .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
        work.facts = work
            .facts
            .checked_add(checked_count(diagnostic.facts.len())?)
            .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
        work.message_arguments = work
            .message_arguments
            .checked_add(checked_count(diagnostic.message.arguments.len())?)
            .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
    }
    for repair in repairs {
        work.operations = work
            .operations
            .checked_add(checked_count(repair.operations.len())?)
            .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
        work.validations = work
            .validations
            .checked_add(checked_count(repair.receipts.len())?)
            .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
    }
    work.canonical_bytes = canonical_size(documents, origins, diagnostics, suppressions, repairs)?;
    if work.edges > limits.edges
        || work.facts > limits.facts
        || work.operations > limits.operations
        || work.validations > limits.validations
        || work.message_arguments > limits.message_arguments
        || work.maximum_nesting_depth > limits.nesting_depth
        || work.canonical_bytes > limits.canonical_bytes
    {
        return Err(DiagnosticError::new("report_limit"));
    }
    Ok(work)
}

fn canonical_size(
    documents: &[DocumentInput],
    origins: &[Origin],
    diagnostics: &[Diagnostic],
    suppressions: &[SuppressedCascade],
    repairs: &[RepairClaim],
) -> Result<u64, DiagnosticError> {
    let mut bytes = 256_u64;
    let mut add = |value: usize| -> Result<(), DiagnosticError> {
        bytes = bytes
            .checked_add(checked_count(value)?)
            .ok_or_else(|| DiagnosticError::new("counter_overflow"))?;
        Ok(())
    };
    for document in documents {
        add(document.snapshot.identity().len())?;
        add(48)?;
    }
    for origin in origins {
        match &origin.0 {
            OriginKind::Primary { document, .. } => add(document.as_str().len() + 64)?,
            OriginKind::Derived { rule, inputs } => {
                add(rule.as_str().len())?;
                add(inputs.len().saturating_mul(8))?;
            }
        }
    }
    for diagnostic in diagnostics {
        add(diagnostic.id.len() + diagnostic.key.as_str().len() + diagnostic.code().len())?;
        add(diagnostic.category.as_str().len() + diagnostic.message.template.as_str().len())?;
        for rule in &diagnostic.rules {
            add(rule.as_str().len())?;
        }
        for cause in &diagnostic.causes {
            add(cause.len())?;
        }
        for repair in &diagnostic.repair_ids {
            add(repair.len())?;
        }
        for fact in &diagnostic.facts {
            add(render_fact_value(&fact.value).len())?;
        }
        for argument in &diagnostic.message.arguments {
            add(render_fact_value(argument).len())?;
        }
    }
    for suppression in suppressions {
        add(suppression.code.as_str().len() + suppression.cause_id.len() + 8)?;
    }
    for repair in repairs {
        add(repair.id.len() + repair.key.as_str().len() + 32)?;
        for operation in &repair.operations {
            add(operation.replacement.len() + operation.document.identity().len() + 64)?;
        }
    }
    Ok(bytes)
}

#[allow(clippy::too_many_arguments)]
fn report_identity(
    authority: &AuthorityContext,
    scope: &AnalysisScope,
    documents: &[DocumentSnapshot],
    completeness: &Completeness,
    diagnostics: &[Diagnostic],
    suppressions: &[SuppressedCascade],
    repairs: &[RepairClaim],
    export_policy: ExportPolicy,
) -> Result<String, DiagnosticError> {
    let mut transcript = Transcript::new("anvl-diagnostic-report-v1")?;
    transcript.authority(authority)?;
    transcript.text(scope.mode.as_str())?;
    transcript.text(scope.view.as_str())?;
    for phase in &scope.phases {
        transcript.text(phase.as_str())?;
    }
    for root in &scope.roots {
        transcript.text(root.as_str())?;
    }
    for document in documents {
        transcript.document(document)?;
    }
    transcript.completeness(completeness)?;
    for diagnostic in diagnostics {
        transcript.text(&diagnostic.id)?;
    }
    for suppression in suppressions {
        transcript.text(suppression.code.as_str())?;
        transcript.u64(suppression.origin as u64)?;
        transcript.text(&suppression.cause_id)?;
    }
    for repair in repairs {
        transcript.text(&repair.id)?;
    }
    transcript.text(export_policy.as_str())?;
    Ok(transcript.finish().to_string())
}

struct Transcript {
    hasher: Sha256,
}

impl Transcript {
    fn new(domain: &str) -> Result<Self, DiagnosticError> {
        let mut result = Self {
            hasher: Sha256::new(),
        };
        result.text("anvl-framed-sha256/1")?;
        result.text(domain)?;
        Ok(result)
    }

    fn frame(&mut self, tag: u8, bytes: &[u8]) -> Result<(), DiagnosticError> {
        let length = u32::try_from(bytes.len())
            .map_err(|_| DiagnosticError::new("identity_field_too_large"))?;
        self.hasher.update([tag]);
        self.hasher.update(length.to_be_bytes());
        self.hasher.update(bytes);
        Ok(())
    }

    fn text(&mut self, value: &str) -> Result<(), DiagnosticError> {
        self.frame(1, value.as_bytes())
    }

    fn bytes(&mut self, value: &[u8]) -> Result<(), DiagnosticError> {
        self.frame(2, value)
    }

    fn hash(&mut self, value: HashValue) -> Result<(), DiagnosticError> {
        self.frame(3, &value.bytes())
    }

    fn u64(&mut self, value: u64) -> Result<(), DiagnosticError> {
        self.frame(4, &value.to_be_bytes())
    }

    fn optional_u64(&mut self, value: Option<u64>) -> Result<(), DiagnosticError> {
        match value {
            Some(value) => {
                self.bool(true)?;
                self.u64(value)
            }
            None => self.bool(false),
        }
    }

    fn bool(&mut self, value: bool) -> Result<(), DiagnosticError> {
        self.frame(5, &[u8::from(value)])
    }

    fn authority(&mut self, authority: &AuthorityContext) -> Result<(), DiagnosticError> {
        self.hash(authority.specification_graph)?;
        self.hash(authority.rule_set)?;
        self.hash(authority.diagnostic_registry)?;
        self.hash(authority.schema_set)?;
        self.text(authority.edition())
    }

    fn document(&mut self, document: &DocumentSnapshot) -> Result<(), DiagnosticError> {
        self.text(document.identity())?;
        self.u64(document.version)?;
        self.hash(document.content_hash)?;
        self.u64(document.byte_length)
    }

    fn completeness(&mut self, completeness: &Completeness) -> Result<(), DiagnosticError> {
        self.text(completeness.status.as_str())?;
        self.text(completeness.reason.as_str())?;
        self.text(completeness.minimality.as_str())?;
        if let Minimality::Certified(certificate) = &completeness.minimality {
            self.text(certificate.as_str())?;
        }
        if let Some(limit) = &completeness.limit {
            self.text(limit.as_str())?;
        }
        self.optional_u64(completeness.limit_value)?;
        self.optional_u64(completeness.used)?;
        for omission in &completeness.omissions {
            self.text(omission.as_str())?;
        }
        Ok(())
    }

    fn origin(&mut self, index: usize, origins: &[Origin]) -> Result<(), DiagnosticError> {
        match &origins[index].0 {
            OriginKind::Primary {
                document,
                span,
                anchor,
            } => {
                self.text("primary")?;
                self.text(document.as_str())?;
                self.u64(span.start)?;
                self.u64(span.end)?;
                if let Some(anchor) = anchor {
                    self.text(anchor.tag())?;
                    match anchor {
                        SemanticAnchor::Declaration(ordinal) => self.u64(*ordinal)?,
                        SemanticAnchor::Syntax(hash)
                        | SemanticAnchor::Expression(hash)
                        | SemanticAnchor::Binder(hash)
                        | SemanticAnchor::Symbol(hash)
                        | SemanticAnchor::Subject(hash)
                        | SemanticAnchor::VerifiedOperation(hash) => self.hash(*hash)?,
                    }
                }
            }
            OriginKind::Derived { rule, inputs } => {
                self.text("derived")?;
                self.text(rule.as_str())?;
                for input in inputs {
                    self.u64(*input as u64)?;
                }
            }
        }
        Ok(())
    }

    fn fact(&mut self, fact: &Fact) -> Result<(), DiagnosticError> {
        self.text(match fact.kind {
            FactKind::Complete => "complete",
            FactKind::ParameterOrdinal => "parameter_ordinal",
            FactKind::CausalCount => "causal_count",
            FactKind::ExpectedType => "expected_type",
            FactKind::ActualType => "actual_type",
            FactKind::ExpectedToken => "expected_token",
            FactKind::FoundToken => "found_token",
            FactKind::EffectExcess => "effect_excess",
            FactKind::AccessMode => "access_mode",
            FactKind::Place => "place",
            FactKind::Symbol => "symbol",
            FactKind::Subject => "subject",
            FactKind::RelatedOrigin => "related_origin",
            FactKind::VariantWitness => "variant_witness",
            FactKind::Limit => "limit",
            FactKind::Incident => "incident",
            FactKind::Reason => "reason",
        })?;
        self.fact_value(&fact.value)
    }

    fn fact_value(&mut self, value: &FactValue) -> Result<(), DiagnosticError> {
        match value {
            FactValue::Boolean(value) => {
                self.text("boolean")?;
                self.bool(*value)
            }
            FactValue::Integer(value) => {
                self.text("integer")?;
                self.frame(6, &value.to_be_bytes())
            }
            FactValue::StableToken(value)
            | FactValue::DiagnosticCode(value)
            | FactValue::TokenKind(value)
            | FactValue::AccessMode(value)
            | FactValue::Place(value)
            | FactValue::VariantWitness(value) => {
                self.text("token")?;
                self.text(value.as_str())
            }
            FactValue::CanonicalType(value) => {
                self.text("canonical_type")?;
                self.text(value)
            }
            FactValue::EffectSet(values) => {
                self.text("effect_set")?;
                for value in values {
                    self.text(value.as_str())?;
                }
                Ok(())
            }
            FactValue::Symbol(value) | FactValue::Subject(value) => {
                self.text("digest")?;
                self.hash(*value)
            }
            FactValue::Origin(value) => {
                self.text("origin")?;
                self.u64(*value as u64)
            }
            FactValue::Limit {
                resource,
                limit,
                used,
            } => {
                self.text("limit")?;
                self.text(resource.as_str())?;
                self.u64(*limit)?;
                self.u64(*used)
            }
            FactValue::List(values) => {
                self.text("list")?;
                for value in values {
                    self.fact_value(value)?;
                }
                Ok(())
            }
        }
    }

    fn finish(self) -> HashValue {
        HashValue(self.hasher.finalize().into())
    }
}

pub fn escape_presentation(value: &str) -> String {
    let mut result = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\r' => result.push_str("\\r"),
            '\n' => result.push_str("\\n"),
            '\t' => result.push_str("\\t"),
            '\\' => result.push_str("\\\\"),
            character if character.is_control() => {
                use fmt::Write as _;
                let _ = write!(result, "\\u{{{:04x}}}", character as u32);
            }
            character => result.push(character),
        }
    }
    result
}

pub fn render_message(diagnostic: &Diagnostic, _locale: &str) -> String {
    let mut result = diagnostic.message.template.as_str().to_owned();
    for argument in &diagnostic.message.arguments {
        result.push(' ');
        result.push_str(&escape_presentation(&render_fact_value(argument)));
    }
    result
}

fn render_fact_value(value: &FactValue) -> String {
    match value {
        FactValue::Boolean(value) => value.to_string(),
        FactValue::Integer(value) => value.to_string(),
        FactValue::StableToken(value)
        | FactValue::DiagnosticCode(value)
        | FactValue::TokenKind(value)
        | FactValue::AccessMode(value)
        | FactValue::Place(value)
        | FactValue::VariantWitness(value) => value.as_str().to_owned(),
        FactValue::CanonicalType(value) => value.to_string(),
        FactValue::EffectSet(values) => values
            .iter()
            .map(SafeToken::as_str)
            .collect::<Vec<_>>()
            .join(","),
        FactValue::Symbol(value) | FactValue::Subject(value) => value.to_string(),
        FactValue::Origin(value) => value.to_string(),
        FactValue::Limit {
            resource,
            limit,
            used,
        } => format!("{}:{used}/{limit}", resource.as_str()),
        FactValue::List(values) => values
            .iter()
            .map(render_fact_value)
            .collect::<Vec<_>>()
            .join(","),
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PositionEncoding {
    Utf8,
    Utf16,
    Utf32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    pub line: u32,
    pub character: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AdapterLoss {
    AuthoritativeByteSpan,
    AuthorityContext,
    CausalCompleteness,
    Minimality,
    RepairValidation,
    RedactionReceipt,
    DocumentVersion,
    CurrentRepairApplicability,
    CompleteCompilerValidation,
    ApplicationAuthority,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspRelatedInformation {
    role: String,
    range: Range,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspDiagnostic {
    code: String,
    severity: Severity,
    range: Range,
    message: String,
    data: String,
    related: Box<[LspRelatedInformation]>,
}

impl LspDiagnostic {
    pub const fn range(&self) -> Range {
        self.range
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspProjection {
    diagnostics: Box<[LspDiagnostic]>,
    losses: Box<[AdapterLoss]>,
    projected_bytes: u64,
}

impl LspProjection {
    pub fn diagnostics(&self) -> &[LspDiagnostic] {
        &self.diagnostics
    }

    pub fn losses(&self) -> &[AdapterLoss] {
        &self.losses
    }

    pub const fn projected_bytes(&self) -> u64 {
        self.projected_bytes
    }

    pub const fn authority_import_allowed(&self) -> bool {
        false
    }
}

pub fn project_lsp<I>(
    report: &DiagnosticReport,
    documents: I,
    encoding: PositionEncoding,
) -> Result<LspProjection, DiagnosticError>
where
    I: IntoIterator<Item = DocumentInput>,
{
    let documents = documents.into_iter().collect::<Vec<_>>();
    for expected in &report.documents {
        if !documents
            .iter()
            .any(|document| document.snapshot == *expected)
            || documents.iter().any(|document| {
                document.snapshot.identity() == expected.identity()
                    && document.snapshot != *expected
            })
        {
            return Err(DiagnosticError::new("stale_snapshot"));
        }
    }
    let mut diagnostics = Vec::with_capacity(report.diagnostics.len());
    for diagnostic in &report.diagnostics {
        let (document, span) = report.primary_source(diagnostic.primary)?;
        let input = documents
            .iter()
            .find(|input| input.snapshot.identity() == document)
            .ok_or_else(|| DiagnosticError::new("missing_snapshot"))?;
        let range = span_to_range(input.bytes(), span, encoding)?;
        let mut related = Vec::with_capacity(diagnostic.related.len());
        for relation in &diagnostic.related {
            let (document, span) = report.primary_source(relation.origin)?;
            let input = documents
                .iter()
                .find(|input| input.snapshot.identity() == document)
                .ok_or_else(|| DiagnosticError::new("missing_snapshot"))?;
            related.push(LspRelatedInformation {
                role: relation.role.as_str().to_owned(),
                range: span_to_range(input.bytes(), span, encoding)?,
            });
        }
        diagnostics.push(LspDiagnostic {
            code: diagnostic.code().to_owned(),
            severity: diagnostic.severity,
            range,
            message: render_message(diagnostic, "en"),
            data: format!("{}:{}", report.id, diagnostic.id),
            related: related.into_boxed_slice(),
        });
    }
    let mut projection = LspProjection {
        diagnostics: diagnostics.into_boxed_slice(),
        losses: Box::new([
            AdapterLoss::AuthoritativeByteSpan,
            AdapterLoss::AuthorityContext,
            AdapterLoss::CausalCompleteness,
            AdapterLoss::Minimality,
            AdapterLoss::RepairValidation,
            AdapterLoss::RedactionReceipt,
        ]),
        projected_bytes: 0,
    };
    let projected_bytes = projection
        .diagnostics
        .iter()
        .try_fold(0_u64, |total, diagnostic| {
            total
                .checked_add(checked_count(
                    diagnostic.code.len() + diagnostic.message.len() + diagnostic.data.len() + 32,
                )?)
                .ok_or_else(|| DiagnosticError::new("counter_overflow"))
        })?;
    if projected_bytes > report.limits.projected_bytes {
        return Err(DiagnosticError::new("projection_limit"));
    }
    projection.projected_bytes = projected_bytes;
    Ok(projection)
}

impl DiagnosticReport {
    fn primary_source(&self, mut index: usize) -> Result<(&str, ByteSpan), DiagnosticError> {
        loop {
            match &self
                .origins
                .get(index)
                .ok_or_else(|| DiagnosticError::new("unknown_origin"))?
                .0
            {
                OriginKind::Primary { document, span, .. } => {
                    return Ok((document.as_str(), *span));
                }
                OriginKind::Derived { inputs, .. } => index = inputs[0],
            }
        }
    }
}

fn span_to_range(
    bytes: &[u8],
    span: ByteSpan,
    encoding: PositionEncoding,
) -> Result<Range, DiagnosticError> {
    let text = std::str::from_utf8(bytes).map_err(|_| DiagnosticError::new("invalid_utf8"))?;
    let start = usize::try_from(span.start).map_err(|_| DiagnosticError::new("range_overflow"))?;
    let end = usize::try_from(span.end).map_err(|_| DiagnosticError::new("range_overflow"))?;
    if end > bytes.len() || !text.is_char_boundary(start) || !text.is_char_boundary(end) {
        return Err(DiagnosticError::new("invalid_text_boundary"));
    }
    Ok(Range {
        start: offset_position(text, start, encoding)?,
        end: offset_position(text, end, encoding)?,
    })
}

fn offset_position(
    text: &str,
    offset: usize,
    encoding: PositionEncoding,
) -> Result<Position, DiagnosticError> {
    let bytes = text.as_bytes();
    if offset > 0 && bytes[offset - 1] == b'\r' && bytes.get(offset) == Some(&b'\n') {
        return Err(DiagnosticError::new("invalid_text_boundary"));
    }
    let prefix = &text[..offset];
    let mut line = 0_usize;
    let mut line_start = 0;
    for (index, byte) in prefix.bytes().enumerate() {
        if byte == b'\r' || byte == b'\n' {
            if byte == b'\r' || index == 0 || bytes[index - 1] != b'\r' {
                line += 1;
            }
            line_start = index + 1;
        }
    }
    let line_text = &prefix[line_start..];
    let character = match encoding {
        PositionEncoding::Utf8 => checked_count(line_text.len())?,
        PositionEncoding::Utf16 => checked_count(line_text.encode_utf16().count())?,
        PositionEncoding::Utf32 => checked_count(line_text.chars().count())?,
    };
    Ok(Position {
        line: u32::try_from(line).map_err(|_| DiagnosticError::new("position_overflow"))?,
        character: u32::try_from(character)
            .map_err(|_| DiagnosticError::new("position_overflow"))?,
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SarifFix {
    repair_id: String,
    operations: Box<[Replacement]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SarifResult {
    rule_id: String,
    message: String,
    fingerprint: String,
    fixes: Box<[SarifFix]>,
}

impl SarifResult {
    pub fn fixes(&self) -> &[SarifFix] {
        &self.fixes
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SarifProjection {
    results: Box<[SarifResult]>,
    losses: Box<[AdapterLoss]>,
    projected_bytes: u64,
}

impl SarifProjection {
    pub fn results(&self) -> &[SarifResult] {
        &self.results
    }

    pub fn losses(&self) -> &[AdapterLoss] {
        &self.losses
    }

    pub const fn projected_bytes(&self) -> u64 {
        self.projected_bytes
    }

    pub const fn authority_import_allowed(&self) -> bool {
        false
    }
}

pub fn project_sarif(
    report: &DiagnosticReport,
    include_safe_fixes: bool,
) -> Result<SarifProjection, DiagnosticError> {
    let results = report
        .diagnostics
        .iter()
        .map(|diagnostic| {
            let fixes = report
                .repairs
                .iter()
                .filter(|repair| {
                    include_safe_fixes
                        && repair.is_machine_applicable()
                        && diagnostic.repair_ids.contains(&repair.id)
                })
                .map(|repair| SarifFix {
                    repair_id: repair.id.clone(),
                    operations: repair.operations.clone(),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            SarifResult {
                rule_id: diagnostic.code().to_owned(),
                message: render_message(diagnostic, "en"),
                fingerprint: diagnostic.id.clone(),
                fixes,
            }
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let mut projection = SarifProjection {
        results,
        losses: Box::new([
            AdapterLoss::DocumentVersion,
            AdapterLoss::AuthorityContext,
            AdapterLoss::CurrentRepairApplicability,
            AdapterLoss::CompleteCompilerValidation,
            AdapterLoss::ApplicationAuthority,
        ]),
        projected_bytes: 0,
    };
    let projected_bytes = projection.results.iter().try_fold(0_u64, |total, result| {
        let fixes = result.fixes.iter().try_fold(0_u64, |total, fix| {
            let operation_bytes = fix.operations.iter().try_fold(0_u64, |total, operation| {
                total
                    .checked_add(checked_count(operation.replacement.len() + 64)?)
                    .ok_or_else(|| DiagnosticError::new("counter_overflow"))
            })?;
            total
                .checked_add(checked_count(fix.repair_id.len())?)
                .and_then(|value| value.checked_add(operation_bytes))
                .ok_or_else(|| DiagnosticError::new("counter_overflow"))
        })?;
        total
            .checked_add(checked_count(
                result.rule_id.len() + result.message.len() + result.fingerprint.len() + 32,
            )?)
            .and_then(|value| value.checked_add(fixes))
            .ok_or_else(|| DiagnosticError::new("counter_overflow"))
    })?;
    if projected_bytes > report.limits.projected_bytes {
        return Err(DiagnosticError::new("projection_limit"));
    }
    projection.projected_bytes = projected_bytes;
    Ok(projection)
}
