#![forbid(unsafe_code)]

//! Bounded compiler-private Core SSA for ANVL.

#[doc(hidden)]
pub mod csv_meter;
mod interpreter;
mod pattern_admission;

pub use interpreter::{AdmittedSsaOutput, SsaAuditCounters, SsaInterpreter, TypedExecutionError};

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use anvl_diagnostic::{
    Completeness as DiagnosticCompleteness, DiagnosticDraft, DiagnosticError, Fact, FactKind,
    FactValue, HashValue as DiagnosticHash, Message as DiagnosticMessage, Phase as DiagnosticPhase,
    Severity as DiagnosticSeverity,
};
use anvl_runtime::{
    AllocationOperation, BinaryOperator, BinderId, CheckedPattern, ContractPhase, DefinitionIndex,
    ExecutableGraph, IntegerWidth, MatchArm, NodeIndex, NodeSubject, PanicPayload,
    ParameterMode as RuntimeParameterMode, PropagationFamily, RuntimeNominalSubjects, RuntimeValue,
    SemanticOp, ShortCircuitOperator, TargetPointerWidth, UnaryOperator,
};
use anvl_semantic::DigestDescriptor;
use anvl_type::{CanonicalType, Effect, PrimitiveType};

pub const CORE_SSA_SCHEMA: &str = "anvl-core-ssa/0.2";
const MAX_SAFE_LOWERING_DEPTH: usize = 256;

#[cfg(test)]
mod verification_tests {
    use super::*;

    #[test]
    fn comparison_rejects_stale_facts_even_when_the_ir_matches() {
        let subject =
            DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"11".repeat(32))
                .unwrap();
        let ty = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
        let id = ValueId::new(0);
        let function = Function::new(subject, FunctionSignature::new([], ty.clone()), []).blocks([
            Block::new(
                BlockId::new(0),
                [],
                [Instruction::new(
                    [ResultDef::new(id, ty, Ownership::Copy)],
                    Operation::Constant(Constant::Bool(true)),
                    None,
                    None,
                )],
                Terminator::Return(id),
            ),
        ]);
        let limits = SsaLimits::new(32, 32, 64, 128, 64, 128, 256, 512, 128, 32).unwrap();
        let key = (TargetPointerWidth::W64, limits);
        let mut proof = verify(function.clone(), limits).unwrap().proof;
        proof.instruction_count = 0;
        let mut cache = VerificationCache::new(true);
        cache.key = Some(key);
        cache.proofs.push(Some(proof));
        assert!(matches!(
            verify_lowered(function, key, None, Some(&cache), 0),
            Err(LoweringError::VerificationMismatch)
        ));
    }

    #[test]
    fn projected_updates_reject_wrong_leaf_types_and_invalid_paths() {
        let u32_type = CanonicalType::Primitive(PrimitiveType::U32);
        let array = SsaType::Language(CanonicalType::Array {
            element: Box::new(CanonicalType::Array {
                element: Box::new(u32_type),
                length: 2,
            }),
            length: 2,
        });
        let definitions = [
            array.clone(),
            SsaType::Language(CanonicalType::Primitive(PrimitiveType::Usize)),
            SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool)),
        ]
        .into_iter()
        .enumerate()
        .map(|(id, ty)| {
            (
                ValueId::new(id as u32),
                (
                    ResultDef::new(ValueId::new(id as u32), ty, Ownership::Copy),
                    DefinitionSite {
                        block: 0,
                        instruction: None,
                    },
                ),
            )
        })
        .collect();
        let arguments = [
            ValueId::new(0),
            ValueId::new(1),
            ValueId::new(1),
            ValueId::new(2),
        ];
        assert!(!valid_checked_operation(
            &CheckedOperation::PlaceUpdate {
                path: Box::new([ProjectionKind::Index, ProjectionKind::Index])
            },
            &arguments,
            &array,
            &definitions,
            true
        ));
        assert!(!valid_checked_operation(
            &CheckedOperation::PlaceUpdate {
                path: Box::new([
                    ProjectionKind::Index,
                    ProjectionKind::Index,
                    ProjectionKind::Index
                ])
            },
            &[
                ValueId::new(0),
                ValueId::new(1),
                ValueId::new(1),
                ValueId::new(1),
                ValueId::new(2)
            ],
            &array,
            &definitions,
            true
        ));
    }

    #[test]
    fn verifier_failures_expose_only_a_stable_incident() {
        assert_eq!(
            VerificationError::Invalid(VerificationCode::Dominance)
                .diagnostic_draft(
                    "ssa_incident",
                    0,
                    DiagnosticCompleteness::complete("ssa_verification_finished").unwrap(),
                )
                .unwrap(),
            DiagnosticDraft::new(
                "ssa_incident",
                "I9001",
                DiagnosticSeverity::Error,
                DiagnosticPhase::Verifier,
                "internal_compiler_error",
                ["ENG-002"],
                0,
                DiagnosticMessage::new("internal_compiler_error", []).unwrap(),
                DiagnosticCompleteness::complete("ssa_verification_finished").unwrap(),
            )
            .unwrap()
            .with_facts([Fact::new(
                FactKind::Incident,
                FactValue::Subject(DiagnosticHash::of_bytes(b"SSA-DOMINANCE"))
            )
            .unwrap()])
        );
    }

    #[test]
    fn access_origin_propagation_charges_before_completing_the_transfer() {
        let subject =
            DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
                .unwrap();
        let boolean = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
        let function = Function::new(
            subject.clone(),
            FunctionSignature::new([boolean.clone()], boolean.clone()),
            [],
        )
        .blocks([
            Block::new(
                BlockId::new(0),
                [ResultDef::new(ValueId::new(0), boolean, Ownership::Copy)],
                [Instruction::new(
                    [ResultDef::new(
                        ValueId::new(1),
                        SsaType::AccessToken,
                        Ownership::Affine,
                    )],
                    Operation::BeginAccess {
                        root: ValueId::new(0),
                        mode: AccessMode::Inout,
                    },
                    Some(NodeSubject::new(subject, 0)),
                    None,
                )],
                Terminator::Jump(Edge::new(
                    EdgeId::new(0),
                    BlockId::new(1),
                    [EdgeArgument::Value(ValueId::new(1))],
                )),
            ),
            Block::new(
                BlockId::new(1),
                [ResultDef::new(
                    ValueId::new(2),
                    SsaType::AccessToken,
                    Ownership::Affine,
                )],
                [Instruction::new(
                    [],
                    Operation::EndAccess {
                        token: ValueId::new(2),
                    },
                    None,
                    None,
                )],
                Terminator::Return(ValueId::new(0)),
            ),
        ]);
        // Two blocks, two instructions, one transfer declaration and propagation.
        let mut exact = Budget { limit: 6, used: 0 };
        assert_eq!(
            access_token_origins(&function, &mut exact).unwrap(),
            BTreeMap::from([
                (
                    ValueId::new(1),
                    BTreeSet::from([(ValueId::new(0), AccessMode::Inout)])
                ),
                (
                    ValueId::new(2),
                    BTreeSet::from([(ValueId::new(0), AccessMode::Inout)])
                ),
            ])
        );
        assert_eq!(exact.used, 6);
        assert_eq!(
            access_token_origins(&function, &mut Budget { limit: 5, used: 0 }),
            Err(VerificationError::Incomplete(SsaLimit::PathWork))
        );
    }
    fn lowering_test_limits() -> SsaLimits {
        let most = 100_000;
        SsaLimits::new(most, most, most, most, most, most, most, most, most, 32).unwrap()
    }

    #[test]
    fn lowering_stops_well_past_a_limit_that_the_verifier_checks_exactly() {
        let (graph, _) = lowering_test_graph();
        let byte = SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8));
        let limits = |parameters, values| {
            SsaLimits::new(9, parameters, 9, values, 9, 9, 9, 9, 9, 9).unwrap()
        };
        for (limits, stopped, made) in [
            (limits(3, 100), SsaLimit::BlockParameters, 7),
            (limits(100, 3), SsaLimit::Values, 8),
        ] {
            let mut lowerer = Lowerer::new(&graph, limits, [], byte.clone());
            let mut add = || lowerer.add_parameter(BlockId::new(0), byte.clone(), Ownership::Copy);
            for _ in 0..made {
                add().unwrap();
            }
            let error = VerificationError::Incomplete(stopped);
            assert_eq!(add(), Err(LoweringError::Verification(error)));
        }
    }

    fn lowering_test_graph() -> (ExecutableGraph, NodeIndex) {
        let owner =
            DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
                .unwrap();
        let mut builder =
            anvl_runtime::ExecutableGraphBuilder::new(anvl_runtime::EXECUTABLE_GRAPH_SCHEMA);
        let node = builder
            .add_typed_node(
                owner.clone(),
                anvl_runtime::ExecutableNodeFacts::new(
                    CanonicalType::Primitive(PrimitiveType::U8),
                    [],
                    anvl_semantic::ValueCategory::Value,
                    anvl_semantic::AccessTransition::None,
                    0,
                ),
                SemanticOp::Literal(RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 3,
                }),
            )
            .unwrap();
        let entry = builder
            .add_definition(anvl_runtime::ExecutableDefinition::new(owner, [], node))
            .unwrap();
        (builder.finish(entry).unwrap(), node)
    }

    #[test]
    fn lowering_definition_lookup_cost_does_not_grow_with_the_prefix() {
        let (graph, node) = lowering_test_graph();
        let byte = SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8));
        let mut lowerer = Lowerer::new(&graph, lowering_test_limits(), [], byte.clone());
        let mut last = ValueId::new(0);
        for _ in 0..20_000 {
            last = lowerer
                .emit(
                    BlockId::new(0),
                    node,
                    Operation::Constant(Constant::Unsigned { width: 8, value: 3 }),
                    byte.clone(),
                    Ownership::Copy,
                )
                .unwrap();
        }
        let measure = |id| {
            let start = std::time::Instant::now();
            for _ in 0..20_000 {
                let value = lowerer.value_definition(std::hint::black_box(id)).unwrap();
                std::hint::black_box(value.id());
            }
            start.elapsed()
        };
        let first = measure(ValueId::new(0));
        let tail = measure(last);
        eprintln!("20,000 lookups: first {first:?}, tail {tail:?}");
        assert!(
            tail <= first * 32 + std::time::Duration::from_millis(50),
            "definition lookup scans the instruction prefix: first {first:?}, tail {tail:?}"
        );
        let mut measure_updates = |id| {
            let start = std::time::Instant::now();
            for _ in 0..20_000 {
                lowerer
                    .set_value_ownership(
                        std::hint::black_box(id),
                        std::hint::black_box(Ownership::Affine),
                    )
                    .unwrap();
            }
            start.elapsed()
        };
        let first = measure_updates(ValueId::new(0));
        let tail = measure_updates(last);
        eprintln!("20,000 ownership updates: first {first:?}, tail {tail:?}");
        assert!(
            tail <= first * 32 + std::time::Duration::from_millis(50),
            "ownership updates scan the instruction prefix: first {first:?}, tail {tail:?}"
        );
        lowerer
            .set_value_ownership(last, Ownership::Affine)
            .unwrap();
        assert_eq!(
            lowerer.value_definition(last).unwrap().ownership(),
            Ownership::Affine
        );
        assert!(lowerer.value_definition(ValueId::new(u32::MAX)).is_none());
        assert_eq!(
            lowerer.set_value_ownership(ValueId::new(u32::MAX), Ownership::Affine),
            Err(LoweringError::Signature)
        );
    }

    #[test]
    fn lowering_index_tracks_parameters_multiple_results_and_checked_successes() {
        let (graph, node) = lowering_test_graph();
        let byte = SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8));
        let boolean = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
        let mut lowerer = Lowerer::new(&graph, lowering_test_limits(), [], byte.clone());
        let entry = BlockId::new(0);
        let parameter = lowerer
            .add_parameter(entry, byte.clone(), Ownership::Copy)
            .unwrap();
        let other = lowerer
            .new_block(Some((boolean.clone(), Ownership::Copy)))
            .unwrap();
        let other_parameter = lowerer.blocks[other.get() as usize].parameters[0].id;
        let extra_parameter = lowerer
            .add_parameter(other, byte.clone(), Ownership::Copy)
            .unwrap();
        assert_eq!(lowerer.value_definition(parameter).unwrap().ty(), &byte);
        assert_eq!(
            lowerer.value_definition(other_parameter).unwrap().ty(),
            &boolean
        );
        assert_eq!(
            lowerer.value_definition(extra_parameter).unwrap().ty(),
            &byte
        );
        lowerer
            .set_value_ownership(extra_parameter, Ownership::Affine)
            .unwrap();
        assert_eq!(
            lowerer
                .value_definition(extra_parameter)
                .unwrap()
                .ownership(),
            Ownership::Affine
        );

        let token = lowerer
            .emit(
                entry,
                node,
                Operation::BeginAccess {
                    root: parameter,
                    mode: AccessMode::Read,
                },
                SsaType::AccessToken,
                Ownership::Affine,
            )
            .unwrap();
        lowerer
            .emit_no_result(entry, node, Operation::EndAccess { token })
            .unwrap();
        assert_eq!(
            lowerer.set_value_ownership(token, Ownership::Copy),
            Err(LoweringError::Signature)
        );
        let results = lowerer
            .emit_results(
                entry,
                node,
                Operation::UnpackPattern {
                    value: parameter,
                    paths: vec![Vec::<PatternStep>::new().into_boxed_slice(); 2].into(),
                },
                [
                    (byte.clone(), Ownership::Copy),
                    (byte.clone(), Ownership::Copy),
                ],
            )
            .unwrap();
        for id in results.iter().copied() {
            assert_eq!(lowerer.value_definition(id).unwrap().id(), id);
            assert_eq!(lowerer.value_definition(id).unwrap().ty(), &byte);
        }
        lowerer
            .set_value_ownership(results[1], Ownership::Affine)
            .unwrap();
        assert_eq!(
            lowerer.value_definition(results[0]).unwrap().ownership(),
            Ownership::Copy
        );
        assert_eq!(
            lowerer.value_definition(results[1]).unwrap().ownership(),
            Ownership::Affine
        );

        let (success, result) = lowerer
            .compile_checked_with_cleanup(
                node,
                entry,
                CheckedOperation::Binary(BinaryOperator::Add),
                [parameter, results[0]],
                byte,
                [],
                &mut BTreeMap::new(),
            )
            .unwrap()
            .open()
            .unwrap();
        lowerer
            .set_value_ownership(result, Ownership::Affine)
            .unwrap();
        assert_eq!(
            lowerer.blocks[success.get() as usize].parameters[0].ownership(),
            Ownership::Affine
        );
        let Some(Terminator::CheckedSwitch { outcome, .. }) = &lowerer.blocks[0].terminator else {
            panic!("checked switch missing");
        };
        let (site, _) = lowerer.value_sites[outcome.get() as usize].unwrap();
        assert!(matches!(
            lowerer.blocks[site.block].instructions[site.instruction.unwrap()].operation(),
            Operation::Checked {
                result_ownership: Ownership::Affine,
                ..
            }
        ));
    }
}

macro_rules! ordinal {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(u32);

        impl $name {
            pub const fn new(value: u32) -> Self {
                Self(value)
            }

            pub const fn get(self) -> u32 {
                self.0
            }
        }
    };
}

ordinal!(BlockId);
ordinal!(EdgeId);
ordinal!(ValueId);

const TEXT: CanonicalType = CanonicalType::Primitive(PrimitiveType::Text);
const USIZE: CanonicalType = CanonicalType::Primitive(PrimitiveType::Usize);

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SsaType {
    Language(CanonicalType),
    Checked(Box<SsaType>),
    CheckedCall {
        result: Box<SsaType>,
        inout: Box<[SsaType]>,
    },
    PanicInfo,
    AccessToken,
}

impl SsaType {
    fn admit_closed(
        &self,
        context: &anvl_semantic::CheckedNominalContext,
        target: TargetPointerWidth,
        budget: &mut anvl_semantic::AdmissionBudget,
        require_copy: bool,
    ) -> Result<bool, anvl_semantic::AdmissionError> {
        use anvl_semantic::{AdmissionError, AdmissionLimit};
        if let Self::Language(ty) = self {
            if require_copy {
                return context.is_copy_type_at_depth(ty, u16::from(target.bits()), budget, 1);
            }
            context.validate_closed_type_at_depth(ty, u16::from(target.bits()), budget, 1)?;
            return Ok(true);
        }
        let mut pending = vec![(self, 1usize, 0usize)];
        while let Some((ty, depth, next)) = pending.pop() {
            if next == 0 {
                if let Self::Language(ty) = ty {
                    if require_copy {
                        if !context.is_copy_type_at_depth(
                            ty,
                            u16::from(target.bits()),
                            budget,
                            depth,
                        )? {
                            return Ok(false);
                        }
                    } else {
                        context.validate_closed_type_at_depth(
                            ty,
                            u16::from(target.bits()),
                            budget,
                            depth,
                        )?;
                    }
                    continue;
                }
                budget.charge(depth, false)?;
                if require_copy && matches!(ty, Self::AccessToken) {
                    return Ok(false);
                }
            }
            let child = match ty {
                Self::Checked(inner) => (next == 0).then_some(inner.as_ref()),
                Self::CheckedCall { result, inout } => {
                    if next == 0 {
                        Some(result.as_ref())
                    } else {
                        inout.get(next - 1)
                    }
                }
                Self::Language(_) | Self::PanicInfo | Self::AccessToken => None,
            };
            if let Some(child) = child {
                let child_depth = depth
                    .checked_add(1)
                    .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                let next = next
                    .checked_add(1)
                    .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                pending.push((ty, depth, next));
                pending.push((child, child_depth, 0));
            }
        }
        Ok(true)
    }

    fn is_language(&self) -> bool {
        matches!(self, Self::Language(_))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ownership {
    Copy,
    Affine,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AccessMode {
    Read,
    Inout,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedOperation {
    IndirectCall {
        signature: CanonicalType,
        effects: Box<[Effect]>,
    },
    Binary(BinaryOperator),
    Unary(UnaryOperator),
    Convert(anvl_runtime::NumericConversion),
    Bounds,
    ArrayUpdate,
    PlaceBounds {
        path: Box<[ProjectionKind]>,
    },
    PlaceUpdate {
        path: Box<[ProjectionKind]>,
    },
    Assert,
    Contract {
        phase: ContractPhase,
        ordinal: u32,
    },
    Call {
        callee: DigestDescriptor,
        effects: Box<[Effect]>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectionKind {
    Field(u32),
    Index,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PureOperation {
    FunctionView {
        signature: CanonicalType,
    },
    Unbox,
    /// A view of what a box holds, as `ProjectField` is one of a record's field.
    Contents,
    Binary(BinaryOperator),
    Unary(UnaryOperator),
    /// The integer after this one. It wraps, but a `for` loop only asks for the
    /// one after a number below its end.
    Next,
    Convert(anvl_runtime::NumericConversion),
    Tuple,
    Array,
    /// An indexed base is borrowed while its index expression executes.
    ArraySnapshot,
    ArrayRepeat {
        length: u64,
    },
    ConstructRecord {
        definition: DigestDescriptor,
        field_ordinals: Box<[u32]>,
    },
    ProjectField {
        field_ordinal: u32,
    },
    ConstructVariant {
        definition: DigestDescriptor,
        variant_ordinal: u32,
    },
    PatternTest {
        pattern: PatternShape,
    },
    PatternProject {
        path: Box<[PatternStep]>,
    },
    PatternBorrow {
        path: Box<[PatternStep]>,
    },
    /// Fail closed if a manually built executable match has no matching arm.
    MatchFailure,
    TextQuery {
        operation: anvl_runtime::TextQuery,
        target: TargetPointerWidth,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternStep {
    Tuple(u32),
    Field(u32),
    VariantPayload,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternShape {
    Wildcard,
    Literal(PatternValue),
    Tuple(Box<[PatternShape]>),
    Record {
        definition: DigestDescriptor,
        fields: Box<[(u32, PatternShape)]>,
    },
    Variant {
        definition: DigestDescriptor,
        variant_ordinal: u32,
        payload: Option<Box<PatternShape>>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternValue {
    Unit,
    Bool(bool),
    Character(char),
    Signed {
        width: u16,
        value: i128,
    },
    Unsigned {
        width: u16,
        value: u128,
    },
    /// Its own type, as in `Constant`: a `u64` of the same width is not a `usize`.
    Usize {
        width: u16,
        value: u128,
    },
    Float32(u32),
    Float64(u64),
    Text(Box<str>),
    Tuple(Box<[PatternValue]>),
    Array(Box<[PatternValue]>),
    Record {
        definition: DigestDescriptor,
        fields: Box<[PatternValue]>,
    },
    Variant {
        definition: DigestDescriptor,
        variant_ordinal: u32,
        payload: Option<Box<PatternValue>>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResultDef {
    id: ValueId,
    ty: Arc<SsaType>,
    ownership: Ownership,
}

impl ResultDef {
    pub fn new(id: ValueId, ty: SsaType, ownership: Ownership) -> Self {
        Self {
            id,
            ty: Arc::new(ty),
            ownership,
        }
    }

    pub const fn id(&self) -> ValueId {
        self.id
    }

    pub fn ty(&self) -> &SsaType {
        &self.ty
    }

    pub const fn ownership(&self) -> Ownership {
        self.ownership
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Constant {
    Function {
        definition: DigestDescriptor,
        signature: CanonicalType,
        target: TargetPointerWidth,
    },
    Unit,
    Bool(bool),
    Signed {
        width: u16,
        value: i128,
    },
    Unsigned {
        width: u16,
        value: u128,
    },
    Usize {
        width: u16,
        value: u128,
    },
    Float32(u32),
    Float64(u64),
    Character(char),
    Text(Box<str>),
}

impl Constant {
    pub fn ssa_type(&self) -> SsaType {
        let primitive = match self {
            Self::Function { signature, .. } => return SsaType::Language(signature.clone()),
            Self::Unit => PrimitiveType::Unit,
            Self::Bool(_) => PrimitiveType::Bool,
            Self::Signed { width: 8, .. } => PrimitiveType::I8,
            Self::Signed { width: 16, .. } => PrimitiveType::I16,
            Self::Signed { width: 32, .. } => PrimitiveType::I32,
            Self::Signed { width: 64, .. } => PrimitiveType::I64,
            Self::Signed { .. } => PrimitiveType::I128,
            Self::Unsigned { width: 8, .. } => PrimitiveType::U8,
            Self::Unsigned { width: 16, .. } => PrimitiveType::U16,
            Self::Unsigned { width: 32, .. } => PrimitiveType::U32,
            Self::Unsigned { width: 64, .. } => PrimitiveType::U64,
            Self::Unsigned { .. } => PrimitiveType::U128,
            Self::Usize { .. } => PrimitiveType::Usize,
            Self::Float32(_) => PrimitiveType::F32,
            Self::Float64(_) => PrimitiveType::F64,
            Self::Character(_) => PrimitiveType::Char,
            Self::Text(_) => PrimitiveType::Text,
        };
        SsaType::Language(CanonicalType::Primitive(primitive))
    }

    fn is_valid(&self) -> bool {
        match self {
            Self::Signed { width, value } => signed_fits(*width, *value),
            Self::Unsigned { width, value } => unsigned_fits(*width, *value),
            Self::Usize { width, value } => {
                matches!(width, 32 | 64) && unsigned_fits(*width, *value)
            }
            Self::Function { signature, .. } => matches!(signature, CanonicalType::Function { .. }),
            _ => true,
        }
    }
}

fn signed_fits(width: u16, value: i128) -> bool {
    matches!(width, 8 | 16 | 32 | 64 | 128)
        && (width == 128 || {
            let bound = 1_i128 << (width - 1);
            (-bound..bound).contains(&value)
        })
}

fn unsigned_fits(width: u16, value: u128) -> bool {
    matches!(width, 8 | 16 | 32 | 64 | 128) && (width == 128 || value < (1_u128 << width))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Operation {
    IndirectCall {
        signature: CanonicalType,
        arguments: Box<[ValueId]>,
        argument_modes: Box<[RuntimeParameterMode]>,
        access_tokens: Box<[Option<ValueId>]>,
        result_type: SsaType,
        effects: Box<[Effect]>,
    },
    Constant(Constant),
    Copy {
        value: ValueId,
    },
    Move {
        value: ValueId,
    },
    Drop {
        value: ValueId,
    },
    UnpackPattern {
        value: ValueId,
        paths: Box<[Box<[PatternStep]>]>,
    },
    BeginAccess {
        root: ValueId,
        mode: AccessMode,
    },
    EndAccess {
        token: ValueId,
    },
    CommitEntryInout {
        ordinal: u32,
        value: ValueId,
    },
    Checked {
        operation: CheckedOperation,
        arguments: Box<[ValueId]>,
        argument_modes: Box<[RuntimeParameterMode]>,
        access_tokens: Box<[Option<ValueId>]>,
        result_type: SsaType,
        result_ownership: Ownership,
    },
    Pure {
        operation: PureOperation,
        arguments: Box<[ValueId]>,
        result_type: SsaType,
    },
    Allocate {
        operation: AllocationOperation,
        arguments: Box<[ValueId]>,
        result_type: SsaType,
    },
    Call {
        callee: DigestDescriptor,
        arguments: Box<[ValueId]>,
        argument_modes: Box<[RuntimeParameterMode]>,
        access_tokens: Box<[Option<ValueId>]>,
        result_type: SsaType,
        effects: Box<[Effect]>,
    },
    MakePanic {
        payload: Option<PanicPayload>,
        message: Option<ValueId>,
    },
    HostCall {
        capability: Box<str>,
        operation: Box<str>,
        arguments: Box<[ValueId]>,
        result_type: SsaType,
        effect: Effect,
    },
}

impl Operation {
    /// Every value this operation reads, including access tokens.
    pub fn operands(&self) -> Box<[ValueId]> {
        match self {
            Self::Constant(_) => Box::new([]),
            Self::Copy { value } | Self::Move { value } | Self::Drop { value } => {
                Box::new([*value])
            }
            Self::UnpackPattern { value, .. } => Box::new([*value]),
            Self::BeginAccess { root, .. } => Box::new([*root]),
            Self::EndAccess { token } => Box::new([*token]),
            Self::CommitEntryInout { value, .. } => Box::new([*value]),
            Self::Checked {
                arguments,
                access_tokens,
                ..
            }
            | Self::Call {
                arguments,
                access_tokens,
                ..
            }
            | Self::IndirectCall {
                arguments,
                access_tokens,
                ..
            } => arguments
                .iter()
                .copied()
                .chain(access_tokens.iter().flatten().copied())
                .collect(),
            Self::Pure { arguments, .. } | Self::Allocate { arguments, .. } => arguments.clone(),
            Self::MakePanic { message, .. } => message.iter().copied().collect(),
            Self::HostCall { arguments, .. } => arguments.clone(),
        }
    }

    fn effects(&self) -> Box<[Effect]> {
        match self {
            Self::HostCall { effect, .. } => Box::new([*effect]),
            Self::Checked { operation, .. } => match operation {
                CheckedOperation::Call { effects, .. }
                | CheckedOperation::IndirectCall { effects, .. } => effects.clone(),
                _ => Box::new([Effect::Panic]),
            },
            Self::Allocate { .. } => Box::new([Effect::Alloc]),
            Self::Call { effects, .. } | Self::IndirectCall { effects, .. } => effects.clone(),
            Self::MakePanic { .. } => Box::new([Effect::Panic]),
            _ => Box::new([]),
        }
    }

    fn needs_subject(&self) -> bool {
        matches!(
            self,
            Self::HostCall { .. }
                | Self::Checked { .. }
                | Self::BeginAccess { .. }
                | Self::CommitEntryInout { .. }
                | Self::Allocate { .. }
                | Self::Call { .. }
                | Self::IndirectCall { .. }
                | Self::MakePanic { .. }
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    results: smallvec::SmallVec<[ResultDef; 1]>,
    operation: Arc<Operation>,
    semantic_subject: Option<NodeSubject>,
    report_provenance: Option<u32>,
}

impl Instruction {
    pub fn new(
        results: impl IntoIterator<Item = ResultDef>,
        operation: Operation,
        semantic_subject: Option<NodeSubject>,
        report_provenance: Option<u32>,
    ) -> Self {
        Self {
            results: results.into_iter().collect(),
            operation: Arc::new(operation),
            semantic_subject,
            report_provenance,
        }
    }

    pub fn results(&self) -> &[ResultDef] {
        &self.results
    }

    pub fn operation(&self) -> &Operation {
        &self.operation
    }

    pub fn semantic_subject(&self) -> Option<&NodeSubject> {
        self.semantic_subject.as_ref()
    }

    pub const fn report_provenance(&self) -> Option<u32> {
        self.report_provenance
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EdgeArgument {
    Value(ValueId),
    CheckedSuccess(ValueId),
    CheckedPanic(ValueId),
    CheckedSuccessAt { outcome: ValueId, index: u32 },
    CheckedPanicAt { outcome: ValueId, index: u32 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edge {
    id: EdgeId,
    target: BlockId,
    arguments: Box<[EdgeArgument]>,
}

impl Edge {
    pub fn new(
        id: EdgeId,
        target: BlockId,
        arguments: impl IntoIterator<Item = EdgeArgument>,
    ) -> Self {
        Self {
            id,
            target,
            arguments: arguments.into_iter().collect(),
        }
    }

    pub const fn id(&self) -> EdgeId {
        self.id
    }

    pub const fn target(&self) -> BlockId {
        self.target
    }

    pub fn arguments(&self) -> &[EdgeArgument] {
        &self.arguments
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwitchCase {
    pub value: u128,
    pub edge: Edge,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Terminator {
    Return(ValueId),
    ReturnWithInout {
        result: ValueId,
        inout: Box<[ValueId]>,
    },
    Jump(Edge),
    Branch {
        condition: ValueId,
        then_edge: Edge,
        else_edge: Edge,
    },
    Switch {
        scrutinee: ValueId,
        cases: Box<[SwitchCase]>,
        default: Edge,
    },
    CheckedSwitch {
        outcome: ValueId,
        success: Edge,
        panic: Edge,
    },
    Panic(ValueId),
    /// `inout` holds the values that go back to the caller. `empty` names the
    /// other `inout` parameters, whose values were taken before the panic.
    PanicWithInout {
        info: ValueId,
        inout: Box<[ValueId]>,
        empty: Box<[u32]>,
    },
}

impl Terminator {
    // Borrow edges without allocating a temporary list during admission.
    fn edge_at(&self, index: usize) -> Option<&Edge> {
        match self {
            Self::Jump(edge) => (index == 0).then_some(edge),
            Self::Branch {
                then_edge,
                else_edge,
                ..
            } => match index {
                0 => Some(then_edge),
                1 => Some(else_edge),
                _ => None,
            },
            Self::CheckedSwitch { success, panic, .. } => match index {
                0 => Some(success),
                1 => Some(panic),
                _ => None,
            },
            Self::Switch { cases, default, .. } => cases
                .get(index)
                .map(|case| &case.edge)
                .or_else(|| (index == cases.len()).then_some(default)),
            _ => None,
        }
    }

    /// The success edge of a checked switch comes first.
    pub fn edges(&self) -> impl ExactSizeIterator<Item = &Edge> + DoubleEndedIterator + Clone {
        let count = match self {
            Self::Jump(_) => 1,
            Self::Branch { .. } | Self::CheckedSwitch { .. } => 2,
            Self::Switch { cases, .. } => cases.len() + 1,
            _ => 0,
        };
        (0..count).map(|index| self.edge_at(index).expect("edge count"))
    }

    /// The values read here, apart from the arguments its edges pass on.
    pub fn direct_operands(
        &self,
    ) -> impl ExactSizeIterator<Item = ValueId> + DoubleEndedIterator + Clone {
        let (first, rest): (Option<ValueId>, &[ValueId]) = match self {
            Self::Return(value)
            | Self::Panic(value)
            | Self::Branch {
                condition: value, ..
            }
            | Self::Switch {
                scrutinee: value, ..
            }
            | Self::CheckedSwitch { outcome: value, .. } => (Some(*value), &[]),
            Self::ReturnWithInout { result, inout } => (Some(*result), inout),
            Self::PanicWithInout { info, inout, .. } => (Some(*info), inout),
            Self::Jump(_) => (None, &[]),
        };
        let count = usize::from(first.is_some()) + rest.len();
        (0..count).map(move |index| {
            if index == 0 {
                first.expect("first operand")
            } else {
                rest[index - 1]
            }
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Block {
    id: BlockId,
    parameters: Box<[ResultDef]>,
    instructions: Box<[Instruction]>,
    terminator: Terminator,
}

impl Block {
    pub fn new(
        id: BlockId,
        parameters: impl IntoIterator<Item = ResultDef>,
        instructions: impl IntoIterator<Item = Instruction>,
        terminator: Terminator,
    ) -> Self {
        Self {
            id,
            parameters: parameters.into_iter().collect(),
            instructions: instructions.into_iter().collect(),
            terminator,
        }
    }

    pub const fn id(&self) -> BlockId {
        self.id
    }

    pub fn parameters(&self) -> &[ResultDef] {
        &self.parameters
    }

    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    pub fn terminator(&self) -> &Terminator {
        &self.terminator
    }

    pub fn set_terminator(&mut self, terminator: Terminator) {
        self.terminator = terminator;
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionSignature {
    parameters: Box<[SsaType]>,
    parameter_modes: Box<[RuntimeParameterMode]>,
    parameter_ownerships: Box<[Ownership]>,
    result: SsaType,
}

impl FunctionSignature {
    pub fn new(parameters: impl IntoIterator<Item = SsaType>, result: SsaType) -> Self {
        let parameters = parameters.into_iter().collect::<Box<[_]>>();
        Self {
            parameter_modes: Box::new([]),
            parameter_ownerships: Box::new([]),
            parameters,
            result,
        }
    }

    pub fn with_parameter_metadata(
        mut self,
        modes: impl IntoIterator<Item = RuntimeParameterMode>,
        ownerships: impl IntoIterator<Item = Ownership>,
    ) -> Self {
        self.parameter_modes = modes.into_iter().collect();
        self.parameter_ownerships = ownerships.into_iter().collect();
        self
    }

    pub fn parameters(&self) -> &[SsaType] {
        &self.parameters
    }

    pub fn result(&self) -> &SsaType {
        &self.result
    }

    pub fn parameter_modes(&self) -> &[RuntimeParameterMode] {
        &self.parameter_modes
    }

    pub fn parameter_ownerships(&self) -> &[Ownership] {
        &self.parameter_ownerships
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoweringParameter {
    binder: BinderId,
    ty: SsaType,
    ownership: Ownership,
    mode: RuntimeParameterMode,
}

impl LoweringParameter {
    pub const fn new(binder: BinderId, ty: SsaType, ownership: Ownership) -> Self {
        Self {
            binder,
            ty,
            ownership,
            mode: RuntimeParameterMode::Read,
        }
    }

    pub const fn with_mode(mut self, mode: RuntimeParameterMode) -> Self {
        self.mode = mode;
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoweringSignature {
    parameters: Box<[LoweringParameter]>,
    result: SsaType,
    declared_effects: Box<[Effect]>,
}

impl LoweringSignature {
    pub fn new(
        parameters: impl IntoIterator<Item = LoweringParameter>,
        result: SsaType,
        declared_effects: impl IntoIterator<Item = Effect>,
    ) -> Self {
        let mut declared_effects = declared_effects.into_iter().collect::<Vec<_>>();
        declared_effects.sort();
        declared_effects.dedup();
        Self {
            parameters: parameters.into_iter().collect(),
            result,
            declared_effects: declared_effects.into_boxed_slice(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoweringError {
    Admission(anvl_semantic::AdmissionError),
    UnknownDefinition,
    Signature,
    InvalidNode,
    UnsupportedOperation,
    Verification(VerificationError),
    VerificationMismatch,
}

impl From<VerificationError> for LoweringError {
    fn from(value: VerificationError) -> Self {
        Self::Verification(value)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Function {
    schema: Box<str>,
    subject: DigestDescriptor,
    signature: FunctionSignature,
    declared_effects: Box<[Effect]>,
    source_subjects: Box<[NodeSubject]>,
    blocks: Box<[Block]>,
}

impl Function {
    pub fn new(
        subject: DigestDescriptor,
        signature: FunctionSignature,
        declared_effects: impl IntoIterator<Item = Effect>,
    ) -> Self {
        let mut declared_effects = declared_effects.into_iter().collect::<Vec<_>>();
        declared_effects.sort();
        declared_effects.dedup();
        Self {
            schema: CORE_SSA_SCHEMA.into(),
            subject,
            signature,
            declared_effects: declared_effects.into_boxed_slice(),
            source_subjects: Box::new([]),
            blocks: Box::new([]),
        }
    }

    pub fn blocks(mut self, blocks: impl IntoIterator<Item = Block>) -> Self {
        self.blocks = blocks.into_iter().collect();
        self
    }

    pub fn source_subjects_unverified(
        mut self,
        subjects: impl IntoIterator<Item = NodeSubject>,
    ) -> Self {
        self.source_subjects = subjects.into_iter().collect();
        self
    }

    pub fn blocks_mut(&mut self) -> &mut [Block] {
        &mut self.blocks
    }

    pub fn set_schema_unverified(&mut self, schema: &str) {
        self.schema = schema.into();
    }

    pub fn subject(&self) -> &DigestDescriptor {
        &self.subject
    }

    pub fn signature(&self) -> &FunctionSignature {
        &self.signature
    }

    pub fn declared_effects(&self) -> &[Effect] {
        &self.declared_effects
    }

    pub fn source_subjects(&self) -> &[NodeSubject] {
        &self.source_subjects
    }

    pub fn blocks_ref(&self) -> &[Block] {
        &self.blocks
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SsaLimit {
    Blocks,
    BlockParameters,
    Instructions,
    Values,
    Edges,
    EdgeArguments,
    Operands,
    PathWork,
    /// Nested expressions and blocks. Statements in a row do not nest.
    Depth,
    Provenance,
    Diagnostics,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SsaLimits {
    blocks: usize,
    block_parameters: usize,
    instructions: usize,
    values: usize,
    edges: usize,
    edge_arguments: usize,
    operands: usize,
    path_work: usize,
    provenance: usize,
    diagnostics: usize,
}

impl SsaLimits {
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        blocks: usize,
        block_parameters: usize,
        instructions: usize,
        values: usize,
        edges: usize,
        edge_arguments: usize,
        operands: usize,
        path_work: usize,
        provenance: usize,
        diagnostics: usize,
    ) -> Result<Self, SsaLimit> {
        let values = [
            (blocks, SsaLimit::Blocks),
            (block_parameters, SsaLimit::BlockParameters),
            (instructions, SsaLimit::Instructions),
            (values, SsaLimit::Values),
            (edges, SsaLimit::Edges),
            (edge_arguments, SsaLimit::EdgeArguments),
            (operands, SsaLimit::Operands),
            (path_work, SsaLimit::PathWork),
            (provenance, SsaLimit::Provenance),
            (diagnostics, SsaLimit::Diagnostics),
        ];
        let mut index = 0;
        while index < values.len() {
            if values[index].0 == 0 {
                return Err(values[index].1);
            }
            index += 1;
        }
        Ok(Self {
            blocks,
            block_parameters,
            instructions,
            values: values[3].0,
            edges,
            edge_arguments,
            operands,
            path_work,
            provenance,
            diagnostics,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerificationCode {
    Version,
    Empty,
    EntityId,
    Signature,
    EdgeTarget,
    EdgeId,
    EdgeArity,
    EdgeType,
    ValueDefinition,
    Operation,
    Order,
    Unreachable,
    Dominance,
    Effect,
    Subject,
    Provenance,
    CheckedControl,
    Ownership,
    Access,
}

impl VerificationCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Version => "SSA-VERSION",
            Self::Empty => "SSA-EMPTY",
            Self::EntityId => "SSA-ENTITY-ID",
            Self::Signature => "SSA-SIGNATURE",
            Self::EdgeTarget => "SSA-EDGE-TARGET",
            Self::EdgeId => "SSA-EDGE-ID",
            Self::EdgeArity => "SSA-EDGE-ARITY",
            Self::EdgeType => "SSA-EDGE-TYPE",
            Self::ValueDefinition => "SSA-VALUE-DEFINITION",
            Self::Operation => "SSA-OPERATION",
            Self::Order => "SSA-ORDER",
            Self::Unreachable => "SSA-UNREACHABLE",
            Self::Dominance => "SSA-DOMINANCE",
            Self::Effect => "SSA-EFFECT",
            Self::Subject => "SSA-SUBJECT",
            Self::Provenance => "SSA-PROVENANCE",
            Self::CheckedControl => "SSA-CHECKED-CONTROL",
            Self::Ownership => "SSA-OWNERSHIP",
            Self::Access => "SSA-ACCESS",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VerificationError {
    Invalid(VerificationCode),
    Incomplete(SsaLimit),
}

impl VerificationError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Invalid(code) => code.as_str(),
            Self::Incomplete(_) => "SSA-INCOMPLETE",
        }
    }

    pub fn diagnostic_draft(
        &self,
        key: &str,
        origin: usize,
        completeness: DiagnosticCompleteness,
    ) -> Result<DiagnosticDraft, DiagnosticError> {
        let incident = DiagnosticHash::of_bytes(self.code().as_bytes());
        Ok(DiagnosticDraft::new(
            key,
            "I9001",
            DiagnosticSeverity::Error,
            DiagnosticPhase::Verifier,
            "internal_compiler_error",
            ["ENG-002"],
            origin,
            DiagnosticMessage::new("internal_compiler_error", [])?,
            completeness,
        )?
        .with_facts([Fact::new(FactKind::Incident, FactValue::Subject(incident))?]))
    }
}

#[derive(Clone, Debug)]
pub struct VerifiedFunction {
    nominal_context: Option<Arc<anvl_semantic::CheckedNominalContext>>,
    proof: FunctionProof,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct FunctionProof {
    verification_path_work: usize,
    edge_count: usize,
    value_count: usize,
    instruction_count: usize,
    result_primitive_type: Option<PrimitiveType>,
    parameters_all_read: bool,
    body: Arc<VerifiedBody>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct VerifiedBody {
    function: Function,
    immediate_dominators: Box<[Option<BlockId>]>,
    inferred_effects: Box<[Effect]>,
    referenced_definitions: Box<[DigestDescriptor]>,
    layout_types: Box<[CanonicalType]>,
    primitive_value_types: Box<[Option<PrimitiveType>]>,
}

fn primitive_value_type(ty: &SsaType) -> Option<PrimitiveType> {
    match ty {
        SsaType::Language(CanonicalType::Primitive(p)) => Some(*p),
        SsaType::Checked(t) | SsaType::CheckedCall { result: t, .. } => primitive_value_type(t),
        _ => None,
    }
}

fn collect_layout_types<'a>(
    ty: &'a SsaType,
    known: &mut std::collections::HashSet<&'a CanonicalType>,
    result: &mut Vec<&'a CanonicalType>,
) {
    match ty {
        SsaType::Language(CanonicalType::Primitive(p)) if *p != PrimitiveType::Text => {}
        SsaType::Language(ty) => {
            if known.insert(ty) {
                result.push(ty);
            }
        }
        SsaType::Checked(t) => collect_layout_types(t, known, result),
        SsaType::CheckedCall { result: ty, inout } => {
            collect_layout_types(ty, known, result);
            for ty in inout {
                collect_layout_types(ty, known, result);
            }
        }
        _ => {}
    }
}

#[derive(Clone, Debug)]
pub struct VerifiedProgram {
    stream_charges: Option<Arc<csv_meter::ProgramCharges>>,
    // Set only by the bounded checked linker, never by attaching a context.
    admitted: bool,
    nominal_context: Option<Arc<anvl_semantic::CheckedNominalContext>>,
    entry: DigestDescriptor,
    target_pointer_width: TargetPointerWidth,
    runtime_nominals: Option<RuntimeNominalSubjects>,
    functions: Box<[VerifiedFunction]>,
}

impl VerifiedProgram {
    /// Only the bounded checked re-link releases a lowering trace to native consumers.
    #[doc(hidden)]
    pub fn stream_charges(&self) -> Option<&csv_meter::ProgramCharges> {
        self.stream_charges.as_deref().filter(|_| self.admitted)
    }

    /// Re-admit an owned program without cloning its functions or resetting fuel.
    /// A retained source context is required; raw programs cannot acquire one here.
    pub fn admit(self, budget: &mut anvl_semantic::AdmissionBudget) -> Result<Self, LoweringError> {
        let context = self.nominal_context.ok_or(LoweringError::Admission(
            anvl_semantic::AdmissionError::ContextMismatch,
        ))?;
        let mut admitted = link_program_with_admission(
            self.entry,
            self.target_pointer_width,
            self.runtime_nominals,
            self.functions.into_vec(),
            context,
            budget,
        )?;
        // Re-linking preserves the functions, keyed by subject rather than input order.
        admitted.stream_charges = self.stream_charges;
        Ok(admitted)
    }

    pub fn nominal_context(&self) -> Option<Arc<anvl_semantic::CheckedNominalContext>> {
        self.nominal_context.clone()
    }

    pub fn entry(&self) -> &DigestDescriptor {
        &self.entry
    }

    pub const fn target_pointer_width(&self) -> TargetPointerWidth {
        self.target_pointer_width
    }

    pub fn runtime_nominals(&self) -> Option<&RuntimeNominalSubjects> {
        self.runtime_nominals.as_ref()
    }

    pub fn functions(&self) -> &[VerifiedFunction] {
        &self.functions
    }

    fn function(&self, subject: &DigestDescriptor) -> Option<&VerifiedFunction> {
        self.functions
            .iter()
            .find(|function| function.function().subject() == subject)
    }
}

impl VerifiedFunction {
    // The legacy linker has no caller admission budget. Reuse this function's
    // original verification allowance only for the newly admitted constructor;
    // ordinary operations keep their historical linking behavior.
    fn admit_array_repeats(
        &self,
        target: TargetPointerWidth,
    ) -> Result<(), anvl_semantic::AdmissionError> {
        use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
        if !self.function().blocks_ref().iter().any(|block| {
            block.instructions().iter().any(|instruction| {
                matches!(
                    instruction.operation(),
                    Operation::Pure {
                        operation: PureOperation::ArrayRepeat { .. },
                        ..
                    }
                )
            })
        }) {
            return Ok(());
        }
        let mut budget = AdmissionBudget::new(
            AdmissionLimits::new(
                self.proof.verification_path_work,
                self.proof.verification_path_work,
                MAX_SAFE_LOWERING_DEPTH,
            )
            .expect("verified positive path-work allowance"),
        );
        let mut definitions = BTreeMap::new();
        for block in self.function().blocks_ref() {
            budget.charge(1, false)?;
            for definition in block.parameters() {
                budget.charge(1, false)?;
                definitions.insert(definition.id(), definition);
            }
            for instruction in block.instructions() {
                budget.charge(1, false)?;
                for definition in instruction.results() {
                    budget.charge(1, false)?;
                    definitions.insert(definition.id(), definition);
                }
            }
        }
        for block in self.function().blocks_ref() {
            budget.charge(1, false)?;
            for instruction in block.instructions() {
                budget.charge(1, false)?;
                let Operation::Pure {
                    operation: PureOperation::ArrayRepeat { length },
                    arguments,
                    result_type: SsaType::Language(result),
                } = instruction.operation()
                else {
                    continue;
                };
                let [seed] = arguments.as_ref() else {
                    return Err(AdmissionError::TypeMismatch);
                };
                let Some(SsaType::Language(seed)) =
                    definitions.get(seed).map(|definition| definition.ty())
                else {
                    return Err(AdmissionError::TypeMismatch);
                };
                anvl_runtime::validate_array_repeat_type(
                    result,
                    seed,
                    *length,
                    self.nominal_context.as_deref(),
                    target,
                    &mut budget,
                )?;
            }
        }
        Ok(())
    }

    // An edge dominates a block iff removing that edge makes the block
    // unreachable from entry. This handles shared destinations and bypasses.
    fn edge_dominates(
        &self,
        edge: EdgeId,
        target: BlockId,
        budget: &mut anvl_semantic::AdmissionBudget,
    ) -> Result<bool, anvl_semantic::AdmissionError> {
        budget.charge(1, false)?;
        let mut seen = BTreeSet::from([BlockId::new(0)]);
        let mut pending = std::collections::VecDeque::from([BlockId::new(0)]);
        while let Some(block) = pending.pop_front() {
            if block == target {
                return Ok(false);
            }
            let block = &self.function().blocks_ref()[block.get() as usize];
            let mut index = 0;
            while let Some(next) = block.terminator().edge_at(index) {
                budget.charge(1, false)?;
                index += 1;
                if next.id() != edge && !seen.contains(&next.target()) {
                    budget.charge(1, false)?;
                    seen.insert(next.target());
                    pending.push_back(next.target());
                }
            }
        }
        Ok(true)
    }

    fn value_descends_from(
        &self,
        value: ValueId,
        origin: ValueId,
        budget: &mut anvl_semantic::AdmissionBudget,
    ) -> Result<bool, anvl_semantic::AdmissionError> {
        if value == origin {
            return Ok(true);
        }
        let mut pending = vec![value];
        let mut seen = BTreeSet::new();
        let mut reached = false;
        while let Some(value) = pending.pop() {
            budget.charge(1, false)?;
            if value == origin {
                reached = true;
                continue;
            }
            if !seen.insert(value) {
                continue;
            }
            let mut found = false;
            for block in self.function().blocks_ref() {
                budget.charge(1, false)?;
                if let Some(index) = block
                    .parameters()
                    .iter()
                    .position(|parameter| parameter.id() == value)
                {
                    for predecessor in self.function().blocks_ref() {
                        budget.charge(1, false)?;
                        for edge in predecessor.terminator().edges() {
                            budget.charge(1, false)?;
                            if edge.target() == block.id() {
                                let Some(EdgeArgument::Value(argument)) =
                                    edge.arguments().get(index)
                                else {
                                    return Ok(false);
                                };
                                pending.push(*argument);
                                found = true;
                            }
                        }
                    }
                }
                for instruction in block.instructions() {
                    budget.charge(1, false)?;
                    if instruction
                        .results()
                        .iter()
                        .any(|result| result.id() == value)
                    {
                        if let Operation::Move { value: source } = instruction.operation() {
                            pending.push(*source);
                            found = true;
                        } else {
                            return Ok(false);
                        }
                    }
                }
            }
            if !found {
                return Ok(false);
            }
        }
        Ok(reached)
    }

    /// Read-only pattern evidence for consumers of verified SSA. When tests that
    /// disagree both lead to a block, nothing can reach it. The block then reads
    /// the payload of the nearest test, so look back from the block first.
    pub fn guarded_variant<'a>(
        &'a self,
        base: ValueId,
        block: BlockId,
        prefix: &[PatternStep],
        budget: &mut anvl_semantic::AdmissionBudget,
    ) -> Result<Option<(&'a DigestDescriptor, u32)>, anvl_semantic::AdmissionError> {
        let blocks = self.function().blocks_ref();
        let (before, after) = blocks.split_at((block.get() as usize + 1).min(blocks.len()));
        for guard in before.iter().rev().chain(after) {
            budget.charge(1, false)?;
            let Terminator::Branch {
                condition,
                then_edge,
                ..
            } = guard.terminator()
            else {
                continue;
            };
            for test in guard.instructions() {
                budget.charge(1, false)?;
                if test.results().first().map(ResultDef::id) != Some(*condition) {
                    continue;
                }
                let Operation::Pure {
                    operation: PureOperation::PatternTest { pattern },
                    arguments: tested,
                    ..
                } = test.operation()
                else {
                    continue;
                };
                let [tested] = tested.as_ref() else {
                    continue;
                };
                if !self.value_descends_from(base, *tested, budget)? {
                    continue;
                }
                let selected = pattern_admission::variant_at(pattern, prefix, budget)?;
                if selected.is_some() && self.edge_dominates(then_edge.id(), block, budget)? {
                    return Ok(selected);
                }
            }
        }
        Ok(None)
    }

    /// Check operation relationships against checked declarations. Record
    /// construction/projection, calls and allocation types are implemented here; other nominal operations
    /// remain separate admission work before this route becomes mandatory.
    pub fn admit_operations(
        &self,
        context: &Arc<anvl_semantic::CheckedNominalContext>,
        target: TargetPointerWidth,
        budget: &mut anvl_semantic::AdmissionBudget,
    ) -> Result<(), anvl_semantic::AdmissionError> {
        use anvl_semantic::AdmissionError;
        use anvl_type::CheckedDeclarationShape;
        if context.target_pointer_width() != u16::from(target.bits())
            || self
                .nominal_context
                .as_ref()
                .is_some_and(|bound| !Arc::ptr_eq(bound, context))
        {
            return Err(AdmissionError::ContextMismatch);
        }
        let mut definitions = BTreeMap::new();
        for block in self.function().blocks_ref() {
            budget.charge(1, false)?;
            for definition in block.parameters() {
                budget.charge(1, false)?;
                definitions.insert(definition.id(), definition);
            }
            for instruction in block.instructions() {
                budget.charge(1, false)?;
                for definition in instruction.results() {
                    budget.charge(1, false)?;
                    definitions.insert(definition.id(), definition);
                }
            }
        }
        let value_type = |id: &ValueId| match definitions.get(id).map(|definition| definition.ty())
        {
            Some(SsaType::Language(ty)) => Ok(ty),
            _ => Err(AdmissionError::TypeMismatch),
        };
        for block in self.function().blocks_ref() {
            budget.charge(1, false)?;
            for instruction in block.instructions() {
                budget.charge(1, false)?;
                if let Operation::Constant(Constant::Function {
                    definition,
                    signature,
                    target: value_target,
                }) = instruction.operation()
                {
                    context.validate_closed_type(signature, u16::from(target.bits()), budget)?;
                    let value = RuntimeValue::Function {
                        definition: definition.clone(),
                        signature: signature.clone().into(),
                        target: *value_target,
                    };
                    anvl_runtime::ValidatedValue::validate_untyped(
                        &value, signature, context, target, budget,
                    )?;
                }
                if let Operation::UnpackPattern { value, paths } = instruction.operation() {
                    for (index, (path, result)) in
                        paths.iter().zip(instruction.results()).enumerate()
                    {
                        for other in &paths[..index] {
                            budget.charge(path.len().max(other.len()), false)?;
                            if path.starts_with(other) || other.starts_with(path) {
                                return Err(AdmissionError::TypeMismatch);
                            }
                        }
                        let SsaType::Language(actual) = result.ty() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        pattern_admission::admit_projection(
                            path,
                            value_type(value)?,
                            actual,
                            context,
                            target,
                            budget,
                            |prefix, budget| {
                                self.guarded_variant(*value, block.id(), prefix, budget)
                            },
                        )?;
                    }
                }
                if let Operation::Constant(Constant::Usize { width, .. }) = instruction.operation()
                    && *width != u16::from(target.bits())
                {
                    return Err(AdmissionError::TypeMismatch);
                }
                if let Operation::Checked {
                    operation:
                        checked @ (CheckedOperation::PlaceBounds { path }
                        | CheckedOperation::PlaceUpdate { path }),
                    arguments,
                    result_type,
                    ..
                } = instruction.operation()
                {
                    let update = matches!(checked, CheckedOperation::PlaceUpdate { .. });
                    let count = path
                        .iter()
                        .filter(|step| matches!(step, ProjectionKind::Index))
                        .count();
                    if path.is_empty() || arguments.len() != 1 + count + usize::from(update) {
                        return Err(AdmissionError::TypeMismatch);
                    }
                    let root = value_type(&arguments[0])?;
                    context.validate_closed_type(root, u16::from(target.bits()), budget)?;
                    let leaf = projection_type(root, path, Some(context.as_ref()), budget)?;
                    for index in &arguments[1..1 + count] {
                        context.compare_closed_types(
                            value_type(index)?,
                            &CanonicalType::Primitive(PrimitiveType::Usize),
                            u16::from(target.bits()),
                            budget,
                        )?;
                    }
                    if update {
                        context.compare_closed_types(
                            value_type(arguments.last().unwrap())?,
                            &leaf,
                            u16::from(target.bits()),
                            budget,
                        )?;
                        if !context.is_copy_type_at_depth(
                            root,
                            u16::from(target.bits()),
                            budget,
                            1,
                        )? {
                            return Err(AdmissionError::TypeMismatch);
                        }
                    }
                    let expected = if update {
                        root.clone()
                    } else {
                        CanonicalType::Primitive(PrimitiveType::Unit)
                    };
                    let SsaType::Language(actual) = result_type else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    context.compare_closed_types(
                        actual,
                        &expected,
                        u16::from(target.bits()),
                        budget,
                    )?;
                    continue;
                }
                if let Operation::Checked {
                    operation: checked @ (CheckedOperation::Bounds | CheckedOperation::ArrayUpdate),
                    arguments,
                    result_type,
                    ..
                } = instruction.operation()
                {
                    let update = matches!(checked, CheckedOperation::ArrayUpdate);
                    if arguments.len() != if update { 3 } else { 2 } {
                        return Err(AdmissionError::TypeMismatch);
                    }
                    let base = value_type(&arguments[0])?;
                    context.validate_closed_type(base, u16::from(target.bits()), budget)?;
                    let CanonicalType::Array { element, .. } = base else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    // ARR-001: the index is usize, without implicit conversion.
                    context.compare_closed_types(
                        value_type(&arguments[1])?,
                        &CanonicalType::Primitive(PrimitiveType::Usize),
                        u16::from(target.bits()),
                        budget,
                    )?;
                    let SsaType::Language(actual) = result_type else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    if update {
                        context.compare_closed_types_at_depth(
                            value_type(&arguments[2])?,
                            element,
                            u16::from(target.bits()),
                            budget,
                            2,
                        )?;
                        context.compare_closed_types(
                            actual,
                            base,
                            u16::from(target.bits()),
                            budget,
                        )?;
                    } else {
                        context.compare_closed_types_at_depth(
                            actual,
                            element,
                            u16::from(target.bits()),
                            budget,
                            2,
                        )?;
                    }
                    continue;
                }
                if let Operation::Allocate {
                    operation,
                    arguments,
                    result_type,
                } = instruction.operation()
                {
                    let SsaType::Language(result_type) = result_type else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    context.validate_closed_type(result_type, u16::from(target.bits()), budget)?;
                    let success = if operation.is_fallible() {
                        let CanonicalType::Nominal { symbol, arguments } = result_type else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let [success, error] = arguments.as_ref() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let CanonicalType::Nominal {
                            symbol: error_symbol,
                            arguments: error_arguments,
                        } = error
                        else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        if !context.is_builtin_nominal(symbol, "Result")
                            || !context.is_builtin_nominal(error_symbol, "AllocError")
                            || !error_arguments.is_empty()
                        {
                            return Err(AdmissionError::TypeMismatch);
                        }
                        success
                    } else {
                        result_type
                    };
                    let depth = if operation.is_fallible() { 2 } else { 1 };
                    match operation {
                        AllocationOperation::Box | AllocationOperation::TryBox => {
                            let CanonicalType::Nominal {
                                symbol,
                                arguments: type_arguments,
                            } = success
                            else {
                                return Err(AdmissionError::TypeMismatch);
                            };
                            let ([argument], [inner]) =
                                (arguments.as_ref(), type_arguments.as_ref())
                            else {
                                return Err(AdmissionError::TypeMismatch);
                            };
                            if !context.is_builtin_box(symbol) {
                                return Err(AdmissionError::TypeMismatch);
                            }
                            context.compare_closed_types_at_depth(
                                value_type(argument)?,
                                inner,
                                u16::from(target.bits()),
                                budget,
                                depth + 1,
                            )?;
                        }
                        AllocationOperation::TextFromChar
                        | AllocationOperation::TextClone
                        | AllocationOperation::TryTextClone
                        | AllocationOperation::TextConcat
                        | AllocationOperation::TryTextConcat => {
                            let count = if matches!(
                                operation,
                                AllocationOperation::TextConcat
                                    | AllocationOperation::TryTextConcat
                            ) {
                                2
                            } else {
                                1
                            };
                            if arguments.len() != count
                                || !matches!(success, CanonicalType::Primitive(PrimitiveType::Text))
                            {
                                return Err(AdmissionError::TypeMismatch);
                            }
                            let operand = if *operation == AllocationOperation::TextFromChar {
                                &CanonicalType::Primitive(PrimitiveType::Char)
                            } else {
                                success
                            };
                            for argument in arguments {
                                context.compare_closed_types_at_depth(
                                    value_type(argument)?,
                                    operand,
                                    u16::from(target.bits()),
                                    budget,
                                    depth,
                                )?;
                            }
                        }
                        AllocationOperation::TextSlice => {
                            let option = |symbol| context.is_builtin_nominal(symbol, "Option");
                            if arguments.len() != 3
                                || !matches!(result_type, CanonicalType::Nominal { symbol, arguments }
                                    if option(symbol) && arguments.as_ref() == [TEXT])
                            {
                                return Err(AdmissionError::TypeMismatch);
                            }
                            for (argument, operand) in arguments.iter().zip([TEXT, USIZE, USIZE]) {
                                context.compare_closed_types_at_depth(
                                    value_type(argument)?,
                                    &operand,
                                    u16::from(target.bits()),
                                    budget,
                                    depth,
                                )?;
                            }
                        }
                    }
                    continue;
                }
                let call = match instruction.operation() {
                    Operation::Call {
                        callee,
                        arguments,
                        argument_modes,
                        access_tokens,
                        result_type,
                        effects,
                    } => Some((
                        callee,
                        arguments,
                        argument_modes,
                        access_tokens,
                        result_type,
                        effects,
                        false,
                    )),
                    Operation::Checked {
                        operation: CheckedOperation::Call { callee, effects },
                        arguments,
                        argument_modes,
                        access_tokens,
                        result_type,
                        ..
                    } => Some((
                        callee,
                        arguments,
                        argument_modes,
                        access_tokens,
                        result_type,
                        effects,
                        true,
                    )),
                    _ => None,
                };
                if let Some((callee, arguments, modes, tokens, result_type, effects, checked)) =
                    call
                {
                    budget.charge(1, false)?;
                    budget.charge(1, false)?;
                    let Some(CanonicalType::Function {
                        parameters,
                        result,
                        effects: expected_effects,
                    }) = context.function_type(callee)
                    else {
                        return Err(AdmissionError::ContextMismatch);
                    };
                    if arguments.len() != parameters.len()
                        || modes.len() != parameters.len()
                        || tokens.len() != parameters.len()
                        || effects.as_ref() != expected_effects.as_ref()
                        || effects.contains(&Effect::Panic) != checked
                    {
                        return Err(AdmissionError::TypeMismatch);
                    }
                    for (((argument, mode), token), expected) in
                        arguments.iter().zip(modes).zip(tokens).zip(parameters)
                    {
                        context.compare_closed_types_at_depth(
                            value_type(argument)?,
                            &expected.ty,
                            u16::from(target.bits()),
                            budget,
                            2,
                        )?;
                        budget.charge(2, false)?;
                        let expected_mode = match expected.mode {
                            anvl_type::ParameterMode::Read => RuntimeParameterMode::Read,
                            anvl_type::ParameterMode::Write => RuntimeParameterMode::Inout,
                            anvl_type::ParameterMode::Take => RuntimeParameterMode::Take,
                        };
                        if *mode != expected_mode
                            || match mode {
                                RuntimeParameterMode::Inout => !token.is_some_and(|id| {
                                    definitions.get(&id).is_some_and(|definition| {
                                        definition.ty() == &SsaType::AccessToken
                                    })
                                }),
                                RuntimeParameterMode::Read | RuntimeParameterMode::Take => {
                                    token.is_some()
                                }
                            }
                        {
                            return Err(AdmissionError::TypeMismatch);
                        }
                    }
                    let SsaType::Language(actual_result) = result_type else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    context.compare_closed_types_at_depth(
                        actual_result,
                        result,
                        u16::from(target.bits()),
                        budget,
                        2,
                    )?;
                    continue;
                }
                let Operation::Pure {
                    operation,
                    arguments,
                    result_type,
                } = instruction.operation()
                else {
                    continue;
                };
                match operation {
                    PureOperation::Unbox | PureOperation::Contents => {
                        let [base] = arguments.as_ref() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        if !matches!(value_type(base)?, CanonicalType::Nominal { symbol, .. } if context.is_builtin_nominal(symbol, "Box"))
                        {
                            return Err(AdmissionError::TypeMismatch);
                        }
                    }
                    PureOperation::TextQuery {
                        operation,
                        target: query_target,
                    } => {
                        if *query_target != target {
                            return Err(AdmissionError::ContextMismatch);
                        }
                        if let anvl_runtime::TextQuery::ScalarAt { definition } = operation
                            && (context.builtin_subject("Option") != Some(definition)
                                || !matches!(result_type, SsaType::Language(CanonicalType::Nominal { symbol, .. }) if context.is_builtin_nominal(symbol,"Option")))
                        {
                            return Err(AdmissionError::TypeMismatch);
                        }
                    }
                    PureOperation::ArrayRepeat { length } => {
                        let [seed] = arguments.as_ref() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let SsaType::Language(result) = result_type else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        anvl_runtime::validate_array_repeat_type(
                            result,
                            value_type(seed)?,
                            *length,
                            Some(context.as_ref()),
                            target,
                            budget,
                        )?;
                    }
                    PureOperation::PatternTest { pattern } => {
                        let [base] = arguments.as_ref() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        pattern_admission::admit(
                            pattern,
                            value_type(base)?,
                            context,
                            target,
                            budget,
                        )?;
                    }
                    PureOperation::PatternProject { path }
                    | PureOperation::PatternBorrow { path } => {
                        let Some(base) = arguments.first() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let SsaType::Language(actual) = result_type else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        pattern_admission::admit_projection(
                            path,
                            value_type(base)?,
                            actual,
                            context,
                            target,
                            budget,
                            |prefix, budget| {
                                self.guarded_variant(*base, block.id(), prefix, budget)
                            },
                        )?;
                    }
                    PureOperation::Convert(conversion) => {
                        let SsaType::Language(result) = result_type else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        if arguments.len() != 1
                            || !conversion.matches_types(value_type(&arguments[0])?, result)
                            || !conversion.matches_context(Some(context))
                        {
                            return Err(AdmissionError::TypeMismatch);
                        }
                    }
                    PureOperation::Tuple | PureOperation::Array => {
                        let SsaType::Language(ty) = result_type else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        // Empty arrays still have a declared element type.
                        context.validate_closed_type(ty, u16::from(target.bits()), budget)?;
                        match (operation, ty) {
                            (PureOperation::Tuple, CanonicalType::Tuple(elements))
                                if elements.len() == arguments.len() => {}
                            (PureOperation::Array, CanonicalType::Array { length, .. })
                                if usize::try_from(*length) == Ok(arguments.len()) => {}
                            _ => return Err(AdmissionError::TypeMismatch),
                        }
                        for (index, argument) in arguments.iter().enumerate() {
                            let expected = match ty {
                                CanonicalType::Tuple(elements) => &elements[index],
                                CanonicalType::Array { element, .. } => element,
                                _ => return Err(AdmissionError::TypeMismatch),
                            };
                            context.compare_closed_types_at_depth(
                                value_type(argument)?,
                                expected,
                                u16::from(target.bits()),
                                budget,
                                2,
                            )?;
                        }
                    }
                    PureOperation::ConstructVariant {
                        definition,
                        variant_ordinal,
                    } => {
                        let SsaType::Language(ty) = result_type else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        context.validate_closed_type(ty, u16::from(target.bits()), budget)?;
                        budget.charge(1, true)?;
                        let CanonicalType::Nominal {
                            symbol,
                            arguments: type_arguments,
                        } = ty
                        else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let declaration = context
                            .declaration(symbol)
                            .ok_or(AdmissionError::TypeMismatch)?;
                        if definition != declaration.subject() {
                            return Err(AdmissionError::TypeMismatch);
                        }
                        let CheckedDeclarationShape::Enum(variants) = declaration.shape() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let (_, payload) = variants
                            .get(*variant_ordinal as usize)
                            .ok_or(AdmissionError::TypeMismatch)?;
                        use anvl_type::CheckedDeclarationPayload;
                        if matches!(payload, CheckedDeclarationPayload::Unit) {
                            if !arguments.is_empty() {
                                return Err(AdmissionError::TypeMismatch);
                            }
                            continue;
                        }
                        let [argument] = arguments.as_ref() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let actual = value_type(argument)?;
                        let unary = matches!(payload, CheckedDeclarationPayload::Tuple(fields) if fields.len() == 1);
                        let (actual_fields, depth) = if unary {
                            (std::slice::from_ref(actual), 2)
                        } else {
                            budget.charge(2, false)?;
                            let CanonicalType::Tuple(fields) = actual else {
                                return Err(AdmissionError::TypeMismatch);
                            };
                            (fields.as_ref(), 3)
                        };
                        let length = match payload {
                            CheckedDeclarationPayload::Tuple(fields) => fields.len(),
                            CheckedDeclarationPayload::Record(fields) => fields.len(),
                            CheckedDeclarationPayload::Unit => unreachable!(),
                        };
                        if actual_fields.len() != length {
                            return Err(AdmissionError::TypeMismatch);
                        }
                        for (index, actual) in actual_fields.iter().enumerate() {
                            let template = match payload {
                                CheckedDeclarationPayload::Tuple(fields) => &fields[index],
                                CheckedDeclarationPayload::Record(fields) => &fields[index].1,
                                CheckedDeclarationPayload::Unit => unreachable!(),
                            };
                            let expected = context.instantiate_closed_type_at_depth(
                                template,
                                type_arguments,
                                u16::from(target.bits()),
                                budget,
                                depth,
                            )?;
                            context.compare_closed_types_at_depth(
                                actual,
                                &expected,
                                u16::from(target.bits()),
                                budget,
                                depth,
                            )?;
                        }
                    }
                    PureOperation::ConstructRecord {
                        definition,
                        field_ordinals,
                    } => {
                        let SsaType::Language(result_type) = result_type else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        context.validate_closed_type(
                            result_type,
                            u16::from(target.bits()),
                            budget,
                        )?;
                        let CanonicalType::Nominal {
                            symbol,
                            arguments: type_arguments,
                        } = result_type
                        else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let declaration = context
                            .declaration(symbol)
                            .ok_or(AdmissionError::TypeMismatch)?;
                        let CheckedDeclarationShape::Record(fields) = declaration.shape() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        if definition != declaration.subject()
                            || fields.len() != arguments.len()
                            || field_ordinals.len() != fields.len()
                        {
                            return Err(AdmissionError::TypeMismatch);
                        }
                        let mut seen = BTreeSet::new();
                        for (ordinal, argument) in field_ordinals.iter().zip(arguments) {
                            budget.charge(1, false)?;
                            let index = usize::try_from(*ordinal)
                                .map_err(|_| AdmissionError::TypeMismatch)?;
                            let (_, template) =
                                fields.get(index).ok_or(AdmissionError::TypeMismatch)?;
                            if !seen.insert(*ordinal) {
                                return Err(AdmissionError::TypeMismatch);
                            }
                            let expected = context.instantiate_closed_type(
                                template,
                                type_arguments,
                                u16::from(target.bits()),
                                budget,
                            )?;
                            context.compare_closed_types(
                                value_type(argument)?,
                                &expected,
                                u16::from(target.bits()),
                                budget,
                            )?;
                        }
                    }
                    PureOperation::ProjectField { field_ordinal } => {
                        let [base] = arguments.as_ref() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let base = value_type(base)?;
                        context.validate_closed_type(base, u16::from(target.bits()), budget)?;
                        let CanonicalType::Nominal {
                            symbol,
                            arguments: type_arguments,
                        } = base
                        else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let declaration = context
                            .declaration(symbol)
                            .ok_or(AdmissionError::TypeMismatch)?;
                        let CheckedDeclarationShape::Record(fields) = declaration.shape() else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let (_, template) = fields
                            .get(
                                usize::try_from(*field_ordinal)
                                    .map_err(|_| AdmissionError::TypeMismatch)?,
                            )
                            .ok_or(AdmissionError::TypeMismatch)?;
                        let expected = context.instantiate_closed_type(
                            template,
                            type_arguments,
                            u16::from(target.bits()),
                            budget,
                        )?;
                        let SsaType::Language(result_type) = result_type else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        context.compare_closed_types(
                            result_type,
                            &expected,
                            u16::from(target.bits()),
                            budget,
                        )?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Validate every stored type, not just reachable/executed expressions.
    /// Constructor, projection and other operation relationships are checked
    /// separately; this rejects open or unregistered nominal type expressions.
    pub fn admit_internal_types(
        &self,
        context: &Arc<anvl_semantic::CheckedNominalContext>,
        target: TargetPointerWidth,
        budget: &mut anvl_semantic::AdmissionBudget,
    ) -> Result<(), anvl_semantic::AdmissionError> {
        if context.target_pointer_width() != u16::from(target.bits())
            || self
                .nominal_context
                .as_ref()
                .is_some_and(|bound| !Arc::ptr_eq(bound, context))
        {
            return Err(anvl_semantic::AdmissionError::ContextMismatch);
        }
        for block in self.function().blocks_ref() {
            budget.charge(1, false)?;
            for parameter in block.parameters() {
                if !parameter.ty().admit_closed(
                    context,
                    target,
                    budget,
                    parameter.ownership() == Ownership::Copy,
                )? {
                    return Err(anvl_semantic::AdmissionError::TypeMismatch);
                }
            }
            for instruction in block.instructions() {
                budget.charge(1, false)?;
                for result in instruction.results() {
                    if !result.ty().admit_closed(
                        context,
                        target,
                        budget,
                        result.ownership() == Ownership::Copy,
                    )? {
                        return Err(anvl_semantic::AdmissionError::TypeMismatch);
                    }
                }
                match instruction.operation() {
                    Operation::Checked { result_type, .. }
                    | Operation::Pure { result_type, .. }
                    | Operation::Allocate { result_type, .. }
                    | Operation::Call { result_type, .. }
                    | Operation::HostCall { result_type, .. } => {
                        result_type.admit_closed(context, target, budget, false)?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Validate the signature against its exact checked definition with caller
    /// fuel. This does not attach a context or validate the function's operations.
    pub fn admit_signature(
        &self,
        context: &Arc<anvl_semantic::CheckedNominalContext>,
        target: TargetPointerWidth,
        budget: &mut anvl_semantic::AdmissionBudget,
    ) -> Result<(), anvl_semantic::AdmissionError> {
        use anvl_semantic::AdmissionError;
        if context.target_pointer_width() != u16::from(target.bits())
            || self
                .nominal_context
                .as_ref()
                .is_some_and(|bound| !Arc::ptr_eq(bound, context))
        {
            return Err(AdmissionError::ContextMismatch);
        }
        let Some(CanonicalType::Function {
            parameters,
            result,
            effects,
        }) = context.function_type(self.function().subject())
        else {
            return Err(AdmissionError::ContextMismatch);
        };
        budget.charge(1, false)?;
        budget.charge(1, false)?;
        let signature = self.function().signature();
        let parameter_copy = context
            .function_parameter_copy(self.function().subject())
            .ok_or(AdmissionError::ContextMismatch)?;
        if signature.parameters().len() != parameters.len()
            || self.function().declared_effects() != effects.as_ref()
        {
            return Err(AdmissionError::TypeMismatch);
        }
        for (index, (actual, expected)) in signature.parameters().iter().zip(parameters).enumerate()
        {
            let SsaType::Language(actual) = actual else {
                return Err(AdmissionError::TypeMismatch);
            };
            context.compare_closed_types_at_depth(
                actual,
                &expected.ty,
                u16::from(target.bits()),
                budget,
                2,
            )?;
            budget.charge(2, false)?;
            let ownership = if *parameter_copy
                .get(index)
                .ok_or(AdmissionError::ContextMismatch)?
            {
                Ownership::Copy
            } else {
                Ownership::Affine
            };
            // Structural verification aligns explicit signature metadata with
            // entry parameters. Legacy signatures have no metadata, so check
            // the actual entry parameter instead of assuming Copy.
            if self.function().blocks_ref()[0].parameters()[index].ownership() != ownership {
                return Err(AdmissionError::TypeMismatch);
            }
            let mode = match expected.mode {
                anvl_type::ParameterMode::Read => RuntimeParameterMode::Read,
                anvl_type::ParameterMode::Write => RuntimeParameterMode::Inout,
                anvl_type::ParameterMode::Take => RuntimeParameterMode::Take,
            };
            if signature
                .parameter_modes()
                .get(index)
                .copied()
                .unwrap_or(RuntimeParameterMode::Read)
                != mode
            {
                return Err(AdmissionError::TypeMismatch);
            }
        }
        let SsaType::Language(actual_result) = signature.result() else {
            return Err(AdmissionError::TypeMismatch);
        };
        context.compare_closed_types_at_depth(
            actual_result,
            result,
            u16::from(target.bits()),
            budget,
            2,
        )
    }

    pub fn function(&self) -> &Function {
        &self.proof.body.function
    }

    pub const fn value_count(&self) -> usize {
        self.proof.value_count
    }
    pub const fn instruction_count(&self) -> usize {
        self.proof.instruction_count
    }
    pub fn referenced_definitions(&self) -> &[DigestDescriptor] {
        &self.proof.body.referenced_definitions
    }
    pub fn layout_types(&self) -> &[CanonicalType] {
        &self.proof.body.layout_types
    }
    pub fn primitive_value_types(&self) -> &[Option<PrimitiveType>] {
        &self.proof.body.primitive_value_types
    }
    pub fn primitive_parameter_types(&self) -> &[Option<PrimitiveType>] {
        &self.primitive_value_types()[..self.function().signature.parameters.len()]
    }
    pub const fn result_primitive_type(&self) -> Option<PrimitiveType> {
        self.proof.result_primitive_type
    }
    pub fn parameter_mode(&self, ordinal: usize) -> RuntimeParameterMode {
        if self.proof.parameters_all_read {
            RuntimeParameterMode::Read
        } else {
            self.function()
                .signature
                .parameter_modes
                .get(ordinal)
                .copied()
                .unwrap_or(RuntimeParameterMode::Read)
        }
    }

    pub fn block_count(&self) -> usize {
        self.function().blocks.len()
    }

    pub const fn edge_count(&self) -> usize {
        self.proof.edge_count
    }

    pub fn immediate_dominator(&self, block: BlockId) -> Option<BlockId> {
        usize::try_from(block.get())
            .ok()
            .and_then(|index| self.proof.body.immediate_dominators.get(index))
            .copied()
            .flatten()
    }

    pub fn inferred_effects(&self) -> &[Effect] {
        &self.proof.body.inferred_effects
    }
}

#[derive(Clone)]
struct DraftBlock {
    parameters: Vec<ResultDef>,
    instructions: Vec<Instruction>,
    terminator: Option<Terminator>,
}

enum CompileFlow<T = ValueId> {
    Open(BlockId, T),
    Terminated,
}

// Private reservations share control-flow transport with source bindings, but
// cannot collide with source BinderIds or appear in the semantic graph.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum LoweringBinding {
    Source(BinderId),
    Reservation(ValueId),
    Temporary(ValueId),
}

type LoweringEnvironment = BTreeMap<LoweringBinding, ValueId>;

enum LoweringCallee {
    Direct(DigestDescriptor),
    Indirect(CanonicalType),
}

impl LoweringCallee {
    fn checked(self, effects: Box<[Effect]>) -> CheckedOperation {
        match self {
            Self::Direct(callee) => CheckedOperation::Call { callee, effects },
            Self::Indirect(signature) => CheckedOperation::IndirectCall { signature, effects },
        }
    }
    fn unchecked(
        self,
        arguments: Box<[ValueId]>,
        argument_modes: Box<[RuntimeParameterMode]>,
        access_tokens: Box<[Option<ValueId>]>,
        result_type: SsaType,
        effects: Box<[Effect]>,
    ) -> Operation {
        match self {
            Self::Direct(callee) => Operation::Call {
                callee,
                arguments,
                argument_modes,
                access_tokens,
                result_type,
                effects,
            },
            Self::Indirect(signature) => Operation::IndirectCall {
                signature,
                arguments,
                argument_modes,
                access_tokens,
                result_type,
                effects,
            },
        }
    }
}

/// Variables that hold a value when a loop starts and none when it repeats.
/// Nothing may read them before the loop assigns them, so that first value
/// goes before the loop. Only lowering the body shows which ones they are.
type SpentByLoop = BTreeSet<(NodeIndex, LoweringBinding)>;

#[derive(Clone)]
struct LoopContext {
    node: NodeIndex,
    header: BlockId,
    binders: Box<[LoweringBinding]>,
    // The number that a `for` loop is at, the last parameter of `header`.
    counter: Option<ValueId>,
    cleanup_depth: usize,
    // Each `break`, with its result and what is still bound there.
    exits: Vec<LoopExit>,
}

/// What decides whether a loop runs its body again.
enum Repeats {
    While(NodeIndex),
    For {
        binder: Option<BinderId>,
        start: NodeIndex,
        end: NodeIndex,
    },
}

type LoopExit = (BlockId, ValueId, LoweringEnvironment);

#[derive(Clone)]
struct ReturnFinalizer {
    block: BlockId,
    result: ValueId,
    inout: Box<[ValueId]>,
    retained: Box<[(LoweringBinding, ValueId)]>,
}

impl<T> CompileFlow<T> {
    fn open(self) -> Result<(BlockId, T), LoweringError> {
        match self {
            Self::Open(block, value) => Ok((block, value)),
            Self::Terminated => Err(LoweringError::InvalidNode),
        }
    }
}

struct Lowerer<'graph> {
    csv: Option<Box<csv_meter::Trace>>,
    graph: &'graph ExecutableGraph,
    result_type: SsaType,
    blocks: Vec<DraftBlock>,
    next_value: u32,
    block_parameters: usize,
    limits: SsaLimits,
    value_sites: Vec<Option<(DefinitionSite, usize)>>,
    checked_success_origins: Vec<Option<ValueId>>,
    work: anvl_semantic::AdmissionBudget,
    loops: Vec<LoopContext>,
    spent: Rc<RefCell<SpentByLoop>>,
    source_subjects: BTreeMap<u32, NodeSubject>,
    cleanup_scopes: Vec<LoweringBinding>,
    // Variables in the order they were assigned.
    writes: Vec<BinderId>,
    // Variables that this function receives or passes on by `inout`.
    inout_places: BTreeSet<BinderId>,
    entry_inout: Box<[BinderId]>,
    entry_inout_types: Box<[(SsaType, Ownership)]>,
    return_finalizer: Option<ReturnFinalizer>,
    // Blocks that nothing leads to. `finish` leaves them out.
    unused: BTreeSet<usize>,
}

struct LoweredBody {
    csv: Option<Box<csv_meter::Trace>>,
    blocks: Box<[Block]>,
    source_subjects: Box<[NodeSubject]>,
}

enum InoutTarget {
    Whole(BinderId),
    ProjectedCopy {
        root: BinderId,
        path: Box<[ProjectionKind]>,
        indices: Box<[ValueId]>,
    },
    ProjectedOwnedCopySlot {
        root: BinderId,
        field_prefix: Box<[u32]>,
        tail_path: Box<[ProjectionKind]>,
        indices: Box<[ValueId]>,
    },
    ProjectedOwnedUnpacked,
}

enum OwnedFieldNode {
    Lent {
        inout_ordinal: usize,
    },
    Sibling {
        slot: SiblingSlot,
    },
    Record {
        definition: DigestDescriptor,
        ty: CanonicalType,
        fields: Box<[OwnedFieldNode]>,
    },
}

enum SiblingSlot {
    Copy(ValueId),
    Affine(LoweringBinding),
}

struct UnpackedOwnedRoot {
    root: BinderId,
    tree: OwnedFieldNode,
}

/// Take the open end of an expression. If it left the function or loop,
/// nothing after it runs, so the enclosing expression ends there too.
macro_rules! open_flow {
    ($flow:expr) => {
        match $flow {
            CompileFlow::Open(block, value) => (block, value),
            CompileFlow::Terminated => return Ok(CompileFlow::Terminated),
        }
    };
}

impl<'graph> Lowerer<'graph> {
    fn new(
        graph: &'graph ExecutableGraph,
        limits: SsaLimits,
        entry_inout: impl IntoIterator<Item = BinderId>,
        result_type: SsaType,
    ) -> Self {
        Self {
            graph,
            result_type,
            csv: None,
            blocks: vec![DraftBlock {
                parameters: Vec::new(),
                instructions: Vec::new(),
                terminator: None,
            }],
            next_value: 0,
            block_parameters: 0,
            limits,
            value_sites: Vec::new(),
            checked_success_origins: Vec::new(),
            work: anvl_semantic::AdmissionBudget::new(
                anvl_semantic::AdmissionLimits::new(
                    limits.path_work,
                    limits.path_work,
                    MAX_SAFE_LOWERING_DEPTH,
                )
                .expect("validated positive lowering limits"),
            ),
            loops: Vec::new(),
            spent: Rc::default(),
            source_subjects: BTreeMap::new(),
            cleanup_scopes: Vec::new(),
            writes: Vec::new(),
            inout_places: BTreeSet::new(),
            entry_inout: entry_inout.into_iter().collect(),
            entry_inout_types: Box::default(),
            return_finalizer: None,
            unused: BTreeSet::new(),
        }
    }

    fn terminal_inout(
        &self,
        environment: &LoweringEnvironment,
    ) -> Result<Box<[ValueId]>, LoweringError> {
        self.entry_inout
            .iter()
            .map(|binder| {
                environment
                    .get(&LoweringBinding::Source(binder.clone()))
                    .copied()
                    .ok_or(LoweringError::Signature)
            })
            .collect::<Result<Box<[_]>, _>>()
    }

    fn return_terminator(
        &self,
        result: ValueId,
        environment: &LoweringEnvironment,
    ) -> Result<Terminator, LoweringError> {
        let inout = self.terminal_inout(environment)?;
        if let Some(finalizer) = &self.return_finalizer {
            return Ok(Terminator::Jump(Edge::new(
                EdgeId::new(0),
                finalizer.block,
                std::iter::once(EdgeArgument::Value(result))
                    .chain(inout.into_iter().map(EdgeArgument::Value))
                    .chain(
                        finalizer
                            .retained
                            .iter()
                            .map(|(binder, _)| {
                                environment
                                    .get(binder)
                                    .copied()
                                    .map(EdgeArgument::Value)
                                    .ok_or(LoweringError::Signature)
                            })
                            .collect::<Result<Vec<_>, _>>()?,
                    ),
            )));
        }
        Ok(if inout.is_empty() {
            Terminator::Return(result)
        } else {
            Terminator::ReturnWithInout { result, inout }
        })
    }

    fn panic_terminator(
        &self,
        info: ValueId,
        environment: &LoweringEnvironment,
    ) -> Result<Terminator, LoweringError> {
        if self.entry_inout.is_empty() {
            return Ok(Terminator::Panic(info));
        }
        let (mut inout, mut empty) = (Vec::new(), Vec::new());
        for (ordinal, binder) in self.entry_inout.iter().enumerate() {
            match environment.get(&LoweringBinding::Source(binder.clone())) {
                Some(value) => inout.push(*value),
                None => empty.push(
                    u32::try_from(ordinal)
                        .map_err(|_| VerificationError::Incomplete(SsaLimit::Values))?,
                ),
            }
        }
        Ok(Terminator::PanicWithInout {
            info,
            inout: inout.into_boxed_slice(),
            empty: empty.into_boxed_slice(),
        })
    }

    fn emit_return_cleanup(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        result: ValueId,
        environment: &LoweringEnvironment,
    ) -> Result<(), LoweringError> {
        let mut cleanup = environment.clone();
        cleanup.retain(|binder, value| {
            *value != result
                && self.return_finalizer.as_ref().is_none_or(|finalizer| {
                    !finalizer
                        .retained
                        .iter()
                        .any(|(retained, _)| retained == binder)
                })
        });
        self.emit_scope_cleanup(block, node, &cleanup, 0)
    }

    fn charge(&mut self) -> Result<(), LoweringError> {
        self.work
            .charge(1, false)
            .map_err(|_| VerificationError::Incomplete(SsaLimit::PathWork).into())
    }

    fn checked_ownership(
        &mut self,
        ty: &SsaType,
        requested: Ownership,
    ) -> Result<Ownership, LoweringError> {
        if requested == Ownership::Affine {
            return Ok(requested);
        }
        let Some(context) = self.graph.nominal_context() else {
            return Ok(requested);
        };
        let copy = ty
            .admit_closed(
                &context,
                self.graph.target_pointer_width(),
                &mut self.work,
                true,
            )
            .map_err(|error| match error {
                anvl_semantic::AdmissionError::Limit(_) => {
                    LoweringError::Verification(VerificationError::Incomplete(SsaLimit::PathWork))
                }
                error => LoweringError::Admission(error),
            })?;
        Ok(if copy {
            Ownership::Copy
        } else {
            Ownership::Affine
        })
    }

    fn value(&mut self, ty: SsaType, ownership: Ownership) -> Result<ResultDef, LoweringError> {
        let ownership = self.checked_ownership(&ty, ownership)?;
        // The verifier applies the exact limit. Stop long before the memory runs out.
        if self.value_sites.len() / 2 > self.limits.values {
            return Err(VerificationError::Incomplete(SsaLimit::Values).into());
        }
        let id = ValueId::new(self.next_value);
        self.next_value = self
            .next_value
            .checked_add(1)
            .ok_or(VerificationError::Incomplete(SsaLimit::Values))?;
        self.value_sites.push(None);
        self.checked_success_origins.push(None);
        Ok(ResultDef::new(id, ty, ownership))
    }

    fn new_block(
        &mut self,
        parameter: Option<(SsaType, Ownership)>,
    ) -> Result<BlockId, LoweringError> {
        let id = u32::try_from(self.blocks.len())
            .map(BlockId::new)
            .map_err(|_| VerificationError::Incomplete(SsaLimit::Blocks))?;
        let parameters: Vec<_> = parameter
            .map(|(ty, ownership)| self.value(ty, ownership))
            .transpose()?
            .into_iter()
            .collect();
        for (ordinal, parameter) in parameters.iter().enumerate() {
            self.value_sites[parameter.id.get() as usize] = Some((
                DefinitionSite {
                    block: id.get() as usize,
                    instruction: None,
                },
                ordinal,
            ));
        }
        self.blocks.push(DraftBlock {
            parameters,
            instructions: Vec::new(),
            terminator: None,
        });
        Ok(id)
    }

    fn add_parameter(
        &mut self,
        block: BlockId,
        ty: SsaType,
        ownership: Ownership,
    ) -> Result<ValueId, LoweringError> {
        // Each call passes every owned variable on, so these can grow with the
        // square of a function's length.
        self.block_parameters += 1;
        if self.block_parameters / 2 > self.limits.block_parameters {
            return Err(VerificationError::Incomplete(SsaLimit::BlockParameters).into());
        }
        let parameter = self.value(ty, ownership)?;
        let id = parameter.id;
        let ordinal = self.block_mut(block)?.parameters.len();
        self.block_mut(block)?.parameters.push(parameter);
        self.value_sites[id.get() as usize] = Some((
            DefinitionSite {
                block: block.get() as usize,
                instruction: None,
            },
            ordinal,
        ));
        Ok(id)
    }

    fn value_definition(&self, value: ValueId) -> Option<&ResultDef> {
        let (site, ordinal) = self.value_sites.get(value.get() as usize)?.as_ref()?;
        let block = self.blocks.get(site.block)?;
        if let Some(instruction) = site.instruction {
            block.instructions.get(instruction)?.results.get(*ordinal)
        } else {
            block.parameters.get(*ordinal)
        }
    }

    fn set_value_ownership(
        &mut self,
        value: ValueId,
        ownership: Ownership,
    ) -> Result<(), LoweringError> {
        let (site, ordinal) = self
            .value_sites
            .get(value.get() as usize)
            .copied()
            .flatten()
            .ok_or(LoweringError::Signature)?;
        let block = self
            .blocks
            .get_mut(site.block)
            .ok_or(LoweringError::InvalidNode)?;
        let result = if let Some(instruction) = site.instruction {
            block
                .instructions
                .get_mut(instruction)
                .and_then(|instruction| instruction.results.get_mut(ordinal))
        } else {
            block.parameters.get_mut(ordinal)
        }
        .ok_or(LoweringError::InvalidNode)?;
        if !result.ty().is_language() {
            return Err(LoweringError::Signature);
        }
        result.ownership = ownership;
        if let Some(outcome) = self.checked_success_origins[value.get() as usize] {
            let (site, _) =
                self.value_sites[outcome.get() as usize].ok_or(LoweringError::InvalidNode)?;
            let instruction = self
                .blocks
                .get_mut(site.block)
                .and_then(|block| block.instructions.get_mut(site.instruction?))
                .ok_or(LoweringError::InvalidNode)?;
            let Operation::Checked {
                result_ownership, ..
            } = Arc::make_mut(&mut instruction.operation)
            else {
                return Err(LoweringError::InvalidNode);
            };
            *result_ownership = ownership;
        }
        Ok(())
    }

    fn emit_scope_cleanup(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        environment: &LoweringEnvironment,
        from: usize,
    ) -> Result<(), LoweringError> {
        let binders = self
            .cleanup_scopes
            .get(from..)
            .ok_or(LoweringError::InvalidNode)?
            .iter()
            .rev()
            .cloned()
            .collect::<Vec<_>>();
        let mut released = BTreeSet::new();
        // End reservations in reverse order before dropping owned values.
        for reservations in [true, false] {
            for binder in &binders {
                let Some(value) = environment.get(binder).copied() else {
                    continue;
                };
                let definition = self
                    .value_definition(value)
                    .ok_or(LoweringError::Signature)?;
                if definition.ownership != Ownership::Affine
                    || (definition.ty() == &SsaType::AccessToken) != reservations
                    || !released.insert(value)
                {
                    continue;
                }
                let operation = if reservations {
                    Operation::EndAccess { token: value }
                } else {
                    Operation::Drop { value }
                };
                self.emit_no_result(block, node, operation)?;
            }
        }
        Ok(())
    }

    fn block_mut(&mut self, block: BlockId) -> Result<&mut DraftBlock, LoweringError> {
        usize::try_from(block.get())
            .ok()
            .and_then(|index| self.blocks.get_mut(index))
            .ok_or(LoweringError::InvalidNode)
    }

    fn emit(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        mut operation: Operation,
        ty: SsaType,
        mut ownership: Ownership,
    ) -> Result<ValueId, LoweringError> {
        if let Operation::Checked {
            result_type,
            result_ownership,
            arguments,
            argument_modes,
            ..
        } = &mut operation
        {
            *result_ownership = self.checked_ownership(result_type, *result_ownership)?;
            if *result_ownership == Ownership::Affine
                || arguments
                    .iter()
                    .zip(argument_modes.iter())
                    .any(|(argument, mode)| {
                        *mode == RuntimeParameterMode::Inout
                            && self
                                .value_definition(*argument)
                                .is_some_and(|value| value.ownership == Ownership::Affine)
                    })
            {
                ownership = Ownership::Affine;
            }
        }
        let executable = usize::try_from(node.get())
            .ok()
            .and_then(|index| self.graph.nodes().get(index))
            .ok_or(LoweringError::InvalidNode)?;
        let result = self.value(ty, ownership)?;
        let id = result.id;
        let position = self.block_mut(block)?.instructions.len();
        self.value_sites[id.get() as usize] = Some((
            DefinitionSite {
                block: block.get() as usize,
                instruction: Some(position),
            },
            0,
        ));
        let instruction = Instruction::new(
            [result],
            operation,
            Some(executable.subject().clone()),
            executable.facts().provenance_ordinal(),
        );
        self.block_mut(block)?.instructions.push(instruction);
        Ok(id)
    }

    fn emit_results(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        operation: Operation,
        results: impl IntoIterator<Item = (SsaType, Ownership)>,
    ) -> Result<Box<[ValueId]>, LoweringError> {
        let executable = usize::try_from(node.get())
            .ok()
            .and_then(|index| self.graph.nodes().get(index))
            .ok_or(LoweringError::InvalidNode)?;
        let results = results
            .into_iter()
            .map(|(ty, ownership)| self.value(ty, ownership))
            .collect::<Result<Vec<_>, _>>()?;
        let position = self.block_mut(block)?.instructions.len();
        for (ordinal, result) in results.iter().enumerate() {
            self.value_sites[result.id.get() as usize] = Some((
                DefinitionSite {
                    block: block.get() as usize,
                    instruction: Some(position),
                },
                ordinal,
            ));
        }
        let ids = results.iter().map(ResultDef::id).collect();
        let instruction = Instruction::new(
            results,
            operation,
            Some(executable.subject().clone()),
            executable.facts().provenance_ordinal(),
        );
        self.block_mut(block)?.instructions.push(instruction);
        Ok(ids)
    }

    fn compile_operands(
        &mut self,
        nodes: &[NodeIndex],
        block: BlockId,
        environment: &mut LoweringEnvironment,
    ) -> Result<CompileFlow<Box<[ValueId]>>, LoweringError> {
        let depth = self.cleanup_scopes.len();
        let mut current = block;
        let mut values = Vec::new();
        let mut bindings = Vec::new();
        let mut temporaries = Vec::new();
        for node in nodes {
            let CompileFlow::Open(next, value) = self.compile(*node, current, environment)? else {
                // The terminating operand emitted cleanup for these temporary values.
                for binding in self.cleanup_scopes.drain(depth..) {
                    environment.remove(&binding);
                }
                return Ok(CompileFlow::Terminated);
            };
            current = next;
            let binding = if self
                .value_definition(value)
                .is_some_and(|value| value.ownership == Ownership::Affine)
            {
                Some(
                    if let Some((binding, _)) =
                        environment.iter().find(|(_, bound)| **bound == value)
                    {
                        binding.clone()
                    } else {
                        let binding = LoweringBinding::Temporary(value);
                        environment.insert(binding.clone(), value);
                        self.cleanup_scopes.push(binding.clone());
                        temporaries.push(binding.clone());
                        binding
                    },
                )
            } else {
                None
            };
            bindings.push(binding.map(|binding| (binding, self.writes.len())));
            values.push(value);
        }
        for (value, binding) in values.iter_mut().zip(bindings) {
            if let Some((binding, read)) = binding {
                self.unchanged_since(&binding, read)?;
                *value = *environment.get(&binding).ok_or(LoweringError::Signature)?;
            }
        }
        // The caller reads or takes the operands next. An unnamed record that one
        // of them points into stays until that is done.
        let records = self.cleanup_scopes.split_off(depth);
        for binding in records {
            if temporaries.contains(&binding) {
                environment.remove(&binding);
            } else {
                self.cleanup_scopes.push(binding);
            }
        }
        Ok(CompileFlow::Open(current, values.into_boxed_slice()))
    }

    /// An operand that is only read is loaded again after later operands, so
    /// refuse a later operand that gives its variable another value.
    fn unchanged_since(&self, binding: &LoweringBinding, read: usize) -> Result<(), LoweringError> {
        let written = |binder: &BinderId| *binding == LoweringBinding::Source(binder.clone());
        if self.writes[read..].iter().any(written) {
            return Err(LoweringError::UnsupportedOperation);
        }
        Ok(())
    }

    fn drop_read_temporaries(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        operands: impl IntoIterator<Item = ValueId>,
        environment: &LoweringEnvironment,
    ) -> Result<(), LoweringError> {
        let mut seen = BTreeSet::new();
        for value in operands {
            self.charge()?;
            if seen.insert(value)
                && !environment.values().any(|bound| *bound == value)
                && self
                    .value_definition(value)
                    .is_some_and(|definition| definition.ownership == Ownership::Affine)
            {
                self.emit_no_result(block, node, Operation::Drop { value })?;
            }
        }
        Ok(())
    }

    /// Give a variable its own copy of a number or other copied value that
    /// another variable also holds. Passing either one by `inout` hands over
    /// its storage, so they cannot share it.
    fn unshared(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        source: NodeIndex,
        value: ValueId,
        target: &BinderId,
        environment: &LoweringEnvironment,
    ) -> Result<ValueId, LoweringError> {
        let Some(definition) = self
            .value_definition(value)
            .filter(|value| value.ownership == Ownership::Copy)
            .cloned()
        else {
            return Ok(value);
        };
        let passed = self.inout_places.contains(target);
        let shared = environment.iter().any(|(binding, held)| {
            matches!(binding, LoweringBinding::Source(other)
                if *held == value && other != target && (passed || self.inout_places.contains(other)))
        });
        // A branch can also end by reading another variable.
        let joined = passed
            && matches!(
                self.graph.nodes()[source.get() as usize].operation(),
                SemanticOp::If { .. }
                    | SemanticOp::Match { .. }
                    | SemanticOp::Loop { .. }
                    | SemanticOp::Block { .. }
                    | SemanticOp::Let { .. }
            );
        if !shared && !joined {
            return Ok(value);
        }
        self.emit(
            block,
            node,
            Operation::Copy { value },
            definition.ty().clone(),
            Ownership::Copy,
        )
    }

    /// Drop what a binding still holds, if anything.
    fn drop_binding(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        environment: &mut LoweringEnvironment,
        binding: &LoweringBinding,
    ) -> Result<(), LoweringError> {
        match environment.remove(binding) {
            Some(value) => self.emit_no_result(block, node, Operation::Drop { value }),
            None => Ok(()),
        }
    }

    fn emit_no_result(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        operation: Operation,
    ) -> Result<(), LoweringError> {
        let executable = usize::try_from(node.get())
            .ok()
            .and_then(|index| self.graph.nodes().get(index))
            .ok_or(LoweringError::InvalidNode)?;
        let instruction = Instruction::new(
            [],
            operation,
            Some(executable.subject().clone()),
            executable.facts().provenance_ordinal(),
        );
        self.block_mut(block)?.instructions.push(instruction);
        Ok(())
    }

    fn commit_entry_inout(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        binder: &BinderId,
        value: ValueId,
    ) -> Result<(), LoweringError> {
        let Some(ordinal) = self.entry_inout.iter().position(|entry| entry == binder) else {
            return Ok(());
        };
        let ordinal =
            u32::try_from(ordinal).map_err(|_| VerificationError::Incomplete(SsaLimit::Values))?;
        self.emit_no_result(block, node, Operation::CommitEntryInout { ordinal, value })
    }

    fn compile(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        environment: &mut LoweringEnvironment,
    ) -> Result<CompileFlow, LoweringError> {
        self.compile_use(node, block, environment, true)
    }

    /// Compile an expression. When nothing receives its value (`used` is
    /// false), drop an owned result where it is made. A result that only reads
    /// a binding stays with that binding, whose scope may end inside this
    /// expression, so the returned value must not be used.
    fn compile_use(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        environment: &mut LoweringEnvironment,
        used: bool,
    ) -> Result<CompileFlow, LoweringError> {
        let held = self.cleanup_scopes.len();
        let flow = if self.csv.is_none() {
            self.compile_node(node, block, environment, used)?
        } else {
            self.csv_enter(node, block, environment)?;
            let flow = self.compile_node(node, block, environment, used)?;
            self.csv_leave(&flow)?;
            flow
        };
        // These pass `used` on to the expressions that make their value.
        let passed_on = matches!(
            self.graph.nodes()[node.get() as usize].operation(),
            SemanticOp::Block { .. }
                | SemanticOp::Let { .. }
                | SemanticOp::If { .. }
                | SemanticOp::Match { .. }
        );
        if !used
            && !passed_on
            && let CompileFlow::Open(block, value) = flow
        {
            self.drop_read_temporaries(block, node, [value], environment)?;
        }
        // Drop the unnamed records that this expression read. A field that was
        // read still points into its own, so the expression around it does that.
        if self.cleanup_scopes.len() > held && !(used && self.ends_with_part(node)) {
            if let CompileFlow::Open(block, _) = flow {
                self.emit_scope_cleanup(block, node, environment, held)?;
            }
            for record in self.cleanup_scopes.drain(held..) {
                environment.remove(&record);
            }
        }
        Ok(flow)
    }

    /// Whether this expression only reads a part of a value, also at the end of a block.
    fn ends_with_part(&self, mut node: NodeIndex) -> bool {
        loop {
            node = match self.graph.nodes()[node.get() as usize].operation() {
                SemanticOp::ProjectField { .. } | SemanticOp::Contents { .. } => return true,
                SemanticOp::Block {
                    tail: Some(last), ..
                }
                | SemanticOp::Let { body: last, .. } => *last,
                _ => return false,
            };
        }
    }

    /// Replace branch results that nothing receives with unit, so that the
    /// join does not carry an owned value that its branch dropped or only read.
    fn unused_results(
        &mut self,
        node: NodeIndex,
        ty: SsaType,
        results: &mut [(BlockId, &mut ValueId)],
    ) -> Result<SsaType, LoweringError> {
        let unit = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit));
        if ty == unit || self.checked_ownership(&ty, Ownership::Copy)? == Ownership::Copy {
            return Ok(ty);
        }
        for (block, value) in results {
            **value = self.emit(
                *block,
                node,
                Operation::Constant(Constant::Unit),
                unit.clone(),
                Ownership::Copy,
            )?;
        }
        Ok(unit)
    }

    fn compile_node(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        environment: &mut LoweringEnvironment,
        used: bool,
    ) -> Result<CompileFlow, LoweringError> {
        self.charge()?;
        let executable = usize::try_from(node.get())
            .ok()
            .and_then(|index| self.graph.nodes().get(index))
            .cloned()
            .ok_or(LoweringError::InvalidNode)?;
        self.source_subjects.insert(
            executable.subject().structural_ordinal(),
            executable.subject().clone(),
        );
        let ty = SsaType::Language(executable.facts().canonical_type().clone());
        match executable.operation() {
            SemanticOp::Literal(value) => {
                let constant = lower_constant(value).ok_or(LoweringError::UnsupportedOperation)?;
                if constant.ssa_type() != ty {
                    return Err(LoweringError::Signature);
                }
                let result = self.emit(
                    block,
                    node,
                    Operation::Constant(constant),
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(block, result))
            }
            SemanticOp::LocalRead { binder } => environment
                .get(&LoweringBinding::Source(binder.clone()))
                .copied()
                .map(|value| CompileFlow::Open(block, value))
                .ok_or(LoweringError::Signature),
            SemanticOp::LocalWrite { binder, value } => {
                let source_copy = matches!(
                    self.graph.nodes()[value.get() as usize].operation(),
                    SemanticOp::LocalRead { .. }
                        | SemanticOp::Index { .. }
                        | SemanticOp::ProjectField { .. }
                        | SemanticOp::Contents { .. }
                );
                let source = *value;
                let (current, mut value) = open_flow!(self.compile(source, block, environment)?);
                if source_copy
                    && let Some(definition) = self.value_definition(value)
                    && definition.ownership() == Ownership::Copy
                    && matches!(
                        definition.ty(),
                        SsaType::Language(
                            CanonicalType::Array { .. } | CanonicalType::Nominal { .. }
                        )
                    )
                {
                    value = self.emit(
                        current,
                        node,
                        Operation::Copy { value },
                        definition.ty().clone(),
                        Ownership::Copy,
                    )?;
                }
                value = self.unshared(current, node, source, value, binder, environment)?;
                environment.insert(LoweringBinding::Source(binder.clone()), value);
                self.writes.push(binder.clone());
                self.commit_entry_inout(current, node, binder, value)?;
                let unit = self.emit(
                    current,
                    node,
                    Operation::Constant(Constant::Unit),
                    SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit)),
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, unit))
            }
            SemanticOp::IndexWrite {
                binder,
                value,
                index,
            } => {
                let (current, value) = open_flow!(self.compile(*value, block, environment)?);
                let (current, index) = open_flow!(self.compile(*index, current, environment)?);
                let base = *environment
                    .get(&LoweringBinding::Source(binder.clone()))
                    .ok_or(LoweringError::Signature)?;
                let array_type = self
                    .value_definition(base)
                    .ok_or(LoweringError::Signature)?
                    .ty()
                    .clone();
                let (current, updated) = self
                    .compile_checked(
                        node,
                        current,
                        CheckedOperation::ArrayUpdate,
                        [base, index, value],
                        array_type,
                        environment,
                    )?
                    .open()?;
                environment.insert(LoweringBinding::Source(binder.clone()), updated);
                self.writes.push(binder.clone());
                self.commit_entry_inout(current, node, binder, updated)?;
                let unit = self.emit(
                    current,
                    node,
                    Operation::Constant(Constant::Unit),
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, unit))
            }
            SemanticOp::ProjectedWrite {
                binder,
                value,
                projections,
            } => {
                let (mut current, value) = open_flow!(self.compile(*value, block, environment)?);
                let mut path = Vec::new();
                let mut indices = Vec::new();
                for step in projections {
                    match step {
                        anvl_runtime::PlaceProjection::Field(ordinal) => {
                            path.push(ProjectionKind::Field(*ordinal))
                        }
                        anvl_runtime::PlaceProjection::Index(index) => {
                            let (next, index) =
                                open_flow!(self.compile(*index, current, environment)?);
                            current = next;
                            indices.push(index);
                            path.push(ProjectionKind::Index);
                            let base = *environment
                                .get(&LoweringBinding::Source(binder.clone()))
                                .ok_or(LoweringError::Signature)?;
                            let (next, _) = self
                                .compile_checked(
                                    node,
                                    current,
                                    CheckedOperation::PlaceBounds {
                                        path: path.clone().into(),
                                    },
                                    std::iter::once(base).chain(indices.iter().copied()),
                                    SsaType::Language(CanonicalType::Primitive(
                                        PrimitiveType::Unit,
                                    )),
                                    environment,
                                )?
                                .open()?;
                            current = next;
                        }
                    }
                }
                let base = *environment
                    .get(&LoweringBinding::Source(binder.clone()))
                    .ok_or(LoweringError::Signature)?;
                let array_type = self
                    .value_definition(base)
                    .ok_or(LoweringError::Signature)?
                    .ty()
                    .clone();
                let (current, updated) = self
                    .compile_checked(
                        node,
                        current,
                        CheckedOperation::PlaceUpdate { path: path.into() },
                        std::iter::once(base)
                            .chain(indices)
                            .chain(std::iter::once(value)),
                        array_type,
                        environment,
                    )?
                    .open()?;
                environment.insert(LoweringBinding::Source(binder.clone()), updated);
                self.writes.push(binder.clone());
                self.commit_entry_inout(current, node, binder, updated)?;
                let unit = self.emit(
                    current,
                    node,
                    Operation::Constant(Constant::Unit),
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, unit))
            }
            SemanticOp::Block { .. } | SemanticOp::Let { .. } => {
                self.compile_sequence(node, block, environment, used)
            }
            SemanticOp::Copy { operand } => {
                let (current, source) = open_flow!(self.compile(*operand, block, environment)?);
                let ownership = self
                    .value_definition(source)
                    .map(|definition| definition.ownership)
                    .ok_or(LoweringError::Signature)?;
                let result = self.emit(
                    current,
                    node,
                    Operation::Copy { value: source },
                    ty,
                    ownership,
                )?;
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::Move { binder } => {
                let source = environment
                    .get(&LoweringBinding::Source(binder.clone()))
                    .copied()
                    .ok_or(LoweringError::Signature)?;
                let ownership = self
                    .value_definition(source)
                    .map(|definition| definition.ownership)
                    .ok_or(LoweringError::Signature)?;
                let result = self.emit(
                    block,
                    node,
                    Operation::Move { value: source },
                    ty,
                    ownership,
                )?;
                environment.remove(&LoweringBinding::Source(binder.clone()));
                Ok(CompileFlow::Open(block, result))
            }
            SemanticOp::Drop { binder } => {
                let source = environment
                    .remove(&LoweringBinding::Source(binder.clone()))
                    .ok_or(LoweringError::Signature)?;
                self.emit_no_result(block, node, Operation::Drop { value: source })?;
                let unit = self.emit(
                    block,
                    node,
                    Operation::Constant(Constant::Unit),
                    SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit)),
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(block, unit))
            }
            SemanticOp::ReplaceDrop { binder, value } => {
                let (current, replacement) =
                    open_flow!(self.compile(*value, block, environment)?);
                let previous =
                    environment.insert(LoweringBinding::Source(binder.clone()), replacement);
                self.writes.push(binder.clone());
                self.commit_entry_inout(current, node, binder, replacement)?;
                if let Some(previous) = previous {
                    self.emit_no_result(current, node, Operation::Drop { value: previous })?;
                }
                let unit = self.emit(
                    current,
                    node,
                    Operation::Constant(Constant::Unit),
                    SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit)),
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, unit))
            }
            SemanticOp::Loop { body } => self.compile_loop(*body, block, environment, ty),
            SemanticOp::While { condition, body } => {
                let repeats = Repeats::While(*condition);
                self.compile_while(node, repeats, *body, block, environment, ty)
            }
            SemanticOp::For {
                binder,
                start,
                end,
                body,
            } => {
                let repeats = Repeats::For {
                    binder: binder.clone(),
                    start: *start,
                    end: *end,
                };
                self.compile_while(node, repeats, *body, block, environment, ty)
            }
            SemanticOp::Break(value) => {
                let context = self
                    .loops
                    .last()
                    .cloned()
                    .ok_or(LoweringError::InvalidNode)?;
                let (current, result) = if let Some(value) = value {
                    open_flow!(self.compile(*value, block, environment)?)
                } else {
                    let unit = self.emit(
                        block,
                        node,
                        Operation::Constant(Constant::Unit),
                        SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit)),
                        Ownership::Copy,
                    )?;
                    (block, unit)
                };
                self.emit_scope_cleanup(current, node, environment, context.cleanup_depth)?;
                let kept = self.outer_bindings(environment, &context);
                self.loops
                    .last_mut()
                    .ok_or(LoweringError::InvalidNode)?
                    .exits
                    .push((current, result, kept));
                Ok(CompileFlow::Terminated)
            }
            SemanticOp::Continue => {
                let context = self
                    .loops
                    .last()
                    .cloned()
                    .ok_or(LoweringError::InvalidNode)?;
                let arguments = self.repeat_arguments(block, node, environment, &context)?;
                self.emit_scope_cleanup(block, node, environment, context.cleanup_depth)?;
                self.drop_refilled(block, node, environment, &context)?;
                self.block_mut(block)?.terminator = Some(Terminator::Jump(Edge::new(
                    EdgeId::new(0),
                    context.header,
                    arguments,
                )));
                Ok(CompileFlow::Terminated)
            }
            SemanticOp::If {
                condition,
                then_node,
                else_node,
            } => self.compile_if(
                node,
                *condition,
                *then_node,
                *else_node,
                block,
                environment,
                ty,
                used,
            ),
            SemanticOp::Binary {
                operator,
                left,
                right,
            } => {
                let CompileFlow::Open(current, operands) =
                    self.compile_operands(&[*left, *right], block, environment)?
                else {
                    return Ok(CompileFlow::Terminated);
                };
                let (left, right) = (operands[0], operands[1]);
                let operand_type = self
                    .value_definition(left)
                    .map(|definition| definition.ty())
                    .ok_or(LoweringError::Signature)?;
                if binary_operation_can_panic(*operator, operand_type) {
                    self.compile_checked(
                        node,
                        current,
                        CheckedOperation::Binary(*operator),
                        [left, right],
                        ty,
                        environment,
                    )
                } else {
                    let result = self.emit(
                        current,
                        node,
                        Operation::Pure {
                            operation: PureOperation::Binary(*operator),
                            arguments: Box::new([left, right]),
                            result_type: ty.clone(),
                        },
                        ty,
                        Ownership::Copy,
                    )?;
                    self.drop_read_temporaries(current, node, [left, right], environment)?;
                    Ok(CompileFlow::Open(current, result))
                }
            }
            SemanticOp::Convert {
                conversion,
                operand,
            } => {
                let CompileFlow::Open(current, operand) =
                    self.compile(*operand, block, environment)?
                else {
                    return Ok(CompileFlow::Terminated);
                };
                if conversion.can_fail() {
                    self.compile_checked(
                        node,
                        current,
                        CheckedOperation::Convert(conversion.clone()),
                        [operand],
                        ty,
                        environment,
                    )
                } else {
                    let result = self.emit(
                        current,
                        node,
                        Operation::Pure {
                            operation: PureOperation::Convert(conversion.clone()),
                            arguments: Box::new([operand]),
                            result_type: ty.clone(),
                        },
                        ty,
                        Ownership::Copy,
                    )?;
                    self.drop_read_temporaries(current, node, [operand], environment)?;
                    Ok(CompileFlow::Open(current, result))
                }
            }
            SemanticOp::Unary { operator, operand } => {
                let (current, operand) = open_flow!(self.compile(*operand, block, environment)?);
                let operand_type = self
                    .value_definition(operand)
                    .map(|definition| definition.ty())
                    .ok_or(LoweringError::Signature)?;
                if *operator == UnaryOperator::Negate && is_integer_type(operand_type) {
                    self.compile_checked(
                        node,
                        current,
                        CheckedOperation::Unary(*operator),
                        [operand],
                        ty,
                        environment,
                    )
                } else {
                    let result = self.emit(
                        current,
                        node,
                        Operation::Pure {
                            operation: PureOperation::Unary(*operator),
                            arguments: Box::new([operand]),
                            result_type: ty.clone(),
                        },
                        ty,
                        Ownership::Copy,
                    )?;
                    self.drop_read_temporaries(current, node, [operand], environment)?;
                    Ok(CompileFlow::Open(current, result))
                }
            }
            SemanticOp::ShortCircuit {
                operator,
                left,
                right,
            } => self.compile_short_circuit(node, *operator, *left, *right, block, environment, ty),
            SemanticOp::ArrayRepeat { seed, length } => {
                let CompileFlow::Open(current, seed) = self.compile(*seed, block, environment)?
                else {
                    return Ok(CompileFlow::Terminated);
                };
                self.csv_repeat(current, node)?;
                let result = self.emit(
                    current,
                    node,
                    Operation::Pure {
                        operation: PureOperation::ArrayRepeat { length: *length },
                        arguments: Box::new([seed]),
                        result_type: ty.clone(),
                    },
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::Tuple(elements) | SemanticOp::Array(elements) => {
                let CompileFlow::Open(current, arguments) =
                    self.compile_operands(elements, block, environment)?
                else {
                    return Ok(CompileFlow::Terminated);
                };
                let result = self.emit(
                    current,
                    node,
                    Operation::Pure {
                        operation: if matches!(executable.operation(), SemanticOp::Tuple(_)) {
                            PureOperation::Tuple
                        } else {
                            PureOperation::Array
                        },
                        arguments,
                        result_type: ty.clone(),
                    },
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::ConstructRecord {
                definition,
                fields_in_evaluation_order,
                ..
            } => {
                let ordinals = fields_in_evaluation_order
                    .iter()
                    .map(|(ordinal, _)| *ordinal)
                    .collect::<Box<[_]>>();
                let nodes = fields_in_evaluation_order
                    .iter()
                    .map(|(_, node)| *node)
                    .collect::<Vec<_>>();
                let CompileFlow::Open(current, arguments) =
                    self.compile_operands(&nodes, block, environment)?
                else {
                    return Ok(CompileFlow::Terminated);
                };
                let result = self.emit(
                    current,
                    node,
                    Operation::Pure {
                        operation: PureOperation::ConstructRecord {
                            definition: definition.clone(),
                            field_ordinals: ordinals,
                        },
                        arguments,
                        result_type: ty.clone(),
                    },
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::ProjectField { base, .. } | SemanticOp::Contents { operand: base } => {
                let view = match executable.operation() {
                    SemanticOp::ProjectField { field_ordinal, .. } => PureOperation::ProjectField {
                        field_ordinal: *field_ordinal,
                    },
                    _ => PureOperation::Contents,
                };
                let nested = matches!(
                    self.graph.nodes()[base.get() as usize].operation(),
                    SemanticOp::ProjectField { .. } | SemanticOp::Contents { .. }
                );
                let (current, base) = open_flow!(self.compile(*base, block, environment)?);
                let result = self.emit(
                    current,
                    node,
                    Operation::Pure {
                        operation: view,
                        arguments: Box::new([base]),
                        result_type: ty.clone(),
                    },
                    ty,
                    Ownership::Copy,
                )?;
                let copied = self
                    .value_definition(result)
                    .is_some_and(|value| value.ownership == Ownership::Copy);
                // Reading through another field leaves the outer record in place.
                if nested || copied {
                    self.drop_read_temporaries(current, node, [base], environment)?;
                } else if !environment.values().any(|bound| *bound == base) {
                    // An owned field points into its record. Keep a record without
                    // a name until the expression that reads the field is done.
                    let record = LoweringBinding::Temporary(base);
                    environment.insert(record.clone(), base);
                    self.cleanup_scopes.push(record);
                }
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::ConstructVariant {
                definition,
                variant_ordinal,
                payload,
            } => {
                let (current, arguments) = if let Some(payload) = payload {
                    let CompileFlow::Open(current, value) =
                        self.compile(*payload, block, environment)?
                    else {
                        return Ok(CompileFlow::Terminated);
                    };
                    (current, Box::new([value]) as Box<[ValueId]>)
                } else {
                    (block, Box::new([]) as Box<[ValueId]>)
                };
                let result = self.emit(
                    current,
                    node,
                    Operation::Pure {
                        operation: PureOperation::ConstructVariant {
                            definition: definition.clone(),
                            variant_ordinal: *variant_ordinal,
                        },
                        arguments,
                        result_type: ty.clone(),
                    },
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::Match { scrutinee, arms } => {
                self.compile_match(node, *scrutinee, arms, block, environment, ty, used)
            }
            SemanticOp::Unbox { operand } => {
                let (current, value) = open_flow!(self.compile(*operand, block, environment)?);
                let result = self.emit(
                    current,
                    node,
                    Operation::Pure {
                        operation: PureOperation::Unbox,
                        arguments: Box::new([value]),
                        result_type: ty.clone(),
                    },
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::TextQuery {
                operation,
                text,
                index,
            } => {
                let (mut current, mut text) =
                    open_flow!(self.compile(*text, block, environment)?);
                let existing = environment
                    .iter()
                    .find(|(_, value)| **value == text)
                    .map(|(binding, _)| binding.clone());
                let temporary = existing
                    .is_none()
                    .then_some(LoweringBinding::Temporary(text));
                let binding = existing
                    .or_else(|| temporary.clone())
                    .ok_or(LoweringError::Signature)?;
                if temporary.is_some() {
                    environment.insert(binding.clone(), text);
                    self.cleanup_scopes.push(binding.clone());
                }
                let mut arguments = Vec::new();
                if let Some(index) = index {
                    let (next, index) = open_flow!(self.compile(*index, current, environment)?);
                    current = next;
                    arguments.push(index);
                }
                text = *environment.get(&binding).ok_or(LoweringError::Signature)?;
                arguments.insert(0, text);
                let value = self.emit(
                    current,
                    node,
                    Operation::Pure {
                        operation: PureOperation::TextQuery {
                            operation: operation.clone(),
                            target: self.graph.target_pointer_width(),
                        },
                        arguments: arguments.into(),
                        result_type: ty.clone(),
                    },
                    ty,
                    Ownership::Copy,
                )?;
                if temporary.is_some() {
                    self.emit_no_result(current, node, Operation::Drop { value: text })?;
                    environment.remove(&binding);
                    self.cleanup_scopes.pop();
                }
                Ok(CompileFlow::Open(current, value))
            }
            SemanticOp::Index { base, index } => {
                let (current, base) = open_flow!(self.compile(*base, block, environment)?);
                let base_type = self
                    .value_definition(base)
                    .ok_or(LoweringError::Signature)?
                    .ty()
                    .clone();
                let base = if matches!(base_type, SsaType::Language(CanonicalType::Array { .. }))
                    && self
                        .value_definition(base)
                        .is_some_and(|value| value.ownership == Ownership::Copy)
                {
                    self.emit(
                        current,
                        node,
                        Operation::Pure {
                            operation: PureOperation::ArraySnapshot,
                            arguments: Box::new([base]),
                            result_type: base_type.clone(),
                        },
                        base_type,
                        Ownership::Copy,
                    )?
                } else {
                    base
                };
                let (current, index) = open_flow!(self.compile(*index, current, environment)?);
                self.compile_checked(
                    node,
                    current,
                    CheckedOperation::Bounds,
                    [base, index],
                    ty,
                    environment,
                )
            }
            SemanticOp::Propagate { family, operand } => {
                let (current, operand) = open_flow!(self.compile(*operand, block, environment)?);
                let (definition, success_ordinal) = match family {
                    PropagationFamily::Option {
                        definition,
                        success_ordinal,
                        ..
                    }
                    | PropagationFamily::Result {
                        definition,
                        success_ordinal,
                        ..
                    } => (definition.clone(), *success_ordinal),
                };
                // `?` consumes an affine operand (ERR-005). Like a match, keep
                // it in scope while its variant is tested, then unpack it once
                // on each path.
                let owned = self
                    .value_definition(operand)
                    .is_some_and(|value| value.ownership == Ownership::Affine);
                let temporary = LoweringBinding::Temporary(operand);
                if owned {
                    environment.insert(temporary.clone(), operand);
                    self.cleanup_scopes.push(temporary.clone());
                }
                let test = self.emit(
                    current,
                    node,
                    Operation::Pure {
                        operation: PureOperation::PatternTest {
                            pattern: PatternShape::Variant {
                                definition,
                                variant_ordinal: success_ordinal,
                                payload: Some(Box::new(PatternShape::Wildcard)),
                            },
                        },
                        arguments: Box::new([operand]),
                        result_type: SsaType::Language(CanonicalType::Primitive(
                            PrimitiveType::Bool,
                        )),
                    },
                    SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool)),
                    Ownership::Copy,
                )?;
                let success = self.new_block(None)?;
                let failure = self.new_block(None)?;
                let mut failure_environment = environment.clone();
                let success_arguments = self.transfer_affine(success, environment)?;
                let failure_arguments = self.transfer_affine(failure, &mut failure_environment)?;
                self.block_mut(current)?.terminator = Some(Terminator::Branch {
                    condition: test,
                    then_edge: Edge::new(EdgeId::new(0), success, success_arguments),
                    else_edge: Edge::new(EdgeId::new(0), failure, failure_arguments),
                });
                let failed = if owned {
                    *failure_environment
                        .get(&temporary)
                        .ok_or(LoweringError::Signature)?
                } else {
                    operand
                };
                let (failure, returned) = self.retype_propagation_failure(
                    node,
                    family,
                    failed,
                    failure,
                    &mut failure_environment,
                    owned.then_some(&temporary),
                )?;
                self.emit_return_cleanup(failure, node, returned, &failure_environment)?;
                let terminator = self.return_terminator(returned, &failure_environment)?;
                self.block_mut(failure)?.terminator = Some(terminator);
                let operand = if owned {
                    self.cleanup_scopes.pop();
                    environment
                        .remove(&temporary)
                        .ok_or(LoweringError::Signature)?
                } else {
                    operand
                };
                let payload = self.variant_payload(node, success, operand, ty, owned)?;
                Ok(CompileFlow::Open(success, payload))
            }
            SemanticOp::Call {
                definition,
                arguments,
            } => {
                let callee = self
                    .graph
                    .definitions()
                    .get(definition.get() as usize)
                    .map(|definition| definition.subject().clone())
                    .ok_or(LoweringError::UnknownDefinition)?;
                self.compile_call(
                    node,
                    block,
                    environment,
                    ty,
                    LoweringCallee::Direct(callee),
                    arguments,
                )
            }
            SemanticOp::IndirectCall { callee, arguments } => {
                let signature = self.graph.nodes()[callee.get() as usize]
                    .facts()
                    .canonical_type()
                    .clone();
                let arguments = std::iter::once(anvl_runtime::CallArgument::new(
                    *callee,
                    RuntimeParameterMode::Read,
                    None,
                ))
                .chain(arguments.iter().cloned())
                .collect::<Vec<_>>();
                self.compile_call(
                    node,
                    block,
                    environment,
                    ty,
                    LoweringCallee::Indirect(signature),
                    &arguments,
                )
            }
            SemanticOp::FunctionView { operand } => {
                let (current, value) = open_flow!(self.compile(*operand, block, environment)?);
                let result = self.emit(
                    current,
                    node,
                    Operation::Pure {
                        operation: PureOperation::FunctionView {
                            signature: executable.facts().canonical_type().clone(),
                        },
                        arguments: Box::new([value]),
                        result_type: ty.clone(),
                    },
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::HostCall {
                capability,
                operation,
                arguments,
            } => {
                let mut current = block;
                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    let (next, value) =
                        open_flow!(self.compile(*argument, current, environment)?);
                    current = next;
                    values.push(value);
                }
                let effect = executable
                    .facts()
                    .effects()
                    .iter()
                    .copied()
                    .find(|effect| *effect == Effect::Io)
                    .ok_or(LoweringError::Signature)?;
                let result = self.emit(
                    current,
                    node,
                    Operation::HostCall {
                        capability: capability.clone(),
                        operation: operation.clone(),
                        arguments: values.into_boxed_slice(),
                        result_type: ty.clone(),
                        effect,
                    },
                    ty,
                    Ownership::Copy,
                )?;
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::Allocate {
                operation,
                arguments,
            } => {
                let CompileFlow::Open(current, values) =
                    self.compile_operands(arguments, block, environment)?
                else {
                    return Ok(CompileFlow::Terminated);
                };
                let result = self.emit(
                    current,
                    node,
                    Operation::Allocate {
                        operation: *operation,
                        arguments: values.clone(),
                        result_type: ty.clone(),
                    },
                    ty,
                    Ownership::Copy,
                )?;
                if !matches!(
                    operation,
                    AllocationOperation::Box | AllocationOperation::TryBox
                ) {
                    // Text allocation reads operands; temporary affine values
                    // still need cleanup on the successful continuation. An
                    // abrupt ResourceAbort never executes these drops. Box
                    // operations instead transfer ownership of their operands.
                    self.drop_read_temporaries(current, node, values, environment)?;
                }
                Ok(CompileFlow::Open(current, result))
            }
            SemanticOp::Assert { condition } => {
                let CompileFlow::Open(current, condition) =
                    self.compile(*condition, block, environment)?
                else {
                    return Ok(CompileFlow::Terminated);
                };
                self.compile_checked(
                    node,
                    current,
                    CheckedOperation::Assert,
                    [condition],
                    SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit)),
                    environment,
                )
            }
            SemanticOp::ContractCheck {
                phase,
                ordinal,
                condition,
                ..
            } => {
                let (current, condition) =
                    open_flow!(self.compile(*condition, block, environment)?);
                self.compile_checked(
                    node,
                    current,
                    CheckedOperation::Contract {
                        phase: *phase,
                        ordinal: *ordinal,
                    },
                    [condition],
                    SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit)),
                    environment,
                )
            }
            SemanticOp::Panic(payload) => {
                let panic = self.emit(
                    block,
                    node,
                    Operation::MakePanic {
                        payload: Some(payload.clone()),
                        message: None,
                    },
                    SsaType::PanicInfo,
                    Ownership::Copy,
                )?;
                self.emit_scope_cleanup(block, node, environment, 0)?;
                let terminator = self.panic_terminator(panic, environment)?;
                self.block_mut(block)?.terminator = Some(terminator);
                Ok(CompileFlow::Terminated)
            }
            SemanticOp::PanicExplicit { message } => {
                let CompileFlow::Open(current, message) =
                    self.compile(*message, block, environment)?
                else {
                    return Ok(CompileFlow::Terminated);
                };
                let panic = self.emit(
                    current,
                    node,
                    Operation::MakePanic {
                        payload: None,
                        message: Some(message),
                    },
                    SsaType::PanicInfo,
                    Ownership::Copy,
                )?;
                self.drop_read_temporaries(current, node, vec![message], environment)?;
                self.emit_scope_cleanup(current, node, environment, 0)?;
                let terminator = self.panic_terminator(panic, environment)?;
                self.block_mut(current)?.terminator = Some(terminator);
                Ok(CompileFlow::Terminated)
            }
            SemanticOp::Return(value) => {
                let (current, value) = open_flow!(self.compile(*value, block, environment)?);
                self.emit_return_cleanup(current, node, value, environment)?;
                let terminator = self.return_terminator(value, environment)?;
                self.block_mut(current)?.terminator = Some(terminator);
                Ok(CompileFlow::Terminated)
            }
        }
    }

    /// Compile statements in order. The graph nests the rest of a scope in each
    /// `let` as its body and in every other statement's block as its tail. Walk
    /// that chain here, so a long function needs no Rust stack frame per line.
    fn compile_sequence(
        &mut self,
        first: NodeIndex,
        block: BlockId,
        environment: &mut LoweringEnvironment,
        used: bool,
    ) -> Result<CompileFlow, LoweringError> {
        let nodes = self.graph.nodes();
        let mut node = first;
        let mut current = block;
        // Scopes to close, innermost last. `None` leaves a stream-meter frame.
        let mut open = Vec::new();
        // The unnamed records that the result points into outlive the variables here.
        let mut records = Vec::new();
        let flow = 'sequence: loop {
            let operation = nodes[node.get() as usize].operation();
            let next = match operation {
                SemanticOp::Block { statements, tail } => {
                    for statement in statements {
                        match self.compile_use(*statement, current, environment, false)? {
                            CompileFlow::Open(next, _) => current = next,
                            CompileFlow::Terminated => break 'sequence CompileFlow::Terminated,
                        }
                    }
                    let Some(tail) = tail else {
                        let result = self.emit(
                            current,
                            node,
                            Operation::Constant(Constant::Unit),
                            SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit)),
                            Ownership::Copy,
                        )?;
                        break CompileFlow::Open(current, result);
                    };
                    *tail
                }
                SemanticOp::Let {
                    binder,
                    initializer,
                    body,
                    affine,
                } => {
                    let source_copy = matches!(
                        nodes[initializer.get() as usize].operation(),
                        SemanticOp::LocalRead { .. }
                            | SemanticOp::Index { .. }
                            | SemanticOp::ProjectField { .. }
                            | SemanticOp::Contents { .. }
                    );
                    let source = *initializer;
                    let CompileFlow::Open(next, mut initializer) =
                        self.compile(source, current, environment)?
                    else {
                        break CompileFlow::Terminated;
                    };
                    current = next;
                    if source_copy
                        && !*affine
                        && let Some(definition) = self.value_definition(initializer)
                        && matches!(
                            definition.ty(),
                            SsaType::Language(
                                CanonicalType::Array { .. } | CanonicalType::Nominal { .. }
                            )
                        )
                    {
                        initializer = self.emit(
                            current,
                            node,
                            Operation::Copy { value: initializer },
                            definition.ty().clone(),
                            Ownership::Copy,
                        )?;
                    }
                    initializer =
                        self.unshared(current, node, source, initializer, binder, environment)?;
                    let cleanup_depth = self.cleanup_scopes.len();
                    let binding = LoweringBinding::Source(binder.clone());
                    if *affine {
                        self.set_value_ownership(initializer, Ownership::Affine)?;
                        self.cleanup_scopes.push(binding.clone());
                    }
                    let previous = environment.insert(binding.clone(), initializer);
                    open.push(Some((node, binding, previous, cleanup_depth)));
                    *body
                }
                _ => return Err(LoweringError::InvalidNode),
            };
            match nodes[next.get() as usize].operation() {
                SemanticOp::Block { .. } if matches!(operation, SemanticOp::Block { .. }) => {
                    self.charge()?;
                    self.csv_fold(current, next);
                }
                SemanticOp::Block { .. } | SemanticOp::Let { .. } => {
                    if self.csv.is_some() {
                        self.csv_enter(next, current, environment)?;
                        open.push(None);
                    }
                    self.charge()?;
                    let subject = nodes[next.get() as usize].subject();
                    self.source_subjects
                        .insert(subject.structural_ordinal(), subject.clone());
                }
                _ => {
                    let held = self.cleanup_scopes.len();
                    let flow = self.compile_use(next, current, environment, used)?;
                    records = self.cleanup_scopes.split_off(held);
                    break flow;
                }
            }
            node = next;
        };
        for scope in open.into_iter().rev() {
            let Some((node, binding, previous, cleanup_depth)) = scope else {
                self.csv_leave(&flow)?;
                continue;
            };
            if let CompileFlow::Open(current, _) = flow {
                self.emit_scope_cleanup(current, node, environment, cleanup_depth)?;
            }
            self.cleanup_scopes.truncate(cleanup_depth);
            if let Some(previous) = previous {
                environment.insert(binding, previous);
            } else {
                environment.remove(&binding);
            }
        }
        self.cleanup_scopes.append(&mut records);
        Ok(flow)
    }

    // MatchFailure halts before producing a value. Give the block a typed
    // exit with normal cleanup, but never merge its locals into a live arm.
    fn terminate_match_failure(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        environment: &LoweringEnvironment,
    ) -> Result<(), LoweringError> {
        let invalid = self.emit(
            block,
            node,
            Operation::Pure {
                operation: PureOperation::MatchFailure,
                arguments: Box::new([]),
                result_type: self.result_type.clone(),
            },
            self.result_type.clone(),
            Ownership::Copy,
        )?;
        // Nothing runs from here, but a return names every `inout` value.
        let mut environment = environment.clone();
        let lent = self.entry_inout.clone().into_iter();
        for (binder, (ty, ownership)) in lent.zip(self.entry_inout_types.clone()) {
            let binding = LoweringBinding::Source(binder);
            if environment.contains_key(&binding) {
                continue;
            }
            let operation = Operation::Pure {
                operation: PureOperation::MatchFailure,
                arguments: Box::new([]),
                result_type: ty.clone(),
            };
            let value = self.emit(block, node, operation, ty, ownership)?;
            environment.insert(binding, value);
        }
        self.emit_return_cleanup(block, node, invalid, &environment)?;
        let terminator = self.return_terminator(invalid, &environment)?;
        self.block_mut(block)?.terminator = Some(terminator);
        Ok(())
    }

    /// Read the payload of a Copy variant, or move it out of an owned one.
    fn variant_payload(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        variant: ValueId,
        ty: SsaType,
        owned: bool,
    ) -> Result<ValueId, LoweringError> {
        let path: Box<[PatternStep]> = Box::new([PatternStep::VariantPayload]);
        if owned {
            return self
                .emit_results(
                    block,
                    node,
                    Operation::UnpackPattern {
                        value: variant,
                        paths: Box::new([path]),
                    },
                    [(ty, Ownership::Copy)],
                )?
                .first()
                .copied()
                .ok_or(LoweringError::Signature);
        }
        self.emit(
            block,
            node,
            Operation::Pure {
                operation: PureOperation::PatternProject { path },
                arguments: Box::new([variant]),
                result_type: ty.clone(),
            },
            ty,
            Ownership::Copy,
        )
    }

    /// `temporary` holds an affine operand, which this consumes unless the
    /// operand is already the function's result.
    fn retype_propagation_failure(
        &mut self,
        node: NodeIndex,
        family: &PropagationFamily,
        operand: ValueId,
        block: BlockId,
        environment: &mut LoweringEnvironment,
        temporary: Option<&LoweringBinding>,
    ) -> Result<(BlockId, ValueId), LoweringError> {
        let operand_type = self
            .value_definition(operand)
            .ok_or(LoweringError::Signature)?
            .ty()
            .clone();
        if operand_type == self.result_type {
            return Ok((block, operand));
        }
        let (
            SsaType::Language(CanonicalType::Nominal {
                symbol: input_symbol,
                arguments: input_arguments,
            }),
            SsaType::Language(CanonicalType::Nominal {
                symbol: output_symbol,
                arguments: output_arguments,
            }),
        ) = (&operand_type, &self.result_type)
        else {
            return Err(LoweringError::Signature);
        };
        if input_symbol != output_symbol {
            return Err(LoweringError::Signature);
        }
        let (definition, ordinal, error_type) = match family {
            PropagationFamily::Option {
                definition,
                failure_ordinal,
                ..
            } if input_arguments.len() == 1 && output_arguments.len() == 1 => {
                (definition.clone(), *failure_ordinal, None)
            }
            PropagationFamily::Result {
                definition,
                failure_ordinal,
                ..
            } if input_arguments.len() == 2
                && output_arguments.len() == 2
                && input_arguments[1] == output_arguments[1] =>
            {
                (
                    definition.clone(),
                    *failure_ordinal,
                    Some(SsaType::Language(input_arguments[1].clone())),
                )
            }
            _ => return Err(LoweringError::Signature),
        };
        let mut current = block;
        let arguments = if let Some(error_type) = error_type {
            let boolean = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
            let test = self.emit(
                block,
                node,
                Operation::Pure {
                    operation: PureOperation::PatternTest {
                        pattern: PatternShape::Variant {
                            definition: definition.clone(),
                            variant_ordinal: ordinal,
                            payload: Some(Box::new(PatternShape::Wildcard)),
                        },
                    },
                    arguments: Box::new([operand]),
                    result_type: boolean.clone(),
                },
                boolean,
                Ownership::Copy,
            )?;
            current = self.new_block(None)?;
            let invalid = self.new_block(None)?;
            let mut invalid_environment = environment.clone();
            let valid_arguments = self.transfer_affine(current, environment)?;
            let invalid_arguments = self.transfer_affine(invalid, &mut invalid_environment)?;
            self.block_mut(block)?.terminator = Some(Terminator::Branch {
                condition: test,
                then_edge: Edge::new(EdgeId::new(0), current, valid_arguments),
                else_edge: Edge::new(EdgeId::new(0), invalid, invalid_arguments),
            });
            self.terminate_match_failure(invalid, node, &invalid_environment)?;
            let operand = match temporary {
                Some(binding) => environment
                    .remove(binding)
                    .ok_or(LoweringError::Signature)?,
                None => operand,
            };
            let error =
                self.variant_payload(node, current, operand, error_type, temporary.is_some())?;
            Box::new([error]) as Box<[ValueId]>
        } else {
            // `None` holds nothing, but a value of an affine type is still
            // consumed once.
            if let Some(binding) = temporary {
                let value = environment
                    .remove(binding)
                    .ok_or(LoweringError::Signature)?;
                let paths = Box::new([]);
                self.emit_results(block, node, Operation::UnpackPattern { value, paths }, [])?;
            }
            Box::new([])
        };
        let returned = self.emit(
            current,
            node,
            Operation::Pure {
                operation: PureOperation::ConstructVariant {
                    definition,
                    variant_ordinal: ordinal,
                },
                arguments,
                result_type: self.result_type.clone(),
            },
            self.result_type.clone(),
            Ownership::Copy,
        )?;
        Ok((current, returned))
    }
    fn bind_match_pattern(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        environment: &mut LoweringEnvironment,
        base: ValueId,
        bindings: &[(BinderId, Vec<PatternStep>, SsaType)],
        owned: bool,
    ) -> Result<Vec<(LoweringBinding, Option<ValueId>)>, LoweringError> {
        let affine = self
            .value_definition(base)
            .is_some_and(|value| value.ownership == Ownership::Affine);
        let token = if affine && !owned && !bindings.is_empty() {
            let token = self.emit(
                block,
                node,
                Operation::BeginAccess {
                    root: base,
                    mode: AccessMode::Read,
                },
                SsaType::AccessToken,
                Ownership::Affine,
            )?;
            let binding = LoweringBinding::Reservation(token);
            environment.insert(binding.clone(), token);
            self.cleanup_scopes.push(binding);
            Some(token)
        } else {
            None
        };
        let unpacked = if owned {
            self.emit_results(
                block,
                node,
                Operation::UnpackPattern {
                    value: base,
                    paths: bindings
                        .iter()
                        .map(|(_, path, _)| path.clone().into_boxed_slice())
                        .collect(),
                },
                bindings
                    .iter()
                    .map(|(_, _, ty)| (ty.clone(), Ownership::Copy)),
            )?
        } else {
            Box::new([])
        };
        let mut previous = Vec::new();
        for (index, (binder, path, ty)) in bindings.iter().enumerate() {
            let value = if owned {
                unpacked[index]
            } else {
                self.emit(
                    block,
                    node,
                    Operation::Pure {
                        operation: if token.is_some() {
                            PureOperation::PatternBorrow {
                                path: path.clone().into_boxed_slice(),
                            }
                        } else {
                            PureOperation::PatternProject {
                                path: path.clone().into_boxed_slice(),
                            }
                        },
                        arguments: std::iter::once(base).chain(token).collect(),
                        result_type: ty.clone(),
                    },
                    ty.clone(),
                    Ownership::Copy,
                )?
            };
            let binding = LoweringBinding::Source(binder.clone());
            if self
                .value_definition(value)
                .is_some_and(|value| value.ownership == Ownership::Affine)
            {
                self.cleanup_scopes.push(binding.clone());
            }
            previous.push((binding.clone(), environment.insert(binding, value)));
        }
        Ok(previous)
    }

    fn close_match_bindings(
        &mut self,
        node: NodeIndex,
        block: Option<BlockId>,
        environment: &mut LoweringEnvironment,
        depth: usize,
        previous: Vec<(LoweringBinding, Option<ValueId>)>,
    ) -> Result<(), LoweringError> {
        if let Some(block) = block {
            self.emit_scope_cleanup(block, node, environment, depth)?;
        }
        for binding in &self.cleanup_scopes[depth..] {
            environment.remove(binding);
        }
        self.cleanup_scopes.truncate(depth);
        for (binding, value) in previous {
            if let Some(value) = value {
                environment.insert(binding, value);
            } else {
                environment.remove(&binding);
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_match(
        &mut self,
        node: NodeIndex,
        scrutinee: NodeIndex,
        arms: &[MatchArm],
        block: BlockId,
        environment: &mut LoweringEnvironment,
        result_type: SsaType,
        used: bool,
    ) -> Result<CompileFlow, LoweringError> {
        if arms.is_empty() {
            return Err(LoweringError::Signature);
        }
        // Reading a field gives a view of a value that its record still owns.
        let field = matches!(
            self.graph.nodes()[scrutinee.get() as usize].operation(),
            SemanticOp::ProjectField { .. } | SemanticOp::Contents { .. }
        );
        let (mut cursor, scrutinee) = open_flow!(self.compile(scrutinee, block, environment)?);
        let cleanup_depth = self.cleanup_scopes.len();
        let affine = self
            .value_definition(scrutinee)
            .is_some_and(|value| value.ownership == Ownership::Affine);
        let existing = environment
            .iter()
            .find(|(_, value)| **value == scrutinee)
            .map(|(binding, _)| binding.clone());
        let temporary = affine && existing.is_none();
        let owned = temporary && !field;
        let scrutinee_binding = existing.unwrap_or(LoweringBinding::Temporary(scrutinee));
        if temporary {
            // Keep the scrutinee alive through failed pattern tests.
            environment.insert(scrutinee_binding.clone(), scrutinee);
            self.cleanup_scopes.push(scrutinee_binding.clone());
        }
        let mut cursor_environment = environment.clone();
        let mut outcomes = Vec::<(BlockId, ValueId, LoweringEnvironment)>::new();

        for (ordinal, arm) in arms.iter().enumerate() {
            let last = ordinal + 1 == arms.len();
            let shape = pattern_shape(arm.pattern()).ok_or(LoweringError::UnsupportedOperation)?;
            let cursor_scrutinee = if affine {
                *cursor_environment
                    .get(&scrutinee_binding)
                    .ok_or(LoweringError::Signature)?
            } else {
                scrutinee
            };
            let arm_block = self.new_block(None)?;
            let mut arm_environment = cursor_environment.clone();
            let arm_arguments = self.transfer_affine(arm_block, &mut arm_environment)?;
            let mut next_environment = cursor_environment.clone();
            let mut next = if last && pattern_irrefutable(arm.pattern()) && arm.guard().is_none() {
                self.block_mut(cursor)?.terminator = Some(Terminator::Jump(Edge::new(
                    EdgeId::new(0),
                    arm_block,
                    arm_arguments,
                )));
                None
            } else {
                let test = self.emit(
                    cursor,
                    node,
                    Operation::Pure {
                        operation: PureOperation::PatternTest {
                            pattern: shape.clone(),
                        },
                        arguments: Box::new([cursor_scrutinee]),
                        result_type: SsaType::Language(CanonicalType::Primitive(
                            PrimitiveType::Bool,
                        )),
                    },
                    SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool)),
                    Ownership::Copy,
                )?;
                let next = self.new_block(None)?;
                let next_arguments = self.transfer_affine(next, &mut next_environment)?;
                self.block_mut(cursor)?.terminator = Some(Terminator::Branch {
                    condition: test,
                    then_edge: Edge::new(EdgeId::new(0), arm_block, arm_arguments),
                    else_edge: Edge::new(EdgeId::new(0), next, next_arguments),
                });
                Some(next)
            };

            let scrutinee_type = self
                .value_definition(cursor_scrutinee)
                .ok_or(LoweringError::Signature)?
                .ty()
                .clone();
            let mut bindings = Vec::new();
            pattern_bindings(arm.pattern(), &mut Vec::new(), &mut bindings)?;
            let bindings = bindings
                .into_iter()
                .filter_map(|(binder, path)| {
                    match self.binder_type(&binder, &shape, &scrutinee_type, &path) {
                        Ok(Some(ty)) => Some(Ok((binder, path, ty))),
                        Ok(None) => None,
                        Err(error) => Some(Err(error)),
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            let arm_cleanup_depth = self.cleanup_scopes.len();
            let mut kept_previous = None;
            let body_start = if let Some(guard) = arm.guard() {
                let base = if affine {
                    *arm_environment
                        .get(&scrutinee_binding)
                        .ok_or(LoweringError::Signature)?
                } else {
                    scrutinee
                };
                let previous = self.bind_match_pattern(
                    node,
                    arm_block,
                    &mut arm_environment,
                    base,
                    &bindings,
                    false,
                )?;
                let keep_borrowed = !owned && !bindings.is_empty();
                let failed = next.ok_or(LoweringError::Signature)?;
                match self.compile(guard, arm_block, &mut arm_environment)? {
                    CompileFlow::Terminated => {
                        self.close_match_bindings(
                            node,
                            None,
                            &mut arm_environment,
                            arm_cleanup_depth,
                            previous,
                        )?;
                        None
                    }
                    CompileFlow::Open(guard_end, guard_value) => {
                        // A non-consuming arm keeps the guard's pattern projections and
                        // read access into the body instead of re-projecting after the
                        // guard, where an inner match on the same scrutinee may dominate
                        // with a conflicting variant test.
                        let has_borrowed_cleanup =
                            keep_borrowed && self.cleanup_scopes.len() > arm_cleanup_depth;
                        if has_borrowed_cleanup {
                            let body = self.new_block(None)?;
                            let refused = self.new_block(None)?;
                            let mut refused_environment = arm_environment.clone();
                            let body_arguments =
                                self.transfer_affine(body, &mut arm_environment)?;
                            let refused_arguments =
                                self.transfer_affine(refused, &mut refused_environment)?;
                            self.block_mut(guard_end)?.terminator = Some(Terminator::Branch {
                                condition: guard_value,
                                then_edge: Edge::new(EdgeId::new(0), body, body_arguments),
                                else_edge: Edge::new(EdgeId::new(0), refused, refused_arguments),
                            });
                            let saved_scopes = self.cleanup_scopes[arm_cleanup_depth..].to_vec();
                            self.close_match_bindings(
                                node,
                                Some(refused),
                                &mut refused_environment,
                                arm_cleanup_depth,
                                previous.clone(),
                            )?;
                            if next_environment.keys().eq(refused_environment.keys()) {
                                let keys = next_environment.keys().cloned().collect::<Vec<_>>();
                                for binding in keys {
                                    let before = *cursor_environment
                                        .get(&binding)
                                        .ok_or(LoweringError::Signature)?;
                                    let after = *refused_environment
                                        .get(&binding)
                                        .ok_or(LoweringError::Signature)?;
                                    let definition = self
                                        .value_definition(before)
                                        .cloned()
                                        .ok_or(LoweringError::Signature)?;
                                    if definition.ownership == Ownership::Copy && before != after {
                                        let parameter = self.add_parameter(
                                            failed,
                                            definition.ty().clone(),
                                            Ownership::Copy,
                                        )?;
                                        next_environment.insert(binding, parameter);
                                        let Some(Terminator::Branch { else_edge, .. }) =
                                            &mut self.block_mut(cursor)?.terminator
                                        else {
                                            return Err(LoweringError::Signature);
                                        };
                                        let mut arguments =
                                            std::mem::take(&mut else_edge.arguments).into_vec();
                                        arguments.push(EdgeArgument::Value(before));
                                        else_edge.arguments = arguments.into_boxed_slice();
                                    }
                                }
                                let fallback_arguments = self
                                    .block_mut(failed)?
                                    .parameters
                                    .iter()
                                    .map(|parameter| {
                                        let binding = next_environment
                                            .iter()
                                            .find(|(_, value)| **value == parameter.id)
                                            .map(|(binding, _)| binding)
                                            .ok_or(LoweringError::Signature)?;
                                        Ok(EdgeArgument::Value(
                                            *refused_environment
                                                .get(binding)
                                                .ok_or(LoweringError::Signature)?,
                                        ))
                                    })
                                    .collect::<Result<Vec<_>, LoweringError>>()?;
                                self.block_mut(refused)?.terminator = Some(Terminator::Jump(
                                    Edge::new(EdgeId::new(0), failed, fallback_arguments),
                                ));
                            } else {
                                self.drop_partial_moves(
                                    node,
                                    &mut [
                                        (failed, &mut next_environment),
                                        (refused, &mut refused_environment),
                                    ],
                                )?;
                                let join = self.new_block(None)?;
                                let (mut failed_arguments, mut refused_arguments) =
                                    (vec![], vec![]);
                                next_environment = self.merge_environments(
                                    join,
                                    &next_environment,
                                    &refused_environment,
                                    &mut failed_arguments,
                                    &mut refused_arguments,
                                )?;
                                for (block, arguments) in
                                    [(failed, failed_arguments), (refused, refused_arguments)]
                                {
                                    self.block_mut(block)?.terminator = Some(Terminator::Jump(
                                        Edge::new(EdgeId::new(0), join, arguments),
                                    ));
                                }
                                next = Some(join);
                            }
                            self.cleanup_scopes.extend(saved_scopes);
                            kept_previous = Some(previous);
                            Some(body)
                        } else {
                            let mut refused_environment = if keep_borrowed {
                                let mut env = arm_environment.clone();
                                for (binding, value) in &previous {
                                    if let Some(value) = value {
                                        env.insert(binding.clone(), *value);
                                    } else {
                                        env.remove(binding);
                                    }
                                }
                                kept_previous = Some(previous);
                                env
                            } else {
                                self.close_match_bindings(
                                    node,
                                    Some(guard_end),
                                    &mut arm_environment,
                                    arm_cleanup_depth,
                                    previous,
                                )?;
                                arm_environment.clone()
                            };
                            if next_environment.keys().eq(refused_environment.keys()) {
                                let keys = next_environment.keys().cloned().collect::<Vec<_>>();
                                for binding in keys {
                                    let before = *cursor_environment
                                        .get(&binding)
                                        .ok_or(LoweringError::Signature)?;
                                    let after = *refused_environment
                                        .get(&binding)
                                        .ok_or(LoweringError::Signature)?;
                                    let definition = self
                                        .value_definition(before)
                                        .cloned()
                                        .ok_or(LoweringError::Signature)?;
                                    if definition.ownership == Ownership::Copy && before != after {
                                        let parameter = self.add_parameter(
                                            failed,
                                            definition.ty().clone(),
                                            Ownership::Copy,
                                        )?;
                                        next_environment.insert(binding, parameter);
                                        let Some(Terminator::Branch { else_edge, .. }) =
                                            &mut self.block_mut(cursor)?.terminator
                                        else {
                                            return Err(LoweringError::Signature);
                                        };
                                        let mut arguments =
                                            std::mem::take(&mut else_edge.arguments).into_vec();
                                        arguments.push(EdgeArgument::Value(before));
                                        else_edge.arguments = arguments.into_boxed_slice();
                                    }
                                }
                                let body = self.new_block(None)?;
                                let fallback_arguments = self
                                    .block_mut(failed)?
                                    .parameters
                                    .iter()
                                    .map(|parameter| {
                                        let binding = next_environment
                                            .iter()
                                            .find(|(_, value)| **value == parameter.id)
                                            .map(|(binding, _)| binding)
                                            .ok_or(LoweringError::Signature)?;
                                        Ok(EdgeArgument::Value(
                                            *refused_environment
                                                .get(binding)
                                                .ok_or(LoweringError::Signature)?,
                                        ))
                                    })
                                    .collect::<Result<Vec<_>, LoweringError>>()?;
                                let body_arguments =
                                    self.transfer_affine(body, &mut arm_environment)?;
                                self.block_mut(guard_end)?.terminator = Some(Terminator::Branch {
                                    condition: guard_value,
                                    then_edge: Edge::new(EdgeId::new(0), body, body_arguments),
                                    else_edge: Edge::new(
                                        EdgeId::new(0),
                                        failed,
                                        fallback_arguments,
                                    ),
                                });
                                Some(body)
                            } else {
                                // The guard took or filled an outside variable. The next arm
                                // can follow a failed pattern or a false guard, and only one
                                // of them still holds the value, so each cleans up first.
                                let refused = self.new_block(None)?;
                                let refused_arguments =
                                    self.transfer_affine(refused, &mut refused_environment)?;
                                let body = self.new_block(None)?;
                                let body_arguments =
                                    self.transfer_affine(body, &mut arm_environment)?;
                                self.block_mut(guard_end)?.terminator = Some(Terminator::Branch {
                                    condition: guard_value,
                                    then_edge: Edge::new(EdgeId::new(0), body, body_arguments),
                                    else_edge: Edge::new(
                                        EdgeId::new(0),
                                        refused,
                                        refused_arguments,
                                    ),
                                });
                                self.drop_partial_moves(
                                    node,
                                    &mut [
                                        (failed, &mut next_environment),
                                        (refused, &mut refused_environment),
                                    ],
                                )?;
                                let join = self.new_block(None)?;
                                let (mut failed_arguments, mut refused_arguments) =
                                    (vec![], vec![]);
                                next_environment = self.merge_environments(
                                    join,
                                    &next_environment,
                                    &refused_environment,
                                    &mut failed_arguments,
                                    &mut refused_arguments,
                                )?;
                                for (block, arguments) in
                                    [(failed, failed_arguments), (refused, refused_arguments)]
                                {
                                    self.block_mut(block)?.terminator = Some(Terminator::Jump(
                                        Edge::new(EdgeId::new(0), join, arguments),
                                    ));
                                }
                                next = Some(join);
                                Some(body)
                            }
                        }
                    }
                }
            } else {
                Some(arm_block)
            };
            if let Some(body_start) = body_start {
                let base = if affine {
                    *arm_environment
                        .get(&scrutinee_binding)
                        .ok_or(LoweringError::Signature)?
                } else {
                    scrutinee
                };
                if owned {
                    arm_environment.remove(&scrutinee_binding);
                } else if temporary && bindings.is_empty() {
                    // With nothing bound, the arm may replace or take the record.
                    self.drop_binding(body_start, node, &mut arm_environment, &scrutinee_binding)?;
                }
                let previous_bindings = if let Some(previous) = kept_previous {
                    previous
                } else {
                    self.bind_match_pattern(
                        node,
                        body_start,
                        &mut arm_environment,
                        base,
                        &bindings,
                        owned,
                    )?
                };
                let flow = self.compile_use(arm.body(), body_start, &mut arm_environment, used)?;
                self.csv_arm(arm.body(), &flow)?;
                let end = match flow {
                    CompileFlow::Open(end, _) => Some(end),
                    CompileFlow::Terminated => None,
                };
                self.close_match_bindings(
                    node,
                    end,
                    &mut arm_environment,
                    arm_cleanup_depth,
                    previous_bindings,
                )?;
                if temporary
                    && !owned
                    && let Some(end) = end
                {
                    self.drop_binding(end, node, &mut arm_environment, &scrutinee_binding)?;
                }
                if let CompileFlow::Open(end, value) = flow {
                    outcomes.push((end, value, arm_environment));
                }
            }

            if let Some(next) = next {
                cursor = next;
                cursor_environment = next_environment;
                if last {
                    self.terminate_match_failure(cursor, node, &cursor_environment)?;
                }
            }
        }
        self.cleanup_scopes.truncate(cleanup_depth);

        if outcomes.is_empty() {
            return Ok(CompileFlow::Terminated);
        }
        if outcomes.len() == 1 {
            let (block, value, result_environment) =
                outcomes.pop().ok_or(LoweringError::InvalidNode)?;
            *environment = result_environment;
            return Ok(CompileFlow::Open(block, value));
        }
        let result_type = if used {
            result_type
        } else {
            let mut results = outcomes
                .iter_mut()
                .map(|(block, value, _)| (*block, value))
                .collect::<Vec<_>>();
            self.unused_results(node, result_type, &mut results)?
        };
        let ownership =
            self.join_ownership(&result_type, outcomes.iter().map(|(_, value, _)| *value))?;
        self.drop_partial_moves(
            node,
            &mut outcomes
                .iter_mut()
                .map(|(block, _, env)| (*block, env))
                .collect::<Vec<_>>(),
        )?;
        let join = self.new_block(Some((result_type, ownership)))?;
        let result = self.block_mut(join)?.parameters[0].id;
        let mut arguments = outcomes
            .iter()
            .map(|(_, value, _)| vec![EdgeArgument::Value(*value)])
            .collect::<Vec<_>>();
        let keys = outcomes[0].2.keys().cloned().collect::<Vec<_>>();
        if outcomes
            .iter()
            .any(|(_, _, candidate)| candidate.keys().ne(keys.iter()))
        {
            return Err(LoweringError::Signature);
        }
        let mut merged = BTreeMap::new();
        for binder in keys {
            let values = outcomes
                .iter()
                .map(|(_, _, candidate)| {
                    candidate
                        .get(&binder)
                        .copied()
                        .ok_or(LoweringError::Signature)
                })
                .collect::<Result<Vec<_>, _>>()?;
            if values.windows(2).all(|pair| pair[0] == pair[1]) {
                merged.insert(binder, values[0]);
                continue;
            }
            let definition = self
                .value_definition(values[0])
                .cloned()
                .ok_or(LoweringError::Signature)?;
            if values.iter().skip(1).any(|value| {
                self.value_definition(*value).is_none_or(|candidate| {
                    candidate.ty() != definition.ty() || candidate.ownership != definition.ownership
                })
            }) {
                return Err(LoweringError::Signature);
            }
            let parameter =
                self.add_parameter(join, definition.ty().clone(), definition.ownership)?;
            for (edge_arguments, value) in arguments.iter_mut().zip(values) {
                edge_arguments.push(EdgeArgument::Value(value));
            }
            merged.insert(binder, parameter);
        }
        for ((end, _, _), edge_arguments) in outcomes.into_iter().zip(arguments) {
            self.block_mut(end)?.terminator = Some(Terminator::Jump(Edge::new(
                EdgeId::new(0),
                join,
                edge_arguments,
            )));
        }
        *environment = merged;
        Ok(CompileFlow::Open(join, result))
    }

    fn binder_type(
        &mut self,
        binder: &BinderId,
        shape: &PatternShape,
        scrutinee_type: &SsaType,
        path: &[PatternStep],
    ) -> Result<Option<SsaType>, LoweringError> {
        let mut found = None;
        let mut written_only = false;
        for node in self.graph.nodes() {
            let candidate = match node.operation() {
                SemanticOp::LocalRead { binder: actual } | SemanticOp::Move { binder: actual }
                    if actual == binder =>
                {
                    Some(node.facts().canonical_type().clone())
                }
                SemanticOp::LocalWrite {
                    binder: actual,
                    value,
                }
                | SemanticOp::ReplaceDrop {
                    binder: actual,
                    value,
                } if actual == binder => Some(
                    self.graph.nodes()[value.get() as usize]
                        .facts()
                        .canonical_type()
                        .clone(),
                ),
                SemanticOp::IndexWrite { binder: actual, .. }
                | SemanticOp::ProjectedWrite { binder: actual, .. }
                | SemanticOp::Drop { binder: actual }
                    if actual == binder =>
                {
                    written_only = true;
                    None
                }
                _ => None,
            };
            if let Some(ty) = candidate {
                let ty = SsaType::Language(ty);
                if found.as_ref().is_some_and(|found| found != &ty) {
                    return Err(LoweringError::Signature);
                }
                found = Some(ty);
            }
        }
        if found.is_some() || !written_only {
            return Ok(found);
        }
        let SsaType::Language(root) = scrutinee_type else {
            return Err(LoweringError::Signature);
        };
        let context = self
            .graph
            .nominal_context()
            .ok_or(LoweringError::Signature)?;
        let limits = anvl_semantic::AdmissionLimits::new(
            self.limits.path_work.max(1024),
            self.limits.path_work.max(1024),
            MAX_SAFE_LOWERING_DEPTH,
        )
        .ok_or(LoweringError::Signature)?;
        let mut budget = anvl_semantic::AdmissionBudget::new(limits);
        let projected = pattern_admission::project_type(
            path,
            root,
            shape,
            &context,
            self.graph.target_pointer_width(),
            &mut budget,
        )
        .map_err(LoweringError::Admission)?;
        Ok(Some(SsaType::Language(projected)))
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_loop(
        &mut self,
        body: NodeIndex,
        block: BlockId,
        environment: &mut LoweringEnvironment,
        result_type: SsaType,
    ) -> Result<CompileFlow, LoweringError> {
        self.drop_spent(block, body, environment)?;
        let binders = environment.keys().cloned().collect::<Vec<_>>();
        let carried = binders
            .iter()
            .map(|binder| {
                let value = *environment.get(binder).ok_or(LoweringError::Signature)?;
                let definition = self
                    .value_definition(value)
                    .cloned()
                    .ok_or(LoweringError::Signature)?;
                Ok((value, definition.ty().clone(), definition.ownership))
            })
            .collect::<Result<Vec<_>, LoweringError>>()?;
        let header = self.new_block(None)?;
        let mut header_environment = BTreeMap::new();
        for (binder, (_, ty, ownership)) in binders.iter().zip(carried.iter()) {
            let parameter = self.add_parameter(header, ty.clone(), *ownership)?;
            header_environment.insert(binder.clone(), parameter);
        }
        self.block_mut(block)?.terminator = Some(Terminator::Jump(Edge::new(
            EdgeId::new(0),
            header,
            carried
                .iter()
                .map(|(value, _, _)| EdgeArgument::Value(*value)),
        )));

        let has_break = self.contains_current_loop_break(body)?;
        if !has_break
            && result_type != SsaType::Language(CanonicalType::Primitive(PrimitiveType::Never))
        {
            return Err(LoweringError::Signature);
        }
        let exit = if has_break {
            Some(self.new_block(Some((result_type, Ownership::Copy)))?)
        } else {
            None
        };
        self.loops.push(LoopContext {
            node: body,
            header,
            binders: binders.clone().into_boxed_slice(),
            counter: None,
            cleanup_depth: self.cleanup_scopes.len(),
            exits: Vec::new(),
        });
        *environment = header_environment;
        let body_flow = self.compile_use(body, header, environment, false)?;
        let context = self.loops.pop().ok_or(LoweringError::InvalidNode)?;
        if let CompileFlow::Open(end, _) = body_flow {
            self.repeat_loop(end, body, environment, &context)?;
        }
        let Some(exit) = exit else {
            return Ok(CompileFlow::Terminated);
        };
        if context.exits.is_empty() {
            // Every `break` is unreachable, and so is what follows the loop.
            self.unused.insert(exit.get() as usize);
            return Ok(CompileFlow::Terminated);
        }
        let result = self.block_mut(exit)?.parameters[0].id;
        *environment = self.join_exits(body, exit, &binders, context.exits)?;
        Ok(CompileFlow::Open(exit, result))
    }

    /// The bindings declared outside the current loop that still hold a value.
    fn outer_bindings(
        &self,
        environment: &LoweringEnvironment,
        context: &LoopContext,
    ) -> LoweringEnvironment {
        let outer = &self.cleanup_scopes[..context.cleanup_depth];
        environment
            .iter()
            .filter(|(binding, _)| context.binders.contains(binding) || outer.contains(binding))
            .map(|(binding, value)| (binding.clone(), *value))
            .collect()
    }

    /// A variable that was empty when the loop began is empty again at each
    /// repeat, so drop what the body put into it.
    fn drop_refilled(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        environment: &mut LoweringEnvironment,
        context: &LoopContext,
    ) -> Result<(), LoweringError> {
        let lent = self.entry_inout.iter().cloned();
        let refilled = self.cleanup_scopes[..context.cleanup_depth]
            .iter()
            .cloned()
            .chain(lent.map(LoweringBinding::Source))
            .filter(|binding| !context.binders.contains(binding))
            .collect::<Vec<_>>();
        for binding in refilled.iter().rev() {
            self.drop_binding(block, node, environment, binding)?;
        }
        Ok(())
    }

    /// What the next pass starts with. A spent variable has no value to pass,
    /// so note it and let `lower_function` start again.
    fn repeat_arguments(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        environment: &LoweringEnvironment,
        context: &LoopContext,
    ) -> Result<Vec<EdgeArgument>, LoweringError> {
        let next = match context.counter {
            Some(counter) => Some(self.next_number(block, node, counter)?),
            None => None,
        };
        let header = &self.blocks[context.header.get() as usize];
        let binders = context.binders.iter().zip(&header.parameters);
        let kept = binders
            .map(|(binder, parameter)| {
                let value = environment.get(binder).copied().unwrap_or_else(|| {
                    let spent = (context.node, binder.clone());
                    self.spent.borrow_mut().insert(spent);
                    parameter.id
                });
                EdgeArgument::Value(value)
            })
            .chain(next.map(EdgeArgument::Value));
        Ok(kept.collect())
    }

    fn next_number(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        number: ValueId,
    ) -> Result<ValueId, LoweringError> {
        let definition = self.value_definition(number);
        let ty = definition.ok_or(LoweringError::Signature)?.ty().clone();
        let next = Operation::Pure {
            operation: PureOperation::Next,
            arguments: Box::new([number]),
            result_type: ty.clone(),
        };
        self.emit(block, node, next, ty, Ownership::Copy)
    }

    fn drop_spent(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        environment: &mut LoweringEnvironment,
    ) -> Result<(), LoweringError> {
        let spent = self.spent.borrow().iter().cloned().collect::<Vec<_>>();
        for (_, binding) in spent.iter().filter(|(repeated, _)| *repeated == node) {
            self.drop_binding(block, node, environment, binding)?;
        }
        Ok(())
    }

    fn repeat_loop(
        &mut self,
        end: BlockId,
        node: NodeIndex,
        environment: &mut LoweringEnvironment,
        context: &LoopContext,
    ) -> Result<(), LoweringError> {
        self.drop_refilled(end, node, environment, context)?;
        let arguments = self.repeat_arguments(end, node, environment, context)?;
        self.block_mut(end)?.terminator = Some(Terminator::Jump(Edge::new(
            EdgeId::new(0),
            context.header,
            arguments,
        )));
        Ok(())
    }

    /// Join every way out of a loop. A value that one of them has used up is
    /// dropped on the others.
    fn join_exits(
        &mut self,
        node: NodeIndex,
        exit: BlockId,
        binders: &[LoweringBinding],
        mut exits: Vec<LoopExit>,
    ) -> Result<LoweringEnvironment, LoweringError> {
        self.drop_partial_moves(
            node,
            &mut exits
                .iter_mut()
                .map(|(block, _, values)| (*block, values))
                .collect::<Vec<_>>(),
        )?;
        let kept = &exits.first().ok_or(LoweringError::Signature)?.2;
        let keys = binders
            .iter()
            .filter(|binder| kept.contains_key(*binder))
            .chain(kept.keys().filter(|binder| !binders.contains(binder)))
            .map(|binder| (binder.clone(), kept[binder]))
            .collect::<Vec<_>>();
        let mut environment = LoweringEnvironment::new();
        for (binder, value) in &keys {
            let definition = self
                .value_definition(*value)
                .cloned()
                .ok_or(LoweringError::Signature)?;
            let parameter =
                self.add_parameter(exit, definition.ty().clone(), definition.ownership)?;
            environment.insert(binder.clone(), parameter);
        }
        for (block, result, values) in exits {
            let arguments = std::iter::once(result)
                .chain(keys.iter().map(|(binder, _)| values[binder]))
                .map(EdgeArgument::Value)
                .collect::<Vec<_>>();
            let edge = Edge::new(EdgeId::new(0), exit, arguments);
            match &mut self.block_mut(block)?.terminator {
                // The false side of a `while` condition already branches here.
                Some(Terminator::Branch { else_edge, .. }) => *else_edge = edge,
                terminator => *terminator = Some(Terminator::Jump(edge)),
            }
        }
        Ok(environment)
    }

    fn contains_current_loop_break(&mut self, root: NodeIndex) -> Result<bool, LoweringError> {
        let mut pending = vec![root];
        let mut seen = BTreeSet::new();
        while let Some(node) = pending.pop() {
            self.charge()?;
            if !seen.insert(node) {
                continue;
            }
            let operation = usize::try_from(node.get())
                .ok()
                .and_then(|index| self.graph.nodes().get(index))
                .map(|node| node.operation())
                .ok_or(LoweringError::InvalidNode)?;
            match operation {
                // `break { return x; }` never reaches the end of the loop.
                SemanticOp::Break(Some(value))
                    if *self.graph.nodes()[value.get() as usize]
                        .facts()
                        .canonical_type()
                        == CanonicalType::Primitive(PrimitiveType::Never) =>
                {
                    pending.push(*value);
                }
                SemanticOp::Break(_) => return Ok(true),
                SemanticOp::ProjectedWrite {
                    value, projections, ..
                } => {
                    pending.push(*value);
                    pending.extend(projections.iter().filter_map(|step| match step {
                        anvl_runtime::PlaceProjection::Index(index) => Some(*index),
                        _ => None,
                    }));
                }
                // A `break` in here ends the inner loop, unless it is in the part
                // that decides whether that loop runs.
                SemanticOp::Loop { .. } => {}
                SemanticOp::While { condition, .. } => pending.push(*condition),
                SemanticOp::For { start, end, .. } => pending.extend([*start, *end]),
                SemanticOp::Block { statements, tail } => {
                    pending.extend(statements.iter().copied());
                    pending.extend(*tail);
                }
                SemanticOp::Let {
                    initializer, body, ..
                }
                | SemanticOp::Binary {
                    left: initializer,
                    right: body,
                    ..
                }
                | SemanticOp::ShortCircuit {
                    left: initializer,
                    right: body,
                    ..
                }
                | SemanticOp::Index {
                    base: initializer,
                    index: body,
                }
                | SemanticOp::IndexWrite {
                    value: initializer,
                    index: body,
                    ..
                } => pending.extend([*initializer, *body]),
                SemanticOp::If {
                    condition,
                    then_node,
                    else_node,
                } => pending.extend([*condition, *then_node, *else_node]),
                SemanticOp::LocalWrite { value, .. }
                | SemanticOp::FunctionView { operand: value }
                | SemanticOp::Unary { operand: value, .. }
                | SemanticOp::Convert { operand: value, .. }
                | SemanticOp::Copy { operand: value }
                | SemanticOp::ArrayRepeat { seed: value, .. }
                | SemanticOp::Propagate { operand: value, .. }
                | SemanticOp::ContractCheck {
                    condition: value, ..
                }
                | SemanticOp::Assert { condition: value }
                | SemanticOp::PanicExplicit { message: value }
                | SemanticOp::Return(value) => pending.push(*value),
                SemanticOp::Call { arguments, .. } => {
                    pending.extend(arguments.iter().map(|argument| argument.value()));
                }
                SemanticOp::IndirectCall { callee, arguments } => {
                    pending.push(*callee);
                    pending.extend(arguments.iter().map(|argument| argument.value()));
                }
                SemanticOp::ConstructRecord {
                    fields_in_evaluation_order,
                    ..
                } => pending.extend(fields_in_evaluation_order.iter().map(|(_, value)| *value)),
                SemanticOp::ProjectField { base, .. } => pending.push(*base),
                SemanticOp::ConstructVariant { payload, .. } => pending.extend(*payload),
                SemanticOp::Unbox { operand } | SemanticOp::Contents { operand } => {
                    pending.push(*operand);
                }
                SemanticOp::TextQuery { text, index, .. } => {
                    pending.push(*text);
                    pending.extend(*index);
                }
                SemanticOp::Match { scrutinee, arms } => {
                    pending.push(*scrutinee);
                    for arm in arms {
                        pending.extend(arm.guard());
                        pending.push(arm.body());
                    }
                }
                SemanticOp::Tuple(values)
                | SemanticOp::Array(values)
                | SemanticOp::HostCall {
                    arguments: values, ..
                }
                | SemanticOp::Allocate {
                    arguments: values, ..
                } => pending.extend(values.iter().copied()),
                SemanticOp::Literal(_)
                | SemanticOp::LocalRead { .. }
                | SemanticOp::Move { .. }
                | SemanticOp::Drop { .. }
                | SemanticOp::ReplaceDrop { .. }
                | SemanticOp::Continue
                | SemanticOp::Panic(_) => {}
            }
        }
        Ok(false)
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_while(
        &mut self,
        node: NodeIndex,
        repeats: Repeats,
        body: NodeIndex,
        mut block: BlockId,
        environment: &mut LoweringEnvironment,
        result_type: SsaType,
    ) -> Result<CompileFlow, LoweringError> {
        let unit_type = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit));
        if result_type != unit_type {
            return Err(LoweringError::Signature);
        }
        // Both ends of a range are worked out once, before the first pass.
        let mut range = None;
        if let Repeats::For { start, end, .. } = &repeats {
            let (current, start) = open_flow!(self.compile(*start, block, environment)?);
            let (current, end) = open_flow!(self.compile(*end, current, environment)?);
            block = current;
            range = Some((start, end));
        }
        self.drop_spent(block, node, environment)?;
        let binders = environment.keys().cloned().collect::<Vec<_>>();
        let carried = binders
            .iter()
            .map(|binder| {
                let value = *environment.get(binder).ok_or(LoweringError::Signature)?;
                let definition = self
                    .value_definition(value)
                    .cloned()
                    .ok_or(LoweringError::Signature)?;
                Ok((value, definition.ty().clone(), definition.ownership))
            })
            .collect::<Result<Vec<_>, LoweringError>>()?;
        let header = self.new_block(None)?;
        let mut header_environment = BTreeMap::new();
        for (binder, (_, ty, ownership)) in binders.iter().zip(carried.iter()) {
            let parameter = self.add_parameter(header, ty.clone(), *ownership)?;
            header_environment.insert(binder.clone(), parameter);
        }
        let mut counter = None;
        if let Some((start, _)) = range {
            let definition = self.value_definition(start);
            let ty = definition.ok_or(LoweringError::Signature)?.ty().clone();
            counter = Some(self.add_parameter(header, ty, Ownership::Copy)?);
        }
        self.block_mut(block)?.terminator = Some(Terminator::Jump(Edge::new(
            EdgeId::new(0),
            header,
            carried
                .iter()
                .map(|(value, _, _)| *value)
                .chain(range.map(|(start, _)| start))
                .map(EdgeArgument::Value),
        )));
        *environment = header_environment;
        let (condition_end, condition_value) = match (&repeats, counter, range) {
            (Repeats::While(condition), ..) => {
                open_flow!(self.compile(*condition, header, environment)?)
            }
            (Repeats::For { .. }, Some(number), Some((_, end))) => {
                let bool_type = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
                let below = Operation::Pure {
                    operation: PureOperation::Binary(BinaryOperator::Less),
                    arguments: Box::new([number, end]),
                    result_type: bool_type.clone(),
                };
                let below = self.emit(header, node, below, bool_type, Ownership::Copy)?;
                (header, below)
            }
            _ => return Err(LoweringError::InvalidNode),
        };
        let body_block = self.new_block(None)?;
        let exit = self.new_block(Some((unit_type.clone(), Ownership::Copy)))?;
        let result = self.block_mut(exit)?.parameters[0].id;
        let unit = self.emit(
            condition_end,
            node,
            Operation::Constant(Constant::Unit),
            unit_type,
            Ownership::Copy,
        )?;
        let mut finished = environment.clone();
        let body_arguments = self.transfer_affine(body_block, environment)?;
        if let (
            Repeats::For {
                binder: Some(binder),
                ..
            },
            Some(number),
        ) = (&repeats, counter)
        {
            environment.insert(LoweringBinding::Source(binder.clone()), number);
        }
        self.loops.push(LoopContext {
            node,
            header,
            binders: binders.clone().into_boxed_slice(),
            counter,
            cleanup_depth: self.cleanup_scopes.len(),
            exits: Vec::new(),
        });
        let body_flow = self.compile(body, body_block, environment)?;
        let context = self.loops.pop().ok_or(LoweringError::InvalidNode)?;
        if let CompileFlow::Open(end, _) = body_flow {
            self.repeat_loop(end, node, environment, &context)?;
        }
        // If some `break` used up a value, the false condition drops it in a
        // block of its own, because the body still owns it.
        let mut exits = context.exits;
        let separate = finished.keys().any(|binding| {
            exits
                .iter()
                .any(|(_, _, values)| !values.contains_key(binding))
        });
        let (leave, leave_arguments) = if separate {
            let leave = self.new_block(None)?;
            (leave, self.transfer_affine(leave, &mut finished)?)
        } else {
            (exit, Vec::new())
        };
        self.block_mut(condition_end)?.terminator = Some(Terminator::Branch {
            condition: condition_value,
            then_edge: Edge::new(EdgeId::new(0), body_block, body_arguments),
            else_edge: Edge::new(EdgeId::new(0), leave, leave_arguments),
        });
        let end = if separate { leave } else { condition_end };
        exits.push((end, unit, finished));
        *environment = self.join_exits(node, exit, &binders, exits)?;
        Ok(CompileFlow::Open(exit, result))
    }

    fn join_ownership(
        &self,
        ty: &SsaType,
        values: impl IntoIterator<Item = ValueId>,
    ) -> Result<Ownership, LoweringError> {
        let mut ownership = None;
        for value in values {
            let definition = self
                .value_definition(value)
                .ok_or(LoweringError::Signature)?;
            if definition.ty() != ty
                || ownership.is_some_and(|expected| expected != definition.ownership)
            {
                return Err(LoweringError::Signature);
            }
            ownership = Some(definition.ownership);
        }
        ownership.ok_or(LoweringError::Signature)
    }

    fn transfer_affine(
        &mut self,
        block: BlockId,
        environment: &mut LoweringEnvironment,
    ) -> Result<Vec<EdgeArgument>, LoweringError> {
        let mut arguments = Vec::new();
        for value in environment.values_mut() {
            let definition = self
                .value_definition(*value)
                .cloned()
                .ok_or(LoweringError::Signature)?;
            if definition.ownership == Ownership::Affine {
                arguments.push(EdgeArgument::Value(*value));
                *value = self.add_parameter(block, definition.ty().clone(), Ownership::Affine)?;
            }
        }
        Ok(arguments)
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_if(
        &mut self,
        node: NodeIndex,
        condition: NodeIndex,
        then_node: NodeIndex,
        else_node: NodeIndex,
        block: BlockId,
        environment: &mut LoweringEnvironment,
        ty: SsaType,
        used: bool,
    ) -> Result<CompileFlow, LoweringError> {
        let (condition_block, condition) =
            open_flow!(self.compile(condition, block, environment)?);
        let then_block = self.new_block(None)?;
        let else_block = self.new_block(None)?;
        let mut then_environment = environment.clone();
        let mut else_environment = environment.clone();
        let then_arguments = self.transfer_affine(then_block, &mut then_environment)?;
        let else_arguments = self.transfer_affine(else_block, &mut else_environment)?;
        self.block_mut(condition_block)?.terminator = Some(Terminator::Branch {
            condition,
            then_edge: Edge::new(EdgeId::new(0), then_block, then_arguments),
            else_edge: Edge::new(EdgeId::new(0), else_block, else_arguments),
        });

        let then_flow = self.compile_use(then_node, then_block, &mut then_environment, used)?;
        let else_flow = self.compile_use(else_node, else_block, &mut else_environment, used)?;

        let (then_end, mut then_value, else_end, mut else_value) = match (then_flow, else_flow) {
            (CompileFlow::Terminated, CompileFlow::Terminated) => {
                return Ok(CompileFlow::Terminated);
            }
            (CompileFlow::Open(block, value), CompileFlow::Terminated) => {
                *environment = then_environment;
                return Ok(CompileFlow::Open(block, value));
            }
            (CompileFlow::Terminated, CompileFlow::Open(block, value)) => {
                *environment = else_environment;
                return Ok(CompileFlow::Open(block, value));
            }
            (CompileFlow::Open(then_end, then_value), CompileFlow::Open(else_end, else_value)) => {
                (then_end, then_value, else_end, else_value)
            }
        };
        let ty = if used {
            ty
        } else {
            self.unused_results(
                node,
                ty,
                &mut [(then_end, &mut then_value), (else_end, &mut else_value)],
            )?
        };
        let ownership = self.join_ownership(&ty, [then_value, else_value])?;
        let join = self.new_block(Some((ty, ownership)))?;
        let join_value = self.block_mut(join)?.parameters[0].id;
        let mut then_arguments = vec![EdgeArgument::Value(then_value)];
        let mut else_arguments = vec![EdgeArgument::Value(else_value)];
        self.drop_partial_moves(
            node,
            &mut [
                (then_end, &mut then_environment),
                (else_end, &mut else_environment),
            ],
        )?;
        let merged = self.merge_environments(
            join,
            &then_environment,
            &else_environment,
            &mut then_arguments,
            &mut else_arguments,
        )?;
        *environment = merged;
        self.block_mut(then_end)?.terminator = Some(Terminator::Jump(Edge::new(
            EdgeId::new(0),
            join,
            then_arguments,
        )));
        self.block_mut(else_end)?.terminator = Some(Terminator::Jump(Edge::new(
            EdgeId::new(0),
            join,
            else_arguments,
        )));
        Ok(CompileFlow::Open(join, join_value))
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_short_circuit(
        &mut self,
        node: NodeIndex,
        operator: ShortCircuitOperator,
        left: NodeIndex,
        right: NodeIndex,
        block: BlockId,
        environment: &mut LoweringEnvironment,
        ty: SsaType,
    ) -> Result<CompileFlow, LoweringError> {
        let bool_type = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
        if ty != bool_type {
            return Err(LoweringError::Signature);
        }
        let (condition_block, left_value) = open_flow!(self.compile(left, block, environment)?);
        let right_block = self.new_block(None)?;
        let short_block = self.new_block(None)?;
        self.csv_charge(short_block, 1, 1);
        let mut right_environment = environment.clone();
        let mut short_environment = environment.clone();
        let right_arguments = self.transfer_affine(right_block, &mut right_environment)?;
        let short_arguments = self.transfer_affine(short_block, &mut short_environment)?;
        let (then_target, then_arguments, else_target, else_arguments) = match operator {
            ShortCircuitOperator::And => {
                (right_block, right_arguments, short_block, short_arguments)
            }
            ShortCircuitOperator::Or => {
                (short_block, short_arguments, right_block, right_arguments)
            }
        };
        self.block_mut(condition_block)?.terminator = Some(Terminator::Branch {
            condition: left_value,
            then_edge: Edge::new(EdgeId::new(0), then_target, then_arguments),
            else_edge: Edge::new(EdgeId::new(0), else_target, else_arguments),
        });
        let right_flow = self.compile(right, right_block, &mut right_environment)?;
        let (right_end, right_value) = match right_flow {
            CompileFlow::Open(block, value) => (block, value),
            CompileFlow::Terminated => {
                *environment = short_environment;
                return Ok(CompileFlow::Open(short_block, left_value));
            }
        };
        let join = self.new_block(Some((bool_type, Ownership::Copy)))?;
        let join_value = self.block_mut(join)?.parameters[0].id;
        let mut right_arguments = vec![EdgeArgument::Value(right_value)];
        let mut short_arguments = vec![EdgeArgument::Value(left_value)];
        // The skipped path still owns whatever the right operand takes.
        self.drop_partial_moves(
            node,
            &mut [
                (right_end, &mut right_environment),
                (short_block, &mut short_environment),
            ],
        )?;
        *environment = self.merge_environments(
            join,
            &right_environment,
            &short_environment,
            &mut right_arguments,
            &mut short_arguments,
        )?;
        self.block_mut(right_end)?.terminator = Some(Terminator::Jump(Edge::new(
            EdgeId::new(0),
            join,
            right_arguments,
        )));
        self.block_mut(short_block)?.terminator = Some(Terminator::Jump(Edge::new(
            EdgeId::new(0),
            join,
            short_arguments,
        )));
        Ok(CompileFlow::Open(join, join_value))
    }

    fn merge_environments(
        &mut self,
        join: BlockId,
        left: &LoweringEnvironment,
        right: &LoweringEnvironment,
        left_arguments: &mut Vec<EdgeArgument>,
        right_arguments: &mut Vec<EdgeArgument>,
    ) -> Result<LoweringEnvironment, LoweringError> {
        if left.keys().ne(right.keys()) {
            return Err(LoweringError::Signature);
        }
        let mut merged = BTreeMap::new();
        for (binder, left_value) in left {
            let right_value = *right.get(binder).ok_or(LoweringError::Signature)?;
            if *left_value == right_value {
                merged.insert(binder.clone(), *left_value);
                continue;
            }
            let left_definition = self
                .value_definition(*left_value)
                .cloned()
                .ok_or(LoweringError::Signature)?;
            let right_definition = self
                .value_definition(right_value)
                .cloned()
                .ok_or(LoweringError::Signature)?;
            if left_definition.ty() != right_definition.ty()
                || left_definition.ownership != right_definition.ownership
            {
                return Err(LoweringError::Signature);
            }
            let parameter = self.add_parameter(
                join,
                left_definition.ty().clone(),
                left_definition.ownership,
            )?;
            left_arguments.push(EdgeArgument::Value(*left_value));
            right_arguments.push(EdgeArgument::Value(right_value));
            merged.insert(binder.clone(), parameter);
        }
        Ok(merged)
    }

    fn drop_partial_moves(
        &mut self,
        node: NodeIndex,
        outcomes: &mut [(BlockId, &mut LoweringEnvironment)],
    ) -> Result<(), LoweringError> {
        let common = outcomes
            .first()
            .ok_or(LoweringError::Signature)?
            .1
            .keys()
            .filter(|binding| {
                outcomes
                    .iter()
                    .all(|(_, values)| values.contains_key(*binding))
            })
            .cloned()
            .collect::<BTreeSet<_>>();
        for (block, environment) in outcomes {
            let partial = environment
                .keys()
                .filter(|binding| !common.contains(*binding))
                .cloned()
                .collect::<Vec<_>>();
            for binding in partial {
                let value = environment
                    .remove(&binding)
                    .ok_or(LoweringError::Signature)?;
                if !matches!(binding, LoweringBinding::Source(_))
                    || self
                        .value_definition(value)
                        .is_none_or(|value| value.ownership != Ownership::Affine)
                {
                    return Err(LoweringError::Signature);
                }
                self.emit_no_result(*block, node, Operation::Drop { value })?;
            }
        }
        Ok(())
    }

    fn compile_checked(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        operation: CheckedOperation,
        arguments: impl IntoIterator<Item = ValueId>,
        result_type: SsaType,
        environment: &mut LoweringEnvironment,
    ) -> Result<CompileFlow, LoweringError> {
        self.compile_checked_with_cleanup(
            node,
            block,
            operation,
            arguments,
            result_type,
            [],
            environment,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_call(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        environment: &mut LoweringEnvironment,
        ty: SsaType,
        callee: LoweringCallee,
        arguments: &[anvl_runtime::CallArgument],
    ) -> Result<CompileFlow, LoweringError> {
        // The checker gives a call that never returns the type its place expects.
        let never = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Never));
        let ty = if self.never_returns(&callee) {
            never.clone()
        } else {
            ty
        };
        let never = ty == never;
        let cleanup_depth = self.cleanup_scopes.len();
        let mut current = block;
        let mut values = Vec::with_capacity(arguments.len());
        let mut argument_modes = Vec::with_capacity(arguments.len());
        let mut access_bindings = Vec::<Option<LoweringBinding>>::with_capacity(arguments.len());
        let mut inout_targets = Vec::new();
        let mut read_bindings = Vec::new();
        let mut read_temp_bindings = Vec::new();
        let mut read_field_views = Vec::<(usize, LoweringBinding, BinderId, Vec<u32>)>::new();
        let mut take_bindings = Vec::new();
        let mut inout_bindings = Vec::new();
        let mut deferred_owned_inout = Vec::<(usize, usize, BinderId, Vec<u32>)>::new();

        // Any affine root with at least one affine-field projected `inout` arg
        // is unpacked as one combined record tree right before the call.
        let mut unpacked_root_set = BTreeSet::new();
        for argument in arguments {
            if argument.mode() != RuntimeParameterMode::Inout || argument.projections().is_empty() {
                continue;
            }
            if argument
                .projections()
                .iter()
                .any(|step| matches!(step, anvl_runtime::PlaceProjection::Index(_)))
            {
                continue;
            }
            let Some(place) = argument.place() else {
                continue;
            };
            let Some(root_val) = environment.get(&LoweringBinding::Source(place.clone())) else {
                continue;
            };
            let Some(root_def) = self.value_definition(*root_val) else {
                continue;
            };
            if root_def.ownership != Ownership::Affine {
                continue;
            }
            let SsaType::Language(root_ty) = root_def.ty() else {
                continue;
            };
            let kinds: Vec<ProjectionKind> = argument
                .projections()
                .iter()
                .map(|step| match step {
                    anvl_runtime::PlaceProjection::Field(ordinal) => {
                        ProjectionKind::Field(*ordinal)
                    }
                    anvl_runtime::PlaceProjection::Index(_) => ProjectionKind::Index,
                })
                .collect();
            let leaf_ty = self.projected_language_type(root_ty, &kinds)?;
            if self.checked_ownership(&SsaType::Language(leaf_ty), Ownership::Copy)?
                == Ownership::Affine
            {
                unpacked_root_set.insert(place.clone());
            }
        }

        for argument in arguments {
            argument_modes.push(argument.mode());
            if argument.mode() == RuntimeParameterMode::Inout && !argument.projections().is_empty()
            {
                let place = argument.place().cloned().ok_or(LoweringError::Signature)?;
                let root_val = *environment
                    .get(&LoweringBinding::Source(place.clone()))
                    .ok_or(LoweringError::Signature)?;
                let root_def = self
                    .value_definition(root_val)
                    .cloned()
                    .ok_or(LoweringError::Signature)?;
                let SsaType::Language(root_ty) = root_def.ty().clone() else {
                    return Err(LoweringError::Signature);
                };
                let has_index = argument
                    .projections()
                    .iter()
                    .any(|step| matches!(step, anvl_runtime::PlaceProjection::Index(_)));
                if !has_index && unpacked_root_set.contains(&place) {
                    let ordinals: Vec<u32> = argument
                        .projections()
                        .iter()
                        .map(|step| match step {
                            anvl_runtime::PlaceProjection::Field(ordinal) => Ok(*ordinal),
                            anvl_runtime::PlaceProjection::Index(_) => {
                                Err(LoweringError::Signature)
                            }
                        })
                        .collect::<Result<_, _>>()?;
                    deferred_owned_inout.push((values.len(), inout_targets.len(), place, ordinals));
                    access_bindings.push(None);
                    inout_targets.push(InoutTarget::ProjectedOwnedUnpacked);
                    values.push(ValueId::new(0));
                    continue;
                }
                if root_def.ownership == Ownership::Copy {
                    let mut slot_val = root_val;
                    let mut slot_ty = root_ty;
                    let mut path = Vec::with_capacity(argument.projections().len());
                    let mut indices = Vec::new();
                    for step in argument.projections() {
                        match step {
                            anvl_runtime::PlaceProjection::Field(ordinal) => {
                                let next_ty = self.projected_language_type(
                                    &slot_ty,
                                    &[ProjectionKind::Field(*ordinal)],
                                )?;
                                slot_val = self.emit(
                                    current,
                                    node,
                                    Operation::Pure {
                                        operation: PureOperation::ProjectField {
                                            field_ordinal: *ordinal,
                                        },
                                        arguments: Box::new([slot_val]),
                                        result_type: SsaType::Language(next_ty.clone()),
                                    },
                                    SsaType::Language(next_ty.clone()),
                                    Ownership::Copy,
                                )?;
                                slot_ty = next_ty;
                                path.push(ProjectionKind::Field(*ordinal));
                            }
                            anvl_runtime::PlaceProjection::Index(idx_node) => {
                                let array_val = if matches!(slot_ty, CanonicalType::Array { .. }) {
                                    self.emit(
                                        current,
                                        node,
                                        Operation::Pure {
                                            operation: PureOperation::ArraySnapshot,
                                            arguments: Box::new([slot_val]),
                                            result_type: SsaType::Language(slot_ty.clone()),
                                        },
                                        SsaType::Language(slot_ty.clone()),
                                        Ownership::Copy,
                                    )?
                                } else {
                                    slot_val
                                };
                                let (next, idx_val) =
                                    match self.compile(*idx_node, current, environment)? {
                                        CompileFlow::Open(next, value) => (next, value),
                                        CompileFlow::Terminated => {
                                            for binding in access_bindings.into_iter().flatten() {
                                                environment.remove(&binding);
                                            }
                                            self.cleanup_scopes.truncate(cleanup_depth);
                                            return Ok(CompileFlow::Terminated);
                                        }
                                    };
                                current = next;
                                let CanonicalType::Array { element, .. } = slot_ty else {
                                    return Err(LoweringError::Signature);
                                };
                                let elem_ty = *element;
                                let (next, elem_val) = match self.compile_checked(
                                    node,
                                    current,
                                    CheckedOperation::Bounds,
                                    [array_val, idx_val],
                                    SsaType::Language(elem_ty.clone()),
                                    environment,
                                )? {
                                    CompileFlow::Open(next, value) => (next, value),
                                    CompileFlow::Terminated => {
                                        for binding in access_bindings.into_iter().flatten() {
                                            environment.remove(&binding);
                                        }
                                        self.cleanup_scopes.truncate(cleanup_depth);
                                        return Ok(CompileFlow::Terminated);
                                    }
                                };
                                current = next;
                                slot_val = elem_val;
                                slot_ty = elem_ty;
                                path.push(ProjectionKind::Index);
                                indices.push(idx_val);
                            }
                        }
                    }
                    let token = self.emit(
                        current,
                        node,
                        Operation::BeginAccess {
                            root: slot_val,
                            mode: AccessMode::Inout,
                        },
                        SsaType::AccessToken,
                        Ownership::Affine,
                    )?;
                    let binding = LoweringBinding::Reservation(token);
                    environment.insert(binding.clone(), token);
                    self.cleanup_scopes.push(binding.clone());
                    access_bindings.push(Some(binding));
                    inout_targets.push(InoutTarget::ProjectedCopy {
                        root: place,
                        path: path.into_boxed_slice(),
                        indices: indices.into_boxed_slice(),
                    });
                    values.push(slot_val);
                    continue;
                }
                // Owned/affine root whose projected leaf is Copy (e.g. `person.visits`
                // or `holder.counts[i]`).
                let first_index = argument
                    .projections()
                    .iter()
                    .position(|step| matches!(step, anvl_runtime::PlaceProjection::Index(_)));
                if first_index == Some(0) {
                    return Err(LoweringError::Signature);
                }
                let prefix_len = first_index.unwrap_or(argument.projections().len());
                let mut field_prefix = Vec::with_capacity(prefix_len);
                let mut slot_val = root_val;
                let mut slot_ty = root_ty;
                let mut pending_view: Option<ValueId> = None;
                for step in &argument.projections()[..prefix_len] {
                    let anvl_runtime::PlaceProjection::Field(ordinal) = step else {
                        return Err(LoweringError::Signature);
                    };
                    let next_ty =
                        self.projected_language_type(&slot_ty, &[ProjectionKind::Field(*ordinal)])?;
                    let next_val = self.emit(
                        current,
                        node,
                        Operation::Pure {
                            operation: PureOperation::ProjectField {
                                field_ordinal: *ordinal,
                            },
                            arguments: Box::new([slot_val]),
                            result_type: SsaType::Language(next_ty.clone()),
                        },
                        SsaType::Language(next_ty.clone()),
                        Ownership::Copy,
                    )?;
                    if let Some(prev_view) = pending_view.take() {
                        self.emit_no_result(current, node, Operation::Drop { value: prev_view })?;
                    }
                    if self
                        .value_definition(next_val)
                        .is_some_and(|v| v.ownership == Ownership::Affine)
                    {
                        pending_view = Some(next_val);
                    }
                    slot_val = next_val;
                    slot_ty = next_ty;
                    field_prefix.push(*ordinal);
                }
                if pending_view.is_some() {
                    // The prefix must end at a Copy sub-field or Copy leaf.
                    return Err(LoweringError::Signature);
                }
                let mut tail_path = Vec::new();
                let mut indices = Vec::new();
                for step in &argument.projections()[prefix_len..] {
                    match step {
                        anvl_runtime::PlaceProjection::Field(ordinal) => {
                            let next_ty = self.projected_language_type(
                                &slot_ty,
                                &[ProjectionKind::Field(*ordinal)],
                            )?;
                            slot_val = self.emit(
                                current,
                                node,
                                Operation::Pure {
                                    operation: PureOperation::ProjectField {
                                        field_ordinal: *ordinal,
                                    },
                                    arguments: Box::new([slot_val]),
                                    result_type: SsaType::Language(next_ty.clone()),
                                },
                                SsaType::Language(next_ty.clone()),
                                Ownership::Copy,
                            )?;
                            slot_ty = next_ty;
                            tail_path.push(ProjectionKind::Field(*ordinal));
                        }
                        anvl_runtime::PlaceProjection::Index(idx_node) => {
                            let array_val = if matches!(slot_ty, CanonicalType::Array { .. }) {
                                self.emit(
                                    current,
                                    node,
                                    Operation::Pure {
                                        operation: PureOperation::ArraySnapshot,
                                        arguments: Box::new([slot_val]),
                                        result_type: SsaType::Language(slot_ty.clone()),
                                    },
                                    SsaType::Language(slot_ty.clone()),
                                    Ownership::Copy,
                                )?
                            } else {
                                slot_val
                            };
                            let (next, idx_val) =
                                match self.compile(*idx_node, current, environment)? {
                                    CompileFlow::Open(next, value) => (next, value),
                                    CompileFlow::Terminated => {
                                        for binding in access_bindings.into_iter().flatten() {
                                            environment.remove(&binding);
                                        }
                                        self.cleanup_scopes.truncate(cleanup_depth);
                                        return Ok(CompileFlow::Terminated);
                                    }
                                };
                            current = next;
                            let CanonicalType::Array { element, .. } = slot_ty else {
                                return Err(LoweringError::Signature);
                            };
                            let elem_ty = *element;
                            let (next, elem_val) = match self.compile_checked(
                                node,
                                current,
                                CheckedOperation::Bounds,
                                [array_val, idx_val],
                                SsaType::Language(elem_ty.clone()),
                                environment,
                            )? {
                                CompileFlow::Open(next, value) => (next, value),
                                CompileFlow::Terminated => {
                                    for binding in access_bindings.into_iter().flatten() {
                                        environment.remove(&binding);
                                    }
                                    self.cleanup_scopes.truncate(cleanup_depth);
                                    return Ok(CompileFlow::Terminated);
                                }
                            };
                            current = next;
                            slot_val = elem_val;
                            slot_ty = elem_ty;
                            tail_path.push(ProjectionKind::Index);
                            indices.push(idx_val);
                        }
                    }
                }
                let token = self.emit(
                    current,
                    node,
                    Operation::BeginAccess {
                        root: slot_val,
                        mode: AccessMode::Inout,
                    },
                    SsaType::AccessToken,
                    Ownership::Affine,
                )?;
                let binding = LoweringBinding::Reservation(token);
                environment.insert(binding.clone(), token);
                self.cleanup_scopes.push(binding.clone());
                access_bindings.push(Some(binding));
                inout_targets.push(InoutTarget::ProjectedOwnedCopySlot {
                    root: place,
                    field_prefix: field_prefix.into_boxed_slice(),
                    tail_path: tail_path.into_boxed_slice(),
                    indices: indices.into_boxed_slice(),
                });
                values.push(slot_val);
                continue;
            }

            let (next, mut value) = match self.compile(argument.value(), current, environment)? {
                CompileFlow::Open(next, value) => (next, value),
                CompileFlow::Terminated => {
                    // The terminating expression emitted the applicable cleanup.
                    for binding in access_bindings.into_iter().flatten() {
                        environment.remove(&binding);
                    }
                    self.cleanup_scopes.truncate(cleanup_depth);
                    return Ok(CompileFlow::Terminated);
                }
            };
            current = next;
            match argument.mode() {
                RuntimeParameterMode::Read => {
                    access_bindings.push(None);
                    if self
                        .value_definition(value)
                        .is_some_and(|value| value.ownership == Ownership::Affine)
                    {
                        let existing = environment
                            .iter()
                            .find(|(_, current)| **current == value)
                            .map(|(binding, _)| binding.clone());
                        let is_temp = existing.is_none();
                        let binding = existing.unwrap_or_else(|| {
                            let binding = LoweringBinding::Temporary(value);
                            environment.insert(binding.clone(), value);
                            self.cleanup_scopes.push(binding.clone());
                            binding
                        });
                        if is_temp {
                            if let Some((root, field_chain)) =
                                self.pure_field_read_path(argument.value())
                                && unpacked_root_set.contains(&root)
                            {
                                read_field_views.push((
                                    values.len(),
                                    binding.clone(),
                                    root,
                                    field_chain,
                                ));
                            } else {
                                read_temp_bindings.push(binding.clone());
                            }
                        }
                        read_bindings.push((values.len(), binding, self.writes.len()));
                    }
                }
                RuntimeParameterMode::Take => {
                    if let Some(place) = argument.place() {
                        if environment.remove(&LoweringBinding::Source(place.clone()))
                            != Some(value)
                        {
                            return Err(LoweringError::Signature);
                        }
                        let definition = self
                            .value_definition(value)
                            .cloned()
                            .ok_or(LoweringError::Signature)?;
                        value = self.emit(
                            current,
                            node,
                            Operation::Move { value },
                            definition.ty().clone(),
                            definition.ownership,
                        )?;
                    }
                    if self
                        .value_definition(value)
                        .is_some_and(|value| value.ownership == Ownership::Affine)
                    {
                        let binding = LoweringBinding::Temporary(value);
                        environment.insert(binding.clone(), value);
                        self.cleanup_scopes.push(binding.clone());
                        take_bindings.push((values.len(), binding));
                    }
                    access_bindings.push(None);
                }
                RuntimeParameterMode::Inout => {
                    let place = argument.place().cloned().ok_or(LoweringError::Signature)?;
                    if self
                        .value_definition(value)
                        .is_some_and(|value| value.ownership == Ownership::Affine)
                    {
                        let binding = LoweringBinding::Source(place.clone());
                        inout_bindings.push((values.len(), binding, self.writes.len()));
                    }
                    let token = self.emit(
                        current,
                        node,
                        Operation::BeginAccess {
                            root: value,
                            mode: AccessMode::Inout,
                        },
                        SsaType::AccessToken,
                        Ownership::Affine,
                    )?;
                    let binding = LoweringBinding::Reservation(token);
                    environment.insert(binding.clone(), token);
                    self.cleanup_scopes.push(binding.clone());
                    access_bindings.push(Some(binding));
                    inout_targets.push(InoutTarget::Whole(place));
                }
            }
            values.push(value);
        }
        // Unpack owned roots that lend affine fields once all arguments have been
        // prepared without panicking. Any sibling field read views on those roots
        // are released and rewired to the corresponding unpacked siblings.
        let mut unpacked_roots = Vec::new();
        if !deferred_owned_inout.is_empty() {
            let mut grouped = Vec::<(BinderId, Vec<(usize, usize, Vec<u32>)>)>::new();
            for (arg_ord, inout_ord, root, path) in deferred_owned_inout {
                if let Some((_, entries)) = grouped.iter_mut().find(|(r, _)| r == &root) {
                    entries.push((arg_ord, inout_ord, path));
                } else {
                    grouped.push((root, vec![(arg_ord, inout_ord, path)]));
                }
            }
            let absorbed_reads: BTreeSet<usize> =
                read_field_views.iter().map(|(ord, _, _, _)| *ord).collect();
            read_bindings.retain(|(ord, _, _)| !absorbed_reads.contains(ord));
            for (root, entries) in grouped {
                let mut root_reads = Vec::new();
                for (read_ord, read_binding, view_root, chain) in &read_field_views {
                    if view_root == &root {
                        if let Some(view_val) = environment.remove(read_binding) {
                            self.emit_no_result(
                                current,
                                node,
                                Operation::Drop { value: view_val },
                            )?;
                        }
                        root_reads.push((*read_ord, chain.clone()));
                    }
                }
                let unpacked = self.unpack_owned_inout_root(
                    current,
                    node,
                    root,
                    &entries,
                    &root_reads,
                    &mut values,
                    &mut access_bindings,
                    environment,
                )?;
                unpacked_roots.push(unpacked);
            }
        }
        // Later arguments may have transferred tokens to new block parameters.
        // The call helpers release this call's tokens; enclosing reservations
        // stay in the environment for nested success and panic paths.
        let access_tokens = access_bindings
            .iter()
            .map(|binding| {
                binding
                    .as_ref()
                    .map(|binding| environment.remove(binding).ok_or(LoweringError::Signature))
                    .transpose()
            })
            .collect::<Result<Vec<_>, _>>()?;
        let effects = self.graph.nodes()[node.get() as usize]
            .facts()
            .effects()
            .to_vec()
            .into_boxed_slice();
        for (ordinal, binding, read) in read_bindings.iter().chain(&inout_bindings) {
            self.unchanged_since(binding, *read)?;
            values[*ordinal] = *environment.get(binding).ok_or(LoweringError::Signature)?;
        }
        for (ordinal, binding) in take_bindings {
            values[ordinal] = environment
                .remove(&binding)
                .ok_or(LoweringError::Signature)?;
        }
        self.csv_call(current)?;
        let result = if effects.contains(&Effect::Panic) {
            self.compile_checked_call(
                node,
                current,
                callee,
                values,
                argument_modes,
                access_tokens,
                inout_targets,
                unpacked_roots,
                &read_temp_bindings,
                ty,
                effects,
                environment,
            )
        } else {
            let inout_results = values
                .iter()
                .zip(argument_modes.iter())
                .filter(|(_, mode)| **mode == RuntimeParameterMode::Inout)
                .map(|(value, _)| {
                    self.value_definition(*value)
                        .map(|definition| (definition.ty().clone(), definition.ownership))
                        .ok_or(LoweringError::Signature)
                })
                .collect::<Result<Vec<_>, _>>()?;
            let results = self.emit_results(
                current,
                node,
                callee.unchecked(
                    values.into_boxed_slice(),
                    argument_modes.into_boxed_slice(),
                    access_tokens.clone().into_boxed_slice(),
                    ty.clone(),
                    effects,
                ),
                std::iter::once((ty, Ownership::Copy)).chain(inout_results),
            )?;
            let mut result_val = results[0];
            for (target, value) in inout_targets.iter().zip(results[1..].iter().copied()) {
                if let InoutTarget::Whole(place) = target {
                    self.commit_entry_inout(current, node, place, value)?;
                    self.writes.push(place.clone());
                    environment.insert(LoweringBinding::Source(place.clone()), value);
                }
            }
            for token in access_tokens.into_iter().rev().flatten() {
                self.emit_no_result(current, node, Operation::EndAccess { token })?;
            }
            for binding in &read_temp_bindings {
                self.drop_binding(current, node, environment, binding)?;
            }
            let result_binding = self
                .value_definition(result_val)
                .is_some_and(|v| v.ownership == Ownership::Affine)
                .then_some(LoweringBinding::Temporary(result_val));
            let result_depth = self.cleanup_scopes.len();
            if let Some(binding) = &result_binding {
                environment.insert(binding.clone(), result_val);
                self.cleanup_scopes.push(binding.clone());
            }
            current = self.commit_projected_inout_targets(
                current,
                node,
                &inout_targets,
                &results[1..],
                &unpacked_roots,
                environment,
                false,
            )?;
            if let Some(binding) = &result_binding {
                result_val = environment
                    .remove(binding)
                    .ok_or(LoweringError::Signature)?;
                self.cleanup_scopes.truncate(result_depth);
            }
            Ok(CompileFlow::Open(current, result_val))
        };
        if let Ok(CompileFlow::Open(block, _)) = &result {
            self.emit_scope_cleanup(*block, node, environment, cleanup_depth)?;
        }
        for binding in self.cleanup_scopes.drain(cleanup_depth..) {
            if matches!(binding, LoweringBinding::Temporary(_)) {
                environment.remove(&binding);
            }
        }
        if never && let Ok(CompileFlow::Open(block, _)) = result {
            // The call does not come back, so close the block that would follow it.
            self.terminate_match_failure(block, node, environment)?;
            return Ok(CompileFlow::Terminated);
        }
        result
    }

    fn pure_field_read_path(&self, mut node: NodeIndex) -> Option<(BinderId, Vec<u32>)> {
        let mut fields = Vec::new();
        loop {
            match self.graph.nodes()[node.get() as usize].operation() {
                SemanticOp::ProjectField {
                    base,
                    field_ordinal,
                } => {
                    fields.push(*field_ordinal);
                    node = *base;
                }
                SemanticOp::LocalRead { binder } => {
                    if fields.is_empty() {
                        return None;
                    }
                    fields.reverse();
                    return Some((binder.clone(), fields));
                }
                _ => return None,
            }
        }
    }

    fn projected_language_type(
        &self,
        root: &CanonicalType,
        path: &[ProjectionKind],
    ) -> Result<CanonicalType, LoweringError> {
        let context = self.graph.nominal_context();
        let limits = anvl_semantic::AdmissionLimits::new(
            self.limits.path_work.max(1024),
            self.limits.path_work.max(1024),
            MAX_SAFE_LOWERING_DEPTH,
        )
        .ok_or(LoweringError::Signature)?;
        let mut budget = anvl_semantic::AdmissionBudget::new(limits);
        projection_type(root, path, context.as_deref(), &mut budget)
            .map_err(LoweringError::Admission)
    }

    fn record_definition_and_fields(
        &self,
        ty: &CanonicalType,
    ) -> Result<(DigestDescriptor, Vec<CanonicalType>), LoweringError> {
        let CanonicalType::Nominal { symbol, arguments } = ty else {
            return Err(LoweringError::Signature);
        };
        let context = self
            .graph
            .nominal_context()
            .ok_or(LoweringError::Signature)?;
        let declaration = context
            .declaration(symbol)
            .ok_or(LoweringError::Signature)?;
        let anvl_type::CheckedDeclarationShape::Record(fields) = declaration.shape() else {
            return Err(LoweringError::Signature);
        };
        let limits = anvl_semantic::AdmissionLimits::new(
            self.limits.path_work.max(1024),
            self.limits.path_work.max(1024),
            MAX_SAFE_LOWERING_DEPTH,
        )
        .ok_or(LoweringError::Signature)?;
        let mut budget = anvl_semantic::AdmissionBudget::new(limits);
        let width = u16::from(self.graph.target_pointer_width().bits());
        let instantiated = fields
            .iter()
            .map(|(_, template)| {
                context
                    .instantiate_closed_type(template, arguments, width, &mut budget)
                    .map_err(LoweringError::Admission)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok((declaration.subject().clone(), instantiated))
    }

    #[allow(clippy::too_many_arguments)]
    fn unpack_owned_inout_root(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        root: BinderId,
        lent_entries: &[(usize, usize, Vec<u32>)],
        read_entries: &[(usize, Vec<u32>)],
        values: &mut [ValueId],
        access_bindings: &mut [Option<LoweringBinding>],
        environment: &mut LoweringEnvironment,
    ) -> Result<UnpackedOwnedRoot, LoweringError> {
        let root_val = environment
            .remove(&LoweringBinding::Source(root.clone()))
            .ok_or(LoweringError::Signature)?;
        let SsaType::Language(root_ty) = self
            .value_definition(root_val)
            .ok_or(LoweringError::Signature)?
            .ty()
            .clone()
        else {
            return Err(LoweringError::Signature);
        };
        enum PlannedNode {
            Lent {
                arg_ord: usize,
                inout_ord: usize,
                leaf_idx: usize,
            },
            Sibling {
                read_ords: Vec<usize>,
                leaf_idx: usize,
            },
            Record {
                definition: DigestDescriptor,
                ty: CanonicalType,
                fields: Vec<PlannedNode>,
            },
        }
        fn plan(
            lowerer: &Lowerer<'_>,
            ty: &CanonicalType,
            lent: &[(usize, usize, &[u32])],
            reads: &[(usize, &[u32])],
            prefix: &mut Vec<PatternStep>,
            leaves: &mut Vec<(Box<[PatternStep]>, SsaType)>,
        ) -> Result<PlannedNode, LoweringError> {
            if let [(arg_ord, inout_ord, [])] = lent {
                let leaf_idx = leaves.len();
                leaves.push((
                    prefix.clone().into_boxed_slice(),
                    SsaType::Language(ty.clone()),
                ));
                return Ok(PlannedNode::Lent {
                    arg_ord: *arg_ord,
                    inout_ord: *inout_ord,
                    leaf_idx,
                });
            }
            let has_nested_read = reads.iter().any(|(_, path)| !path.is_empty());
            if lent.is_empty() && !has_nested_read {
                let leaf_idx = leaves.len();
                leaves.push((
                    prefix.clone().into_boxed_slice(),
                    SsaType::Language(ty.clone()),
                ));
                let read_ords = reads.iter().map(|(ord, _)| *ord).collect();
                return Ok(PlannedNode::Sibling {
                    read_ords,
                    leaf_idx,
                });
            }
            let (definition, field_types) = lowerer.record_definition_and_fields(ty)?;
            let mut fields = Vec::with_capacity(field_types.len());
            for (ordinal, field_ty) in field_types.iter().enumerate() {
                let ordinal = ordinal as u32;
                let sub_lent: Vec<_> = lent
                    .iter()
                    .filter_map(|(a, i, path)| {
                        path.split_first()
                            .filter(|(head, _)| **head == ordinal)
                            .map(|(_, rest)| (*a, *i, rest))
                    })
                    .collect();
                let sub_reads: Vec<_> = reads
                    .iter()
                    .filter_map(|(r, path)| {
                        path.split_first()
                            .filter(|(head, _)| **head == ordinal)
                            .map(|(_, rest)| (*r, rest))
                    })
                    .collect();
                prefix.push(PatternStep::Field(ordinal));
                let child = plan(lowerer, field_ty, &sub_lent, &sub_reads, prefix, leaves)?;
                prefix.pop();
                fields.push(child);
            }
            Ok(PlannedNode::Record {
                definition,
                ty: ty.clone(),
                fields,
            })
        }
        let lent_slices: Vec<(usize, usize, &[u32])> = lent_entries
            .iter()
            .map(|(a, i, p)| (*a, *i, p.as_slice()))
            .collect();
        let read_slices: Vec<(usize, &[u32])> = read_entries
            .iter()
            .map(|(r, p)| (*r, p.as_slice()))
            .collect();
        let mut prefix = Vec::new();
        let mut leaves = Vec::new();
        let planned = plan(
            self,
            &root_ty,
            &lent_slices,
            &read_slices,
            &mut prefix,
            &mut leaves,
        )?;
        let unpacked = self.emit_results(
            block,
            node,
            Operation::UnpackPattern {
                value: root_val,
                paths: leaves.iter().map(|(path, _)| path.clone()).collect(),
            },
            leaves.into_iter().map(|(_, ty)| (ty, Ownership::Copy)),
        )?;
        fn materialize(
            lowerer: &mut Lowerer<'_>,
            block: BlockId,
            node: NodeIndex,
            planned: PlannedNode,
            unpacked: &[ValueId],
            values: &mut [ValueId],
            access_bindings: &mut [Option<LoweringBinding>],
            environment: &mut LoweringEnvironment,
        ) -> Result<OwnedFieldNode, LoweringError> {
            match planned {
                PlannedNode::Lent {
                    arg_ord,
                    inout_ord,
                    leaf_idx,
                } => {
                    let val = unpacked[leaf_idx];
                    values[arg_ord] = val;
                    let token = lowerer.emit(
                        block,
                        node,
                        Operation::BeginAccess {
                            root: val,
                            mode: AccessMode::Inout,
                        },
                        SsaType::AccessToken,
                        Ownership::Affine,
                    )?;
                    let binding = LoweringBinding::Reservation(token);
                    environment.insert(binding.clone(), token);
                    lowerer.cleanup_scopes.push(binding.clone());
                    access_bindings[arg_ord] = Some(binding);
                    Ok(OwnedFieldNode::Lent {
                        inout_ordinal: inout_ord,
                    })
                }
                PlannedNode::Sibling {
                    read_ords,
                    leaf_idx,
                } => {
                    let val = unpacked[leaf_idx];
                    for read_ord in read_ords {
                        values[read_ord] = val;
                    }
                    let slot = if lowerer
                        .value_definition(val)
                        .is_some_and(|v| v.ownership == Ownership::Affine)
                    {
                        let binding = LoweringBinding::Temporary(val);
                        environment.insert(binding.clone(), val);
                        lowerer.cleanup_scopes.push(binding.clone());
                        SiblingSlot::Affine(binding)
                    } else {
                        SiblingSlot::Copy(val)
                    };
                    Ok(OwnedFieldNode::Sibling { slot })
                }
                PlannedNode::Record {
                    definition,
                    ty,
                    fields,
                } => {
                    let fields = fields
                        .into_iter()
                        .map(|field| {
                            materialize(
                                lowerer,
                                block,
                                node,
                                field,
                                unpacked,
                                values,
                                access_bindings,
                                environment,
                            )
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(OwnedFieldNode::Record {
                        definition,
                        ty,
                        fields: fields.into_boxed_slice(),
                    })
                }
            }
        }
        let tree = materialize(
            self,
            block,
            node,
            planned,
            &unpacked,
            values,
            access_bindings,
            environment,
        )?;
        Ok(UnpackedOwnedRoot { root, tree })
    }

    fn rebuild_unpacked_tree(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        tree: &OwnedFieldNode,
        updates: &[ValueId],
        environment: &mut LoweringEnvironment,
    ) -> Result<ValueId, LoweringError> {
        match tree {
            OwnedFieldNode::Lent { inout_ordinal } => Ok(updates[*inout_ordinal]),
            OwnedFieldNode::Sibling {
                slot: SiblingSlot::Copy(value),
            } => Ok(*value),
            OwnedFieldNode::Sibling {
                slot: SiblingSlot::Affine(binding),
            } => environment.remove(binding).ok_or(LoweringError::Signature),
            OwnedFieldNode::Record {
                definition,
                ty,
                fields,
            } => {
                let mut arguments = Vec::with_capacity(fields.len());
                let mut ordinals = Vec::with_capacity(fields.len());
                for (ordinal, field) in fields.iter().enumerate() {
                    arguments.push(self.rebuild_unpacked_tree(
                        block,
                        node,
                        field,
                        updates,
                        environment,
                    )?);
                    ordinals.push(ordinal as u32);
                }
                self.emit(
                    block,
                    node,
                    Operation::Pure {
                        operation: PureOperation::ConstructRecord {
                            definition: definition.clone(),
                            field_ordinals: ordinals.into_boxed_slice(),
                        },
                        arguments: arguments.into_boxed_slice(),
                        result_type: SsaType::Language(ty.clone()),
                    },
                    SsaType::Language(ty.clone()),
                    Ownership::Copy,
                )
            }
        }
    }

    fn rebuild_copy_record_fields(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        base: ValueId,
        ty: &CanonicalType,
        path: &[u32],
        replacement: ValueId,
    ) -> Result<ValueId, LoweringError> {
        let (definition, field_types) = self.record_definition_and_fields(ty)?;
        let selected = *path.first().ok_or(LoweringError::Signature)? as usize;
        if selected >= field_types.len() {
            return Err(LoweringError::Signature);
        }
        let mut arguments = Vec::with_capacity(field_types.len());
        let mut ordinals = Vec::with_capacity(field_types.len());
        for (ordinal, field_ty) in field_types.iter().enumerate() {
            let value = if ordinal == selected && path.len() == 1 {
                replacement
            } else {
                let projected = self.emit(
                    block,
                    node,
                    Operation::Pure {
                        operation: PureOperation::ProjectField {
                            field_ordinal: ordinal as u32,
                        },
                        arguments: Box::new([base]),
                        result_type: SsaType::Language(field_ty.clone()),
                    },
                    SsaType::Language(field_ty.clone()),
                    Ownership::Copy,
                )?;
                if ordinal == selected {
                    self.rebuild_copy_record_fields(
                        block,
                        node,
                        projected,
                        field_ty,
                        &path[1..],
                        replacement,
                    )?
                } else {
                    projected
                }
            };
            arguments.push(value);
            ordinals.push(ordinal as u32);
        }
        self.emit(
            block,
            node,
            Operation::Pure {
                operation: PureOperation::ConstructRecord {
                    definition,
                    field_ordinals: ordinals.into_boxed_slice(),
                },
                arguments: arguments.into_boxed_slice(),
                result_type: SsaType::Language(ty.clone()),
            },
            SsaType::Language(ty.clone()),
            Ownership::Copy,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_checked_copy_update(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        base: ValueId,
        base_ty: SsaType,
        path: &[ProjectionKind],
        indices: &[ValueId],
        replacement: ValueId,
        environment: &mut LoweringEnvironment,
        on_panic: bool,
    ) -> Result<(BlockId, ValueId), LoweringError> {
        let (operation, args): (CheckedOperation, Vec<ValueId>) =
            if path == [ProjectionKind::Index] && indices.len() == 1 {
                (
                    CheckedOperation::ArrayUpdate,
                    vec![base, indices[0], replacement],
                )
            } else {
                let mut args = Vec::with_capacity(2 + indices.len());
                args.push(base);
                args.extend_from_slice(indices);
                args.push(replacement);
                (
                    CheckedOperation::PlaceUpdate {
                        path: path.to_vec().into_boxed_slice(),
                    },
                    args,
                )
            };
        if !on_panic {
            let (next, updated) = self
                .compile_checked(node, block, operation, args, base_ty, environment)?
                .open()?;
            return Ok((next, updated));
        }
        // On the panic copyback path, bounds were already proved before entering
        // the callee, so the inner panic edge is unreachable.
        let outcome = self.emit(
            block,
            node,
            Operation::Checked {
                operation,
                arguments: args.into_boxed_slice(),
                argument_modes: Box::new([]),
                access_tokens: Box::new([]),
                result_type: base_ty.clone(),
                result_ownership: Ownership::Copy,
            },
            SsaType::Checked(Box::new(base_ty.clone())),
            Ownership::Copy,
        )?;
        let success = self.new_block(Some((base_ty, Ownership::Copy)))?;
        let dead_panic = self.new_block(Some((SsaType::PanicInfo, Ownership::Copy)))?;
        let updated = self.block_mut(success)?.parameters[0].id;
        let dead_info = self.block_mut(dead_panic)?.parameters[0].id;
        let mut success_args = vec![EdgeArgument::CheckedSuccess(outcome)];
        let mut dead_args = vec![EdgeArgument::CheckedPanic(outcome)];
        let mut dead_env = environment.clone();
        let mut active_binders = self.cleanup_scopes.clone();
        active_binders.extend(
            self.entry_inout
                .iter()
                .cloned()
                .map(LoweringBinding::Source),
        );
        let mut transferred = BTreeMap::<ValueId, (ValueId, ValueId)>::new();
        for binder in active_binders {
            let Some(value) = environment.get(&binder).copied() else {
                continue;
            };
            let definition = self
                .value_definition(value)
                .cloned()
                .ok_or(LoweringError::Signature)?;
            if definition.ownership != Ownership::Affine {
                continue;
            }
            let (s_val, p_val) = if let Some(pair) = transferred.get(&value) {
                *pair
            } else {
                let s_val =
                    self.add_parameter(success, definition.ty().clone(), Ownership::Affine)?;
                let p_val =
                    self.add_parameter(dead_panic, definition.ty().clone(), Ownership::Affine)?;
                success_args.push(EdgeArgument::Value(value));
                dead_args.push(EdgeArgument::Value(value));
                transferred.insert(value, (s_val, p_val));
                (s_val, p_val)
            };
            environment.insert(binder.clone(), s_val);
            dead_env.insert(binder, p_val);
        }
        self.emit_scope_cleanup(dead_panic, node, &dead_env, 0)?;
        self.block_mut(block)?.terminator = Some(Terminator::CheckedSwitch {
            outcome,
            success: Edge::new(EdgeId::new(0), success, success_args),
            panic: Edge::new(EdgeId::new(0), dead_panic, dead_args),
        });
        let terminator = self.panic_terminator(dead_info, &dead_env)?;
        self.block_mut(dead_panic)?.terminator = Some(terminator);
        Ok((success, updated))
    }

    #[allow(clippy::too_many_arguments)]
    fn commit_projected_inout_targets(
        &mut self,
        mut block: BlockId,
        node: NodeIndex,
        targets: &[InoutTarget],
        updates: &[ValueId],
        unpacked_roots: &[UnpackedOwnedRoot],
        environment: &mut LoweringEnvironment,
        on_panic: bool,
    ) -> Result<BlockId, LoweringError> {
        for unpacked in unpacked_roots {
            let rebuilt =
                self.rebuild_unpacked_tree(block, node, &unpacked.tree, updates, environment)?;
            self.commit_entry_inout(block, node, &unpacked.root, rebuilt)?;
            if !on_panic {
                self.writes.push(unpacked.root.clone());
            }
            environment.insert(LoweringBinding::Source(unpacked.root.clone()), rebuilt);
        }
        for (target, update) in targets.iter().zip(updates.iter().copied()) {
            match target {
                InoutTarget::Whole(_) | InoutTarget::ProjectedOwnedUnpacked => {}
                InoutTarget::ProjectedCopy {
                    root,
                    path,
                    indices,
                } => {
                    let base = *environment
                        .get(&LoweringBinding::Source(root.clone()))
                        .ok_or(LoweringError::Signature)?;
                    let base_ty = self
                        .value_definition(base)
                        .ok_or(LoweringError::Signature)?
                        .ty()
                        .clone();
                    let updated = if indices.is_empty() {
                        let SsaType::Language(lang_ty) = &base_ty else {
                            return Err(LoweringError::Signature);
                        };
                        let field_ordinals: Vec<u32> = path
                            .iter()
                            .map(|step| match step {
                                ProjectionKind::Field(ordinal) => Ok(*ordinal),
                                ProjectionKind::Index => Err(LoweringError::Signature),
                            })
                            .collect::<Result<_, _>>()?;
                        self.rebuild_copy_record_fields(
                            block,
                            node,
                            base,
                            lang_ty,
                            &field_ordinals,
                            update,
                        )?
                    } else {
                        let (next, updated) = self.emit_checked_copy_update(
                            block,
                            node,
                            base,
                            base_ty,
                            path,
                            indices,
                            update,
                            environment,
                            on_panic,
                        )?;
                        block = next;
                        updated
                    };
                    self.commit_entry_inout(block, node, root, updated)?;
                    if !on_panic {
                        self.writes.push(root.clone());
                    }
                    environment.insert(LoweringBinding::Source(root.clone()), updated);
                }
                InoutTarget::ProjectedOwnedCopySlot {
                    root,
                    field_prefix,
                    tail_path,
                    indices,
                } => {
                    let root_val = environment
                        .remove(&LoweringBinding::Source(root.clone()))
                        .ok_or(LoweringError::Signature)?;
                    let SsaType::Language(root_ty) = self
                        .value_definition(root_val)
                        .ok_or(LoweringError::Signature)?
                        .ty()
                        .clone()
                    else {
                        return Err(LoweringError::Signature);
                    };
                    // Unpack all sibling fields along `field_prefix`, plus the Copy
                    // sub-field at `field_prefix` when `tail_path` is non-empty.
                    enum SubPlan {
                        Target(Option<usize>),
                        Sibling(usize),
                        Record {
                            definition: DigestDescriptor,
                            ty: CanonicalType,
                            fields: Vec<SubPlan>,
                        },
                    }
                    fn plan_sub(
                        lowerer: &Lowerer<'_>,
                        ty: &CanonicalType,
                        path: &[u32],
                        keep_old_target: bool,
                        prefix: &mut Vec<PatternStep>,
                        leaves: &mut Vec<(Box<[PatternStep]>, SsaType)>,
                    ) -> Result<SubPlan, LoweringError> {
                        if path.is_empty() {
                            if keep_old_target {
                                let idx = leaves.len();
                                leaves.push((
                                    prefix.clone().into_boxed_slice(),
                                    SsaType::Language(ty.clone()),
                                ));
                                return Ok(SubPlan::Target(Some(idx)));
                            }
                            return Ok(SubPlan::Target(None));
                        }
                        let (definition, field_types) = lowerer.record_definition_and_fields(ty)?;
                        let selected = path[0] as usize;
                        if selected >= field_types.len() {
                            return Err(LoweringError::Signature);
                        }
                        let mut fields = Vec::with_capacity(field_types.len());
                        for (ordinal, field_ty) in field_types.iter().enumerate() {
                            prefix.push(PatternStep::Field(ordinal as u32));
                            if ordinal == selected {
                                fields.push(plan_sub(
                                    lowerer,
                                    field_ty,
                                    &path[1..],
                                    keep_old_target,
                                    prefix,
                                    leaves,
                                )?);
                            } else {
                                let idx = leaves.len();
                                leaves.push((
                                    prefix.clone().into_boxed_slice(),
                                    SsaType::Language(field_ty.clone()),
                                ));
                                fields.push(SubPlan::Sibling(idx));
                            }
                            prefix.pop();
                        }
                        Ok(SubPlan::Record {
                            definition,
                            ty: ty.clone(),
                            fields,
                        })
                    }
                    let mut prefix = Vec::new();
                    let mut leaves = Vec::new();
                    let planned = plan_sub(
                        self,
                        &root_ty,
                        field_prefix,
                        !tail_path.is_empty(),
                        &mut prefix,
                        &mut leaves,
                    )?;
                    let unpacked = self.emit_results(
                        block,
                        node,
                        Operation::UnpackPattern {
                            value: root_val,
                            paths: leaves.iter().map(|(path, _)| path.clone()).collect(),
                        },
                        leaves.into_iter().map(|(_, ty)| (ty, Ownership::Copy)),
                    )?;
                    let sib_depth = self.cleanup_scopes.len();
                    let mut target_old: Option<ValueId> = None;
                    fn bind_siblings(
                        lowerer: &mut Lowerer<'_>,
                        plan: SubPlan,
                        unpacked: &[ValueId],
                        environment: &mut LoweringEnvironment,
                        target_old: &mut Option<ValueId>,
                    ) -> OwnedFieldNode {
                        match plan {
                            SubPlan::Target(old_idx) => {
                                if let Some(idx) = old_idx {
                                    *target_old = Some(unpacked[idx]);
                                }
                                OwnedFieldNode::Lent { inout_ordinal: 0 }
                            }
                            SubPlan::Sibling(idx) => {
                                let val = unpacked[idx];
                                let slot = if lowerer
                                    .value_definition(val)
                                    .is_some_and(|v| v.ownership == Ownership::Affine)
                                {
                                    let binding = LoweringBinding::Temporary(val);
                                    environment.insert(binding.clone(), val);
                                    lowerer.cleanup_scopes.push(binding.clone());
                                    SiblingSlot::Affine(binding)
                                } else {
                                    SiblingSlot::Copy(val)
                                };
                                OwnedFieldNode::Sibling { slot }
                            }
                            SubPlan::Record {
                                definition,
                                ty,
                                fields,
                            } => OwnedFieldNode::Record {
                                definition,
                                ty,
                                fields: fields
                                    .into_iter()
                                    .map(|field| {
                                        bind_siblings(
                                            lowerer,
                                            field,
                                            unpacked,
                                            environment,
                                            target_old,
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .into_boxed_slice(),
                            },
                        }
                    }
                    let tree =
                        bind_siblings(self, planned, &unpacked, environment, &mut target_old);
                    let final_slot = if tail_path.is_empty() {
                        update
                    } else {
                        let old_sub = target_old.ok_or(LoweringError::Signature)?;
                        let sub_ty = self
                            .value_definition(old_sub)
                            .ok_or(LoweringError::Signature)?
                            .ty()
                            .clone();
                        let (next, updated_sub) = self.emit_checked_copy_update(
                            block,
                            node,
                            old_sub,
                            sub_ty,
                            tail_path,
                            indices,
                            update,
                            environment,
                            on_panic,
                        )?;
                        block = next;
                        updated_sub
                    };
                    let rebuilt =
                        self.rebuild_unpacked_tree(block, node, &tree, &[final_slot], environment)?;
                    self.cleanup_scopes.truncate(sib_depth);
                    self.commit_entry_inout(block, node, root, rebuilt)?;
                    if !on_panic {
                        self.writes.push(root.clone());
                    }
                    environment.insert(LoweringBinding::Source(root.clone()), rebuilt);
                }
            }
        }
        Ok(block)
    }

    fn never_returns(&self, callee: &LoweringCallee) -> bool {
        let context = self.graph.nominal_context();
        let signature = match callee {
            LoweringCallee::Direct(subject) => context
                .as_ref()
                .and_then(|context| context.function_type(subject)),
            LoweringCallee::Indirect(signature) => Some(signature),
        };
        matches!(
            signature,
            Some(CanonicalType::Function { result, .. })
                if **result == CanonicalType::Primitive(PrimitiveType::Never)
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_checked_call(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        callee: LoweringCallee,
        arguments: Vec<ValueId>,
        argument_modes: Vec<RuntimeParameterMode>,
        access_tokens: Vec<Option<ValueId>>,
        inout_targets: Vec<InoutTarget>,
        unpacked_roots: Vec<UnpackedOwnedRoot>,
        read_temp_bindings: &[LoweringBinding],
        result_type: SsaType,
        effects: Box<[Effect]>,
        environment: &mut LoweringEnvironment,
    ) -> Result<CompileFlow, LoweringError> {
        if arguments.len() != argument_modes.len()
            || arguments.len() != access_tokens.len()
            || argument_modes
                .iter()
                .filter(|mode| **mode == RuntimeParameterMode::Inout)
                .count()
                != inout_targets.len()
        {
            return Err(LoweringError::Signature);
        }
        let inout_defs = arguments
            .iter()
            .zip(argument_modes.iter())
            .filter(|(_, mode)| **mode == RuntimeParameterMode::Inout)
            .map(|(value, _)| {
                self.value_definition(*value)
                    .cloned()
                    .ok_or(LoweringError::Signature)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let outcome_type = SsaType::CheckedCall {
            result: Box::new(result_type.clone()),
            inout: inout_defs
                .iter()
                .map(|definition| definition.ty().clone())
                .collect(),
        };
        let outcome = self.emit(
            block,
            node,
            Operation::Checked {
                operation: callee.checked(effects),
                arguments: arguments.into_boxed_slice(),
                argument_modes: argument_modes.into_boxed_slice(),
                access_tokens: access_tokens.clone().into_boxed_slice(),
                result_type: result_type.clone(),
                result_ownership: Ownership::Copy,
            },
            outcome_type,
            Ownership::Copy,
        )?;
        let success = self.new_block(None)?;
        let panic = self.new_block(None)?;
        let mut success_value = self.add_parameter(success, result_type, Ownership::Copy)?;
        let panic_value = self.add_parameter(panic, SsaType::PanicInfo, Ownership::Copy)?;
        let mut success_arguments = vec![EdgeArgument::CheckedSuccessAt { outcome, index: 0 }];
        let mut panic_arguments = vec![EdgeArgument::CheckedPanicAt { outcome, index: 0 }];
        let mut panic_environment = environment.clone();
        let mut success_updates = Vec::with_capacity(inout_targets.len());
        let mut panic_updates = Vec::with_capacity(inout_targets.len());
        for (ordinal, (target, definition)) in
            inout_targets.iter().zip(inout_defs.iter()).enumerate()
        {
            let success_update =
                self.add_parameter(success, definition.ty().clone(), definition.ownership)?;
            let panic_update =
                self.add_parameter(panic, definition.ty().clone(), definition.ownership)?;
            let projection = u32::try_from(ordinal + 1)
                .map_err(|_| VerificationError::Incomplete(SsaLimit::Values))?;
            success_arguments.push(EdgeArgument::CheckedSuccessAt {
                outcome,
                index: projection,
            });
            panic_arguments.push(EdgeArgument::CheckedPanicAt {
                outcome,
                index: projection,
            });
            if let InoutTarget::Whole(place) = target {
                self.commit_entry_inout(success, node, place, success_update)?;
                self.commit_entry_inout(panic, node, place, panic_update)?;
                self.writes.push(place.clone());
                environment.insert(LoweringBinding::Source(place.clone()), success_update);
                panic_environment.insert(LoweringBinding::Source(place.clone()), panic_update);
            }
            success_updates.push(success_update);
            panic_updates.push(panic_update);
        }
        let whole_inout_places: BTreeSet<BinderId> = inout_targets
            .iter()
            .filter_map(|target| match target {
                InoutTarget::Whole(place) => Some(place.clone()),
                _ => None,
            })
            .collect();
        let mut active_binders = self.cleanup_scopes.clone();
        active_binders.extend(
            self.entry_inout
                .iter()
                .cloned()
                .map(LoweringBinding::Source),
        );
        let mut transferred = BTreeMap::<ValueId, (ValueId, ValueId)>::new();
        for binder in active_binders {
            // Whole inout call results already have distinct success/panic projections.
            // Their destination parameters cannot be operands of the call edge.
            if matches!(&binder, LoweringBinding::Source(source) if whole_inout_places.contains(source))
            {
                continue;
            }
            let Some(value) = environment.get(&binder).copied() else {
                continue;
            };
            let definition = self
                .value_definition(value)
                .cloned()
                .ok_or(LoweringError::Signature)?;
            if definition.ownership != Ownership::Affine {
                continue;
            }
            let (success_transfer, panic_transfer) = if let Some(values) = transferred.get(&value) {
                *values
            } else {
                let success_transfer =
                    self.add_parameter(success, definition.ty().clone(), Ownership::Affine)?;
                let panic_transfer =
                    self.add_parameter(panic, definition.ty().clone(), Ownership::Affine)?;
                success_arguments.push(EdgeArgument::Value(value));
                panic_arguments.push(EdgeArgument::Value(value));
                transferred.insert(value, (success_transfer, panic_transfer));
                (success_transfer, panic_transfer)
            };
            environment.insert(binder.clone(), success_transfer);
            panic_environment.insert(binder, panic_transfer);
        }
        for token in access_tokens.into_iter().rev().flatten() {
            let success_token =
                self.add_parameter(success, SsaType::AccessToken, Ownership::Affine)?;
            let panic_token = self.add_parameter(panic, SsaType::AccessToken, Ownership::Affine)?;
            success_arguments.push(EdgeArgument::Value(token));
            panic_arguments.push(EdgeArgument::Value(token));
            self.emit_no_result(
                success,
                node,
                Operation::EndAccess {
                    token: success_token,
                },
            )?;
            self.emit_no_result(panic, node, Operation::EndAccess { token: panic_token })?;
        }
        self.block_mut(block)?.terminator = Some(Terminator::CheckedSwitch {
            outcome,
            success: Edge::new(EdgeId::new(0), success, success_arguments),
            panic: Edge::new(EdgeId::new(0), panic, panic_arguments),
        });
        for binding in read_temp_bindings {
            self.drop_binding(success, node, environment, binding)?;
            self.drop_binding(panic, node, &mut panic_environment, binding)?;
        }
        let result_binding = self
            .value_definition(success_value)
            .is_some_and(|v| v.ownership == Ownership::Affine)
            .then_some(LoweringBinding::Temporary(success_value));
        let result_depth = self.cleanup_scopes.len();
        if let Some(binding) = &result_binding {
            environment.insert(binding.clone(), success_value);
            self.cleanup_scopes.push(binding.clone());
        }
        let success_end = self.commit_projected_inout_targets(
            success,
            node,
            &inout_targets,
            &success_updates,
            &unpacked_roots,
            environment,
            false,
        )?;
        if let Some(binding) = &result_binding {
            success_value = environment
                .remove(binding)
                .ok_or(LoweringError::Signature)?;
            self.cleanup_scopes.truncate(result_depth);
        }
        let panic_end = self.commit_projected_inout_targets(
            panic,
            node,
            &inout_targets,
            &panic_updates,
            &unpacked_roots,
            &mut panic_environment,
            true,
        )?;
        self.emit_scope_cleanup(panic_end, node, &panic_environment, 0)?;
        let terminator = self.panic_terminator(panic_value, &panic_environment)?;
        self.block_mut(panic_end)?.terminator = Some(terminator);
        Ok(CompileFlow::Open(success_end, success_value))
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_checked_with_cleanup(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        operation: CheckedOperation,
        arguments: impl IntoIterator<Item = ValueId>,
        result_type: SsaType,
        cleanup_tokens: impl IntoIterator<Item = ValueId>,
        environment: &mut LoweringEnvironment,
    ) -> Result<CompileFlow, LoweringError> {
        let outcome = self.emit(
            block,
            node,
            Operation::Checked {
                operation,
                arguments: arguments.into_iter().collect(),
                argument_modes: Box::new([]),
                access_tokens: Box::new([]),
                result_type: result_type.clone(),
                result_ownership: Ownership::Copy,
            },
            SsaType::Checked(Box::new(result_type.clone())),
            Ownership::Copy,
        )?;
        let success = self.new_block(Some((result_type, Ownership::Copy)))?;
        let panic = self.new_block(Some((SsaType::PanicInfo, Ownership::Copy)))?;
        let success_value = self.block_mut(success)?.parameters[0].id;
        let panic_value = self.block_mut(panic)?.parameters[0].id;
        let mut success_arguments = vec![EdgeArgument::CheckedSuccess(outcome)];
        self.checked_success_origins[success_value.get() as usize] = Some(outcome);
        let mut panic_arguments = vec![EdgeArgument::CheckedPanic(outcome)];
        let mut panic_environment = environment.clone();
        let mut active_binders = self.cleanup_scopes.clone();
        active_binders.extend(
            self.entry_inout
                .iter()
                .cloned()
                .map(LoweringBinding::Source),
        );
        let mut transferred = BTreeMap::<ValueId, (ValueId, ValueId)>::new();
        for binder in active_binders {
            let Some(value) = environment.get(&binder).copied() else {
                continue;
            };
            let definition = self
                .value_definition(value)
                .cloned()
                .ok_or(LoweringError::Signature)?;
            if definition.ownership != Ownership::Affine {
                continue;
            }
            let (success_value, panic_value) = if let Some(values) = transferred.get(&value) {
                *values
            } else {
                let success_value =
                    self.add_parameter(success, definition.ty().clone(), Ownership::Affine)?;
                let panic_value =
                    self.add_parameter(panic, definition.ty().clone(), Ownership::Affine)?;
                success_arguments.push(EdgeArgument::Value(value));
                panic_arguments.push(EdgeArgument::Value(value));
                transferred.insert(value, (success_value, panic_value));
                (success_value, panic_value)
            };
            environment.insert(binder.clone(), success_value);
            panic_environment.insert(binder, panic_value);
        }
        for token in cleanup_tokens
            .into_iter()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            let success_token =
                self.add_parameter(success, SsaType::AccessToken, Ownership::Affine)?;
            let panic_token = self.add_parameter(panic, SsaType::AccessToken, Ownership::Affine)?;
            success_arguments.push(EdgeArgument::Value(token));
            panic_arguments.push(EdgeArgument::Value(token));
            self.emit_no_result(
                success,
                node,
                Operation::EndAccess {
                    token: success_token,
                },
            )?;
            self.emit_no_result(panic, node, Operation::EndAccess { token: panic_token })?;
        }
        self.emit_scope_cleanup(panic, node, &panic_environment, 0)?;
        self.block_mut(block)?.terminator = Some(Terminator::CheckedSwitch {
            outcome,
            success: Edge::new(EdgeId::new(0), success, success_arguments),
            panic: Edge::new(EdgeId::new(0), panic, panic_arguments),
        });
        let terminator = self.panic_terminator(panic_value, &panic_environment)?;
        self.block_mut(panic)?.terminator = Some(terminator);
        Ok(CompileFlow::Open(success, success_value))
    }

    fn leave_out_unused(&mut self) -> Result<(), LoweringError> {
        // The stream meter counts by block.
        if self.csv.is_some() && !self.unused.is_empty() {
            return Err(LoweringError::Signature);
        }
        let mut places = Vec::with_capacity(self.blocks.len());
        let mut kept = 0;
        for index in 0..self.blocks.len() {
            places.push(BlockId::new(kept));
            kept += u32::from(!self.unused.contains(&index));
        }
        let mut index = 0;
        self.blocks.retain(|_| {
            index += 1;
            !self.unused.contains(&(index - 1))
        });
        for terminator in self
            .blocks
            .iter_mut()
            .flat_map(|block| &mut block.terminator)
        {
            for edge in terminator_edges_mut(terminator) {
                edge.target = places[edge.target.get() as usize];
            }
        }
        Ok(())
    }

    fn finish(mut self) -> Result<LoweredBody, LoweringError> {
        self.leave_out_unused()?;
        let mut value_map = BTreeMap::new();
        let mut next_value = 0u32;
        for block in &mut self.blocks {
            for result in block.parameters.iter_mut().chain(
                block
                    .instructions
                    .iter_mut()
                    .flat_map(|instruction| instruction.results.iter_mut()),
            ) {
                let replacement = ValueId::new(next_value);
                next_value = next_value
                    .checked_add(1)
                    .ok_or(VerificationError::Incomplete(SsaLimit::Values))?;
                value_map.insert(result.id, replacement);
                result.id = replacement;
            }
        }
        for block in &mut self.blocks {
            for instruction in &mut block.instructions {
                remap_operation(Arc::make_mut(&mut instruction.operation), &value_map)?;
            }
            if let Some(terminator) = &mut block.terminator {
                remap_terminator(terminator, &value_map)?;
            }
        }

        let mut edge = 0u32;
        let mut blocks = Vec::with_capacity(self.blocks.len());
        for (index, draft) in self.blocks.iter_mut().enumerate() {
            let mut terminator = draft.terminator.take().ok_or(LoweringError::InvalidNode)?;
            for successor in terminator_edges_mut(&mut terminator) {
                successor.id = EdgeId::new(edge);
                edge = edge
                    .checked_add(1)
                    .ok_or(VerificationError::Incomplete(SsaLimit::Edges))?;
            }
            blocks.push(Block::new(
                BlockId::new(
                    u32::try_from(index)
                        .map_err(|_| VerificationError::Incomplete(SsaLimit::Blocks))?,
                ),
                std::mem::take(&mut draft.parameters),
                std::mem::take(&mut draft.instructions),
                terminator,
            ));
        }
        if let Some(trace) = &mut self.csv {
            trace.remap(&value_map)?;
        }
        Ok(LoweredBody {
            csv: self.csv,
            blocks: blocks.into_boxed_slice(),
            source_subjects: self
                .source_subjects
                .into_values()
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        })
    }
}

fn remapped(
    value: &mut ValueId,
    value_map: &BTreeMap<ValueId, ValueId>,
) -> Result<(), LoweringError> {
    *value = value_map
        .get(value)
        .copied()
        .ok_or(LoweringError::InvalidNode)?;
    Ok(())
}

fn remap_operation(
    operation: &mut Operation,
    value_map: &BTreeMap<ValueId, ValueId>,
) -> Result<(), LoweringError> {
    match operation {
        Operation::Constant(_) => {}
        Operation::Copy { value }
        | Operation::Move { value }
        | Operation::Drop { value }
        | Operation::UnpackPattern { value, .. } => {
            remapped(value, value_map)?;
        }
        Operation::BeginAccess { root, .. } => remapped(root, value_map)?,
        Operation::EndAccess { token } => remapped(token, value_map)?,
        Operation::CommitEntryInout { value, .. } => remapped(value, value_map)?,
        Operation::Checked {
            arguments,
            access_tokens,
            ..
        }
        | Operation::Call {
            arguments,
            access_tokens,
            ..
        }
        | Operation::IndirectCall {
            arguments,
            access_tokens,
            ..
        } => {
            for argument in arguments {
                remapped(argument, value_map)?;
            }
            for token in access_tokens.iter_mut().flatten() {
                remapped(token, value_map)?;
            }
        }
        Operation::Pure { arguments, .. }
        | Operation::Allocate { arguments, .. }
        | Operation::HostCall { arguments, .. } => {
            for argument in arguments {
                remapped(argument, value_map)?;
            }
        }
        Operation::MakePanic { message, .. } => {
            if let Some(message) = message {
                remapped(message, value_map)?;
            }
        }
    }
    Ok(())
}

fn remap_terminator(
    terminator: &mut Terminator,
    value_map: &BTreeMap<ValueId, ValueId>,
) -> Result<(), LoweringError> {
    match terminator {
        Terminator::Return(value)
        | Terminator::Panic(value)
        | Terminator::Branch {
            condition: value, ..
        }
        | Terminator::Switch {
            scrutinee: value, ..
        }
        | Terminator::CheckedSwitch { outcome: value, .. } => remapped(value, value_map)?,
        Terminator::ReturnWithInout { result, inout } => {
            remapped(result, value_map)?;
            for value in inout {
                remapped(value, value_map)?;
            }
        }
        Terminator::PanicWithInout { info, inout, .. } => {
            remapped(info, value_map)?;
            for value in inout {
                remapped(value, value_map)?;
            }
        }
        Terminator::Jump(_) => {}
    }
    for edge in terminator_edges_mut(terminator) {
        for argument in &mut edge.arguments {
            let value = match argument {
                EdgeArgument::Value(value)
                | EdgeArgument::CheckedSuccess(value)
                | EdgeArgument::CheckedPanic(value) => value,
                EdgeArgument::CheckedSuccessAt { outcome, .. }
                | EdgeArgument::CheckedPanicAt { outcome, .. } => outcome,
            };
            remapped(value, value_map)?;
        }
    }
    Ok(())
}

pub fn lower_definition(
    graph: &ExecutableGraph,
    definition: DefinitionIndex,
    signature: LoweringSignature,
    limits: SsaLimits,
) -> Result<VerifiedFunction, LoweringError> {
    let (function, _) = lower_function(graph, definition, signature, limits, None)?;
    let nominal_context = graph.nominal_context();
    let proof = verify_with_context(function, limits, &mut || nominal_context.as_deref())?;
    Ok(VerifiedFunction {
        nominal_context,
        proof,
    })
}

/// Find the variables that a function body passes by `inout`.
fn inout_places(graph: &ExecutableGraph, body: NodeIndex) -> BTreeSet<BinderId> {
    let mut places = BTreeSet::new();
    let mut seen = BTreeSet::from([body]);
    let mut pending = vec![body];
    while let Some(node) = pending.pop() {
        let operation = graph.nodes()[node.get() as usize].operation();
        if let SemanticOp::Call { arguments, .. } | SemanticOp::IndirectCall { arguments, .. } =
            operation
        {
            places.extend(
                arguments
                    .iter()
                    .filter(|argument| argument.mode() == RuntimeParameterMode::Inout)
                    .filter_map(|argument| argument.place().cloned()),
            );
        }
        pending.extend(
            operation
                .child_indexes()
                .filter(|child| seen.insert(*child)),
        );
    }
    places
}

fn lower_function(
    graph: &ExecutableGraph,
    definition: DefinitionIndex,
    signature: LoweringSignature,
    limits: SsaLimits,
    csv: Option<Box<csv_meter::Trace>>,
) -> Result<(Function, Option<Box<csv_meter::Trace>>), LoweringError> {
    let spent = Rc::<RefCell<SpentByLoop>>::default();
    let metered = csv.is_some();
    let mut result = lower_attempt(graph, definition, signature.clone(), limits, csv, &spent);
    let mut known = 0;
    while spent.borrow().len() > known {
        if metered {
            return Err(LoweringError::Signature);
        }
        known = spent.borrow().len();
        result = lower_attempt(graph, definition, signature.clone(), limits, None, &spent);
    }
    result
}

/// Lower a function with what earlier attempts found out about its loops. The
/// result counts only if this attempt finds nothing new.
fn lower_attempt(
    graph: &ExecutableGraph,
    definition: DefinitionIndex,
    signature: LoweringSignature,
    limits: SsaLimits,
    csv: Option<Box<csv_meter::Trace>>,
    spent: &Rc<RefCell<SpentByLoop>>,
) -> Result<(Function, Option<Box<csv_meter::Trace>>), LoweringError> {
    let definition = usize::try_from(definition.get())
        .ok()
        .and_then(|index| graph.definitions().get(index))
        .ok_or(LoweringError::UnknownDefinition)?;
    if definition.parameters().len() != signature.parameters.len()
        || signature
            .parameters
            .iter()
            .any(|parameter| !parameter.ty.is_language())
        || !signature.result.is_language()
        || definition
            .parameters()
            .iter()
            .zip(signature.parameters.iter())
            .any(|(actual, expected)| {
                actual.binder() != &expected.binder || actual.mode() != expected.mode
            })
    {
        return Err(LoweringError::Signature);
    }
    for root in definition
        .requires()
        .iter()
        .copied()
        .chain([definition.body()])
        .chain(definition.ensures().iter().copied())
    {
        validate_lowering_depth(graph, root, limits.path_work)?;
    }
    let mut lowerer = Lowerer::new(
        graph,
        limits,
        signature
            .parameters
            .iter()
            .filter(|parameter| parameter.mode == RuntimeParameterMode::Inout)
            .map(|parameter| parameter.binder.clone()),
        signature.result.clone(),
    );
    lowerer.csv = csv;
    lowerer.entry_inout_types = signature
        .parameters
        .iter()
        .filter(|parameter| parameter.mode == RuntimeParameterMode::Inout)
        .map(|parameter| (parameter.ty.clone(), parameter.ownership))
        .collect();
    lowerer.spent = spent.clone();
    lowerer.inout_places = inout_places(graph, definition.body());
    lowerer
        .inout_places
        .extend(lowerer.entry_inout.iter().cloned());
    let mut environment = BTreeMap::new();
    for parameter in &signature.parameters {
        let id =
            lowerer.add_parameter(BlockId::new(0), parameter.ty.clone(), parameter.ownership)?;
        environment.insert(LoweringBinding::Source(parameter.binder.clone()), id);
        if parameter.mode != RuntimeParameterMode::Inout && parameter.ownership == Ownership::Affine
        {
            lowerer
                .cleanup_scopes
                .push(LoweringBinding::Source(parameter.binder.clone()));
        }
    }
    let entry_environment = environment.clone();
    if !definition.ensures().is_empty() {
        let mut referenced = BTreeSet::new();
        let mut pending = definition.ensures().to_vec();
        let mut seen = BTreeSet::new();
        while let Some(node) = pending.pop() {
            lowerer.charge()?;
            if !seen.insert(node) {
                continue;
            }
            let operation = graph.nodes()[node.get() as usize].operation();
            if let SemanticOp::LocalRead { binder } = operation {
                referenced.insert(binder.clone());
            }
            pending.extend(operation.child_indexes());
        }
        let block = lowerer.new_block(None)?;
        let result = lowerer.add_parameter(block, signature.result.clone(), Ownership::Copy)?;
        let inout = signature
            .parameters
            .iter()
            .filter(|parameter| parameter.mode == RuntimeParameterMode::Inout)
            .map(|parameter| {
                lowerer.add_parameter(block, parameter.ty.clone(), parameter.ownership)
            })
            .collect::<Result<Box<[_]>, _>>()?;
        let retained = signature
            .parameters
            .iter()
            .filter(|parameter| {
                parameter.mode != RuntimeParameterMode::Inout
                    && parameter.ownership == Ownership::Affine
                    && referenced.contains(&parameter.binder)
            })
            .map(|parameter| {
                lowerer
                    .add_parameter(block, parameter.ty.clone(), parameter.ownership)
                    .map(|value| (LoweringBinding::Source(parameter.binder.clone()), value))
            })
            .collect::<Result<Box<[_]>, _>>()?;
        lowerer.return_finalizer = Some(ReturnFinalizer {
            block,
            result,
            inout,
            retained,
        });
    }

    let mut current = BlockId::new(0);
    for requires in definition.requires() {
        let (next, _) = lowerer
            .compile(*requires, current, &mut environment)?
            .open()?;
        current = next;
    }
    if let CompileFlow::Open(final_block, value) =
        lowerer.compile(definition.body(), current, &mut environment)?
    {
        lowerer.emit_return_cleanup(final_block, definition.body(), value, &environment)?;
        let terminator = lowerer.return_terminator(value, &environment)?;
        lowerer.block_mut(final_block)?.terminator = Some(terminator);
    }

    if let Some(finalizer) = &lowerer.return_finalizer
        && !lowerer.blocks.iter().any(|block| {
            block.terminator.as_ref().is_some_and(|terminator| {
                terminator
                    .edges()
                    .any(|edge| edge.target == finalizer.block)
            })
        })
    {
        // A diverging body has no normal exit. Remove only its unused
        // postcondition block, preserving verification of all other blocks.
        lowerer.unused.insert(finalizer.block.get() as usize);
        for contract in definition.ensures() {
            lowerer.charge()?;
            let subject = graph.nodes()[contract.get() as usize].subject().clone();
            lowerer
                .source_subjects
                .insert(subject.structural_ordinal(), subject);
        }
        lowerer.return_finalizer = None;
    }
    if let Some(finalizer) = lowerer.return_finalizer.clone() {
        let result_binder = definition
            .result_binder()
            .cloned()
            .ok_or(LoweringError::Signature)?;
        let mut final_environment = entry_environment;
        for (parameter, value) in signature
            .parameters
            .iter()
            .filter(|parameter| parameter.mode == RuntimeParameterMode::Inout)
            .zip(finalizer.inout.iter().copied())
        {
            final_environment.insert(LoweringBinding::Source(parameter.binder.clone()), value);
        }
        // Only retained owned parameters survive body cleanup. Inout and read
        // parameters remain available, and postconditions borrow the result.
        for parameter in &signature.parameters {
            if parameter.mode != RuntimeParameterMode::Inout
                && parameter.ownership == Ownership::Affine
            {
                final_environment.remove(&LoweringBinding::Source(parameter.binder.clone()));
            }
        }
        final_environment.extend(finalizer.retained.iter().cloned());
        let result_binding = LoweringBinding::Source(result_binder);
        final_environment.insert(result_binding.clone(), finalizer.result);
        lowerer.cleanup_scopes.clear();
        lowerer
            .cleanup_scopes
            .extend(finalizer.retained.iter().map(|(binder, _)| binder.clone()));
        lowerer.cleanup_scopes.push(result_binding.clone());
        let mut current = finalizer.block;
        for ensures in definition.ensures() {
            let (next, _) = lowerer
                .compile(*ensures, current, &mut final_environment)?
                .open()?;
            current = next;
        }
        let result = *final_environment
            .get(&result_binding)
            .ok_or(LoweringError::Signature)?;
        let inout = lowerer.terminal_inout(&final_environment)?;
        let mut cleanup = final_environment.clone();
        cleanup.remove(&result_binding);
        lowerer.emit_scope_cleanup(current, definition.body(), &cleanup, 0)?;
        lowerer.block_mut(current)?.terminator = Some(if inout.is_empty() {
            Terminator::Return(result)
        } else {
            Terminator::ReturnWithInout { result, inout }
        });
    }
    let lowered = lowerer.finish()?;
    let function = Function::new(
        definition.subject().clone(),
        FunctionSignature::new(
            signature
                .parameters
                .iter()
                .map(|parameter| parameter.ty.clone()),
            signature.result,
        )
        .with_parameter_metadata(
            signature.parameters.iter().map(|parameter| parameter.mode),
            signature
                .parameters
                .iter()
                .map(|parameter| parameter.ownership),
        ),
        signature.declared_effects,
    )
    .source_subjects_unverified(lowered.source_subjects)
    .blocks(lowered.blocks);
    Ok((function, lowered.csv))
}

/// Private stream compiler only. The caller still has to admit the program and
/// authenticate its source, operation bindings and grant before native lowering.
#[doc(hidden)]
pub fn lower_stream_program(
    graph: &ExecutableGraph,
    signatures: impl IntoIterator<Item = (DefinitionIndex, LoweringSignature)>,
    limits: SsaLimits,
) -> Result<VerifiedProgram, LoweringError> {
    lower_stream_program_with_workers(graph, signatures, limits, std::num::NonZeroUsize::MIN)
}

#[doc(hidden)]
pub fn lower_stream_program_with_workers(
    graph: &ExecutableGraph,
    signatures: impl IntoIterator<Item = (DefinitionIndex, LoweringSignature)>,
    limits: SsaLimits,
    workers: std::num::NonZeroUsize,
) -> Result<VerifiedProgram, LoweringError> {
    lower_program_inner(graph, signatures, limits, workers, None, true).map(|(program, _)| program)
}

pub fn lower_program(
    graph: &ExecutableGraph,
    signatures: impl IntoIterator<Item = (DefinitionIndex, LoweringSignature)>,
    limits: SsaLimits,
) -> Result<VerifiedProgram, LoweringError> {
    lower_program_with_workers(graph, signatures, limits, std::num::NonZeroUsize::MIN)
}

#[derive(Default)]
struct OperationPool {
    buckets: Vec<(std::mem::Discriminant<Operation>, Vec<Arc<Operation>>)>,
    types: Vec<Arc<SsaType>>,
}

#[cfg(test)]
mod operation_pool_tests {
    use super::*;

    fn constant(value: u128, width: u16, provenance: u32) -> Instruction {
        Instruction::new(
            [],
            Operation::Constant(Constant::Unsigned { width, value }),
            None,
            Some(provenance),
        )
    }

    #[test]
    fn sharing_keeps_payloads_headers_and_copy_on_write_distinct() {
        let mut pool = OperationPool::default();
        let mut first = constant(7, 64, 3);
        let mut second = constant(7, 64, 9);
        pool.intern(&mut first);
        pool.intern(&mut second);
        assert!(Arc::ptr_eq(&first.operation, &second.operation));
        assert_eq!(first.report_provenance, Some(3));
        assert_eq!(second.report_provenance, Some(9));
        let mut different_width = constant(7, 8, 3);
        pool.intern(&mut different_width);
        assert!(!Arc::ptr_eq(&first.operation, &different_width.operation));
        *Arc::make_mut(&mut second.operation) = Operation::Copy {
            value: ValueId::new(4),
        };
        assert_eq!(
            first.operation(),
            &Operation::Constant(Constant::Unsigned {
                width: 64,
                value: 7
            })
        );
        assert_eq!(
            second.operation(),
            &Operation::Copy {
                value: ValueId::new(4)
            }
        );
        for value in 0..64 {
            let mut instruction = constant(value, 64, 0);
            pool.intern(&mut instruction);
            assert_eq!(
                instruction.operation(),
                &Operation::Constant(Constant::Unsigned { width: 64, value })
            );
        }
        assert!(pool.buckets.iter().all(|(_, bucket)| bucket.len() <= 16));
    }

    #[test]
    fn result_type_sharing_preserves_ids_ownership_and_type_differences() {
        let mut pool = OperationPool::default();
        let mut first = ResultDef::new(ValueId::new(2), SsaType::AccessToken, Ownership::Copy);
        let mut second = ResultDef::new(ValueId::new(8), SsaType::AccessToken, Ownership::Affine);
        let mut other = ResultDef::new(ValueId::new(9), SsaType::PanicInfo, Ownership::Copy);
        for result in [&mut first, &mut second, &mut other] {
            pool.intern_type(result);
        }
        assert!(Arc::ptr_eq(&first.ty, &second.ty));
        assert!(!Arc::ptr_eq(&first.ty, &other.ty));
        assert_eq!(
            (first.id(), first.ownership()),
            (ValueId::new(2), Ownership::Copy)
        );
        assert_eq!(
            (second.id(), second.ownership()),
            (ValueId::new(8), Ownership::Affine)
        );
        assert_eq!(other.ty(), &SsaType::PanicInfo);
    }
}
impl OperationPool {
    fn intern_type(&mut self, result: &mut ResultDef) {
        if let Some(ty) = self.types.iter().find(|ty| *ty == &result.ty) {
            result.ty = ty.clone();
        } else if self.types.len() < 32 {
            self.types.push(result.ty.clone());
        }
    }

    fn intern(&mut self, instruction: &mut Instruction) {
        for result in &mut instruction.results {
            self.intern_type(result);
        }
        let kind = std::mem::discriminant(instruction.operation.as_ref());
        let position = self
            .buckets
            .iter()
            .position(|(tag, _)| *tag == kind)
            .unwrap_or_else(|| {
                self.buckets.push((kind, Vec::new()));
                self.buckets.len() - 1
            });
        let bucket = &mut self.buckets[position].1;
        if let Some(operation) = bucket
            .iter()
            .find(|operation| operation.as_ref() == instruction.operation.as_ref())
        {
            instruction.operation = operation.clone();
        } else if bucket.len() < 16 {
            // A fixed cap bounds both memory and comparisons for unique payloads.
            bucket.push(instruction.operation.clone());
        }
    }
}

/// One successful lowering, indexed by definition position. Only proofs
/// independent of the nominal environment can outlive their source graph.
pub struct VerificationCache {
    compare: bool,
    key: Option<(TargetPointerWidth, SsaLimits)>,
    proofs: Vec<Option<FunctionProof>>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VerificationStats {
    /// Fresh verifications, excluding comparisons of hits.
    pub verified: usize,
    pub reused: usize,
    pub compared: usize,
    /// Fresh verifications that consulted the current graph's nominal context.
    pub context_dependent: usize,
    /// Identical lowerings discarded after a change of target or limits.
    pub invalidated_unchanged: usize,
}

impl VerificationCache {
    pub fn new(compare: bool) -> Self {
        Self {
            compare,
            key: None,
            proofs: Vec::new(),
        }
    }

    pub fn lower_program(
        &mut self,
        graph: &ExecutableGraph,
        signatures: impl IntoIterator<Item = (DefinitionIndex, LoweringSignature)>,
        limits: SsaLimits,
        workers: std::num::NonZeroUsize,
    ) -> Result<(VerifiedProgram, VerificationStats), LoweringError> {
        lower_program_inner(graph, signatures, limits, workers, Some(self), false)
    }
}

pub fn lower_program_with_workers(
    graph: &ExecutableGraph,
    signatures: impl IntoIterator<Item = (DefinitionIndex, LoweringSignature)>,
    limits: SsaLimits,
    workers: std::num::NonZeroUsize,
) -> Result<VerifiedProgram, LoweringError> {
    lower_program_inner(graph, signatures, limits, workers, None, false).map(|(program, _)| program)
}

enum Check {
    Fresh,
    Dependent,
    Invalidated,
    Reused,
}

fn verify_lowered(
    function: Function,
    key: (TargetPointerWidth, SsaLimits),
    context: Option<&anvl_semantic::CheckedNominalContext>,
    prior: Option<&VerificationCache>,
    job: usize,
) -> Result<(FunctionProof, Check), LoweringError> {
    // The slot is a hint. Compare the complete fresh IR, including source
    // subjects, call targets, ownership and declared effects.
    let previous = prior
        .and_then(|c| c.proofs.get(job))
        .and_then(Option::as_ref)
        .filter(|proof| proof.body.function == function);
    let hit = previous.filter(|_| prior.and_then(|c| c.key) == Some(key));
    if let Some(proof) = hit
        && !prior.is_some_and(|c| c.compare)
    {
        return Ok((proof.clone(), Check::Reused));
    }

    // Even a lookup returning None is an input to verification.
    let mut dependent = false;
    let proof = verify_with_context(function, key.1, &mut || {
        dependent = true;
        context
    })?;
    if let Some(old) = hit {
        if dependent || *old != proof {
            return Err(LoweringError::VerificationMismatch);
        }
        return Ok((old.clone(), Check::Reused));
    }
    let check = if dependent {
        Check::Dependent
    } else if previous.is_some() {
        Check::Invalidated
    } else {
        Check::Fresh
    };
    Ok((proof, check))
}

fn lower_program_inner(
    graph: &ExecutableGraph,
    signatures: impl IntoIterator<Item = (DefinitionIndex, LoweringSignature)>,
    limits: SsaLimits,
    workers: std::num::NonZeroUsize,
    cache: Option<&mut VerificationCache>,
    stream: bool,
) -> Result<(VerifiedProgram, VerificationStats), LoweringError> {
    let sites = stream.then(|| csv_meter::validate(graph)).transpose()?;
    let mut charges = stream.then(csv_meter::ProgramCharges::default);
    let mut signatures_by_index = BTreeMap::new();
    for (index, signature) in signatures {
        if signatures_by_index.insert(index.get(), signature).is_some() {
            return Err(LoweringError::Signature);
        }
    }
    if signatures_by_index.len() != graph.definitions().len()
        || signatures_by_index
            .keys()
            .copied()
            .ne(0..u32::try_from(graph.definitions().len())
                .map_err(|_| LoweringError::Signature)?)
    {
        return Err(LoweringError::Signature);
    }

    let jobs = signatures_by_index.into_iter().collect::<Vec<_>>();
    let pool_count = workers.get().min(jobs.len()).max(1);
    let pools = (0..pool_count)
        .map(|_| std::sync::Mutex::new(OperationPool::default()))
        .collect::<Vec<_>>();
    let mut functions = Vec::with_capacity(jobs.len());
    let mut stats = VerificationStats::default();
    let mut next = cache.as_ref().map(|_| Vec::with_capacity(jobs.len()));
    let key = (graph.target_pointer_width(), limits);
    let prior = cache.as_deref();
    let compare = prior.is_some_and(|c| c.compare);
    let context = graph.nominal_context();
    anvl_type::parallel::for_each_ordered(
        &jobs,
        workers,
        |job, (index, signature)| {
            let definition = DefinitionIndex::new(*index);
            let trace = sites
                .as_ref()
                .map(|sites| csv_meter::Trace::new(sites.get(index).copied()));
            let (function, trace) =
                lower_function(graph, definition, signature.clone(), limits, trace)?;
            let (mut proof, check) = verify_lowered(function, key, context.as_deref(), prior, job)?;
            if matches!(check, Check::Reused) {
                return Ok::<_, LoweringError>((proof, check, trace));
            }
            let mut pool = pools[job % pool_count]
                .lock()
                .expect("SSA operation pool poisoned");
            let body = Arc::get_mut(&mut proof.body).expect("freshly verified body");
            for block in &mut body.function.blocks {
                for parameter in &mut block.parameters {
                    pool.intern_type(parameter);
                }
                for instruction in &mut block.instructions {
                    pool.intern(instruction);
                }
            }
            Ok((proof, check, trace))
        },
        |_, result| {
            let (proof, check, trace) = result?;
            if let Some(charges) = &mut charges {
                charges.add(&proof.body.function, trace.ok_or(LoweringError::Signature)?)?;
            }
            if let Some(next) = &mut next {
                let reused = matches!(check, Check::Reused);
                stats.reused += usize::from(reused);
                stats.verified += usize::from(!reused);
                stats.compared += usize::from(compare && reused);
                stats.context_dependent += usize::from(matches!(check, Check::Dependent));
                stats.invalidated_unchanged += usize::from(matches!(check, Check::Invalidated));
                next.push((!matches!(check, Check::Dependent)).then(|| proof.clone()));
            }
            functions.push(VerifiedFunction {
                proof,
                nominal_context: context.clone(),
            });
            Ok::<_, LoweringError>(())
        },
    )?;
    for (definition, function) in graph.definitions().iter().zip(functions.iter()) {
        for contract in definition.requires().iter().chain(definition.ensures()) {
            let subject = graph
                .nodes()
                .get(usize::try_from(contract.get()).map_err(|_| LoweringError::InvalidNode)?)
                .ok_or(LoweringError::InvalidNode)?
                .subject();
            if !function.function().source_subjects().contains(subject) {
                return Err(LoweringError::Signature);
            }
        }
    }
    let entry = graph
        .definitions()
        .get(usize::try_from(graph.entry().get()).map_err(|_| LoweringError::UnknownDefinition)?)
        .ok_or(LoweringError::UnknownDefinition)?
        .subject()
        .clone();
    let mut program = link_program_with_context(
        entry,
        graph.target_pointer_width(),
        graph.runtime_nominals().cloned(),
        functions,
        context,
    )?;
    if let (Some(cache), Some(proofs)) = (cache, next) {
        cache.proofs = proofs;
        cache.key = Some(key);
    }
    program.stream_charges = charges.map(Arc::new);
    Ok((program, stats))
}

pub fn link_program(
    entry: DigestDescriptor,
    target_pointer_width: TargetPointerWidth,
    runtime_nominals: Option<RuntimeNominalSubjects>,
    functions: impl IntoIterator<Item = VerifiedFunction>,
) -> Result<VerifiedProgram, LoweringError> {
    link_program_with_context(
        entry,
        target_pointer_width,
        runtime_nominals,
        functions,
        None,
    )
}

/// Explicit-budget checked signature admission before linking. This route is
/// being extended with nominal-operation admission; it is not yet the default
/// lowering route and does not claim complete Decision 0047 operation coverage.
pub fn link_program_with_admission(
    entry: DigestDescriptor,
    target_pointer_width: TargetPointerWidth,
    runtime_nominals: Option<RuntimeNominalSubjects>,
    functions: impl IntoIterator<Item = VerifiedFunction>,
    context: Arc<anvl_semantic::CheckedNominalContext>,
    budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<VerifiedProgram, LoweringError> {
    if context.target_pointer_width() != u16::from(target_pointer_width.bits()) {
        return Err(LoweringError::Admission(
            anvl_semantic::AdmissionError::ContextMismatch,
        ));
    }
    if let Some(subjects) = &runtime_nominals {
        subjects
            .admit(&context, target_pointer_width, budget)
            .map_err(LoweringError::Admission)?;
    }
    let mut admitted = BTreeMap::new();
    for function in functions {
        if !function
            .nominal_context
            .as_ref()
            .is_some_and(|bound| Arc::ptr_eq(bound, &context))
        {
            return Err(LoweringError::Admission(
                anvl_semantic::AdmissionError::ContextMismatch,
            ));
        }
        budget.charge(1, false).map_err(LoweringError::Admission)?;
        function
            .admit_signature(&context, target_pointer_width, budget)
            .map_err(LoweringError::Admission)?;
        function
            .admit_internal_types(&context, target_pointer_width, budget)
            .map_err(LoweringError::Admission)?;
        function
            .admit_operations(&context, target_pointer_width, budget)
            .map_err(LoweringError::Admission)?;
        // Charge before growing the ordered index; duplicate subjects cannot
        // silently replace an already admitted function.
        if admitted
            .insert(function.function().subject().clone(), function)
            .is_some()
        {
            return Err(LoweringError::Signature);
        }
    }
    if !admitted.contains_key(&entry) {
        return Err(LoweringError::Signature);
    }
    let mut uses_fallible_allocation = false;
    for function in admitted.values() {
        budget.charge(1, false).map_err(LoweringError::Admission)?;
        for block in function.function().blocks_ref() {
            budget.charge(1, false).map_err(LoweringError::Admission)?;
            for instruction in block.instructions() {
                budget.charge(1, false).map_err(LoweringError::Admission)?;
                match instruction.operation() {
                    Operation::Constant(Constant::Function {
                        definition: callee, ..
                    })
                    | Operation::Call { callee, .. }
                    | Operation::Checked {
                        operation: CheckedOperation::Call { callee, .. },
                        ..
                    } => {
                        // The checked catalog may contain more definitions than
                        // this executable. A trusted signature is not a body.
                        if !admitted.contains_key(callee) {
                            return Err(LoweringError::Signature);
                        }
                    }
                    Operation::Allocate { operation, .. } => {
                        uses_fallible_allocation |= operation.is_fallible();
                    }
                    _ => {}
                }
            }
        }
    }
    if runtime_nominals.is_some() != uses_fallible_allocation {
        return Err(LoweringError::Signature);
    }
    let mut functions = Vec::new();
    for function in admitted.into_values() {
        budget.charge(1, false).map_err(LoweringError::Admission)?;
        functions.push(function);
    }
    // Signatures and call relationships already passed bounded checked-context
    // comparison. Do not repeat them through the legacy recursive comparator.
    Ok(VerifiedProgram {
        stream_charges: None,
        admitted: true,
        nominal_context: Some(context),
        entry,
        target_pointer_width,
        runtime_nominals,
        functions: functions.into_boxed_slice(),
    })
}

/// Verify and link functions that another compiler made for this checked source. They
/// pass the same checks as lowered ones, and every step is compared with the declarations.
#[doc(hidden)]
pub fn link_foreign_program(
    entry: DigestDescriptor,
    target_pointer_width: TargetPointerWidth,
    runtime_nominals: Option<RuntimeNominalSubjects>,
    functions: impl IntoIterator<Item = Function>,
    context: Arc<anvl_semantic::CheckedNominalContext>,
    limits: SsaLimits,
    budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<VerifiedProgram, LoweringError> {
    let functions = functions.into_iter().map(|function| {
        let proof = verify_with_context(function, limits, &mut || Some(&*context))?;
        let nominal_context = Some(context.clone());
        Ok::<_, LoweringError>(VerifiedFunction {
            nominal_context,
            proof,
        })
    });
    let functions = functions.collect::<Result<Vec<_>, _>>()?;
    link_program_with_admission(
        entry,
        target_pointer_width,
        runtime_nominals,
        functions,
        context,
        budget,
    )
}

pub fn link_program_with_context(
    entry: DigestDescriptor,
    target_pointer_width: TargetPointerWidth,
    runtime_nominals: Option<RuntimeNominalSubjects>,
    functions: impl IntoIterator<Item = VerifiedFunction>,
    nominal_context: Option<Arc<anvl_semantic::CheckedNominalContext>>,
) -> Result<VerifiedProgram, LoweringError> {
    if nominal_context.as_ref().is_some_and(|context| {
        context.target_pointer_width() != u16::from(target_pointer_width.bits())
    }) {
        return Err(LoweringError::Admission(
            anvl_semantic::AdmissionError::ContextMismatch,
        ));
    }
    let mut functions = functions.into_iter().collect::<Vec<_>>();
    // A checked-source function retains its process-local admission context.
    // Relinking must not erase that binding or replace it with an equal-looking
    // context from a different compilation. Nor may an unbound raw function
    // acquire checked-source status merely by attaching a caller-held context.
    // Complete structural/nominal operation admission is a separate obligation.
    if functions.iter().any(|function| {
        match (function.nominal_context.as_ref(), nominal_context.as_ref()) {
            (Some(bound), Some(context)) => !Arc::ptr_eq(bound, context),
            (None, None) => false,
            _ => true,
        }
    }) {
        return Err(LoweringError::Admission(
            anvl_semantic::AdmissionError::ContextMismatch,
        ));
    }
    functions.sort_by(|left, right| left.function().subject().cmp(right.function().subject()));
    if functions.is_empty()
        || functions
            .windows(2)
            .any(|pair| pair[0].function().subject() == pair[1].function().subject())
        || functions
            .iter()
            .all(|function| function.function().subject() != &entry)
    {
        return Err(LoweringError::Signature);
    }
    let allocates = |wanted: fn(AllocationOperation) -> bool| {
        let blocks = functions
            .iter()
            .flat_map(|function| function.function().blocks_ref());
        let mut instructions = blocks.flat_map(Block::instructions);
        instructions.any(|instruction| {
            matches!(instruction.operation(), Operation::Allocate { operation, .. } if wanted(*operation))
        })
    };
    // A slice gives an `Option`, which only a checked context can name.
    if runtime_nominals.is_some() != allocates(AllocationOperation::is_fallible)
        || nominal_context.is_none()
            && allocates(|operation| operation == AllocationOperation::TextSlice)
    {
        return Err(LoweringError::Signature);
    }
    verify_program_calls(&functions)?;
    for function in &functions {
        if function.function().blocks_ref().iter().flat_map(Block::instructions).any(|instruction| {
            matches!(instruction.operation(), Operation::Constant(Constant::Function { target, .. }) if *target != target_pointer_width)
        }) { return Err(LoweringError::Signature); }
        function
            .admit_array_repeats(target_pointer_width)
            .map_err(LoweringError::Admission)?;
    }
    Ok(VerifiedProgram {
        stream_charges: None,
        admitted: false,
        nominal_context,
        entry,
        target_pointer_width,
        runtime_nominals,
        functions: functions.into_boxed_slice(),
    })
}

fn verify_program_calls(functions: &[VerifiedFunction]) -> Result<(), LoweringError> {
    let signatures = functions
        .iter()
        .map(|function| {
            (
                function.function().subject().clone(),
                (
                    function.function().signature(),
                    function.function().declared_effects(),
                ),
            )
        })
        .collect::<BTreeMap<_, _>>();
    for verified in functions {
        let function = verified.function();
        let definitions = function
            .blocks_ref()
            .iter()
            .flat_map(|block| {
                block
                    .parameters()
                    .iter()
                    .chain(block.instructions().iter().flat_map(Instruction::results))
            })
            .map(|definition| (definition.id(), definition))
            .collect::<BTreeMap<_, _>>();
        for instruction in function.blocks_ref().iter().flat_map(Block::instructions) {
            match instruction.operation() {
                Operation::Constant(Constant::Function {
                    definition,
                    signature: view,
                    ..
                }) => {
                    let Some((signature, effects)) = signatures.get(definition) else {
                        return Err(LoweringError::Signature);
                    };
                    let CanonicalType::Function {
                        parameters,
                        result,
                        effects: permitted,
                    } = view
                    else {
                        return Err(LoweringError::Signature);
                    };
                    if parameters.len() != signature.parameters().len()
                        || parameters.len() != signature.parameter_modes().len()
                        || parameters
                            .iter()
                            .zip(signature.parameters())
                            .zip(signature.parameter_modes())
                            .any(|((parameter, ty), mode)| {
                                let expected = match parameter.mode {
                                    anvl_type::ParameterMode::Read => RuntimeParameterMode::Read,
                                    anvl_type::ParameterMode::Write => RuntimeParameterMode::Inout,
                                    anvl_type::ParameterMode::Take => RuntimeParameterMode::Take,
                                };
                                *mode != expected || ty != &SsaType::Language(parameter.ty.clone())
                            })
                        || signature.result() != &SsaType::Language((**result).clone())
                        || effects.iter().any(|effect| !permitted.contains(effect))
                    {
                        return Err(LoweringError::Signature);
                    }
                }
                Operation::Call {
                    callee,
                    arguments,
                    argument_modes,
                    access_tokens,
                    result_type,
                    effects,
                } => {
                    let Some((signature, declared_effects)) = signatures.get(callee) else {
                        return Err(LoweringError::Signature);
                    };
                    if *declared_effects != effects.as_ref()
                        || effects.contains(&Effect::Panic)
                        || !call_shape_matches(
                            arguments,
                            argument_modes,
                            access_tokens,
                            signature,
                            &definitions,
                        )
                        || result_type != signature.result()
                    {
                        return Err(LoweringError::Signature);
                    }
                }
                Operation::Checked {
                    operation: CheckedOperation::Call { callee, effects },
                    arguments,
                    argument_modes,
                    access_tokens,
                    result_type,
                    ..
                } => {
                    let Some((signature, declared_effects)) = signatures.get(callee) else {
                        return Err(LoweringError::Signature);
                    };
                    if *declared_effects != effects.as_ref()
                        || !effects.contains(&Effect::Panic)
                        || !call_shape_matches(
                            arguments,
                            argument_modes,
                            access_tokens,
                            signature,
                            &definitions,
                        )
                        || result_type != signature.result()
                    {
                        return Err(LoweringError::Signature);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn call_shape_matches(
    arguments: &[ValueId],
    modes: &[RuntimeParameterMode],
    access_tokens: &[Option<ValueId>],
    signature: &FunctionSignature,
    definitions: &BTreeMap<ValueId, &ResultDef>,
) -> bool {
    arguments.len() == signature.parameters().len()
        && modes == signature.parameter_modes()
        && access_tokens.len() == arguments.len()
        && arguments
            .iter()
            .zip(signature.parameters())
            .all(|(argument, expected)| {
                definitions
                    .get(argument)
                    .is_some_and(|definition| definition.ty() == expected)
            })
        && access_tokens
            .iter()
            .zip(modes)
            .all(|(token, mode)| match mode {
                RuntimeParameterMode::Inout => token.is_some_and(|token| {
                    definitions
                        .get(&token)
                        .is_some_and(|definition| definition.ty() == &SsaType::AccessToken)
                }),
                RuntimeParameterMode::Read | RuntimeParameterMode::Take => token.is_none(),
            })
}

fn validate_lowering_depth(
    graph: &ExecutableGraph,
    root: NodeIndex,
    path_work: usize,
) -> Result<(), LoweringError> {
    let mut budget = Budget {
        limit: path_work,
        used: 0,
    };
    let mut deepest = BTreeMap::<NodeIndex, usize>::new();
    let mut pending = vec![(root, 1usize)];
    while let Some((node, depth)) = pending.pop() {
        budget.charge()?;
        if depth > MAX_SAFE_LOWERING_DEPTH {
            return Err(VerificationError::Incomplete(SsaLimit::Depth).into());
        }
        if deepest.get(&node).is_some_and(|known| *known >= depth) {
            continue;
        }
        deepest.insert(node, depth);
        let executable = usize::try_from(node.get())
            .ok()
            .and_then(|index| graph.nodes().get(index))
            .ok_or(LoweringError::InvalidNode)?;
        let next_depth = depth
            .checked_add(1)
            .ok_or(VerificationError::Incomplete(SsaLimit::PathWork))?;
        // `compile_sequence` walks the rest of a scope, always the last child,
        // without recursion. Go by position: a graph may share that node.
        let sequence = matches!(
            executable.operation(),
            SemanticOp::Let { .. } | SemanticOp::Block { tail: Some(_), .. }
        );
        for (position, child) in executable.operation().child_indexes().rev().enumerate() {
            let rest = sequence
                && position == 0
                && matches!(
                    graph.nodes()[child.get() as usize].operation(),
                    SemanticOp::Let { .. } | SemanticOp::Block { .. }
                );
            pending.push((child, if rest { depth } else { next_depth }));
        }
    }
    Ok(())
}

fn lower_constant(value: &RuntimeValue) -> Option<Constant> {
    Some(match value {
        RuntimeValue::Function {
            definition,
            signature,
            target,
        } => Constant::Function {
            definition: definition.clone(),
            signature: signature.as_ref().clone(),
            target: *target,
        },
        RuntimeValue::Unit => Constant::Unit,
        RuntimeValue::Bool(value) => Constant::Bool(*value),
        RuntimeValue::Character(value) => Constant::Character(*value),
        RuntimeValue::Signed { width, value } => Constant::Signed {
            width: width.bits(),
            value: *value,
        },
        RuntimeValue::Unsigned {
            width: width @ (IntegerWidth::Pointer32 | IntegerWidth::Pointer64),
            value,
        } => Constant::Usize {
            width: width.bits(),
            value: *value,
        },
        RuntimeValue::Unsigned { width, value } => Constant::Unsigned {
            width: width.bits(),
            value: *value,
        },
        RuntimeValue::Float32(value) => Constant::Float32(*value),
        RuntimeValue::Float64(value) => Constant::Float64(*value),
        RuntimeValue::Text(value) => Constant::Text(value.clone()),
        RuntimeValue::Tuple(_)
        | RuntimeValue::Array(_)
        | RuntimeValue::Record { .. }
        | RuntimeValue::Variant { .. }
        | RuntimeValue::LogicalBox { .. } => return None,
    })
}

fn pattern_shape(pattern: &CheckedPattern) -> Option<PatternShape> {
    Some(match pattern {
        CheckedPattern::Wildcard | CheckedPattern::Bind(_) => PatternShape::Wildcard,
        CheckedPattern::Literal(value) => PatternShape::Literal(pattern_value(value)?),
        CheckedPattern::Tuple(elements) => PatternShape::Tuple(
            elements
                .iter()
                .map(pattern_shape)
                .collect::<Option<Vec<_>>>()?
                .into_boxed_slice(),
        ),
        CheckedPattern::Record {
            definition,
            fields_by_ordinal,
        } => PatternShape::Record {
            definition: definition.clone(),
            fields: fields_by_ordinal
                .iter()
                .map(|(ordinal, pattern)| Some((*ordinal, pattern_shape(pattern)?)))
                .collect::<Option<Vec<_>>>()?
                .into_boxed_slice(),
        },
        CheckedPattern::Variant {
            definition,
            variant_ordinal,
            payload,
        } => PatternShape::Variant {
            definition: definition.clone(),
            variant_ordinal: *variant_ordinal,
            payload: match payload.as_deref() {
                Some(payload) => Some(Box::new(pattern_shape(payload)?)),
                None => None,
            },
        },
    })
}

fn pattern_irrefutable(pattern: &CheckedPattern) -> bool {
    match pattern {
        CheckedPattern::Wildcard | CheckedPattern::Bind(_) => true,
        CheckedPattern::Tuple(elements) => elements.iter().all(pattern_irrefutable),
        CheckedPattern::Record {
            fields_by_ordinal, ..
        } => fields_by_ordinal
            .iter()
            .all(|(_, pattern)| pattern_irrefutable(pattern)),
        CheckedPattern::Literal(_) | CheckedPattern::Variant { .. } => false,
    }
}

fn pattern_bindings(
    pattern: &CheckedPattern,
    path: &mut Vec<PatternStep>,
    bindings: &mut Vec<(BinderId, Vec<PatternStep>)>,
) -> Result<(), LoweringError> {
    match pattern {
        CheckedPattern::Bind(binder) => bindings.push((binder.clone(), path.clone())),
        CheckedPattern::Tuple(elements) => {
            for (ordinal, element) in elements.iter().enumerate() {
                let ordinal = u32::try_from(ordinal)
                    .map_err(|_| VerificationError::Incomplete(SsaLimit::Provenance))?;
                path.push(PatternStep::Tuple(ordinal));
                pattern_bindings(element, path, bindings)?;
                path.pop();
            }
        }
        CheckedPattern::Record {
            fields_by_ordinal, ..
        } => {
            for (ordinal, field) in fields_by_ordinal {
                path.push(PatternStep::Field(*ordinal));
                pattern_bindings(field, path, bindings)?;
                path.pop();
            }
        }
        CheckedPattern::Variant { payload, .. } => {
            if let Some(payload) = payload {
                path.push(PatternStep::VariantPayload);
                pattern_bindings(payload, path, bindings)?;
                path.pop();
            }
        }
        CheckedPattern::Wildcard | CheckedPattern::Literal(_) => {}
    }
    Ok(())
}

fn pattern_value(value: &RuntimeValue) -> Option<PatternValue> {
    Some(match value {
        RuntimeValue::Function { .. } => return None,
        RuntimeValue::Unit => PatternValue::Unit,
        RuntimeValue::Bool(value) => PatternValue::Bool(*value),
        RuntimeValue::Character(value) => PatternValue::Character(*value),
        RuntimeValue::Signed { width, value } => PatternValue::Signed {
            width: width.bits(),
            value: *value,
        },
        RuntimeValue::Unsigned {
            width: width @ (IntegerWidth::Pointer32 | IntegerWidth::Pointer64),
            value,
        } => PatternValue::Usize {
            width: width.bits(),
            value: *value,
        },
        RuntimeValue::Unsigned { width, value } => PatternValue::Unsigned {
            width: width.bits(),
            value: *value,
        },
        RuntimeValue::Float32(value) => PatternValue::Float32(*value),
        RuntimeValue::Float64(value) => PatternValue::Float64(*value),
        RuntimeValue::Text(value) => PatternValue::Text(value.clone()),
        RuntimeValue::Tuple(values) => PatternValue::Tuple(
            values
                .iter()
                .map(pattern_value)
                .collect::<Option<Vec<_>>>()?
                .into_boxed_slice(),
        ),
        RuntimeValue::Array(values) => PatternValue::Array(
            values
                .iter()
                .map(pattern_value)
                .collect::<Option<Vec<_>>>()?
                .into_boxed_slice(),
        ),
        RuntimeValue::Record { definition, fields } => PatternValue::Record {
            definition: definition.clone(),
            fields: fields
                .iter()
                .map(pattern_value)
                .collect::<Option<Vec<_>>>()?
                .into_boxed_slice(),
        },
        RuntimeValue::Variant {
            definition,
            variant_ordinal,
            payload,
        } => PatternValue::Variant {
            definition: definition.clone(),
            variant_ordinal: *variant_ordinal,
            payload: match payload.as_deref() {
                Some(payload) => Some(Box::new(pattern_value(payload)?)),
                None => None,
            },
        },
        RuntimeValue::LogicalBox { .. } => return None,
    })
}

fn terminator_edges_mut(terminator: &mut Terminator) -> Box<[&mut Edge]> {
    match terminator {
        Terminator::Return(_)
        | Terminator::ReturnWithInout { .. }
        | Terminator::Panic(_)
        | Terminator::PanicWithInout { .. } => Box::new([]),
        Terminator::Jump(edge) => Box::new([edge]),
        Terminator::Branch {
            then_edge,
            else_edge,
            ..
        } => Box::new([then_edge, else_edge]),
        Terminator::Switch { cases, default, .. } => cases
            .iter_mut()
            .map(|case| &mut case.edge)
            .chain([default])
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        Terminator::CheckedSwitch { success, panic, .. } => Box::new([success, panic]),
    }
}

#[derive(Clone, Copy)]
struct DefinitionSite {
    block: usize,
    instruction: Option<usize>,
}

struct Budget {
    limit: usize,
    used: usize,
}

impl Budget {
    fn charge(&mut self) -> Result<(), VerificationError> {
        self.used = self
            .used
            .checked_add(1)
            .ok_or(VerificationError::Incomplete(SsaLimit::PathWork))?;
        if self.used > self.limit {
            Err(VerificationError::Incomplete(SsaLimit::PathWork))
        } else {
            Ok(())
        }
    }
}

fn invalid(code: VerificationCode) -> VerificationError {
    VerificationError::Invalid(code)
}

pub fn verify(
    function: Function,
    limits: SsaLimits,
) -> Result<VerifiedFunction, VerificationError> {
    let proof = verify_with_context(function, limits, &mut || None)?;
    Ok(VerifiedFunction {
        nominal_context: None,
        proof,
    })
}

fn verify_with_context<'a>(
    function: Function,
    limits: SsaLimits,
    context: &mut dyn FnMut() -> Option<&'a anvl_semantic::CheckedNominalContext>,
) -> Result<FunctionProof, VerificationError> {
    if function.schema.as_ref() != CORE_SSA_SCHEMA {
        return Err(invalid(VerificationCode::Version));
    }
    if function.subject.domain() != "definition-v2" {
        return Err(invalid(VerificationCode::Subject));
    }
    if function.blocks.is_empty() {
        return Err(invalid(VerificationCode::Empty));
    }
    if !function.signature.result.is_language()
        || function
            .signature
            .parameters
            .iter()
            .any(|ty| !ty.is_language())
    {
        return Err(invalid(VerificationCode::Signature));
    }

    let mut block_parameters = 0usize;
    let mut instructions = 0usize;
    let mut values = 0usize;
    let mut edges = 0usize;
    let mut edge_arguments = 0usize;
    let mut operands = 0usize;
    let mut provenance = 0usize;
    provenance = checked_add(
        provenance,
        function.source_subjects.len(),
        SsaLimit::Provenance,
    )?;
    for block in &function.blocks {
        block_parameters = checked_add(
            block_parameters,
            block.parameters.len(),
            SsaLimit::BlockParameters,
        )?;
        instructions = checked_add(
            instructions,
            block.instructions.len(),
            SsaLimit::Instructions,
        )?;
        values = checked_add(values, block.parameters.len(), SsaLimit::Values)?;
        for instruction in &block.instructions {
            values = checked_add(values, instruction.results.len(), SsaLimit::Values)?;
            operands = checked_add(
                operands,
                instruction.operation.operands().len(),
                SsaLimit::Operands,
            )?;
            provenance = checked_add(
                provenance,
                usize::from(instruction.report_provenance.is_some()),
                SsaLimit::Provenance,
            )?;
        }
        operands = checked_add(
            operands,
            block.terminator.direct_operands().len(),
            SsaLimit::Operands,
        )?;
        let block_edges = block.terminator.edges();
        edges = checked_add(edges, block_edges.len(), SsaLimit::Edges)?;
        for edge in block_edges {
            edge_arguments = checked_add(
                edge_arguments,
                edge.arguments.len(),
                SsaLimit::EdgeArguments,
            )?;
            operands = checked_add(operands, edge.arguments.len(), SsaLimit::Operands)?;
        }
    }
    for (actual, maximum, kind) in [
        (function.blocks.len(), limits.blocks, SsaLimit::Blocks),
        (
            block_parameters,
            limits.block_parameters,
            SsaLimit::BlockParameters,
        ),
        (instructions, limits.instructions, SsaLimit::Instructions),
        (values, limits.values, SsaLimit::Values),
        (edges, limits.edges, SsaLimit::Edges),
        (
            edge_arguments,
            limits.edge_arguments,
            SsaLimit::EdgeArguments,
        ),
        (operands, limits.operands, SsaLimit::Operands),
        (provenance, limits.provenance, SsaLimit::Provenance),
    ] {
        if actual > maximum {
            return Err(VerificationError::Incomplete(kind));
        }
    }

    let block_count = function.blocks.len();
    let mut previous_source_ordinal = None;
    for source in &function.source_subjects {
        if source.owner() != &function.subject
            || previous_source_ordinal
                .is_some_and(|previous| previous >= source.structural_ordinal())
        {
            return Err(invalid(VerificationCode::Subject));
        }
        previous_source_ordinal = Some(source.structural_ordinal());
    }
    let mut definitions = BTreeMap::<ValueId, (ResultDef, DefinitionSite)>::new();
    let mut expected_value = 0u32;
    let mut expected_edge = 0u32;
    let mut successors = vec![Vec::<usize>::new(); block_count];
    let mut predecessors = vec![Vec::<usize>::new(); block_count];

    for (block_index, block) in function.blocks.iter().enumerate() {
        if usize::try_from(block.id.get()) != Ok(block_index) {
            return Err(invalid(VerificationCode::EntityId));
        }
        for parameter in &block.parameters {
            insert_definition(
                &mut definitions,
                parameter,
                DefinitionSite {
                    block: block_index,
                    instruction: None,
                },
                &mut expected_value,
            )?;
        }
        for (instruction_index, instruction) in block.instructions.iter().enumerate() {
            for result in &instruction.results {
                insert_definition(
                    &mut definitions,
                    result,
                    DefinitionSite {
                        block: block_index,
                        instruction: Some(instruction_index),
                    },
                    &mut expected_value,
                )?;
            }
        }
        for edge in block.terminator.edges() {
            if edge.id.get() != expected_edge {
                return Err(invalid(VerificationCode::EdgeId));
            }
            expected_edge = expected_edge
                .checked_add(1)
                .ok_or(VerificationError::Incomplete(SsaLimit::Edges))?;
            let target = usize::try_from(edge.target.get())
                .ok()
                .filter(|target| *target < block_count)
                .ok_or_else(|| invalid(VerificationCode::EdgeTarget))?;
            let parameters = &function.blocks[target].parameters;
            if edge.arguments.len() != parameters.len() {
                return Err(invalid(VerificationCode::EdgeArity));
            }
            successors[block_index].push(target);
            predecessors[target].push(block_index);
        }
    }

    let checked_result_ownership = function
        .blocks
        .iter()
        .flat_map(|block| block.instructions.iter())
        .filter_map(|instruction| match instruction.operation() {
            Operation::Checked {
                result_ownership, ..
            } => instruction
                .results
                .first()
                .map(|result| (result.id, *result_ownership)),
            _ => None,
        })
        .collect::<BTreeMap<_, _>>();
    let mut checked_call_inout_ownership = BTreeMap::<(ValueId, u32), Ownership>::new();
    for instruction in function
        .blocks
        .iter()
        .flat_map(|block| block.instructions.iter())
    {
        let Operation::Checked {
            operation: CheckedOperation::Call { .. } | CheckedOperation::IndirectCall { .. },
            arguments,
            argument_modes,
            ..
        } = instruction.operation()
        else {
            continue;
        };
        let Some(outcome) = instruction.results.first().map(ResultDef::id) else {
            continue;
        };
        for (ordinal, argument) in arguments
            .iter()
            .zip(argument_modes.iter())
            .filter(|(_, mode)| **mode == RuntimeParameterMode::Inout)
            .map(|(argument, _)| argument)
            .enumerate()
        {
            let index = u32::try_from(ordinal + 1)
                .map_err(|_| VerificationError::Incomplete(SsaLimit::Values))?;
            let ownership = definitions
                .get(argument)
                .map(|definition| definition.0.ownership)
                .ok_or_else(|| invalid(VerificationCode::ValueDefinition))?;
            checked_call_inout_ownership.insert((outcome, index), ownership);
        }
    }

    let legacy_signature = function.signature.parameter_modes.is_empty()
        && function.signature.parameter_ownerships.is_empty();
    if (!legacy_signature
        && (function.signature.parameter_modes.len() != function.signature.parameters.len()
            || function.signature.parameter_ownerships.len()
                != function.signature.parameters.len()))
        || function.blocks[0].parameters.len() != function.signature.parameters.len()
        || function.blocks[0]
            .parameters
            .iter()
            .zip(function.signature.parameters.iter())
            .any(|(parameter, ty)| parameter.ty() != ty)
        || (!legacy_signature
            && function.blocks[0]
                .parameters
                .iter()
                .zip(function.signature.parameter_ownerships.iter())
                .any(|(parameter, ownership)| parameter.ownership != *ownership))
        || !predecessors[0].is_empty()
    {
        return Err(invalid(VerificationCode::Signature));
    }

    let mut nominal_work = anvl_semantic::AdmissionBudget::new(
        anvl_semantic::AdmissionLimits::new(
            limits.path_work,
            limits.path_work,
            MAX_SAFE_LOWERING_DEPTH,
        )
        .ok_or(VerificationError::Incomplete(SsaLimit::PathWork))?,
    );
    for (block_index, block) in function.blocks.iter().enumerate() {
        for (instruction_index, instruction) in block.instructions.iter().enumerate() {
            if let Operation::Pure {
                operation: PureOperation::ArrayRepeat { .. },
                result_type: SsaType::Language(CanonicalType::Array { element, .. }),
                ..
            } = instruction.operation()
            {
                verify_repeat_copy_structure(element, &mut nominal_work)?;
            }
            let mut checked_copy_update = false;
            if let Operation::Checked {
                operation:
                    checked @ (CheckedOperation::PlaceBounds { path }
                    | CheckedOperation::PlaceUpdate { path }),
                arguments,
                ..
            } = instruction.operation()
            {
                let Some((base, _)) = arguments.first().and_then(|base| definitions.get(base))
                else {
                    return Err(invalid(VerificationCode::Operation));
                };
                let SsaType::Language(root) = base.ty() else {
                    return Err(invalid(VerificationCode::Operation));
                };
                let leaf =
                    projection_type(root, path, context(), &mut nominal_work).map_err(|error| {
                        match error {
                            anvl_semantic::AdmissionError::Limit(_) => {
                                VerificationError::Incomplete(SsaLimit::PathWork)
                            }
                            _ => invalid(VerificationCode::Operation),
                        }
                    })?;
                if matches!(checked, CheckedOperation::PlaceUpdate { .. })
                    && arguments
                        .last()
                        .and_then(|id| definitions.get(id))
                        .map(|(value, _)| value.ty())
                        != Some(&SsaType::Language(leaf))
                {
                    return Err(invalid(VerificationCode::Operation));
                }
                checked_copy_update = true;
            }
            if let Operation::Checked {
                operation: CheckedOperation::PlaceUpdate { .. },
                arguments,
                ..
            } = instruction.operation()
                && let Some((base, _)) = arguments.first().and_then(|base| definitions.get(base))
                && let SsaType::Language(ty) = base.ty()
            {
                checked_copy_update = if let Some(context) = context() {
                    context
                        .is_copy_type_at_depth(
                            ty,
                            context.target_pointer_width(),
                            &mut nominal_work,
                            1,
                        )
                        .map_err(|error| match error {
                            anvl_semantic::AdmissionError::Limit(_) => {
                                VerificationError::Incomplete(SsaLimit::PathWork)
                            }
                            _ => invalid(VerificationCode::Operation),
                        })?
                } else {
                    index_update_copy_element(ty)
                };
            }
            if let Operation::Checked {
                operation: CheckedOperation::ArrayUpdate,
                arguments,
                ..
            } = instruction.operation()
                && let Some((base, _)) = arguments.first().and_then(|base| definitions.get(base))
                && let SsaType::Language(CanonicalType::Array { element, .. }) = base.ty()
                && !index_update_copy_element(element)
                && let Some(context) = context()
            {
                // Records, enums and tuples also require the context's Copy proof.
                let mut leaf = element.as_ref();
                while let CanonicalType::Array { element, .. } = leaf {
                    leaf = element;
                }
                checked_copy_update = matches!(
                    leaf,
                    CanonicalType::Nominal { .. } | CanonicalType::Tuple(_)
                ) && context
                    .is_copy_type_at_depth(
                        element,
                        context.target_pointer_width(),
                        &mut nominal_work,
                        1,
                    )
                    .map_err(|error| match error {
                        anvl_semantic::AdmissionError::Limit(_) => {
                            VerificationError::Incomplete(SsaLimit::PathWork)
                        }
                        _ => invalid(VerificationCode::Operation),
                    })?;
            }
            verify_instruction(instruction, &function, &definitions, checked_copy_update)?;
            for operand in instruction.operation.operands() {
                verify_local_order(operand, block_index, instruction_index, &definitions)?;
            }
        }
        for (instruction_index, instruction) in block.instructions.iter().enumerate() {
            if matches!(*instruction.operation, Operation::Checked { .. }) {
                let outcome = instruction.results.first().map(ResultDef::id);
                if instruction_index + 1 != block.instructions.len()
                    || !matches!(
                        block.terminator,
                        Terminator::CheckedSwitch { outcome: actual, .. }
                            if Some(actual) == outcome
                    )
                {
                    return Err(invalid(VerificationCode::CheckedControl));
                }
            }
        }
        let terminator_position = block.instructions.len();
        for operand in block.terminator.direct_operands() {
            verify_local_order(operand, block_index, terminator_position, &definitions)?;
        }
        for edge in block.terminator.edges() {
            let target = usize::try_from(edge.target.get())
                .map_err(|_| invalid(VerificationCode::EdgeTarget))?;
            for (argument, parameter) in edge
                .arguments
                .iter()
                .zip(function.blocks[target].parameters.iter())
            {
                let (argument_id, argument_type) = edge_argument_type(argument, &definitions)?;
                let valid_projection = match argument {
                    EdgeArgument::Value(value) => {
                        !definitions.get(value).is_some_and(|definition| {
                            matches!(
                                definition.0.ty(),
                                SsaType::Checked(_) | SsaType::CheckedCall { .. }
                            )
                        })
                    }
                    EdgeArgument::CheckedSuccess(value)
                    | EdgeArgument::CheckedSuccessAt { outcome: value, .. } => {
                        matches!(&block.terminator, Terminator::CheckedSwitch { outcome, success, .. } if value == outcome && edge.id == success.id)
                    }
                    EdgeArgument::CheckedPanic(value)
                    | EdgeArgument::CheckedPanicAt { outcome: value, .. } => {
                        matches!(&block.terminator, Terminator::CheckedSwitch { outcome, panic, .. } if value == outcome && edge.id == panic.id)
                    }
                };
                if !valid_projection {
                    return Err(invalid(VerificationCode::CheckedControl));
                }
                if &argument_type != parameter.ty() {
                    return Err(invalid(VerificationCode::EdgeType));
                }
                let argument_ownership = match argument {
                    EdgeArgument::Value(_) => definitions
                        .get(&argument_id)
                        .map(|definition| definition.0.ownership)
                        .ok_or_else(|| invalid(VerificationCode::ValueDefinition))?,
                    EdgeArgument::CheckedSuccess(value) => checked_result_ownership
                        .get(value)
                        .copied()
                        .ok_or_else(|| invalid(VerificationCode::CheckedControl))?,
                    EdgeArgument::CheckedPanic(_) => Ownership::Copy,
                    EdgeArgument::CheckedSuccessAt { outcome, index } if *index == 0 => {
                        checked_result_ownership
                            .get(outcome)
                            .copied()
                            .ok_or_else(|| invalid(VerificationCode::CheckedControl))?
                    }
                    EdgeArgument::CheckedPanicAt { index, .. } if *index == 0 => Ownership::Copy,
                    EdgeArgument::CheckedSuccessAt { outcome, index }
                    | EdgeArgument::CheckedPanicAt { outcome, index } => {
                        checked_call_inout_ownership
                            .get(&(*outcome, *index))
                            .copied()
                            .ok_or_else(|| invalid(VerificationCode::CheckedControl))?
                    }
                };
                if argument_ownership != parameter.ownership {
                    return Err(invalid(VerificationCode::Ownership));
                }
                verify_local_order(argument_id, block_index, terminator_position, &definitions)?;
            }
        }
        verify_terminator_types(block, &function.signature, &definitions)?;
    }

    let mut budget = Budget {
        limit: limits.path_work,
        used: 0,
    };
    let reachable = reachable_blocks(&successors, &mut budget)?;
    if reachable.iter().any(|reachable| !reachable) {
        return Err(invalid(VerificationCode::Unreachable));
    }
    let rpo = reverse_postorder(&successors, &mut budget)?;
    let idom = immediate_dominators(&predecessors, &rpo, &mut budget)?;
    for (block_index, block) in function.blocks.iter().enumerate() {
        for (instruction_index, instruction) in block.instructions.iter().enumerate() {
            for operand in instruction.operation.operands() {
                verify_dominance(
                    operand,
                    block_index,
                    instruction_index,
                    &definitions,
                    &idom,
                    &mut budget,
                )?;
            }
        }
        let position = block.instructions.len();
        for operand in block.terminator.direct_operands() {
            verify_dominance(
                operand,
                block_index,
                position,
                &definitions,
                &idom,
                &mut budget,
            )?;
        }
        for edge in block.terminator.edges() {
            for argument in &edge.arguments {
                let id = edge_argument_id(argument);
                verify_dominance(id, block_index, position, &definitions, &idom, &mut budget)?;
            }
        }
    }

    verify_ownership_and_access(&function, &definitions, &mut budget)?;

    let mut layout_types = Vec::new();
    let mut known_types = std::collections::HashSet::new();
    for ty in function
        .signature
        .parameters
        .iter()
        .chain([&function.signature.result])
    {
        collect_layout_types(ty, &mut known_types, &mut layout_types);
    }
    for (result, _) in definitions.values() {
        collect_layout_types(result.ty(), &mut known_types, &mut layout_types);
    }
    let layout_types = layout_types.into_iter().cloned().collect();
    let primitive_value_types = definitions
        .values()
        .map(|(result, _)| primitive_value_type(result.ty()))
        .collect();
    let mut referenced_definitions = Vec::new();
    let mut inferred_effects = Vec::new();
    for instruction in function
        .blocks
        .iter()
        .flat_map(|block| block.instructions.iter())
    {
        match instruction.operation() {
            Operation::Call { callee, .. }
            | Operation::Checked {
                operation: CheckedOperation::Call { callee, .. },
                ..
            } => referenced_definitions.push(callee.clone()),
            Operation::Constant(Constant::Function { definition, .. }) => {
                referenced_definitions.push(definition.clone())
            }
            _ => {}
        }
        if !proven_in_bounds(instruction.operation(), &function, &definitions)
            && !projected_in_bounds(
                instruction.operation(),
                &function,
                &definitions,
                context,
                &mut nominal_work,
            )?
        {
            inferred_effects.extend(instruction.operation.effects());
        }
    }
    inferred_effects.sort();
    inferred_effects.dedup();
    if inferred_effects
        .iter()
        .any(|effect| function.declared_effects.binary_search(effect).is_err())
    {
        return Err(invalid(VerificationCode::Effect));
    }

    let result_primitive_type = primitive_value_type(&function.signature.result);
    let parameters_all_read = function
        .signature
        .parameter_modes
        .iter()
        .all(|m| *m == RuntimeParameterMode::Read);
    Ok(FunctionProof {
        verification_path_work: limits.path_work,
        value_count: values,
        instruction_count: instructions,
        result_primitive_type,
        parameters_all_read,
        edge_count: edges,
        body: Arc::new(VerifiedBody {
            referenced_definitions: referenced_definitions.into_boxed_slice(),
            layout_types,
            primitive_value_types,
            function,
            immediate_dominators: idom
                .into_iter()
                .enumerate()
                .map(|(block, dominator)| {
                    dominator
                        .filter(|dominator| *dominator != block)
                        .and_then(|value| u32::try_from(value).ok())
                        .map(BlockId::new)
                })
                .collect(),
            inferred_effects: inferred_effects.into_boxed_slice(),
        }),
    })
}

// Recompute the narrow constant proof from verified SSA definitions, never from
// the source node's claimed effects. Dynamic indices retain their panic effect.
fn proven_in_bounds(
    operation: &Operation,
    function: &Function,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
) -> bool {
    let Operation::Checked {
        operation: checked @ (CheckedOperation::Bounds | CheckedOperation::ArrayUpdate),
        arguments,
        result_type,
        ..
    } = operation
    else {
        return false;
    };
    let [base, index, ..] = arguments.as_ref() else {
        return false;
    };
    let Some((base, _)) = definitions.get(base) else {
        return false;
    };
    let SsaType::Language(CanonicalType::Array { element, length }) = base.ty() else {
        return false;
    };
    let expected = if matches!(checked, CheckedOperation::ArrayUpdate) {
        base.ty().clone()
    } else {
        SsaType::Language((**element).clone())
    };
    if result_type != &expected {
        return false;
    }
    let Some((_, site)) = definitions.get(index) else {
        return false;
    };
    let Some(position) = site.instruction else {
        return false;
    };
    matches!(
        function.blocks[site.block].instructions[position].operation(),
        Operation::Constant(Constant::Usize { value, .. }) if *value < u128::from(*length)
    )
}

fn projected_in_bounds<'a>(
    operation: &Operation,
    function: &Function,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
    context: &mut dyn FnMut() -> Option<&'a anvl_semantic::CheckedNominalContext>,
    budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<bool, VerificationError> {
    let Operation::Checked {
        operation: CheckedOperation::PlaceBounds { path } | CheckedOperation::PlaceUpdate { path },
        arguments,
        ..
    } = operation
    else {
        return Ok(false);
    };
    let Some((root, _)) = arguments.first().and_then(|id| definitions.get(id)) else {
        return Ok(false);
    };
    let SsaType::Language(mut ty) = root.ty().clone() else {
        return Ok(false);
    };
    let mut indices = arguments[1..].iter();
    for step in path {
        if matches!(step, ProjectionKind::Index) {
            let CanonicalType::Array { length, .. } = &ty else {
                return Ok(false);
            };
            let Some((_, site)) = indices.next().and_then(|id| definitions.get(id)) else {
                return Ok(false);
            };
            let Some(position) = site.instruction else {
                return Ok(false);
            };
            if !matches!(function.blocks[site.block].instructions[position].operation(), Operation::Constant(Constant::Usize { value, .. }) if *value < u128::from(*length))
            {
                return Ok(false);
            }
        }
        ty = projection_type(&ty, std::slice::from_ref(step), context(), budget).map_err(
            |error| match error {
                anvl_semantic::AdmissionError::Limit(_) => {
                    VerificationError::Incomplete(SsaLimit::PathWork)
                }
                _ => invalid(VerificationCode::Operation),
            },
        )?;
    }
    Ok(true)
}

/// Independently recomputes full dominator sets for conformance checks.
///
/// This intentionally does not call the production Cooper-RPO implementation.
pub fn recompute_dominator_sets(
    verified: &VerifiedFunction,
    limits: SsaLimits,
) -> Result<Box<[Box<[BlockId]>]>, VerificationError> {
    let blocks = &verified.function().blocks;
    let block_count = blocks.len();
    let mut predecessors = vec![Vec::<usize>::new(); block_count];
    for (block_index, block) in blocks.iter().enumerate() {
        for edge in block.terminator.edges() {
            let target = usize::try_from(edge.target.get())
                .ok()
                .filter(|target| *target < block_count)
                .ok_or_else(|| invalid(VerificationCode::EdgeTarget))?;
            predecessors[target].push(block_index);
        }
    }
    let universe = (0..block_count).collect::<BTreeSet<_>>();
    let mut sets = vec![universe.clone(); block_count];
    sets[0] = BTreeSet::from([0]);
    let mut budget = Budget {
        limit: limits.path_work,
        used: 0,
    };
    let mut changed = true;
    while changed {
        changed = false;
        for block in 1..block_count {
            budget.charge()?;
            let mut incoming = predecessors[block].iter();
            let Some(first) = incoming.next() else {
                return Err(invalid(VerificationCode::Unreachable));
            };
            let mut next = sets[*first].clone();
            for predecessor in incoming {
                budget.charge()?;
                next = next.intersection(&sets[*predecessor]).copied().collect();
            }
            next.insert(block);
            if next != sets[block] {
                sets[block] = next;
                changed = true;
            }
        }
    }
    Ok(sets
        .into_iter()
        .map(|set| {
            set.into_iter()
                .map(|block| BlockId::new(u32::try_from(block).unwrap_or(u32::MAX)))
                .collect()
        })
        .collect())
}

fn checked_add(left: usize, right: usize, kind: SsaLimit) -> Result<usize, VerificationError> {
    left.checked_add(right)
        .ok_or(VerificationError::Incomplete(kind))
}

fn insert_definition(
    definitions: &mut BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
    result: &ResultDef,
    site: DefinitionSite,
    expected: &mut u32,
) -> Result<(), VerificationError> {
    if result.id.get() != *expected
        || definitions
            .insert(result.id, (result.clone(), site))
            .is_some()
    {
        return Err(invalid(VerificationCode::ValueDefinition));
    }
    *expected = expected
        .checked_add(1)
        .ok_or(VerificationError::Incomplete(SsaLimit::Values))?;
    Ok(())
}

fn verify_instruction(
    instruction: &Instruction,
    function: &Function,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
    checked_copy_update: bool,
) -> Result<(), VerificationError> {
    if instruction.operation.needs_subject() && instruction.semantic_subject.is_none() {
        return Err(invalid(VerificationCode::Subject));
    }
    if instruction.report_provenance.is_some() && instruction.semantic_subject.is_none() {
        return Err(invalid(VerificationCode::Provenance));
    }
    if instruction
        .semantic_subject
        .as_ref()
        .is_some_and(|subject| {
            subject.owner() != &function.subject
                || (!function.source_subjects.is_empty()
                    && function
                        .source_subjects
                        .binary_search_by_key(
                            &subject.structural_ordinal(),
                            NodeSubject::structural_ordinal,
                        )
                        .is_err())
        })
    {
        return Err(invalid(VerificationCode::Subject));
    }
    let result_types = instruction
        .results
        .iter()
        .map(|result| result.ty())
        .collect::<Vec<_>>();
    match instruction.operation() {
        Operation::Constant(constant)
            if constant.is_valid()
                && result_types.as_slice() == [&constant.ssa_type()].as_slice() => {}
        Operation::Copy { value } => {
            let source = definitions
                .get(value)
                .ok_or_else(|| invalid(VerificationCode::ValueDefinition))?;
            if result_types.as_slice() != [source.0.ty()].as_slice()
                || instruction.results[0].ownership != source.0.ownership
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::Move { value } => {
            let source = definitions
                .get(value)
                .ok_or_else(|| invalid(VerificationCode::ValueDefinition))?;
            if result_types.as_slice() != [source.0.ty()].as_slice()
                || instruction.results[0].ownership != source.0.ownership
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::Drop { value } => {
            if !definitions.contains_key(value) || !instruction.results.is_empty() {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::BeginAccess { root, .. } => {
            if !definitions.contains_key(root)
                || result_types.as_slice() != [&SsaType::AccessToken].as_slice()
                || instruction.results[0].ownership != Ownership::Affine
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::EndAccess { token } => {
            if definitions
                .get(token)
                .is_none_or(|definition| definition.0.ty() != &SsaType::AccessToken)
                || !instruction.results.is_empty()
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::CommitEntryInout { ordinal, value } => {
            let expected = usize::try_from(*ordinal).ok().and_then(|ordinal| {
                function
                    .signature
                    .parameters
                    .iter()
                    .zip(function.signature.parameter_modes.iter())
                    .filter(|(_, mode)| **mode == RuntimeParameterMode::Inout)
                    .nth(ordinal)
                    .map(|(ty, _)| ty)
            });
            if !instruction.results.is_empty()
                || expected.is_none_or(|expected| {
                    definitions
                        .get(value)
                        .is_none_or(|definition| definition.0.ty() != expected)
                })
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::Checked {
            operation,
            arguments,
            argument_modes,
            access_tokens,
            result_type,
            result_ownership,
        } => {
            if let CheckedOperation::IndirectCall { signature, effects } = operation
                && !valid_indirect_call(
                    signature,
                    arguments,
                    argument_modes,
                    result_type,
                    effects,
                    definitions,
                )
            {
                return Err(invalid(VerificationCode::Signature));
            }
            let legacy_call = matches!(operation, CheckedOperation::Call { .. })
                && argument_modes.is_empty()
                && access_tokens.is_empty()
                // A modern zero-argument call also has empty metadata. Its
                // declared result distinguishes the existing tuple contract.
                && result_types.first().is_some_and(|ty| matches!(ty, SsaType::Checked(_)));
            let expected = match operation {
                CheckedOperation::Call { .. } | CheckedOperation::IndirectCall { .. }
                    if !legacy_call =>
                {
                    SsaType::CheckedCall {
                        result: Box::new(result_type.clone()),
                        inout: arguments
                            .iter()
                            .zip(argument_modes.iter())
                            .filter(|(_, mode)| **mode == RuntimeParameterMode::Inout)
                            .filter_map(|(argument, _)| {
                                definitions
                                    .get(argument)
                                    .map(|definition| definition.0.ty().clone())
                            })
                            .collect(),
                    }
                }
                _ => SsaType::Checked(Box::new(result_type.clone())),
            };
            let metadata_valid = match operation {
                CheckedOperation::Call { .. } | CheckedOperation::IndirectCall { .. }
                    if !legacy_call =>
                {
                    call_metadata_matches_local(
                        arguments,
                        argument_modes,
                        access_tokens,
                        definitions,
                    )
                }
                _ => argument_modes.is_empty() && access_tokens.is_empty(),
            };
            if !metadata_valid
                || !valid_checked_operation(
                    operation,
                    arguments,
                    result_type,
                    definitions,
                    checked_copy_update,
                )
                || result_types.as_slice() != [&expected].as_slice()
                || instruction.results[0].ownership
                    != if *result_ownership == Ownership::Affine
                        || arguments
                            .iter()
                            .zip(argument_modes.iter())
                            .any(|(argument, mode)| {
                                *mode == RuntimeParameterMode::Inout
                                    && definitions.get(argument).is_some_and(|definition| {
                                        definition.0.ownership == Ownership::Affine
                                    })
                            })
                    {
                        Ownership::Affine
                    } else {
                        Ownership::Copy
                    }
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::Pure {
            operation,
            arguments,
            result_type,
        } => {
            if arguments
                .iter()
                .any(|argument| !definitions.contains_key(argument))
                || result_types.as_slice() != [result_type].as_slice()
                || !valid_pure_operation(operation, arguments, result_type, definitions)
                || (matches!(operation, PureOperation::PatternProject { .. })
                    && instruction
                        .results
                        .iter()
                        .any(|result| result.ownership == Ownership::Affine))
                || (matches!(operation, PureOperation::ArrayRepeat { .. })
                    && (instruction
                        .results
                        .iter()
                        .any(|result| result.ownership != Ownership::Copy)
                        || arguments.iter().any(|argument| {
                            definitions
                                .get(argument)
                                .is_some_and(|(result, _)| result.ownership != Ownership::Copy)
                        })))
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::UnpackPattern { value, paths } => {
            if definitions
                .get(value)
                .is_none_or(|(result, _)| !result.ty().is_language())
                || paths.len() != instruction.results.len()
                || instruction
                    .results
                    .iter()
                    .any(|result| !result.ty().is_language())
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::Allocate {
            operation,
            arguments,
            result_type,
        } => {
            if arguments
                .iter()
                .any(|argument| !definitions.contains_key(argument))
                || result_types.as_slice() != [result_type].as_slice()
                || !result_type.is_language()
            {
                return Err(invalid(VerificationCode::Operation));
            }
            if *operation == AllocationOperation::TextSlice {
                let operands = arguments
                    .iter()
                    .map(|argument| definitions[argument].0.ty());
                let result = matches!(result_type, SsaType::Language(CanonicalType::Nominal { arguments, .. })
                    if arguments.as_ref() == [TEXT]);
                if !result || !operands.eq(&[TEXT, USIZE, USIZE].map(SsaType::Language)) {
                    return Err(invalid(VerificationCode::Operation));
                }
            }
            if *operation == AllocationOperation::TextFromChar {
                let [argument] = arguments.as_ref() else {
                    return Err(invalid(VerificationCode::Operation));
                };
                if definitions[argument].0.ty()
                    != &SsaType::Language(CanonicalType::Primitive(PrimitiveType::Char))
                    || result_type
                        != &SsaType::Language(CanonicalType::Primitive(PrimitiveType::Text))
                {
                    return Err(invalid(VerificationCode::Operation));
                }
            }
        }
        Operation::Call {
            arguments,
            argument_modes,
            access_tokens,
            result_type,
            effects,
            ..
        }
        | Operation::IndirectCall {
            arguments,
            argument_modes,
            access_tokens,
            result_type,
            effects,
            ..
        } => {
            if let Operation::IndirectCall { signature, .. } = instruction.operation()
                && !valid_indirect_call(
                    signature,
                    arguments,
                    argument_modes,
                    result_type,
                    effects,
                    definitions,
                )
            {
                return Err(invalid(VerificationCode::Signature));
            }
            let expected_types = std::iter::once(result_type)
                .chain(
                    arguments
                        .iter()
                        .zip(argument_modes.iter())
                        .filter(|(_, mode)| **mode == RuntimeParameterMode::Inout)
                        .filter_map(|(argument, _)| {
                            definitions
                                .get(argument)
                                .map(|definition| definition.0.ty())
                        }),
                )
                .collect::<Vec<_>>();
            let expected_ownerships = arguments
                .iter()
                .zip(argument_modes.iter())
                .filter(|(_, mode)| **mode == RuntimeParameterMode::Inout)
                .filter_map(|(argument, _)| {
                    definitions
                        .get(argument)
                        .map(|definition| definition.0.ownership)
                })
                .collect::<Vec<_>>();
            if arguments
                .iter()
                .any(|argument| !definitions.contains_key(argument))
                || !call_metadata_matches_local(
                    arguments,
                    argument_modes,
                    access_tokens,
                    definitions,
                )
                || result_types != expected_types
                || instruction
                    .results
                    .iter()
                    .skip(1)
                    .map(ResultDef::ownership)
                    .ne(expected_ownerships)
                || !result_type.is_language()
                || !effects.windows(2).all(|pair| pair[0] < pair[1])
                || effects.contains(&Effect::Panic)
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::MakePanic { message, payload } => {
            if result_types.as_slice() != [&SsaType::PanicInfo].as_slice()
                || message.is_some_and(|value| {
                    definitions.get(&value).is_none_or(|definition| {
                        definition.0.ty()
                            != &SsaType::Language(CanonicalType::Primitive(PrimitiveType::Text))
                    })
                })
                || payload.is_some() == message.is_some()
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        Operation::HostCall {
            capability,
            operation,
            arguments,
            result_type,
            ..
        } => {
            if capability.is_empty()
                || operation.is_empty()
                || arguments
                    .iter()
                    .any(|argument| !definitions.contains_key(argument))
                || result_types.as_slice() != [result_type].as_slice()
            {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        _ => return Err(invalid(VerificationCode::Operation)),
    }
    Ok(())
}

fn valid_indirect_call(
    signature: &CanonicalType,
    arguments: &[ValueId],
    modes: &[RuntimeParameterMode],
    result_type: &SsaType,
    effects: &[Effect],
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
) -> bool {
    let CanonicalType::Function {
        parameters,
        result,
        effects: permitted,
    } = signature
    else {
        return false;
    };
    arguments.len() == parameters.len() + 1
        && modes.len() == arguments.len()
        && modes[0] == RuntimeParameterMode::Read
        && definitions
            .get(&arguments[0])
            .is_some_and(|(value, _)| value.ty() == &SsaType::Language(signature.clone()))
        && result_type == &SsaType::Language((**result).clone())
        && permitted.iter().all(|effect| effects.contains(effect))
        && parameters
            .iter()
            .zip(arguments.iter().skip(1))
            .zip(modes.iter().skip(1))
            .all(|((parameter, argument), mode)| {
                let expected_mode = match parameter.mode {
                    anvl_type::ParameterMode::Read => RuntimeParameterMode::Read,
                    anvl_type::ParameterMode::Write => RuntimeParameterMode::Inout,
                    anvl_type::ParameterMode::Take => RuntimeParameterMode::Take,
                };
                *mode == expected_mode
                    && definitions.get(argument).is_some_and(|(value, _)| {
                        value.ty() == &SsaType::Language(parameter.ty.clone())
                    })
            })
}

fn call_metadata_matches_local(
    arguments: &[ValueId],
    modes: &[RuntimeParameterMode],
    access_tokens: &[Option<ValueId>],
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
) -> bool {
    arguments.len() == modes.len()
        && arguments.len() == access_tokens.len()
        && access_tokens
            .iter()
            .zip(modes)
            .all(|(token, mode)| match mode {
                RuntimeParameterMode::Inout => token.is_some_and(|token| {
                    definitions
                        .get(&token)
                        .is_some_and(|definition| definition.0.ty() == &SsaType::AccessToken)
                }),
                RuntimeParameterMode::Read | RuntimeParameterMode::Take => token.is_none(),
            })
}

// Structural verification has no selected target or authenticated nominal
// context. Reject the known non-Copy families here; link/admission supplies the
// bounded nominal proof and target check before execution.
fn verify_repeat_copy_structure(
    ty: &CanonicalType,
    budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<(), VerificationError> {
    let mut pending = vec![(ty, 1_usize, 0_usize)];
    while let Some((ty, depth, next)) = pending.last_mut() {
        if *next == 0 {
            budget
                .charge(*depth, false)
                .map_err(|_| VerificationError::Incomplete(SsaLimit::PathWork))?;
            if matches!(
                ty,
                CanonicalType::Primitive(PrimitiveType::Text)
                    | CanonicalType::Function { .. }
                    | CanonicalType::Parameter { .. }
            ) {
                return Err(invalid(VerificationCode::Operation));
            }
        }
        let child = match ty {
            CanonicalType::Array { element, .. } => (*next == 0).then_some(element.as_ref()),
            CanonicalType::Tuple(elements) => elements.get(*next),
            _ => None,
        };
        if let Some(child) = child {
            let child_depth = *depth + 1;
            *next += 1;
            pending.push((child, child_depth, 0));
        } else {
            pending.pop();
        }
    }
    Ok(())
}

fn valid_pure_operation(
    operation: &PureOperation,
    arguments: &[ValueId],
    result_type: &SsaType,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
) -> bool {
    let types = arguments
        .iter()
        .map(|argument| {
            definitions
                .get(argument)
                .map(|definition| definition.0.ty())
        })
        .collect::<Option<Vec<_>>>();
    let Some(types) = types else {
        return false;
    };
    match operation {
        PureOperation::FunctionView { signature } => {
            matches!(types.as_slice(), [SsaType::Language(actual)] if anvl_runtime::function_signatures_compatible(actual, signature))
                && result_type == &SsaType::Language(signature.clone())
        }
        PureOperation::Binary(operator) => {
            if types.len() != 2 || types[0] != types[1] {
                return false;
            }
            let bool_type = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
            match operator {
                BinaryOperator::Equal | BinaryOperator::NotEqual => {
                    types[0].is_language() && result_type == &bool_type
                }
                BinaryOperator::Less
                | BinaryOperator::LessEqual
                | BinaryOperator::Greater
                | BinaryOperator::GreaterEqual => {
                    is_ordered_primitive(types[0]) && result_type == &bool_type
                }
                BinaryOperator::BitAnd | BinaryOperator::BitOr | BinaryOperator::BitXor => {
                    is_integer_type(types[0]) && result_type == types[0]
                }
                BinaryOperator::Add
                | BinaryOperator::Subtract
                | BinaryOperator::Multiply
                | BinaryOperator::Divide
                | BinaryOperator::Remainder => is_float_type(types[0]) && result_type == types[0],
                BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight => false,
            }
        }
        PureOperation::Convert(conversion) => {
            !conversion.can_fail()
                && types.len() == 1
                && matches!((types[0], result_type), (SsaType::Language(source), SsaType::Language(result)) if conversion.matches_types(source, result))
        }
        PureOperation::Unary(UnaryOperator::LogicalNot) => {
            types.as_slice()
                == [&SsaType::Language(CanonicalType::Primitive(
                    PrimitiveType::Bool,
                ))]
                && result_type == types[0]
        }
        PureOperation::Unary(UnaryOperator::BitwiseNot) | PureOperation::Next => {
            types.len() == 1 && is_integer_type(types[0]) && result_type == types[0]
        }
        PureOperation::Unary(UnaryOperator::Negate) => {
            types.len() == 1 && is_float_type(types[0]) && result_type == types[0]
        }
        PureOperation::Tuple => match result_type {
            SsaType::Language(CanonicalType::Tuple(elements)) => {
                elements.len() == types.len()
                    && elements
                        .iter()
                        .zip(types)
                        .all(|(element, actual)| actual == &SsaType::Language(element.clone()))
            }
            _ => false,
        },
        PureOperation::Array => match result_type {
            SsaType::Language(CanonicalType::Array { element, length }) => {
                usize::try_from(*length) == Ok(types.len())
                    && types
                        .iter()
                        .all(|actual| *actual == &SsaType::Language((**element).clone()))
            }
            _ => false,
        },
        PureOperation::ArrayRepeat { length } => match result_type {
            SsaType::Language(CanonicalType::Array {
                element,
                length: result_length,
            }) => {
                length == result_length
                    && matches!(types.as_slice(), [SsaType::Language(seed)] if seed == element.as_ref())
            }
            _ => false,
        },
        PureOperation::ArraySnapshot => {
            types.len() == 1
                && types[0] == result_type
                && matches!(result_type, SsaType::Language(CanonicalType::Array { .. }))
                && arguments.iter().all(|id| {
                    definitions
                        .get(id)
                        .is_some_and(|(value, _)| value.ownership == Ownership::Copy)
                })
        }
        PureOperation::ConstructRecord { field_ordinals, .. } => {
            field_ordinals.len() == arguments.len()
                && field_ordinals.windows(2).all(|pair| pair[0] != pair[1])
                && result_type.is_language()
        }
        PureOperation::ProjectField { .. } => types.len() == 1 && result_type.is_language(),
        PureOperation::ConstructVariant { .. } => types.len() <= 1 && result_type.is_language(),
        PureOperation::PatternTest { .. } => {
            types.len() == 1
                && result_type == &SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool))
        }
        PureOperation::Unbox | PureOperation::Contents => {
            types.len() == 1
                && matches!(types[0], SsaType::Language(CanonicalType::Nominal { arguments, .. }) if arguments.len() == 1 && result_type == &SsaType::Language(arguments[0].clone()))
        }
        PureOperation::PatternProject { .. } => types.len() == 1 && result_type.is_language(),
        PureOperation::PatternBorrow { .. } => {
            types.len() == 2
                && types[0].is_language()
                && types[1] == &SsaType::AccessToken
                && result_type.is_language()
        }
        PureOperation::MatchFailure => types.is_empty() && result_type.is_language(),
        PureOperation::TextQuery { operation, .. } => {
            let text = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Text));
            let usize_type = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Usize));
            match operation {
                anvl_runtime::TextQuery::ByteLen | anvl_runtime::TextQuery::ScalarCount => {
                    types.as_slice() == [&text] && result_type == &usize_type
                }
                anvl_runtime::TextQuery::ScalarAt { .. } => {
                    types.as_slice() == [&text, &usize_type]
                        && matches!(result_type, SsaType::Language(CanonicalType::Nominal { arguments, .. }) if arguments.as_ref() == [CanonicalType::Primitive(PrimitiveType::Char)])
                }
            }
        }
    }
}

fn valid_checked_operation(
    operation: &CheckedOperation,
    arguments: &[ValueId],
    result_type: &SsaType,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
    checked_copy_update: bool,
) -> bool {
    let types = arguments
        .iter()
        .map(|argument| {
            definitions
                .get(argument)
                .map(|definition| definition.0.ty())
        })
        .collect::<Option<Vec<_>>>();
    let Some(types) = types else {
        return false;
    };
    match operation {
        CheckedOperation::Binary(operator) => {
            if types.len() != 2 {
                return false;
            }
            if matches!(
                operator,
                BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight
            ) {
                return is_integer_type(types[0])
                    && is_integer_type(types[1])
                    && result_type == types[0];
            }
            let can_panic = matches!(
                operator,
                BinaryOperator::Add
                    | BinaryOperator::Subtract
                    | BinaryOperator::Multiply
                    | BinaryOperator::Divide
                    | BinaryOperator::Remainder
            );
            can_panic
                && types[0] == types[1]
                && is_integer_type(types[0])
                && result_type == types[0]
        }
        CheckedOperation::Bounds => {
            types.len() == 2 && is_integer_type(types[1]) && result_type.is_language()
        }
        CheckedOperation::ArrayUpdate => {
            matches!(types.as_slice(), [SsaType::Language(CanonicalType::Array { element, .. }), index, replacement]
                if **index == SsaType::Language(CanonicalType::Primitive(PrimitiveType::Usize))
                && (index_update_copy_element(element) || checked_copy_update)
                && **replacement == SsaType::Language((**element).clone())
                && result_type == types[0])
                && arguments.iter().all(|argument| {
                    definitions
                        .get(argument)
                        .is_some_and(|(value, _)| value.ownership == Ownership::Copy)
                })
        }
        CheckedOperation::Convert(conversion) => {
            conversion.can_fail()
                && types.len() == 1
                && matches!((types[0], result_type), (SsaType::Language(source), SsaType::Language(result)) if conversion.matches_types(source, result))
        }
        CheckedOperation::Unary(UnaryOperator::Negate) => {
            types.len() == 1 && is_integer_type(types[0]) && result_type == types[0]
        }
        CheckedOperation::PlaceBounds { path } | CheckedOperation::PlaceUpdate { path } => {
            let update = matches!(operation, CheckedOperation::PlaceUpdate { .. });
            let count = path
                .iter()
                .filter(|step| matches!(step, ProjectionKind::Index))
                .count();
            !path.is_empty()
                && types.len() == 1 + count + usize::from(update)
                && types[0].is_language()
                && types[1..1 + count].iter().all(|ty| {
                    **ty == SsaType::Language(CanonicalType::Primitive(PrimitiveType::Usize))
                })
                && (path
                    .iter()
                    .any(|step| matches!(step, ProjectionKind::Field(_)))
                    && checked_copy_update
                    || matches!(types[0], SsaType::Language(root) if array_projection_type(root, path).is_some_and(|leaf| !update || **types.last().unwrap() == SsaType::Language(leaf.clone()))))
                && if update {
                    result_type == types[0] && checked_copy_update
                } else {
                    result_type == &SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit))
                }
        }
        CheckedOperation::Unary(_) => false,
        CheckedOperation::Assert | CheckedOperation::Contract { .. } => {
            types.as_slice()
                == [&SsaType::Language(CanonicalType::Primitive(
                    PrimitiveType::Bool,
                ))]
                && result_type == &SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit))
        }
        CheckedOperation::Call { effects, .. } | CheckedOperation::IndirectCall { effects, .. } => {
            result_type.is_language()
                && effects.contains(&Effect::Panic)
                && effects.windows(2).all(|pair| pair[0] < pair[1])
        }
    }
}

fn array_projection_type<'a>(
    mut ty: &'a CanonicalType,
    path: &[ProjectionKind],
) -> Option<&'a CanonicalType> {
    for step in path {
        let (ProjectionKind::Index, CanonicalType::Array { element, .. }) = (step, ty) else {
            return None;
        };
        ty = element;
    }
    Some(ty)
}

fn projection_type(
    root: &CanonicalType,
    path: &[ProjectionKind],
    context: Option<&anvl_semantic::CheckedNominalContext>,
    budget: &mut anvl_semantic::AdmissionBudget,
) -> Result<CanonicalType, anvl_semantic::AdmissionError> {
    use anvl_semantic::AdmissionError;
    let mut ty = root.clone();
    for step in path {
        budget.charge(1, false)?;
        ty = match (step, ty) {
            (ProjectionKind::Index, CanonicalType::Array { element, .. }) => *element,
            (ProjectionKind::Field(ordinal), CanonicalType::Nominal { symbol, arguments }) => {
                let context = context.ok_or(AdmissionError::TypeMismatch)?;
                let declaration = context
                    .declaration(&symbol)
                    .ok_or(AdmissionError::TypeMismatch)?;
                let anvl_type::CheckedDeclarationShape::Record(fields) = declaration.shape() else {
                    return Err(AdmissionError::TypeMismatch);
                };
                let template = &fields
                    .get(usize::try_from(*ordinal).map_err(|_| AdmissionError::TypeMismatch)?)
                    .ok_or(AdmissionError::TypeMismatch)?
                    .1;
                context.instantiate_closed_type(
                    template,
                    &arguments,
                    context.target_pointer_width(),
                    budget,
                )?
            }
            _ => return Err(AdmissionError::TypeMismatch),
        };
    }
    Ok(ty)
}

fn verify_local_order(
    value: ValueId,
    block: usize,
    use_position: usize,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
) -> Result<(), VerificationError> {
    let site = definitions
        .get(&value)
        .map(|entry| entry.1)
        .ok_or_else(|| invalid(VerificationCode::ValueDefinition))?;
    if site.block == block
        && site
            .instruction
            .is_some_and(|position| position >= use_position)
    {
        Err(invalid(VerificationCode::Order))
    } else {
        Ok(())
    }
}

fn edge_argument_id(argument: &EdgeArgument) -> ValueId {
    match argument {
        EdgeArgument::Value(value)
        | EdgeArgument::CheckedSuccess(value)
        | EdgeArgument::CheckedPanic(value) => *value,
        EdgeArgument::CheckedSuccessAt { outcome, .. }
        | EdgeArgument::CheckedPanicAt { outcome, .. } => *outcome,
    }
}

fn edge_argument_type(
    argument: &EdgeArgument,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
) -> Result<(ValueId, SsaType), VerificationError> {
    let id = edge_argument_id(argument);
    let source = definitions
        .get(&id)
        .ok_or_else(|| invalid(VerificationCode::ValueDefinition))?;
    let ty = match argument {
        EdgeArgument::Value(_) => source.0.ty().clone(),
        EdgeArgument::CheckedSuccess(_) => match source.0.ty() {
            SsaType::Checked(inner) => (**inner).clone(),
            _ => return Err(invalid(VerificationCode::EdgeType)),
        },
        EdgeArgument::CheckedPanic(_) => match source.0.ty() {
            SsaType::Checked(_) => SsaType::PanicInfo,
            _ => return Err(invalid(VerificationCode::EdgeType)),
        },
        EdgeArgument::CheckedSuccessAt { index, .. } => match source.0.ty() {
            SsaType::CheckedCall { result, inout } if *index == 0 => (**result).clone(),
            SsaType::CheckedCall { inout, .. } => usize::try_from(index - 1)
                .ok()
                .and_then(|index| inout.get(index))
                .cloned()
                .ok_or_else(|| invalid(VerificationCode::EdgeType))?,
            _ => return Err(invalid(VerificationCode::EdgeType)),
        },
        EdgeArgument::CheckedPanicAt { index, .. } => match source.0.ty() {
            SsaType::CheckedCall { .. } if *index == 0 => SsaType::PanicInfo,
            SsaType::CheckedCall { inout, .. } => usize::try_from(index - 1)
                .ok()
                .and_then(|index| inout.get(index))
                .cloned()
                .ok_or_else(|| invalid(VerificationCode::EdgeType))?,
            _ => return Err(invalid(VerificationCode::EdgeType)),
        },
    };
    Ok((id, ty))
}

fn verify_terminator_types(
    block: &Block,
    signature: &FunctionSignature,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
) -> Result<(), VerificationError> {
    let type_of = |value: &ValueId| {
        definitions
            .get(value)
            .map(|entry| entry.0.ty())
            .ok_or_else(|| invalid(VerificationCode::ValueDefinition))
    };
    let inout_types = signature
        .parameters
        .iter()
        .zip(signature.parameter_modes.iter())
        .zip(signature.parameter_ownerships.iter())
        .filter(|((_, mode), _)| **mode == RuntimeParameterMode::Inout)
        .map(|((ty, _), ownership)| (ty, *ownership))
        .collect::<Vec<_>>();
    let matches_inout = |values: &[ValueId], empty: &[u32]| -> Result<bool, VerificationError> {
        // Taking a copied value leaves it in place, so only an owned one is ever empty.
        if values.len() + empty.len() != inout_types.len()
            || !empty.windows(2).all(|pair| pair[0] < pair[1])
            || !empty.iter().all(|ordinal| {
                let lent = inout_types.get(*ordinal as usize);
                lent.is_some_and(|(_, ownership)| *ownership == Ownership::Affine)
            })
        {
            return Ok(false);
        }
        let expected = inout_types.iter().enumerate();
        let expected = expected.filter(|(ordinal, _)| !empty.contains(&(*ordinal as u32)));
        for (value, (_, (expected, _))) in values.iter().zip(expected) {
            if type_of(value)? != *expected {
                return Ok(false);
            }
        }
        Ok(true)
    };
    match &block.terminator {
        Terminator::Return(value)
            if inout_types.is_empty() && type_of(value)? == &signature.result =>
        {
            Ok(())
        }
        Terminator::ReturnWithInout { result, inout }
            if type_of(result)? == &signature.result && matches_inout(inout, &[])? =>
        {
            Ok(())
        }
        Terminator::Branch { condition, .. }
            if type_of(condition)?
                == &SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool)) =>
        {
            Ok(())
        }
        Terminator::Switch {
            scrutinee, cases, ..
        } if is_integer_type(type_of(scrutinee)?)
            && cases.windows(2).all(|pair| pair[0].value < pair[1].value) =>
        {
            Ok(())
        }
        Terminator::CheckedSwitch {
            outcome,
            success,
            panic,
        } => {
            let fields = match type_of(outcome)? {
                SsaType::Checked(_) => 1,
                SsaType::CheckedCall { inout, .. } => inout
                    .len()
                    .checked_add(1)
                    .ok_or(VerificationError::Incomplete(SsaLimit::EdgeArguments))?,
                _ => return Err(invalid(VerificationCode::CheckedControl)),
            };
            for edge in [success, panic] {
                let mut projected = BTreeSet::new();
                for argument in &edge.arguments {
                    let index = match argument {
                        EdgeArgument::CheckedSuccess(value) | EdgeArgument::CheckedPanic(value)
                            if value == outcome =>
                        {
                            Some(0)
                        }
                        EdgeArgument::CheckedSuccessAt {
                            outcome: value,
                            index,
                        }
                        | EdgeArgument::CheckedPanicAt {
                            outcome: value,
                            index,
                        } if value == outcome => Some(*index),
                        _ => None,
                    };
                    if let Some(index) = index
                        && !projected.insert(index)
                    {
                        return Err(invalid(VerificationCode::Ownership));
                    }
                }
                // Index range and edge polarity were checked in the edge pass.
                // A complete product includes result/PanicInfo and every inout
                // value, even when a Copy field will be discarded downstream.
                if projected.len() != fields {
                    return Err(invalid(VerificationCode::CheckedControl));
                }
            }
            Ok(())
        }
        Terminator::Panic(value)
            if inout_types.is_empty() && type_of(value)? == &SsaType::PanicInfo =>
        {
            Ok(())
        }
        Terminator::PanicWithInout { info, inout, empty }
            if type_of(info)? == &SsaType::PanicInfo && matches_inout(inout, empty)? =>
        {
            Ok(())
        }
        Terminator::Jump(_) => Ok(()),
        _ => Err(invalid(VerificationCode::Signature)),
    }
}

fn access_token_origins(
    function: &Function,
    budget: &mut Budget,
) -> Result<BTreeMap<ValueId, BTreeSet<(ValueId, AccessMode)>>, VerificationError> {
    let mut origins = BTreeMap::<ValueId, BTreeSet<(ValueId, AccessMode)>>::new();
    let mut transfers = BTreeMap::<ValueId, Vec<ValueId>>::new();
    let mut pending = Vec::new();
    for block in &function.blocks {
        budget.charge()?;
        for instruction in &block.instructions {
            budget.charge()?;
            if let Operation::BeginAccess { root, mode } = *instruction.operation {
                let token = instruction.results[0].id;
                origins.entry(token).or_default().insert((root, mode));
                pending.push((token, root, mode));
            }
        }
        for edge in block.terminator.edges() {
            for (argument, parameter) in edge.arguments.iter().zip(
                function.blocks[edge.target.get() as usize]
                    .parameters
                    .iter(),
            ) {
                budget.charge()?;
                if parameter.ty() == &SsaType::AccessToken {
                    let EdgeArgument::Value(token) = argument else {
                        return Err(invalid(VerificationCode::Access));
                    };
                    transfers.entry(*token).or_default().push(parameter.id);
                }
            }
        }
    }
    // Each new origin propagates once per transfer edge, including loops/joins.
    while let Some((token, root, mode)) = pending.pop() {
        if let Some(targets) = transfers.get(&token) {
            for target in targets {
                budget.charge()?;
                if origins.entry(*target).or_default().insert((root, mode)) {
                    pending.push((*target, root, mode));
                }
            }
        }
    }
    Ok(origins)
}

type AccessOrigins = BTreeMap<ValueId, BTreeSet<(ValueId, AccessMode)>>;

fn pattern_borrow_origins(
    function: &Function,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
    access: &AccessOrigins,
    budget: &mut Budget,
) -> Result<AccessOrigins, VerificationError> {
    if !function
        .blocks
        .iter()
        .flat_map(|block| &block.instructions)
        .any(|instruction| {
            matches!(
                *instruction.operation,
                Operation::Pure {
                    operation: PureOperation::PatternBorrow { .. },
                    ..
                }
            )
        })
    {
        return Ok(BTreeMap::new());
    }
    let mut origins = AccessOrigins::new();
    let mut transfers = BTreeMap::<ValueId, Vec<ValueId>>::new();
    let mut pending = Vec::new();
    for block in &function.blocks {
        budget.charge()?;
        for instruction in &block.instructions {
            budget.charge()?;
            if let Operation::Pure {
                operation: PureOperation::PatternBorrow { .. },
                arguments,
                ..
            } = instruction.operation()
            {
                let facts = access
                    .get(&arguments[1])
                    .ok_or_else(|| invalid(VerificationCode::Access))?;
                if facts.is_empty()
                    || facts
                        .iter()
                        .any(|(root, mode)| *root != arguments[0] || *mode != AccessMode::Read)
                {
                    return Err(invalid(VerificationCode::Access));
                }
                for result in &instruction.results {
                    if result.ownership == Ownership::Affine {
                        for (root, mode) in facts {
                            origins.entry(result.id).or_default().insert((*root, *mode));
                            pending.push((result.id, *root, *mode));
                        }
                    }
                }
            }
            if let Operation::Pure {
                operation:
                    PureOperation::ProjectField { .. }
                    | PureOperation::Contents
                    | PureOperation::PatternProject { .. }
                    | PureOperation::FunctionView { .. },
                arguments,
                ..
            }
            | Operation::Checked {
                operation: CheckedOperation::Bounds,
                arguments,
                ..
            } = instruction.operation()
            {
                for result in &instruction.results {
                    if result.ownership == Ownership::Affine {
                        transfers.entry(arguments[0]).or_default().push(result.id);
                    }
                }
            }
        }
        for edge in block.terminator.edges() {
            for (argument, parameter) in edge
                .arguments
                .iter()
                .zip(&function.blocks[edge.target.get() as usize].parameters)
            {
                budget.charge()?;
                if parameter.ownership == Ownership::Affine
                    && definitions.contains_key(&edge_argument_id(argument))
                {
                    transfers
                        .entry(edge_argument_id(argument))
                        .or_default()
                        .push(parameter.id);
                }
            }
        }
    }
    while let Some((value, root, mode)) = pending.pop() {
        if let Some(targets) = transfers.get(&value) {
            for target in targets {
                budget.charge()?;
                if origins.entry(*target).or_default().insert((root, mode)) {
                    pending.push((*target, root, mode));
                }
            }
        }
    }
    Ok(origins)
}

type ViewOwners = BTreeMap<ValueId, BTreeSet<Option<ValueId>>>;

/// Find the owned values that are only views, and what each one points into.
/// Native code reads a field or a `read` parameter in place, so the owner must
/// outlive the view. `None` stands for a value that the caller owns.
fn view_owners(
    function: &Function,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
    budget: &mut Budget,
) -> Result<ViewOwners, VerificationError> {
    let mut fields = BTreeMap::<ValueId, Vec<ValueId>>::new();
    let mut views = Vec::new();
    let parameters = function.blocks[0].parameters.iter();
    for (parameter, mode) in parameters.zip(function.signature.parameter_modes()) {
        if parameter.ownership == Ownership::Affine && *mode == RuntimeParameterMode::Read {
            views.push(parameter.id);
        }
    }
    let parameters = views.clone();
    let mut edges = Vec::<BTreeMap<ValueId, Vec<ValueId>>>::new();
    let mut passed = BTreeMap::<ValueId, Vec<usize>>::new();
    for block in &function.blocks {
        for instruction in &block.instructions {
            budget.charge()?;
            if let Operation::Pure {
                operation: PureOperation::ProjectField { .. } | PureOperation::Contents,
                arguments,
                ..
            } = instruction.operation()
                && instruction.results[0].ownership == Ownership::Affine
            {
                let field = instruction.results[0].id;
                fields.entry(arguments[0]).or_default().push(field);
                views.push(field);
            }
        }
    }
    if views.is_empty() {
        return Ok(ViewOwners::new());
    }
    for block in &function.blocks {
        for edge in block.terminator.edges() {
            let targets = &function.blocks[edge.target.get() as usize].parameters;
            let mut renamed = BTreeMap::<ValueId, Vec<ValueId>>::new();
            for (argument, parameter) in edge.arguments.iter().zip(targets) {
                budget.charge()?;
                let argument = edge_argument_id(argument);
                if parameter.ownership == Ownership::Affine && definitions.contains_key(&argument) {
                    renamed.entry(argument).or_default().push(parameter.id);
                    passed.entry(argument).or_default().push(edges.len());
                }
            }
            edges.push(renamed);
        }
    }

    // First find every view, so that a field of a view points at its owner.
    let mut found = views.iter().copied().collect::<BTreeSet<_>>();
    while let Some(view) = views.pop() {
        for edge in passed.get(&view).into_iter().flatten() {
            for parameter in &edges[*edge][&view] {
                budget.charge()?;
                if found.insert(*parameter) {
                    views.push(*parameter);
                }
            }
        }
    }
    let mut owners = ViewOwners::new();
    let mut pending = parameters
        .into_iter()
        .map(|view| (view, None))
        .collect::<Vec<_>>();
    for (base, fields) in &fields {
        if !found.contains(base) {
            pending.extend(fields.iter().map(|field| (*field, Some(*base))));
        }
    }
    while let Some((view, owner)) = pending.pop() {
        budget.charge()?;
        if !owners.entry(view).or_default().insert(owner) {
            continue;
        }
        pending.extend(
            fields
                .get(&view)
                .into_iter()
                .flatten()
                .map(|field| (*field, owner)),
        );
        for edge in passed.get(&view).into_iter().flatten() {
            let edge = &edges[*edge];
            let renamed = match owner {
                None => vec![None],
                Some(owner) => edge
                    .get(&owner)
                    .ok_or_else(|| invalid(VerificationCode::Access))?
                    .iter()
                    .map(|owner| Some(*owner))
                    .collect(),
            };
            for parameter in &edge[&view] {
                for owner in &renamed {
                    budget.charge()?;
                    pending.push((*parameter, *owner));
                }
            }
        }
    }
    Ok(owners)
}

fn verify_ownership_and_access(
    function: &Function,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
    budget: &mut Budget,
) -> Result<(), VerificationError> {
    let origins = if definitions
        .values()
        .any(|(value, _)| value.ty() == &SsaType::AccessToken)
    {
        access_token_origins(function, budget)?
    } else {
        BTreeMap::new()
    };
    let borrowed = pattern_borrow_origins(function, definitions, &origins, budget)?;
    let views = view_owners(function, definitions, budget)?;
    let mut viewed = BTreeMap::<ValueId, Vec<ValueId>>::new();
    for (view, owners) in &views {
        for owner in owners.iter().flatten() {
            budget.charge()?;
            viewed.entry(*owner).or_default().push(*view);
        }
    }
    // Moving or dropping a value ends every view into it.
    let still_viewed = |value: &ValueId, live: &BTreeSet<ValueId>, budget: &mut Budget| {
        for view in viewed.get(value).into_iter().flatten() {
            budget.charge()?;
            if live.contains(view) {
                return Err(invalid(VerificationCode::Access));
            }
        }
        Ok(())
    };
    for (block_index, block) in function.blocks.iter().enumerate() {
        let mut live = BTreeSet::new();
        let mut access_tokens = BTreeMap::<ValueId, BTreeSet<(ValueId, AccessMode)>>::new();
        for parameter in &block.parameters {
            if parameter.ownership == Ownership::Affine {
                live.insert(parameter.id);
            }
            if parameter.ty() == &SsaType::AccessToken {
                let facts = origins
                    .get(&parameter.id)
                    .ok_or_else(|| invalid(VerificationCode::Access))?;
                for _ in facts {
                    budget.charge()?;
                }
                access_tokens.insert(parameter.id, facts.clone());
            }
        }
        for instruction in &block.instructions {
            for operand in instruction.operation.operands() {
                if !matches!(*instruction.operation, Operation::Drop { .. })
                    && let Some(roots) = borrowed.get(&operand)
                {
                    for root in roots {
                        budget.charge()?;
                        if !access_tokens.values().any(|active| active.contains(root)) {
                            return Err(invalid(VerificationCode::Access));
                        }
                    }
                }
                if definitions
                    .get(&operand)
                    .is_some_and(|definition| definition.0.ownership == Ownership::Affine)
                    && !live.contains(&operand)
                {
                    return Err(invalid(VerificationCode::Ownership));
                }
            }
            match instruction.operation() {
                Operation::Copy { value }
                    if definitions
                        .get(value)
                        .is_some_and(|definition| definition.0.ownership == Ownership::Affine) =>
                {
                    return Err(invalid(VerificationCode::Ownership));
                }
                Operation::Move { value }
                | Operation::Drop { value }
                | Operation::UnpackPattern { value, .. } => {
                    if access_tokens
                        .values()
                        .any(|active| active.iter().any(|(root, _)| root == value))
                    {
                        return Err(invalid(VerificationCode::Access));
                    }
                    if !matches!(*instruction.operation, Operation::Drop { .. })
                        && (borrowed.contains_key(value) || views.contains_key(value))
                    {
                        return Err(invalid(VerificationCode::Access));
                    }
                    still_viewed(value, &live, budget)?;
                    if definitions.get(value).is_some_and(|definition| {
                        definition.1.block == block_index
                            && definition.0.ownership == Ownership::Affine
                    }) && !live.remove(value)
                    {
                        return Err(invalid(VerificationCode::Ownership));
                    }
                }
                Operation::BeginAccess { root, mode } => {
                    for facts in access_tokens.values() {
                        for (active_root, active_mode) in facts {
                            budget.charge()?;
                            if active_root == root
                                && (*mode == AccessMode::Inout || *active_mode == AccessMode::Inout)
                            {
                                return Err(invalid(VerificationCode::Access));
                            }
                        }
                    }
                    let token = instruction
                        .results
                        .first()
                        .map(ResultDef::id)
                        .ok_or_else(|| invalid(VerificationCode::Operation))?;
                    budget.charge()?;
                    access_tokens.insert(token, BTreeSet::from([(*root, *mode)]));
                }
                Operation::EndAccess { token } => {
                    if access_tokens.remove(token).is_none() {
                        return Err(invalid(VerificationCode::Access));
                    }
                    live.remove(token);
                }
                Operation::Allocate {
                    operation: AllocationOperation::Box | AllocationOperation::TryBox,
                    arguments,
                    ..
                }
                | Operation::Pure {
                    operation:
                        PureOperation::Unbox
                        | PureOperation::Tuple
                        | PureOperation::Array
                        | PureOperation::ConstructRecord { .. }
                        | PureOperation::ConstructVariant { .. },
                    arguments,
                    ..
                } => {
                    for argument in arguments {
                        if borrowed.contains_key(argument) || views.contains_key(argument) {
                            return Err(invalid(VerificationCode::Access));
                        }
                        still_viewed(argument, &live, budget)?;
                        if definitions
                            .get(argument)
                            .is_some_and(|definition| definition.0.ownership == Ownership::Affine)
                            && !live.remove(argument)
                        {
                            return Err(invalid(VerificationCode::Ownership));
                        }
                    }
                }
                Operation::Call {
                    arguments,
                    argument_modes,
                    ..
                }
                | Operation::IndirectCall {
                    arguments,
                    argument_modes,
                    ..
                }
                | Operation::Checked {
                    arguments,
                    argument_modes,
                    ..
                } => {
                    let read = arguments
                        .iter()
                        .zip(argument_modes.iter())
                        .filter(|(_, mode)| **mode == RuntimeParameterMode::Read)
                        .map(|(argument, _)| *argument)
                        .collect::<BTreeSet<_>>();
                    for argument in arguments
                        .iter()
                        .zip(argument_modes.iter())
                        .filter(|(_, mode)| **mode != RuntimeParameterMode::Read)
                        .map(|(argument, _)| argument)
                    {
                        // A call cannot read a value that it also takes or changes.
                        if live.contains(argument) && read.contains(argument) {
                            return Err(invalid(VerificationCode::Access));
                        }
                        if borrowed.contains_key(argument) || views.contains_key(argument) {
                            return Err(invalid(VerificationCode::Access));
                        }
                        still_viewed(argument, &live, budget)?;
                        if definitions.get(argument).is_some_and(|definition| {
                            definition.1.block == block_index
                                && definition.0.ownership == Ownership::Affine
                        }) && !live.remove(argument)
                        {
                            return Err(invalid(VerificationCode::Ownership));
                        }
                    }
                }
                _ => {}
            }
            // MakePanic reads text into an owned payload; no access escapes.
            if matches!(
                *instruction.operation,
                Operation::CommitEntryInout { .. } | Operation::HostCall { .. }
            ) && instruction
                .operation
                .operands()
                .iter()
                .any(|value| borrowed.contains_key(value))
            {
                return Err(invalid(VerificationCode::Access));
            }
            if let Operation::CommitEntryInout { value, .. } = instruction.operation()
                && views.contains_key(value)
            {
                return Err(invalid(VerificationCode::Access));
            }
            for result in &instruction.results {
                if result.ownership == Ownership::Affine {
                    live.insert(result.id);
                }
            }
            if let Operation::EndAccess { token } = *instruction.operation {
                live.remove(&token);
            }
        }
        let transfers = |edge: &Edge| {
            edge.arguments
                .iter()
                .map(edge_argument_id)
                .collect::<BTreeSet<_>>()
        };
        for edge in block.terminator.edges() {
            let mut affine = BTreeMap::<ValueId, BTreeSet<Option<u32>>>::new();
            for argument in &edge.arguments {
                let value = edge_argument_id(argument);
                if definitions
                    .get(&value)
                    .is_some_and(|definition| definition.0.ownership == Ownership::Affine)
                {
                    if !live.contains(&value) {
                        return Err(invalid(VerificationCode::Ownership));
                    }
                    let projection = match argument {
                        EdgeArgument::Value(_) => None,
                        EdgeArgument::CheckedSuccess(_) | EdgeArgument::CheckedPanic(_) => Some(0),
                        EdgeArgument::CheckedSuccessAt { index, .. }
                        | EdgeArgument::CheckedPanicAt { index, .. } => Some(*index),
                    };
                    let parts = affine.entry(value).or_default();
                    // Decomposing a checked outcome transfers distinct fields,
                    // not multiple copies of the entire affine outcome.
                    if parts.contains(&None)
                        || (projection.is_none() && !parts.is_empty())
                        || !parts.insert(projection)
                    {
                        return Err(invalid(VerificationCode::Ownership));
                    }
                }
            }
        }
        if matches!(
            block.terminator,
            Terminator::Return(_)
                | Terminator::ReturnWithInout { .. }
                | Terminator::Panic(_)
                | Terminator::PanicWithInout { .. }
        ) {
            let mut transferred = BTreeSet::new();
            for value in block.terminator.direct_operands() {
                if borrowed.contains_key(&value) || views.contains_key(&value) {
                    return Err(invalid(VerificationCode::Access));
                }
                if let Some(definition) = definitions.get(&value)
                    && definition.0.ownership == Ownership::Affine
                    && (!transferred.insert(value) || !live.contains(&value))
                {
                    return Err(invalid(VerificationCode::Ownership));
                }
            }
        }
        let terminal_transfers = match &block.terminator {
            Terminator::Return(value) | Terminator::Panic(value) => BTreeSet::from([*value]),
            Terminator::ReturnWithInout { result, inout } => std::iter::once(*result)
                .chain(inout.iter().copied())
                .collect(),
            Terminator::PanicWithInout { info, inout, .. } => std::iter::once(*info)
                .chain(inout.iter().copied())
                .collect(),
            Terminator::Jump(edge) => transfers(edge),
            Terminator::Branch {
                then_edge,
                else_edge,
                ..
            } => transfers(then_edge)
                .intersection(&transfers(else_edge))
                .copied()
                .collect(),
            Terminator::Switch { cases, default, .. } => {
                let mut common = transfers(default);
                for case in cases {
                    common = common
                        .intersection(&transfers(&case.edge))
                        .copied()
                        .collect();
                }
                common
            }
            Terminator::CheckedSwitch { success, panic, .. } => transfers(success)
                .intersection(&transfers(panic))
                .copied()
                .collect(),
        };
        if access_tokens
            .keys()
            .any(|token| !terminal_transfers.contains(token))
        {
            return Err(invalid(VerificationCode::Access));
        }
        for value in &live {
            if let Some(definition) = definitions.get(value)
                && definition.1.block == block_index
                && !terminal_transfers.contains(value)
            {
                return Err(invalid(if definition.0.ty() == &SsaType::AccessToken {
                    VerificationCode::Access
                } else {
                    VerificationCode::Ownership
                }));
            }
        }
    }
    Ok(())
}

fn is_integer_type(ty: &SsaType) -> bool {
    matches!(
        ty,
        SsaType::Language(CanonicalType::Primitive(
            PrimitiveType::I8
                | PrimitiveType::I16
                | PrimitiveType::I32
                | PrimitiveType::I64
                | PrimitiveType::I128
                | PrimitiveType::U8
                | PrimitiveType::U16
                | PrimitiveType::U32
                | PrimitiveType::U64
                | PrimitiveType::U128
                | PrimitiveType::Usize
        ))
    )
}

fn index_update_copy_element(mut ty: &CanonicalType) -> bool {
    while let CanonicalType::Array { element, .. } = ty {
        ty = element;
    }
    matches!(ty, CanonicalType::Primitive(primitive)
        if !matches!(primitive, PrimitiveType::Text | PrimitiveType::Never))
}

fn is_float_type(ty: &SsaType) -> bool {
    matches!(
        ty,
        SsaType::Language(CanonicalType::Primitive(
            PrimitiveType::F32 | PrimitiveType::F64
        ))
    )
}

fn is_ordered_primitive(ty: &SsaType) -> bool {
    is_integer_type(ty)
        || is_float_type(ty)
        || matches!(
            ty,
            SsaType::Language(CanonicalType::Primitive(
                PrimitiveType::Char | PrimitiveType::Text
            ))
        )
}

fn binary_operation_can_panic(operator: BinaryOperator, operand_type: &SsaType) -> bool {
    is_integer_type(operand_type)
        && matches!(
            operator,
            BinaryOperator::Add
                | BinaryOperator::Subtract
                | BinaryOperator::Multiply
                | BinaryOperator::Divide
                | BinaryOperator::Remainder
                | BinaryOperator::ShiftLeft
                | BinaryOperator::ShiftRight
        )
}

fn reachable_blocks(
    successors: &[Vec<usize>],
    budget: &mut Budget,
) -> Result<Vec<bool>, VerificationError> {
    let mut reachable = vec![false; successors.len()];
    let mut pending = vec![0usize];
    while let Some(block) = pending.pop() {
        budget.charge()?;
        if reachable[block] {
            continue;
        }
        reachable[block] = true;
        for successor in successors[block].iter().rev() {
            pending.push(*successor);
        }
    }
    Ok(reachable)
}

fn reverse_postorder(
    successors: &[Vec<usize>],
    budget: &mut Budget,
) -> Result<Vec<usize>, VerificationError> {
    let mut seen = vec![false; successors.len()];
    let mut postorder = Vec::with_capacity(successors.len());
    let mut stack = vec![(0usize, 0usize)];
    seen[0] = true;
    while let Some((block, next)) = stack.pop() {
        budget.charge()?;
        if next < successors[block].len() {
            stack.push((block, next + 1));
            let successor = successors[block][next];
            if !seen[successor] {
                seen[successor] = true;
                stack.push((successor, 0));
            }
        } else {
            postorder.push(block);
        }
    }
    postorder.reverse();
    Ok(postorder)
}

fn immediate_dominators(
    predecessors: &[Vec<usize>],
    rpo: &[usize],
    budget: &mut Budget,
) -> Result<Vec<Option<usize>>, VerificationError> {
    let mut rank = vec![usize::MAX; predecessors.len()];
    for (index, block) in rpo.iter().enumerate() {
        rank[*block] = index;
    }
    let mut idom = vec![None; predecessors.len()];
    idom[0] = Some(0);
    let mut changed = true;
    while changed {
        changed = false;
        for block in rpo.iter().copied().skip(1) {
            budget.charge()?;
            let mut known = predecessors[block]
                .iter()
                .copied()
                .filter(|predecessor| idom[*predecessor].is_some());
            let Some(mut candidate) = known.next() else {
                continue;
            };
            for predecessor in known {
                candidate = intersect(candidate, predecessor, &idom, &rank, budget)?;
            }
            if idom[block] != Some(candidate) {
                idom[block] = Some(candidate);
                changed = true;
            }
        }
    }
    Ok(idom)
}

fn intersect(
    mut left: usize,
    mut right: usize,
    idom: &[Option<usize>],
    rank: &[usize],
    budget: &mut Budget,
) -> Result<usize, VerificationError> {
    while left != right {
        budget.charge()?;
        while rank[left] > rank[right] {
            left = idom[left].ok_or_else(|| invalid(VerificationCode::Dominance))?;
        }
        while rank[right] > rank[left] {
            right = idom[right].ok_or_else(|| invalid(VerificationCode::Dominance))?;
        }
    }
    Ok(left)
}

fn verify_dominance(
    value: ValueId,
    use_block: usize,
    use_position: usize,
    definitions: &BTreeMap<ValueId, (ResultDef, DefinitionSite)>,
    idom: &[Option<usize>],
    budget: &mut Budget,
) -> Result<(), VerificationError> {
    let site = definitions
        .get(&value)
        .map(|entry| entry.1)
        .ok_or_else(|| invalid(VerificationCode::ValueDefinition))?;
    if site.block == use_block {
        return if site
            .instruction
            .is_none_or(|position| position < use_position)
        {
            Ok(())
        } else {
            Err(invalid(VerificationCode::Dominance))
        };
    }
    let mut cursor = use_block;
    loop {
        budget.charge()?;
        let parent = idom[cursor].ok_or_else(|| invalid(VerificationCode::Dominance))?;
        if parent == site.block {
            return Ok(());
        }
        if parent == cursor {
            return Err(invalid(VerificationCode::Dominance));
        }
        cursor = parent;
    }
}

#[allow(dead_code)]
fn _closed_effect_set(effects: impl IntoIterator<Item = Effect>) -> BTreeSet<Effect> {
    effects.into_iter().collect()
}
