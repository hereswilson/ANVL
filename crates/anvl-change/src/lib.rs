#![forbid(unsafe_code)]
// Returning late-failure evidence must not require allocating an error box.
#![allow(clippy::result_large_err)]

//! Compiler-private M1C-003 verified-change kernel.

use std::{
    error::Error,
    fmt,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_runtime::{
    BinaryOperator, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraph,
    ExecutableGraphBuilder, ExecutableNodeFacts, IntegerWidth, Interpreter, MachineInput,
    MachineLimits, Outcome, RuntimeValue, SemanticOp,
};
use anvl_semantic::{
    AccessTransition, DigestDescriptor, HashContext, SemanticLimits, ValueCategory,
    materialize_checked_modules,
};
use anvl_spec::{EDITION, RULE_SET_HASH, SEMANTIC_CONFIGURATION_HASH, SyntaxKind, TokenKind};
use anvl_syntax::{
    IntegerSuffix, LeafKind, LexLimits, NodeKind, NormalizedValue, ParseLimits, SourceText,
    SyntaxElement, SyntaxNode, TreeLimits, lex, parse,
};
use anvl_type::{
    CanonicalType, CheckMode, ConstConfig, Effect, PatternConfig, PrimitiveType, TypeLimits,
    check_modules,
};
use sha2::{Digest, Sha256};

const MAX_SOURCE_BYTES: usize = 64 * 1024;
const MAX_CONTEXT_BYTES: usize = 96 * 1024;
const MAX_RECORD_BYTES: usize = 128 * 1024;
const VALIDATION_BUDGET_LIMIT: u64 = 100_000;
const REQUIRED_CAPABILITY: &str = "workspace.write:task.anvl";
const RECORD_MAGIC: &[u8; 8] = b"ANVLCAP0";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeMode {
    TextPatch,
    SemanticCapsule,
}

impl ChangeMode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::TextPatch => "text_patch",
            Self::SemanticCapsule => "semantic_capsule",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeClass {
    DiagnosticRepair,
    SemanticsPreservingRefactor,
    TypedHole,
}

impl ChangeClass {
    const fn as_str(self) -> &'static str {
        match self {
            Self::DiagnosticRepair => "diagnostic_repair",
            Self::SemanticsPreservingRefactor => "semantics_preserving_refactor",
            Self::TypedHole => "typed_hole",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ArtifactId([u8; 32]);

impl ArtifactId {
    pub fn to_hex(self) -> String {
        let mut output = String::with_capacity(64);
        for byte in self.0 {
            use fmt::Write as _;
            write!(&mut output, "{byte:02x}").expect("writing to a String cannot fail");
        }
        output
    }
}

impl fmt::Display for ArtifactId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "sha256:{}", self.to_hex())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChangeTask {
    id: Box<str>,
    class: ChangeClass,
    expected_value: u8,
    hash: ArtifactId,
}

impl ChangeTask {
    pub fn new(id: &str, class: ChangeClass, expected_value: u8) -> Result<Self, ChangeError> {
        validate_name(id)?;
        let hash = artifact_hash(
            "anvl-change-task/0",
            &[id.as_bytes(), class.as_str().as_bytes(), &[expected_value]],
        );
        Ok(Self {
            id: id.into(),
            class,
            expected_value,
            hash,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn class(&self) -> ChangeClass {
        self.class
    }

    pub const fn expected_value(&self) -> u8 {
        self.expected_value
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Proposal {
    mode: ChangeMode,
    task_id: Box<str>,
    task_hash: ArtifactId,
    class: ChangeClass,
    workspace_version: u64,
    base_hash: ArtifactId,
    candidate: Box<[u8]>,
    candidate_hash: ArtifactId,
    proposer: Box<str>,
    validation_budget_limit: u64,
    declared_effects: Box<[Box<str>]>,
    declared_capabilities: Box<[Box<str>]>,
    asserted_subject: Option<Box<str>>,
    id: ArtifactId,
}

impl Proposal {
    pub const fn id(&self) -> ArtifactId {
        self.id
    }

    pub const fn mode(&self) -> ChangeMode {
        self.mode
    }

    pub fn candidate(&self) -> &[u8] {
        &self.candidate
    }

    pub fn proposer(&self) -> &str {
        &self.proposer
    }

    pub fn declared_capabilities(&self) -> Vec<&str> {
        self.declared_capabilities
            .iter()
            .map(AsRef::as_ref)
            .collect()
    }

    pub fn encode_private(&self) -> Vec<u8> {
        encode_record(
            1,
            &[
                ("mode", self.mode.as_str().as_bytes().to_vec()),
                ("task_id", self.task_id.as_bytes().to_vec()),
                ("task_hash", self.task_hash.0.to_vec()),
                ("class", self.class.as_str().as_bytes().to_vec()),
                (
                    "workspace_version",
                    self.workspace_version.to_be_bytes().to_vec(),
                ),
                ("base_hash", self.base_hash.0.to_vec()),
                ("candidate", self.candidate.to_vec()),
                ("candidate_hash", self.candidate_hash.0.to_vec()),
                ("proposer", self.proposer.as_bytes().to_vec()),
                (
                    "validation_budget_limit",
                    self.validation_budget_limit.to_be_bytes().to_vec(),
                ),
                ("declared_effects", framed_names(&self.declared_effects)),
                (
                    "declared_capabilities",
                    framed_names(&self.declared_capabilities),
                ),
                (
                    "asserted_subject",
                    self.asserted_subject
                        .as_deref()
                        .unwrap_or("")
                        .as_bytes()
                        .to_vec(),
                ),
            ],
        )
    }

    pub fn decode_private(bytes: &[u8]) -> Result<Self, ChangeError> {
        let fields = decode_record(
            bytes,
            1,
            &[
                "mode",
                "task_id",
                "task_hash",
                "class",
                "workspace_version",
                "base_hash",
                "candidate",
                "candidate_hash",
                "proposer",
                "validation_budget_limit",
                "declared_effects",
                "declared_capabilities",
                "asserted_subject",
            ],
        )?;
        let mode = parse_mode(fields[0])?;
        let task_id = parse_name(fields[1])?;
        let task_hash = parse_artifact(fields[2])?;
        let class = parse_class(fields[3])?;
        let workspace_version = parse_u64(fields[4])?;
        let base_hash = parse_artifact(fields[5])?;
        check_source_size(fields[6])?;
        let candidate: Box<[u8]> = fields[6].into();
        let candidate_hash = parse_artifact(fields[7])?;
        if source_hash(&candidate) != candidate_hash {
            return Err(ChangeError::InvalidRecord);
        }
        let proposer = parse_name(fields[8])?;
        let validation_budget_limit = parse_u64(fields[9])?;
        if validation_budget_limit != VALIDATION_BUDGET_LIMIT {
            return Err(ChangeError::InvalidRecord);
        }
        let declared_effects = decode_names(fields[10])?;
        if declared_effects
            .iter()
            .any(|effect| !matches!(effect.as_ref(), "alloc" | "io" | "panic"))
        {
            return Err(ChangeError::InvalidRecord);
        }
        let declared_capabilities = decode_names(fields[11])?;
        let asserted_subject = if fields[12].is_empty() {
            None
        } else {
            Some(parse_text(fields[12], 256)?.into())
        };
        let id = proposal_identity(
            &task_id,
            task_hash,
            class,
            mode,
            workspace_version,
            base_hash,
            candidate_hash,
            &candidate,
            &proposer,
            validation_budget_limit,
            &declared_effects,
            &declared_capabilities,
            asserted_subject.as_deref(),
        );
        Ok(Self {
            mode,
            task_id,
            task_hash,
            class,
            workspace_version,
            base_hash,
            candidate,
            candidate_hash,
            proposer,
            validation_budget_limit,
            declared_effects,
            declared_capabilities,
            asserted_subject,
            id,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationReceipt {
    proposal_id: ArtifactId,
    task_hash: ArtifactId,
    complete: bool,
    accepted: bool,
    reason: Box<str>,
    observed_value: Option<u8>,
    context_hash: Option<ArtifactId>,
    context: Box<[u8]>,
    context_bytes: usize,
    semantic_nodes: u64,
    runtime_transitions: u64,
    budget: u64,
    required_capabilities: Box<[Box<str>]>,
    id: ArtifactId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapabilityRequirement {
    capability: Box<str>,
    parent: Option<Box<str>>,
    cause: Box<str>,
}

impl CapabilityRequirement {
    pub fn capability(&self) -> &str {
        &self.capability
    }

    pub fn parent(&self) -> Option<&str> {
        self.parent.as_deref()
    }

    pub fn cause(&self) -> &str {
        &self.cause
    }
}

impl ValidationReceipt {
    pub const fn id(&self) -> ArtifactId {
        self.id
    }

    pub const fn proposal_id(&self) -> ArtifactId {
        self.proposal_id
    }

    pub const fn complete(&self) -> bool {
        self.complete
    }

    pub const fn accepted(&self) -> bool {
        self.accepted
    }

    pub fn reason(&self) -> &str {
        &self.reason
    }

    pub const fn observed_value(&self) -> Option<u8> {
        self.observed_value
    }

    pub const fn context_bytes(&self) -> usize {
        self.context_bytes
    }

    pub const fn context_hash(&self) -> Option<ArtifactId> {
        self.context_hash
    }

    pub fn context(&self) -> &[u8] {
        &self.context
    }

    pub const fn semantic_nodes(&self) -> u64 {
        self.semantic_nodes
    }

    pub const fn runtime_transitions(&self) -> u64 {
        self.runtime_transitions
    }

    pub fn capability_requirements(&self) -> Vec<CapabilityRequirement> {
        self.required_capabilities
            .iter()
            .map(|capability| CapabilityRequirement {
                capability: capability.clone(),
                parent: None,
                cause: "create_only_output_generation".into(),
            })
            .collect()
    }

    pub fn encode_private(&self) -> Vec<u8> {
        encode_record(
            2,
            &[
                ("proposal_id", self.proposal_id.0.to_vec()),
                ("task_hash", self.task_hash.0.to_vec()),
                ("complete", vec![u8::from(self.complete)]),
                ("accepted", vec![u8::from(self.accepted)]),
                ("reason", self.reason.as_bytes().to_vec()),
                (
                    "observed_value",
                    self.observed_value.into_iter().collect::<Vec<_>>(),
                ),
                (
                    "context_hash",
                    self.context_hash
                        .map_or_else(Vec::new, |hash| hash.0.to_vec()),
                ),
                ("context", self.context.to_vec()),
                (
                    "context_bytes",
                    (self.context_bytes as u64).to_be_bytes().to_vec(),
                ),
                ("semantic_nodes", self.semantic_nodes.to_be_bytes().to_vec()),
                (
                    "runtime_transitions",
                    self.runtime_transitions.to_be_bytes().to_vec(),
                ),
                ("budget", self.budget.to_be_bytes().to_vec()),
                (
                    "required_capabilities",
                    framed_names(&self.required_capabilities),
                ),
            ],
        )
    }

    pub fn decode_private(bytes: &[u8]) -> Result<Self, ChangeError> {
        let fields = decode_record(
            bytes,
            2,
            &[
                "proposal_id",
                "task_hash",
                "complete",
                "accepted",
                "reason",
                "observed_value",
                "context_hash",
                "context",
                "context_bytes",
                "semantic_nodes",
                "runtime_transitions",
                "budget",
                "required_capabilities",
            ],
        )?;
        let proposal_id = parse_artifact(fields[0])?;
        let task_hash = parse_artifact(fields[1])?;
        let complete = parse_bool(fields[2])?;
        let accepted = parse_bool(fields[3])?;
        let reason = parse_text(fields[4], 128)?;
        if !is_validation_reason(reason)
            || accepted != (complete && reason == "accepted")
            || (!complete && reason != "budget_exhausted")
        {
            return Err(ChangeError::InvalidRecord);
        }
        let observed_value = match fields[5] {
            [] => None,
            [value] => Some(*value),
            _ => return Err(ChangeError::InvalidRecord),
        };
        let context_hash = match fields[6] {
            [] => None,
            bytes => Some(parse_artifact(bytes)?),
        };
        if fields[7].len() > MAX_CONTEXT_BYTES {
            return Err(ChangeError::InvalidRecord);
        }
        let context: Box<[u8]> = fields[7].into();
        let context_bytes =
            usize::try_from(parse_u64(fields[8])?).map_err(|_| ChangeError::InvalidRecord)?;
        if context.len() != context_bytes
            || context_hash
                != (!context.is_empty())
                    .then(|| artifact_hash("anvl-change-validation-context/0", &[context.as_ref()]))
        {
            return Err(ChangeError::InvalidRecord);
        }
        let semantic_nodes = parse_u64(fields[9])?;
        let runtime_transitions = parse_u64(fields[10])?;
        let budget = parse_u64(fields[11])?;
        let required_capabilities = decode_names(fields[12])?;
        let id = validation_identity(
            proposal_id,
            task_hash,
            complete,
            accepted,
            reason,
            observed_value,
            context_hash,
            context_bytes,
            semantic_nodes,
            runtime_transitions,
            budget,
            &required_capabilities,
        );
        Ok(Self {
            proposal_id,
            task_hash,
            complete,
            accepted,
            reason: reason.into(),
            observed_value,
            context_hash,
            context,
            context_bytes,
            semantic_nodes,
            runtime_transitions,
            budget,
            required_capabilities,
            id,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApprovalGrant {
    proposal_id: ArtifactId,
    validation_id: ArtifactId,
    approver: Box<str>,
    capabilities: Box<[Box<str>]>,
    revoked: bool,
    id: ArtifactId,
}

impl ApprovalGrant {
    pub const fn id(&self) -> ArtifactId {
        self.id
    }

    pub fn approver(&self) -> &str {
        &self.approver
    }

    pub fn encode_private(&self) -> Vec<u8> {
        encode_record(
            3,
            &[
                ("proposal_id", self.proposal_id.0.to_vec()),
                ("validation_id", self.validation_id.0.to_vec()),
                ("approver", self.approver.as_bytes().to_vec()),
                ("capabilities", framed_names(&self.capabilities)),
                ("revoked", vec![u8::from(self.revoked)]),
            ],
        )
    }

    pub fn decode_private(bytes: &[u8]) -> Result<Self, ChangeError> {
        let fields = decode_record(
            bytes,
            3,
            &[
                "proposal_id",
                "validation_id",
                "approver",
                "capabilities",
                "revoked",
            ],
        )?;
        let proposal_id = parse_artifact(fields[0])?;
        let validation_id = parse_artifact(fields[1])?;
        let approver = parse_name(fields[2])?;
        let capabilities = decode_names(fields[3])?;
        let revoked = parse_bool(fields[4])?;
        let id = approval_identity(
            proposal_id,
            validation_id,
            &approver,
            &capabilities,
            revoked,
        );
        Ok(Self {
            proposal_id,
            validation_id,
            approver,
            capabilities,
            revoked,
            id,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApplicationReceipt {
    proposal_id: ArtifactId,
    validation_id: ArtifactId,
    approval_id: ArtifactId,
    output_hash: ArtifactId,
    complete: bool,
    id: ArtifactId,
}

impl ApplicationReceipt {
    pub const fn id(&self) -> ArtifactId {
        self.id
    }

    pub const fn complete(&self) -> bool {
        self.complete
    }

    pub fn encode_private(&self) -> Vec<u8> {
        encode_record(
            4,
            &[
                ("proposal_id", self.proposal_id.0.to_vec()),
                ("validation_id", self.validation_id.0.to_vec()),
                ("approval_id", self.approval_id.0.to_vec()),
                ("output_hash", self.output_hash.0.to_vec()),
                ("complete", vec![u8::from(self.complete)]),
            ],
        )
    }

    pub fn decode_private(bytes: &[u8]) -> Result<Self, ChangeError> {
        let fields = decode_record(
            bytes,
            4,
            &[
                "proposal_id",
                "validation_id",
                "approval_id",
                "output_hash",
                "complete",
            ],
        )?;
        let proposal_id = parse_artifact(fields[0])?;
        let validation_id = parse_artifact(fields[1])?;
        let approval_id = parse_artifact(fields[2])?;
        let output_hash = parse_artifact(fields[3])?;
        let complete = parse_bool(fields[4])?;
        if !complete {
            return Err(ChangeError::InvalidRecord);
        }
        let id = application_identity(
            proposal_id,
            validation_id,
            approval_id,
            output_hash,
            complete,
        );
        Ok(Self {
            proposal_id,
            validation_id,
            approval_id,
            output_hash,
            complete,
            id,
        })
    }
}

#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // Preserve the existing observation on allocation failure.
pub enum ChangeError {
    PostExecution {
        observation: anvl_runtime::SemanticObservation,
        reason: anvl_runtime::OutputValidationError,
    },
    Admission(anvl_semantic::AdmissionError),
    ExecutableAdmission(anvl_ssa::LoweringError),
    ExecutionInput(anvl_runtime::TypedInputError),
    InvalidName,
    SourceTooLarge,
    StageMismatch,
    IncompleteValidation,
    RejectedValidation,
    SelfApproval,
    CapabilityDenied,
    OutputExists,
    Io,
    ReplayMismatch,
    InvalidRecord,
}

impl fmt::Display for ChangeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PostExecution { reason, .. } => write!(
                formatter,
                "post-execution output validation failed: {reason:?}"
            ),
            _ => write!(formatter, "{self:?}"),
        }
    }
}

impl Error for ChangeError {}

/// Explicit admission entry point; legacy callers are migrated separately.
#[allow(clippy::too_many_arguments)]
pub fn propose_with_admission<'capability>(
    task: &ChangeTask,
    mode: ChangeMode,
    workspace_version: u64,
    base: &[u8],
    candidate: &[u8],
    proposer: &str,
    declared_capabilities: impl IntoIterator<Item = &'capability str>,
    budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<Proposal, ChangeError> {
    propose_using(
        task,
        mode,
        workspace_version,
        base,
        candidate,
        proposer,
        declared_capabilities,
        |bytes| compile_source_admitted(bytes, budget),
    )
}

pub fn propose<'capability>(
    task: &ChangeTask,
    mode: ChangeMode,
    workspace_version: u64,
    base: &[u8],
    candidate: &[u8],
    proposer: &str,
    declared_capabilities: impl IntoIterator<Item = &'capability str>,
) -> Result<Proposal, ChangeError> {
    propose_using(
        task,
        mode,
        workspace_version,
        base,
        candidate,
        proposer,
        declared_capabilities,
        compile_source,
    )
}

#[allow(clippy::too_many_arguments)]
fn propose_using<'capability>(
    task: &ChangeTask,
    mode: ChangeMode,
    workspace_version: u64,
    base: &[u8],
    candidate: &[u8],
    proposer: &str,
    declared_capabilities: impl IntoIterator<Item = &'capability str>,
    compile: impl FnOnce(&[u8]) -> Result<CompiledSource, ChangeError>,
) -> Result<Proposal, ChangeError> {
    validate_name(proposer)?;
    check_source_size(base)?;
    check_source_size(candidate)?;
    let capabilities = normalized_names(declared_capabilities)?;
    let compiled = source_or_rejection(compile(candidate))?;
    let declared_effects: Box<[Box<str>]> = compiled.as_ref().map_or_else(
        || Vec::new().into_boxed_slice(),
        |compiled| compiled.effects.clone(),
    );
    let asserted_subject = if mode == ChangeMode::SemanticCapsule {
        compiled.map(|compiled| compiled.subject)
    } else {
        None
    };
    let base_hash = source_hash(base);
    let candidate_hash = source_hash(candidate);
    let id = proposal_identity(
        &task.id,
        task.hash,
        task.class,
        mode,
        workspace_version,
        base_hash,
        candidate_hash,
        candidate,
        proposer,
        VALIDATION_BUDGET_LIMIT,
        &declared_effects,
        &capabilities,
        asserted_subject.as_deref(),
    );
    Ok(Proposal {
        mode,
        task_id: task.id.clone(),
        task_hash: task.hash,
        class: task.class,
        workspace_version,
        base_hash,
        candidate: candidate.into(),
        candidate_hash,
        proposer: proposer.into(),
        validation_budget_limit: VALIDATION_BUDGET_LIMIT,
        declared_effects,
        declared_capabilities: capabilities,
        asserted_subject,
        id,
    })
}

pub fn validate_with_admission(
    task: &ChangeTask,
    current_workspace_version: u64,
    base: &[u8],
    proposal: &Proposal,
    budget: u64,
    admission: &mut anvl_semantic::AdmissionBudget,
) -> Result<ValidationReceipt, ChangeError> {
    validate_using(
        task,
        current_workspace_version,
        base,
        proposal,
        budget,
        &mut |bytes| compile_source_admitted(bytes, admission),
    )
}

pub fn replay_with_admission(
    task: &ChangeTask,
    base: &[u8],
    proposal: &Proposal,
    validation: &ValidationReceipt,
    approval: &ApprovalGrant,
    application: &ApplicationReceipt,
    admission: &mut anvl_semantic::AdmissionBudget,
) -> Result<u8, ChangeError> {
    replay_using(
        task,
        base,
        proposal,
        validation,
        approval,
        application,
        &mut |bytes| compile_source_admitted(bytes, admission),
    )
}

pub fn validate(
    task: &ChangeTask,
    current_workspace_version: u64,
    base: &[u8],
    proposal: &Proposal,
    budget: u64,
) -> Result<ValidationReceipt, ChangeError> {
    validate_using(
        task,
        current_workspace_version,
        base,
        proposal,
        budget,
        &mut compile_source,
    )
}

fn validate_using(
    task: &ChangeTask,
    current_workspace_version: u64,
    base: &[u8],
    proposal: &Proposal,
    budget: u64,
    compile: &mut impl FnMut(&[u8]) -> Result<CompiledSource, ChangeError>,
) -> Result<ValidationReceipt, ChangeError> {
    if budget > proposal.validation_budget_limit {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "budget_exceeds_proposal",
            None,
            None,
            0,
            budget,
        ));
    }
    let required_work = base
        .len()
        .checked_add(proposal.candidate.len())
        .and_then(|value| value.checked_add(256))
        .ok_or(ChangeError::SourceTooLarge)? as u64;
    if budget < required_work {
        return Ok(validation_receipt(
            task,
            proposal,
            false,
            false,
            "budget_exhausted",
            None,
            None,
            0,
            budget,
        ));
    }
    if task.id.as_ref() != proposal.task_id.as_ref()
        || task.hash != proposal.task_hash
        || task.class != proposal.class
    {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "task_mismatch",
            None,
            None,
            0,
            budget,
        ));
    }
    if current_workspace_version != proposal.workspace_version {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "stale_workspace_version",
            None,
            None,
            0,
            budget,
        ));
    }
    if source_hash(base) != proposal.base_hash
        || source_hash(&proposal.candidate) != proposal.candidate_hash
    {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "stale_or_substituted_source",
            None,
            None,
            0,
            budget,
        ));
    }
    if proposal.declared_capabilities.as_ref() != [Box::<str>::from(REQUIRED_CAPABILITY)] {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "capability_declaration_mismatch",
            None,
            None,
            0,
            budget,
        ));
    }
    let base_result = source_or_rejection(compile(base))?;
    let base_has_hole = source_has_typed_hole(base);
    let class_valid = match task.class {
        ChangeClass::DiagnosticRepair => base_result.is_none() && !base_has_hole,
        ChangeClass::SemanticsPreservingRefactor => base_result
            .as_ref()
            .is_some_and(|compiled| compiled.value == task.expected_value),
        ChangeClass::TypedHole => base_result.is_none() && base_has_hole,
    };
    if !class_valid {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "change_class_precondition_failed",
            None,
            None,
            0,
            budget,
        ));
    }
    let Some(compiled) = source_or_rejection(compile(&proposal.candidate))? else {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "candidate_rejected",
            None,
            None,
            0,
            budget,
        ));
    };
    if compiled.effects != proposal.declared_effects {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "effect_declaration_mismatch",
            Some(compiled.value),
            None,
            0,
            budget,
        ));
    }
    if compiled.value != task.expected_value {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "task_oracle_failed",
            Some(compiled.value),
            None,
            0,
            budget,
        ));
    }
    if proposal.mode == ChangeMode::SemanticCapsule
        && proposal.asserted_subject.as_deref() != Some(compiled.subject.as_ref())
    {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "semantic_subject_mismatch",
            Some(compiled.value),
            None,
            0,
            budget,
        ));
    }
    let mut context = proposal.candidate.to_vec();
    if proposal.mode == ChangeMode::SemanticCapsule {
        context.extend_from_slice(b"\n--- anvl semantic definition closure ---\n");
        context.extend_from_slice(&compiled.context);
    }
    if context.len() > MAX_CONTEXT_BYTES {
        return Ok(validation_receipt(
            task,
            proposal,
            true,
            false,
            "context_limit",
            Some(compiled.value),
            None,
            0,
            budget,
        ));
    }
    let context_hash = Some(artifact_hash(
        "anvl-change-validation-context/0",
        &[&context],
    ));
    let context_bytes = context.len();
    Ok(validation_receipt_with_metrics(
        task,
        proposal,
        true,
        true,
        "accepted",
        Some(compiled.value),
        context_hash,
        context_bytes,
        budget,
        compiled.semantic_nodes,
        compiled.runtime_transitions,
        context.into_boxed_slice(),
    ))
}

