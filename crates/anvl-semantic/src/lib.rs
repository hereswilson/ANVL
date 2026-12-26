#![forbid(unsafe_code)]

//! Bounded typed-semantic graph materialization for ANVL Core-0.

#[cfg(test)]
mod parallel_materialization_tests;

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::{error::Error, fmt};

use anvl_diagnostic::{
    Completeness as DiagnosticCompleteness, DiagnosticDraft, DiagnosticError, Fact, FactKind,
    FactValue, HashValue as DiagnosticHash, Message as DiagnosticMessage, Phase as DiagnosticPhase,
    Severity as DiagnosticSeverity,
};
use anvl_resolve::{
    DeclarationKind as ResolvedDeclarationKind, ModuleInput, ResolvedGraph, ResolvedModule,
};
use anvl_spec::{SyntaxKind, TokenKind};
use anvl_syntax::{
    LeafKind, LexLimits, NodeKind, NormalizedValue, SourceText, SyntaxNodeView as SyntaxNode, lex,
};
use anvl_type::{CanonicalType, Effect, MAX_TYPE_PARTS, ParameterMode, PrimitiveType};
use anvl_type::{
    CheckedDeclarationPayload, CheckedDeclarationShape, CheckedGraph, CheckedOperationKind,
};
use sha2::{Digest, Sha256};

/// Incremental SHA-256 for bootstrap evidence only. This is not an ANVL semantic
/// identity, digest domain, serialization contract or authentication mechanism.
/// Reuses the existing dependency without adding a runtime dependency edge.
#[derive(Default)]
pub struct BootstrapSha256(Sha256);

impl BootstrapSha256 {
    pub fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    pub fn finish(self) -> [u8; 32] {
        self.0.finalize().into()
    }
}

const DIGEST_SCHEMA: &str = "anvl-digest/1";
const HASH_SCHEMA: &str = "anvl-semantic-hash/1";
const HASH_ALGORITHM: &str = "sha256";
#[cfg(test)]
mod identity_vectors;
#[cfg(test)]
mod span_index_tests;
const KNOWN_DOMAINS: &[&str] = &[
    "node-v1",
    "definition-v1",
    "recursive-component-v1",
    "definition-v2",
    "recursive-component-v2",
    "core0-source-interface-v1",
    "anvl-rule-set-v1",
    "anvl-semantic-configuration-v1",
    "agent-projection-v1",
];

#[derive(Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DigestDescriptor {
    // Identities are immutable. Sharing their fields keeps runtime slots small
    // and avoids four string allocations on every node/binder/value clone.
    // Arc preserves Send/Sync; derived comparisons still compare field content.
    fields: Arc<DigestFields>,
}

struct DigestFields {
    domain: &'static str,
    hexadecimal: [u8; 64],
}

impl PartialEq for DigestFields {
    fn eq(&self, other: &Self) -> bool {
        self.domain == other.domain && self.hexadecimal == other.hexadecimal
    }
}
impl Eq for DigestFields {}
impl PartialOrd for DigestFields {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for DigestFields {
    fn cmp(&self, other: &Self) -> Ordering {
        self.domain
            .cmp(other.domain)
            .then_with(|| self.hexadecimal.cmp(&other.hexadecimal))
    }
}
impl Hash for DigestFields {
    fn hash<H: Hasher>(&self, state: &mut H) {
        DIGEST_SCHEMA.hash(state);
        self.domain.hash(state);
        HASH_ALGORITHM.hash(state);
        std::str::from_utf8(&self.hexadecimal)
            .expect("hexadecimal is ASCII")
            .hash(state);
    }
}

impl DigestDescriptor {
    pub fn parse(
        schema: &str,
        domain: &str,
        algorithm: &str,
        digest: &str,
    ) -> Result<Self, SemanticError> {
        if schema != DIGEST_SCHEMA
            || algorithm != HASH_ALGORITHM
            || digest.len() != 64
            || !digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(SemanticError::InvalidDigest);
        }
        let nibble = |byte: u8| {
            if byte <= b'9' {
                byte - b'0'
            } else {
                byte - b'a' + 10
            }
        };
        let mut raw = [0; 32];
        for (slot, pair) in raw.iter_mut().zip(digest.as_bytes().as_chunks::<2>().0) {
            *slot = (nibble(pair[0]) << 4) | nibble(pair[1]);
        }
        Self::from_digest(domain, raw)
    }

    fn from_digest(domain: &str, digest: [u8; 32]) -> Result<Self, SemanticError> {
        let domain = KNOWN_DOMAINS
            .iter()
            .copied()
            .find(|known| *known == domain)
            .ok_or(SemanticError::InvalidDigest)?;
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut hexadecimal = [0; 64];
        for (index, byte) in digest.iter().enumerate() {
            hexadecimal[index * 2] = HEX[usize::from(byte >> 4)];
            hexadecimal[index * 2 + 1] = HEX[usize::from(byte & 15)];
        }
        Ok(Self {
            fields: Arc::new(DigestFields {
                domain,
                hexadecimal,
            }),
        })
    }

    pub fn schema(&self) -> &str {
        DIGEST_SCHEMA
    }
    pub fn domain(&self) -> &str {
        self.fields.domain
    }
    pub fn algorithm(&self) -> &str {
        HASH_ALGORITHM
    }
    pub fn digest(&self) -> &str {
        std::str::from_utf8(&self.fields.hexadecimal).expect("hexadecimal is ASCII")
    }

    fn write_hexadecimal(&self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&self.fields.hexadecimal);
    }

    fn transcript_len(&self) -> usize {
        16 + DIGEST_SCHEMA.len() + self.domain().len() + HASH_ALGORITHM.len() + 64
    }

    fn write_transcript(&self, bytes: &mut Vec<u8>) {
        for value in [DIGEST_SCHEMA, self.domain(), HASH_ALGORITHM] {
            bytes.extend_from_slice(&(value.len() as u32).to_be_bytes());
            bytes.extend_from_slice(value.as_bytes());
        }
        bytes.extend_from_slice(&64_u32.to_be_bytes());
        self.write_hexadecimal(bytes);
    }

    pub fn qualified(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.schema(),
            self.domain(),
            self.algorithm(),
            self.digest()
        )
    }

    fn transcript_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.transcript_len());
        self.write_transcript(&mut bytes);
        bytes
    }
}

impl fmt::Debug for DigestDescriptor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DigestDescriptor")
            .field("schema", &self.schema())
            .field("domain", &self.domain())
            .field("algorithm", &self.algorithm())
            .field("digest", &self.digest())
            .finish()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HashContext {
    edition: Box<str>,
    semantic_schema: Box<str>,
    rule_set: DigestDescriptor,
    semantic_configuration: DigestDescriptor,
}

impl HashContext {
    pub fn new(
        edition: &str,
        semantic_schema: &str,
        rule_set: DigestDescriptor,
        semantic_configuration: DigestDescriptor,
    ) -> Result<Self, SemanticError> {
        if edition.is_empty()
            || semantic_schema.is_empty()
            || rule_set.domain() != "anvl-rule-set-v1"
            || semantic_configuration.domain() != "anvl-semantic-configuration-v1"
        {
            return Err(SemanticError::InvalidContext);
        }
        Ok(Self {
            edition: edition.into(),
            semantic_schema: semantic_schema.into(),
            rule_set,
            semantic_configuration,
        })
    }

    pub fn edition(&self) -> &str {
        &self.edition
    }

    pub fn semantic_schema(&self) -> &str {
        &self.semantic_schema
    }

    pub fn rule_set(&self) -> &DigestDescriptor {
        &self.rule_set
    }

    pub fn semantic_configuration(&self) -> &DigestDescriptor {
        &self.semantic_configuration
    }

    pub fn set_rule_set(&mut self, rule_set: DigestDescriptor) -> Result<(), SemanticError> {
        if rule_set.domain() != "anvl-rule-set-v1" {
            return Err(SemanticError::InvalidContext);
        }
        self.rule_set = rule_set;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SemanticLimits {
    max_definitions: usize,
    max_nodes: usize,
    max_child_edges: usize,
    max_property_bytes: usize,
    max_provenance_records: usize,
    max_provenance_edges: usize,
    max_scc_members: usize,
    max_scc_edges: usize,
    max_transcript_bytes: usize,
    max_decoder_bytes: usize,
    max_decoder_depth: usize,
    max_diagnostics: usize,
    max_projection_nodes: usize,
    max_explanation_bytes: usize,
}

impl SemanticLimits {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        max_definitions: usize,
        max_nodes: usize,
        max_child_edges: usize,
        max_property_bytes: usize,
        max_provenance_records: usize,
        max_provenance_edges: usize,
        max_scc_members: usize,
        max_scc_edges: usize,
        max_transcript_bytes: usize,
        max_decoder_bytes: usize,
        max_decoder_depth: usize,
        max_diagnostics: usize,
        max_projection_nodes: usize,
        max_explanation_bytes: usize,
    ) -> Result<Self, SemanticError> {
        if [
            max_definitions,
            max_nodes,
            max_child_edges,
            max_property_bytes,
            max_provenance_records,
            max_provenance_edges,
            max_scc_members,
            max_scc_edges,
            max_transcript_bytes,
            max_decoder_bytes,
            max_decoder_depth,
            max_diagnostics,
            max_projection_nodes,
            max_explanation_bytes,
        ]
        .contains(&0)
        {
            return Err(SemanticError::InvalidLimits);
        }
        Ok(Self {
            max_definitions,
            max_nodes,
            max_child_edges,
            max_property_bytes,
            max_provenance_records,
            max_provenance_edges,
            max_scc_members,
            max_scc_edges,
            max_transcript_bytes,
            max_decoder_bytes,
            max_decoder_depth,
            max_diagnostics,
            max_projection_nodes,
            max_explanation_bytes,
        })
    }

    pub const fn max_definitions(self) -> usize {
        self.max_definitions
    }

    pub const fn max_nodes(self) -> usize {
        self.max_nodes
    }

    pub const fn max_child_edges(self) -> usize {
        self.max_child_edges
    }

    pub const fn max_property_bytes(self) -> usize {
        self.max_property_bytes
    }

    pub const fn max_provenance_records(self) -> usize {
        self.max_provenance_records
    }

    pub const fn max_provenance_edges(self) -> usize {
        self.max_provenance_edges
    }

    pub const fn max_scc_members(self) -> usize {
        self.max_scc_members
    }

    pub const fn max_scc_edges(self) -> usize {
        self.max_scc_edges
    }

    pub const fn max_transcript_bytes(self) -> usize {
        self.max_transcript_bytes
    }

    pub const fn max_decoder_bytes(self) -> usize {
        self.max_decoder_bytes
    }

    pub const fn max_decoder_depth(self) -> usize {
        self.max_decoder_depth
    }

    pub const fn max_diagnostics(self) -> usize {
        self.max_diagnostics
    }

    pub const fn max_projection_nodes(self) -> usize {
        self.max_projection_nodes
    }

    pub const fn max_explanation_bytes(self) -> usize {
        self.max_explanation_bytes
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphLimit {
    Definitions,
    Nodes,
    ChildEdges,
    PropertyBytes,
    ProvenanceRecords,
    ProvenanceEdges,
    SccMembers,
    SccEdges,
    TranscriptBytes,
    DecoderBytes,
    DecoderDepth,
    Diagnostics,
    ProjectionNodes,
    ExplanationBytes,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SemanticError {
    InvalidDigest,
    InvalidContext,
    InvalidLimits,
    InvalidSourceOrigin,
    InvalidProvenance,
    InvalidNode,
    InvalidDefinition,
    DuplicateDefinition,
    MissingDependency,
    UnsupportedLevel,
    LimitExceeded(GraphLimit),
    IncompleteBuild,
}

impl fmt::Display for SemanticError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LimitExceeded(limit) => write!(formatter, "limit_exceeded:{limit:?}"),
            other => write!(formatter, "{}", format!("{other:?}").to_ascii_lowercase()),
        }
    }
}

impl Error for SemanticError {}

impl SemanticError {
    pub fn diagnostic_draft(
        &self,
        key: &str,
        origin: usize,
        completeness: DiagnosticCompleteness,
    ) -> Result<DiagnosticDraft, DiagnosticError> {
        let incident = DiagnosticHash::of_bytes(self.to_string().as_bytes());
        Ok(DiagnosticDraft::new(
            key,
            "I9001",
            DiagnosticSeverity::Error,
            DiagnosticPhase::Semantic,
            "internal_compiler_error",
            ["ENG-002"],
            origin,
            DiagnosticMessage::new("internal_compiler_error", [])?,
            completeness,
        )?
        .with_facts([Fact::new(FactKind::Incident, FactValue::Subject(incident))?]))
    }
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;

    #[test]
    fn contextual_float_payloads_have_literal_ieee_bytes() {
        for (literal, primitive, width, expected) in [
            ("1", PrimitiveType::F32, 32, &[0x3f, 0x80, 0x00, 0x00][..]),
            (
                "16777216",
                PrimitiveType::F32,
                32,
                &[0x4b, 0x80, 0x00, 0x00][..],
            ),
            (
                "1",
                PrimitiveType::F64,
                64,
                &[0x3f, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00][..],
            ),
            (
                "9007199254740992",
                PrimitiveType::F64,
                64,
                &[0x43, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00][..],
            ),
        ] {
            let source = SourceText::new(
                format!(
                    "module fixture; fn value() -> {} !{{}} {{ {literal} }}",
                    primitive.as_str()
                )
                .into_bytes(),
            );
            let lexical = lex(&source, LexLimits::new(1024)).unwrap();
            let parsed = anvl_syntax::parse(
                &source,
                &lexical,
                anvl_syntax::ParseLimits::new(
                    1024,
                    1024,
                    64,
                    anvl_syntax::TreeLimits::new(4096, 1024, 64),
                ),
            )
            .unwrap();
            assert!(parsed.is_build_accepted());
            for target in [32, 64] {
                assert_eq!(
                    literal_payload(
                        &parsed.root().view(),
                        &CanonicalType::Primitive(primitive),
                        target
                    ),
                    Some(SemanticPayload::Float {
                        width,
                        bits: expected.into()
                    })
                );
            }
        }
    }

    #[test]
    fn admission_counter_overflow_precedes_depth_and_node_limits() {
        let limits = AdmissionLimits::new(1, 1, 1).unwrap();
        for (nodes, instantiations) in [(usize::MAX, 0), (0, usize::MAX)] {
            let mut budget = AdmissionBudget {
                limits,
                nodes,
                instantiations,
            };
            assert_eq!(
                budget.charge(2, true),
                Err(AdmissionError::Limit(AdmissionLimit::CounterOverflow))
            );
        }
        let mut budget = AdmissionBudget::new(limits);
        budget.charge(1, true).unwrap();
        assert_eq!(
            budget.charge(2, true),
            Err(AdmissionError::Limit(AdmissionLimit::Depth))
        );
        assert_eq!(
            budget.charge(1, true),
            Err(AdmissionError::Limit(AdmissionLimit::Nodes))
        );
    }

    #[test]
    fn nominal_shape_matches_independent_literal_byte_vectors() {
        // Hand-framed from Decision 0047: tag:u8, length:u32be, bytes;
        // counted lists contain count:u32be and tag-0 framed members.
        // Expected bytes never call Encoder or canonical_type_transcript.
        let cases = [
            (1, CheckedDeclarationShape::Opaque,
                b"\x01\0\0\0\x14anvl-nominal-shape/1\x02\0\0\0\x06opaque\x03\0\0\0\x04\0\0\0\x01\x04\0\0\0\x04\0\0\0\0".as_slice()),
            (0, CheckedDeclarationShape::Record(Box::new([("x".into(), CanonicalType::Primitive(PrimitiveType::Bool))])),
                b"\x01\0\0\0\x14anvl-nominal-shape/1\x02\0\0\0\x06struct\x03\0\0\0\x04\0\0\0\0\x04\0\0\0\x34\0\0\0\x01\0\0\0\0\x2b\x01\0\0\0\x04\0\0\0\0\x02\0\0\0\x01x\x03\0\0\0\x17\x01\0\0\0\x09primitive\x02\0\0\0\x04bool".as_slice()),
            (0, CheckedDeclarationShape::Enum(Box::new([
                ("A".into(), CheckedDeclarationPayload::Unit),
                ("B".into(), CheckedDeclarationPayload::Tuple(Box::new([]))),
                ("C".into(), CheckedDeclarationPayload::Record(Box::new([]))),
            ])),
                b"\x01\0\0\0\x14anvl-nominal-shape/1\x02\0\0\0\x04enum\x03\0\0\0\x04\0\0\0\0\x04\0\0\0\x79\0\0\0\x03\0\0\0\0\x21\x01\0\0\0\x04\0\0\0\0\x02\0\0\0\x01A\x03\0\0\0\x04unit\x04\0\0\0\x04\0\0\0\0\0\0\0\0\x22\x01\0\0\0\x04\0\0\0\x01\x02\0\0\0\x01B\x03\0\0\0\x05tuple\x04\0\0\0\x04\0\0\0\0\0\0\0\0\x23\x01\0\0\0\x04\0\0\0\x02\x02\0\0\0\x01C\x03\0\0\0\x06record\x04\0\0\0\x04\0\0\0\0".as_slice()),
        ];
        for (arity, shape, expected) in cases {
            let mut limits = SemanticLimits::new(
                32,
                128,
                128,
                1024,
                128,
                128,
                32,
                128,
                expected.len(),
                4096,
                32,
                32,
                128,
                4096,
            )
            .unwrap();
            assert_eq!(
                encode_nominal_shape(arity, &shape, &limits).unwrap(),
                expected
            );
            limits.max_transcript_bytes -= 1;
            assert_eq!(
                encode_nominal_shape(arity, &shape, &limits),
                Err(SemanticError::LimitExceeded(GraphLimit::TranscriptBytes))
            );
        }
    }

