//! Bootstrap-only bounded evidence. No semantic hash domain or replay conversion.
use crate::{
    EvaluationLimit, InvalidInput, Observation, Outcome, OutputValidationError, RuntimeValue,
    TypedOutcome, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, BootstrapSha256, CheckedNominalContext, DigestDescriptor};
use std::fmt::{self, Write};
use std::sync::Arc;

/// Counts are observations, not proof of external effects or a full transcript.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LiveSummary {
    pub host_attempts: u64,
    pub host_responses: u64,
    pub allocations: u64,
    pub drops: u64,
    pub temporary_drops: u64,
    /// Raw callback values too large/deep for this input budget are not formatted.
    /// Their rejection category is hashed instead; no full response digest claim.
    pub omitted_responses: u64,
    pub digest: [u8; 32],
    pub counter_overflow: bool,
}

/// Each private event is a one-byte tag followed by a 32-byte digest of its
/// streaming Debug representation. Fixed-size framing separates events; no
/// formatted String or event collection is retained. Rust Debug is deliberately
/// not a stable wire format: compare only receipts bound to the same source.
#[derive(Default)]
pub(super) struct LiveAudit {
    pub(super) summary: LiveSummary,
    hash: BootstrapSha256,
}

struct HashWriter(BootstrapSha256);
impl Write for HashWriter {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0.update(text.as_bytes());
        Ok(())
    }
}

impl LiveAudit {
    pub(super) fn event(&mut self, tag: u8, value: &impl fmt::Debug) {
        let counter = match tag {
            0 => &mut self.summary.host_attempts,
            1 => &mut self.summary.host_responses,
            2 => &mut self.summary.allocations,
            3 => &mut self.summary.drops,
            4 => &mut self.summary.temporary_drops,
            6 => &mut self.summary.omitted_responses,
            // Tag5 is the rejection of an already counted callback attempt.
            5 => {
                self.hash_event(tag, value);
                return;
            }
            _ => unreachable!("private live audit tag"),
        };
        let Some(next) = counter.checked_add(1) else {
            self.summary.counter_overflow = true;
            return;
        };
        *counter = next;
        self.hash_event(tag, value);
    }

    fn hash_event(&mut self, tag: u8, value: &impl fmt::Debug) {
        let mut encoded = HashWriter(BootstrapSha256::default());
        write!(encoded, "{value:?}").expect("hash writer cannot fail");
        self.hash.update(&[tag]);
        self.hash.update(&encoded.0.finish());
    }