pub fn approve<'capability>(
    proposal: &Proposal,
    validation: &ValidationReceipt,
    approver: &str,
    capabilities: impl IntoIterator<Item = &'capability str>,
) -> Result<ApprovalGrant, ChangeError> {
    validate_name(approver)?;
    if validation.proposal_id != proposal.id {
        return Err(ChangeError::StageMismatch);
    }
    if !validation.complete {
        return Err(ChangeError::IncompleteValidation);
    }
    if !validation.accepted {
        return Err(ChangeError::RejectedValidation);
    }
    if proposal.proposer.as_ref() == approver {
        return Err(ChangeError::SelfApproval);
    }
    let capabilities = normalized_names(capabilities)?;
    if capabilities != validation.required_capabilities {
        return Err(ChangeError::CapabilityDenied);
    }
    let id = approval_identity(proposal.id, validation.id, approver, &capabilities, false);
    Ok(ApprovalGrant {
        proposal_id: proposal.id,
        validation_id: validation.id,
        approver: approver.into(),
        capabilities,
        revoked: false,
        id,
    })
}

pub fn revoke(mut approval: ApprovalGrant) -> ApprovalGrant {
    approval.revoked = true;
    approval.id = approval_identity(
        approval.proposal_id,
        approval.validation_id,
        &approval.approver,
        &approval.capabilities,
        true,
    );
    approval
}

