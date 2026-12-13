#![forbid(unsafe_code)]

//! Bounded local compiler service for the M1E-002/M1E-003 ANVL protocol subset.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{self, BufRead, BufReader, Read, Write};

use anvl_diagnostic::HashValue;
use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph, resolve_graph_analysis};
use anvl_semantic::{
    BuildGraph, DigestDescriptor, HashContext, ProvenanceOrigin, SemanticLimits,
    materialize_checked_modules,
};
use anvl_spec::{
    CORE_SOURCE_SEMANTICS, DIAGNOSTICS, EDITION, OBLIGATIONS, RULE_SET_HASH, RULES,
    SEMANTIC_CONFIGURATION_HASH, SPECIFICATION_GRAPH_HASH, SyntaxKind, TokenKind,
};
use anvl_syntax::{
    LeafKind, LexLimits, NodeKind, ParseLimits, SourceText, SyntaxElement, TreeLimits, lex, parse,
};
use anvl_type::{
    CanonicalType, CheckMode, CheckedGraph, ConstConfig, PatternConfig, PrimitiveType, TypeLimits,
    check_modules,
};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const PROTOCOL_VERSION: &str = "0.4.2";
pub const PROTOCOL_SCHEMA_VERSION: &str = "1";
pub const LSP_VERSION: &str = "3.18";

const DIAGNOSTIC_REGISTRY: &[u8] = include_bytes!("../../../spec/diagnostics.json");
const SUPPORTED_SCHEMAS: &[&str] = &[
    "anvl-protocol-context/1",
    "anvl-protocol-snapshot/1",
    "anvl-protocol-limits/2",
    "anvl-protocol-error/1",
    "anvl-protocol-method-availability/1",
    "anvl-protocol-payloads/2",
    "anvl-transaction-proposal/1",
    "anvl-transaction-validation-receipt/1",
    "anvl-transaction-approval-grant/1",
    "anvl-transaction-application-receipt/1",
    "anvl-capability-requirement/1",
    "anvl-capability-delta/1",
    "anvl-capability-grant/1",
    "anvl-capability-revocation/1",
    "anvl-capability-lineage/1",
    "anvl-source-edit-payload/2",
    "anvl-transaction-proposal/3",
    "anvl-capability-delta/2",
    "anvl-transaction-validation-receipt/2",
    "anvl-transaction-approval-grant/2",
    "anvl-transaction-application-receipt/2",
];

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceLimits {
    pub max_header_bytes: usize,
    pub max_message_bytes: usize,
    pub max_json_depth: usize,
    pub max_json_items: usize,
    pub max_documents: usize,
    pub max_source_bytes: usize,
    pub max_edits: usize,
    pub max_response_bytes: usize,
    pub max_operations: usize,
    pub max_nodes: usize,
    pub max_diagnostics: usize,
    pub max_retained_cancellations: usize,
    pub max_applied_transactions: usize,
}

impl Default for ServiceLimits {
    fn default() -> Self {
        Self {
            max_header_bytes: 8 * 1024,
            max_message_bytes: 1024 * 1024,
            max_json_depth: 64,
            max_json_items: 65_536,
            max_documents: 64,
            max_source_bytes: 1024 * 1024,
            max_edits: 1024,
            max_response_bytes: 2 * 1024 * 1024,
            max_operations: 1_000_000,
            max_nodes: 262_144,
            max_diagnostics: 512,
            max_retained_cancellations: 4096,
            max_applied_transactions: 65_536,
        }
    }
}

impl ServiceLimits {
    fn validate(self) -> Result<Self, ServiceError> {
        if [
            self.max_header_bytes,
            self.max_message_bytes,
            self.max_json_depth,
            self.max_json_items,
            self.max_documents,
            self.max_source_bytes,
            self.max_edits,
            self.max_response_bytes,
            self.max_operations,
            self.max_nodes,
            self.max_diagnostics,
            self.max_retained_cancellations,
            self.max_applied_transactions,
        ]
        .contains(&0)
        {
            return Err(ServiceError::protocol("invalid_limits"));
        }
        Ok(self)
    }