    pub(super) fn finish(mut self) -> LiveSummary {
        self.summary.digest = self.hash.finish();
        self.summary
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LiveMetrics {
    pub transitions: u64,
    pub maximum_continuations: usize,
    pub maximum_locals: usize,
    pub maximum_call_frames: usize,
    pub heap_objects: usize,
    pub value_bytes: usize,
    pub value_elements: usize,
}

/// Cannot be converted to a history-empty replay Observation/SemanticObservation.
#[derive(Debug)]
pub struct LiveObservation {
    observation: Observation,
    summary: LiveSummary,
}

/// Every state retains the same bounded history in its enclosing output.
#[derive(Debug)]
pub enum LiveOutputState {
    Complete {
        outcome: TypedOutcome,
        inout: Vec<ValidatedValue>,
    },
    Stopped {
        limit: Option<EvaluationLimit>,
        invalid: Option<InvalidInput>,
        inout: Box<[RuntimeValue]>,
    },
    Rejected {
        reason: OutputValidationError,
        complete: bool,
        outcome: Option<Outcome>,
        limit: Option<EvaluationLimit>,
        invalid: Option<InvalidInput>,
        inout: Box<[RuntimeValue]>,
    },
}

/// Structural admission of a live observation; never a full replay transcript.
#[derive(Debug)]
pub struct LiveValidatedOutput {
    state: LiveOutputState,
    summary: LiveSummary,
    metrics: LiveMetrics,
}
impl LiveValidatedOutput {
    pub fn state(&self) -> &LiveOutputState {
        &self.state
    }
    pub fn summary(&self) -> &LiveSummary {
        &self.summary
    }
    pub fn metrics(&self) -> LiveMetrics {
        self.metrics
    }
}

impl LiveObservation {
    /// Reuse structural admission without exposing a history-empty replay value.
    /// All branches retain live evidence and metrics; failed validation never reruns.
    pub fn validate_structure(
        self,
        context: Arc<CheckedNominalContext>,
        subject: &DigestDescriptor,
        target: crate::TargetPointerWidth,
        budget: &mut AdmissionBudget,
    ) -> LiveValidatedOutput {
        let metrics = self.metrics();
        let state = match self
            .observation
            .into_semantic_observation()
            .validate_structure(context, subject, target, budget)
        {
            Ok(crate::StructurallyValidatedOutput::Complete(output)) => {
                let parts = output.into_parts();
                LiveOutputState::Complete {
                    outcome: parts.outcome,
                    inout: parts.inout,
                }
            }
            Ok(crate::StructurallyValidatedOutput::Stopped(output)) => LiveOutputState::Stopped {
                limit: output.limit,
                invalid: output.invalid,
                inout: output.inout_outputs,
            },
            Err(failure) => LiveOutputState::Rejected {
                reason: failure.reason,
                complete: failure.observation.complete,
                outcome: failure.observation.outcome,
                limit: failure.observation.limit,
                invalid: failure.observation.invalid,
                inout: failure.observation.inout_outputs,
            },
        };
        LiveValidatedOutput {
            state,
            summary: self.summary,
            metrics,
        }
    }

    pub(super) fn new(observation: Observation, summary: LiveSummary) -> Self {
        Self {
            observation,
            summary,
        }
    }
    pub fn complete(&self) -> bool {
        self.observation.complete
    }
    pub fn outcome(&self) -> Option<&Outcome> {
        self.observation.outcome.as_ref()
    }
    pub fn limit(&self) -> Option<&EvaluationLimit> {
        self.observation.limit.as_ref()
    }
    pub fn invalid(&self) -> Option<&InvalidInput> {
        self.observation.invalid.as_ref()
    }
    pub fn inout_outputs(&self) -> &[RuntimeValue] {
        &self.observation.inout_outputs
    }
    pub fn summary(&self) -> &LiveSummary {
        &self.summary
    }
    pub fn metrics(&self) -> LiveMetrics {
        let audit = &self.observation.audit;
        LiveMetrics {
            transitions: audit.transitions,
            maximum_continuations: audit.maximum_continuations,
            maximum_locals: audit.maximum_locals,
            maximum_call_frames: audit.maximum_call_frames,
            heap_objects: audit.heap_objects,
            value_bytes: audit.value_bytes,
            value_elements: audit.value_elements,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AllocationOperation, AllocationResponse, AllocationTranscriptEntry, BinderId,
        EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder, HostResponse,
        Interpreter, LiveHost, Machine, MachineInput, MachineLimits, SemanticOp,
        TargetPointerWidth,
    };
    use anvl_semantic::DigestDescriptor;

    fn subject() -> DigestDescriptor {
        DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
            .unwrap()
    }

    fn no_history(output: &LiveObservation) {
        assert!(output.observation.host_events.is_empty());
        assert!(output.observation.allocation_events.is_empty());
        assert!(output.observation.audit.drops.is_empty());
        assert!(output.observation.audit.temporary_drops.is_empty());
    }

    #[test]
    fn private_hash_matches_sha256_vectors_and_independent_framing_vector() {
        let mut hash = BootstrapSha256::default();
        hash.update(b"a");
        hash.update(b"bc");
        assert_eq!(
            hash.finish(),
            [
                0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
                0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
                0xf2, 0x00, 0x15, 0xad,
            ]
        );
        let mut audit = LiveAudit::default();
        audit.event(0, &7_u64);
        audit.event(1, &"x");
        // Independent .NET SHA256: [0] || SHA256(UTF8("7")) || [1] ||
        // SHA256(UTF8("\"x\"")), then SHA256 of that fixed-size framing.
        assert_eq!(
            audit.finish().digest,
            [
                0x08, 0xa1, 0xbe, 0xa3, 0xf1, 0x5a, 0x23, 0x9b, 0x37, 0x81, 0x3b, 0xd4, 0x22, 0xbd,
                0xf2, 0x02, 0x4f, 0x41, 0x78, 0x55, 0xb6, 0x86, 0x94, 0xfe, 0xa4, 0xa0, 0x2f, 0xa3,
                0x61, 0xe7, 0x3d, 0x6a,
            ]
        );
    }

    #[test]
    fn repeated_callbacks_and_scope_drops_do_not_accumulate_history() {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            for count in [1, 4096] {
                let owner = subject();
                let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
                    .target_pointer_width(target);
                let value = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Literal(RuntimeValue::Text("owned".into())),
                    )
                    .unwrap();
                let call = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::HostCall {
                            capability: "test".into(),
                            operation: "emit".into(),
                            arguments: Box::new([]),
                        },
                    )
                    .unwrap();
                let binding = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Let {
                            binder: BinderId::new(owner.clone(), 0, 0),
                            initializer: value,
                            body: call,
                            affine: true,
                        },
                    )
                    .unwrap();
                let root = builder
                    .add_node(
                        owner.clone(),
                        SemanticOp::Block {
                            statements: vec![binding; count - 1].into_boxed_slice(),
                            tail: Some(binding),
                        },
                    )
                    .unwrap();
                let entry = builder
                    .add_definition(ExecutableDefinition::new(owner, [], root))
                    .unwrap();
                let graph = builder.finish(entry).unwrap();
                let limits = MachineLimits::generous()
                    .with_host_requests(count)
                    .with_trace_events(count);
                let output =
                    Interpreter::new(&graph, MachineInput::new([], [], [], limits).unwrap())
                        .run_with_host(&mut |_| Ok(HostResponse::Value(RuntimeValue::Unit)));
                assert!(output.complete());
                assert_eq!(output.summary().host_attempts, count as u64);
                assert_eq!(output.summary().host_responses, count as u64);
                assert_eq!(output.summary().drops, count as u64);
                no_history(&output);
            }
        }
    }

    #[test]
    fn allocation_and_panic_temporary_drops_are_counted_without_history() {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let owner = subject();
            let mut builder =
                ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
            let unit = builder
                .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
                .unwrap();
            let boxed = builder
                .add_node(
                    owner.clone(),
                    SemanticOp::Allocate {
                        operation: AllocationOperation::Box,
                        arguments: vec![unit].into_boxed_slice(),
                    },
                )
                .unwrap();
            let text = builder
                .add_node(
                    owner.clone(),
                    SemanticOp::Literal(RuntimeValue::Text("temporary".into())),
                )
                .unwrap();
            let panic = builder
                .add_node(
                    owner.clone(),
                    SemanticOp::Panic(crate::PanicPayload::AssertionFailed),
                )
                .unwrap();
            let root = builder
                .add_node(
                    owner.clone(),
                    SemanticOp::Array(vec![boxed, text, panic].into_boxed_slice()),
                )
                .unwrap();
            let entry = builder
                .add_definition(ExecutableDefinition::new(owner, [], root))
                .unwrap();
            let graph = builder.finish(entry).unwrap();
            let input = MachineInput::new(
                [],
                [AllocationTranscriptEntry::new(
                    0,
                    AllocationOperation::Box,
                    1,
                    AllocationResponse::Success,
                )],
                [],
                MachineLimits::generous(),
            )
            .unwrap();
            let replay = Interpreter::new(&graph, input.clone()).run();
            let output =
                Interpreter::new(&graph, input).run_with_host(&mut |_| panic!("no host call"));
            assert!(matches!(output.outcome(), Some(Outcome::Panic(_))));
            assert_eq!(output.outcome(), replay.outcome());
            assert_eq!(output.summary().allocations, 1);
            assert_eq!(output.summary().temporary_drops, 2);
            assert_eq!(replay.allocation_events().len(), 1);
            assert_eq!(replay.audit().temporary_drops().len(), 2);
            no_history(&output);
        }
    }

    #[test]
    fn counter_overflow_stops_before_callback() {
        let owner = subject();
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let root = builder
            .add_node(
                owner.clone(),
                SemanticOp::HostCall {
                    capability: "test".into(),
                    operation: "emit".into(),
                    arguments: Box::new([]),
                },
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(owner, [], root))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let mut audit = LiveAudit::default();
        audit.summary.host_attempts = u64::MAX;
        let mut callback = |_: &crate::HostRequest| panic!("overflow must precede callback");
        let mut machine = Machine::new(
            &graph,
            MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
            crate::ReferenceCostPolicy::Legacy,
        );
        machine.live = Some(LiveHost {
            dispatch: &mut callback,
            audit: &mut audit,
        });
        let output = machine.run();
        assert_eq!(output.limit(), Some(EvaluationLimit::CounterOverflow));
        assert_eq!(audit.summary.host_attempts, u64::MAX);
        assert!(audit.summary.counter_overflow);
        assert_eq!(audit.summary.host_responses, 0);
    }
}