pub fn apply(
    base: &[u8],
    proposal: &Proposal,
    validation: &ValidationReceipt,
    approval: &ApprovalGrant,
    output: &Path,
) -> Result<ApplicationReceipt, ChangeError> {
    if validation.proposal_id != proposal.id
        || approval.proposal_id != proposal.id
        || approval.validation_id != validation.id
        || approval.revoked
        || source_hash(base) != proposal.base_hash
        || source_hash(&proposal.candidate) != proposal.candidate_hash
    {
        return Err(ChangeError::StageMismatch);
    }
    if !validation.complete {
        return Err(ChangeError::IncompleteValidation);
    }
    if !validation.accepted {
        return Err(ChangeError::RejectedValidation);
    }
    if approval.capabilities != validation.required_capabilities {
        return Err(ChangeError::CapabilityDenied);
    }
    if output.try_exists().map_err(|_| ChangeError::Io)? {
        return Err(ChangeError::OutputExists);
    }
    publish_create_only(output, &proposal.candidate)?;
    let output_hash = source_hash(&proposal.candidate);
    let id = application_identity(proposal.id, validation.id, approval.id, output_hash, true);
    Ok(ApplicationReceipt {
        proposal_id: proposal.id,
        validation_id: validation.id,
        approval_id: approval.id,
        output_hash,
        complete: true,
        id,
    })
}