    fn intersect(self, ceiling: Self) -> Result<Self, ServiceError> {
        self.validate()?;
        Ok(Self {
            max_header_bytes: self.max_header_bytes.min(ceiling.max_header_bytes),
            max_message_bytes: self.max_message_bytes.min(ceiling.max_message_bytes),
            max_json_depth: self.max_json_depth.min(ceiling.max_json_depth),
            max_json_items: self.max_json_items.min(ceiling.max_json_items),
            max_documents: self.max_documents.min(ceiling.max_documents),
            max_source_bytes: self.max_source_bytes.min(ceiling.max_source_bytes),
            max_edits: self.max_edits.min(ceiling.max_edits),
            max_response_bytes: self.max_response_bytes.min(ceiling.max_response_bytes),
            max_operations: self.max_operations.min(ceiling.max_operations),
            max_nodes: self.max_nodes.min(ceiling.max_nodes),
            max_diagnostics: self.max_diagnostics.min(ceiling.max_diagnostics),
            max_retained_cancellations: self
                .max_retained_cancellations
                .min(ceiling.max_retained_cancellations),
            max_applied_transactions: self
                .max_applied_transactions
                .min(ceiling.max_applied_transactions),
        })
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolContext {
    pub schema: String,
    pub protocol_version: String,
    pub profile: String,
    pub specification_graph_hash: String,
    pub rule_set_hash: String,
    pub semantic_configuration_hash: String,
    pub diagnostic_registry_hash: String,
    pub schema_set_hash: String,
    pub edition: String,
}

pub fn content_hash(bytes: &[u8]) -> String {
    HashValue::of_bytes(bytes).to_string()
}

pub fn current_context() -> ProtocolContext {
    let schema_bytes = SUPPORTED_SCHEMAS.join("\0");
    ProtocolContext {
        schema: "anvl-protocol-context/1".to_owned(),
        protocol_version: PROTOCOL_VERSION.to_owned(),
        profile: "core0-analysis".to_owned(),
        specification_graph_hash: SPECIFICATION_GRAPH_HASH.to_owned(),
        rule_set_hash: RULE_SET_HASH.to_owned(),
        semantic_configuration_hash: SEMANTIC_CONFIGURATION_HASH.to_owned(),
        diagnostic_registry_hash: content_hash(DIAGNOSTIC_REGISTRY),
        schema_set_hash: content_hash(schema_bytes.as_bytes()),
        edition: EDITION.to_owned(),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServiceError {
    code: &'static str,
    io_kind: Option<io::ErrorKind>,
}

impl ServiceError {
    fn protocol(code: &'static str) -> Self {
        Self {
            code,
            io_kind: None,
        }
    }

    pub const fn code(&self) -> &'static str {
        self.code
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code)
    }
}

impl std::error::Error for ServiceError {}

impl From<io::Error> for ServiceError {
    fn from(error: io::Error) -> Self {
        Self {
            code: "io_error",
            io_kind: Some(error.kind()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostAuthority {
    issuer: String,
    owner: String,
    audience: String,
    revocation_epoch: u64,
}

impl HostAuthority {
    pub fn new(
        issuer: &str,
        owner: &str,
        audience: &str,
        revocation_epoch: u64,
    ) -> Result<Self, ServiceError> {
        if !valid_authority_name(issuer)
            || !valid_authority_name(owner)
            || !valid_authority_name(audience)
        {
            return Err(ServiceError::protocol("invalid_host_authority"));
        }
        Ok(Self {
            issuer: issuer.to_owned(),
            owner: owner.to_owned(),
            audience: audience.to_owned(),
            revocation_epoch,
        })
    }

    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn audience(&self) -> &str {
        &self.audience
    }

    pub const fn revocation_epoch(&self) -> u64 {
        self.revocation_epoch
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Lifecycle {
    AwaitingInitialize,
    AwaitingInitialized,
    Active,
    Shutdown,
    Exited,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum PositionEncoding {
    Utf8,
    Utf16,
}

impl PositionEncoding {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Utf8 => "utf-8",
            Self::Utf16 => "utf-16",
        }
    }
}

#[derive(Clone, Debug)]
struct Document {
    version: u64,
    content_hash: String,
    text: String,
    generation: u64,
    quarantined: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireMessage {
    jsonrpc: String,
    #[serde(default)]
    id: Option<u64>,
    method: String,
    #[serde(default)]
    params: Option<Params>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Params {
    Initialize(InitializeParams),
    DidOpen(DidOpenParams),
    DidChange(DidChangeParams),
    DidClose(DidCloseParams),
    Cancel(CancelParams),
    PatchAuthorized(Box<PatchApplyParams>),
    PatchReplay(Box<PatchReplayParams>),
    PatchValidate(Box<PatchValidateParams>),
    PatchPropose(Box<PatchProposeParams>),
    Query(QueryParams),
    Empty(EmptyParams),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmptyParams {}

#[derive(Debug, Deserialize)]
struct EnvelopeProbe {
    jsonrpc: String,
    #[serde(default)]
    id: Option<u64>,
    method: String,
    #[serde(default, rename = "params")]
    _params: Option<IgnoredAny>,
}

#[derive(Debug, Default, Deserialize)]
struct ClientCapabilities {
    #[serde(default)]
    general: GeneralCapabilities,
}

#[derive(Debug, Default, Deserialize)]
struct GeneralCapabilities {
    #[serde(default, rename = "positionEncodings")]
    position_encodings: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InitializeParams {
    #[allow(dead_code)]
    #[serde(default)]
    process_id: Option<u64>,
    #[serde(default)]
    capabilities: ClientCapabilities,
    initialization_options: InitializationOptions,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct InitializationOptions {
    anvl: NativeInitializeParams,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeInitializeParams {
    context: ProtocolContext,
    required_schemas: Vec<String>,
    requested_limits: ServiceLimits,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DidOpenParams {
    #[serde(rename = "textDocument")]
    text_document: TextDocumentItem,
    anvl: OpenMetadata,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct TextDocumentItem {
    uri: String,
    language_id: String,
    version: u64,
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenMetadata {
    content_hash: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DidChangeParams {
    #[serde(rename = "textDocument")]
    text_document: VersionedTextDocument,
    #[serde(rename = "contentChanges")]
    content_changes: Vec<ContentChange>,
    anvl: ChangeMetadata,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct VersionedTextDocument {
    uri: String,
    version: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChangeMetadata {
    base_version: u64,
    base_content_hash: String,
    result_content_hash: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContentChange {
    #[serde(default)]
    range: Option<LspRange>,
    #[serde(default, rename = "rangeLength")]
    range_length: Option<u64>,
    text: String,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LspRange {
    start: LspPosition,
    end: LspPosition,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LspPosition {
    line: u64,
    character: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DidCloseParams {
    #[serde(rename = "textDocument")]
    text_document: TextDocumentIdentifier,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextDocumentIdentifier {
    uri: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CancelParams {
    id: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotRef {
    pub schema: String,
    pub document: String,
    pub version: u64,
    pub content_hash: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QueryParams {
    context: ProtocolContext,
    snapshot: SnapshotRef,
    limits: ServiceLimits,
    completeness_policy: String,
    scope: String,
    #[serde(default)]
    view: Option<String>,
    #[serde(default)]
    phases: Option<Vec<String>>,
    #[serde(default)]
    roots: Option<Vec<String>>,
    #[serde(default)]
    subject: Option<String>,
    #[serde(default)]
    cursor: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PatchProposeParams {
    context: ProtocolContext,
    snapshot: SnapshotRef,
    limits: ServiceLimits,
    proposer: String,
    intent: String,
    edits: Vec<ProposedEdit>,
    #[serde(default)]
    declared_actions: Vec<String>,
    claimed_impact: Vec<String>,
    rollback: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProposedEdit {
    operation: String,
    anchor_kind: String,
    byte_start: u64,
    byte_end: u64,
    replacement_utf8: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PatchValidateParams {
    context: ProtocolContext,
    snapshot: TransactionSnapshot,
    limits: ServiceLimits,
    proposal: TransactionProposalV2,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PatchApplyParams {
    context: ProtocolContext,
    snapshot: TransactionSnapshot,
    limits: ServiceLimits,
    proposal: TransactionProposalV2,
    validation: ValidationReceiptV2,
    approval: ApprovalGrantV2,
    revocations: Vec<CapabilityRevocation>,
    current_revocation_epoch: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PatchReplayParams {
    context: ProtocolContext,
    limits: ServiceLimits,
    base_source: String,
    proposal: TransactionProposalV2,
    validation: ValidationReceiptV2,
    approval: ApprovalGrantV2,
    application: ApplicationReceiptV2,
}

pub fn serve<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    limits: ServiceLimits,
) -> Result<(), ServiceError> {
    serve_inner(reader, writer, limits, None)
}

pub fn serve_with_authority<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    limits: ServiceLimits,
    authority: HostAuthority,
) -> Result<(), ServiceError> {
    serve_inner(reader, writer, limits, Some(authority))
}

fn serve_inner<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    limits: ServiceLimits,
    authority: Option<HostAuthority>,
) -> Result<(), ServiceError> {
    let limits = limits.validate()?;
    let mut reader = BufReader::new(reader);
    let mut service = Service::new(limits, authority);
    while service.lifecycle != Lifecycle::Exited {
        let Some(body) = read_frame(&mut reader, service.negotiated)? else {
            break;
        };
        service.handle_body(&body, writer)?;
    }
    Ok(())
}

fn read_frame<R: BufRead>(
    reader: &mut R,
    limits: ServiceLimits,
) -> Result<Option<Vec<u8>>, ServiceError> {
    let mut header = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        match reader.read_exact(&mut byte) {
            Ok(()) => header.push(byte[0]),
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof && header.is_empty() => {
                return Ok(None);
            }
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                return Err(ServiceError::protocol("truncated_header"));
            }
            Err(error) => return Err(error.into()),
        }
        if header.len() > limits.max_header_bytes {
            return Err(ServiceError::protocol("header_limit"));
        }
        if header.ends_with(b"\r\n\r\n") {
            break;
        }
    }

    let text =
        std::str::from_utf8(&header).map_err(|_| ServiceError::protocol("invalid_header"))?;
    let mut content_length = None;
    let mut content_type_seen = false;
    for line in text[..text.len() - 4].split("\r\n") {
        let Some((name, value)) = line.split_once(':') else {
            return Err(ServiceError::protocol("invalid_header"));
        };
        match name {
            "Content-Length" => {
                let value = value.strip_prefix(' ').unwrap_or(value);
                if content_length.is_some() || value.is_empty() || value.trim() != value {
                    return Err(ServiceError::protocol("invalid_content_length"));
                }
                if !value.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err(ServiceError::protocol("invalid_content_length"));
                }
                content_length = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| ServiceError::protocol("invalid_content_length"))?,
                );
            }
            "Content-Type" => {
                if content_type_seen {
                    return Err(ServiceError::protocol("duplicate_content_type"));
                }
                content_type_seen = true;
                let value = value.trim();
                if value != "application/vscode-jsonrpc; charset=utf-8"
                    && value != "application/vscode-jsonrpc;charset=utf-8"
                {
                    return Err(ServiceError::protocol("unsupported_content_type"));
                }
            }
            _ => return Err(ServiceError::protocol("unsupported_header")),
        }
    }
    let length = content_length.ok_or_else(|| ServiceError::protocol("missing_content_length"))?;
    if length == 0 || length > limits.max_message_bytes {
        return Err(ServiceError::protocol("message_limit"));
    }
    let mut body = vec![0_u8; length];
    reader
        .read_exact(&mut body)
        .map_err(|error| match error.kind() {
            io::ErrorKind::UnexpectedEof => ServiceError::protocol("truncated_body"),
            _ => error.into(),
        })?;
    Ok(Some(body))
}

struct Service {
    context: ProtocolContext,
    ceiling: ServiceLimits,
    negotiated: ServiceLimits,
    encoding: PositionEncoding,
    lifecycle: Lifecycle,
    documents: BTreeMap<String, Document>,
    cancelled: BTreeSet<u64>,
    cancellation_overflow: bool,
    authority: Option<HostAuthority>,
    applied: BTreeSet<String>,
}

impl Service {
    fn new(limits: ServiceLimits, authority: Option<HostAuthority>) -> Self {
        Self {
            context: current_context(),
            ceiling: limits,
            negotiated: limits,
            encoding: PositionEncoding::Utf16,
            lifecycle: Lifecycle::AwaitingInitialize,
            documents: BTreeMap::new(),
            cancelled: BTreeSet::new(),
            cancellation_overflow: false,
            authority,
            applied: BTreeSet::new(),
        }
    }

    fn handle_body<W: Write>(&mut self, body: &[u8], writer: &mut W) -> Result<(), ServiceError> {
        if let Err(code) = check_json_shape(body, self.negotiated) {
            return self.write_error(writer, None, -32700, code);
        }

        let probe = match serde_json::from_slice::<EnvelopeProbe>(body) {
            Ok(probe) => probe,
            Err(error) => {
                let code = if error.is_syntax() || error.is_eof() {
                    -32700
                } else {
                    -32600
                };
                return self.write_error(writer, None, code, "invalid_request");
            }
        };
        if probe.jsonrpc != "2.0" || probe.method.is_empty() {
            return self.write_error(writer, probe.id, -32600, "invalid_request");
        }

        if self.cancellation_overflow {
            return match probe.id {
                Some(id) => self.write_budget_error(writer, id, "retained_cancellations_exhausted"),
                None => Ok(()),
            };
        }

        let message = match serde_json::from_slice::<WireMessage>(body) {
            Ok(message) => message,
            Err(_) => {
                if probe.id.is_none() {
                    self.quarantine_from_invalid_notification(&probe.method, body);
                    return Ok(());
                }
                return self.write_error(writer, probe.id, -32602, "invalid_params");
            }
        };
        if message.jsonrpc != "2.0" {
            return self.write_error(writer, message.id, -32600, "invalid_request");
        }

        // Untagged JSON can decode as a different method's parameter shape.
        // Such a notification is still invalid and must take the failure route.
        let invalid_document_params = match message.method.as_str() {
            "textDocument/didOpen" => !matches!(&message.params, Some(Params::DidOpen(_))),
            "textDocument/didChange" => !matches!(&message.params, Some(Params::DidChange(_))),
            "textDocument/didClose" => !matches!(&message.params, Some(Params::DidClose(_))),
            _ => false,
        };
        if message.id.is_none() && invalid_document_params {
            self.quarantine_from_invalid_notification(&message.method, body);
            return Ok(());
        }

        if let Some(id) = message.id
            && self.cancelled.remove(&id)
        {
            return self.write_error(writer, Some(id), -32800, "request_cancelled");
        }
        self.dispatch(message, writer)
    }

    fn dispatch<W: Write>(
        &mut self,
        message: WireMessage,
        writer: &mut W,
    ) -> Result<(), ServiceError> {
        let WireMessage {
            id, method, params, ..
        } = message;
        match method.as_str() {
            "initialize" => {
                let Some(id) = id else {
                    return Ok(());
                };
                if self.lifecycle != Lifecycle::AwaitingInitialize {
                    return self.write_error(
                        writer,
                        Some(id),
                        -32600,
                        "initialize_already_received",
                    );
                }
                let Some(Params::Initialize(params)) = params else {
                    return self.write_error(writer, Some(id), -32602, "invalid_params");
                };
                match self.initialize(params) {
                    Ok(result) => {
                        self.lifecycle = Lifecycle::AwaitingInitialized;
                        self.write_success(writer, id, result)
                    }
                    Err(code) => self.write_error(writer, Some(id), -32602, code),
                }
            }
            "initialized" => {
                if id.is_none()
                    && self.lifecycle == Lifecycle::AwaitingInitialized
                    && matches!(params, Some(Params::Empty(_)) | None)
                {
                    self.lifecycle = Lifecycle::Active;
                }
                Ok(())
            }
            "shutdown" => {
                let Some(id) = id else {
                    return Ok(());
                };
                if self.lifecycle != Lifecycle::Active || params.is_some() {
                    return self.write_error(writer, Some(id), -32600, "invalid_lifecycle");
                }
                self.lifecycle = Lifecycle::Shutdown;
                self.write_success(writer, id, Value::Null)
            }
            "exit" => {
                if id.is_none() && self.lifecycle == Lifecycle::Shutdown && params.is_none() {
                    self.lifecycle = Lifecycle::Exited;
                }
                Ok(())
            }
            "$/cancelRequest" => {
                if id.is_none()
                    && let Some(Params::Cancel(params)) = params
                    && !self.cancelled.contains(&params.id)
                {
                    if self.cancelled.len() >= self.negotiated.max_retained_cancellations {
                        self.cancellation_overflow = true;
                    } else {
                        self.cancelled.insert(params.id);
                    }
                }
                Ok(())
            }
            _ if self.lifecycle == Lifecycle::AwaitingInitialize
                || self.lifecycle == Lifecycle::AwaitingInitialized =>
            {
                if let Some(id) = id {
                    self.write_error(writer, Some(id), -32002, "server_not_initialized")
                } else {
                    Ok(())
                }
            }
            _ if self.lifecycle != Lifecycle::Active => {
                if let Some(id) = id {
                    self.write_error(writer, Some(id), -32600, "invalid_lifecycle")
                } else {
                    Ok(())
                }
            }
            "textDocument/didOpen" => {
                if id.is_some() {
                    return self.write_error(writer, id, -32600, "notification_required");
                }
                if let Some(Params::DidOpen(params)) = params {
                    self.did_open(params);
                }
                Ok(())
            }
            "textDocument/didChange" => {
                if id.is_some() {
                    return self.write_error(writer, id, -32600, "notification_required");
                }
                if let Some(Params::DidChange(params)) = params {
                    self.did_change(params);
                }
                Ok(())
            }
            "textDocument/didClose" => {
                if id.is_some() {
                    return self.write_error(writer, id, -32600, "notification_required");
                }
                if let Some(Params::DidClose(params)) = params {
                    self.documents.remove(&params.text_document.uri);
                }
                Ok(())
            }
            "anvl/parse" | "anvl/analyze" | "anvl/slice" | "anvl/explain"
            | "anvl/hole/complete" | "anvl/cost" => {
                let Some(id) = id else {
                    return Ok(());
                };
                let Some(Params::Query(params)) = params else {
                    return self.write_error(writer, Some(id), -32602, "invalid_params");
                };
                match self.query(method.as_str(), params) {
                    Ok(result) => self.write_success(writer, id, result),
                    Err(QueryError::ContentModified(code)) => {
                        self.write_error(writer, Some(id), -32801, code)
                    }
                    Err(QueryError::InvalidParams(code)) => {
                        self.write_error(writer, Some(id), -32602, code)
                    }
                    Err(QueryError::Internal(code)) => {
                        self.write_error(writer, Some(id), -32603, code)
                    }
                }
            }
            "anvl/patch/propose" => {
                let Some(id) = id else {
                    return Ok(());
                };
                let Some(Params::PatchPropose(params)) = params else {
                    return self.write_error(writer, Some(id), -32602, "invalid_params");
                };
                match self.patch_propose(*params) {
                    Ok(result) => self.write_success(writer, id, result),
                    Err(QueryError::ContentModified(code)) => {
                        self.write_error(writer, Some(id), -32801, code)
                    }
                    Err(QueryError::InvalidParams(code)) => {
                        self.write_error(writer, Some(id), -32602, code)
                    }
                    Err(QueryError::Internal(code)) => {
                        self.write_error(writer, Some(id), -32603, code)
                    }
                }
            }
            "anvl/patch/validate" => {
                let Some(id) = id else {
                    return Ok(());
                };
                let Some(Params::PatchValidate(params)) = params else {
                    return self.write_error(writer, Some(id), -32602, "invalid_params");
                };
                match self.patch_validate(*params) {
                    Ok(result) => self.write_success(writer, id, result),
                    Err(QueryError::ContentModified(code)) => {
                        self.write_error(writer, Some(id), -32801, code)
                    }
                    Err(QueryError::InvalidParams(code)) => {
                        self.write_error(writer, Some(id), -32602, code)
                    }
                    Err(QueryError::Internal(code)) => {
                        self.write_error(writer, Some(id), -32603, code)
                    }
                }
            }
            "anvl/patch/approval/check" => {
                let Some(id) = id else {
                    return Ok(());
                };
                let Some(Params::PatchAuthorized(params)) = params else {
                    return self.write_error(writer, Some(id), -32602, "invalid_params");
                };
                match self.patch_approval_check(*params) {
                    Ok(result) => self.write_success(writer, id, result),
                    Err(QueryError::ContentModified(code)) => {
                        self.write_error(writer, Some(id), -32801, code)
                    }
                    Err(QueryError::InvalidParams(code)) => {
                        self.write_error(writer, Some(id), -32602, code)
                    }
                    Err(QueryError::Internal(code)) => {
                        self.write_error(writer, Some(id), -32603, code)
                    }
                }
            }
            "anvl/patch/apply" => {
                let Some(id) = id else {
                    return Ok(());
                };
                let Some(Params::PatchAuthorized(params)) = params else {
                    return self.write_error(writer, Some(id), -32602, "invalid_params");
                };
                match self.patch_apply(*params) {
                    Ok(result) => self.write_success(writer, id, result),
                    Err(QueryError::ContentModified(code)) => {
                        self.write_error(writer, Some(id), -32801, code)
                    }
                    Err(QueryError::InvalidParams(code)) => {
                        self.write_error(writer, Some(id), -32602, code)
                    }
                    Err(QueryError::Internal(code)) => {
                        self.write_error(writer, Some(id), -32603, code)
                    }
                }
            }
            "anvl/patch/replay" => {
                let Some(id) = id else {
                    return Ok(());
                };
                let Some(Params::PatchReplay(params)) = params else {
                    return self.write_error(writer, Some(id), -32602, "invalid_params");
                };
                match self.patch_replay(*params) {
                    Ok(result) => self.write_success(writer, id, result),
                    Err(QueryError::ContentModified(code)) => {
                        self.write_error(writer, Some(id), -32801, code)
                    }
                    Err(QueryError::InvalidParams(code)) => {
                        self.write_error(writer, Some(id), -32602, code)
                    }
                    Err(QueryError::Internal(code)) => {
                        self.write_error(writer, Some(id), -32603, code)
                    }
                }
            }
            "anvl/initialize" | "anvl/document/open" | "anvl/document/change" => {
                if let Some(id) = id {
                    self.write_error(writer, Some(id), -32601, "transport_mapping_only")
                } else {
                    Ok(())
                }
            }
            _ => {
                if let Some(id) = id {
                    self.write_error(writer, Some(id), -32601, "method_not_found")
                } else {
                    Ok(())
                }
            }
        }
    }

    fn initialize(&mut self, params: InitializeParams) -> Result<Value, &'static str> {
        if params.initialization_options.anvl.context != self.context {
            return Err("unsupported_authority_context");
        }
        if params
            .initialization_options
            .anvl
            .required_schemas
            .is_empty()
            || params
                .initialization_options
                .anvl
                .required_schemas
                .iter()
                .any(|schema| !SUPPORTED_SCHEMAS.contains(&schema.as_str()))
        {
            return Err("unsupported_schema");
        }
        let unique = params
            .initialization_options
            .anvl
            .required_schemas
            .iter()
            .collect::<BTreeSet<_>>();
        if unique.len() != params.initialization_options.anvl.required_schemas.len() {
            return Err("duplicate_schema");
        }
        let negotiated = params
            .initialization_options
            .anvl
            .requested_limits
            .intersect(self.ceiling)
            .map_err(|_| "invalid_limits")?;
        if self.cancelled.len() > negotiated.max_retained_cancellations {
            return Err("invalid_limits");
        }
        self.negotiated = negotiated;
        self.encoding = if params
            .capabilities
            .general
            .position_encodings
            .iter()
            .any(|encoding| encoding == "utf-8")
        {
            PositionEncoding::Utf8
        } else {
            PositionEncoding::Utf16
        };

        Ok(json!({
            "capabilities": {
                "positionEncoding": self.encoding.as_str(),
                "textDocumentSync": { "openClose": true, "change": 2 },
                "experimental": {
                    "anvl": {
                        "schema": "anvl-initialize-result/2",
                        "context": self.context,
                        "lsp_version": LSP_VERSION,
                        "core_source_semantics": CORE_SOURCE_SEMANTICS,
                        "limits": self.negotiated,
                        "schemas": SUPPORTED_SCHEMAS,
                        "methods": method_availability()
                    }
                }
            },
            "serverInfo": { "name": "anvl-service", "version": env!("CARGO_PKG_VERSION") }
        }))
    }

    fn did_open(&mut self, params: DidOpenParams) {
        let item = params.text_document;
        let valid = item.language_id == "anvl"
            && valid_document_identity(&item.uri)
            && item.text.len() <= self.negotiated.max_source_bytes
            && content_hash(item.text.as_bytes()) == params.anvl.content_hash
            && SourceText::new(item.text.as_bytes()).is_accepted();
        if !valid {
            self.quarantine(&item.uri);
            return;
        }
        match self.documents.get(&item.uri) {
            Some(document)
                if document.version == item.version
                    && document.content_hash == params.anvl.content_hash
                    && document.text == item.text => {}
            Some(_) => self.quarantine(&item.uri),
            None if self.documents.len() >= self.negotiated.max_documents => {}
            None => {
                self.documents.insert(
                    item.uri,
                    Document {
                        version: item.version,
                        content_hash: params.anvl.content_hash,
                        text: item.text,
                        generation: 1,
                        quarantined: false,
                    },
                );
            }
        }
    }

    fn did_change(&mut self, params: DidChangeParams) {
        let uri = params.text_document.uri;
        let Some(current) = self.documents.get(&uri).cloned() else {
            return;
        };
        let next_version = current.version.checked_add(1);
        let base_valid = params.anvl.base_version == current.version
            && params.anvl.base_content_hash == current.content_hash
            && Some(params.text_document.version) == next_version
            && !params.content_changes.is_empty()
            && params.content_changes.len() <= self.negotiated.max_edits;
        if !base_valid {
            self.quarantine(&uri);
            return;
        }
        if current.quarantined
            && (params.content_changes.len() != 1 || params.content_changes[0].range.is_some())
        {
            self.quarantine(&uri);
            return;
        }
        let Some(text) = apply_changes(
            &current.text,
            &params.content_changes,
            self.encoding,
            self.negotiated.max_source_bytes,
        ) else {
            self.quarantine(&uri);
            return;
        };
        let hash = content_hash(text.as_bytes());
        if hash != params.anvl.result_content_hash
            || !SourceText::new(text.as_bytes()).is_accepted()
        {
            self.quarantine(&uri);
            return;
        }
        self.documents.insert(
            uri,
            Document {
                version: params.text_document.version,
                content_hash: hash,
                text,
                generation: current.generation.saturating_add(1),
                quarantined: false,
            },
        );
    }

    fn quarantine(&mut self, uri: &str) {
        if let Some(document) = self.documents.get_mut(uri) {
            document.quarantined = true;
        }
    }

    fn quarantine_from_invalid_notification(&mut self, method: &str, body: &[u8]) {
        if !matches!(
            method,
            "textDocument/didOpen" | "textDocument/didChange" | "textDocument/didClose"
        ) {
            return;
        }
        #[derive(Deserialize)]
        struct Locator {
            params: LocatorParams,
        }
        #[derive(Deserialize)]
        struct LocatorParams {
            #[serde(rename = "textDocument")]
            text_document: LocatorDocument,
        }
        // Only locate an existing document for quarantine; this never accepts
        // malformed source, versions or metadata as a synchronization operation.
        #[derive(Deserialize)]
        struct LocatorDocument {
            uri: String,
        }
        if let Ok(locator) = serde_json::from_slice::<Locator>(body) {
            self.quarantine(&locator.params.text_document.uri);
        }
    }

    fn write_success<W: Write>(
        &self,
        writer: &mut W,
        id: u64,
        result: Value,
    ) -> Result<(), ServiceError> {
        self.write_message(writer, &json!({"jsonrpc":"2.0","id":id,"result":result}))
    }

    fn write_budget_error<W: Write>(
        &self,
        writer: &mut W,
        id: u64,
        reason: &'static str,
    ) -> Result<(), ServiceError> {
        self.write_message(
            writer,
            &json!({
                "jsonrpc":"2.0", "id":id,
                "error":{
                    "code":-32602, "message":"Invalid params",
                    "data":{"schema":"anvl-protocol-error/1","code":"budget_limited",
                        "reason":reason,"retryable":false}
                }
            }),
        )
    }

    fn write_error<W: Write>(
        &self,
        writer: &mut W,
        id: Option<u64>,
        code: i64,
        detail: &'static str,
    ) -> Result<(), ServiceError> {
        if detail == "budget_limited"
            && let Some(id) = id
        {
            return self.write_budget_error(writer, id, "retained_state_exhausted");
        }
        self.write_message(
            writer,
            &json!({
                "jsonrpc":"2.0",
                "id":id,
                "error":{
                    "code":code,
                    "message":standard_error_message(code),
                    "data":{"schema":"anvl-protocol-error/1","code":detail}
                }
            }),
        )
    }

    fn write_message<W: Write>(&self, writer: &mut W, value: &Value) -> Result<(), ServiceError> {
        let body =
            serde_json::to_vec(value).map_err(|_| ServiceError::protocol("serialize_error"))?;
        let resolved_limit = value
            .pointer("/result/limits/max_response_bytes")
            .and_then(Value::as_u64)
            .unwrap_or(self.negotiated.max_response_bytes as u64);
        if body.len() as u64 > resolved_limit.min(self.negotiated.max_response_bytes as u64) {
            return Err(ServiceError::protocol("response_limit"));
        }
        write!(writer, "Content-Length: {}\r\n\r\n", body.len())?;
        writer.write_all(&body)?;
        writer.flush()?;
        Ok(())
    }
}

fn standard_error_message(code: i64) -> &'static str {
    match code {
        -32700 => "Parse error",
        -32600 => "Invalid Request",
        -32601 => "Method not found",
        -32602 => "Invalid params",
        -32603 => "Internal error",
        -32002 => "Server not initialized",
        -32800 => "Request cancelled",
        -32801 => "Content modified",
        _ => "Server error",
    }
}

fn check_json_shape(body: &[u8], limits: ServiceLimits) -> Result<(), &'static str> {
    if std::str::from_utf8(body).is_err() {
        return Err("invalid_utf8");
    }
    let mut depth = 0_usize;
    let mut items = 0_usize;
    let mut in_string = false;
    let mut escaped = false;
    for &byte in body {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' | b'[' => {
                depth = depth.checked_add(1).ok_or("json_depth_limit")?;
                items = items.checked_add(1).ok_or("json_item_limit")?;
                if depth > limits.max_json_depth {
                    return Err("json_depth_limit");
                }
                if items > limits.max_json_items {
                    return Err("json_item_limit");
                }
            }
            b'}' | b']' => {
                depth = depth.checked_sub(1).ok_or("invalid_json_shape")?;
            }
            b',' | b':' => {
                items = items.checked_add(1).ok_or("json_item_limit")?;
                if items > limits.max_json_items {
                    return Err("json_item_limit");
                }
            }
            _ => {}
        }
    }
    if in_string || escaped || depth != 0 {
        return Err("invalid_json_shape");
    }
    Ok(())
}

fn valid_document_identity(uri: &str) -> bool {
    !uri.is_empty()
        && uri.len() <= 4096
        && uri.contains(':')
        && !uri.bytes().any(|byte| byte == 0 || byte.is_ascii_control())
}

fn apply_changes(
    original: &str,
    changes: &[ContentChange],
    encoding: PositionEncoding,
    max_source_bytes: usize,
) -> Option<String> {
    if changes.len() == 1 && changes[0].range.is_none() {
        if changes[0].range_length.is_some() || changes[0].text.len() > max_source_bytes {
            return None;
        }
        return Some(changes[0].text.clone());
    }
    let mut result = original.to_owned();
    for change in changes {
        let Some(range) = change.range else {
            if change.range_length.is_some() || change.text.len() > max_source_bytes {
                return None;
            }
            result.clone_from(&change.text);
            continue;
        };
        let start = position_to_offset(&result, range.start, encoding)?;
        let end = position_to_offset(&result, range.end, encoding)?;
        if start > end {
            return None;
        }
        if let Some(declared) = change.range_length {
            let actual = match encoding {
                PositionEncoding::Utf8 => end.checked_sub(start)?,
                PositionEncoding::Utf16 => result[start..end].encode_utf16().count(),
            };
            if u64::try_from(actual).ok()? != declared {
                return None;
            }
        }
        let next_len = result
            .len()
            .checked_sub(end.checked_sub(start)?)?
            .checked_add(change.text.len())?;
        if next_len > max_source_bytes {
            return None;
        }
        result.replace_range(start..end, &change.text);
    }
    Some(result)
}

fn position_to_offset(
    text: &str,
    position: LspPosition,
    encoding: PositionEncoding,
) -> Option<usize> {
    let line = usize::try_from(position.line).ok()?;
    let character = usize::try_from(position.character).ok()?;
    let mut line_start = 0_usize;
    for _ in 0..line {
        let remaining = &text[line_start..];
        let next = remaining.find(['\r', '\n'])?;
        let ending_bytes = if remaining[next..].starts_with("\r\n") {
            2
        } else {
            1
        };
        line_start = line_start.checked_add(next)?.checked_add(ending_bytes)?;
    }
    let line_end = text[line_start..]
        .find(['\r', '\n'])
        .map(|offset| line_start + offset)
        .unwrap_or(text.len());
    let line_text = &text[line_start..line_end];
    match encoding {
        PositionEncoding::Utf8 => {
            if character <= line_text.len() && line_text.is_char_boundary(character) {
                line_start.checked_add(character)
            } else {
                None
            }
        }
        PositionEncoding::Utf16 => {
            let mut units = 0_usize;
            for (offset, scalar) in line_text.char_indices() {
                if units == character {
                    return line_start.checked_add(offset);
                }
                units = units.checked_add(scalar.len_utf16())?;
                if units > character {
                    return None;
                }
            }
            (units == character).then_some(line_end)
        }
    }
}

fn method_availability() -> Vec<Value> {
    [
        (
            "anvl/initialize",
            "enabled",
            "initialize-request",
            "initialize-result",
        ),
        (
            "anvl/document/open",
            "enabled",
            "document-open-request",
            "document-open-result",
        ),
        (
            "anvl/document/change",
            "enabled",
            "document-change-request",
            "document-change-result",
        ),
        ("anvl/parse", "enabled", "parse-request", "parse-result"),
        (
            "anvl/analyze",
            "enabled",
            "analyze-request",
            "analyze-result",
        ),
        ("anvl/slice", "enabled", "slice-request", "slice-result"),
        (
            "anvl/explain",
            "enabled",
            "explain-request",
            "explain-result",
        ),
        (
            "anvl/hole/complete",
            "enabled",
            "hole-complete-request",
            "hole-complete-result",
        ),
        (
            "anvl/patch/propose",
            "enabled",
            "patch-propose-request",
            "patch-propose-result",
        ),
        (
            "anvl/patch/validate",
            "enabled",
            "patch-validate-request",
            "patch-validate-result",
        ),
        (
            "anvl/patch/approval/check",
            "enabled",
            "patch-approval-check-request",
            "patch-approval-check-result",
        ),
        (
            "anvl/patch/apply",
            "enabled",
            "patch-apply-request",
            "patch-apply-result",
        ),
        (
            "anvl/patch/replay",
            "enabled",
            "patch-replay-request",
            "patch-replay-result",
        ),
        ("anvl/cost", "enabled", "cost-request", "cost-result"),
    ]
    .into_iter()
    .map(|(method, status, request, result)| {
        let version = if method.starts_with("anvl/document/") {
            "1"
        } else {
            "2"
        };
        json!({
            "schema":"anvl-protocol-method-availability/1",
            "method":method,
            "version":version,
            "status":status,
            "reason":if method == "anvl/parse" || method == "anvl/analyze" || method == "anvl/cost" || method.starts_with("anvl/document/") || method == "anvl/initialize" { "m1e_002" } else { "m1e_003" },
            "request_schema":format!("anvl-{request}/{version}"),
            "result_schema":format!("anvl-{result}/{version}")
        })
    })
    .collect()
}

#[derive(Debug)]
enum QueryError {
    ContentModified(&'static str),
    InvalidParams(&'static str),
    Internal(&'static str),
}

// Transaction and query implementations follow below. Keeping them in this crate makes the
// transport-neutral boundary executable without adding a framework or generated protocol code.

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceEdit {
    pub byte_start: u64,
    pub byte_end: u64,
    pub original_hash: String,
    pub replacement_utf8: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceEditPayload {
    pub schema: String,
    pub id: String,
    pub document: String,
    pub base_version: u64,
    pub base_content_hash: String,
    pub edits: Vec<SourceEdit>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityRequirement {
    pub schema: String,
    pub id: String,
    pub source: String,
    pub resource: String,
    pub actions: Vec<String>,
    pub scope: String,
    pub policy: String,
    pub transitive: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityDelta {
    pub schema: String,
    pub id: String,
    pub before: Vec<String>,
    pub after: Vec<String>,
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityGrant {
    pub schema: String,
    pub id: String,
    pub issuer: String,
    pub subject: String,
    pub audience: String,
    pub resource: String,
    pub actions: Vec<String>,
    pub scope: String,
    pub policy: String,
    pub not_before: u64,
    pub expires_at: u64,
    pub revocation_epoch: u64,
    pub approval: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityRevocation {
    pub schema: String,
    pub id: String,
    pub grant: String,
    pub lineage: String,
    pub issuer: String,
    pub generation: u64,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityLineage {
    pub schema: String,
    pub id: String,
    pub parent: Option<String>,
    pub grant: String,
    pub attenuation_depth: u64,
    pub revocation_epoch: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TransactionProposal {
    pub schema: String,
    pub id: String,
    pub proposer: String,
    pub intent: String,
    pub context: ProtocolContext,
    pub bases: Vec<SnapshotRef>,
    pub payload: SourceEditPayload,
    pub declared_requirements: Vec<CapabilityRequirement>,
    pub claimed_impact: Vec<String>,
    pub rollback_preimage_hash: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationReceipt {
    pub schema: String,
    pub id: String,
    pub proposal: String,
    pub validator: String,
    pub authority_context_hash: String,
    pub status: String,
    pub complete: bool,
    pub capability_delta: CapabilityDelta,
    pub obligations: Vec<String>,
    pub evidence: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalGrant {
    pub schema: String,
    pub id: String,
    pub proposal: String,
    pub validation: String,
    pub approver: String,
    pub subject: String,
    pub audience: String,
    pub scope: String,
    pub capability_delta: String,
    pub policy: String,
    pub valid_after: u64,
    pub expires_at: u64,
    pub revocation_epoch: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationReceipt {
    pub schema: String,
    pub id: String,
    pub proposal: String,
    pub validation: String,
    pub approval: String,
    pub pre_generation: u64,
    pub rollback_hash: String,
    pub outcome: String,
    pub post_generation: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TransactionSnapshot {
    pub schema: String,
    pub document: String,
    pub version: u64,
    pub content_hash: String,
    pub byte_length: u64,
    pub generation: u64,
    pub state: String,
}

impl TransactionSnapshot {
    fn as_ref(&self) -> SnapshotRef {
        SnapshotRef {
            schema: self.schema.clone(),
            document: self.document.clone(),
            version: self.version,
            content_hash: self.content_hash.clone(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceAnchorV2 {
    pub kind: String,
    pub node_id: String,
    pub node_kind: String,
    pub node_content_hash: String,
    pub ordinal_path: Vec<u64>,
    pub byte_start: u64,
    pub byte_end: u64,
    pub original_hash: String,
    pub provenance_document: Option<String>,
    pub provenance_version: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceEditV2 {
    pub operation: String,
    pub anchor: SourceAnchorV2,
    pub replacement_utf8: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceEditPayloadV2 {
    pub schema: String,
    pub id: String,
    pub document: String,
    pub base_version: u64,
    pub base_generation: u64,
    pub base_content_hash: String,
    pub base_byte_length: u64,
    pub edits: Vec<SourceEditV2>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RollbackPlanV2 {
    pub strategy: String,
    pub preimage_hash: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TransactionProposalV2 {
    pub schema: String,
    pub id: String,
    pub proposer: String,
    pub intent: String,
    pub context: ProtocolContext,
    pub bases: Vec<TransactionSnapshot>,
    pub limits: ServiceLimits,
    pub payload: SourceEditPayloadV2,
    pub declared_requirements: Vec<CapabilityRequirement>,
    pub claimed_impact: Vec<String>,
    pub rollback: RollbackPlanV2,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityDeltaV2 {
    pub schema: String,
    pub id: String,
    pub before: Vec<String>,
    pub after: Vec<String>,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub requirements: Vec<CapabilityRequirement>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationReceiptV2 {
    pub schema: String,
    pub id: String,
    pub proposal: String,
    pub validator: String,
    pub authority_context_hash: String,
    pub status: String,
    pub complete: bool,
    pub base: TransactionSnapshot,
    pub candidate: TransactionSnapshot,
    /// With `comparison:unavailable` in `obligations`, both interface lists
    /// and all four effect lists are empty. No comparison was possible.
    pub interface_before: Vec<String>,
    pub interface_after: Vec<String>,
    pub capability_delta: CapabilityDeltaV2,
    pub obligations: Vec<String>,
    pub evidence: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalGrantV2 {
    pub schema: String,
    pub id: String,
    pub proposal: String,
    pub validation: String,
    pub capability_delta: String,
    pub issuer: String,
    pub approver: String,
    pub subject: String,
    pub audience: String,
    pub resource: String,
    pub actions: Vec<String>,
    pub scope: String,
    pub policy: String,
    pub valid_from_generation: u64,
    pub valid_through_generation: u64,
    pub parent: Option<String>,
    pub attenuation_depth: u64,
    pub revocation_epoch: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationReceiptV2 {
    pub schema: String,
    pub id: String,
    pub proposal: String,
    pub validation: String,
    pub approval: String,
    pub pre: TransactionSnapshot,
    pub post: TransactionSnapshot,
    pub rollback_preimage_hash: String,
    pub outcome: String,
    pub replay_evidence: String,
}

impl Service {
    fn query(&self, method: &str, params: QueryParams) -> Result<Value, QueryError> {
        let (document, limits) = self.validate_query(&params)?;
        match method {
            "anvl/parse" => {
                if params.scope != "document"
                    || !matches!(params.view.as_deref(), Some("full_fidelity" | "summary"))
                    || params.phases.is_some()
                    || params.roots.is_some()
                    || params.subject.is_some()
                    || params.cursor.is_some()
                {
                    return Err(QueryError::InvalidParams("invalid_parse_query"));
                }
                let (result, completeness, work) = parse_output(document, limits)?;
                Ok(self.query_success(
                    method,
                    &params.snapshot,
                    document,
                    limits,
                    work,
                    completeness,
                    result,
                ))
            }
            "anvl/analyze" => {
                if params.scope != "document"
                    || params.view.as_deref().is_some_and(|view| view != "surface")
                    || params.subject.is_some()
                    || params.cursor.is_some()
                {
                    return Err(QueryError::InvalidParams("invalid_analyze_query"));
                }
                let (result, completeness, work) = analyze_output(document, limits)?;
                Ok(self.query_success(
                    method,
                    &params.snapshot,
                    document,
                    limits,
                    work,
                    completeness,
                    result,
                ))
            }
            "anvl/slice" => {
                if params.scope != "document"
                    || params.view.is_some()
                    || params.phases.is_some()
                    || params.subject.is_some()
                    || params.cursor.is_some()
                    || params.roots.as_ref().is_none_or(Vec::is_empty)
                {
                    return Err(QueryError::InvalidParams("invalid_slice_query"));
                }
                let (result, completeness, work) = slice_output(
                    document,
                    &params.snapshot,
                    params.roots.as_deref().unwrap_or_default(),
                    &params.completeness_policy,
                    limits,
                )?;
                Ok(self.query_success(
                    method,
                    &params.snapshot,
                    document,
                    limits,
                    work,
                    completeness,
                    result,
                ))
            }
            "anvl/explain" => {
                if params.scope != "document"
                    || params.view.is_some()
                    || params.phases.is_some()
                    || params.roots.is_some()
                    || params.cursor.is_some()
                    || params.subject.as_deref().is_none_or(str::is_empty)
                {
                    return Err(QueryError::InvalidParams("invalid_explain_query"));
                }
                let (result, completeness, work) = explain_output(
                    document,
                    params.subject.as_deref().unwrap_or_default(),
                    limits,
                )?;
                Ok(self.query_success(
                    method,
                    &params.snapshot,
                    document,
                    limits,
                    work,
                    completeness,
                    result,
                ))
            }
            "anvl/hole/complete" => {
                if params.scope != "document"
                    || params.view.is_some()
                    || params.phases.is_some()
                    || params.roots.is_some()
                    || (params.cursor.is_none() == params.subject.is_none())
                {
                    return Err(QueryError::InvalidParams("invalid_hole_query"));
                }
                let (result, completeness, work) = hole_complete_output(
                    document,
                    &params.snapshot,
                    params.cursor,
                    params.subject.as_deref(),
                    limits,
                )?;
                Ok(self.query_success(
                    method,
                    &params.snapshot,
                    document,
                    limits,
                    work,
                    completeness,
                    result,
                ))
            }
            "anvl/cost" => {
                if params.scope != "document"
                    || params.view.is_some()
                    || params.phases.is_some()
                    || params.roots.is_some()
                    || params.subject.is_some()
                    || params.cursor.is_some()
                {
                    return Err(QueryError::InvalidParams("invalid_cost_query"));
                }
                let (result, completeness, work) = cost_output(document, limits)?;
                Ok(self.query_success(
                    method,
                    &params.snapshot,
                    document,
                    limits,
                    work,
                    completeness,
                    result,
                ))
            }
            _ => Err(QueryError::Internal("unknown_query")),
        }
    }

    fn patch_propose(&self, params: PatchProposeParams) -> Result<Value, QueryError> {
        let (document, limits) =
            self.validate_context_snapshot(&params.context, &params.snapshot, params.limits)?;
        if !valid_authority_name(&params.proposer)
            || params.intent.is_empty()
            || params.intent.len() > 512
            || params.edits.is_empty()
            || params.edits.len() > limits.max_edits
            || params.rollback != "validated_inverse_transaction"
            || params.claimed_impact.iter().any(|item| item.is_empty())
        {
            return Err(QueryError::InvalidParams("invalid_patch_proposal"));
        }
        let mut declared_actions = params.declared_actions;
        declared_actions.push("document:write".to_owned());
        declared_actions.sort();
        declared_actions.dedup();
        if declared_actions.iter().any(|action| {
            !matches!(
                action.as_str(),
                "document:write"
                    | "program:effect:alloc"
                    | "program:effect:io"
                    | "program:effect:panic"
            )
        }) {
            return Err(QueryError::InvalidParams("unsupported_capability_mapping"));
        }
        let mut edits = params.edits;
        edits.sort_by_key(|edit| (edit.byte_start, edit.byte_end));
        let mut previous_end = 0_u64;
        let mut checked_edits = Vec::with_capacity(edits.len());
        for (index, edit) in edits.into_iter().enumerate() {
            let start = usize::try_from(edit.byte_start)
                .map_err(|_| QueryError::InvalidParams("invalid_edit_range"))?;
            let end = usize::try_from(edit.byte_end)
                .map_err(|_| QueryError::InvalidParams("invalid_edit_range"))?;
            if edit.operation != "replace_node"
                || start >= end
                || end > document.text.len()
                || (index > 0 && edit.byte_start < previous_end)
                || !document.text.is_char_boundary(start)
                || !document.text.is_char_boundary(end)
                || edit.replacement_utf8.len() > limits.max_source_bytes
            {
                return Err(QueryError::InvalidParams("invalid_source_edits"));
            }
            let anchor = checked_anchor(
                &edit.anchor_kind,
                document,
                &params.snapshot,
                start,
                end,
                limits,
            )?;
            checked_edits.push(SourceEditV2 {
                operation: edit.operation,
                anchor,
                replacement_utf8: edit.replacement_utf8,
            });
            previous_end = edit.byte_end;
        }
        let mut payload = SourceEditPayloadV2 {
            schema: "anvl-source-edit-payload/2".to_owned(),
            id: String::new(),
            document: params.snapshot.document.clone(),
            base_version: document.version,
            base_generation: document.generation,
            base_content_hash: document.content_hash.clone(),
            base_byte_length: document.text.len() as u64,
            edits: checked_edits,
        };
        payload.id = payload_identity(&payload);
        let mut requirements = declared_actions
            .iter()
            .map(|action| capability_requirement(&params.snapshot.document, action))
            .collect::<Vec<_>>();
        requirements.sort_by(|left, right| left.id.cmp(&right.id));
        let mut claimed_impact = params.claimed_impact;
        claimed_impact.sort();
        claimed_impact.dedup();
        let base = transaction_snapshot(&params.snapshot.document, document);
        let mut proposal = TransactionProposalV2 {
            schema: "anvl-transaction-proposal/3".to_owned(),
            id: String::new(),
            proposer: params.proposer,
            intent: params.intent,
            context: params.context,
            bases: vec![base],
            limits,
            payload,
            declared_requirements: requirements,
            claimed_impact,
            rollback: RollbackPlanV2 {
                strategy: params.rollback,
                preimage_hash: document.content_hash.clone(),
            },
        };
        proposal.id = proposal_identity(&proposal);
        validate_proposal_v2(&proposal)?;
        Ok(json!({
            "schema":"anvl-patch-propose-result/2",
            "context":self.context,
            "snapshot":transaction_snapshot(&params.snapshot.document, document),
            "limits":limits,
            "work_used":{
                "operations":proposal.payload.edits.len(),
                "nodes":proposal.payload.edits.len(),
                "diagnostics":0,
                "response_bytes":serde_json::to_vec(&proposal).map_or(0, |bytes| bytes.len())
            },
            "proposal":proposal
        }))
    }

    fn patch_validate(&self, params: PatchValidateParams) -> Result<Value, QueryError> {
        let (document, limits) =
            self.validate_transaction_snapshot(&params.context, &params.snapshot, params.limits)?;
        if limits != params.proposal.limits {
            return Err(QueryError::InvalidParams("transaction_limits_mismatch"));
        }
        let snapshot = params.snapshot.as_ref();
        let (_, validation) = transaction_validation(
            &params.snapshot.document,
            document,
            &snapshot,
            &params.proposal,
            limits,
        )?;
        Ok(json!({
            "schema":"anvl-patch-validate-result/2",
            "context":self.context,
            "snapshot":params.snapshot,
            "limits":limits,
            "work_used":{
                "operations":limits.max_operations,
                "nodes":validation.interface_after.len(),
                "diagnostics":validation.obligations.len(),
                "response_bytes":serde_json::to_vec(&validation).map_or(0, |bytes| bytes.len())
            },
            "validation":validation
        }))
    }

    fn patch_approval_check(&self, params: PatchApplyParams) -> Result<Value, QueryError> {
        let authority = self
            .authority
            .as_ref()
            .ok_or(QueryError::InvalidParams("authenticated_host_required"))?;
        let (document, limits) =
            self.validate_transaction_snapshot(&params.context, &params.snapshot, params.limits)?;
        if self.applied.contains(&params.proposal.id) {
            return Err(QueryError::ContentModified("transaction_already_applied"));
        }
        if self.applied.len() >= self.negotiated.max_applied_transactions {
            return Err(QueryError::InvalidParams("budget_limited"));
        }
        let snapshot = params.snapshot.as_ref();
        approval_authorized(
            authority,
            document,
            &snapshot,
            &params.proposal,
            &params.validation,
            &params.approval,
            &params.revocations,
            params.current_revocation_epoch,
        )?;
        Ok(json!({
            "schema":"anvl-patch-approval-check-result/2",
            "context":self.context,
            "snapshot":params.snapshot,
            "limits":limits,
            "applicable":true,
            "proposal":params.proposal.id,
            "validation":params.validation.id,
            "approval":params.approval.id,
            "authenticated_by":"external_trusted_host",
            "authority_minted_by_service":false
        }))
    }

    fn patch_apply(&mut self, params: PatchApplyParams) -> Result<Value, QueryError> {
        let authority = self
            .authority
            .as_ref()
            .ok_or(QueryError::InvalidParams("authenticated_host_required"))?
            .clone();
        let (current, limits) =
            self.validate_transaction_snapshot(&params.context, &params.snapshot, params.limits)?;
        let current = current.clone();
        if self.applied.contains(&params.proposal.id) {
            return Err(QueryError::ContentModified("transaction_already_applied"));
        }
        if self.applied.len() >= self.negotiated.max_applied_transactions {
            return Err(QueryError::InvalidParams("budget_limited"));
        }
        let snapshot = params.snapshot.as_ref();
        let (candidate, recomputed) = transaction_validation(
            &params.snapshot.document,
            &current,
            &snapshot,
            &params.proposal,
            limits,
        )?;
        if !validate_validation_v2(&params.validation)
            || params.validation.status != "accepted"
            || params.validation.id != recomputed.id
        {
            return Err(QueryError::InvalidParams("invalid_transaction_validation"));
        }
        approval_authorized(
            &authority,
            &current,
            &snapshot,
            &params.proposal,
            &params.validation,
            &params.approval,
            &params.revocations,
            params.current_revocation_epoch,
        )?;
        let replay_evidence = replay_evidence(
            &params.proposal,
            &params.validation,
            &params.approval,
            &transaction_snapshot(&params.snapshot.document, &current),
            &transaction_snapshot(&params.snapshot.document, &candidate),
        );
        let mut application = ApplicationReceiptV2 {
            schema: "anvl-transaction-application-receipt/2".to_owned(),
            id: String::new(),
            proposal: params.proposal.id.clone(),
            validation: params.validation.id.clone(),
            approval: params.approval.id.clone(),
            pre: transaction_snapshot(&params.snapshot.document, &current),
            post: transaction_snapshot(&params.snapshot.document, &candidate),
            rollback_preimage_hash: current.content_hash.clone(),
            outcome: "committed".to_owned(),
            replay_evidence,
        };
        application.id = application_identity(&application);
        let result = json!({
            "schema":"anvl-patch-apply-result/2",
            "context":self.context,
            "snapshot":application.post,
            "limits":limits,
            "application":application
        });
        if serde_json::to_vec(&result).map_or(true, |bytes| {
            bytes.len().saturating_add(128) > limits.max_response_bytes
        }) {
            return Err(QueryError::InvalidParams("response_limit_before_commit"));
        }
        self.documents.insert(params.snapshot.document, candidate);
        self.applied.insert(params.proposal.id);
        Ok(result)
    }

    fn patch_replay(&self, params: PatchReplayParams) -> Result<Value, QueryError> {
        if params.context != self.context {
            return Err(QueryError::ContentModified("stale_authority_context"));
        }
        let limits = params
            .limits
            .intersect(self.negotiated)
            .map_err(|_| QueryError::InvalidParams("invalid_limits"))?;
        validate_proposal_v2(&params.proposal)?;
        let base = &params.proposal.bases[0];
        if params.base_source.len() != base.byte_length as usize
            || content_hash(params.base_source.as_bytes()) != base.content_hash
            || !SourceText::new(params.base_source.as_bytes()).is_accepted()
        {
            return Err(QueryError::InvalidParams("replay_base_mismatch"));
        }
        let document = Document {
            version: base.version,
            content_hash: base.content_hash.clone(),
            text: params.base_source,
            generation: base.generation,
            quarantined: false,
        };
        let snapshot = SnapshotRef {
            schema: base.schema.clone(),
            document: base.document.clone(),
            version: base.version,
            content_hash: base.content_hash.clone(),
        };
        let (candidate, recomputed) = transaction_validation(
            &base.document,
            &document,
            &snapshot,
            &params.proposal,
            limits,
        )?;
        if !validate_validation_v2(&params.validation)
            || recomputed.id != params.validation.id
            || !approval_scope_valid(
                &document,
                &params.proposal,
                &params.validation,
                &params.approval,
            )
        {
            return Err(QueryError::InvalidParams("replay_stage_mismatch"));
        }
        let pre = transaction_snapshot(&base.document, &document);
        let post = transaction_snapshot(&base.document, &candidate);
        let evidence = replay_evidence(
            &params.proposal,
            &params.validation,
            &params.approval,
            &pre,
            &post,
        );
        if params.application.schema != "anvl-transaction-application-receipt/2"
            || params.application.id != application_identity(&params.application)
            || params.application.proposal != params.proposal.id
            || params.application.validation != params.validation.id
            || params.application.approval != params.approval.id
            || params.application.pre != pre
            || params.application.post != post
            || params.application.rollback_preimage_hash != document.content_hash
            || params.application.outcome != "committed"
            || params.application.replay_evidence != evidence
        {
            return Err(QueryError::InvalidParams("replay_application_mismatch"));
        }
        Ok(json!({
            "schema":"anvl-patch-replay-result/2",
            "context":self.context,
            "limits":limits,
            "verified":true,
            "mutation_performed":false,
            "proposal":params.proposal.id,
            "validation":params.validation.id,
            "approval":params.approval.id,
            "application":params.application.id,
            "replay_evidence":evidence,
            "host_authentication":"historical_external_record_not_reauthenticated"
        }))
    }

    fn validate_query<'a>(
        &'a self,
        params: &QueryParams,
    ) -> Result<(&'a Document, ServiceLimits), QueryError> {
        if !matches!(
            params.completeness_policy.as_str(),
            "complete_only" | "allow_approximate"
        ) {
            return Err(QueryError::InvalidParams("invalid_completeness_policy"));
        }
        self.validate_context_snapshot(&params.context, &params.snapshot, params.limits)
    }

    fn validate_context_snapshot<'a>(
        &'a self,
        context: &ProtocolContext,
        snapshot: &SnapshotRef,
        limits: ServiceLimits,
    ) -> Result<(&'a Document, ServiceLimits), QueryError> {
        if context != &self.context {
            return Err(QueryError::ContentModified("stale_authority_context"));
        }
        if snapshot.schema != "anvl-protocol-snapshot/1"
            || !valid_document_identity(&snapshot.document)
        {
            return Err(QueryError::InvalidParams("invalid_snapshot"));
        }
        let limits = limits
            .intersect(self.negotiated)
            .map_err(|_| QueryError::InvalidParams("invalid_limits"))?;
        let document = self
            .documents
            .get(&snapshot.document)
            .ok_or(QueryError::ContentModified("missing_document"))?;
        if document.quarantined {
            return Err(QueryError::ContentModified("quarantined_document"));
        }
        if snapshot.version != document.version || snapshot.content_hash != document.content_hash {
            return Err(QueryError::ContentModified("stale_snapshot"));
        }
        Ok((document, limits))
    }

    fn validate_transaction_snapshot<'a>(
        &'a self,
        context: &ProtocolContext,
        snapshot: &TransactionSnapshot,
        limits: ServiceLimits,
    ) -> Result<(&'a Document, ServiceLimits), QueryError> {
        let reference = snapshot.as_ref();
        let (document, limits) = self.validate_context_snapshot(context, &reference, limits)?;
        if snapshot != &transaction_snapshot(&snapshot.document, document) {
            return Err(QueryError::ContentModified("stale_transaction_snapshot"));
        }
        Ok((document, limits))
    }

    #[allow(clippy::too_many_arguments)]
    fn query_success(
        &self,
        method: &str,
        snapshot: &SnapshotRef,
        document: &Document,
        limits: ServiceLimits,
        work_used: Value,
        completeness: Value,
        result: Value,
    ) -> Value {
        json!({
            "schema":"anvl-protocol-response/2",
            "context":self.context,
            "snapshot":snapshot_value(snapshot, document),
            "limits":limits,
            "work_used":work_used,
            "completeness":completeness,
            "method":method,
            "method_version":"2",
            "result":result
        })
    }
}

fn query_error_code(error: QueryError) -> &'static str {
    match error {
        QueryError::ContentModified(code)
        | QueryError::InvalidParams(code)
        | QueryError::Internal(code) => code,
    }
}

fn valid_hash(value: &str) -> bool {
    value.len() == 71
        && value.starts_with("sha256:")
        && value[7..]
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn snapshot_value(snapshot: &SnapshotRef, document: &Document) -> Value {
    json!({
        "schema":snapshot.schema,
        "document":snapshot.document,
        "version":snapshot.version,
        "content_hash":snapshot.content_hash,
        "byte_length":document.text.len(),
        "generation":document.generation,
        "state":"operational"
    })
}

fn completeness(status: &str, reason: &str, omissions: Vec<Value>) -> Value {
    json!({
        "schema":"anvl-protocol-completeness/1",
        "status":status,
        "reason":reason,
        "minimality":"not_claimed",
        "omissions":omissions
    })
}

fn parse_output(
    document: &Document,
    limits: ServiceLimits,
) -> Result<(Value, Value, Value), QueryError> {
    let source = SourceText::new(document.text.as_bytes());
    let lexed = lex(&source, LexLimits::new(limits.max_source_bytes))
        .map_err(|_| QueryError::Internal("lex_failed"))?;
    let tree_elements = limits.max_nodes.saturating_mul(4).max(limits.max_nodes);
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            limits.max_operations,
            limits.max_nodes,
            limits.max_json_depth.max(1),
            TreeLimits::new(
                limits.max_source_bytes,
                tree_elements,
                limits.max_json_depth.max(1),
            ),
        ),
    )
    .map_err(|_| QueryError::Internal("parse_failed"))?;

    let mut elements = Vec::new();
    let mut stack = vec![SyntaxElement::Node(parsed.root())];
    while let Some(element) = stack.pop() {
        match element {
            SyntaxElement::Node(node) => {
                let range = node.text_range();
                elements.push(json!({
                    "kind":"node",
                    "name":node_kind_name(node.kind()),
                    "byte_start":range.start,
                    "byte_end":range.end
                }));
                let children = node.children_with_tokens().collect::<Vec<_>>();
                stack.extend(children.into_iter().rev());
            }
            SyntaxElement::Token(token) => {
                let range = token.text_range();
                elements.push(json!({
                    "kind":"leaf",
                    "name":leaf_kind_name(token.leaf_kind()),
                    "byte_start":range.start,
                    "byte_end":range.end,
                    "text":token.text()
                }));
            }
        }
        if elements.len() > limits.max_nodes.saturating_mul(4) {
            return Err(QueryError::Internal("tree_projection_limit"));
        }
    }

    let mut diagnostics = lexed
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            json!({
                "code":diagnostic.code,
                "severity":diagnostic.severity.as_str(),
                "phase":"lexer",
                "byte_start":diagnostic.span.start,
                "byte_end":diagnostic.span.end,
                "complete":lexed.is_complete()
            })
        })
        .collect::<Vec<_>>();
    diagnostics.extend(parsed.diagnostics().iter().map(|diagnostic| {
        json!({
            "code":diagnostic.code,
            "severity":"error",
            "phase":"parser",
            "byte_start":diagnostic.span.start,
            "byte_end":diagnostic.span.end,
            "complete":parsed.is_complete()
        })
    }));
    if diagnostics.len() > limits.max_diagnostics {
        diagnostics.truncate(limits.max_diagnostics);
    }
    let status = if !lexed.is_complete() {
        "budget_limited"
    } else if parsed.recovered() {
        "approximate"
    } else {
        "complete"
    };
    let omissions = if diagnostics.len() >= limits.max_diagnostics {
        vec![json!({"kind":"diagnostics","reason":"limit"})]
    } else {
        Vec::new()
    };
    let result = json!({
        "schema":"anvl-parse-result/1",
        "build_accepted":parsed.is_build_accepted(),
        "recovered":parsed.recovered(),
        "elements":elements,
        "diagnostics":diagnostics
    });
    let work = json!({
        "operations":elements.len(),
        "nodes":elements.iter().filter(|element| element["kind"] == "node").count(),
        "diagnostics":diagnostics.len(),
        "response_bytes":serde_json::to_vec(&result).map_or(0, |bytes| bytes.len())
    });
    Ok((
        result,
        completeness(status, "parse_finished", omissions),
        work,
    ))
}

fn analyze_output(
    document: &Document,
    limits: ServiceLimits,
) -> Result<(Value, Value, Value), QueryError> {
    let source = SourceText::new(document.text.as_bytes());
    let lexed = lex(&source, LexLimits::new(limits.max_source_bytes))
        .map_err(|_| QueryError::Internal("lex_failed"))?;
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            limits.max_operations,
            limits.max_nodes,
            limits.max_json_depth.max(1),
            TreeLimits::new(
                limits.max_source_bytes,
                limits.max_nodes.saturating_mul(4),
                limits.max_json_depth.max(1),
            ),
        ),
    )
    .map_err(|_| QueryError::Internal("parse_failed"))?;
    if !parsed.is_lexically_accepted()
        || !parsed.is_complete()
        || parsed.recovered()
        || !parsed.diagnostics().is_empty()
    {
        let (parse_result, parse_completeness, parse_work) = parse_output(document, limits)?;
        return Ok((
            json!({
                "schema":"anvl-analyze-result/1",
                "build_accepted":false,
                "semantic_facts":[],
                "holes":[],
                "diagnostics":parse_result["diagnostics"]
            }),
            parse_completeness,
            parse_work,
        ));
    }

    let module_path =
        declared_module_path(&parsed).ok_or(QueryError::Internal("module_identity_missing"))?;
    let inputs = [ModuleInput::new("pkg:service", &module_path, &parsed)];
    let resolved = resolve_graph_analysis(
        &inputs,
        ResolveLimits::new(
            1,
            limits.max_nodes,
            limits.max_nodes,
            limits.max_operations,
            limits.max_diagnostics,
            limits.max_source_bytes,
        ),
    )
    .map_err(|_| QueryError::Internal("resolve_failed"))?;
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(
            limits.max_json_depth.max(1),
            limits.max_operations,
            limits.max_nodes,
            limits.max_nodes,
            limits.max_diagnostics,
            limits.max_operations,
            limits.max_response_bytes,
        )
        .map_err(|_| QueryError::InvalidParams("invalid_analysis_limits"))?,
        CheckMode::Analysis,
        ConstConfig::core0(64).map_err(|_| QueryError::Internal("const_config_failed"))?,
        PatternConfig::core0(),
    )
    .map_err(|_| QueryError::Internal("type_check_failed"))?;

    let declarations = checked
        .declarations()
        .iter()
        .map(|declaration| {
            json!({
                "kind":"declaration",
                "symbol":declaration.symbol(),
                "canonical_type_hex":declaration.ty().and_then(|ty| ty.canonical_bytes(limits.max_json_depth).ok()).map(hex)
            })
        })
        .collect::<Vec<_>>();
    let expressions = checked
        .expressions()
        .iter()
        .map(|expression| {
            json!({
                "kind":"expression",
                "id":expression.id(),
                "canonical_type_hex":expression.ty().canonical_bytes(limits.max_json_depth).ok().map(hex),
                "effects":expression.effects().iter().map(|effect| effect.as_str()).collect::<Vec<_>>()
            })
        })
        .collect::<Vec<_>>();
    let holes = checked
        .holes()
        .iter()
        .map(|hole| {
            json!({
                "name":hole.name(),
                "expression":hole.expression(),
                "expected_type_hex":hole.expected().and_then(|ty| ty.canonical_bytes(limits.max_json_depth).ok()).map(hex),
                "complete":false
            })
        })
        .collect::<Vec<_>>();
    let mut diagnostics = resolved
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            json!({
                "code":diagnostic.code(),
                "severity":diagnostic.severity().as_str(),
                "phase":"resolver",
                "byte_start":diagnostic.span().start,
                "byte_end":diagnostic.span().end,
                "complete":true
            })
        })
        .collect::<Vec<_>>();
    diagnostics.extend(checked.diagnostics().iter().map(|diagnostic| {
        json!({
            "code":diagnostic.code(),
            "severity":"error",
            "phase":"type",
            "expression":diagnostic.expression(),
            "complete":diagnostic.complete(),
            "expected_type_hex":diagnostic.expected().and_then(|ty| ty.canonical_bytes(limits.max_json_depth).ok()).map(hex),
            "actual_type_hex":diagnostic.actual().and_then(|ty| ty.canonical_bytes(limits.max_json_depth).ok()).map(hex)
        })
    }));
    if diagnostics.len() > limits.max_diagnostics {
        diagnostics.truncate(limits.max_diagnostics);
    }
    let mut facts = declarations;
    facts.extend(expressions);
    let status = if holes.is_empty()
        && diagnostics
            .iter()
            .all(|diagnostic| diagnostic["complete"] == true)
    {
        "complete"
    } else {
        "approximate"
    };
    let metrics = checked.metrics();
    let result = json!({
        "schema":"anvl-analyze-result/1",
        "build_accepted":checked.is_build_accepted(),
        "semantic_facts":facts,
        "holes":holes,
        "diagnostics":diagnostics
    });
    let work = json!({
        "operations":metrics.operations,
        "nodes":checked.declarations().len().saturating_add(checked.expressions().len()),
        "diagnostics":diagnostics.len(),
        "response_bytes":serde_json::to_vec(&result).map_or(0, |bytes| bytes.len())
    });
    Ok((
        result,
        completeness(status, "analysis_finished", Vec::new()),
        work,
    ))
}

fn compile_document(
    document: &Document,
    limits: ServiceLimits,
    mode: CheckMode,
) -> Result<
    (
        anvl_syntax::Parsed,
        anvl_resolve::ResolvedGraph,
        CheckedGraph,
    ),
    QueryError,
> {
    let source = SourceText::new(document.text.as_bytes());
    let lexed = lex(&source, LexLimits::new(limits.max_source_bytes))
        .map_err(|_| QueryError::Internal("lex_failed"))?;
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            limits.max_operations,
            limits.max_nodes,
            limits.max_json_depth.max(1),
            TreeLimits::new(
                limits.max_source_bytes,
                limits.max_nodes.saturating_mul(4),
                limits.max_json_depth.max(1),
            ),
        ),
    )
    .map_err(|_| QueryError::Internal("parse_failed"))?;
    if !parsed.is_lexically_accepted() || !parsed.is_complete() || parsed.recovered() {
        return Err(QueryError::InvalidParams("complete_syntax_required"));
    }
    let module_path = declared_module_path(&parsed)
        .ok_or(QueryError::InvalidParams("module_identity_missing"))?;
    let inputs = [ModuleInput::new("pkg:service", &module_path, &parsed)];
    let resolve_limits = ResolveLimits::new(
        1,
        limits.max_nodes,
        limits.max_nodes,
        limits.max_operations,
        limits.max_diagnostics,
        limits.max_source_bytes,
    );
    let resolved = match mode {
        CheckMode::Build => resolve_graph(&inputs, resolve_limits),
        CheckMode::Analysis => resolve_graph_analysis(&inputs, resolve_limits),
    }
    .map_err(|_| QueryError::Internal("resolve_failed"))?;
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(
            limits.max_json_depth.max(1),
            limits.max_operations,
            limits.max_nodes,
            limits.max_nodes,
            limits.max_diagnostics,
            limits.max_operations,
            limits.max_response_bytes,
        )
        .map_err(|_| QueryError::InvalidParams("invalid_analysis_limits"))?,
        mode,
        ConstConfig::core0(64).map_err(|_| QueryError::Internal("const_config_failed"))?,
        PatternConfig::core0(),
    )
    .map_err(|_| QueryError::Internal("type_check_failed"))?;
    Ok((parsed, resolved, checked))
}

fn semantic_context() -> Result<HashContext, QueryError> {
    fn digest(domain: &str, value: &str) -> Result<DigestDescriptor, QueryError> {
        DigestDescriptor::parse(
            "anvl-digest/1",
            domain,
            "sha256",
            value
                .strip_prefix("sha256:")
                .ok_or(QueryError::Internal("invalid_authority_hash"))?,
        )
        .map_err(|_| QueryError::Internal("invalid_authority_hash"))
    }
    HashContext::new(
        EDITION,
        "anvl-semantic/1",
        digest("anvl-rule-set-v1", RULE_SET_HASH)?,
        digest(
            "anvl-semantic-configuration-v1",
            SEMANTIC_CONFIGURATION_HASH,
        )?,
    )
    .map_err(|_| QueryError::Internal("semantic_context_failed"))
}

fn semantic_limits(limits: ServiceLimits) -> Result<SemanticLimits, QueryError> {
    SemanticLimits::new(
        limits.max_nodes,
        limits.max_nodes,
        limits.max_operations,
        limits.max_response_bytes,
        limits.max_nodes,
        limits.max_operations,
        limits.max_nodes,
        limits.max_operations,
        limits.max_response_bytes,
        limits.max_response_bytes,
        limits.max_json_depth,
        limits.max_diagnostics,
        limits.max_nodes,
        limits.max_response_bytes,
    )
    .map_err(|_| QueryError::InvalidParams("invalid_semantic_limits"))
}

fn complete_build(
    document: &Document,
    snapshot: &SnapshotRef,
    limits: ServiceLimits,
) -> Result<(CheckedGraph, BuildGraph), QueryError> {
    let (parsed, resolved, checked) = compile_document(document, limits, CheckMode::Build)?;
    if !resolved.is_build_accepted() || !checked.is_build_accepted() {
        return Err(QueryError::InvalidParams("complete_build_required"));
    }
    let module_path =
        declared_module_path(&parsed).ok_or(QueryError::Internal("module_identity_missing"))?;
    let inputs = [ModuleInput::new("pkg:service", &module_path, &parsed)];
    let graph = materialize_checked_modules(
        &inputs,
        &resolved,
        &checked,
        semantic_context()?,
        semantic_limits(limits)?,
        64,
        snapshot.version,
    )
    .map_err(|_| QueryError::Internal("semantic_materialization_failed"))?;
    Ok((checked, graph))
}

fn provenance_value(origin: &ProvenanceOrigin) -> Value {
    match origin {
        ProvenanceOrigin::Source(source) => json!({
            "kind":"source",
            "document":source.document(),
            "document_version":source.document_version(),
            "byte_start":source.byte_start(),
            "byte_end":source.byte_end()
        }),
        ProvenanceOrigin::Derived {
            rule_id,
            operation,
            inputs,
        } => json!({
            "kind":"derived",
            "rule_id":rule_id,
            "operation":operation,
            "inputs":inputs.iter().map(|index| index.get()).collect::<Vec<_>>()
        }),
    }
}

fn slice_output(
    document: &Document,
    snapshot: &SnapshotRef,
    roots: &[String],
    policy: &str,
    limits: ServiceLimits,
) -> Result<(Value, Value, Value), QueryError> {
    let (_, graph) = complete_build(document, snapshot, limits)?;
    let mut symbols = BTreeSet::new();
    let mut subjects = BTreeSet::new();
    let mut node_hashes = BTreeSet::new();
    let mut omissions = Vec::new();
    for root in roots.iter().collect::<BTreeSet<_>>() {
        match graph.definition_projection(root, limits.max_nodes) {
            Ok(projection) => {
                symbols.extend(projection.symbols().into_iter().map(str::to_owned));
                subjects.extend(
                    projection
                        .subjects()
                        .iter()
                        .map(DigestDescriptor::qualified),
                );
                node_hashes.extend(
                    projection
                        .node_hashes()
                        .iter()
                        .map(DigestDescriptor::qualified),
                );
            }
            Err(anvl_semantic::SemanticError::LimitExceeded(_)) => omissions.push(json!({
                "kind":"root",
                "subject":root,
                "reason":"projection_limit"
            })),
            Err(_) => return Err(QueryError::InvalidParams("unknown_slice_root")),
        }
    }
    if !omissions.is_empty() && policy == "complete_only" {
        return Err(QueryError::InvalidParams("complete_slice_unavailable"));
    }
    let provenance = graph
        .provenance()
        .iter()
        .map(provenance_value)
        .collect::<Vec<_>>();
    let result = json!({
        "schema":"anvl-slice-result/1",
        "roots":roots,
        "symbols":symbols,
        "subjects":subjects,
        "node_hashes":node_hashes,
        "provenance":provenance,
        "minimality":"not_claimed"
    });
    let work = json!({
        "operations":graph.nodes().len().saturating_add(symbols.len()),
        "nodes":node_hashes.len(),
        "diagnostics":0,
        "response_bytes":serde_json::to_vec(&result).map_or(0, |bytes| bytes.len())
    });
    Ok((
        result,
        completeness(
            if omissions.is_empty() {
                "complete"
            } else {
                "budget_limited"
            },
            "semantic_projection_finished",
            omissions,
        ),
        work,
    ))
}

fn explain_output(
    document: &Document,
    subject: &str,
    limits: ServiceLimits,
) -> Result<(Value, Value, Value), QueryError> {
    let (rule, obligation, diagnostic, semantic) = if let Some(id) = subject.strip_prefix("rule:") {
        let rule = RULES
            .iter()
            .find(|rule| rule.id == id)
            .ok_or(QueryError::InvalidParams("unknown_explanation_subject"))?;
        let obligations = OBLIGATIONS
            .iter()
            .filter(|obligation| obligation.rule_id == id)
            .map(|obligation| {
                json!({
                    "id":obligation.id,
                    "rule_id":obligation.rule_id,
                    "kind":obligation.kind,
                    "milestone":obligation.milestone,
                    "expectation":obligation.expectation
                })
            })
            .collect::<Vec<_>>();
        (
            Some(json!({
                "id":rule.id,
                "domain":rule.domain,
                "section":rule.section,
                "requirement_markdown":rule.requirement_markdown,
                "source_path":rule.source_path,
                "source_line":rule.source_line
            })),
            Some(Value::Array(obligations)),
            None,
            None,
        )
    } else if let Some(id) = subject.strip_prefix("obligation:") {
        let item = OBLIGATIONS
            .iter()
            .find(|obligation| obligation.id == id)
            .ok_or(QueryError::InvalidParams("unknown_explanation_subject"))?;
        let rule = RULES
            .iter()
            .find(|rule| rule.id == item.rule_id)
            .ok_or(QueryError::Internal("obligation_rule_missing"))?;
        (
            Some(json!({"id":rule.id,"domain":rule.domain,"section":rule.section})),
            Some(json!([{
                "id":item.id,
                "rule_id":item.rule_id,
                "kind":item.kind,
                "milestone":item.milestone,
                "expectation":item.expectation
            }])),
            None,
            None,
        )
    } else if let Some(code) = subject.strip_prefix("diagnostic:") {
        let binding = DIAGNOSTICS
            .iter()
            .find(|diagnostic| diagnostic.code == code)
            .ok_or(QueryError::InvalidParams("unknown_explanation_subject"))?;
        let (analysis, _, _) = analyze_output(document, limits)?;
        let facts = analysis["diagnostics"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|fact| fact["code"] == code)
            .cloned()
            .collect::<Vec<_>>();
        (
            None,
            Some(Value::Array(Vec::new())),
            Some(json!({
                "code":binding.code,
                "category":binding.category,
                "summary":binding.summary,
                "observed_facts":facts
            })),
            None,
        )
    } else if let Some(symbol) = subject.strip_prefix("semantic:") {
        let snapshot = SnapshotRef {
            schema: "anvl-protocol-snapshot/1".to_owned(),
            document: "explanation:local".to_owned(),
            version: 1,
            content_hash: document.content_hash.clone(),
        };
        let (_, graph) = complete_build(document, &snapshot, limits)?;
        let identity = graph
            .subject(symbol)
            .ok_or(QueryError::InvalidParams("unknown_explanation_subject"))?;
        (
            None,
            Some(Value::Array(Vec::new())),
            None,
            Some(json!({"symbol":symbol,"subject":identity.qualified()})),
        )
    } else {
        return Err(QueryError::InvalidParams("unknown_explanation_subject"));
    };
    let result = json!({
        "schema":"anvl-explain-result/1",
        "subject":subject,
        "authority":{
            "rule_set_hash":RULE_SET_HASH,
            "semantic_configuration_hash":SEMANTIC_CONFIGURATION_HASH,
            "diagnostic_registry_hash":content_hash(DIAGNOSTIC_REGISTRY)
        },
        "rule":rule,
        "obligations":obligation,
        "diagnostic":diagnostic,
        "semantic":semantic,
        "invented_causes":false
    });
    let response_bytes = serde_json::to_vec(&result).map_or(0, |bytes| bytes.len());
    Ok((
        result,
        completeness("complete", "generated_authority_resolved", Vec::new()),
        json!({
            "operations":RULES.len().saturating_add(OBLIGATIONS.len()),
            "nodes":0,
            "diagnostics":diagnostic.as_ref().map_or(0, |_| 1),
            "response_bytes":response_bytes
        }),
    ))
}

fn expression_span(expression: &str) -> Option<(usize, usize)> {
    let mut parts = expression.rsplitn(3, ':');
    let end = parts.next()?.parse().ok()?;
    let start = parts.next()?.parse().ok()?;
    (start <= end).then_some((start, end))
}

fn literal_candidates(ty: &CanonicalType) -> Vec<String> {
    match ty {
        CanonicalType::Primitive(PrimitiveType::Unit) => vec!["()".to_owned()],
        CanonicalType::Primitive(PrimitiveType::Bool) => {
            vec!["false".to_owned(), "true".to_owned()]
        }
        CanonicalType::Primitive(
            primitive @ (PrimitiveType::I8
            | PrimitiveType::I16
            | PrimitiveType::I32
            | PrimitiveType::I64
            | PrimitiveType::I128
            | PrimitiveType::U8
            | PrimitiveType::U16
            | PrimitiveType::U32
            | PrimitiveType::U64
            | PrimitiveType::U128
            | PrimitiveType::Usize),
        ) => vec![format!("0_{}", primitive.as_str())],
        _ => Vec::new(),
    }
}

fn syntax_hole_anchor(
    parsed: &anvl_syntax::Parsed,
    document: &Document,
    start: usize,
    end: usize,
) -> Result<SourceAnchorV2, QueryError> {
    let mut matches = Vec::new();
    let mut pending = vec![(parsed.root(), Vec::<u64>::new())];
    while let Some((node, path)) = pending.pop() {
        let range = node.text_range();
        if range.start == start
            && range.end == end
            && node.kind() == NodeKind::Syntax(SyntaxKind::TypedHole)
        {
            matches.push((node.clone(), path.clone()));
        }
        let children = node.children().collect::<Vec<_>>();
        for (ordinal, child) in children.into_iter().enumerate().rev() {
            let mut child_path = path.clone();
            child_path.push(ordinal as u64);
            pending.push((child, child_path));
        }
    }
    let [(node, path)] = matches.as_slice() else {
        return Err(QueryError::InvalidParams("ambiguous_hole_anchor"));
    };
    let original = document
        .text
        .as_bytes()
        .get(start..end)
        .ok_or(QueryError::Internal("hole_span_invalid"))?;
    let start_bytes = (start as u64).to_be_bytes();
    let end_bytes = (end as u64).to_be_bytes();
    let path_text = path
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(".");
    let node_id = framed_hash(
        "anvl-syntax-anchor-v2",
        &[
            document.content_hash.as_bytes(),
            b"typed_hole",
            path_text.as_bytes(),
            &start_bytes,
            &end_bytes,
            original,
        ],
    );
    Ok(SourceAnchorV2 {
        kind: "syntax".to_owned(),
        node_id,
        node_kind: node_kind_name(node.kind()).to_owned(),
        node_content_hash: content_hash(original),
        ordinal_path: path.clone(),
        byte_start: start as u64,
        byte_end: end as u64,
        original_hash: content_hash(original),
        provenance_document: None,
        provenance_version: None,
    })
}

fn hole_complete_output(
    document: &Document,
    snapshot: &SnapshotRef,
    cursor: Option<u64>,
    subject: Option<&str>,
    limits: ServiceLimits,
) -> Result<(Value, Value, Value), QueryError> {
    let (parsed, _, checked) = compile_document(document, limits, CheckMode::Analysis)?;
    let mut matches = checked
        .holes()
        .iter()
        .filter_map(|hole| {
            let (start, end) = expression_span(hole.expression())?;
            let cursor_matches = cursor.is_some_and(|cursor| {
                usize::try_from(cursor)
                    .ok()
                    .is_some_and(|cursor| start <= cursor && cursor < end)
            });
            let subject_matches = subject.is_some_and(|subject| {
                subject.strip_prefix("hole:").unwrap_or(subject) == hole.name()
            });
            (cursor_matches || subject_matches).then_some((hole, start, end))
        })
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err(QueryError::InvalidParams(if matches.is_empty() {
            "unknown_hole"
        } else {
            "ambiguous_hole"
        }));
    }
    let (hole, start, end) = matches.remove(0);
    let expected = hole
        .expected()
        .ok_or(QueryError::InvalidParams("hole_type_unknown"))?;
    let mut replacements = literal_candidates(expected);
    replacements.extend(
        checked
            .constants()
            .iter()
            .filter(|constant| constant.ty() == Some(expected))
            .map(|constant| {
                constant
                    .symbol()
                    .rsplit("::")
                    .next()
                    .unwrap_or(constant.symbol())
                    .to_owned()
            }),
    );
    replacements.sort();
    replacements.dedup();
    replacements.truncate(limits.max_edits.min(16));
    let anchor = syntax_hole_anchor(&parsed, document, start, end)?;
    let mut candidates = Vec::new();
    for replacement in replacements {
        let mut candidate = document.text.clone();
        candidate.replace_range(start..end, &replacement);
        if candidate.len() > limits.max_source_bytes {
            continue;
        }
        let candidate_document = Document {
            version: document.version,
            content_hash: content_hash(candidate.as_bytes()),
            text: candidate,
            generation: document.generation,
            quarantined: false,
        };
        let accepted = compile_document(&candidate_document, limits, CheckMode::Build).is_ok_and(
            |(_, resolved, checked)| resolved.is_build_accepted() && checked.is_build_accepted(),
        );
        if accepted {
            candidates.push(json!({
                "replacement_utf8":replacement,
                "candidate_content_hash":candidate_document.content_hash,
                "build_accepted":true,
                "authority":"none",
                "ordering":"canonical_utf8"
            }));
        }
    }
    let result = json!({
        "schema":"anvl-hole-complete-result/2",
        "snapshot":snapshot,
        "hole":{
            "name":hole.name(),
            "expression":hole.expression(),
            "expected_type_hex":expected.canonical_bytes(limits.max_json_depth).ok().map(hex),
            "anchor":anchor
        },
        "ambiguity":"explicit_unranked_frontier",
        "valid_next_syntactic_categories":["expression"],
        "candidates":candidates,
        "candidate_limit":limits.max_edits.min(16),
        "ranking_authority":false
    });
    let response_bytes = serde_json::to_vec(&result).map_or(0, |bytes| bytes.len());
    Ok((
        result,
        completeness(
            "complete",
            "checked_candidate_frontier_finished",
            Vec::new(),
        ),
        json!({
            "operations":checked.metrics().operations,
            "nodes":checked.expressions().len(),
            "diagnostics":checked.diagnostics().len(),
            "response_bytes":response_bytes
        }),
    ))
}

fn framed_hash(domain: &str, fields: &[&[u8]]) -> String {
    let mut transcript = Vec::new();
    transcript.extend_from_slice(&(domain.len() as u64).to_be_bytes());
    transcript.extend_from_slice(domain.as_bytes());
    for field in fields {
        transcript.extend_from_slice(&(field.len() as u64).to_be_bytes());
        transcript.extend_from_slice(field);
    }
    content_hash(&transcript)
}

fn valid_authority_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && !matches!(byte, b'"' | b'\\'))
}

fn hash_strings(domain: &str, values: &[String]) -> String {
    let fields = values.iter().map(String::as_bytes).collect::<Vec<_>>();
    framed_hash(domain, &fields)
}

fn context_identity(context: &ProtocolContext) -> String {
    framed_hash(
        "anvl-protocol-context-v1",
        &[
            context.schema.as_bytes(),
            context.protocol_version.as_bytes(),
            context.profile.as_bytes(),
            context.specification_graph_hash.as_bytes(),
            context.rule_set_hash.as_bytes(),
            context.semantic_configuration_hash.as_bytes(),
            context.diagnostic_registry_hash.as_bytes(),
            context.schema_set_hash.as_bytes(),
            context.edition.as_bytes(),
        ],
    )
}

fn limits_identity(limits: ServiceLimits) -> String {
    let values = [
        limits.max_header_bytes,
        limits.max_message_bytes,
        limits.max_json_depth,
        limits.max_json_items,
        limits.max_documents,
        limits.max_source_bytes,
        limits.max_edits,
        limits.max_response_bytes,
        limits.max_operations,
        limits.max_nodes,
        limits.max_diagnostics,
        limits.max_retained_cancellations,
        limits.max_applied_transactions,
    ]
    .map(|value| (value as u64).to_be_bytes());
    let fields = values.iter().map(<[u8; 8]>::as_slice).collect::<Vec<_>>();
    framed_hash("anvl-service-limits-v2", &fields)
}

fn snapshot_identity(snapshot: &TransactionSnapshot) -> String {
    let version = snapshot.version.to_be_bytes();
    let length = snapshot.byte_length.to_be_bytes();
    let generation = snapshot.generation.to_be_bytes();
    framed_hash(
        "anvl-transaction-snapshot-v2",
        &[
            snapshot.schema.as_bytes(),
            snapshot.document.as_bytes(),
            &version,
            snapshot.content_hash.as_bytes(),
            &length,
            &generation,
            snapshot.state.as_bytes(),
        ],
    )
}

fn anchor_identity(anchor: &SourceAnchorV2) -> String {
    let start = anchor.byte_start.to_be_bytes();
    let end = anchor.byte_end.to_be_bytes();
    let path = anchor
        .ordinal_path
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(".");
    let provenance_document = anchor.provenance_document.as_ref().map_or_else(
        || vec![0],
        |value| [vec![1], value.as_bytes().to_vec()].concat(),
    );
    let provenance_version = anchor.provenance_version.map_or_else(
        || vec![0],
        |value| [vec![1], value.to_be_bytes().to_vec()].concat(),
    );
    framed_hash(
        "anvl-source-anchor-v2",
        &[
            anchor.kind.as_bytes(),
            anchor.node_id.as_bytes(),
            anchor.node_kind.as_bytes(),
            anchor.node_content_hash.as_bytes(),
            path.as_bytes(),
            &start,
            &end,
            anchor.original_hash.as_bytes(),
            &provenance_document,
            &provenance_version,
        ],
    )
}

fn edit_identity(edit: &SourceEditV2) -> String {
    framed_hash(
        "anvl-source-edit-v2",
        &[
            edit.operation.as_bytes(),
            anchor_identity(&edit.anchor).as_bytes(),
            edit.replacement_utf8.as_bytes(),
        ],
    )
}

fn payload_identity(payload: &SourceEditPayloadV2) -> String {
    let version = payload.base_version.to_be_bytes();
    let generation = payload.base_generation.to_be_bytes();
    let length = payload.base_byte_length.to_be_bytes();
    let edits = payload.edits.iter().map(edit_identity).collect::<Vec<_>>();
    let edits_id = hash_strings("anvl-source-edit-sequence-v2", &edits);
    framed_hash(
        "anvl-source-edit-payload-v2",
        &[
            payload.schema.as_bytes(),
            payload.document.as_bytes(),
            &version,
            &generation,
            payload.base_content_hash.as_bytes(),
            &length,
            edits_id.as_bytes(),
        ],
    )
}

fn requirement_identity(requirement: &CapabilityRequirement) -> String {
    let actions = hash_strings("anvl-capability-actions-v1", &requirement.actions);
    let transitive = hash_strings("anvl-capability-transitive-v1", &requirement.transitive);
    framed_hash(
        "anvl-capability-requirement-v1",
        &[
            requirement.schema.as_bytes(),
            requirement.source.as_bytes(),
            requirement.resource.as_bytes(),
            actions.as_bytes(),
            requirement.scope.as_bytes(),
            requirement.policy.as_bytes(),
            transitive.as_bytes(),
        ],
    )
}

fn proposal_identity(proposal: &TransactionProposalV2) -> String {
    let bases = proposal
        .bases
        .iter()
        .map(snapshot_identity)
        .collect::<Vec<_>>();
    let requirements = proposal
        .declared_requirements
        .iter()
        .map(|requirement| requirement.id.clone())
        .collect::<Vec<_>>();
    let bases_id = hash_strings("anvl-transaction-bases-v2", &bases);
    let requirements_id = hash_strings("anvl-transaction-requirements-v2", &requirements);
    let impact_id = hash_strings("anvl-transaction-impact-v2", &proposal.claimed_impact);
    framed_hash(
        "anvl-transaction-proposal-v3",
        &[
            proposal.schema.as_bytes(),
            proposal.proposer.as_bytes(),
            proposal.intent.as_bytes(),
            context_identity(&proposal.context).as_bytes(),
            bases_id.as_bytes(),
            limits_identity(proposal.limits).as_bytes(),
            proposal.payload.id.as_bytes(),
            requirements_id.as_bytes(),
            impact_id.as_bytes(),
            proposal.rollback.strategy.as_bytes(),
            proposal.rollback.preimage_hash.as_bytes(),
        ],
    )
}

fn delta_identity(delta: &CapabilityDeltaV2) -> String {
    let requirements = delta
        .requirements
        .iter()
        .map(|requirement| requirement.id.clone())
        .collect::<Vec<_>>();
    framed_hash(
        "anvl-capability-delta-v2",
        &[
            delta.schema.as_bytes(),
            hash_strings("anvl-capability-before-v2", &delta.before).as_bytes(),
            hash_strings("anvl-capability-after-v2", &delta.after).as_bytes(),
            hash_strings("anvl-capability-added-v2", &delta.added).as_bytes(),
            hash_strings("anvl-capability-removed-v2", &delta.removed).as_bytes(),
            hash_strings("anvl-capability-requirements-v2", &requirements).as_bytes(),
        ],
    )
}

fn validation_identity(validation: &ValidationReceiptV2) -> String {
    framed_hash(
        "anvl-transaction-validation-v2",
        &[
            validation.schema.as_bytes(),
            validation.proposal.as_bytes(),
            validation.validator.as_bytes(),
            validation.authority_context_hash.as_bytes(),
            validation.status.as_bytes(),
            &[u8::from(validation.complete)],
            snapshot_identity(&validation.base).as_bytes(),
            snapshot_identity(&validation.candidate).as_bytes(),
            hash_strings("anvl-interface-before-v2", &validation.interface_before).as_bytes(),
            hash_strings("anvl-interface-after-v2", &validation.interface_after).as_bytes(),
            validation.capability_delta.id.as_bytes(),
            hash_strings("anvl-validation-obligations-v2", &validation.obligations).as_bytes(),
            hash_strings("anvl-validation-evidence-v2", &validation.evidence).as_bytes(),
        ],
    )
}

pub fn approval_grant_id(approval: &ApprovalGrantV2) -> String {
    let from = approval.valid_from_generation.to_be_bytes();
    let through = approval.valid_through_generation.to_be_bytes();
    let depth = approval.attenuation_depth.to_be_bytes();
    let epoch = approval.revocation_epoch.to_be_bytes();
    let parent = approval.parent.as_ref().map_or_else(
        || vec![0],
        |value| [vec![1], value.as_bytes().to_vec()].concat(),
    );
    framed_hash(
        "anvl-transaction-approval-v2",
        &[
            approval.schema.as_bytes(),
            approval.proposal.as_bytes(),
            approval.validation.as_bytes(),
            approval.capability_delta.as_bytes(),
            approval.issuer.as_bytes(),
            approval.approver.as_bytes(),
            approval.subject.as_bytes(),
            approval.audience.as_bytes(),
            approval.resource.as_bytes(),
            hash_strings("anvl-approval-actions-v2", &approval.actions).as_bytes(),
            approval.scope.as_bytes(),
            approval.policy.as_bytes(),
            &from,
            &through,
            &parent,
            &depth,
            &epoch,
        ],
    )
}

fn application_identity(application: &ApplicationReceiptV2) -> String {
    framed_hash(
        "anvl-transaction-application-v2",
        &[
            application.schema.as_bytes(),
            application.proposal.as_bytes(),
            application.validation.as_bytes(),
            application.approval.as_bytes(),
            snapshot_identity(&application.pre).as_bytes(),
            snapshot_identity(&application.post).as_bytes(),
            application.rollback_preimage_hash.as_bytes(),
            application.outcome.as_bytes(),
            application.replay_evidence.as_bytes(),
        ],
    )
}

fn transaction_snapshot(document_id: &str, document: &Document) -> TransactionSnapshot {
    TransactionSnapshot {
        schema: "anvl-protocol-snapshot/1".to_owned(),
        document: document_id.to_owned(),
        version: document.version,
        content_hash: document.content_hash.clone(),
        byte_length: document.text.len() as u64,
        generation: document.generation,
        state: if document.quarantined {
            "quarantined".to_owned()
        } else {
            "operational".to_owned()
        },
    }
}

fn capability_requirement(resource: &str, action: &str) -> CapabilityRequirement {
    let mut requirement = CapabilityRequirement {
        schema: "anvl-capability-requirement/1".to_owned(),
        id: String::new(),
        source: "compiler:verified-change".to_owned(),
        resource: resource.to_owned(),
        actions: vec![action.to_owned()],
        scope: "exact-document-generation".to_owned(),
        policy: "owner-approval-required".to_owned(),
        transitive: Vec::new(),
    };
    requirement.id = requirement_identity(&requirement);
    requirement
}

fn semantic_anchor(
    document: &Document,
    snapshot: &SnapshotRef,
    start: usize,
    end: usize,
    limits: ServiceLimits,
) -> Result<SourceAnchorV2, QueryError> {
    let (_, graph) = complete_build(document, snapshot, limits)?;
    let mut matches = Vec::new();
    for node in graph.nodes() {
        let Some(ProvenanceOrigin::Source(origin)) =
            graph.provenance().get(node.provenance().get())
        else {
            continue;
        };
        if origin.document_version() == snapshot.version
            && origin.byte_start() == start
            && origin.byte_end() == end
        {
            matches.push((node, origin));
        }
    }
    let [(node, origin)] = matches.as_slice() else {
        return Err(QueryError::InvalidParams(if matches.is_empty() {
            "semantic_anchor_missing"
        } else {
            "semantic_anchor_ambiguous"
        }));
    };
    let original = document
        .text
        .as_bytes()
        .get(start..end)
        .ok_or(QueryError::InvalidParams("invalid_edit_range"))?;
    let start_bytes = (start as u64).to_be_bytes();
    let end_bytes = (end as u64).to_be_bytes();
    let content = node.content_hash().qualified();
    let node_id = framed_hash(
        "anvl-semantic-anchor-node-v2",
        &[
            document.content_hash.as_bytes(),
            content.as_bytes(),
            &start_bytes,
            &end_bytes,
        ],
    );
    Ok(SourceAnchorV2 {
        kind: "semantic".to_owned(),
        node_id,
        node_kind: node.kind().as_str().to_owned(),
        node_content_hash: content,
        ordinal_path: Vec::new(),
        byte_start: start as u64,
        byte_end: end as u64,
        original_hash: content_hash(original),
        provenance_document: Some(origin.document().to_owned()),
        provenance_version: Some(origin.document_version()),
    })
}

fn checked_anchor(
    kind: &str,
    document: &Document,
    snapshot: &SnapshotRef,
    start: usize,
    end: usize,
    limits: ServiceLimits,
) -> Result<SourceAnchorV2, QueryError> {
    match kind {
        "semantic" => semantic_anchor(document, snapshot, start, end, limits),
        "syntax" => {
            let (parsed, _, _) = compile_document(document, limits, CheckMode::Analysis)?;
            syntax_hole_anchor(&parsed, document, start, end)
        }
        _ => Err(QueryError::InvalidParams("unsupported_anchor_kind")),
    }
}

fn canonical_strings(values: &[String]) -> bool {
    values
        .windows(2)
        .all(|pair| pair[0].as_bytes() < pair[1].as_bytes())
}

fn validate_requirement(requirement: &CapabilityRequirement) -> bool {
    requirement.schema == "anvl-capability-requirement/1"
        && valid_hash(&requirement.id)
        && requirement.id == requirement_identity(requirement)
        && requirement.source == "compiler:verified-change"
        && valid_document_identity(&requirement.resource)
        && !requirement.actions.is_empty()
        && canonical_strings(&requirement.actions)
        && requirement.actions.iter().all(|action| {
            matches!(
                action.as_str(),
                "document:write"
                    | "program:effect:alloc"
                    | "program:effect:io"
                    | "program:effect:panic"
            )
        })
        && requirement.scope == "exact-document-generation"
        && requirement.policy == "owner-approval-required"
        && requirement.transitive.is_empty()
}

fn validate_proposal_v2(proposal: &TransactionProposalV2) -> Result<(), QueryError> {
    if proposal.schema != "anvl-transaction-proposal/3"
        || !valid_hash(&proposal.id)
        || proposal.id != proposal_identity(proposal)
        || !valid_authority_name(&proposal.proposer)
        || proposal.intent.is_empty()
        || proposal.intent.len() > 512
        || proposal.context != current_context()
        || proposal.bases.len() != 1
        || proposal.limits.validate().is_err()
        || proposal.payload.schema != "anvl-source-edit-payload/2"
        || !valid_hash(&proposal.payload.id)
        || proposal.payload.id != payload_identity(&proposal.payload)
        || proposal.payload.edits.is_empty()
        || proposal.payload.edits.len() > proposal.limits.max_edits
        || proposal.declared_requirements.is_empty()
        || !proposal
            .declared_requirements
            .iter()
            .all(validate_requirement)
        || !canonical_strings(
            &proposal
                .declared_requirements
                .iter()
                .map(|requirement| requirement.id.clone())
                .collect::<Vec<_>>(),
        )
        || !canonical_strings(&proposal.claimed_impact)
        || proposal.rollback.strategy != "validated_inverse_transaction"
        || !valid_hash(&proposal.rollback.preimage_hash)
    {
        return Err(QueryError::InvalidParams("invalid_transaction_identity"));
    }
    let base = &proposal.bases[0];
    if base.schema != "anvl-protocol-snapshot/1"
        || !valid_document_identity(&base.document)
        || !valid_hash(&base.content_hash)
        || base.byte_length > proposal.limits.max_source_bytes as u64
        || base.generation == 0
        || base.state != "operational"
        || proposal.payload.document != base.document
        || proposal.payload.base_version != base.version
        || proposal.payload.base_generation != base.generation
        || proposal.payload.base_content_hash != base.content_hash
        || proposal.payload.base_byte_length != base.byte_length
        || proposal.rollback.preimage_hash != base.content_hash
    {
        return Err(QueryError::InvalidParams("invalid_transaction_base"));
    }
    let mut previous_end = 0_u64;
    for (index, edit) in proposal.payload.edits.iter().enumerate() {
        let anchor = &edit.anchor;
        if edit.operation != "replace_node"
            || !matches!(anchor.kind.as_str(), "semantic" | "syntax")
            || !valid_hash(&anchor.node_id)
            || anchor.node_kind.is_empty()
            || anchor.node_content_hash.is_empty()
            || anchor.byte_start >= anchor.byte_end
            || anchor.byte_end > base.byte_length
            || (index > 0 && anchor.byte_start < previous_end)
            || !valid_hash(&anchor.original_hash)
            || edit.replacement_utf8.len() > proposal.limits.max_source_bytes
            || (anchor.kind == "semantic"
                && (anchor
                    .provenance_document
                    .as_deref()
                    .is_none_or(str::is_empty)
                    || anchor.provenance_version != Some(base.version)
                    || !anchor.ordinal_path.is_empty()))
            || (anchor.kind == "syntax"
                && (anchor.node_kind != "typed_hole"
                    || anchor.provenance_document.is_some()
                    || anchor.provenance_version.is_some()))
        {
            return Err(QueryError::InvalidParams("invalid_source_edits"));
        }
        previous_end = anchor.byte_end;
    }
    Ok(())
}

fn candidate_source(
    document: &Document,
    snapshot: &SnapshotRef,
    proposal: &TransactionProposalV2,
    limits: ServiceLimits,
) -> Result<String, QueryError> {
    validate_proposal_v2(proposal)?;
    let base = &proposal.bases[0];
    if base.document != snapshot.document
        || base.version != document.version
        || base.content_hash != document.content_hash
        || base.byte_length != document.text.len() as u64
        || base.generation != document.generation
        || proposal.payload.document != snapshot.document
    {
        return Err(QueryError::ContentModified("stale_transaction_base"));
    }
    for edit in &proposal.payload.edits {
        let start = usize::try_from(edit.anchor.byte_start)
            .map_err(|_| QueryError::InvalidParams("invalid_edit_range"))?;
        let end = usize::try_from(edit.anchor.byte_end)
            .map_err(|_| QueryError::InvalidParams("invalid_edit_range"))?;
        if !document.text.is_char_boundary(start) || !document.text.is_char_boundary(end) {
            return Err(QueryError::InvalidParams("invalid_edit_boundary"));
        }
        let current = document
            .text
            .as_bytes()
            .get(start..end)
            .ok_or(QueryError::InvalidParams("invalid_edit_range"))?;
        if content_hash(current) != edit.anchor.original_hash {
            return Err(QueryError::ContentModified("stale_anchor_bytes"));
        }
        let expected = checked_anchor(&edit.anchor.kind, document, snapshot, start, end, limits)?;
        if expected != edit.anchor {
            return Err(QueryError::ContentModified("stale_semantic_anchor"));
        }
    }
    let mut candidate = document.text.clone();
    for edit in proposal.payload.edits.iter().rev() {
        let start = usize::try_from(edit.anchor.byte_start)
            .map_err(|_| QueryError::InvalidParams("invalid_edit_range"))?;
        let end = usize::try_from(edit.anchor.byte_end)
            .map_err(|_| QueryError::InvalidParams("invalid_edit_range"))?;
        candidate.replace_range(start..end, &edit.replacement_utf8);
    }
    if candidate.len() > limits.max_source_bytes
        || !SourceText::new(candidate.as_bytes()).is_accepted()
    {
        return Err(QueryError::InvalidParams("candidate_source_rejected"));
    }
    Ok(candidate)
}

fn checked_interface(checked: &CheckedGraph, limits: ServiceLimits) -> Vec<String> {
    let mut interface = checked
        .declarations()
        .iter()
        .map(|declaration| {
            format!(
                "{}:{}",
                declaration.symbol(),
                declaration
                    .ty()
                    .and_then(|ty| ty.canonical_bytes(limits.max_json_depth).ok())
                    .map(hex)
                    .unwrap_or_default()
            )
        })
        .collect::<Vec<_>>();
    interface.sort();
    interface.dedup();
    interface
}

fn checked_effects(checked: &CheckedGraph) -> Vec<String> {
    checked
        .expressions()
        .iter()
        .flat_map(|expression| expression.effects())
        .map(|effect| format!("program:effect:{}", effect.as_str()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn transaction_validation(
    document_id: &str,
    document: &Document,
    snapshot: &SnapshotRef,
    proposal: &TransactionProposalV2,
    limits: ServiceLimits,
) -> Result<(Document, ValidationReceiptV2), QueryError> {
    let candidate_text = candidate_source(document, snapshot, proposal, limits)?;
    let next_version = document
        .version
        .checked_add(1)
        .ok_or(QueryError::InvalidParams("document_version_overflow"))?;
    let next_generation = document
        .generation
        .checked_add(1)
        .ok_or(QueryError::InvalidParams("document_generation_overflow"))?;
    let candidate = Document {
        version: next_version,
        content_hash: content_hash(candidate_text.as_bytes()),
        text: candidate_text,
        generation: next_generation,
        quarantined: false,
    };
    let (_, _, before_checked) = compile_document(document, limits, CheckMode::Analysis)?;
    let candidate_snapshot = SnapshotRef {
        schema: "anvl-protocol-snapshot/1".to_owned(),
        document: document_id.to_owned(),
        version: candidate.version,
        content_hash: candidate.content_hash.clone(),
    };
    let mut obligations = Vec::new();
    let (before, after, interface_before, interface_after) =
        match complete_build(&candidate, &candidate_snapshot, limits) {
            Ok((checked, _)) => (
                checked_effects(&before_checked),
                checked_effects(&checked),
                checked_interface(&before_checked, limits),
                checked_interface(&checked, limits),
            ),
            Err(error) => {
                // Comparing the base to an empty candidate would report every effect removed.
                obligations.push(format!("candidate:{}", query_error_code(error)));
                obligations.push("comparison:unavailable".to_owned());
                Default::default()
            }
        };
    let before_set = before.iter().cloned().collect::<BTreeSet<_>>();
    let after_set = after.iter().cloned().collect::<BTreeSet<_>>();
    let added = after_set
        .difference(&before_set)
        .cloned()
        .collect::<Vec<_>>();
    let removed = before_set
        .difference(&after_set)
        .cloned()
        .collect::<Vec<_>>();
    let mut required_actions = vec!["document:write".to_owned()];
    required_actions.extend(added.iter().cloned());
    required_actions.sort();
    required_actions.dedup();
    let mut requirements = required_actions
        .iter()
        .map(|action| capability_requirement(document_id, action))
        .collect::<Vec<_>>();
    requirements.sort_by(|left, right| left.id.cmp(&right.id));
    let mut declared_actions = proposal
        .declared_requirements
        .iter()
        .flat_map(|requirement| requirement.actions.iter().cloned())
        .collect::<Vec<_>>();
    declared_actions.sort();
    declared_actions.dedup();
    if obligations.is_empty() && declared_actions != required_actions {
        obligations.push("capability:declaration_mismatch".to_owned());
    }
    obligations.sort();
    obligations.dedup();
    let mut delta = CapabilityDeltaV2 {
        schema: "anvl-capability-delta/2".to_owned(),
        id: String::new(),
        before,
        after,
        added,
        removed,
        requirements,
    };
    delta.id = delta_identity(&delta);
    let mut evidence = vec![
        context_identity(&proposal.context),
        candidate.content_hash.clone(),
        delta.id.clone(),
        hash_strings("anvl-interface-before-v2", &interface_before),
        hash_strings("anvl-interface-after-v2", &interface_after),
    ];
    evidence.sort();
    evidence.dedup();
    let mut validation = ValidationReceiptV2 {
        schema: "anvl-transaction-validation-receipt/2".to_owned(),
        id: String::new(),
        proposal: proposal.id.clone(),
        validator: "anvl-service:complete-compiler".to_owned(),
        authority_context_hash: context_identity(&proposal.context),
        status: if obligations.is_empty() {
            "accepted"
        } else {
            "rejected"
        }
        .to_owned(),
        complete: true,
        base: transaction_snapshot(document_id, document),
        candidate: transaction_snapshot(document_id, &candidate),
        interface_before,
        interface_after,
        capability_delta: delta,
        obligations,
        evidence,
    };
    validation.id = validation_identity(&validation);
    Ok((candidate, validation))
}

fn validate_validation_v2(validation: &ValidationReceiptV2) -> bool {
    validation.schema == "anvl-transaction-validation-receipt/2"
        && valid_hash(&validation.id)
        && validation.id == validation_identity(validation)
        && validation.validator == "anvl-service:complete-compiler"
        && valid_hash(&validation.authority_context_hash)
        && matches!(validation.status.as_str(), "accepted" | "rejected")
        && validation.complete
        && validation.capability_delta.schema == "anvl-capability-delta/2"
        && validation.capability_delta.id == delta_identity(&validation.capability_delta)
        && canonical_strings(&validation.interface_before)
        && canonical_strings(&validation.interface_after)
        && canonical_strings(&validation.capability_delta.before)
        && canonical_strings(&validation.capability_delta.after)
        && canonical_strings(&validation.capability_delta.added)
        && canonical_strings(&validation.capability_delta.removed)
        && canonical_strings(&validation.obligations)
        && canonical_strings(&validation.evidence)
        && validation
            .capability_delta
            .requirements
            .iter()
            .all(validate_requirement)
}

fn required_approval_actions(validation: &ValidationReceiptV2) -> Vec<String> {
    validation
        .capability_delta
        .requirements
        .iter()
        .flat_map(|requirement| requirement.actions.iter().cloned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn approval_scope_valid(
    document: &Document,
    proposal: &TransactionProposalV2,
    validation: &ValidationReceiptV2,
    approval: &ApprovalGrantV2,
) -> bool {
    approval.schema == "anvl-transaction-approval-grant/2"
        && valid_hash(&approval.id)
        && approval.id == approval_grant_id(approval)
        && approval.proposal == proposal.id
        && approval.validation == validation.id
        && approval.capability_delta == validation.capability_delta.id
        && valid_authority_name(&approval.issuer)
        && valid_authority_name(&approval.approver)
        && approval.subject == proposal.proposer
        && valid_authority_name(&approval.audience)
        && approval.resource == proposal.bases[0].document
        && approval.actions == required_approval_actions(validation)
        && canonical_strings(&approval.actions)
        && approval.scope == proposal.id
        && approval.policy == "owner-approved"
        && approval.valid_from_generation <= document.generation
        && document.generation <= approval.valid_through_generation
        && approval.parent.is_none()
        && approval.attenuation_depth == 0
}

#[allow(clippy::too_many_arguments)]
fn approval_authorized(
    authority: &HostAuthority,
    document: &Document,
    snapshot: &SnapshotRef,
    proposal: &TransactionProposalV2,
    validation: &ValidationReceiptV2,
    approval: &ApprovalGrantV2,
    revocations: &[CapabilityRevocation],
    current_revocation_epoch: u64,
) -> Result<(), QueryError> {
    validate_proposal_v2(proposal)?;
    if !validate_validation_v2(validation)
        || validation.status != "accepted"
        || validation.proposal != proposal.id
        || validation.base != transaction_snapshot(&snapshot.document, document)
    {
        return Err(QueryError::InvalidParams("invalid_transaction_validation"));
    }
    if !approval_scope_valid(document, proposal, validation, approval)
        || approval.issuer != authority.issuer
        || approval.approver != authority.owner
        || approval.audience != authority.audience
        || current_revocation_epoch != authority.revocation_epoch
        || approval.revocation_epoch != current_revocation_epoch
    {
        return Err(QueryError::InvalidParams("approval_scope_mismatch"));
    }
    for revocation in revocations {
        if revocation.schema != "anvl-capability-revocation/1"
            || !valid_hash(&revocation.id)
            || !valid_hash(&revocation.grant)
            || !valid_hash(&revocation.lineage)
            || !valid_authority_name(&revocation.issuer)
            || revocation.reason.is_empty()
        {
            return Err(QueryError::InvalidParams("invalid_revocation_record"));
        }
        if revocation.grant == approval.id
            && revocation.issuer == authority.issuer
            && revocation.generation <= document.generation
        {
            return Err(QueryError::InvalidParams("approval_revoked"));
        }
    }
    Ok(())
}

fn replay_evidence(
    proposal: &TransactionProposalV2,
    validation: &ValidationReceiptV2,
    approval: &ApprovalGrantV2,
    pre: &TransactionSnapshot,
    post: &TransactionSnapshot,
) -> String {
    framed_hash(
        "anvl-transaction-replay-v2",
        &[
            proposal.id.as_bytes(),
            validation.id.as_bytes(),
            approval.id.as_bytes(),
            snapshot_identity(pre).as_bytes(),
            snapshot_identity(post).as_bytes(),
        ],
    )
}

fn cost_output(
    document: &Document,
    limits: ServiceLimits,
) -> Result<(Value, Value, Value), QueryError> {
    let (parse_result, parse_completeness, parse_work) = parse_output(document, limits)?;
    let (analyze_result, analyze_completeness, analyze_work) = analyze_output(document, limits)?;
    let status = if parse_completeness["status"] == "complete"
        && analyze_completeness["status"] == "complete"
    {
        "complete"
    } else if parse_completeness["status"] == "budget_limited"
        || analyze_completeness["status"] == "budget_limited"
    {
        "budget_limited"
    } else {
        "approximate"
    };
    let result = json!({
        "schema":"anvl-cost-result/1",
        "source_bytes":document.text.len(),
        "syntax_elements":parse_result["elements"].as_array().map_or(0, Vec::len),
        "semantic_facts":analyze_result["semantic_facts"].as_array().map_or(0, Vec::len),
        "diagnostics":analyze_result["diagnostics"].as_array().map_or(0, Vec::len),
        "parse_work":parse_work,
        "analysis_work":analyze_work
    });
    let work = json!({
        "operations":parse_work["operations"].as_u64().unwrap_or(0).saturating_add(analyze_work["operations"].as_u64().unwrap_or(0)),
        "nodes":parse_work["nodes"].as_u64().unwrap_or(0).saturating_add(analyze_work["nodes"].as_u64().unwrap_or(0)),
        "diagnostics":analyze_work["diagnostics"],
        "response_bytes":serde_json::to_vec(&result).map_or(0, |bytes| bytes.len())
    });
    Ok((
        result,
        completeness(status, "cost_finished", Vec::new()),
        work,
    ))
}

fn node_kind_name(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Syntax(kind) => kind.as_str(),
        NodeKind::Error => "error",
    }
}

fn declared_module_path(parsed: &anvl_syntax::Parsed) -> Option<String> {
    let declaration = parsed
        .root()
        .children()
        .find(|node| node.kind() == NodeKind::Syntax(SyntaxKind::ModuleDecl))?;
    let path = declaration
        .children()
        .find(|node| node.kind() == NodeKind::Syntax(SyntaxKind::Path))?;
    let mut segments = Vec::new();
    let mut stack = vec![SyntaxElement::Node(path)];
    while let Some(element) = stack.pop() {
        match element {
            SyntaxElement::Node(node) => {
                let children = node.children_with_tokens().collect::<Vec<_>>();
                stack.extend(children.into_iter().rev());
            }
            SyntaxElement::Token(token)
                if token.leaf_kind() == LeafKind::Token(TokenKind::Identifier) =>
            {
                segments.push(token.text().to_owned());
            }
            SyntaxElement::Token(_) => {}
        }
    }
    (!segments.is_empty()).then(|| segments.join("::"))
}

fn leaf_kind_name(kind: LeafKind) -> &'static str {
    match kind {
        LeafKind::Token(kind) => kind.as_str(),
        LeafKind::Trivia(kind) => kind.as_str(),
        LeafKind::Missing(kind) => kind.as_str(),
        LeafKind::Skipped(kind) => kind.as_str(),
    }
}

fn hex(bytes: Vec<u8>) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len().saturating_mul(2));
    for byte in bytes {
        result.push(DIGITS[usize::from(byte >> 4)] as char);
        result.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    result
}