    #[test]
    fn semantic_failures_expose_only_a_stable_incident() {
        assert_eq!(
            SemanticError::InvalidNode
                .diagnostic_draft(
                    "semantic_incident",
                    0,
                    DiagnosticCompleteness::complete("semantic_validation_finished").unwrap(),
                )
                .unwrap(),
            DiagnosticDraft::new(
                "semantic_incident",
                "I9001",
                DiagnosticSeverity::Error,
                DiagnosticPhase::Semantic,
                "internal_compiler_error",
                ["ENG-002"],
                0,
                DiagnosticMessage::new("internal_compiler_error", []).unwrap(),
                DiagnosticCompleteness::complete("semantic_validation_finished").unwrap(),
            )
            .unwrap()
            .with_facts([Fact::new(
                FactKind::Incident,
                FactValue::Subject(DiagnosticHash::of_bytes(b"invalidnode"))
            )
            .unwrap()])
        );
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SemanticLevel {
    Surface,
    Elaborated,
    CoreSsa,
}

impl SemanticLevel {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Surface => "surface",
            Self::Elaborated => "elaborated",
            Self::CoreSsa => "core_ssa",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NodeIndex(usize);

impl NodeIndex {
    pub const fn get(self) -> usize {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ProvenanceIndex(usize);

impl ProvenanceIndex {
    pub const fn get(self) -> usize {
        self.0
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SourceOrigin {
    document: Arc<str>,
    document_version: u64,
    byte_start: usize,
    byte_end: usize,
}

impl SourceOrigin {
    pub fn new(
        document: &str,
        document_version: u64,
        byte_start: usize,
        byte_end: usize,
    ) -> Result<Self, SemanticError> {
        Self::new_shared(document.into(), document_version, byte_start, byte_end)
    }

    fn new_shared(
        document: Arc<str>,
        document_version: u64,
        byte_start: usize,
        byte_end: usize,
    ) -> Result<Self, SemanticError> {
        if document.is_empty() || byte_start > byte_end {
            return Err(SemanticError::InvalidSourceOrigin);
        }
        Ok(Self {
            document,
            document_version,
            byte_start,
            byte_end,
        })
    }

    pub fn document(&self) -> &str {
        &self.document
    }

    pub const fn document_version(&self) -> u64 {
        self.document_version
    }

    pub const fn byte_start(&self) -> usize {
        self.byte_start
    }

    pub const fn byte_end(&self) -> usize {
        self.byte_end
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ProvenanceOrigin {
    Source(SourceOrigin),
    Derived {
        rule_id: Box<str>,
        operation: Box<str>,
        inputs: Box<[ProvenanceIndex]>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SemanticKind {
    Literal,
    Reference,
    Tuple,
    Array,
    ArrayRepeat,
    Record,
    Variant,
    Operator,
    Call,
    Field,
    Index,
    If,
    Match,
    Loop,
    While,
    For,
    Block,
    Binding,
    Assignment,
    Return,
    Break,
    Continue,
    Copy,
    Move,
    Drop,
    ReplacementDrop,
    CheckedArithmetic,
    CheckedIndex,
    Propagate,
    ContractCheck,
    AllocationBoundary,
    Hole,
    Error,
}

impl SemanticKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Literal => "literal",
            Self::Reference => "reference",
            Self::Tuple => "tuple",
            Self::Array => "array",
            Self::ArrayRepeat => "array_repeat",
            Self::Record => "record",
            Self::Variant => "variant",
            Self::Operator => "operator",
            Self::Call => "call",
            Self::Field => "field",
            Self::Index => "index",
            Self::If => "if",
            Self::Match => "match",
            Self::Loop => "loop",
            Self::While => "while",
            Self::For => "for",
            Self::Block => "block",
            Self::Binding => "binding",
            Self::Assignment => "assignment",
            Self::Return => "return",
            Self::Break => "break",
            Self::Continue => "continue",
            Self::Copy => "copy",
            Self::Move => "move",
            Self::Drop => "drop",
            Self::ReplacementDrop => "replacement_drop",
            Self::CheckedArithmetic => "checked_arithmetic",
            Self::CheckedIndex => "checked_index",
            Self::Propagate => "propagate",
            Self::ContractCheck => "contract_check",
            Self::AllocationBoundary => "allocation_boundary",
            Self::Hole => "hole",
            Self::Error => "error",
        }
    }

    const fn is_analysis_only(self) -> bool {
        matches!(self, Self::Hole | Self::Error)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueCategory {
    Value,
    Place,
    Never,
}

impl ValueCategory {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Value => "value",
            Self::Place => "place",
            Self::Never => "never",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccessTransition {
    None,
    Read,
    Inout,
    Take,
    Initialize,
    Assign,
    Release,
}

impl AccessTransition {
    const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Read => "read",
            Self::Inout => "inout",
            Self::Take => "take",
            Self::Initialize => "initialize",
            Self::Assign => "assign",
            Self::Release => "release",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum SemanticPayload {
    None,
    Text(Box<str>),
    Boolean(bool),
    Integer {
        signed: bool,
        width: u16,
        target_width: Option<u16>,
        value: Box<[u8]>,
    },
    Float {
        width: u8,
        bits: Box<[u8]>,
    },
    Character(u32),
}

fn semantic_payload_bytes(payload: &SemanticPayload) -> usize {
    match payload {
        SemanticPayload::None => 0,
        SemanticPayload::Text(text) => text.len(),
        SemanticPayload::Boolean(_) => 1,
        SemanticPayload::Integer {
            target_width,
            value,
            ..
        } => 3 + target_width.map_or(0, |_| 2) + value.len(),
        SemanticPayload::Float { bits, .. } => 1 + bits.len(),
        SemanticPayload::Character(_) => 4,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NodeSpec {
    kind: SemanticKind,
    ty: CanonicalType,
    effects: anvl_type::ClosedEffects,
    value_category: ValueCategory,
    access: AccessTransition,
    resolved_symbol: Option<Box<str>>,
    children: Box<[NodeIndex]>,
    provenance: ProvenanceIndex,
    payload: SemanticPayload,
}

impl NodeSpec {
    pub fn new(kind: SemanticKind, ty: CanonicalType, provenance: ProvenanceIndex) -> Self {
        Self {
            kind,
            ty,
            effects: anvl_type::ClosedEffects::default(),
            value_category: ValueCategory::Value,
            access: AccessTransition::None,
            resolved_symbol: None,
            children: Box::new([]),
            provenance,
            payload: SemanticPayload::None,
        }
    }

    pub fn effects(mut self, effects: impl IntoIterator<Item = Effect>) -> Self {
        self.effects = effects.into_iter().collect();
        self
    }

    pub fn value_category(mut self, value_category: ValueCategory) -> Self {
        self.value_category = value_category;
        self
    }

    pub fn access(mut self, access: AccessTransition) -> Self {
        self.access = access;
        self
    }

    pub fn resolved_symbol(mut self, symbol: &str) -> Self {
        self.resolved_symbol = Some(symbol.into());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = NodeIndex>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    pub fn text(mut self, text: &str) -> Self {
        self.payload = SemanticPayload::Text(text.into());
        self
    }

    pub fn integer(
        mut self,
        signed: bool,
        width: u16,
        target_width: Option<u16>,
        value: u128,
    ) -> Result<Self, SemanticError> {
        let valid_type = match &self.ty {
            CanonicalType::Primitive(primitive) => match primitive {
                PrimitiveType::I8 => signed && width == 8 && target_width.is_none(),
                PrimitiveType::I16 => signed && width == 16 && target_width.is_none(),
                PrimitiveType::I32 => signed && width == 32 && target_width.is_none(),
                PrimitiveType::I64 => signed && width == 64 && target_width.is_none(),
                PrimitiveType::I128 => signed && width == 128 && target_width.is_none(),
                PrimitiveType::U8 => !signed && width == 8 && target_width.is_none(),
                PrimitiveType::U16 => !signed && width == 16 && target_width.is_none(),
                PrimitiveType::U32 => !signed && width == 32 && target_width.is_none(),
                PrimitiveType::U64 => !signed && width == 64 && target_width.is_none(),
                PrimitiveType::U128 => !signed && width == 128 && target_width.is_none(),
                PrimitiveType::Usize => {
                    !signed && matches!(target_width, Some(32 | 64)) && target_width == Some(width)
                }
                _ => false,
            },
            _ => false,
        };
        if !valid_type {
            return Err(SemanticError::InvalidNode);
        }
        let representable = if signed {
            width == 128 || value < (1_u128 << (width - 1))
        } else {
            width == 128 || value < (1_u128 << width)
        };
        if !representable {
            return Err(SemanticError::InvalidNode);
        }
        let byte_count = usize::from(width / 8);
        let bytes = value.to_be_bytes();
        self.payload = SemanticPayload::Integer {
            signed,
            width,
            target_width,
            value: bytes[bytes.len() - byte_count..].into(),
        };
        Ok(self)
    }

    fn payload(mut self, payload: SemanticPayload) -> Self {
        self.payload = payload;
        self
    }
}

#[derive(Clone)]
struct NodeDigest {
    raw: [u8; 32],
    descriptor: std::sync::OnceLock<DigestDescriptor>,
}
impl NodeDigest {
    fn new(raw: [u8; 32]) -> Self {
        Self {
            raw,
            descriptor: std::sync::OnceLock::new(),
        }
    }
    fn descriptor(&self) -> &DigestDescriptor {
        self.descriptor.get_or_init(|| {
            DigestDescriptor::from_digest("node-v1", self.raw).expect("fixed node digest domain")
        })
    }
    #[cfg(test)]
    fn digest(&self) -> &str {
        self.descriptor().digest()
    }
    fn transcript_len(&self) -> usize {
        16 + DIGEST_SCHEMA.len() + "node-v1".len() + HASH_ALGORITHM.len() + 64
    }
    fn write_transcript(&self, bytes: &mut Vec<u8>) {
        for value in [DIGEST_SCHEMA, "node-v1", HASH_ALGORITHM] {
            bytes.extend_from_slice(&(value.len() as u32).to_be_bytes());
            bytes.extend_from_slice(value.as_bytes());
        }
        bytes.extend_from_slice(&64_u32.to_be_bytes());
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for byte in self.raw {
            bytes.push(HEX[usize::from(byte >> 4)]);
            bytes.push(HEX[usize::from(byte & 15)]);
        }
    }
    fn transcript_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.transcript_len());
        self.write_transcript(&mut bytes);
        bytes
    }
}
impl PartialEq for NodeDigest {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}
impl Eq for NodeDigest {}
impl fmt::Debug for NodeDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.descriptor().fmt(formatter)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticNode {
    node_id: u64,
    kind: SemanticKind,
    ty: Arc<CanonicalType>,
    effects: anvl_type::ClosedEffects,
    value_category: ValueCategory,
    access: AccessTransition,
    resolved_symbol: Option<Box<str>>,
    children: Box<[NodeIndex]>,
    provenance: ProvenanceIndex,
    payload: SemanticPayload,
    content_hash: NodeDigest,
}

impl SemanticNode {
    pub const fn node_id(&self) -> u64 {
        self.node_id
    }

    pub const fn kind(&self) -> SemanticKind {
        self.kind
    }

    pub fn ty(&self) -> &CanonicalType {
        &self.ty
    }

    pub fn effects(&self) -> &[Effect] {
        self.effects.as_slice()
    }

    pub const fn value_category(&self) -> ValueCategory {
        self.value_category
    }

    pub const fn access(&self) -> AccessTransition {
        self.access
    }

    pub fn resolved_symbol(&self) -> Option<&str> {
        self.resolved_symbol.as_deref()
    }

    pub fn children(&self) -> &[NodeIndex] {
        &self.children
    }

    pub const fn provenance(&self) -> ProvenanceIndex {
        self.provenance
    }

    pub fn content_hash(&self) -> &DigestDescriptor {
        self.content_hash.descriptor()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeclarationKind {
    Struct,
    Enum,
    Type,
    Const,
    Function,
}

impl DeclarationKind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Type => "type",
            Self::Const => "const",
            Self::Function => "fn",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionSpec {
    checked_nominal: Option<(u32, CheckedDeclarationShape)>,
    symbol: Box<str>,
    kind: DeclarationKind,
    root: NodeIndex,
    signature: Box<[u8]>,
    nominal_shape: Box<[u8]>,
    dependencies: Vec<Box<str>>,
}

impl DefinitionSpec {
    pub fn new(symbol: &str, kind: DeclarationKind, root: NodeIndex) -> Self {
        Self {
            checked_nominal: None,
            symbol: symbol.into(),
            kind,
            root,
            signature: Box::new([]),
            nominal_shape: Box::new([]),
            dependencies: Vec::new(),
        }
    }

    pub fn signature(mut self, bytes: impl Into<Box<[u8]>>) -> Self {
        self.signature = bytes.into();
        self
    }

    pub fn dependency(mut self, symbol: &str) -> Self {
        self.dependencies.push(symbol.into());
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DefinitionIdentity {
    subject: DigestDescriptor,
    component: DigestDescriptor,
    ordinal: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Completeness {
    complete: bool,
}

impl Completeness {
    pub const fn complete(self) -> bool {
        self.complete
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticGraphBuilder {
    level: SemanticLevel,
    context: HashContext,
    limits: SemanticLimits,
    provenance: Vec<ProvenanceOrigin>,
    /// Index of each distinct origin, so deduplication does not rescan the list.
    provenance_lookup: BTreeMap<ProvenanceOrigin, usize>,
    provenance_edges: usize,
    nodes: Vec<SemanticNode>,
    child_edges: usize,
    property_bytes: usize,
    hash_scratch: NodeHashScratch,
    node_types: HashMap<CanonicalType, Arc<CanonicalType>>,
    definitions: BTreeMap<Box<str>, DefinitionSpec>,
    failed: Option<SemanticError>,
}

impl SemanticGraphBuilder {
    pub fn new(level: SemanticLevel, context: HashContext, limits: SemanticLimits) -> Self {
        Self {
            level,
            context,
            limits,
            provenance: Vec::new(),
            provenance_lookup: BTreeMap::new(),
            provenance_edges: 0,
            nodes: Vec::new(),
            child_edges: 0,
            property_bytes: 0,
            hash_scratch: NodeHashScratch::default(),
            node_types: HashMap::new(),
            definitions: BTreeMap::new(),
            failed: None,
        }
    }

    pub fn add_source_origin(
        &mut self,
        origin: SourceOrigin,
    ) -> Result<ProvenanceIndex, SemanticError> {
        self.add_provenance(ProvenanceOrigin::Source(origin))
    }

    fn append_distinct_source_origin(
        &mut self,
        origin: SourceOrigin,
    ) -> Result<ProvenanceIndex, SemanticError> {
        if self.provenance.len() >= self.limits.max_provenance_records {
            let error = SemanticError::LimitExceeded(GraphLimit::ProvenanceRecords);
            self.record_failure(error.clone());
            return Err(error);
        }
        let index = ProvenanceIndex(self.provenance.len());
        self.provenance.push(ProvenanceOrigin::Source(origin));
        Ok(index)
    }

    pub fn add_derived_origin(
        &mut self,
        rule_id: &str,
        operation: &str,
        inputs: impl IntoIterator<Item = ProvenanceIndex>,
    ) -> Result<ProvenanceIndex, SemanticError> {
        let inputs = inputs.into_iter().collect::<Vec<_>>();
        let unique = inputs.iter().copied().collect::<BTreeSet<_>>();
        if rule_id.is_empty()
            || operation.is_empty()
            || unique.len() != inputs.len()
            || inputs.iter().any(|index| index.0 >= self.provenance.len())
        {
            self.record_failure(SemanticError::InvalidProvenance);
            return Err(SemanticError::InvalidProvenance);
        }
        self.add_provenance(ProvenanceOrigin::Derived {
            rule_id: rule_id.into(),
            operation: operation.into(),
            inputs: inputs.into_boxed_slice(),
        })
    }

    fn add_provenance(
        &mut self,
        origin: ProvenanceOrigin,
    ) -> Result<ProvenanceIndex, SemanticError> {
        let edges = match &origin {
            ProvenanceOrigin::Source(_) => 0,
            ProvenanceOrigin::Derived { inputs, .. } => inputs.len(),
        };
        if let Some(&index) = self.provenance_lookup.get(&origin) {
            return Ok(ProvenanceIndex(index));
        }
        if self.provenance.len() >= self.limits.max_provenance_records {
            self.record_failure(SemanticError::LimitExceeded(GraphLimit::ProvenanceRecords));
            return Err(SemanticError::LimitExceeded(GraphLimit::ProvenanceRecords));
        }
        if self
            .provenance_edges
            .checked_add(edges)
            .is_none_or(|count| count > self.limits.max_provenance_edges)
        {
            self.record_failure(SemanticError::LimitExceeded(GraphLimit::ProvenanceEdges));
            return Err(SemanticError::LimitExceeded(GraphLimit::ProvenanceEdges));
        }
        let index = ProvenanceIndex(self.provenance.len());
        self.provenance_lookup.insert(origin.clone(), index.0);
        self.provenance.push(origin);
        self.provenance_edges += edges;
        Ok(index)
    }

    pub fn add_node(&mut self, spec: NodeSpec) -> Result<NodeIndex, SemanticError> {
        if self.level == SemanticLevel::CoreSsa {
            self.record_failure(SemanticError::UnsupportedLevel);
            return Err(SemanticError::UnsupportedLevel);
        }
        if self.nodes.len() >= self.limits.max_nodes {
            self.record_failure(SemanticError::LimitExceeded(GraphLimit::Nodes));
            return Err(SemanticError::LimitExceeded(GraphLimit::Nodes));
        }
        if spec.provenance.0 >= self.provenance.len()
            || spec
                .children
                .iter()
                .any(|child| child.0 >= self.nodes.len())
            || spec
                .resolved_symbol
                .as_deref()
                .is_some_and(|symbol| !valid_symbol(symbol))
        {
            self.record_failure(SemanticError::InvalidNode);
            return Err(SemanticError::InvalidNode);
        }
        let Some(new_edges) = self.child_edges.checked_add(spec.children.len()) else {
            let error = SemanticError::LimitExceeded(GraphLimit::ChildEdges);
            self.record_failure(error.clone());
            return Err(error);
        };
        if new_edges > self.limits.max_child_edges {
            self.record_failure(SemanticError::LimitExceeded(GraphLimit::ChildEdges));
            return Err(SemanticError::LimitExceeded(GraphLimit::ChildEdges));
        }
        let payload_bytes = semantic_payload_bytes(&spec.payload);
        let Some(new_property_bytes) = self.property_bytes.checked_add(payload_bytes) else {
            let error = SemanticError::LimitExceeded(GraphLimit::PropertyBytes);
            self.record_failure(error.clone());
            return Err(error);
        };
        if new_property_bytes > self.limits.max_property_bytes {
            self.record_failure(SemanticError::LimitExceeded(GraphLimit::PropertyBytes));
            return Err(SemanticError::LimitExceeded(GraphLimit::PropertyBytes));
        }
        let content_hash = match hash_node(
            &self.context,
            &self.limits,
            &spec,
            &self.nodes,
            &mut self.hash_scratch,
        ) {
            Ok(hash) => hash,
            Err(error) => {
                self.record_failure(error.clone());
                return Err(error);
            }
        };
        let index = NodeIndex(self.nodes.len());
        let ty = self
            .node_types
            .entry(spec.ty.clone())
            .or_insert_with(|| Arc::new(spec.ty))
            .clone();
        self.nodes.push(SemanticNode {
            node_id: index.0 as u64,
            kind: spec.kind,
            ty,
            effects: spec.effects,
            value_category: spec.value_category,
            access: spec.access,
            resolved_symbol: spec.resolved_symbol,
            children: spec.children,
            provenance: spec.provenance,
            payload: spec.payload,
            content_hash,
        });
        self.child_edges = new_edges;
        self.property_bytes = new_property_bytes;
        Ok(index)
    }

    pub fn add_definition(&mut self, mut spec: DefinitionSpec) -> Result<(), SemanticError> {
        if self.definitions.len() >= self.limits.max_definitions {
            self.record_failure(SemanticError::LimitExceeded(GraphLimit::Definitions));
            return Err(SemanticError::LimitExceeded(GraphLimit::Definitions));
        }
        if !valid_symbol(&spec.symbol) || spec.root.0 >= self.nodes.len() {
            self.record_failure(SemanticError::InvalidDefinition);
            return Err(SemanticError::InvalidDefinition);
        }
        if matches!(spec.kind, DeclarationKind::Struct | DeclarationKind::Enum)
            && spec.nominal_shape.is_empty()
        {
            self.record_failure(SemanticError::IncompleteBuild);
            return Err(SemanticError::IncompleteBuild);
        }
        spec.dependencies.sort();
        spec.dependencies.dedup();
        if self.definitions.insert(spec.symbol.clone(), spec).is_some() {
            self.record_failure(SemanticError::DuplicateDefinition);
            return Err(SemanticError::DuplicateDefinition);
        }
        Ok(())
    }

    pub fn finish_build(self) -> Result<BuildGraph, SemanticError> {
        drop(self.provenance_lookup);
        if self.failed.is_some() || self.nodes.iter().any(|node| node.kind.is_analysis_only()) {
            return Err(SemanticError::IncompleteBuild);
        }
        let identities = build_definition_identities(
            &self.context,
            &self.limits,
            &self.nodes,
            &self.definitions,
        )?;
        Ok(BuildGraph {
            metadata: Arc::new(BuildMetadata {
                nominal_context: None,
                level: self.level,
                context: self.context,
                limits: self.limits,
                identities,
                completeness: Completeness { complete: true },
            }),
            provenance: self.provenance,
            nodes: self.nodes,
            definitions: self.definitions,
        })
    }

    pub fn finish_analysis(self) -> Result<AnalysisGraph, SemanticError> {
        if self.level == SemanticLevel::CoreSsa {
            return Err(SemanticError::UnsupportedLevel);
        }
        Ok(AnalysisGraph {
            level: self.level,
            context: self.context,
            limits: self.limits,
            provenance: self.provenance,
            nodes: self.nodes,
            definitions: self.definitions,
            completeness: Completeness { complete: false },
            failure: self.failed,
        })
    }

    fn record_failure(&mut self, error: SemanticError) {
        if self.failed.is_none() {
            self.failed = Some(error);
        }
    }
}

/// Read-only nominal metadata tied to a completed checked semantic build.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedNominalDeclaration {
    subject: DigestDescriptor,
    generic_arity: u32,
    shape: CheckedDeclarationShape,
}

impl CheckedNominalDeclaration {
    pub fn subject(&self) -> &DigestDescriptor {
        &self.subject
    }
    pub const fn generic_arity(&self) -> u32 {
        self.generic_arity
    }
    pub fn shape(&self) -> &CheckedDeclarationShape {
        &self.shape
    }
}

/// No public constructor or mutable metadata access. Runtime admission must
/// still validate closed types, operations, values and resource budgets.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedNominalContext {
    authority: HashContext,
    sources: anvl_type::CheckedSourceBinding,
    target_pointer_width: u16,
    declarations: BTreeMap<Box<str>, CheckedNominalDeclaration>,
    functions: BTreeMap<DigestDescriptor, (CanonicalType, Box<[bool]>)>,
    function_instantiations: BTreeMap<DigestDescriptor, (DigestDescriptor, Box<[CanonicalType]>)>,
    log_stream_operations: BTreeMap<DigestDescriptor, anvl_resolve::LogStreamOperation>,
    log_stream_types: BTreeSet<Box<str>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdmissionLimit {
    Nodes,
    Instantiations,
    Depth,
    /// One type has more than `MAX_TYPE_PARTS` parts. No budget changes this.
    TypeParts,
    CounterOverflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdmissionError {
    ContextMismatch,
    TypeMismatch,
    Limit(AdmissionLimit),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdmissionLimits {
    nodes: usize,
    instantiations: usize,
    depth: usize,
}

impl AdmissionLimits {
    pub fn new(nodes: usize, instantiations: usize, depth: usize) -> Option<Self> {
        (nodes > 0 && instantiations > 0 && depth > 0).then_some(Self {
            nodes,
            instantiations,
            depth,
        })
    }
}

#[derive(Debug)]
pub struct AdmissionBudget {
    limits: AdmissionLimits,
    nodes: usize,
    instantiations: usize,
}

impl AdmissionBudget {
    pub const fn new(limits: AdmissionLimits) -> Self {
        Self {
            limits,
            nodes: 0,
            instantiations: 0,
        }
    }

    pub const fn nodes_used(&self) -> usize {
        self.nodes
    }

    pub const fn instantiations_used(&self) -> usize {
        self.instantiations
    }

    /// Charge before inspecting a node or expanding its requested instantiation.
    /// One budget is shared across the entire admission, never reset per field.
    pub fn charge(&mut self, depth: usize, instantiate: bool) -> Result<(), AdmissionError> {
        use AdmissionError::Limit;
        use AdmissionLimit::*;
        let nodes = self.nodes.checked_add(1).ok_or(Limit(CounterOverflow))?;
        let instantiations = self
            .instantiations
            .checked_add(usize::from(instantiate))
            .ok_or(Limit(CounterOverflow))?;
        if depth == 0 || depth > self.limits.depth {
            return Err(Limit(Depth));
        }
        if nodes > self.limits.nodes {
            return Err(Limit(Nodes));
        }
        if instantiations > self.limits.instantiations {
            return Err(Limit(Instantiations));
        }
        self.nodes = nodes;
        self.instantiations = instantiations;
        Ok(())
    }
}

fn admission_type_child(ty: &CanonicalType, index: usize) -> Option<&CanonicalType> {
    match ty {
        CanonicalType::Nominal { arguments, .. } | CanonicalType::Tuple(arguments) => {
            arguments.get(index)
        }
        CanonicalType::Array { element, .. } => (index == 0).then_some(element.as_ref()),
        CanonicalType::Function {
            parameters, result, ..
        } => parameters
            .get(index)
            .map(|parameter| &parameter.ty)
            .or_else(|| (index == parameters.len()).then_some(result.as_ref())),
        CanonicalType::Primitive(_) | CanonicalType::Parameter { .. } => None,
    }
}

fn rebuild_admission_type(
    ty: &CanonicalType,
    mut children: Vec<CanonicalType>,
) -> Result<CanonicalType, AdmissionError> {
    Ok(match ty {
        CanonicalType::Primitive(primitive) => CanonicalType::Primitive(*primitive),
        CanonicalType::Nominal { symbol, .. } => CanonicalType::Nominal {
            symbol: symbol.clone(),
            arguments: children.into_boxed_slice(),
        },
        CanonicalType::Tuple(_) => CanonicalType::Tuple(children.into_boxed_slice()),
        CanonicalType::Array { length, .. } => CanonicalType::Array {
            element: Box::new(children.pop().ok_or(AdmissionError::TypeMismatch)?),
            length: *length,
        },
        CanonicalType::Function {
            parameters,
            effects,
            ..
        } => {
            let result = children.pop().ok_or(AdmissionError::TypeMismatch)?;
            CanonicalType::Function {
                parameters: parameters
                    .iter()
                    .zip(children)
                    .map(|(parameter, ty)| anvl_type::FunctionParameter {
                        mode: parameter.mode,
                        ty,
                    })
                    .collect(),
                result: Box::new(result),
                effects: effects.clone(),
            }
        }
        CanonicalType::Parameter { .. } => return Err(AdmissionError::TypeMismatch),
    })
}

impl CheckedNominalContext {
    /// Derive Copy from actual stored components, with closed generic identity
    /// checked first (including phantom arguments). No declaration-symbol cycle
    /// shortcut: finite repeated instantiations are valid. Shared fuel and
    /// depth bound recursive classification before each child substitution.
    pub fn is_copy_type_at_depth(
        &self,
        ty: &CanonicalType,
        target: u16,
        budget: &mut AdmissionBudget,
        root_depth: usize,
    ) -> Result<bool, AdmissionError> {
        if let CanonicalType::Primitive(primitive) = ty {
            if target != self.target_pointer_width {
                return Err(AdmissionError::ContextMismatch);
            }
            // Substitution and Copy classification each charged the primitive once.
            budget.charge(root_depth, false)?;
            budget.charge(root_depth, false)?;
            return Ok(*primitive != PrimitiveType::Text);
        }
        let root = self.instantiate_closed_type_at_depth(ty, &[], target, budget, root_depth)?;
        let mut pending = vec![(root, root_depth, 0usize, 0usize)];
        while let Some((ty, depth, mut field, mut variant)) = pending.pop() {
            if field == 0 && variant == 0 {
                budget.charge(depth, matches!(ty, CanonicalType::Nominal { .. }))?;
            }
            let child = match &ty {
                CanonicalType::Primitive(PrimitiveType::Text) | CanonicalType::Function { .. } => {
                    return Ok(false);
                }
                CanonicalType::Primitive(_) => None,
                CanonicalType::Parameter { .. } => return Err(AdmissionError::TypeMismatch),
                CanonicalType::Tuple(elements) => elements.get(field).map(|child| (child, &[][..])),
                CanonicalType::Array { element, .. } => {
                    (field == 0).then_some((element.as_ref(), &[][..]))
                }
                CanonicalType::Nominal { symbol, arguments } => {
                    let declaration = self
                        .declaration(symbol)
                        .ok_or(AdmissionError::TypeMismatch)?;
                    match declaration.shape() {
                        CheckedDeclarationShape::Opaque => return Ok(false),
                        CheckedDeclarationShape::Record(fields) => {
                            fields.get(field).map(|(_, ty)| (ty, arguments.as_ref()))
                        }
                        CheckedDeclarationShape::Enum(variants) => loop {
                            let Some((_, payload)) = variants.get(variant) else {
                                break None;
                            };
                            if field == 0 {
                                budget.charge(depth, false)?;
                            }
                            let child = match payload {
                                CheckedDeclarationPayload::Unit => None,
                                CheckedDeclarationPayload::Tuple(fields) => fields.get(field),
                                CheckedDeclarationPayload::Record(fields) => {
                                    fields.get(field).map(|(_, ty)| ty)
                                }
                            };
                            if let Some(child) = child {
                                break Some((child, arguments.as_ref()));
                            }
                            variant = variant
                                .checked_add(1)
                                .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                            field = 0;
                        },
                    }
                }
            };
            if let Some((child, arguments)) = child {
                let child_depth = depth
                    .checked_add(1)
                    .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                let child = self.instantiate_closed_type_at_depth(
                    child,
                    arguments,
                    target,
                    budget,
                    child_depth,
                )?;
                let next = field
                    .checked_add(1)
                    .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                pending.push((ty, depth, next, variant));
                pending.push((child, child_depth, 0, 0));
            }
        }
        Ok(true)
    }

    /// Current checked identity for an authority-generated nominal family.
    /// Absent families are not synthesized or resolved from caller metadata.
    pub fn builtin_subject(&self, name: &str) -> Option<&DigestDescriptor> {
        let binding = anvl_spec::PRELUDE_NOMINAL_TYPES
            .iter()
            .find(|binding| binding.name == name)?;
        self.declaration(binding.symbol)
            .map(CheckedNominalDeclaration::subject)
    }

    /// The complete checked signature, keyed by the current definition subject.
    /// No caller-supplied signature map or historical subject can mint this data.
    pub fn function_type(&self, subject: &DigestDescriptor) -> Option<&CanonicalType> {
        self.functions.get(subject).map(|(ty, _)| ty)
    }

    pub fn function_instantiations(
        &self,
    ) -> impl Iterator<Item = (&DigestDescriptor, &DigestDescriptor, &[CanonicalType])> {
        self.function_instantiations
            .iter()
            .map(|(subject, (origin, arguments))| (subject, origin, arguments.as_ref()))
    }

    /// Authenticated operation identity, not a live host permission.
    pub fn log_stream_operation(
        &self,
        subject: &DigestDescriptor,
    ) -> Option<anvl_resolve::LogStreamOperation> {
        self.log_stream_operations.get(subject).copied()
    }

    pub fn log_stream_function(
        &self,
        operation: anvl_resolve::LogStreamOperation,
    ) -> Option<(&DigestDescriptor, &CanonicalType)> {
        let (subject, _) = self
            .log_stream_operations
            .iter()
            .find(|(_, op)| **op == operation)?;
        Some((subject, self.function_type(subject)?))
    }

    pub fn is_log_stream_type(&self, symbol: &str) -> bool {
        self.log_stream_types.contains(symbol)
    }

    /// Ownership-checker classification, aligned with the trusted signature.
    pub fn function_parameter_copy(&self, subject: &DigestDescriptor) -> Option<&[bool]> {
        self.functions.get(subject).map(|(_, copy)| copy.as_ref())
    }

    /// Recognize only the authority's Box family present in this checked build;
    /// opaque declarations in general do not authorize logical-box values.
    pub fn is_builtin_box(&self, symbol: &str) -> bool {
        self.is_builtin_nominal(symbol, "Box")
            && self.declaration(symbol).is_some_and(|declaration| {
                declaration.generic_arity() == 1
                    && matches!(declaration.shape(), CheckedDeclarationShape::Opaque)
            })
    }

    /// Match an authority-generated family only when this checked build contains
    /// its declaration. User declarations with the same spelling do not match.
    pub fn is_builtin_nominal(&self, symbol: &str, name: &str) -> bool {
        anvl_spec::PRELUDE_NOMINAL_TYPES
            .iter()
            .any(|binding| binding.name == name && binding.symbol == symbol)
            && self.declaration(symbol).is_some()
    }

    /// Check closed type equality in deterministic depth-first order, charging
    /// both visited nodes even when they point to the same object. No recursive
    /// equality, type cloning, or nominal declaration unfolding is performed.
    pub fn compare_closed_types(
        &self,
        left: &CanonicalType,
        right: &CanonicalType,
        target: u16,
        budget: &mut AdmissionBudget,
    ) -> Result<(), AdmissionError> {
        self.compare_closed_types_at_depth(left, right, target, budget, 1)
    }

    /// Compare children as part of a larger admission without resetting depth
    /// or fuel. Each visited node on both sides is still charged.
    pub fn compare_closed_types_at_depth(
        &self,
        left: &CanonicalType,
        right: &CanonicalType,
        target: u16,
        budget: &mut AdmissionBudget,
        root_depth: usize,
    ) -> Result<(), AdmissionError> {
        if target != self.target_pointer_width {
            return Err(AdmissionError::ContextMismatch);
        }
        let mut pending = vec![(left, right, root_depth, 0usize, true)];
        while let Some((left, right, depth, next, modes_match)) = pending.pop() {
            if next == 0 {
                budget.charge(depth, matches!(left, CanonicalType::Nominal { .. }))?;
                budget.charge(depth, matches!(right, CanonicalType::Nominal { .. }))?;
                let same = match (left, right) {
                    (CanonicalType::Primitive(left), CanonicalType::Primitive(right)) => {
                        left == right
                    }
                    (CanonicalType::Tuple(left), CanonicalType::Tuple(right)) => {
                        left.len() == right.len()
                    }
                    (
                        CanonicalType::Array { length: left, .. },
                        CanonicalType::Array { length: right, .. },
                    ) => left == right,
                    (
                        CanonicalType::Nominal {
                            symbol: left,
                            arguments: left_args,
                        },
                        CanonicalType::Nominal {
                            symbol: right,
                            arguments: right_args,
                        },
                    ) => {
                        left == right
                            && left_args.len() == right_args.len()
                            && self.declaration(left).is_some_and(|declaration| {
                                usize::try_from(declaration.generic_arity()).ok()
                                    == Some(left_args.len())
                            })
                    }
                    (
                        CanonicalType::Function {
                            parameters: left,
                            effects: left_effects,
                            ..
                        },
                        CanonicalType::Function {
                            parameters: right,
                            effects: right_effects,
                            ..
                        },
                    ) => {
                        left.len() == right.len()
                            && left_effects.len() <= 3
                            && left_effects == right_effects
                            && left_effects.windows(2).all(|pair| pair[0] < pair[1])
                    }
                    _ => false,
                };
                if !modes_match || !same {
                    return Err(AdmissionError::TypeMismatch);
                }
            }
            if let Some(left_child) = admission_type_child(left, next) {
                let right_child =
                    admission_type_child(right, next).ok_or(AdmissionError::TypeMismatch)?;
                let child_modes_match = match (left, right) {
                    (
                        CanonicalType::Function {
                            parameters: left, ..
                        },
                        CanonicalType::Function {
                            parameters: right, ..
                        },
                    ) => {
                        left.get(next).map(|parameter| parameter.mode)
                            == right.get(next).map(|parameter| parameter.mode)
                    }
                    _ => true,
                };
                let next_depth = depth
                    .checked_add(1)
                    .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                let next_index = next
                    .checked_add(1)
                    .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                // Parents have been charged; no sibling list is materialized.
                pending.push((left, right, depth, next_index, modes_match));
                pending.push((left_child, right_child, next_depth, 0, child_modes_match));
            }
        }
        Ok(())
    }

    /// Substitute a declaration template without recursive cloning or unfolding
    /// nominal declarations. Each template node and each copied argument node is
    /// charged before work; a parameter's replacement occupies the same depth.
    /// Arguments must themselves be closed when referenced (no recursive
    /// substitution into caller-supplied arguments).
    pub fn instantiate_closed_type(
        &self,
        template: &CanonicalType,
        arguments: &[CanonicalType],
        target: u16,
        budget: &mut AdmissionBudget,
    ) -> Result<CanonicalType, AdmissionError> {
        self.instantiate_closed_type_at_depth(template, arguments, target, budget, 1)
    }

    /// Continue substitution within a larger type/value admission traversal.
    /// The caller supplies the actual child depth; this does not reset fuel.
    pub fn instantiate_closed_type_at_depth(
        &self,
        template: &CanonicalType,
        arguments: &[CanonicalType],
        target: u16,
        budget: &mut AdmissionBudget,
        root_depth: usize,
    ) -> Result<CanonicalType, AdmissionError> {
        if target != self.target_pointer_width {
            return Err(AdmissionError::ContextMismatch);
        }
        let mut parents: Vec<(&CanonicalType, bool, usize, Vec<CanonicalType>)> = Vec::new();
        let mut current = (template, true, root_depth);
        let mut parts = 0;
        loop {
            let (ty, substitute, depth) = current;
            budget.charge(depth, matches!(ty, CanonicalType::Nominal { .. }))?;
            if let CanonicalType::Parameter { ordinal } = ty {
                if !substitute {
                    return Err(AdmissionError::TypeMismatch);
                }
                current = (
                    arguments
                        .get(usize::try_from(*ordinal).map_err(|_| AdmissionError::TypeMismatch)?)
                        .ok_or(AdmissionError::TypeMismatch)?,
                    false,
                    depth,
                );
                continue;
            }
            // Each step of a chain of declarations can double its argument, so
            // stop at the checker's limit for one type, not at the whole budget.
            parts += 1;
            if parts > MAX_TYPE_PARTS {
                return Err(AdmissionError::Limit(AdmissionLimit::TypeParts));
            }
            if let CanonicalType::Nominal { symbol, arguments } = ty {
                let declaration = self
                    .declaration(symbol)
                    .ok_or(AdmissionError::TypeMismatch)?;
                if usize::try_from(declaration.generic_arity()).ok() != Some(arguments.len()) {
                    return Err(AdmissionError::TypeMismatch);
                }
            }
            // Canonical effects are a set over the three admitted effects. This
            // bounds metadata copying even for an untrusted template.
            if let CanonicalType::Function { effects, .. } = ty
                && (effects.len() > 3 || effects.windows(2).any(|pair| pair[0] >= pair[1]))
            {
                return Err(AdmissionError::TypeMismatch);
            }
            if let Some(child) = admission_type_child(ty, 0) {
                let next_depth = depth
                    .checked_add(1)
                    .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                parents.push((ty, substitute, depth, Vec::new()));
                current = (child, substitute, next_depth);
                continue;
            }
            let mut result = rebuild_admission_type(ty, Vec::new())?;
            loop {
                let Some((parent, substitute, depth, mut children)) = parents.pop() else {
                    return Ok(result);
                };
                // The completed child was charged before this storage growth.
                children.push(result);
                if let Some(child) = admission_type_child(parent, children.len()) {
                    let next_depth = depth
                        .checked_add(1)
                        .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                    parents.push((parent, substitute, depth, children));
                    current = (child, substitute, next_depth);
                    break;
                }
                result = rebuild_admission_type(parent, children)?;
            }
        }
    }

    /// Checks the closed type expression, not its unfolded declaration payload.
    /// Uses depth-first argument order without recursion or cloned types.
    pub fn validate_closed_type(
        &self,
        ty: &CanonicalType,
        target: u16,
        budget: &mut AdmissionBudget,
    ) -> Result<(), AdmissionError> {
        self.validate_closed_type_at_depth(ty, target, budget, 1)
    }

    /// Validate a type embedded in a larger admission tree without resetting
    /// the caller's depth or fuel.
    pub fn validate_closed_type_at_depth(
        &self,
        ty: &CanonicalType,
        target: u16,
        budget: &mut AdmissionBudget,
        root_depth: usize,
    ) -> Result<(), AdmissionError> {
        if target != self.target_pointer_width {
            return Err(AdmissionError::ContextMismatch);
        }
        let mut parents = Vec::new();
        let mut current = Some((ty, root_depth));
        while let Some((ty, depth)) = current.take() {
            budget.charge(depth, matches!(ty, CanonicalType::Nominal { .. }))?;
            match ty {
                CanonicalType::Parameter { .. } => return Err(AdmissionError::TypeMismatch),
                CanonicalType::Nominal { symbol, arguments } => {
                    let declaration = self
                        .declaration(symbol)
                        .ok_or(AdmissionError::TypeMismatch)?;
                    if usize::try_from(declaration.generic_arity()).ok() != Some(arguments.len()) {
                        return Err(AdmissionError::TypeMismatch);
                    }
                }
                CanonicalType::Function { effects, .. }
                    if effects.len() > 3 || effects.windows(2).any(|pair| pair[0] >= pair[1]) =>
                {
                    return Err(AdmissionError::TypeMismatch);
                }
                _ => {}
            }
            if let Some(first) = admission_type_child(ty, 0) {
                let next_depth = depth
                    .checked_add(1)
                    .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                // Parent was charged before growing traversal storage.
                parents.push((ty, 1usize, depth));
                current = Some((first, next_depth));
            } else {
                while let Some((parent, index, parent_depth)) = parents.pop() {
                    if let Some(next) = admission_type_child(parent, index) {
                        let next_index = index
                            .checked_add(1)
                            .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                        let next_depth = parent_depth
                            .checked_add(1)
                            .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                        parents.push((parent, next_index, parent_depth));
                        current = Some((next, next_depth));
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    pub const fn target_pointer_width(&self) -> u16 {
        self.target_pointer_width
    }
    pub fn declaration(&self, symbol: &str) -> Option<&CheckedNominalDeclaration> {
        self.declarations.get(symbol)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildGraph {
    metadata: Arc<BuildMetadata>,
    provenance: Vec<ProvenanceOrigin>,
    nodes: Vec<SemanticNode>,
    definitions: BTreeMap<Box<str>, DefinitionSpec>,
}

/// Immutable elaboration inputs minted by a completed semantic build. Source
/// binding and identities remain intact after inspection arenas are released.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildMetadata {
    nominal_context: Option<Arc<CheckedNominalContext>>,
    level: SemanticLevel,
    context: HashContext,
    limits: SemanticLimits,
    identities: BTreeMap<Box<str>, DefinitionIdentity>,
    completeness: Completeness,
}

impl std::ops::Deref for BuildGraph {
    type Target = BuildMetadata;
    fn deref(&self) -> &Self::Target {
        &self.metadata
    }
}
impl AsRef<BuildMetadata> for BuildGraph {
    fn as_ref(&self) -> &BuildMetadata {
        &self.metadata
    }
}
impl AsRef<BuildMetadata> for BuildMetadata {
    fn as_ref(&self) -> &BuildMetadata {
        self
    }
}
impl BuildGraph {
    pub fn elaboration_metadata(&self) -> Arc<BuildMetadata> {
        self.metadata.clone()
    }
}

impl BuildMetadata {
    pub fn nominal_context(&self) -> Option<Arc<CheckedNominalContext>> {
        self.nominal_context.clone()
    }

    /// Derive closed signatures from this exact checked build, without creating
    /// source declarations or accepting caller-supplied function signatures.
    pub fn instantiate_functions(
        &self,
        checked: &CheckedGraph,
        instances: &[(&str, &[CanonicalType])],
        budget: &mut AdmissionBudget,
    ) -> Result<(Arc<CheckedNominalContext>, Box<[DigestDescriptor]>), SemanticError> {
        if !checked.is_build_accepted() || !self.matches_checker(checked) {
            return Err(SemanticError::IncompleteBuild);
        }
        let original = self
            .nominal_context()
            .ok_or(SemanticError::IncompleteBuild)?;
        let generic_definitions = checked
            .lowering_facts()
            .function_arities()
            .filter(|(_, arity)| *arity != 0)
            .collect::<Vec<_>>();
        if generic_definitions.is_empty() {
            let subjects = instances
                .iter()
                .map(|(symbol, arguments)| {
                    if !arguments.is_empty()
                        || checked.lowering_facts().function_arity(symbol) != Some(0)
                    {
                        return Err(SemanticError::InvalidDefinition);
                    }
                    self.subject(symbol)
                        .cloned()
                        .ok_or(SemanticError::InvalidDefinition)
                })
                .collect::<Result<Box<[_]>, _>>()?;
            return Ok((original, subjects));
        }
        let mut context = original.as_ref().clone();
        for (symbol, _) in generic_definitions {
            context.functions.remove(
                self.subject(symbol)
                    .ok_or(SemanticError::InvalidDefinition)?,
            );
        }
        let admission_error = |error| match error {
            AdmissionError::Limit(AdmissionLimit::Depth) => {
                SemanticError::LimitExceeded(GraphLimit::DecoderDepth)
            }
            AdmissionError::Limit(_) => SemanticError::LimitExceeded(GraphLimit::Nodes),
            _ => SemanticError::InvalidNode,
        };
        let mut subjects = Vec::with_capacity(instances.len());
        for (symbol, arguments) in instances {
            if checked.lowering_facts().function_arity(symbol) != Some(arguments.len()) {
                return Err(SemanticError::InvalidDefinition);
            }
            let origin = self
                .subject(symbol)
                .ok_or(SemanticError::InvalidDefinition)?;
            if arguments.is_empty() {
                if !context.functions.contains_key(origin) {
                    return Err(SemanticError::InvalidDefinition);
                }
                subjects.push(origin.clone());
                continue;
            }
            let arguments = arguments
                .iter()
                .map(|ty| {
                    original
                        .instantiate_closed_type(ty, &[], original.target_pointer_width, budget)
                        .map_err(admission_error)
                })
                .collect::<Result<Box<[_]>, _>>()?;
            let template = original
                .function_type(origin)
                .ok_or(SemanticError::InvalidDefinition)?;
            let signature = original
                .instantiate_closed_type(
                    template,
                    &arguments,
                    original.target_pointer_width,
                    budget,
                )
                .map_err(admission_error)?;
            let CanonicalType::Function { parameters, .. } = &signature else {
                return Err(SemanticError::InvalidDefinition);
            };
            let copy = parameters
                .iter()
                .map(|parameter| {
                    original
                        .is_copy_type_at_depth(
                            &parameter.ty,
                            original.target_pointer_width,
                            budget,
                            1,
                        )
                        .map_err(admission_error)
                })
                .collect::<Result<Box<[_]>, _>>()?;
            let mut encoder = Encoder::with_header(&self.context, "definition-v2", &self.limits)?;
            encoder.field(0x31, b"generic-instantiation-v1")?;
            encoder.field(0x32, &origin.transcript_bytes())?;
            let argument_bytes = arguments
                .iter()
                .map(|ty| canonical_type_transcript(ty, &self.limits))
                .collect::<Result<Vec<_>, _>>()?;
            encoder.list(0x33, argument_bytes.iter().map(Vec::as_slice))?;
            let subject = hash_encoded("definition-v2", encoder.finish())?;
            if let Some(existing) = context
                .functions
                .insert(subject.clone(), (signature.clone(), copy.clone()))
                && existing != (signature, copy)
            {
                return Err(SemanticError::DuplicateDefinition);
            }
            context
                .function_instantiations
                .insert(subject.clone(), (origin.clone(), arguments));
            subjects.push(subject);
        }
        Ok((Arc::new(context), subjects.into_boxed_slice()))
    }

    pub fn matches_checked_source(
        &self,
        input: ModuleInput<'_>,
        target_pointer_width: u16,
    ) -> bool {
        self.nominal_context
            .as_ref()
            .is_some_and(|context| context.sources.matches(input, target_pointer_width))
    }

    /// Reconcile the complete checked source set and profile, not just one file.
    pub fn matches_checker(&self, checked: &CheckedGraph) -> bool {
        self.nominal_context
            .as_ref()
            .is_some_and(|context| checked.source_binding().as_ref() == Some(&context.sources))
    }

    pub const fn level(&self) -> SemanticLevel {
        self.level
    }

    pub fn is_executable(&self) -> bool {
        false
    }

    pub fn is_elaborated(&self) -> bool {
        self.level == SemanticLevel::Elaborated
    }

    pub const fn completeness(&self) -> Completeness {
        self.completeness
    }

    pub fn subject(&self, symbol: &str) -> Option<&DigestDescriptor> {
        self.identities
            .get(symbol)
            .map(|identity| &identity.subject)
    }
}

impl BuildGraph {
    pub fn node(&self, index: NodeIndex) -> Option<&SemanticNode> {
        self.nodes.get(index.0)
    }

    pub fn nodes(&self) -> &[SemanticNode] {
        &self.nodes
    }

    pub fn definition_count(&self) -> usize {
        self.definitions.len()
    }

    pub fn provenance(&self) -> &[ProvenanceOrigin] {
        &self.provenance
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalysisGraph {
    level: SemanticLevel,
    context: HashContext,
    limits: SemanticLimits,
    provenance: Vec<ProvenanceOrigin>,
    nodes: Vec<SemanticNode>,
    definitions: BTreeMap<Box<str>, DefinitionSpec>,
    completeness: Completeness,
    failure: Option<SemanticError>,
}

impl AnalysisGraph {
    pub const fn completeness(&self) -> Completeness {
        self.completeness
    }

    pub fn failure(&self) -> Option<&SemanticError> {
        self.failure.as_ref()
    }

    pub fn try_into_build(self) -> Result<BuildGraph, SemanticError> {
        Err(SemanticError::IncompleteBuild)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticProjection {
    level: SemanticLevel,
    limits: SemanticLimits,
    requested_node_limit: usize,
    completeness: Completeness,
    symbols: Box<[Box<str>]>,
    subjects: Box<[DigestDescriptor]>,
    node_hashes: Box<[DigestDescriptor]>,
    provenance: Vec<ProvenanceOrigin>,
}

impl SemanticProjection {
    pub const fn level(&self) -> SemanticLevel {
        self.level
    }

    pub const fn limits(&self) -> SemanticLimits {
        self.limits
    }

    pub const fn requested_node_limit(&self) -> usize {
        self.requested_node_limit
    }

    pub const fn completeness(&self) -> Completeness {
        self.completeness
    }

    pub fn symbols(&self) -> Vec<&str> {
        self.symbols.iter().map(AsRef::as_ref).collect()
    }

    pub fn subjects(&self) -> &[DigestDescriptor] {
        &self.subjects
    }

    pub fn node_hashes(&self) -> &[DigestDescriptor] {
        &self.node_hashes
    }

    pub fn provenance(&self) -> &[ProvenanceOrigin] {
        &self.provenance
    }
}

impl BuildGraph {
    pub fn definition_projection(
        &self,
        symbol: &str,
        max_nodes: usize,
    ) -> Result<SemanticProjection, SemanticError> {
        if max_nodes == 0 || !self.definitions.contains_key(symbol) {
            return Err(SemanticError::InvalidDefinition);
        }
        let limit = max_nodes.min(self.limits.max_projection_nodes);
        let mut pending = vec![Box::<str>::from(symbol)];
        let mut subjects = BTreeSet::new();
        while let Some(current) = pending.pop() {
            if !subjects.insert(current.clone()) {
                continue;
            }
            pending.extend(self.definitions[&current].dependencies.iter().cloned());
        }
        let mut node_indexes = BTreeSet::new();
        let mut node_pending = subjects
            .iter()
            .map(|subject| self.definitions[subject].root)
            .collect::<Vec<_>>();
        while let Some(index) = node_pending.pop() {
            if !node_indexes.insert(index) {
                continue;
            }
            if node_indexes.len() > limit {
                return Err(SemanticError::LimitExceeded(GraphLimit::ProjectionNodes));
            }
            node_pending.extend(self.nodes[index.0].children.iter().copied());
        }
        let node_hashes = node_indexes
            .into_iter()
            .map(|index| self.nodes[index.0].content_hash().clone())
            .collect();
        let symbols = subjects.into_iter().collect::<Box<[_]>>();
        Ok(SemanticProjection {
            level: self.level,
            limits: self.limits,
            requested_node_limit: max_nodes,
            completeness: Completeness { complete: true },
            subjects: symbols
                .iter()
                .map(|symbol| self.identities[symbol].subject.clone())
                .collect(),
            symbols,
            node_hashes,
            provenance: self.provenance.clone(),
        })
    }

    pub fn whole_projection(&self, max_nodes: usize) -> Result<SemanticProjection, SemanticError> {
        if max_nodes == 0 || self.nodes.len() > max_nodes.min(self.limits.max_projection_nodes) {
            return Err(SemanticError::LimitExceeded(GraphLimit::ProjectionNodes));
        }
        Ok(SemanticProjection {
            level: self.level,
            limits: self.limits,
            requested_node_limit: max_nodes,
            completeness: Completeness { complete: true },
            symbols: self.definitions.keys().cloned().collect(),
            subjects: self
                .identities
                .values()
                .map(|identity| identity.subject.clone())
                .collect(),
            node_hashes: self
                .nodes
                .iter()
                .map(|node| node.content_hash().clone())
                .collect(),
            provenance: self.provenance.clone(),
        })
    }

    pub fn inspection_json(&self) -> Result<String, SemanticError> {
        let mut output = String::new();
        output.push_str("{\"schema\":\"anvl-semantic-graph/1\",\"edition\":");
        write_json_string(&mut output, self.context.edition());
        output.push_str(",\"semantic_schema\":");
        write_json_string(&mut output, self.context.semantic_schema());
        output.push_str(",\"level\":");
        write_json_string(&mut output, self.level.as_str());
        output
            .push_str(",\"completeness\":{\"schema\":\"anvl-semantic-completeness/1\",\"level\":");
        write_json_string(&mut output, self.level.as_str());
        output.push_str(",\"complete\":true},\"rule_set\":");
        write_digest_json(&mut output, self.context.rule_set());
        output.push_str(",\"semantic_configuration\":");
        write_digest_json(&mut output, self.context.semantic_configuration());
        output.push_str(",\"provenance\":[");
        for (index, origin) in self.provenance.iter().enumerate() {
            if index != 0 {
                output.push(',');
            }
            match origin {
                ProvenanceOrigin::Source(source) => {
                    output.push_str("{\"kind\":\"source\",\"document\":");
                    write_json_string(&mut output, source.document());
                    output.push_str(&format!(
                        ",\"document_version\":{},\"byte_start\":{},\"byte_end\":{}}}",
                        source.document_version(),
                        source.byte_start(),
                        source.byte_end()
                    ));
                }
                ProvenanceOrigin::Derived {
                    rule_id,
                    operation,
                    inputs,
                } => {
                    output.push_str("{\"kind\":\"derived\",\"rule_id\":");
                    write_json_string(&mut output, rule_id);
                    output.push_str(",\"operation\":");
                    write_json_string(&mut output, operation);
                    output.push_str(",\"inputs\":[");
                    write_usize_list(&mut output, inputs.iter().map(|input| input.0));
                    output.push_str("]}");
                }
            }
        }
        output.push_str("],\"nodes\":[");
        for (index, node) in self.nodes.iter().enumerate() {
            if index != 0 {
                output.push(',');
            }
            output.push_str("{\"kind\":");
            write_json_string(&mut output, node.kind.as_str());
            output.push_str(",\"type\":");
            let canonical = node
                .ty
                .canonical_bytes(256)
                .map_err(|_| SemanticError::InvalidNode)?;
            output
                .push_str(std::str::from_utf8(&canonical).map_err(|_| SemanticError::InvalidNode)?);
            output.push_str(",\"effects\":[");
            for (effect_index, effect) in node.effects.as_slice().iter().enumerate() {
                if effect_index != 0 {
                    output.push(',');
                }
                write_json_string(&mut output, effect.as_str());
            }
            output.push_str("],\"value_category\":");
            write_json_string(&mut output, node.value_category.as_str());
            output.push_str(",\"access\":");
            write_json_string(&mut output, node.access.as_str());
            output.push_str(",\"resolved_symbol\":");
            if let Some(symbol) = &node.resolved_symbol {
                write_json_string(&mut output, symbol);
            } else {
                output.push_str("null");
            }
            output.push_str(",\"properties\":");
            match &node.payload {
                SemanticPayload::None => output.push_str("{\"kind\":\"none\"}"),
                SemanticPayload::Text(text) => {
                    output.push_str("{\"kind\":\"text\",\"value\":");
                    write_json_string(&mut output, text);
                    output.push('}');
                }
                SemanticPayload::Boolean(value) => {
                    output.push_str("{\"kind\":\"boolean\",\"value\":");
                    output.push_str(if *value { "true" } else { "false" });
                    output.push('}');
                }
                SemanticPayload::Integer {
                    signed,
                    width,
                    target_width,
                    value,
                } => {
                    output.push_str("{\"kind\":\"integer\",\"signed\":");
                    output.push_str(if *signed { "true" } else { "false" });
                    output.push_str(&format!(",\"width\":{width},\"target_width\":"));
                    if let Some(target_width) = target_width {
                        output.push_str(&target_width.to_string());
                    } else {
                        output.push_str("null");
                    }
                    output.push_str(",\"value\":\"");
                    write_hex(&mut output, value);
                    output.push_str("\"}");
                }
                SemanticPayload::Float { width, bits } => {
                    output.push_str(&format!(
                        "{{\"kind\":\"float\",\"width\":{width},\"bits\":\""
                    ));
                    write_hex(&mut output, bits);
                    output.push_str("\"}");
                }
                SemanticPayload::Character(value) => {
                    output.push_str(&format!("{{\"kind\":\"character\",\"scalar\":{value}}}"));
                }
            }
            output.push_str(",\"children\":[");
            write_usize_list(&mut output, node.children.iter().map(|child| child.0));
            output.push_str("],\"provenance\":");
            output.push_str(&node.provenance.0.to_string());
            output.push_str(",\"content_hash\":");
            write_digest_json(&mut output, node.content_hash());
            output.push('}');
        }
        output.push_str("],\"definitions\":[");
        for (index, (symbol, identity)) in self.identities.iter().enumerate() {
            if index != 0 {
                output.push(',');
            }
            output.push_str("{\"symbol\":");
            write_json_string(&mut output, symbol);
            output.push_str(",\"subject\":");
            write_digest_json(&mut output, &identity.subject);
            output.push_str(",\"component\":");
            write_digest_json(&mut output, &identity.component);
            output.push_str(&format!(",\"ordinal\":{}}}", identity.ordinal));
        }
        output.push_str("]}");
        if output.len() > self.limits.max_explanation_bytes {
            return Err(SemanticError::LimitExceeded(GraphLimit::ExplanationBytes));
        }
        Ok(output)
    }
}

#[derive(Clone)]
struct MaterializedExpression {
    start: usize,
    end: usize,
    index: NodeIndex,
}

pub fn materialize_checked_modules(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    context: HashContext,
    limits: SemanticLimits,
    target_pointer_width: u16,
    document_version: u64,
) -> Result<BuildGraph, SemanticError> {
    materialize_checked_modules_with_workers(
        inputs,
        resolved,
        checked,
        context,
        limits,
        target_pointer_width,
        document_version,
        std::num::NonZeroUsize::MIN,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn materialize_checked_modules_with_workers(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    context: HashContext,
    limits: SemanticLimits,
    target_pointer_width: u16,
    document_version: u64,
    workers: std::num::NonZeroUsize,
) -> Result<BuildGraph, SemanticError> {
    let result = materialize_checked_modules_inner(
        inputs,
        resolved,
        checked,
        context.clone(),
        limits,
        target_pointer_width,
        document_version,
        workers,
        true,
    );
    if result.is_err() {
        // Preserve serial failure precedence when speculative work or the ordered
        // merge reaches any finite limit.
        return materialize_checked_modules_inner(
            inputs,
            resolved,
            checked,
            context,
            limits,
            target_pointer_width,
            document_version,
            std::num::NonZeroUsize::MIN,
            false,
        );
    }
    result
}

#[allow(clippy::too_many_arguments)]
fn materialize_checked_modules_inner(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    context: HashContext,
    limits: SemanticLimits,
    target_pointer_width: u16,
    document_version: u64,
    workers: std::num::NonZeroUsize,
    split_definitions: bool,
) -> Result<BuildGraph, SemanticError> {
    if context.edition() != anvl_spec::EDITION
        || context.semantic_schema() != "anvl-semantic/1"
        || Some(context.rule_set().digest()) != anvl_spec::RULE_SET_HASH.strip_prefix("sha256:")
        || Some(context.semantic_configuration().digest())
            != anvl_spec::SEMANTIC_CONFIGURATION_HASH.strip_prefix("sha256:")
    {
        return Err(SemanticError::InvalidContext);
    }
    if !resolved.is_build_accepted()
        || !checked.is_build_accepted()
        || resolved.trusted_log_stream() != checked.trusted_log_stream()
        || inputs.len() != resolved.modules().len()
        || inputs.len() != checked.source_count()
        || inputs.iter().any(|input| !checked.matches_source(*input))
        || inputs.iter().any(|input| !resolved.matches_source(*input))
        || target_pointer_width != checked.target_pointer_width()
        || !matches!(target_pointer_width, 32 | 64)
    {
        return Err(SemanticError::IncompleteBuild);
    }
    // Expression IDs carry module path/span but no package identity. Do not
    // merge same-path facts across packages, or accept a repeated input in
    // place of another resolved module. General package-qualified IDs are a
    // separate change; source matching alone cannot establish this boundary.
    if inputs
        .iter()
        .map(|input| input.module_path)
        .collect::<BTreeSet<_>>()
        .len()
        != inputs.len()
    {
        return Err(SemanticError::IncompleteBuild);
    }
    let mut builder = SemanticGraphBuilder::new(SemanticLevel::Elaborated, context, limits);
    let source_records = checked
        .expressions()
        .len()
        .saturating_add(checked.declarations().len())
        .saturating_add(32);
    let drops = checked
        .operations()
        .iter()
        .filter(|operation| {
            matches!(
                operation.kind(),
                CheckedOperationKind::Drop | CheckedOperationKind::ReplacementDrop
            )
        })
        .count();
    builder.nodes.reserve(source_records.saturating_add(drops));
    builder
        .provenance
        .reserve(source_records.saturating_add(drops));
    let mut pending_definitions = Vec::new();
    let mut known_definitions = resolved
        .modules()
        .iter()
        .flat_map(|module| {
            module
                .symbols()
                .iter()
                .map(|symbol| Box::<str>::from(symbol.id()))
        })
        .collect::<BTreeSet<_>>();
    // First operator/operation per expression ID, matching the earlier
    // per-expression `find` without rescanning every list for each expression.
    let mut operator_by_expression =
        BTreeMap::<anvl_type::SourceExpressionId, &anvl_type::TypedOperator>::new();
    for operator in checked.operators() {
        if let Some(id) = operator.source_id() {
            operator_by_expression.entry(id).or_insert(operator);
        }
    }
    let mut operation_by_expression = BTreeMap::new();
    for operation in checked.operations() {
        if let Some(id) = operation.source_id() {
            operation_by_expression.entry(id).or_insert(operation);
        }
    }
    for input in inputs {
        let module = resolved
            .module(input.package_id, input.module_path)
            .ok_or(SemanticError::InvalidDefinition)?;
        let root = input.parsed.root().view();
        let split = split_definitions && module.symbols().len() >= 32;
        let syntax_nodes = declaration_nodes(&root);
        let syntax_index = if split {
            HashMap::new()
        } else {
            syntax_span_index_from_root(&root)
        };
        let declarations = DeclarationIndex::new(&syntax_nodes);
        let mut expressions = checked
            .expressions()
            .iter()
            .filter_map(|expression| {
                let id = expression.key();
                (id.module() == module.source_ordinal()).then_some((
                    id.start(),
                    id.end(),
                    expression,
                ))
            })
            .collect::<Vec<_>>();
        expressions.sort_by_key(|(start, end, _)| (end - start, *start, *end));
        let build_expressions =
            |builder: &mut SemanticGraphBuilder,
             expressions: &[(usize, usize, &anvl_type::CheckedExpression)]| {
                materialize_expressions(
                    builder,
                    expressions,
                    *input,
                    module,
                    checked,
                    &syntax_index,
                    &operator_by_expression,
                    &operation_by_expression,
                    target_pointer_width,
                    document_version,
                    false,
                )
            };
        let materialized = if !split {
            build_expressions(&mut builder, &expressions)?
        } else {
            // Hash children inside their definition, then restore the original
            // module-wide expression order (length, start, end) during the merge.
            let positions = expressions
                .iter()
                .enumerate()
                .map(|(index, (start, end, _))| ((*start, *end), index))
                .collect::<HashMap<_, _>>();
            let mut spans = module
                .symbols()
                .iter()
                .map(|symbol| {
                    let declaration = declarations
                        .find(symbol.kind(), symbol.span().start)
                        .ok_or(SemanticError::InvalidDefinition)?;
                    Ok(declaration)
                })
                .collect::<Result<Vec<_>, SemanticError>>()?;
            spans.sort_by_key(|node| node.text_range().start);
            let mut groups = vec![Vec::new(); spans.len() + 1];
            for expression in &expressions {
                let position =
                    spans.partition_point(|node| node.text_range().start <= expression.0);
                let group = position
                    .checked_sub(1)
                    .filter(|&index| expression.1 <= spans[index].text_range().end)
                    .unwrap_or(spans.len());
                groups[group].push(*expression);
            }
            let base = builder.nodes.len();
            if expressions.len() > limits.max_nodes.saturating_sub(base) {
                return Err(SemanticError::LimitExceeded(GraphLimit::Nodes));
            }
            let document: Arc<str> = format!("{}:{}", input.package_id, input.module_path).into();
            let distinct_sources = inputs.len() == 1 && builder.provenance.is_empty();
            let mut origins = Vec::with_capacity(expressions.len());
            for &(start, end, _) in &expressions {
                let origin =
                    SourceOrigin::new_shared(document.clone(), document_version, start, end)?;
                origins.push(if distinct_sources {
                    builder.append_distinct_source_origin(origin)?
                } else {
                    builder.add_source_origin(origin)?
                });
            }
            // Fill the final arena in place. Placeholder nodes are private and
            // cannot escape; every slot must be replaced before publication.
            let placeholder = SemanticNode {
                node_id: 0,
                kind: SemanticKind::Literal,
                ty: Arc::new(CanonicalType::Primitive(anvl_type::PrimitiveType::Unit)),
                effects: anvl_type::ClosedEffects::default(),
                value_category: ValueCategory::Value,
                access: AccessTransition::None,
                resolved_symbol: None,
                children: Box::new([]),
                provenance: ProvenanceIndex(0),
                payload: SemanticPayload::None,
                content_hash: NodeDigest::new([0; 32]),
            };
            builder.nodes.resize(base + expressions.len(), placeholder);
            let mut filled = vec![false; expressions.len()];
            let materialized = expressions
                .iter()
                .enumerate()
                .map(|(position, &(start, end, _))| MaterializedExpression {
                    start,
                    end,
                    index: NodeIndex(base + position),
                })
                .collect::<Vec<_>>();
            let context = builder.context.clone();
            anvl_type::parallel::for_each_ordered(
                &groups,
                workers,
                |index, group| {
                    let mut local = SemanticGraphBuilder::new(
                        SemanticLevel::Elaborated,
                        context.clone(),
                        limits,
                    );
                    local.nodes.reserve(group.len());
                    local.provenance.reserve(group.len());
                    let index = if group.is_empty() {
                        HashMap::new()
                    } else {
                        syntax_span_index_from_root(spans.get(index).unwrap_or(&root))
                    };
                    let materialized = materialize_expressions(
                        &mut local,
                        group,
                        *input,
                        module,
                        checked,
                        &index,
                        &operator_by_expression,
                        &operation_by_expression,
                        target_pointer_width,
                        document_version,
                        true,
                    )?;
                    Ok::<_, SemanticError>((local.nodes, materialized))
                },
                |_, result| {
                    let (nodes, local_expressions) = result?;
                    for (mut node, expression) in nodes.into_iter().zip(&local_expressions) {
                        for child in &mut node.children {
                            let expression = &local_expressions[child.0];
                            child.0 = base + positions[&(expression.start, expression.end)];
                        }
                        let position = positions[&(expression.start, expression.end)];
                        if filled[position] {
                            return Err(SemanticError::InvalidNode);
                        }
                        filled[position] = true;
                        node.node_id = (base + position) as u64;
                        node.provenance = origins[position];
                        builder.child_edges = builder
                            .child_edges
                            .checked_add(node.children.len())
                            .filter(|&count| count <= limits.max_child_edges)
                            .ok_or(SemanticError::LimitExceeded(GraphLimit::ChildEdges))?;
                        builder.property_bytes = builder
                            .property_bytes
                            .checked_add(semantic_payload_bytes(&node.payload))
                            .filter(|&count| count <= limits.max_property_bytes)
                            .ok_or(SemanticError::LimitExceeded(GraphLimit::PropertyBytes))?;
                        builder.nodes[base + position] = node;
                    }
                    Ok::<_, SemanticError>(())
                },
            )?;
            if filled.iter().any(|filled| !filled) {
                return Err(SemanticError::IncompleteBuild);
            }
            materialized
        };
        let materialized_by_start = materialized
            .iter()
            .enumerate()
            .map(|(position, expression)| (expression.start, position))
            .collect::<BTreeSet<_>>();
        let mut generated_operations = Vec::<MaterializedExpression>::new();
        let mut generated_by_start = BTreeSet::<(usize, usize)>::new();

        for operation in checked.operations().iter().filter(|operation| {
            matches!(
                operation.kind(),
                CheckedOperationKind::Drop | CheckedOperationKind::ReplacementDrop
            )
        }) {
            let Some(id) = operation
                .source_id()
                .filter(|id| id.module() == module.source_ordinal())
            else {
                continue;
            };
            let (start, end) = (id.start(), id.end());
            let provenance = add_materialized_origin(
                &mut builder,
                SourceOrigin::new(
                    &format!("{}:{}", input.package_id, input.module_path),
                    document_version,
                    start,
                    end,
                )?,
                &materialized,
                &materialized_by_start,
            )?;
            let index = builder.add_node(
                NodeSpec::new(
                    match operation.kind() {
                        CheckedOperationKind::Drop => SemanticKind::Drop,
                        CheckedOperationKind::ReplacementDrop => SemanticKind::ReplacementDrop,
                        CheckedOperationKind::Copy | CheckedOperationKind::Move => unreachable!(),
                    },
                    CanonicalType::Primitive(anvl_type::PrimitiveType::Unit),
                    provenance,
                )
                .text(operation.subject()),
            )?;
            generated_by_start.insert((start, generated_operations.len()));
            generated_operations.push(MaterializedExpression { start, end, index });
        }

        for symbol in module.symbols() {
            let external = resolved.external_function(symbol.id());
            if external != checked.external_function(symbol.id()) {
                return Err(SemanticError::IncompleteBuild);
            }
            if let Some(operation) = external {
                let profile = resolved
                    .trusted_log_stream()
                    .ok_or(SemanticError::IncompleteBuild)?;
                let ty = checked
                    .declaration(symbol.id())
                    .and_then(|declaration| declaration.ty())
                    .ok_or(SemanticError::IncompleteBuild)?;
                let CanonicalType::Function { effects, .. } = ty else {
                    return Err(SemanticError::IncompleteBuild);
                };
                let provenance =
                    builder.add_derived_origin("Decision-0046", operation.name(), [])?;
                // Fixed-profile content, not a new digest domain or a grant.
                // Provenance/interface notes alone are not fingerprinted.
                let mut payload = format!("log-stream-0.1:{}:", operation.name());
                write_hex(&mut payload, profile.types_digest());
                payload.push(':');
                write_hex(&mut payload, profile.catalog_digest());
                let root = builder.add_node(
                    NodeSpec::new(SemanticKind::Reference, ty.clone(), provenance)
                        .resolved_symbol(symbol.id())
                        .effects(effects.iter().copied())
                        .text(&payload),
                )?;
                let mut definition =
                    DefinitionSpec::new(symbol.id(), DeclarationKind::Function, root)
                        .signature(canonical_type_transcript(ty, &limits)?);
                let mut dependencies = BTreeSet::new();
                let mut dependency_budget = limits.max_nodes;
                collect_type_dependencies(ty, &mut dependencies, &mut dependency_budget)?;
                for dependency in dependencies {
                    if !known_definitions.contains(&dependency) {
                        return Err(SemanticError::MissingDependency);
                    }
                    definition = definition.dependency(&dependency);
                }
                pending_definitions.push(definition);
                continue;
            }
            let declaration = declarations
                .find(symbol.kind(), symbol.span().start)
                .ok_or(SemanticError::InvalidDefinition)?;
            let span = declaration.text_range();
            let declaration_type = checked
                .declaration(symbol.id())
                .and_then(|declaration| declaration.ty())
                .ok_or(SemanticError::IncompleteBuild)?;
            let mut children = direct_contained_expression_indexes(
                span.start,
                span.end,
                &materialized,
                &materialized_by_start,
            );
            children.extend(
                generated_by_start
                    .range((span.start, 0)..=(span.end, usize::MAX))
                    .map(|&(_, position)| &generated_operations[position])
                    .filter(|operation| span.start <= operation.start && operation.end <= span.end)
                    .map(|operation| operation.index),
            );
            children.sort_by_key(|index| index.0);
            let provenance = add_materialized_origin(
                &mut builder,
                SourceOrigin::new(
                    &format!("{}:{}", input.package_id, input.module_path),
                    document_version,
                    span.start,
                    span.end,
                )?,
                &materialized,
                &materialized_by_start,
            )?;
            let kind = match symbol.kind() {
                ResolvedDeclarationKind::Struct => SemanticKind::Record,
                ResolvedDeclarationKind::Enum => SemanticKind::Variant,
                ResolvedDeclarationKind::Type => SemanticKind::Reference,
                ResolvedDeclarationKind::Const => SemanticKind::Binding,
                ResolvedDeclarationKind::Fn => SemanticKind::Block,
            };
            let effects = match declaration_type {
                CanonicalType::Function { effects, .. } => effects.to_vec(),
                _ => Vec::new(),
            };
            let root = builder.add_node(
                NodeSpec::new(kind, declaration_type.clone(), provenance)
                    .resolved_symbol(symbol.id())
                    .effects(effects)
                    .children(children),
            )?;
            let mut definition =
                DefinitionSpec::new(symbol.id(), declaration_kind(symbol.kind()), root)
                    .signature(canonical_type_transcript(declaration_type, &limits)?);
            let mut declared_dependencies = BTreeSet::new();
            let mut dependency_budget = limits.max_nodes;
            collect_type_dependencies(
                declaration_type,
                &mut declared_dependencies,
                &mut dependency_budget,
            )?;
            if matches!(
                symbol.kind(),
                ResolvedDeclarationKind::Struct | ResolvedDeclarationKind::Enum
            ) {
                let (arity, shape) = checked
                    .nominal_declaration(symbol.id())
                    .ok_or(SemanticError::IncompleteBuild)?;
                definition.nominal_shape = encode_nominal_shape(arity, &shape, &limits)?.into();
                let mut collect = |ty: &CanonicalType| {
                    collect_type_dependencies(
                        ty,
                        &mut declared_dependencies,
                        &mut dependency_budget,
                    )
                };
                match &shape {
                    CheckedDeclarationShape::Record(fields) => {
                        for (_, ty) in fields.iter() {
                            collect(ty)?;
                        }
                    }
                    CheckedDeclarationShape::Enum(variants) => {
                        for (_, payload) in variants.iter() {
                            match payload {
                                CheckedDeclarationPayload::Unit => {}
                                CheckedDeclarationPayload::Tuple(types) => {
                                    for ty in types.iter() {
                                        collect(ty)?;
                                    }
                                }
                                CheckedDeclarationPayload::Record(fields) => {
                                    for (_, ty) in fields.iter() {
                                        collect(ty)?;
                                    }
                                }
                            }
                        }
                    }
                    CheckedDeclarationShape::Opaque => {}
                }
                definition.checked_nominal = Some((arity, shape));
            }
            // Expressions and drops inside the declaration, in creation order.
            let inside = |by_start: &BTreeSet<(usize, usize)>,
                          expressions: &[MaterializedExpression]| {
                let mut positions = by_start
                    .range((span.start, 0)..=(span.end, usize::MAX))
                    .map(|&(_, position)| position)
                    .filter(|&position| expressions[position].end <= span.end)
                    .collect::<Vec<_>>();
                positions.sort_unstable();
                positions
            };
            let inside_materialized = inside(&materialized_by_start, &materialized);
            let inside_generated = inside(&generated_by_start, &generated_operations);
            for expression in inside_materialized
                .iter()
                .map(|&position| &materialized[position])
                .chain(
                    inside_generated
                        .iter()
                        .map(|&position| &generated_operations[position]),
                )
            {
                collect_type_dependencies(
                    builder.nodes[expression.index.0].ty(),
                    &mut declared_dependencies,
                    &mut dependency_budget,
                )?;
            }
            let dependencies = inside_materialized
                .iter()
                .map(|&position| &materialized[position])
                .filter_map(|expression| builder.nodes[expression.index.0].resolved_symbol())
                .filter(|dependency| known_definitions.contains(*dependency))
                .collect::<BTreeSet<_>>();
            for dependency in dependencies {
                definition = definition.dependency(dependency);
            }
            for expression in inside_materialized
                .iter()
                .map(|&position| &materialized[position])
            {
                if let Some(dependency) = builder.nodes[expression.index.0].resolved_symbol()
                    && checked
                        .lowering_facts()
                        .builtin_function_type(dependency)
                        .is_some()
                {
                    declared_dependencies.insert(dependency.into());
                }
            }
            for dependency in declared_dependencies {
                if !known_definitions.contains(&dependency) {
                    let builtin =
                        checked_builtin_definition(&dependency, checked, &mut builder, &limits)?;
                    pending_definitions.push(builtin);
                    known_definitions.insert(dependency.clone());
                }
                definition = definition.dependency(&dependency);
            }
            pending_definitions.push(definition);
        }
    }
    drop(operator_by_expression);
    drop(operation_by_expression);
    for definition in pending_definitions {
        builder.add_definition(definition)?;
    }
    let mut graph = builder.finish_build()?;
    let mut declarations = BTreeMap::new();
    let mut functions = BTreeMap::new();
    let mut log_stream_operations = BTreeMap::new();
    let log_stream_types = if checked.trusted_log_stream().is_some() {
        resolved
            .module("pkg:anvl-log-stream-0.1", "log_stream")
            .ok_or(SemanticError::IncompleteBuild)?
            .symbols()
            .iter()
            .filter(|symbol| symbol.kind() == anvl_resolve::DeclarationKind::Enum)
            .map(|symbol| Box::<str>::from(symbol.id()))
            .collect()
    } else {
        BTreeSet::new()
    };
    for (symbol, definition) in &mut graph.definitions {
        if definition.kind == DeclarationKind::Function {
            // This root and its canonical transcript already passed checked
            // materialization and SemanticLimits before the context is minted.
            let ty = graph
                .nodes
                .get(definition.root.0)
                .ok_or(SemanticError::IncompleteBuild)?
                .ty();
            let CanonicalType::Function { parameters, .. } = ty else {
                return Err(SemanticError::IncompleteBuild);
            };
            let parameter_copy = checked
                .lowering_facts()
                .parameter_copy(symbol)
                .ok_or(SemanticError::IncompleteBuild)?;
            if parameter_copy.len() != parameters.len() {
                return Err(SemanticError::IncompleteBuild);
            }
            let subject = graph
                .metadata
                .identities
                .get(symbol)
                .ok_or(SemanticError::IncompleteBuild)?
                .subject
                .clone();
            if let Some(operation) = checked.external_function(symbol) {
                log_stream_operations.insert(subject.clone(), operation);
            }
            functions.insert(subject, (ty.clone(), parameter_copy.into()));
        }
        if let Some((generic_arity, shape)) = definition.checked_nominal.take() {
            let subject = graph
                .metadata
                .identities
                .get(symbol)
                .ok_or(SemanticError::IncompleteBuild)?
                .subject
                .clone();
            declarations.insert(
                symbol.clone(),
                CheckedNominalDeclaration {
                    subject,
                    generic_arity,
                    shape,
                },
            );
        }
    }
    Arc::get_mut(&mut graph.metadata)
        .expect("unpublished metadata")
        .nominal_context = Some(Arc::new(CheckedNominalContext {
        authority: graph.context.clone(),
        sources: checked
            .source_binding()
            .ok_or(SemanticError::IncompleteBuild)?,
        target_pointer_width,
        declarations,
        functions,
        function_instantiations: BTreeMap::new(),
        log_stream_operations,
        log_stream_types,
    }));
    Ok(graph)
}

#[allow(clippy::too_many_arguments)]
fn add_materialized_origin(
    builder: &mut SemanticGraphBuilder,
    origin: SourceOrigin,
    materialized: &[MaterializedExpression],
    by_start: &BTreeSet<(usize, usize)>,
) -> Result<ProvenanceIndex, SemanticError> {
    for &(_, position) in by_start.range((origin.byte_start, 0)..=(origin.byte_start, usize::MAX)) {
        let expression = &materialized[position];
        if expression.end == origin.byte_end {
            let provenance = builder.nodes[expression.index.0].provenance;
            if builder.provenance[provenance.0] == ProvenanceOrigin::Source(origin.clone()) {
                return Ok(provenance);
            }
        }
    }
    builder.add_source_origin(origin)
}

#[allow(clippy::too_many_arguments)]
fn materialize_expressions(
    builder: &mut SemanticGraphBuilder,
    expressions: &[(usize, usize, &anvl_type::CheckedExpression)],
    input: ModuleInput<'_>,
    module: &anvl_resolve::ResolvedModule,
    checked: &CheckedGraph,
    syntax_index: &HashMap<(usize, usize), SyntaxNode>,
    operator_by_expression: &BTreeMap<anvl_type::SourceExpressionId, &anvl_type::TypedOperator>,
    operation_by_expression: &BTreeMap<anvl_type::SourceExpressionId, &anvl_type::CheckedOperation>,
    target_pointer_width: u16,
    document_version: u64,
    distinct_sources: bool,
) -> Result<Vec<MaterializedExpression>, SemanticError> {
    let document: Arc<str> = format!("{}:{}", input.package_id, input.module_path).into();
    let mut materialized = Vec::<MaterializedExpression>::with_capacity(expressions.len());
    let mut materialized_by_start = BTreeSet::new();
    for &(start, end, expression) in expressions {
        let syntax = best_syntax_node(syntax_index, start, end);
        let children =
            direct_contained_expression_indexes(start, end, &materialized, &materialized_by_start);
        let origin = SourceOrigin::new_shared(document.clone(), document_version, start, end)?;
        let provenance = if distinct_sources {
            builder.append_distinct_source_origin(origin)?
        } else {
            builder.add_source_origin(origin)?
        };
        let operator = operator_by_expression.get(&expression.key()).copied();
        let syntax_summary = ExpressionSyntax::new(syntax.as_ref());
        let (mut kind, mut payload, mut access) = classify_expression(
            syntax.as_ref(),
            &syntax_summary,
            operator,
            expression.ty(),
            target_pointer_width,
        );
        if kind == SemanticKind::Reference
            && let Some(binder) = checked.lowering_facts().local_read(&expression.key())
        {
            payload = Some(SemanticPayload::Text(
                format!(
                    "local:{}:{}:{}",
                    binder.owner_symbol(),
                    binder.scope_ordinal(),
                    binder.binder_ordinal()
                )
                .into(),
            ));
        }
        if let Some(operation) = operation_by_expression.get(&expression.key()).copied() {
            match operation.kind() {
                CheckedOperationKind::Copy => {
                    kind = SemanticKind::Copy;
                    payload = Some(SemanticPayload::Text(operation.subject().into()));
                }
                CheckedOperationKind::Move => {
                    kind = SemanticKind::Move;
                    access = AccessTransition::Take;
                    payload = Some(SemanticPayload::Text(operation.subject().into()));
                }
                CheckedOperationKind::Drop | CheckedOperationKind::ReplacementDrop => {}
            }
        }
        let resolved_symbol = checked
            .lowering_facts()
            .function_value(&expression.key())
            .map(Box::<str>::from)
            .or_else(|| local_resolved_symbol(syntax_summary.path.as_deref(), module));
        let mut effects = expression.effects().to_vec();
        if kind == SemanticKind::ContractCheck && !effects.contains(&Effect::Panic) {
            effects.push(Effect::Panic);
        }
        let mut spec = NodeSpec::new(kind, expression.ty().clone(), provenance)
            .effects(effects)
            .children(children)
            .access(access)
            .value_category(
                if matches!(
                    expression.ty(),
                    CanonicalType::Primitive(anvl_type::PrimitiveType::Never)
                ) {
                    ValueCategory::Never
                } else {
                    ValueCategory::Value
                },
            );
        if let Some(payload) = payload {
            spec = spec.payload(payload);
        }
        spec.resolved_symbol = resolved_symbol;
        let index = builder.add_node(spec)?;
        materialized_by_start.insert((start, materialized.len()));
        materialized.push(MaterializedExpression { start, end, index });
    }

    Ok(materialized)
}

fn declaration_nodes(root: &SyntaxNode) -> Vec<SyntaxNode> {
    let mut nodes = Vec::new();
    let mut pending = vec![root.clone()];
    while let Some(node) = pending.pop() {
        if let NodeKind::Syntax(kind) = node.kind()
            && declaration_syntax_slot(kind).is_some()
        {
            nodes.push(node);
        } else {
            let mut children = node.children().collect::<Vec<_>>();
            children.reverse();
            pending.extend(children);
        }
    }
    nodes
}

fn checked_builtin_definition(
    symbol: &str,
    checked: &CheckedGraph,
    builder: &mut SemanticGraphBuilder,
    limits: &SemanticLimits,
) -> Result<DefinitionSpec, SemanticError> {
    if let Some(ty) = checked.lowering_facts().builtin_function_type(symbol) {
        let provenance =
            builder.add_derived_origin("EFF-003", "checked-prelude-function-value", [])?;
        let CanonicalType::Function { effects, .. } = ty else {
            return Err(SemanticError::IncompleteBuild);
        };
        let root = builder.add_node(
            NodeSpec::new(SemanticKind::Block, ty.clone(), provenance)
                .resolved_symbol(symbol)
                .effects(effects.to_vec()),
        )?;
        return Ok(DefinitionSpec::new(symbol, DeclarationKind::Function, root)
            .signature(canonical_type_transcript(ty, limits)?));
    }
    // Only generated prelude declarations can fill absent source dependencies.
    // Their shapes come from the same accepted checker as source declarations.
    let builtin = anvl_spec::PRELUDE_NOMINAL_TYPES
        .iter()
        .find(|builtin| builtin.symbol == symbol)
        .ok_or(SemanticError::MissingDependency)?;
    let (arity, shape) = checked
        .nominal_declaration(symbol)
        .ok_or(SemanticError::IncompleteBuild)?;
    let (kind, node_kind) = match builtin.kind {
        anvl_spec::PreludeNominalKind::Enum => (DeclarationKind::Enum, SemanticKind::Variant),
        anvl_spec::PreludeNominalKind::Opaque => (DeclarationKind::Type, SemanticKind::Reference),
    };
    let ty = CanonicalType::Nominal {
        symbol: symbol.into(),
        arguments: (0..arity)
            .map(|ordinal| CanonicalType::Parameter { ordinal })
            .collect(),
    };
    let provenance =
        builder.add_derived_origin("Decision-0047", "checked-prelude-declaration", [])?;
    let root = builder
        .add_node(NodeSpec::new(node_kind, ty.clone(), provenance).resolved_symbol(symbol))?;
    let mut definition =
        DefinitionSpec::new(symbol, kind, root).signature(canonical_type_transcript(&ty, limits)?);
    definition.nominal_shape = encode_nominal_shape(arity, &shape, limits)?.into();
    definition.checked_nominal = Some((arity, shape));
    Ok(definition)
}

fn collect_type_dependencies(
    ty: &CanonicalType,
    dependencies: &mut BTreeSet<Box<str>>,
    remaining: &mut usize,
) -> Result<(), SemanticError> {
    *remaining = remaining
        .checked_sub(1)
        .ok_or(SemanticError::LimitExceeded(GraphLimit::Nodes))?;
    match ty {
        CanonicalType::Nominal { symbol, arguments } => {
            dependencies.insert(symbol.clone());
            for argument in arguments.iter() {
                collect_type_dependencies(argument, dependencies, remaining)?;
            }
        }
        CanonicalType::Tuple(elements) => {
            for element in elements.iter() {
                collect_type_dependencies(element, dependencies, remaining)?;
            }
        }
        CanonicalType::Array { element, .. } => {
            collect_type_dependencies(element, dependencies, remaining)?
        }
        CanonicalType::Function {
            parameters, result, ..
        } => {
            for parameter in parameters.iter() {
                collect_type_dependencies(&parameter.ty, dependencies, remaining)?;
            }
            collect_type_dependencies(result, dependencies, remaining)?;
        }
        CanonicalType::Primitive(_) | CanonicalType::Parameter { .. } => {}
    }
    Ok(())
}

fn encode_nominal_shape(
    arity: u32,
    shape: &CheckedDeclarationShape,
    limits: &SemanticLimits,
) -> Result<Vec<u8>, SemanticError> {
    fn fields(
        values: &[(Box<str>, CanonicalType)],
        limits: &SemanticLimits,
    ) -> Result<Vec<Vec<u8>>, SemanticError> {
        values
            .iter()
            .enumerate()
            .map(|(ordinal, (name, ty))| {
                let mut field = Encoder::new(limits.max_transcript_bytes);
                let ordinal =
                    u32::try_from(ordinal).map_err(|_| SemanticError::InvalidDefinition)?;
                field.field(0x01, &ordinal.to_be_bytes())?;
                field.field(0x02, name.as_bytes())?;
                field.field(0x03, &canonical_type_transcript(ty, limits)?)?;
                Ok(field.finish())
            })
            .collect()
    }
    let mut encoder = Encoder::new(limits.max_transcript_bytes);
    encoder.field(0x01, b"anvl-nominal-shape/1")?;
    let (kind, entries) = match shape {
        CheckedDeclarationShape::Record(values) => ("struct", fields(values, limits)?),
        CheckedDeclarationShape::Opaque => ("opaque", Vec::new()),
        CheckedDeclarationShape::Enum(variants) => {
            let entries = variants
                .iter()
                .enumerate()
                .map(|(ordinal, (name, payload))| {
                    let mut variant = Encoder::new(limits.max_transcript_bytes);
                    let ordinal =
                        u32::try_from(ordinal).map_err(|_| SemanticError::InvalidDefinition)?;
                    variant.field(0x01, &ordinal.to_be_bytes())?;
                    variant.field(0x02, name.as_bytes())?;
                    let (kind, items) = match payload {
                        CheckedDeclarationPayload::Unit => ("unit", Vec::new()),
                        CheckedDeclarationPayload::Tuple(types) => (
                            "tuple",
                            types
                                .iter()
                                .map(|ty| canonical_type_transcript(ty, limits))
                                .collect::<Result<Vec<_>, _>>()?,
                        ),
                        CheckedDeclarationPayload::Record(values) => {
                            ("record", fields(values, limits)?)
                        }
                    };
                    variant.field(0x03, kind.as_bytes())?;
                    variant.list(0x04, items.iter().map(Vec::as_slice))?;
                    Ok(variant.finish())
                })
                .collect::<Result<Vec<_>, SemanticError>>()?;
            ("enum", entries)
        }
    };
    encoder.field(0x02, kind.as_bytes())?;
    encoder.field(0x03, &arity.to_be_bytes())?;
    encoder.list(0x04, entries.iter().map(Vec::as_slice))?;
    Ok(encoder.finish())
}

/// The existing nominal shape encoding, borrowed from authenticated metadata.
pub fn checked_nominal_shape_transcript(
    declaration: &CheckedNominalDeclaration,
    limits: SemanticLimits,
) -> Result<Box<[u8]>, SemanticError> {
    Ok(
        encode_nominal_shape(declaration.generic_arity(), declaration.shape(), &limits)?
            .into_boxed_slice(),
    )
}

fn syntax_span_index_from_root(root: &SyntaxNode) -> HashMap<(usize, usize), SyntaxNode> {
    fn visit(node: &SyntaxNode, index: &mut HashMap<(usize, usize), SyntaxNode>) {
        let span = node.text_range();
        index
            .entry((span.start, span.end))
            .and_modify(|selected| {
                if syntax_priority(node) >= syntax_priority(selected) {
                    *selected = node.clone();
                }
            })
            .or_insert_with(|| node.clone());
        for child in node.children() {
            visit(&child, index);
        }
    }
    // Consecutive wrappers share a range. Counting range transitions is an
    // allocation-free upper bound on distinct keys and avoids arena growth.
    fn count(node: &SyntaxNode, previous: &mut Option<(usize, usize)>) -> usize {
        let span = node.text_range();
        let key = (span.start, span.end);
        let mut total = usize::from(*previous != Some(key));
        *previous = Some(key);
        for child in node.children() {
            total += count(&child, previous);
        }
        total
    }
    let mut index = HashMap::with_capacity(count(root, &mut None));
    visit(root, &mut index);
    index
}

#[cfg(test)]
fn all_syntax_nodes(root: &SyntaxNode) -> Vec<SyntaxNode> {
    fn collect(node: &SyntaxNode, output: &mut Vec<SyntaxNode>) {
        output.push(node.clone());
        for child in node.children() {
            collect(&child, output);
        }
    }
    let mut output = Vec::new();
    collect(root, &mut output);
    output
}

#[cfg(test)]
fn syntax_span_index(nodes: &[SyntaxNode]) -> HashMap<(usize, usize), SyntaxNode> {
    let mut index: HashMap<(usize, usize), SyntaxNode> = HashMap::with_capacity(nodes.len());
    for node in nodes {
        #[cfg(test)]
        span_index_tests::span_read();
        let span = node.text_range();
        index
            .entry((span.start, span.end))
            .and_modify(|selected| {
                // max_by_key selected the last traversal node on equal priority.
                if syntax_priority(node) >= syntax_priority(selected) {
                    *selected = node.clone();
                }
            })
            .or_insert_with(|| node.clone());
    }
    index
}

fn best_syntax_node(
    index: &HashMap<(usize, usize), SyntaxNode>,
    start: usize,
    end: usize,
) -> Option<SyntaxNode> {
    index.get(&(start, end)).cloned()
}

fn syntax_priority(node: &SyntaxNode) -> u8 {
    match node.kind() {
        NodeKind::Syntax(SyntaxKind::ContractExpression) => 4,
        NodeKind::Syntax(
            SyntaxKind::Additive
            | SyntaxKind::Multiplicative
            | SyntaxKind::Shift
            | SyntaxKind::Unary
            | SyntaxKind::IndexSuffix
            | SyntaxKind::CallSuffix
            | SyntaxKind::TrySuffix,
        ) => 3,
        NodeKind::Syntax(SyntaxKind::Expression) => 2,
        NodeKind::Syntax(_) => 1,
        NodeKind::Error => 0,
    }
}

/// Expressions strictly inside `start..end` that no other such expression
/// strictly contains, ordered by source position. `by_start` holds
/// `(start, position)` for every entry of `expressions`.
fn direct_contained_expression_indexes(
    start: usize,
    end: usize,
    expressions: &[MaterializedExpression],
    by_start: &BTreeSet<(usize, usize)>,
) -> Vec<NodeIndex> {
    let mut contained = by_start
        .range((start, 0)..=(end, usize::MAX))
        .map(|&(_, position)| &expressions[position])
        .filter(|expression| {
            expression.end <= end && (start != expression.start || end != expression.end)
        })
        .collect::<Vec<_>>();
    // With candidates ordered by start, then by end descending, an expression
    // is strictly contained by another candidate exactly when an earlier
    // candidate with a different span reaches at least as far.
    contained.sort_by_key(|expression| (expression.start, std::cmp::Reverse(expression.end)));
    let mut direct = Vec::new();
    let mut reach_before_group: Option<usize> = None;
    let mut group = 0;
    while group < contained.len() {
        let span = (contained[group].start, contained[group].end);
        let mut next = group;
        while next < contained.len() && (contained[next].start, contained[next].end) == span {
            if reach_before_group.is_none_or(|reach| reach < span.1) {
                direct.push(contained[next].index);
            }
            next += 1;
        }
        reach_before_group = Some(reach_before_group.map_or(span.1, |reach| reach.max(span.1)));
        group = next;
    }
    // Arena insertion follows subtree size. Operand order must instead follow
    // the source, so renaming one operand cannot reverse the child hashes.
    direct
}

struct ExpressionSyntax {
    kind: SemanticKind,
    priority: u8,
    path: Option<Box<str>>,
    take: bool,
}

impl ExpressionSyntax {
    fn new(node: Option<&SyntaxNode>) -> Self {
        let mut summary = Self {
            kind: SemanticKind::Literal,
            priority: 11,
            path: None,
            take: false,
        };
        if let Some(node) = node {
            summary.visit(node);
        }
        summary
    }

    fn visit(&mut self, node: &SyntaxNode) {
        let selected = match node.kind() {
            NodeKind::Syntax(SyntaxKind::ContractExpression) => {
                Some((0, SemanticKind::ContractCheck))
            }
            NodeKind::Syntax(SyntaxKind::TrySuffix) => Some((1, SemanticKind::Propagate)),
            NodeKind::Syntax(SyntaxKind::CallSuffix) => Some((2, SemanticKind::Call)),
            NodeKind::Syntax(SyntaxKind::IndexSuffix) => Some((3, SemanticKind::CheckedIndex)),
            NodeKind::Syntax(SyntaxKind::IfExpression) => Some((4, SemanticKind::If)),
            NodeKind::Syntax(SyntaxKind::MatchExpression) => Some((5, SemanticKind::Match)),
            NodeKind::Syntax(SyntaxKind::LoopExpression) => Some((6, SemanticKind::Loop)),
            NodeKind::Syntax(SyntaxKind::WhileExpression) => Some((7, SemanticKind::While)),
            NodeKind::Syntax(SyntaxKind::ForExpression) => Some((8, SemanticKind::For)),
            NodeKind::Syntax(SyntaxKind::ArrayExpression) => Some((9, SemanticKind::Array)),
            NodeKind::Syntax(SyntaxKind::PathPrimary) => Some((10, SemanticKind::Reference)),
            _ => None,
        };
        if let Some((priority, kind)) = selected
            && priority < self.priority
        {
            self.priority = priority;
            self.kind = kind;
        }
        if node.kind() == NodeKind::Syntax(SyntaxKind::Path) && self.path.is_none() {
            self.path = Some(
                node.tokens()
                    .filter(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
                    .map(|token| token.text().to_owned())
                    .collect::<String>()
                    .into_boxed_str(),
            );
        }
        for element in node.children_with_tokens() {
            match element {
                anvl_syntax::SyntaxElementView::Node(child) => self.visit(&child),
                anvl_syntax::SyntaxElementView::Token(token) => {
                    self.take |= token.leaf_kind() == LeafKind::Token(TokenKind::KwTake);
                }
            }
        }
    }
}

fn classify_expression(
    node: Option<&SyntaxNode>,
    syntax: &ExpressionSyntax,
    operator: Option<&anvl_type::TypedOperator>,
    ty: &CanonicalType,
    target_pointer_width: u16,
) -> (SemanticKind, Option<SemanticPayload>, AccessTransition) {
    if let Some(operator) = operator {
        return (
            if operator.failures().is_empty() {
                SemanticKind::Operator
            } else {
                SemanticKind::CheckedArithmetic
            },
            Some(SemanticPayload::Text(operator.symbol().into())),
            AccessTransition::None,
        );
    }
    let Some(node) = node else {
        return (SemanticKind::Error, None, AccessTransition::None);
    };
    // Inspect only transparent single-child expression wrappers. Searching all
    // descendants would mistake a seed call for the repeat itself, or a repeat
    // argument for its enclosing call/index/ordinary array.
    let mut shape = node.clone();
    while matches!(
        shape.kind(),
        NodeKind::Syntax(
            SyntaxKind::Expression
                | SyntaxKind::Primary
                | SyntaxKind::Postfix
                | SyntaxKind::Unary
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
        )
    ) {
        let mut nested = shape.children();
        let Some(child) = nested.next() else { break };
        if nested.next().is_some() {
            break;
        }
        shape = child;
    }
    if shape.kind() == NodeKind::Syntax(SyntaxKind::ArrayRepeatExpression) {
        return (SemanticKind::ArrayRepeat, None, AccessTransition::None);
    }
    let kind = if syntax.kind == SemanticKind::Call {
        if syntax.path.as_deref().is_some_and(|value| {
            matches!(
                value,
                "box"
                    | "try_box"
                    | "text::clone"
                    | "text::from_char"
                    | "text::try_clone"
                    | "text::concat"
                    | "text::try_concat"
                    | "text::slice"
            )
        }) {
            SemanticKind::AllocationBoundary
        } else {
            SemanticKind::Call
        }
    } else {
        syntax.kind
    };
    let access = if syntax.take {
        AccessTransition::Take
    } else if kind == SemanticKind::Reference {
        AccessTransition::Read
    } else {
        AccessTransition::None
    };
    let payload = match kind {
        SemanticKind::Reference | SemanticKind::Call => {
            syntax.path.clone().map(SemanticPayload::Text)
        }
        SemanticKind::AllocationBoundary => Some(SemanticPayload::Text(
            if syntax
                .path
                .as_deref()
                .is_some_and(|name| name.contains("try_"))
            {
                "alloc_error_result"
            } else {
                "resource_abort"
            }
            .into(),
        )),
        SemanticKind::Literal => literal_payload(node, ty, target_pointer_width),
        _ => None,
    };
    (kind, payload, access)
}

fn literal_payload(
    node: &SyntaxNode,
    ty: &CanonicalType,
    target_pointer_width: u16,
) -> Option<SemanticPayload> {
    let token = node.tokens().find(|token| {
        matches!(
            token.leaf_kind(),
            LeafKind::Token(
                TokenKind::IntegerLiteral
                    | TokenKind::FloatLiteral
                    | TokenKind::CharacterLiteral
                    | TokenKind::TextLiteral
                    | TokenKind::KwTrue
                    | TokenKind::KwFalse
            )
        )
    })?;
    match token.leaf_kind() {
        LeafKind::Token(TokenKind::KwTrue) => Some(SemanticPayload::Boolean(true)),
        LeafKind::Token(TokenKind::KwFalse) => Some(SemanticPayload::Boolean(false)),
        LeafKind::Token(_) => {
            let source = SourceText::new(token.text().as_bytes().to_vec());
            let lexical = lex(&source, LexLimits::new(token.text().len().max(1))).ok()?;
            let value = lexical
                .items()
                .iter()
                .find_map(|item| item.value.as_ref())?;
            Some(match value {
                NormalizedValue::Integer { radix, digits, .. } => {
                    let digits = digits.replace('_', "");
                    let value = u128::from_str_radix(&digits, u32::from(*radix)).ok()?;
                    // Checked contextual integers already satisfy exact float representability.
                    match ty {
                        CanonicalType::Primitive(PrimitiveType::F32) => {
                            return Some(SemanticPayload::Float {
                                width: 32,
                                bits: (value as f32).to_bits().to_be_bytes().into(),
                            });
                        }
                        CanonicalType::Primitive(PrimitiveType::F64) => {
                            return Some(SemanticPayload::Float {
                                width: 64,
                                bits: (value as f64).to_bits().to_be_bytes().into(),
                            });
                        }
                        _ => {}
                    }
                    let (signed, width, target_width) = integer_layout(ty, target_pointer_width)?;
                    let representable = if signed {
                        width == 128 || value < (1_u128 << (width - 1))
                    } else {
                        width == 128 || value < (1_u128 << width)
                    };
                    if !representable {
                        return None;
                    }
                    let bytes = value.to_be_bytes();
                    let byte_count = usize::from(width / 8);
                    SemanticPayload::Integer {
                        signed,
                        width,
                        target_width,
                        value: bytes[bytes.len() - byte_count..].into(),
                    }
                }
                NormalizedValue::Float { spelling, .. } => {
                    let spelling = spelling.replace('_', "");
                    match ty {
                        CanonicalType::Primitive(anvl_type::PrimitiveType::F32) => {
                            SemanticPayload::Float {
                                width: 32,
                                bits: spelling.parse::<f32>().ok()?.to_bits().to_be_bytes().into(),
                            }
                        }
                        CanonicalType::Primitive(anvl_type::PrimitiveType::F64) => {
                            SemanticPayload::Float {
                                width: 64,
                                bits: spelling.parse::<f64>().ok()?.to_bits().to_be_bytes().into(),
                            }
                        }
                        _ => return None,
                    }
                }
                NormalizedValue::Character(value) => SemanticPayload::Character(*value as u32),
                NormalizedValue::Text(value) => SemanticPayload::Text(value.clone()),
                NormalizedValue::Identifier(_) => return None,
            })
        }
        _ => None,
    }
}

fn integer_layout(
    ty: &CanonicalType,
    target_pointer_width: u16,
) -> Option<(bool, u16, Option<u16>)> {
    let CanonicalType::Primitive(primitive) = ty else {
        return None;
    };
    Some(match primitive {
        PrimitiveType::I8 => (true, 8, None),
        PrimitiveType::I16 => (true, 16, None),
        PrimitiveType::I32 => (true, 32, None),
        PrimitiveType::I64 => (true, 64, None),
        PrimitiveType::I128 => (true, 128, None),
        PrimitiveType::U8 => (false, 8, None),
        PrimitiveType::U16 => (false, 16, None),
        PrimitiveType::U32 => (false, 32, None),
        PrimitiveType::U64 => (false, 64, None),
        PrimitiveType::U128 => (false, 128, None),
        PrimitiveType::Usize if matches!(target_pointer_width, 32 | 64) => {
            (false, target_pointer_width, Some(target_pointer_width))
        }
        _ => return None,
    })
}

fn local_resolved_symbol(path: Option<&str>, module: &ResolvedModule) -> Option<Box<str>> {
    let local = path?.rsplit("::").next()?;
    module
        .symbol(local)
        .map(|symbol| symbol.id().into())
        .or_else(|| {
            module
                .binding(local)
                .map(|binding| binding.target_id().into())
        })
}

fn declaration_slot(kind: ResolvedDeclarationKind) -> usize {
    match kind {
        ResolvedDeclarationKind::Struct => 0,
        ResolvedDeclarationKind::Enum => 1,
        ResolvedDeclarationKind::Type => 2,
        ResolvedDeclarationKind::Const => 3,
        ResolvedDeclarationKind::Fn => 4,
    }
}

fn declaration_syntax_slot(kind: SyntaxKind) -> Option<usize> {
    match kind {
        SyntaxKind::StructDecl => Some(0),
        SyntaxKind::EnumDecl => Some(1),
        SyntaxKind::TypeAlias => Some(2),
        SyntaxKind::ConstDecl => Some(3),
        SyntaxKind::FunctionDecl => Some(4),
        _ => None,
    }
}

/// The first declaration node (in preorder) of a kind whose span contains an
/// offset, found by binary search instead of scanning every syntax node.
struct DeclarationIndex {
    /// Per declaration kind, the outermost nodes in preorder. Syntax spans are
    /// nested or disjoint, so these are disjoint and sorted by start, and the
    /// outermost containing node is the first containing node in preorder.
    outermost: [Vec<SyntaxNode>; 5],
}

impl DeclarationIndex {
    fn new(nodes: &[SyntaxNode]) -> Self {
        let mut outermost: [Vec<SyntaxNode>; 5] = Default::default();
        for node in nodes {
            let NodeKind::Syntax(kind) = node.kind() else {
                continue;
            };
            let Some(slot) = declaration_syntax_slot(kind) else {
                continue;
            };
            let span = node.text_range();
            let list = &mut outermost[slot];
            if list.last().is_some_and(|last| {
                let outer = last.text_range();
                outer.start <= span.start && span.end <= outer.end
            }) {
                continue;
            }
            list.push(node.clone());
        }
        Self { outermost }
    }

    fn find(&self, kind: ResolvedDeclarationKind, name_start: usize) -> Option<SyntaxNode> {
        let list = &self.outermost[declaration_slot(kind)];
        let after = list.partition_point(|node| node.text_range().start <= name_start);
        let node = list.get(after.checked_sub(1)?)?;
        let span = node.text_range();
        (span.start <= name_start && name_start < span.end).then(|| node.clone())
    }
}

fn declaration_kind(kind: ResolvedDeclarationKind) -> DeclarationKind {
    match kind {
        ResolvedDeclarationKind::Struct => DeclarationKind::Struct,
        ResolvedDeclarationKind::Enum => DeclarationKind::Enum,
        ResolvedDeclarationKind::Type => DeclarationKind::Type,
        ResolvedDeclarationKind::Const => DeclarationKind::Const,
        ResolvedDeclarationKind::Fn => DeclarationKind::Function,
    }
}

fn write_digest_json(output: &mut String, digest: &DigestDescriptor) {
    output.push_str("{\"schema\":");
    write_json_string(output, digest.schema());
    output.push_str(",\"domain\":");
    write_json_string(output, digest.domain());
    output.push_str(",\"algorithm\":");
    write_json_string(output, digest.algorithm());
    output.push_str(",\"digest\":");
    write_json_string(output, digest.digest());
    output.push('}');
}

fn write_usize_list(output: &mut String, values: impl IntoIterator<Item = usize>) {
    for (index, value) in values.into_iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push_str(&value.to_string());
    }
}

fn write_hex(output: &mut String, bytes: &[u8]) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for byte in bytes {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
}

fn write_json_string(output: &mut String, value: &str) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceInterfaceEntry {
    public: bool,
    public_name: Box<str>,
    target_symbol: Box<str>,
    kind: DeclarationKind,
    generic_arity: u32,
    canonical_type: CanonicalType,
    public_shape: Box<[u8]>,
    constant_value: Box<[u8]>,
    contracts: Box<[Box<[u8]>]>,
    implementation: Box<[u8]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceInterface {
    entries: Box<[SourceInterfaceEntry]>,
    fingerprint: DigestDescriptor,
}

impl SourceInterface {
    pub fn entries(&self) -> &[SourceInterfaceEntry] {
        &self.entries
    }

    pub fn fingerprint(&self) -> &DigestDescriptor {
        &self.fingerprint
    }

    pub fn inspection_json(&self) -> Result<String, SemanticError> {
        let mut output = String::from(
            "{\"schema\":\"anvl-semantic-interface/1\",\"class\":\"core0-source-interface-v1\",\"entries\":[",
        );
        for (index, entry) in self.entries.iter().enumerate() {
            if index != 0 {
                output.push(',');
            }
            output.push_str("{\"public_name\":");
            write_json_string(&mut output, &entry.public_name);
            output.push_str(",\"target_symbol\":");
            write_json_string(&mut output, &entry.target_symbol);
            output.push_str(",\"declaration_kind\":");
            write_json_string(&mut output, entry.kind.as_str());
            output.push_str(&format!(
                ",\"generic_arity\":{},\"canonical_type\":",
                entry.generic_arity
            ));
            let canonical = entry
                .canonical_type
                .canonical_bytes(256)
                .map_err(|_| SemanticError::InvalidDefinition)?;
            output.push_str(
                std::str::from_utf8(&canonical).map_err(|_| SemanticError::InvalidDefinition)?,
            );
            output.push_str(",\"public_shape\":\"");
            write_hex(&mut output, &entry.public_shape);
            output.push_str("\",\"constant_value\":\"");
            write_hex(&mut output, &entry.constant_value);
            output.push_str("\",\"contracts\":[");
            for (contract_index, contract) in entry.contracts.iter().enumerate() {
                if contract_index != 0 {
                    output.push(',');
                }
                output.push('"');
                write_hex(&mut output, contract);
                output.push('"');
            }
            output.push_str("]}");
        }
        output.push_str("],\"fingerprint\":");
        write_digest_json(&mut output, &self.fingerprint);
        output.push('}');
        Ok(output)
    }
}

impl SourceInterfaceEntry {
    pub fn new(
        public: bool,
        public_name: &str,
        target_symbol: &str,
        kind: DeclarationKind,
        generic_arity: u32,
        canonical_type: CanonicalType,
    ) -> Self {
        Self {
            public,
            public_name: public_name.into(),
            target_symbol: target_symbol.into(),
            kind,
            generic_arity,
            canonical_type,
            public_shape: Box::new([]),
            constant_value: Box::new([]),
            contracts: Box::new([]),
            implementation: Box::new([]),
        }
    }

    pub fn canonical_type(mut self, canonical_type: CanonicalType) -> Self {
        self.canonical_type = canonical_type;
        self
    }

    pub fn public_shape(mut self, bytes: impl Into<Box<[u8]>>) -> Self {
        self.public_shape = bytes.into();
        self
    }

    pub fn constant_value(mut self, bytes: impl Into<Box<[u8]>>) -> Self {
        self.constant_value = bytes.into();
        self
    }

    pub fn contract(mut self, bytes: impl Into<Box<[u8]>>) -> Self {
        let mut contracts = self.contracts.into_vec();
        contracts.push(bytes.into());
        self.contracts = contracts.into_boxed_slice();
        self
    }

    pub fn implementation(mut self, text: &str) -> Self {
        self.implementation = text.as_bytes().into();
        self
    }
}

/// Canonical evaluated value bytes for the existing interface constant slot.
/// Record field evaluation order is irrelevant after const checking; tuple
/// positions and enum identity remain significant. Work and output are bounded.
pub fn checked_constant_transcript(
    constant: &anvl_type::CheckedConstant,
    limits: SemanticLimits,
) -> Result<Box<[u8]>, SemanticError> {
    use anvl_type::ConstValue;
    let mut encoder = Encoder::new(limits.max_transcript_bytes);
    encoder.field(0x01, b"anvl-checked-constant/1")?;
    let mut pending = vec![(constant.value(), 1usize)];
    let mut nodes = 0usize;
    while let Some((value, depth)) = pending.pop() {
        nodes += 1;
        if nodes > limits.max_nodes {
            return Err(SemanticError::LimitExceeded(GraphLimit::Nodes));
        }
        if depth > limits.max_decoder_depth {
            return Err(SemanticError::LimitExceeded(GraphLimit::DecoderDepth));
        }
        let count = match value {
            ConstValue::Tuple(values) | ConstValue::Array(values) => values.len(),
            ConstValue::Record { fields, .. } => fields.len(),
            ConstValue::Variant { fields, .. } => fields.len(),
            _ => 0,
        };
        if count > limits.max_nodes.saturating_sub(nodes + pending.len()) {
            return Err(SemanticError::LimitExceeded(GraphLimit::Nodes));
        }
        match value {
            ConstValue::Unit => encoder.field(0x10, &[])?,
            ConstValue::Bool(value) => encoder.field(0x11, &[u8::from(*value)])?,
            ConstValue::Signed(value) => encoder.field(0x12, &value.to_be_bytes())?,
            ConstValue::Unsigned(value) => encoder.field(0x13, &value.to_be_bytes())?,
            ConstValue::F32(value) => encoder.field(0x14, &value.to_be_bytes())?,
            ConstValue::F64(value) => encoder.field(0x15, &value.to_be_bytes())?,
            ConstValue::Char(value) => encoder.field(0x16, &u32::from(*value).to_be_bytes())?,
            ConstValue::Tuple(values) | ConstValue::Array(values) => {
                encoder.field(
                    if matches!(value, ConstValue::Tuple(_)) {
                        0x20
                    } else {
                        0x21
                    },
                    &(count as u64).to_be_bytes(),
                )?;
                pending.extend(values.iter().rev().map(|value| (value.as_ref(), depth + 1)));
            }
            ConstValue::Record { symbol, fields } => {
                encoder.field(0x22, symbol.as_bytes())?;
                encoder.field(0x25, &(count as u64).to_be_bytes())?;
                let mut fields = fields.iter().collect::<Vec<_>>();
                fields.sort_by(|left, right| left.0.cmp(&right.0));
                for (name, _) in &fields {
                    encoder.field(0x26, name.as_bytes())?;
                }
                pending.extend(
                    fields
                        .into_iter()
                        .rev()
                        .map(|(_, value)| (value.as_ref(), depth + 1)),
                );
            }
            ConstValue::Variant {
                symbol,
                name,
                fields,
            } => {
                encoder.field(0x23, symbol.as_bytes())?;
                encoder.field(0x24, name.as_bytes())?;
                encoder.field(0x25, &(count as u64).to_be_bytes())?;
                let mut fields = fields.iter().collect::<Vec<_>>();
                fields.sort_by(|left, right| left.0.cmp(&right.0));
                for (name, _) in &fields {
                    encoder.field(0x26, name.as_ref().map_or(&[][..], |name| name.as_bytes()))?;
                }
                pending.extend(
                    fields
                        .into_iter()
                        .rev()
                        .map(|(_, value)| (value.as_ref(), depth + 1)),
                );
            }
        }
    }
    Ok(encoder.finish().into_boxed_slice())
}

pub fn source_interface_fingerprint(
    context: &HashContext,
    entries: &[SourceInterfaceEntry],
    limits: SemanticLimits,
) -> Result<DigestDescriptor, SemanticError> {
    Ok(source_interface(context, entries, limits)?.fingerprint)
}

pub fn source_interface(
    context: &HashContext,
    entries: &[SourceInterfaceEntry],
    limits: SemanticLimits,
) -> Result<SourceInterface, SemanticError> {
    let public = entries.iter().filter(|entry| entry.public);
    let mut encoder = Encoder::with_header(context, "core0-source-interface-v1", &limits)?;
    encoder.field(0x10, b"core0-source-interface-v1")?;
    let mut encoded_entries = Vec::<(Vec<u8>, SourceInterfaceEntry)>::new();
    for entry in public {
        if entry.public_name.is_empty() || !valid_symbol(&entry.target_symbol) {
            return Err(SemanticError::InvalidDefinition);
        }
        let mut encoded = Encoder::new(limits.max_transcript_bytes);
        encoded.field(0x20, entry.public_name.as_bytes())?;
        encoded.field(0x21, entry.target_symbol.as_bytes())?;
        encoded.field(0x22, entry.kind.as_str().as_bytes())?;
        encoded.field(0x23, &entry.generic_arity.to_be_bytes())?;
        encoded.field(
            0x24,
            &canonical_type_transcript(&entry.canonical_type, &limits)?,
        )?;
        encoded.field(0x25, &entry.public_shape)?;
        encoded.field(0x26, &entry.constant_value)?;
        encoded.list(
            0x27,
            entry.contracts.iter().map(|contract| contract.as_ref()),
        )?;
        encoded_entries.push((encoded.finish(), entry.clone()));
    }
    encoded_entries.sort_by(|left, right| left.0.cmp(&right.0));
    encoder.list(
        0x11,
        encoded_entries
            .iter()
            .map(|(encoded, _)| encoded.as_slice()),
    )?;
    let fingerprint = hash_encoded("core0-source-interface-v1", encoder.finish())?;
    Ok(SourceInterface {
        entries: encoded_entries
            .into_iter()
            .map(|(_, entry)| entry)
            .collect(),
        fingerprint,
    })
}

pub fn hash_text_fields(
    context: &HashContext,
    domain: &str,
    fields: &[&str],
    limits: SemanticLimits,
) -> Result<DigestDescriptor, SemanticError> {
    let mut encoder = Encoder::with_header(context, domain, &limits)?;
    encoder.list(0x30, fields.iter().map(|field| field.as_bytes()))?;
    hash_encoded(domain, encoder.finish())
}

fn canonical_type_transcript(
    ty: &CanonicalType,
    limits: &SemanticLimits,
) -> Result<Vec<u8>, SemanticError> {
    encode_canonical_type(ty, limits, 0)
}

fn encode_canonical_type(
    ty: &CanonicalType,
    limits: &SemanticLimits,
    depth: usize,
) -> Result<Vec<u8>, SemanticError> {
    if depth >= limits.max_decoder_depth {
        return Err(SemanticError::LimitExceeded(GraphLimit::DecoderDepth));
    }
    let mut encoded = Encoder::new(limits.max_transcript_bytes);
    encode_type_fields(ty, limits, depth, &mut encoded)?;
    Ok(encoded.finish())
}

fn encode_type_fields(
    ty: &CanonicalType,
    limits: &SemanticLimits,
    depth: usize,
    encoded: &mut Encoder,
) -> Result<(), SemanticError> {
    if depth >= limits.max_decoder_depth {
        return Err(SemanticError::LimitExceeded(GraphLimit::DecoderDepth));
    }
    match ty {
        CanonicalType::Primitive(primitive) => {
            encoded.field(0x01, b"primitive")?;
            encoded.field(0x02, primitive.as_str().as_bytes())?;
        }
        CanonicalType::Nominal { symbol, arguments } => {
            if !valid_symbol(symbol) {
                return Err(SemanticError::InvalidNode);
            }
            encoded.field(0x01, b"nominal")?;
            encoded.field(0x02, symbol.as_bytes())?;
            let arguments = arguments
                .iter()
                .map(|argument| encode_canonical_type(argument, limits, depth + 1))
                .collect::<Result<Vec<_>, _>>()?;
            encoded.list(0x03, arguments.iter().map(Vec::as_slice))?;
        }
        CanonicalType::Tuple(elements) => {
            encoded.field(0x01, b"tuple")?;
            let elements = elements
                .iter()
                .map(|element| encode_canonical_type(element, limits, depth + 1))
                .collect::<Result<Vec<_>, _>>()?;
            encoded.list(0x03, elements.iter().map(Vec::as_slice))?;
        }
        CanonicalType::Array { element, length } => {
            encoded.field(0x01, b"array")?;
            encoded.field(0x02, &encode_canonical_type(element, limits, depth + 1)?)?;
            encoded.field(0x03, &length.to_be_bytes())?;
        }
        CanonicalType::Function {
            parameters,
            result,
            effects,
        } => {
            if effects.len() > 3 || effects.windows(2).any(|pair| pair[0] >= pair[1]) {
                return Err(SemanticError::InvalidNode);
            }
            encoded.field(0x01, b"function")?;
            let parameters = parameters
                .iter()
                .map(|parameter| {
                    let mut parameter_encoder = Encoder::new(limits.max_transcript_bytes);
                    parameter_encoder.field(
                        0x01,
                        match parameter.mode {
                            ParameterMode::Read => b"read",
                            ParameterMode::Write => b"inout",
                            ParameterMode::Take => b"take",
                        },
                    )?;
                    parameter_encoder.field(
                        0x02,
                        &encode_canonical_type(&parameter.ty, limits, depth + 1)?,
                    )?;
                    Ok(parameter_encoder.finish())
                })
                .collect::<Result<Vec<_>, SemanticError>>()?;
            encoded.list(0x02, parameters.iter().map(Vec::as_slice))?;
            encoded.field(0x03, &encode_canonical_type(result, limits, depth + 1)?)?;
            encoded.list(
                0x04,
                effects.iter().map(|effect| effect.as_str().as_bytes()),
            )?;
        }
        CanonicalType::Parameter { ordinal } => {
            encoded.field(0x01, b"parameter")?;
            encoded.field(0x02, &ordinal.to_be_bytes())?;
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Default)]
struct NodeHashScratch {
    bytes: Vec<u8>,
    nested_bytes: Vec<u8>,
    header: Option<(usize, Sha256)>,
}

// Working storage is not semantic builder state.
impl PartialEq for NodeHashScratch {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for NodeHashScratch {}

fn hash_node(
    context: &HashContext,
    limits: &SemanticLimits,
    spec: &NodeSpec,
    nodes: &[SemanticNode],
    scratch: &mut NodeHashScratch,
) -> Result<NodeDigest, SemanticError> {
    let mut encoder = Encoder {
        bytes: std::mem::take(&mut scratch.bytes),
        limit: limits.max_transcript_bytes,
    };
    let mut nested = Encoder {
        bytes: std::mem::take(&mut scratch.nested_bytes),
        limit: limits.max_transcript_bytes,
    };
    nested.bytes.clear();
    let result = (|| {
        let (header_len, mut hasher) = if let Some((len, state)) = &scratch.header {
            encoder.bytes.truncate(*len);
            (*len, state.clone())
        } else {
            encoder.bytes.clear();
            encoder.write_header(context, "node-v1")?;
            let mut state = Sha256::new();
            state.update(&encoder.bytes);
            let len = encoder.bytes.len();
            scratch.header = Some((len, state.clone()));
            (len, state)
        };
        encoder.field(0x40, spec.kind.as_str().as_bytes())?;
        encode_type_fields(&spec.ty, limits, 0, &mut nested)?;
        encoder.field(0x41, &nested.bytes)?;
        encoder.list(
            0x42,
            spec.effects
                .as_slice()
                .iter()
                .map(|effect| effect.as_str().as_bytes()),
        )?;
        encoder.field(0x43, spec.value_category.as_str().as_bytes())?;
        encoder.field(0x44, spec.access.as_str().as_bytes())?;
        encoder.field(
            0x45,
            spec.resolved_symbol.as_deref().unwrap_or("").as_bytes(),
        )?;
        match &spec.payload {
            SemanticPayload::None => encoder.field(0x46, b"")?,
            SemanticPayload::Text(text) => encoder.field(0x47, text.as_bytes())?,
            SemanticPayload::Boolean(value) => encoder.field(0x49, &[u8::from(*value)])?,
            SemanticPayload::Integer {
                signed,
                width,
                target_width,
                value,
            } => {
                nested.bytes.clear();
                nested.field(0x01, &[u8::from(*signed)])?;
                nested.field(0x02, &width.to_be_bytes())?;
                if let Some(target_width) = target_width {
                    nested.field(0x03, &target_width.to_be_bytes())?;
                } else {
                    nested.field(0x03, b"")?;
                }
                nested.field(0x04, value)?;
                encoder.field(0x4a, &nested.bytes)?;
            }
            SemanticPayload::Float { width, bits } => {
                nested.bytes.clear();
                nested.field(0x01, &[*width])?;
                nested.field(0x02, bits)?;
                encoder.field(0x4b, &nested.bytes)?;
            }
            SemanticPayload::Character(value) => encoder.field(0x4c, &value.to_be_bytes())?,
        }
        encoder.list_encoded(0x48, &spec.children, |encoder, child| {
            encoder.node_digest_field(0, &nodes[child.0].content_hash)
        })?;
        hasher.update(&encoder.bytes[header_len..]);
        Ok(NodeDigest::new(hasher.finalize().into()))
    })();
    scratch.bytes = encoder.bytes;
    scratch.nested_bytes = nested.bytes;
    result
}

fn build_definition_identities(
    context: &HashContext,
    limits: &SemanticLimits,
    nodes: &[SemanticNode],
    definitions: &BTreeMap<Box<str>, DefinitionSpec>,
) -> Result<BTreeMap<Box<str>, DefinitionIdentity>, SemanticError> {
    if definitions.is_empty() {
        return Err(SemanticError::InvalidDefinition);
    }
    let edge_count = definitions
        .values()
        .try_fold(0usize, |count, definition| {
            count.checked_add(definition.dependencies.len())
        })
        .ok_or(SemanticError::LimitExceeded(GraphLimit::SccEdges))?;
    if edge_count > limits.max_scc_edges {
        return Err(SemanticError::LimitExceeded(GraphLimit::SccEdges));
    }
    for definition in definitions.values() {
        if definition
            .dependencies
            .iter()
            .any(|dependency| !definitions.contains_key(dependency))
        {
            return Err(SemanticError::MissingDependency);
        }
    }

    let components = strongly_connected_components(definitions);
    if components
        .iter()
        .any(|component| component.len() > limits.max_scc_members)
    {
        return Err(SemanticError::LimitExceeded(GraphLimit::SccMembers));
    }
    let mut component_of = BTreeMap::new();
    for (component, members) in components.iter().enumerate() {
        for member in members {
            component_of.insert(member.clone(), component);
        }
    }
    let mut component_digests = BTreeMap::<usize, DigestDescriptor>::new();
    let mut identities = BTreeMap::new();
    for component in 0..components.len() {
        hash_component(
            component,
            context,
            limits,
            nodes,
            definitions,
            &components,
            &component_of,
            &mut component_digests,
            &mut identities,
        )?;
    }
    Ok(identities)
}

#[allow(clippy::too_many_arguments)]
fn hash_component(
    component: usize,
    context: &HashContext,
    limits: &SemanticLimits,
    nodes: &[SemanticNode],
    definitions: &BTreeMap<Box<str>, DefinitionSpec>,
    components: &[Vec<Box<str>>],
    component_of: &BTreeMap<Box<str>, usize>,
    component_digests: &mut BTreeMap<usize, DigestDescriptor>,
    identities: &mut BTreeMap<Box<str>, DefinitionIdentity>,
) -> Result<DigestDescriptor, SemanticError> {
    if let Some(digest) = component_digests.get(&component) {
        return Ok(digest.clone());
    }
    let members = &components[component];
    for member in members {
        for dependency in definitions[member].dependencies.iter() {
            let dependency_component = component_of[dependency];
            if dependency_component != component {
                hash_component(
                    dependency_component,
                    context,
                    limits,
                    nodes,
                    definitions,
                    components,
                    component_of,
                    component_digests,
                    identities,
                )?;
            }
        }
    }

    let ordinals = members
        .iter()
        .enumerate()
        .map(|(ordinal, member)| (member.as_ref(), ordinal as u32))
        .collect::<BTreeMap<_, _>>();
    let mut encoder = Encoder::with_header(context, "recursive-component-v2", limits)?;
    let mut encoded_members = Vec::new();
    for member in members {
        let definition = &definitions[member];
        let mut encoded = Encoder::new(limits.max_transcript_bytes);
        encoded.field(0x50, member.as_bytes())?;
        encoded.field(0x51, definition.kind.as_str().as_bytes())?;
        encoded.field(0x52, &definition.signature)?;
        encoded.field(
            0x53,
            &nodes[definition.root.0].content_hash.transcript_bytes(),
        )?;
        let mut dependencies = Vec::new();
        for dependency in definition.dependencies.iter() {
            let mut reference = Encoder::new(limits.max_transcript_bytes);
            if component_of[dependency] == component {
                reference.field(0x54, b"local")?;
                reference.field(0x55, &ordinals[dependency.as_ref()].to_be_bytes())?;
            } else {
                reference.field(0x54, b"external")?;
                reference.field(
                    0x56,
                    &identities
                        .get(dependency)
                        .ok_or(SemanticError::MissingDependency)?
                        .subject
                        .transcript_bytes(),
                )?;
            }
            dependencies.push(reference.finish());
        }
        dependencies.sort();
        encoded.list(0x57, dependencies.iter().map(Vec::as_slice))?;
        encoded.field(0x59, &definition.nominal_shape)?;
        encoded_members.push(encoded.finish());
    }
    encoder.list(0x58, encoded_members.iter().map(Vec::as_slice))?;
    let component_digest = hash_encoded("recursive-component-v2", encoder.finish())?;
    component_digests.insert(component, component_digest.clone());

    for (ordinal, member) in members.iter().enumerate() {
        let mut definition_encoder = Encoder::with_header(context, "definition-v2", limits)?;
        definition_encoder.field(0x60, &component_digest.transcript_bytes())?;
        definition_encoder.field(0x61, &(ordinal as u32).to_be_bytes())?;
        definition_encoder.field(0x62, member.as_bytes())?;
        let subject = hash_encoded("definition-v2", definition_encoder.finish())?;
        identities.insert(
            member.clone(),
            DefinitionIdentity {
                subject,
                component: component_digest.clone(),
                ordinal: ordinal as u32,
            },
        );
    }
    Ok(component_digest)
}

fn strongly_connected_components(
    definitions: &BTreeMap<Box<str>, DefinitionSpec>,
) -> Vec<Vec<Box<str>>> {
    fn visit(
        symbol: &str,
        definitions: &BTreeMap<Box<str>, DefinitionSpec>,
        visited: &mut BTreeSet<Box<str>>,
        order: &mut Vec<Box<str>>,
    ) {
        if !visited.insert(symbol.into()) {
            return;
        }
        for dependency in definitions[symbol].dependencies.iter() {
            visit(dependency, definitions, visited, order);
        }
        order.push(symbol.into());
    }

    let mut order = Vec::new();
    let mut visited = BTreeSet::new();
    for symbol in definitions.keys() {
        visit(symbol, definitions, &mut visited, &mut order);
    }
    let mut reverse = definitions
        .keys()
        .map(|symbol| (symbol.clone(), Vec::<Box<str>>::new()))
        .collect::<BTreeMap<_, _>>();
    for (symbol, definition) in definitions {
        for dependency in definition.dependencies.iter() {
            reverse.get_mut(dependency).unwrap().push(symbol.clone());
        }
    }
    reverse.values_mut().for_each(|edges| edges.sort());

    fn collect(
        symbol: &str,
        reverse: &BTreeMap<Box<str>, Vec<Box<str>>>,
        visited: &mut BTreeSet<Box<str>>,
        component: &mut Vec<Box<str>>,
    ) {
        if !visited.insert(symbol.into()) {
            return;
        }
        component.push(symbol.into());
        for predecessor in &reverse[symbol] {
            collect(predecessor, reverse, visited, component);
        }
    }

    let mut components = Vec::new();
    visited.clear();
    while let Some(symbol) = order.pop() {
        if visited.contains(&symbol) {
            continue;
        }
        let mut component = Vec::new();
        collect(&symbol, &reverse, &mut visited, &mut component);
        component.sort();
        components.push(component);
    }
    components
}

struct Encoder {
    bytes: Vec<u8>,
    limit: usize,
}

impl Encoder {
    fn new(limit: usize) -> Self {
        Self {
            bytes: Vec::new(),
            limit,
        }
    }

    fn with_header(
        context: &HashContext,
        domain: &str,
        limits: &SemanticLimits,
    ) -> Result<Self, SemanticError> {
        let mut encoder = Self::new(limits.max_transcript_bytes);
        encoder.write_header(context, domain)?;
        Ok(encoder)
    }

    fn write_header(&mut self, context: &HashContext, domain: &str) -> Result<(), SemanticError> {
        if !KNOWN_DOMAINS.contains(&domain) {
            return Err(SemanticError::InvalidDigest);
        }
        self.field(0x01, HASH_SCHEMA.as_bytes())?;
        self.field(0x02, domain.as_bytes())?;
        self.field(0x03, context.edition.as_bytes())?;
        self.field(0x04, context.semantic_schema.as_bytes())?;
        self.descriptor_field(0x05, &context.rule_set)?;
        self.descriptor_field(0x06, &context.semantic_configuration)?;
        Ok(())
    }

    fn field_header(&mut self, tag: u8, length: usize) -> Result<(), SemanticError> {
        let encoded_length = u32::try_from(length)
            .map_err(|_| SemanticError::LimitExceeded(GraphLimit::TranscriptBytes))?;
        let next = self
            .bytes
            .len()
            .checked_add(5)
            .and_then(|count| count.checked_add(length))
            .ok_or(SemanticError::LimitExceeded(GraphLimit::TranscriptBytes))?;
        if next > self.limit {
            return Err(SemanticError::LimitExceeded(GraphLimit::TranscriptBytes));
        }
        self.bytes.push(tag);
        self.bytes.extend_from_slice(&encoded_length.to_be_bytes());
        Ok(())
    }

    fn field(&mut self, tag: u8, value: &[u8]) -> Result<(), SemanticError> {
        self.field_header(tag, value.len())?;
        self.bytes.extend_from_slice(value);
        Ok(())
    }

    fn node_digest_field(&mut self, tag: u8, digest: &NodeDigest) -> Result<(), SemanticError> {
        self.field_header(tag, digest.transcript_len())?;
        digest.write_transcript(&mut self.bytes);
        Ok(())
    }

    fn descriptor_field(
        &mut self,
        tag: u8,
        digest: &DigestDescriptor,
    ) -> Result<(), SemanticError> {
        self.field_header(tag, digest.transcript_len())?;
        digest.write_transcript(&mut self.bytes);
        Ok(())
    }

    fn list<'a, I>(&mut self, tag: u8, values: I) -> Result<(), SemanticError>
    where
        I: IntoIterator<Item = &'a [u8]>,
    {
        self.list_encoded(tag, values, |encoder, value| encoder.field(0, value))
    }

    fn list_encoded<T, I>(
        &mut self,
        tag: u8,
        values: I,
        mut encode: impl FnMut(&mut Self, T) -> Result<(), SemanticError>,
    ) -> Result<(), SemanticError>
    where
        I: IntoIterator<Item = T>,
    {
        let field_start = self.bytes.len();
        self.field_header(tag, 4)?;
        let count_start = self.bytes.len();
        self.bytes.extend_from_slice(&0_u32.to_be_bytes());
        let mut count = 0_u32;
        for value in values {
            count = count
                .checked_add(1)
                .ok_or(SemanticError::LimitExceeded(GraphLimit::TranscriptBytes))?;
            encode(self, value)?;
        }
        let length = u32::try_from(self.bytes.len() - field_start - 5)
            .map_err(|_| SemanticError::LimitExceeded(GraphLimit::TranscriptBytes))?;
        self.bytes[field_start + 1..field_start + 5].copy_from_slice(&length.to_be_bytes());
        self.bytes[count_start..count_start + 4].copy_from_slice(&count.to_be_bytes());
        Ok(())
    }

    fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

fn hash_encoded(domain: &str, bytes: Vec<u8>) -> Result<DigestDescriptor, SemanticError> {
    DigestDescriptor::from_digest(domain, Sha256::digest(bytes).into())
}

fn valid_symbol(symbol: &str) -> bool {
    let Some(digest) = symbol.strip_prefix("s:sha256:") else {
        return false;
    };
    digest.len() == 64
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[cfg(test)]
mod span_lookup_tests {
    use super::*;

    #[test]
    fn expression_syntax_summary_matches_separate_subtree_scans() {
        let text = "module fixture; fn probe()->u32 !{panic} requires first(1_u32)>0_u32; { let xs=[first(take seed),second(2_u32)]; let repeated=[make();2]; if true { xs[0_usize]? } else { while false { loop { break; }; }; for i in 0..3 { first(i); }; match last() { 0_u32=>4_u32, _=>5_u32, } } }";
        let source = SourceText::new(text.as_bytes());
        let lexical = lex(&source, LexLimits::new(text.len())).unwrap();
        let parsed = anvl_syntax::parse(
            &source,
            &lexical,
            anvl_syntax::ParseLimits::new(
                10_000,
                10_000,
                256,
                anvl_syntax::TreeLimits::new(text.len(), 10_000, 256),
            ),
        )
        .unwrap();
        assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
        let priorities = [
            (SyntaxKind::ContractExpression, SemanticKind::ContractCheck),
            (SyntaxKind::TrySuffix, SemanticKind::Propagate),
            (SyntaxKind::CallSuffix, SemanticKind::Call),
            (SyntaxKind::IndexSuffix, SemanticKind::CheckedIndex),
            (SyntaxKind::IfExpression, SemanticKind::If),
            (SyntaxKind::MatchExpression, SemanticKind::Match),
            (SyntaxKind::LoopExpression, SemanticKind::Loop),
            (SyntaxKind::WhileExpression, SemanticKind::While),
            (SyntaxKind::ForExpression, SemanticKind::For),
            (SyntaxKind::ArrayExpression, SemanticKind::Array),
            (SyntaxKind::PathPrimary, SemanticKind::Reference),
        ];
        let nodes = all_syntax_nodes(&parsed.root().view());
        for (kind, _) in priorities {
            assert!(
                nodes
                    .iter()
                    .any(|node| node.kind() == NodeKind::Syntax(kind)),
                "{kind:?}"
            );
        }
        for node in nodes {
            let subtree = all_syntax_nodes(&node);
            let expected_kind = priorities
                .iter()
                .find(|(kind, _)| {
                    subtree
                        .iter()
                        .any(|node| node.kind() == NodeKind::Syntax(*kind))
                })
                .map_or(SemanticKind::Literal, |(_, kind)| *kind);
            let expected_path = subtree
                .iter()
                .find(|node| node.kind() == NodeKind::Syntax(SyntaxKind::Path))
                .map(|path| {
                    path.tokens()
                        .filter(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
                        .map(|token| token.text().to_owned())
                        .collect::<String>()
                        .into_boxed_str()
                });
            let expected_take = node
                .tokens()
                .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwTake));
            let actual = ExpressionSyntax::new(Some(&node));
            assert_eq!(actual.kind, expected_kind, "{:?}", node.kind());
            assert_eq!(actual.path, expected_path, "{:?}", node.kind());
            assert_eq!(actual.take, expected_take, "{:?}", node.kind());
        }
    }

    /// The quadratic definition the indexed version must match exactly.
    fn naive(start: usize, end: usize, expressions: &[MaterializedExpression]) -> Vec<NodeIndex> {
        let contained = expressions
            .iter()
            .filter(|expression| {
                start <= expression.start
                    && expression.end <= end
                    && (start != expression.start || end != expression.end)
            })
            .collect::<Vec<_>>();
        let mut direct = contained
            .iter()
            .filter(|candidate| {
                !contained.iter().any(|parent| {
                    parent.start <= candidate.start
                        && candidate.end <= parent.end
                        && (parent.start != candidate.start || parent.end != candidate.end)
                })
            })
            .map(|expression| expression.index)
            .collect::<Vec<_>>();
        // TSG-001/HASH-001: ordered operands, independent of arena allocation.
        direct.sort_by_key(|index| {
            let expression = &expressions[index.0];
            (expression.start, std::cmp::Reverse(expression.end), index.0)
        });
        direct
    }

    #[test]
    fn declaration_index_matches_a_scan_of_every_syntax_node() {
        let source = SourceText::new(
            b"module fixture;\n\
              struct Point { x: u32, y: u32, }\n\
              enum Shape { Circle(u32), Square(u32), }\n\
              type Count = u32;\n\
              const LIMIT: u32 = 3_u32;\n\
              fn one() -> u32 !{} { 1_u32 }\n\
              fn two(p: Point) -> u32 !{panic} { p.x + p.y }\n\
              const OTHER: u32 = 4_u32;\n\
              fn three() -> u32 !{} { let a = 1_u32; a }\n"
                .to_vec(),
        );
        let lexical = lex(&source, LexLimits::new(4096)).unwrap();
        let parsed = anvl_syntax::parse(
            &source,
            &lexical,
            anvl_syntax::ParseLimits::new(
                4096,
                4096,
                64,
                anvl_syntax::TreeLimits::new(16384, 4096, 64),
            ),
        )
        .unwrap();
        assert!(parsed.is_build_accepted());
        let nodes = all_syntax_nodes(&parsed.root().view());
        let index = DeclarationIndex::new(&nodes);
        let length = parsed.root().view().text_range().end;
        for kind in [
            ResolvedDeclarationKind::Struct,
            ResolvedDeclarationKind::Enum,
            ResolvedDeclarationKind::Type,
            ResolvedDeclarationKind::Const,
            ResolvedDeclarationKind::Fn,
        ] {
            let mut found = 0;
            for offset in 0..=length {
                // The scan the index replaced: first node in preorder.
                let expected = nodes
                    .iter()
                    .find(|node| {
                        let span = node.text_range();
                        declaration_syntax_slot_of(node) == Some(declaration_slot(kind))
                            && span.start <= offset
                            && offset < span.end
                    })
                    .map(|node| node.text_range());
                let actual = index.find(kind, offset).map(|node| node.text_range());
                assert_eq!(actual, expected, "{kind:?} at {offset}");
                found += usize::from(actual.is_some());
            }
            assert!(found > 0, "the fixture has a {kind:?} declaration");
        }
    }

    fn declaration_syntax_slot_of(node: &SyntaxNode) -> Option<usize> {
        match node.kind() {
            NodeKind::Syntax(kind) => declaration_syntax_slot(kind),
            NodeKind::Error => None,
        }
    }

    #[test]
    fn indexed_direct_children_match_the_quadratic_definition() {
        // Small spans over a short range force duplicates, nesting and overlap.
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = |bound: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % bound as u64) as usize
        };
        for _ in 0..300 {
            let count = 1 + next(40);
            let mut expressions = Vec::new();
            let mut by_start = BTreeSet::new();
            for position in 0..count {
                let start = next(30);
                let end = start + next(12);
                by_start.insert((start, position));
                expressions.push(MaterializedExpression {
                    start,
                    end,
                    index: NodeIndex(position),
                });
            }
            for _ in 0..20 {
                let start = next(30);
                let end = start + next(20);
                assert_eq!(
                    direct_contained_expression_indexes(start, end, &expressions, &by_start),
                    naive(start, end, &expressions),
                    "span {start}..{end} over {:?}",
                    expressions
                        .iter()
                        .map(|expression| (expression.start, expression.end))
                        .collect::<Vec<_>>()
                );
            }
        }
    }
}