pub fn replay(
    task: &ChangeTask,
    base: &[u8],
    proposal: &Proposal,
    validation: &ValidationReceipt,
    approval: &ApprovalGrant,
    application: &ApplicationReceipt,
) -> Result<u8, ChangeError> {
    replay_using(
        task,
        base,
        proposal,
        validation,
        approval,
        application,
        &mut compile_source,
    )
}

fn replay_using(
    task: &ChangeTask,
    base: &[u8],
    proposal: &Proposal,
    validation: &ValidationReceipt,
    approval: &ApprovalGrant,
    application: &ApplicationReceipt,
    compile: &mut impl FnMut(&[u8]) -> Result<CompiledSource, ChangeError>,
) -> Result<u8, ChangeError> {
    let reproduced = validate_using(
        task,
        proposal.workspace_version,
        base,
        proposal,
        validation.budget,
        compile,
    )?;
    if reproduced.id != validation.id
        || approval.proposal_id != proposal.id
        || approval.validation_id != validation.id
        || application.proposal_id != proposal.id
        || application.validation_id != validation.id
        || application.approval_id != approval.id
        || application.output_hash != proposal.candidate_hash
        || !application.complete
    {
        return Err(ChangeError::ReplayMismatch);
    }
    let reproduced_approval = approve(
        proposal,
        validation,
        &approval.approver,
        approval.capabilities.iter().map(AsRef::as_ref),
    )?;
    if reproduced_approval.id != approval.id {
        return Err(ChangeError::ReplayMismatch);
    }
    let compiled =
        source_or_rejection(compile(&proposal.candidate))?.ok_or(ChangeError::ReplayMismatch)?;
    if compiled.value != task.expected_value {
        return Err(ChangeError::ReplayMismatch);
    }
    Ok(compiled.value)
}

#[allow(clippy::too_many_arguments)]
fn validation_receipt(
    task: &ChangeTask,
    proposal: &Proposal,
    complete: bool,
    accepted: bool,
    reason: &str,
    observed_value: Option<u8>,
    context_hash: Option<ArtifactId>,
    context_bytes: usize,
    budget: u64,
) -> ValidationReceipt {
    validation_receipt_with_metrics(
        task,
        proposal,
        complete,
        accepted,
        reason,
        observed_value,
        context_hash,
        context_bytes,
        budget,
        0,
        0,
        Box::new([]),
    )
}

#[allow(clippy::too_many_arguments)]
fn validation_receipt_with_metrics(
    task: &ChangeTask,
    proposal: &Proposal,
    complete: bool,
    accepted: bool,
    reason: &str,
    observed_value: Option<u8>,
    context_hash: Option<ArtifactId>,
    context_bytes: usize,
    budget: u64,
    semantic_nodes: u64,
    runtime_transitions: u64,
    context: Box<[u8]>,
) -> ValidationReceipt {
    let required_capabilities = vec![Box::<str>::from(REQUIRED_CAPABILITY)].into_boxed_slice();
    let id = validation_identity(
        proposal.id,
        task.hash,
        complete,
        accepted,
        reason,
        observed_value,
        context_hash,
        context_bytes,
        semantic_nodes,
        runtime_transitions,
        budget,
        &required_capabilities,
    );
    ValidationReceipt {
        proposal_id: proposal.id,
        task_hash: task.hash,
        complete,
        accepted,
        reason: reason.into(),
        observed_value,
        context_hash,
        context,
        context_bytes,
        semantic_nodes,
        runtime_transitions,
        budget,
        required_capabilities,
        id,
    }
}

fn check_source_size(source: &[u8]) -> Result<(), ChangeError> {
    if source.len() > MAX_SOURCE_BYTES {
        Err(ChangeError::SourceTooLarge)
    } else {
        Ok(())
    }
}

fn source_has_typed_hole(bytes: &[u8]) -> bool {
    let source = SourceText::new(bytes.to_vec());
    let Ok(lexical) = lex(&source, LexLimits::new(MAX_SOURCE_BYTES)) else {
        return false;
    };
    let Ok(parsed) = parse(
        &source,
        &lexical,
        ParseLimits::new(
            100_000,
            100_000,
            256,
            TreeLimits::new(MAX_SOURCE_BYTES, 100_000, 256),
        ),
    ) else {
        return false;
    };
    let mut pending = vec![parsed.root()];
    while let Some(node) = pending.pop() {
        if node.kind() == NodeKind::Syntax(SyntaxKind::TypedHole) {
            return true;
        }
        pending.extend(node.children());
    }
    false
}

fn validate_name(name: &str) -> Result<(), ChangeError> {
    if name.is_empty()
        || name.len() > 128
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:".contains(&byte))
    {
        Err(ChangeError::InvalidName)
    } else {
        Ok(())
    }
}

fn normalized_names<'name>(
    names: impl IntoIterator<Item = &'name str>,
) -> Result<Box<[Box<str>]>, ChangeError> {
    let mut names = names
        .into_iter()
        .map(|name| {
            validate_name(name)?;
            Ok(Box::<str>::from(name))
        })
        .collect::<Result<Vec<_>, ChangeError>>()?;
    names.sort();
    names.dedup();
    Ok(names.into_boxed_slice())
}

fn framed_names(names: &[Box<str>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(names.len() as u64).to_be_bytes());
    for name in names {
        bytes.extend_from_slice(&(name.len() as u64).to_be_bytes());
        bytes.extend_from_slice(name.as_bytes());
    }
    bytes
}

fn source_hash(source: &[u8]) -> ArtifactId {
    artifact_hash("anvl-change-source/0", &[source])
}

fn artifact_hash(domain: &str, fields: &[&[u8]]) -> ArtifactId {
    let mut hasher = Sha256::new();
    hasher.update((domain.len() as u64).to_be_bytes());
    hasher.update(domain.as_bytes());
    hasher.update((fields.len() as u64).to_be_bytes());
    for field in fields {
        hasher.update((field.len() as u64).to_be_bytes());
        hasher.update(field);
    }
    ArtifactId(hasher.finalize().into())
}

#[allow(clippy::too_many_arguments)]
fn proposal_identity(
    task_id: &str,
    task_hash: ArtifactId,
    class: ChangeClass,
    mode: ChangeMode,
    workspace_version: u64,
    base_hash: ArtifactId,
    candidate_hash: ArtifactId,
    candidate: &[u8],
    proposer: &str,
    validation_budget_limit: u64,
    effects: &[Box<str>],
    capabilities: &[Box<str>],
    asserted_subject: Option<&str>,
) -> ArtifactId {
    let workspace_version = workspace_version.to_be_bytes();
    let validation_budget_limit = validation_budget_limit.to_be_bytes();
    let effects = framed_names(effects);
    let capabilities = framed_names(capabilities);
    artifact_hash(
        "anvl-change-proposal/0",
        &[
            task_id.as_bytes(),
            &task_hash.0,
            class.as_str().as_bytes(),
            mode.as_str().as_bytes(),
            &workspace_version,
            &base_hash.0,
            &candidate_hash.0,
            candidate,
            proposer.as_bytes(),
            &validation_budget_limit,
            &effects,
            &capabilities,
            asserted_subject.unwrap_or("").as_bytes(),
        ],
    )
}

#[allow(clippy::too_many_arguments)]
fn validation_identity(
    proposal_id: ArtifactId,
    task_hash: ArtifactId,
    complete: bool,
    accepted: bool,
    reason: &str,
    observed_value: Option<u8>,
    context_hash: Option<ArtifactId>,
    context_bytes: usize,
    semantic_nodes: u64,
    runtime_transitions: u64,
    budget: u64,
    required_capabilities: &[Box<str>],
) -> ArtifactId {
    let complete = [u8::from(complete)];
    let accepted = [u8::from(accepted)];
    let observed = observed_value.map_or([0, 0], |value| [1, value]);
    let context = context_hash.map_or([0_u8; 33], |hash| {
        let mut bytes = [0_u8; 33];
        bytes[0] = 1;
        bytes[1..].copy_from_slice(&hash.0);
        bytes
    });
    let context_bytes = (context_bytes as u64).to_be_bytes();
    let semantic_nodes = semantic_nodes.to_be_bytes();
    let runtime_transitions = runtime_transitions.to_be_bytes();
    let budget = budget.to_be_bytes();
    let required_capabilities = framed_names(required_capabilities);
    artifact_hash(
        "anvl-change-validation/0",
        &[
            &proposal_id.0,
            &task_hash.0,
            &complete,
            &accepted,
            reason.as_bytes(),
            &observed,
            &context,
            &context_bytes,
            &semantic_nodes,
            &runtime_transitions,
            &budget,
            &required_capabilities,
        ],
    )
}

fn approval_identity(
    proposal_id: ArtifactId,
    validation_id: ArtifactId,
    approver: &str,
    capabilities: &[Box<str>],
    revoked: bool,
) -> ArtifactId {
    let capabilities = framed_names(capabilities);
    artifact_hash(
        "anvl-change-approval/0",
        &[
            &proposal_id.0,
            &validation_id.0,
            approver.as_bytes(),
            &capabilities,
            &[u8::from(revoked)],
        ],
    )
}

fn application_identity(
    proposal_id: ArtifactId,
    validation_id: ArtifactId,
    approval_id: ArtifactId,
    output_hash: ArtifactId,
    complete: bool,
) -> ArtifactId {
    artifact_hash(
        "anvl-change-application/0",
        &[
            &proposal_id.0,
            &validation_id.0,
            &approval_id.0,
            &output_hash.0,
            &[u8::from(complete)],
        ],
    )
}

fn encode_record(stage: u8, fields: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(RECORD_MAGIC);
    bytes.push(stage);
    bytes.extend_from_slice(&(fields.len() as u16).to_be_bytes());
    for (name, value) in fields {
        bytes.push(u8::try_from(name.len()).expect("private field names are bounded"));
        bytes.extend_from_slice(name.as_bytes());
        bytes.extend_from_slice(
            &u32::try_from(value.len())
                .expect("private field values are bounded")
                .to_be_bytes(),
        );
        bytes.extend_from_slice(value);
    }
    bytes
}

fn decode_record<'record>(
    bytes: &'record [u8],
    stage: u8,
    names: &[&str],
) -> Result<Vec<&'record [u8]>, ChangeError> {
    if bytes.len() > MAX_RECORD_BYTES {
        return Err(ChangeError::InvalidRecord);
    }
    let mut offset = 0_usize;
    if take(bytes, &mut offset, RECORD_MAGIC.len())? != RECORD_MAGIC
        || take(bytes, &mut offset, 1)? != [stage]
    {
        return Err(ChangeError::InvalidRecord);
    }
    let count = take(bytes, &mut offset, 2)?;
    if usize::from(u16::from_be_bytes([count[0], count[1]])) != names.len() {
        return Err(ChangeError::InvalidRecord);
    }
    let mut values = Vec::with_capacity(names.len());
    for expected in names {
        let name_length = usize::from(take(bytes, &mut offset, 1)?[0]);
        if take(bytes, &mut offset, name_length)? != expected.as_bytes() {
            return Err(ChangeError::InvalidRecord);
        }
        let length = take(bytes, &mut offset, 4)?;
        let length = usize::try_from(u32::from_be_bytes([
            length[0], length[1], length[2], length[3],
        ]))
        .map_err(|_| ChangeError::InvalidRecord)?;
        values.push(take(bytes, &mut offset, length)?);
    }
    if offset != bytes.len() {
        return Err(ChangeError::InvalidRecord);
    }
    Ok(values)
}

fn take<'bytes>(
    bytes: &'bytes [u8],
    offset: &mut usize,
    length: usize,
) -> Result<&'bytes [u8], ChangeError> {
    let end = offset
        .checked_add(length)
        .filter(|end| *end <= bytes.len())
        .ok_or(ChangeError::InvalidRecord)?;
    let value = &bytes[*offset..end];
    *offset = end;
    Ok(value)
}

fn parse_mode(bytes: &[u8]) -> Result<ChangeMode, ChangeError> {
    match bytes {
        b"text_patch" => Ok(ChangeMode::TextPatch),
        b"semantic_capsule" => Ok(ChangeMode::SemanticCapsule),
        _ => Err(ChangeError::InvalidRecord),
    }
}

fn parse_class(bytes: &[u8]) -> Result<ChangeClass, ChangeError> {
    match bytes {
        b"diagnostic_repair" => Ok(ChangeClass::DiagnosticRepair),
        b"semantics_preserving_refactor" => Ok(ChangeClass::SemanticsPreservingRefactor),
        b"typed_hole" => Ok(ChangeClass::TypedHole),
        _ => Err(ChangeError::InvalidRecord),
    }
}

fn parse_text(bytes: &[u8], maximum: usize) -> Result<&str, ChangeError> {
    if bytes.len() > maximum {
        return Err(ChangeError::InvalidRecord);
    }
    std::str::from_utf8(bytes).map_err(|_| ChangeError::InvalidRecord)
}

fn parse_name(bytes: &[u8]) -> Result<Box<str>, ChangeError> {
    let name = parse_text(bytes, 128)?;
    validate_name(name).map_err(|_| ChangeError::InvalidRecord)?;
    Ok(name.into())
}

fn parse_artifact(bytes: &[u8]) -> Result<ArtifactId, ChangeError> {
    let value: [u8; 32] = bytes.try_into().map_err(|_| ChangeError::InvalidRecord)?;
    Ok(ArtifactId(value))
}

fn parse_u64(bytes: &[u8]) -> Result<u64, ChangeError> {
    Ok(u64::from_be_bytes(
        bytes.try_into().map_err(|_| ChangeError::InvalidRecord)?,
    ))
}

fn parse_bool(bytes: &[u8]) -> Result<bool, ChangeError> {
    match bytes {
        [0] => Ok(false),
        [1] => Ok(true),
        _ => Err(ChangeError::InvalidRecord),
    }
}

fn decode_names(bytes: &[u8]) -> Result<Box<[Box<str>]>, ChangeError> {
    let mut offset = 0_usize;
    let count = usize::try_from(parse_u64(take(bytes, &mut offset, 8)?)?)
        .map_err(|_| ChangeError::InvalidRecord)?;
    if count > 64 {
        return Err(ChangeError::InvalidRecord);
    }
    let mut names: Vec<Box<str>> = Vec::with_capacity(count);
    for _ in 0..count {
        let length = usize::try_from(parse_u64(take(bytes, &mut offset, 8)?)?)
            .map_err(|_| ChangeError::InvalidRecord)?;
        let name = parse_name(take(bytes, &mut offset, length)?)?;
        if names
            .last()
            .is_some_and(|previous| previous.as_ref() >= name.as_ref())
        {
            return Err(ChangeError::InvalidRecord);
        }
        names.push(name);
    }
    if offset != bytes.len() {
        return Err(ChangeError::InvalidRecord);
    }
    Ok(names.into_boxed_slice())
}

fn is_validation_reason(reason: &str) -> bool {
    matches!(
        reason,
        "accepted"
            | "budget_exhausted"
            | "budget_exceeds_proposal"
            | "task_mismatch"
            | "stale_workspace_version"
            | "stale_or_substituted_source"
            | "capability_declaration_mismatch"
            | "change_class_precondition_failed"
            | "candidate_rejected"
            | "effect_declaration_mismatch"
            | "task_oracle_failed"
            | "semantic_subject_mismatch"
            | "context_limit"
    )
}

fn publish_create_only(output: &Path, bytes: &[u8]) -> Result<(), ChangeError> {
    let file_name = output
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(ChangeError::Io)?;
    let temporary = output.with_file_name(format!(".{file_name}.anvl-tmp-{}", std::process::id()));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)
        .map_err(|_| ChangeError::Io)?;
    let result = (|| {
        file.write_all(bytes).map_err(|_| ChangeError::Io)?;
        file.sync_all().map_err(|_| ChangeError::Io)?;
        drop(file);
        fs::hard_link(&temporary, output).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                ChangeError::OutputExists
            } else {
                ChangeError::Io
            }
        })?;
        Ok(())
    })();
    let _ = fs::remove_file(&temporary);
    result
}

struct CompiledSource {
    subject: Box<str>,
    effects: Box<[Box<str>]>,
    context: Box<[u8]>,
    value: u8,
    semantic_nodes: u64,
    runtime_transitions: u64,
}

fn source_or_rejection<T>(result: Result<T, ChangeError>) -> Result<Option<T>, ChangeError> {
    // Only established source/evaluation rejection may support a repair
    // precondition. Admission failure must never become a validation receipt.
    match result {
        Ok(value) => Ok(Some(value)),
        Err(ChangeError::RejectedValidation) => Ok(None),
        Err(error) => Err(error),
    }
}

// Legacy zero-argument/u8-only evaluation; not typed output or engine provenance.
// Nominal-capable consumers must use the admitted evaluation path instead.
fn compile_source(bytes: &[u8]) -> Result<CompiledSource, ChangeError> {
    let program = compile_program(bytes).map_err(|_| ChangeError::RejectedValidation)?;
    let input = MachineInput::new([], [], [], MachineLimits::generous())
        .map_err(|_| ChangeError::RejectedValidation)?;
    let observation = Interpreter::new(&program.executable, input).run();
    let transitions = observation.audit().transitions();
    finish_source(
        program,
        observation.into_semantic_observation(),
        transitions,
    )
}

fn compile_source_admitted(
    bytes: &[u8],
    budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<CompiledSource, ChangeError> {
    use anvl_ssa::{LoweringSignature, SsaInterpreter, SsaLimits, SsaType, lower_program};
    let program = compile_program(bytes).map_err(|_| ChangeError::RejectedValidation)?;
    let context = program
        .executable
        .nominal_context()
        .ok_or(ChangeError::Admission(
            anvl_semantic::AdmissionError::ContextMismatch,
        ))?;
    let Some(CanonicalType::Function {
        parameters,
        result,
        effects,
    }) = context.function_type(&program.subject)
    else {
        return Err(ChangeError::Admission(
            anvl_semantic::AdmissionError::ContextMismatch,
        ));
    };
    // compile_program enforces the existing zero-argument u8-only change slice.
    if !parameters.is_empty() || **result != CanonicalType::Primitive(PrimitiveType::U8) {
        return Err(ChangeError::Admission(
            anvl_semantic::AdmissionError::TypeMismatch,
        ));
    }
    let lower_error = |error| match error {
        anvl_ssa::LoweringError::Admission(error) => ChangeError::Admission(error),
        error => ChangeError::ExecutableAdmission(error),
    };
    let ssa = lower_program(
        &program.executable,
        [(
            program.executable.entry(),
            LoweringSignature::new(
                [],
                SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8)),
                effects.iter().copied(),
            ),
        )],
        SsaLimits::new(128, 128, 512, 1024, 512, 1024, 2048, 100_000, 512, 64)
            .expect("existing source-vertical lowering limits"),
    )
    .map_err(lower_error)?
    .admit(budget)
    .map_err(lower_error)?;
    let input = MachineInput::from_typed(
        vec![],
        [],
        [],
        MachineLimits::generous(),
        context.clone(),
        &program.subject,
        program.executable.target_pointer_width(),
        budget,
    )
    .map_err(|error| match error {
        anvl_runtime::TypedInputError::Admission(error) => ChangeError::Admission(error),
        error => ChangeError::ExecutionInput(error),
    })?;
    let reference = Interpreter::new_with_admitted_input(&program.executable, input.clone())
        .map_err(ChangeError::Admission)?
        .run();
    let transitions = reference.audit().transitions();
    let reference = reference.into_semantic_observation();
    let output_error =
        |failure: anvl_runtime::OutputValidationFailure| ChangeError::PostExecution {
            observation: failure.observation,
            reason: failure.reason,
        };
    let lowered = SsaInterpreter::new_with_admitted_input(&ssa, input)
        .map_err(ChangeError::Admission)?
        .run_with_typed_output(budget)
        .map_err(|error| match error {
            anvl_ssa::TypedExecutionError::BeforeExecution(error) => ChangeError::Admission(error),
            anvl_ssa::TypedExecutionError::AfterExecution(failure) => output_error(failure),
        })?
        .into_output();
    let reference = reference
        .validate_structure(
            context,
            &program.subject,
            program.executable.target_pointer_width(),
            budget,
        )
        .map_err(output_error)?;
    let recover = |output| match output {
        anvl_runtime::StructurallyValidatedOutput::Complete(output) => output.into_observation(),
        anvl_runtime::StructurallyValidatedOutput::Stopped(observation) => observation,
    };
    let reference = recover(reference);
    let lowered = recover(lowered);
    if reference != lowered {
        return Err(ChangeError::ReplayMismatch);
    }
    finish_source(program, reference, transitions)
}

fn finish_source(
    program: CompiledProgram,
    observation: anvl_runtime::SemanticObservation,
    runtime_transitions: u64,
) -> Result<CompiledSource, ChangeError> {
    let value = match observation.outcome() {
        Some(Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        })) => u8::try_from(*value).map_err(|_| ChangeError::RejectedValidation)?,
        _ => return Err(ChangeError::RejectedValidation),
    };
    Ok(CompiledSource {
        subject: program.subject.qualified().into(),
        effects: program.effects,
        context: program.context,
        value,
        semantic_nodes: program.semantic_nodes,
        runtime_transitions,
    })
}

struct CompiledProgram {
    subject: DigestDescriptor,
    effects: Box<[Box<str>]>,
    context: Box<[u8]>,
    semantic_nodes: u64,
    executable: ExecutableGraph,
}

fn compile_program(bytes: &[u8]) -> Result<CompiledProgram, ()> {
    check_source_size(bytes).map_err(|_| ())?;
    let source = SourceText::new(bytes.to_vec());
    if !source.is_accepted() {
        return Err(());
    }
    let lexical = lex(&source, LexLimits::new(MAX_SOURCE_BYTES)).map_err(|_| ())?;
    if !lexical.is_complete() || !lexical.diagnostics().is_empty() {
        return Err(());
    }
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(
            100_000,
            100_000,
            256,
            TreeLimits::new(MAX_SOURCE_BYTES, 100_000, 256),
        ),
    )
    .map_err(|_| ())?;
    if !parsed.is_complete() || !parsed.is_build_accepted() {
        return Err(());
    }
    let inputs = [ModuleInput::new("pkg:m1c003", "task", &parsed)];
    let resolved = resolve_graph(
        &inputs,
        ResolveLimits::new(8, 64, 64, 100_000, 64, MAX_SOURCE_BYTES),
    )
    .map_err(|_| ())?;
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, MAX_SOURCE_BYTES).map_err(|_| ())?,
        CheckMode::Build,
        ConstConfig::core0(64).map_err(|_| ())?,
        PatternConfig::core0(),
    )
    .map_err(|_| ())?;
    if !checked.is_build_accepted() {
        return Err(());
    }
    let graph = materialize_checked_modules(
        &inputs,
        &resolved,
        &checked,
        hash_context()?,
        semantic_limits()?,
        64,
        1,
    )
    .map_err(|_| ())?;
    let symbol = resolved.modules()[0].symbol("main").ok_or(())?;
    let signature = checked
        .declaration(symbol.id())
        .and_then(|declaration| declaration.ty())
        .ok_or(())?;
    let CanonicalType::Function {
        parameters, result, ..
    } = signature
    else {
        return Err(());
    };
    if !parameters.is_empty() || **result != CanonicalType::Primitive(PrimitiveType::U8) {
        return Err(());
    }
    let subject = graph.subject(symbol.id()).ok_or(())?.clone();
    let projection = graph
        .definition_projection(symbol.id(), 256)
        .map_err(|_| ())?;
    let mut effects = graph
        .nodes()
        .iter()
        .flat_map(|node| node.effects().iter().map(|effect| effect.as_str().into()))
        .collect::<Vec<Box<str>>>();
    effects.sort();
    effects.dedup();
    let context = graph.inspection_json().map_err(|_| ())?.into_bytes();
    let expression = parse_body_expression(&parsed.root(), symbol.span().start)?;
    let executable = build_expression_graph(
        subject.clone(),
        &expression,
        graph.nominal_context().ok_or(())?,
    )?;
    Ok(CompiledProgram {
        subject,
        effects: effects.into_boxed_slice(),
        context: context.into_boxed_slice(),
        semantic_nodes: projection.node_hashes().len() as u64,
        executable,
    })
}

fn descriptor(domain: &str, qualified: &str) -> Result<DigestDescriptor, ()> {
    DigestDescriptor::parse(
        "anvl-digest/1",
        domain,
        "sha256",
        qualified.strip_prefix("sha256:").ok_or(())?,
    )
    .map_err(|_| ())
}

fn hash_context() -> Result<HashContext, ()> {
    HashContext::new(
        EDITION,
        "anvl-semantic/1",
        descriptor("anvl-rule-set-v1", RULE_SET_HASH)?,
        descriptor(
            "anvl-semantic-configuration-v1",
            SEMANTIC_CONFIGURATION_HASH,
        )?,
    )
    .map_err(|_| ())
}

fn semantic_limits() -> Result<SemanticLimits, ()> {
    SemanticLimits::new(
        64,
        512,
        2048,
        MAX_SOURCE_BYTES,
        512,
        2048,
        64,
        2048,
        256 * 1024,
        256 * 1024,
        128,
        128,
        512,
        512 * 1024,
    )
    .map_err(|_| ())
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Expr {
    Integer(u8),
    Binary(BinaryOperator, Box<Expr>, Box<Expr>),
}

fn parse_body_expression(root: &SyntaxNode, name_start: usize) -> Result<Expr, ()> {
    let function = descendants(root)
        .into_iter()
        .find(|node| {
            let span = node.text_range();
            node.kind() == NodeKind::Syntax(SyntaxKind::FunctionDecl)
                && span.start <= name_start
                && name_start < span.end
        })
        .ok_or(())?;
    let block = function
        .children()
        .find(|node| node.kind() == NodeKind::Syntax(SyntaxKind::Block))
        .ok_or(())?;
    let children = block.children().collect::<Vec<_>>();
    if children.len() != 1 || children[0].kind() != NodeKind::Syntax(SyntaxKind::Expression) {
        return Err(());
    }
    expression_from_syntax(&children[0], 0)
}

fn descendants(root: &SyntaxNode) -> Vec<SyntaxNode> {
    let mut output = vec![root.clone()];
    let mut offset = 0;
    while offset < output.len() {
        let children = output[offset].children().collect::<Vec<_>>();
        output.extend(children);
        offset += 1;
    }
    output
}

fn expression_from_syntax(node: &SyntaxNode, depth: usize) -> Result<Expr, ()> {
    if depth >= 64 {
        return Err(());
    }
    let NodeKind::Syntax(kind) = node.kind() else {
        return Err(());
    };
    match kind {
        SyntaxKind::Additive | SyntaxKind::Multiplicative => {
            binary_expression(node, kind, depth + 1)
        }
        SyntaxKind::IntegerLiteral => integer_expression(node),
        SyntaxKind::TupleOrGroup => transparent_expression(node, depth + 1, true),
        SyntaxKind::Expression
        | SyntaxKind::LogicalOr
        | SyntaxKind::LogicalAnd
        | SyntaxKind::Equality
        | SyntaxKind::Comparison
        | SyntaxKind::BitOr
        | SyntaxKind::BitXor
        | SyntaxKind::BitAnd
        | SyntaxKind::Shift
        | SyntaxKind::Unary
        | SyntaxKind::Postfix
        | SyntaxKind::Primary
        | SyntaxKind::Literal => transparent_expression(node, depth + 1, false),
        _ => Err(()),
    }
}

fn transparent_expression(node: &SyntaxNode, depth: usize, parentheses: bool) -> Result<Expr, ()> {
    for element in node.children_with_tokens() {
        if let SyntaxElement::Token(token) = element {
            match token.leaf_kind() {
                LeafKind::Trivia(_) => {}
                LeafKind::Token(TokenKind::LeftParen | TokenKind::RightParen) if parentheses => {}
                _ => return Err(()),
            }
        }
    }
    let children = node.children().collect::<Vec<_>>();
    if children.len() != 1 {
        return Err(());
    }
    expression_from_syntax(&children[0], depth)
}

fn binary_expression(node: &SyntaxNode, kind: SyntaxKind, depth: usize) -> Result<Expr, ()> {
    let operands = node
        .children()
        .map(|child| expression_from_syntax(&child, depth))
        .collect::<Result<Vec<_>, _>>()?;
    let operators = node
        .children_with_tokens()
        .filter_map(|element| match element {
            SyntaxElement::Node(_) => None,
            SyntaxElement::Token(token) => match token.leaf_kind() {
                LeafKind::Trivia(_) => None,
                LeafKind::Token(token) => Some(match (kind, token) {
                    (SyntaxKind::Additive, TokenKind::Plus) => Ok(BinaryOperator::Add),
                    (SyntaxKind::Additive, TokenKind::Minus) => Ok(BinaryOperator::Subtract),
                    (SyntaxKind::Multiplicative, TokenKind::Star) => Ok(BinaryOperator::Multiply),
                    (SyntaxKind::Multiplicative, TokenKind::Slash) => Ok(BinaryOperator::Divide),
                    (SyntaxKind::Multiplicative, TokenKind::Percent) => {
                        Ok(BinaryOperator::Remainder)
                    }
                    _ => Err(()),
                }),
                LeafKind::Missing(_) | LeafKind::Skipped(_) => Some(Err(())),
            },
        })
        .collect::<Result<Vec<_>, _>>()?;
    if operands.len() != operators.len() + 1 {
        return Err(());
    }
    let mut operands = operands.into_iter();
    let mut expression = operands.next().ok_or(())?;
    for (operator, right) in operators.into_iter().zip(operands) {
        expression = Expr::Binary(operator, Box::new(expression), Box::new(right));
    }
    Ok(expression)
}

fn integer_expression(node: &SyntaxNode) -> Result<Expr, ()> {
    let token = node
        .tokens()
        .find(|token| token.leaf_kind() == LeafKind::Token(TokenKind::IntegerLiteral))
        .ok_or(())?;
    let text = token.text();
    let source = SourceText::new(text.as_bytes().to_vec());
    let lexical = lex(&source, LexLimits::new(text.len().max(1))).map_err(|_| ())?;
    let value = lexical
        .items()
        .iter()
        .find_map(|item| item.value.as_ref())
        .ok_or(())?;
    let NormalizedValue::Integer {
        radix,
        digits,
        suffix,
    } = value
    else {
        return Err(());
    };
    if suffix.is_some() && *suffix != Some(IntegerSuffix::U8) {
        return Err(());
    }
    u8::from_str_radix(&digits.replace('_', ""), u32::from(*radix))
        .map(Expr::Integer)
        .map_err(|_| ())
}

fn build_expression_graph(
    subject: DigestDescriptor,
    expression: &Expr,
    context: std::sync::Arc<anvl_semantic::CheckedNominalContext>,
) -> Result<ExecutableGraph, ()> {
    fn constant(expression: &Expr, depth: usize) -> Option<u8> {
        if depth >= 64 {
            return None;
        }
        match expression {
            Expr::Integer(value) => Some(*value),
            Expr::Binary(operator, left, right) => {
                let left = constant(left, depth + 1)?;
                let right = constant(right, depth + 1)?;
                match operator {
                    BinaryOperator::Add => left.checked_add(right),
                    BinaryOperator::Subtract => left.checked_sub(right),
                    BinaryOperator::Multiply => left.checked_mul(right),
                    BinaryOperator::Divide => left.checked_div(right),
                    BinaryOperator::Remainder => left.checked_rem(right),
                    _ => None,
                }
            }
        }
    }

    // This private source slice is closed u8 arithmetic, not a general optimizer.
    // Preserve the checker's pure signature by emitting its independently
    // recomputed value; never suppress a panic on an unevaluated operation.
    let Some(CanonicalType::Function { effects, .. }) = context.function_type(&subject) else {
        return Err(());
    };
    let folded;
    let expression = if effects.contains(&Effect::Panic) {
        expression
    } else {
        folded = Expr::Integer(constant(expression, 0).ok_or(())?);
        &folded
    };
    fn add_expression(
        builder: &mut ExecutableGraphBuilder,
        subject: &DigestDescriptor,
        expression: &Expr,
        ordinal: &mut u32,
        depth: usize,
    ) -> Result<anvl_runtime::NodeIndex, ()> {
        if depth >= 64 {
            return Err(());
        }
        let (operation, effects) = match expression {
            Expr::Integer(value) => (
                SemanticOp::Literal(RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: u128::from(*value),
                }),
                Vec::new(),
            ),
            Expr::Binary(operator, left, right) => {
                let left = add_expression(builder, subject, left, ordinal, depth + 1)?;
                let right = add_expression(builder, subject, right, ordinal, depth + 1)?;
                (
                    SemanticOp::Binary {
                        operator: *operator,
                        left,
                        right,
                    },
                    vec![Effect::Panic],
                )
            }
        };
        let provenance_ordinal = *ordinal;
        *ordinal = ordinal.checked_add(1).ok_or(())?;
        builder
            .add_typed_node(
                subject.clone(),
                ExecutableNodeFacts::new(
                    CanonicalType::Primitive(PrimitiveType::U8),
                    effects,
                    ValueCategory::Value,
                    AccessTransition::None,
                    provenance_ordinal,
                ),
                operation,
            )
            .map_err(|_| ())
    }

    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).nominal_context(context);
    let mut ordinal = 0;
    let body = add_expression(&mut builder, &subject, expression, &mut ordinal, 0)?;
    let entry = builder
        .add_definition(ExecutableDefinition::new(subject, [], body))
        .map_err(|_| ())?;
    builder.finish(entry).map_err(|_| ())
}

#[cfg(test)]
mod source_vertical_assurance {
    use super::*;
    use anvl_runtime::{PanicPayload, SemanticObservation};
    use anvl_ssa::{LoweringSignature, SsaInterpreter, SsaLimits, SsaType, lower_program};
    use anvl_type::{CanonicalType, Effect, PrimitiveType};
    use serde_json::Value;

    #[test]
    fn private_context_record_respects_existing_byte_limit() {
        let task = ChangeTask::new("context-limit", ChangeClass::TypedHole, 42).unwrap();
        let base = b"module task; fn main() -> u8 !{} { ?answer }";
        let candidate = b"module task; fn main() -> u8 !{} { 42_u8 }";
        let proposal = propose(
            &task,
            ChangeMode::TextPatch,
            1,
            base,
            candidate,
            "agent",
            [REQUIRED_CAPABILITY],
        )
        .unwrap();
        let validation = validate(&task, 1, base, &proposal, 100_000).unwrap();
        assert!(validation.accepted());
        for length in [98_304, 98_305] {
            let mut receipt = validation.clone();
            receipt.context = vec![b'x'; length].into_boxed_slice();
            receipt.context_bytes = length;
            receipt.context_hash = Some(artifact_hash(
                "anvl-change-validation-context/0",
                &[&receipt.context],
            ));
            let encoded = receipt.encode_private();
            assert!(encoded.len() < 131_072);
            let decoded = ValidationReceipt::decode_private(&encoded);
            if length == 98_304 {
                assert_eq!(decoded.unwrap().context_bytes(), 98_304);
            } else {
                assert_eq!(decoded.err(), Some(ChangeError::InvalidRecord));
            }
        }
    }

    #[test]
    fn admitted_inferred_effect_arithmetic_preserves_checked_contract() {
        use anvl_semantic::{AdmissionBudget, AdmissionLimits};
        for source in [
            "module task; fn main() -> u8 { 40 + 2 }",
            "module task; fn main() -> u8 { 42 }",
            "module task; fn main() -> u8 { (9 * 5) - 3 }",
            "module task; fn main() -> u8 { 84 / 2 }",
            "module task; fn main() -> u8 { 254 % 53 }",
            "module task; fn main() -> u8 !{panic} { 40 + 2 }",
        ] {
            let prepared = compile_program(source.as_bytes()).unwrap();
            eprintln!(
                "source={source}; signature={:?}; effects={:?}",
                prepared
                    .executable
                    .nominal_context()
                    .unwrap()
                    .function_type(&prepared.subject),
                prepared.effects
            );
            let mut budget =
                AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
            let result = compile_source_admitted(source.as_bytes(), &mut budget)
                .unwrap_or_else(|error| panic!("{source}: {error:?}"));
            assert_eq!(result.value, 42);
        }
        for expression in ["255 + 1", "0 - 1", "128 * 2", "42 / 0", "42 % 0"] {
            let source = format!("module task; fn main() -> u8 {{ {expression} }}");
            let prepared = compile_program(source.as_bytes()).unwrap();
            let context = prepared.executable.nominal_context().unwrap();
            let Some(CanonicalType::Function { effects, .. }) =
                context.function_type(&prepared.subject)
            else {
                panic!("checked entry")
            };
            assert!(effects.contains(&Effect::Panic), "{source}");
            let (outcome, _) = run(&source);
            assert_eq!(outcome["kind"], "panic", "{source}");
            let mut budget =
                AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
            assert!(
                matches!(
                    compile_source_admitted(source.as_bytes(), &mut budget),
                    Err(ChangeError::RejectedValidation)
                ),
                "{source}"
            );
        }
    }

    #[test]
    fn admission_failures_never_become_source_rejection_or_repair_preconditions() {
        use anvl_semantic::{AdmissionError, AdmissionLimit};
        for error in [
            AdmissionError::ContextMismatch,
            AdmissionError::TypeMismatch,
            AdmissionError::Limit(AdmissionLimit::Nodes),
            AdmissionError::Limit(AdmissionLimit::Instantiations),
            AdmissionError::Limit(AdmissionLimit::Depth),
            AdmissionError::Limit(AdmissionLimit::TypeParts),
            AdmissionError::Limit(AdmissionLimit::CounterOverflow),
        ] {
            let expected = ChangeError::Admission(error);
            assert_eq!(
                source_or_rejection::<u8>(Err(ChangeError::Admission(error))),
                Err(expected)
            );
        }
        assert_eq!(
            source_or_rejection::<u8>(Err(ChangeError::RejectedValidation)),
            Ok(None)
        );
        assert_eq!(source_or_rejection(Ok(42_u8)), Ok(Some(42)));
    }

    #[test]
    fn source_change_graph_retains_checked_context_for_typed_admission() {
        use anvl_runtime::TargetPointerWidth;
        use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
        let prepared = compile_program(source("40 + 2").as_bytes()).unwrap();
        let context = prepared
            .executable
            .nominal_context()
            .expect("checked source context must survive graph construction");
        assert_eq!(context.target_pointer_width(), 64);
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(1000, 1000, 64).unwrap());
        let input = MachineInput::from_typed(
            vec![],
            [],
            [],
            MachineLimits::generous(),
            context,
            &prepared.subject,
            TargetPointerWidth::W64,
            &mut budget,
        )
        .unwrap();
        let raw = Interpreter::new(&prepared.executable, input.clone())
            .run()
            .semantic_observation();
        let admitted = Interpreter::new_with_admitted_input(&prepared.executable, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        assert_eq!(raw, admitted);
        let other =
            compile_program(source("40 + 2 /* distinct source snapshot */").as_bytes()).unwrap();
        assert!(matches!(
            Interpreter::new_with_admitted_input(&other.executable, input),
            Err(AdmissionError::ContextMismatch)
        ));
    }

    #[test]
    fn admitted_output_limit_preserves_observation_and_is_not_candidate_rejection() {
        use anvl_semantic::{AdmissionBudget, AdmissionLimits};
        let source = source("40 + 2");
        let fresh = |nodes| AdmissionBudget::new(AdmissionLimits::new(nodes, 10000, 128).unwrap());
        let (mut low, mut high) = (1, 10000);
        while low < high {
            let mid = low + (high - low) / 2;
            if compile_source_admitted(source.as_bytes(), &mut fresh(mid)).is_ok() {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        let prepared = compile_program(source.as_bytes()).unwrap();
        let raw = Interpreter::new(
            &prepared.executable,
            MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
        )
        .run();
        let transitions = raw.audit().transitions();
        let raw = raw.into_semantic_observation();
        let success = compile_source_admitted(source.as_bytes(), &mut fresh(low)).unwrap();
        assert_eq!(success.runtime_transitions, transitions);
        let failure = compile_source_admitted(source.as_bytes(), &mut fresh(low - 1))
            .err()
            .unwrap();
        let ChangeError::PostExecution {
            observation,
            reason,
        } = failure
        else {
            panic!("expected post-execution failure: {failure:?}")
        };
        assert_eq!(observation, raw);
        assert!(matches!(
            reason,
            anvl_runtime::OutputValidationError::Admission(anvl_semantic::AdmissionError::Limit(_))
        ));
        let failure = ChangeError::PostExecution {
            observation,
            reason,
        };
        assert!(matches!(
            source_or_rejection::<u8>(Err(failure)),
            Err(ChangeError::PostExecution { .. })
        ));
        eprintln!("admitted change source exact combined node minimum: {low}");
    }

    fn limits() -> SsaLimits {
        SsaLimits::new(128, 128, 512, 1024, 512, 1024, 2048, 100_000, 512, 64)
            .expect("fixed vertical SSA limits")
    }

    fn source(expression: &str) -> String {
        format!("module task; fn main() -> u8 !{{panic}} {{ {expression} }}")
    }

    fn project(observation: &SemanticObservation) -> Value {
        match observation.outcome().expect("complete vertical outcome") {
            Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value,
            }) => serde_json::json!({"kind":"return","value":value}),
            Outcome::Panic(info) => serde_json::json!({
                "kind":"panic",
                "payload": match info.payload() {
                    PanicPayload::Overflow => "Overflow",
                    PanicPayload::DivideByZero => "DivideByZero",
                    other => panic!("unexpected vertical panic: {other:?}"),
                }
            }),
            other => panic!("unexpected vertical outcome: {other:?}"),
        }
    }

    fn run(source: &str) -> (Value, Box<str>) {
        let prepared = compile_program(source.as_bytes())
            .unwrap_or_else(|()| panic!("supported vertical source: {source:?}"));
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        let source_run = Interpreter::new(&prepared.executable, input.clone()).run();
        let ssa = lower_program(
            &prepared.executable,
            [(
                prepared.executable.entry(),
                LoweringSignature::new(
                    [],
                    SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8)),
                    [Effect::Panic],
                ),
            )],
            limits(),
        )
        .expect("checked vertical lowering");
        let ssa_run = SsaInterpreter::new(&ssa, input).run();
        assert_eq!(source_run.semantic_observation(), ssa_run);
        (project(&ssa_run), prepared.subject.qualified().into())
    }

    #[test]
    fn source_vertical_assurance_matches_frozen_cases_and_variants() {
        let corpus: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../experiments/source-vertical-001/cases.json"
        )))
        .expect("frozen source-vertical corpus");
        let rows = corpus["cases"].as_array().expect("case array");
        assert_eq!(rows.len(), 13);
        let mut executions = 0;
        for row in rows {
            let expression = row["expression"].as_str().expect("expression");
            let variants = [
                expression.to_owned(),
                format!("({expression})"),
                format!("/* lead */ {expression}"),
                format!("\n{expression}\n"),
                format!("/* a */ (({expression})) /* b */"),
            ];
            for variant in variants {
                let (actual, _) = run(&source(&variant));
                assert_eq!(actual, row["expected"], "{}: {variant}", row["id"]);
                executions += 1;
            }
        }
        assert_eq!(executions, 65);
    }

    #[test]
    fn source_vertical_assurance_rejects_outside_the_slice() {
        let mut rejected = vec![
            vec![0xff],
            b"module task; fn other() -> u8 !{panic} { 1 }".to_vec(),
            b"module task; fn main() -> bool !{} { true }".to_vec(),
            b"module task; fn main() -> u8 !{panic} { 1 << 2 }".to_vec(),
            b"module task; fn main() -> u8 !{panic} { if true { 1 } else { 2 } }".to_vec(),
            b"module task; fn main(read value: u8) -> u8 !{panic} { value }".to_vec(),
        ];
        rejected.push(source(&vec!["1"; 66].join(" + ")).into_bytes());
        for source in rejected {
            assert!(compile_program(&source).is_err());
        }
    }
}
