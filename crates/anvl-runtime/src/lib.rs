#![forbid(unsafe_code)]

//! Direct bounded reference execution for ANVL Core-0.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::{error::Error, fmt};

use anvl_semantic::{
    AccessTransition, AdmissionBudget, AdmissionError, CheckedNominalContext, DigestDescriptor,
    ValueCategory,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};

mod admission;
mod boxed;
mod conversion;
pub use boxed::{BoxSize, Boxed};
pub use conversion::{ConversionError, NumericConversion, runtime_value as numeric_runtime_value};
mod environment;
mod live;
mod text;
mod value_facts;
pub use admission::{
    OutputValidationError, OutputValidationFailure, StructurallyValidatedOutput, TypedInputError,
    TypedInputFailure, TypedOutcome, TypedOutput, TypedOutputParts, ValidatedValue,
    admit_function_arguments, admit_typed_arguments,
};
use environment::{Environment, StoredValue};
pub use live::{LiveMetrics, LiveObservation, LiveOutputState, LiveSummary, LiveValidatedOutput};
pub use text::{TextSnapshot, slice_positions, text_slice};
pub use value_facts::ValueFacts;

pub const EXECUTABLE_GRAPH_SCHEMA: &str = "anvl-tsg-exec/0.3";

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NodeIndex(u32);

impl NodeIndex {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DefinitionIndex(u32);

impl DefinitionIndex {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BinderId {
    owner: DigestDescriptor,
    scope_ordinal: u32,
    binder_ordinal: u32,
}

impl BinderId {
    pub const fn new(owner: DigestDescriptor, scope_ordinal: u32, binder_ordinal: u32) -> Self {
        Self {
            owner,
            scope_ordinal,
            binder_ordinal,
        }
    }

    pub fn owner(&self) -> &DigestDescriptor {
        &self.owner
    }

    pub const fn scope_ordinal(&self) -> u32 {
        self.scope_ordinal
    }

    pub const fn binder_ordinal(&self) -> u32 {
        self.binder_ordinal
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NodeSubject {
    owner: DigestDescriptor,
    structural_ordinal: u32,
}

impl NodeSubject {
    pub const fn new(owner: DigestDescriptor, structural_ordinal: u32) -> Self {
        Self {
            owner,
            structural_ordinal,
        }
    }

    pub fn owner(&self) -> &DigestDescriptor {
        &self.owner
    }

    pub const fn structural_ordinal(&self) -> u32 {
        self.structural_ordinal
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntegerWidth {
    W8,
    W16,
    W32,
    W64,
    W128,
    Pointer32,
    Pointer64,
}

impl IntegerWidth {
    pub const fn bits(self) -> u16 {
        match self {
            Self::W8 => 8,
            Self::W16 => 16,
            Self::W32 | Self::Pointer32 => 32,
            Self::W64 | Self::Pointer64 => 64,
            Self::W128 => 128,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TargetPointerWidth {
    W32,
    W64,
}

impl TargetPointerWidth {
    pub const fn bits(self) -> u8 {
        match self {
            Self::W32 => 32,
            Self::W64 => 64,
        }
    }

    const fn usize_width(self) -> IntegerWidth {
        match self {
            Self::W32 => IntegerWidth::Pointer32,
            Self::W64 => IntegerWidth::Pointer64,
        }
    }

    const fn maximum_extent(self) -> u64 {
        match self {
            Self::W32 => u32::MAX as u64,
            Self::W64 => u64::MAX,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RuntimeValue {
    Unit,
    Bool(bool),
    Character(char),
    Signed {
        width: IntegerWidth,
        value: i128,
    },
    Unsigned {
        width: IntegerWidth,
        value: u128,
    },
    Float32(u32),
    Float64(u64),
    Text(Box<str>),
    Function {
        definition: DigestDescriptor,
        signature: Arc<anvl_type::CanonicalType>,
        target: TargetPointerWidth,
    },
    Tuple(Box<[RuntimeValue]>),
    Array(Box<[RuntimeValue]>),
    Record {
        definition: DigestDescriptor,
        fields: Box<[RuntimeValue]>,
    },
    Variant {
        definition: DigestDescriptor,
        variant_ordinal: u32,
        payload: Option<Box<RuntimeValue>>,
    },
    LogicalBox {
        allocation_ordinal: u64,
        value: Boxed,
    },
}

impl RuntimeValue {
    pub fn alloc_error(definition: DigestDescriptor, error: AllocError) -> Self {
        Self::Variant {
            definition,
            variant_ordinal: match error {
                AllocError::OutOfMemory => 0,
                AllocError::CapacityOverflow => 1,
            },
            payload: None,
        }
    }

    pub fn allocation_result(
        subjects: &RuntimeNominalSubjects,
        result: Result<RuntimeValue, AllocError>,
    ) -> Self {
        let (variant_ordinal, payload) = match result {
            Ok(value) => (0, value),
            Err(error) => (1, Self::alloc_error(subjects.alloc_error.clone(), error)),
        };
        Self::Variant {
            definition: subjects.result.clone(),
            variant_ordinal,
            payload: Some(Box::new(payload)),
        }
    }

    fn checked_shape(&self) -> Option<ValueShape> {
        self.checked_shape_for(None).ok()
    }

    fn checked_shape_for(
        &self,
        target: Option<TargetPointerWidth>,
    ) -> Result<ValueShape, InvalidInput> {
        self.shape_for(target, true)
    }

    /// `boxed` also counts what is inside boxes. The depth always does.
    fn shape_for(
        &self,
        target: Option<TargetPointerWidth>,
        boxed: bool,
    ) -> Result<ValueShape, InvalidInput> {
        let mut shape = Some(ValueShape::default());
        for (value, depth, byte_children) in value_nodes(self) {
            let inside = match value {
                Self::LogicalBox { value, .. } => Some(value.size()),
                _ => None,
            };
            if let Some(target) = target
                && (required_target(value).is_some_and(|width| width != target)
                    || inside.is_some_and(|size| !size.valid(target)))
            {
                return Err(InvalidInput::TypeMismatch);
            }
            // Keep checking the target even after size overflow: mismatch wins.
            shape = shape.and_then(|mut shape| {
                shape.elements = shape.elements.checked_add(1)?.checked_add(byte_children)?;
                let deepest = depth
                    .checked_add(1)?
                    .checked_add(usize::from(byte_children != 0))?;
                shape.maximum_depth = shape.maximum_depth.max(deepest);
                if let Some(size) = inside {
                    let (bytes, elements, inner) = size.shape?;
                    shape.maximum_depth = shape.maximum_depth.max(deepest.checked_add(inner)?);
                    if boxed {
                        shape.elements = shape.elements.checked_add(elements)?;
                        shape.bytes = shape.bytes.checked_add(bytes)?;
                    }
                    return Some(shape);
                }
                let bytes = match value {
                    Self::Unit
                    | Self::Tuple(_)
                    | Self::Record { .. }
                    | Self::Variant { .. }
                    | Self::LogicalBox { .. } => 0,
                    Self::Array(_) => byte_children,
                    Self::Bool(_) => 1,
                    Self::Character(_) | Self::Float32(_) => 4,
                    Self::Signed { width, .. } | Self::Unsigned { width, .. } => {
                        usize::from(width.bits() / 8)
                    }
                    Self::Float64(_) => 8,
                    Self::Text(text) => text.len(),
                    Self::Function { target, .. } => usize::from(target.bits() / 8),
                };
                shape.bytes = shape.bytes.checked_add(bytes)?;
                Some(shape)
            });
        }
        shape.ok_or(InvalidInput::ValueSizeOverflow)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct ValueShape {
    bytes: usize,
    elements: usize,
    maximum_depth: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocError {
    OutOfMemory,
    CapacityOverflow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeNominalSubjects {
    result: DigestDescriptor,
    alloc_error: DigestDescriptor,
}

impl RuntimeNominalSubjects {
    pub const fn new(result: DigestDescriptor, alloc_error: DigestDescriptor) -> Self {
        Self {
            result,
            alloc_error,
        }
    }

    pub fn result(&self) -> &DigestDescriptor {
        &self.result
    }

    pub fn alloc_error(&self) -> &DigestDescriptor {
        &self.alloc_error
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    ShiftLeft,
    ShiftRight,
    BitAnd,
    BitOr,
    BitXor,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnaryOperator {
    Negate,
    LogicalNot,
    BitwiseNot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShortCircuitOperator {
    And,
    Or,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContractPhase {
    Requires,
    Ensures,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContractProofStatus {
    Unknown,
    Discharged,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PropagationFamily {
    Option {
        definition: DigestDescriptor,
        success_ordinal: u32,
        failure_ordinal: u32,
    },
    Result {
        definition: DigestDescriptor,
        success_ordinal: u32,
        failure_ordinal: u32,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TextQuery {
    ByteLen,
    ScalarCount,
    ScalarAt { definition: DigestDescriptor },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PanicPayload {
    Explicit(Box<str>),
    Overflow,
    DivideByZero,
    InvalidShift,
    Bounds,
    AssertionFailed,
    ContractViolation { phase: ContractPhase, ordinal: u32 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocationOperation {
    Box,
    TryBox,
    TextClone,
    TryTextClone,
    TextConcat,
    TryTextConcat,
    TextFromChar,
    /// Copies the scalars between two positions. Without such a range the
    /// result is `Option::None` and nothing is requested.
    TextSlice,
}

impl AllocationOperation {
    pub const fn is_fallible(self) -> bool {
        matches!(
            self,
            Self::TryBox | Self::TryTextClone | Self::TryTextConcat
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParameterMode {
    Read,
    Inout,
    Take,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Parameter {
    binder: BinderId,
    mode: ParameterMode,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallArgument {
    value: NodeIndex,
    mode: ParameterMode,
    place: Option<BinderId>,
    projections: Box<[PlaceProjection]>,
}

impl CallArgument {
    pub fn new(value: NodeIndex, mode: ParameterMode, place: Option<BinderId>) -> Self {
        Self {
            value,
            mode,
            place,
            projections: Box::new([]),
        }
    }

    pub fn projected_inout(
        value: NodeIndex,
        place: BinderId,
        projections: Box<[PlaceProjection]>,
    ) -> Self {
        Self {
            value,
            mode: ParameterMode::Inout,
            place: Some(place),
            projections,
        }
    }

    pub const fn value(&self) -> NodeIndex {
        self.value
    }

    pub const fn mode(&self) -> ParameterMode {
        self.mode
    }

    pub fn place(&self) -> Option<&BinderId> {
        self.place.as_ref()
    }

    pub fn projections(&self) -> &[PlaceProjection] {
        &self.projections
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CheckedPattern {
    Wildcard,
    Bind(BinderId),
    Literal(RuntimeValue),
    Tuple(Box<[CheckedPattern]>),
    Record {
        definition: DigestDescriptor,
        fields_by_ordinal: Box<[(u32, CheckedPattern)]>,
    },
    Variant {
        definition: DigestDescriptor,
        variant_ordinal: u32,
        payload: Option<Box<CheckedPattern>>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchArm {
    pattern: CheckedPattern,
    guard: Option<NodeIndex>,
    body: NodeIndex,
}

impl MatchArm {
    pub const fn new(pattern: CheckedPattern, guard: Option<NodeIndex>, body: NodeIndex) -> Self {
        Self {
            pattern,
            guard,
            body,
        }
    }

    pub fn pattern(&self) -> &CheckedPattern {
        &self.pattern
    }

    pub const fn guard(&self) -> Option<NodeIndex> {
        self.guard
    }

    pub const fn body(&self) -> NodeIndex {
        self.body
    }
}

impl Parameter {
    pub const fn new(binder: BinderId, mode: ParameterMode) -> Self {
        Self { binder, mode }
    }

    pub fn binder(&self) -> &BinderId {
        &self.binder
    }

    pub const fn mode(&self) -> ParameterMode {
        self.mode
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlaceProjection {
    Field(u32),
    Index(NodeIndex),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueProjection {
    Field(u32),
    Index(usize),
}

impl RuntimeValue {
    pub fn project(&self, path: &[ValueProjection]) -> Option<&Self> {
        let mut value = self;
        for step in path {
            value = match (step, value) {
                (ValueProjection::Field(ordinal), Self::Record { fields, .. }) => {
                    fields.get(*ordinal as usize)?
                }
                (ValueProjection::Index(index), Self::Array(values) | Self::Tuple(values)) => {
                    values.get(*index)?
                }
                _ => return None,
            };
        }
        Some(value)
    }

    pub fn project_mut(&mut self, path: &[ValueProjection]) -> Option<&mut Self> {
        let mut value = self;
        for step in path {
            value = match (step, value) {
                (ValueProjection::Field(ordinal), Self::Record { fields, .. }) => {
                    fields.get_mut(*ordinal as usize)?
                }
                (ValueProjection::Index(index), Self::Array(values)) => values.get_mut(*index)?,
                _ => return None,
            };
        }
        Some(value)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SemanticOp {
    Literal(RuntimeValue),
    LocalRead {
        binder: BinderId,
    },
    LocalWrite {
        binder: BinderId,
        value: NodeIndex,
    },
    IndexWrite {
        binder: BinderId,
        value: NodeIndex,
        index: NodeIndex,
    },
    ProjectedWrite {
        binder: BinderId,
        value: NodeIndex,
        projections: Box<[PlaceProjection]>,
    },
    Block {
        statements: Box<[NodeIndex]>,
        tail: Option<NodeIndex>,
    },
    Let {
        binder: BinderId,
        initializer: NodeIndex,
        body: NodeIndex,
        affine: bool,
    },
    Binary {
        operator: BinaryOperator,
        left: NodeIndex,
        right: NodeIndex,
    },
    Unary {
        operator: UnaryOperator,
        operand: NodeIndex,
    },
    Convert {
        conversion: NumericConversion,
        operand: NodeIndex,
    },
    ShortCircuit {
        operator: ShortCircuitOperator,
        left: NodeIndex,
        right: NodeIndex,
    },
    If {
        condition: NodeIndex,
        then_node: NodeIndex,
        else_node: NodeIndex,
    },
    Loop {
        body: NodeIndex,
    },
    While {
        condition: NodeIndex,
        body: NodeIndex,
    },
    /// Run `body` once for each integer from `start` up to but not including
    /// `end`, each time in a new `binder`.
    For {
        binder: Option<BinderId>,
        start: NodeIndex,
        end: NodeIndex,
        body: NodeIndex,
    },
    Break(Option<NodeIndex>),
    Continue,
    Call {
        definition: DefinitionIndex,
        arguments: Box<[CallArgument]>,
    },
    IndirectCall {
        callee: NodeIndex,
        arguments: Box<[CallArgument]>,
    },
    FunctionView {
        operand: NodeIndex,
    },
    ConstructRecord {
        definition: DigestDescriptor,
        field_count: u32,
        fields_in_evaluation_order: Box<[(u32, NodeIndex)]>,
    },
    ProjectField {
        base: NodeIndex,
        field_ordinal: u32,
    },
    ConstructVariant {
        definition: DigestDescriptor,
        variant_ordinal: u32,
        payload: Option<NodeIndex>,
    },
    Match {
        scrutinee: NodeIndex,
        arms: Box<[MatchArm]>,
    },
    Tuple(Box<[NodeIndex]>),
    TextQuery {
        operation: TextQuery,
        text: NodeIndex,
        index: Option<NodeIndex>,
    },
    Array(Box<[NodeIndex]>),
    ArrayRepeat {
        seed: NodeIndex,
        length: u64,
    },
    Index {
        base: NodeIndex,
        index: NodeIndex,
    },
    Propagate {
        family: PropagationFamily,
        operand: NodeIndex,
    },
    ContractCheck {
        phase: ContractPhase,
        ordinal: u32,
        proof_status: ContractProofStatus,
        condition: NodeIndex,
    },
    Assert {
        condition: NodeIndex,
    },
    Copy {
        operand: NodeIndex,
    },
    Unbox {
        operand: NodeIndex,
    },
    /// Read what a box holds. The box keeps it.
    Contents {
        operand: NodeIndex,
    },
    Move {
        binder: BinderId,
    },
    Drop {
        binder: BinderId,
    },
    ReplaceDrop {
        binder: BinderId,
        value: NodeIndex,
    },
    HostCall {
        capability: Box<str>,
        operation: Box<str>,
        arguments: Box<[NodeIndex]>,
    },
    Allocate {
        operation: AllocationOperation,
        arguments: Box<[NodeIndex]>,
    },
    Panic(PanicPayload),
    PanicExplicit {
        message: NodeIndex,
    },
    Return(NodeIndex),
}

impl SemanticOp {
    /// Returns the direct child nodes in source evaluation order.
    pub fn child_indexes(&self) -> impl DoubleEndedIterator<Item = NodeIndex> + Clone {
        let mut head = [None; 3];
        let mut nodes: &[NodeIndex] = &[];
        let mut arguments: &[CallArgument] = &[];
        let mut fields: &[(u32, NodeIndex)] = &[];
        let mut projections: &[PlaceProjection] = &[];
        let mut arms: &[MatchArm] = &[];
        let mut tail = None;
        match self {
            Self::Literal(_)
            | Self::LocalRead { .. }
            | Self::Move { .. }
            | Self::Drop { .. }
            | Self::Continue
            | Self::Panic(_) => {}
            Self::LocalWrite { value, .. }
            | Self::FunctionView { operand: value }
            | Self::Convert { operand: value, .. }
            | Self::ArrayRepeat { seed: value, .. }
            | Self::Copy { operand: value }
            | Self::Unbox { operand: value }
            | Self::Contents { operand: value }
            | Self::ReplaceDrop { value, .. }
            | Self::Loop { body: value }
            | Self::Propagate { operand: value, .. }
            | Self::ContractCheck {
                condition: value, ..
            }
            | Self::Assert { condition: value }
            | Self::Unary { operand: value, .. }
            | Self::PanicExplicit { message: value }
            | Self::ProjectField { base: value, .. }
            | Self::Return(value) => head[0] = Some(*value),
            Self::IndexWrite { value, index, .. } => head = [Some(*value), Some(*index), None],
            Self::TextQuery { text, index, .. } => head = [Some(*text), *index, None],
            Self::ProjectedWrite {
                value,
                projections: rest,
                ..
            } => {
                head[0] = Some(*value);
                projections = rest;
            }
            Self::Block {
                statements,
                tail: last,
            } => {
                nodes = statements;
                tail = *last;
            }
            Self::Let {
                initializer: left,
                body: right,
                ..
            }
            | Self::Binary { left, right, .. }
            | Self::ShortCircuit { left, right, .. }
            | Self::While {
                condition: left,
                body: right,
            }
            | Self::Index {
                base: left,
                index: right,
            } => head = [Some(*left), Some(*right), None],
            Self::If {
                condition,
                then_node,
                else_node,
            } => head = [Some(*condition), Some(*then_node), Some(*else_node)],
            Self::For {
                start, end, body, ..
            } => head = [Some(*start), Some(*end), Some(*body)],
            Self::Break(value) | Self::ConstructVariant { payload: value, .. } => head[0] = *value,
            Self::IndirectCall {
                callee,
                arguments: rest,
            } => {
                head[0] = Some(*callee);
                arguments = rest;
            }
            Self::Call {
                arguments: rest, ..
            } => arguments = rest,
            Self::ConstructRecord {
                fields_in_evaluation_order,
                ..
            } => fields = fields_in_evaluation_order,
            Self::Match {
                scrutinee,
                arms: rest,
            } => {
                head[0] = Some(*scrutinee);
                arms = rest;
            }
            Self::Tuple(elements)
            | Self::Array(elements)
            | Self::HostCall {
                arguments: elements,
                ..
            }
            | Self::Allocate {
                arguments: elements,
                ..
            } => nodes = elements,
        }
        head.into_iter()
            .flatten()
            .chain(nodes.iter().copied())
            .chain(arguments.iter().flat_map(|argument| {
                std::iter::once(argument.value).chain(argument.projections.iter().filter_map(
                    |step| match step {
                        PlaceProjection::Index(index) => Some(*index),
                        PlaceProjection::Field(_) => None,
                    },
                ))
            }))
            .chain(fields.iter().map(|(_, node)| *node))
            .chain(projections.iter().filter_map(|step| match step {
                PlaceProjection::Index(index) => Some(*index),
                _ => None,
            }))
            .chain(
                arms.iter()
                    .flat_map(|arm| arm.guard.into_iter().chain([arm.body])),
            )
            .chain(tail)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExecutableNode {
    subject: NodeSubject,
    facts: ExecutableNodeFacts,
    operation: SemanticOp,
}

impl ExecutableNode {
    pub fn subject(&self) -> &NodeSubject {
        &self.subject
    }

    pub fn operation(&self) -> &SemanticOp {
        &self.operation
    }

    pub fn facts(&self) -> &ExecutableNodeFacts {
        &self.facts
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableNodeFacts {
    canonical_type: CanonicalType,
    effects: anvl_type::ClosedEffects,
    value_category: ValueCategory,
    access: AccessTransition,
    provenance_ordinal: Option<u32>,
}

impl ExecutableNodeFacts {
    pub fn new(
        canonical_type: CanonicalType,
        effects: impl IntoIterator<Item = Effect>,
        value_category: ValueCategory,
        access: AccessTransition,
        provenance_ordinal: u32,
    ) -> Self {
        Self {
            canonical_type,
            effects: effects.into_iter().collect(),
            value_category,
            access,
            provenance_ordinal: Some(provenance_ordinal),
        }
    }

    fn synthetic() -> Self {
        Self {
            canonical_type: CanonicalType::Primitive(PrimitiveType::Unit),
            effects: anvl_type::ClosedEffects::default(),
            value_category: ValueCategory::Value,
            access: AccessTransition::None,
            provenance_ordinal: None,
        }
    }

    pub fn canonical_type(&self) -> &CanonicalType {
        &self.canonical_type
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

    pub const fn provenance_ordinal(&self) -> Option<u32> {
        self.provenance_ordinal
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExecutableDefinition {
    subject: DigestDescriptor,
    parameters: Box<[Parameter]>,
    body: NodeIndex,
    requires: Box<[NodeIndex]>,
    ensures: Box<[NodeIndex]>,
    result_binder: Option<BinderId>,
}

impl ExecutableDefinition {
    pub fn new(
        subject: DigestDescriptor,
        parameters: impl IntoIterator<Item = Parameter>,
        body: NodeIndex,
    ) -> Self {
        Self {
            subject,
            parameters: parameters.into_iter().collect(),
            body,
            requires: Box::new([]),
            ensures: Box::new([]),
            result_binder: None,
        }
    }

    pub fn contracts(
        mut self,
        requires: impl IntoIterator<Item = NodeIndex>,
        ensures: impl IntoIterator<Item = NodeIndex>,
        result_binder: Option<BinderId>,
    ) -> Self {
        self.requires = requires.into_iter().collect();
        self.ensures = ensures.into_iter().collect();
        self.result_binder = result_binder;
        self
    }

    pub fn subject(&self) -> &DigestDescriptor {
        &self.subject
    }

    pub fn parameters(&self) -> &[Parameter] {
        &self.parameters
    }

    pub const fn body(&self) -> NodeIndex {
        self.body
    }

    pub fn requires(&self) -> &[NodeIndex] {
        &self.requires
    }

    pub fn ensures(&self) -> &[NodeIndex] {
        &self.ensures
    }

    pub fn result_binder(&self) -> Option<&BinderId> {
        self.result_binder.as_ref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GraphError {
    UnknownSchema,
    TooManyNodes,
    TooManyDefinitions,
    InvalidEntry,
    InvalidNodeIndex,
    InvalidDefinition,
    ExpressionCycle,
    InvalidBinderOwner,
    DuplicateDefinition,
    DuplicateBinder,
    InvalidOperation,
    InvalidValue,
    InvalidCall,
    UnreachableNode,
    Capacity,
}

impl fmt::Display for GraphError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl Error for GraphError {}

#[derive(Clone, Debug, PartialEq)]
pub struct ExecutableGraph {
    nominal_context: Option<Arc<anvl_semantic::CheckedNominalContext>>,
    schema: Box<str>,
    nodes: Vec<ExecutableNode>,
    definitions: Box<[ExecutableDefinition]>,
    definition_indexes: HashMap<DigestDescriptor, DefinitionIndex>,
    local_keys: Vec<BinderId>,
    local_slots: Vec<u32>,
    entry: DefinitionIndex,
    runtime_nominals: Option<RuntimeNominalSubjects>,
    target_pointer_width: TargetPointerWidth,
}

impl ExecutableGraph {
    pub fn definition_index(&self, subject: &DigestDescriptor) -> Option<DefinitionIndex> {
        self.definition_indexes.get(subject).copied()
    }
    pub fn nominal_context(&self) -> Option<Arc<anvl_semantic::CheckedNominalContext>> {
        self.nominal_context.clone()
    }

    pub fn schema(&self) -> &str {
        &self.schema
    }

    pub fn nodes(&self) -> &[ExecutableNode] {
        &self.nodes
    }

    pub fn definitions(&self) -> &[ExecutableDefinition] {
        &self.definitions
    }

    pub const fn entry(&self) -> DefinitionIndex {
        self.entry
    }

    pub const fn target_pointer_width(&self) -> TargetPointerWidth {
        self.target_pointer_width
    }

    pub fn runtime_nominals(&self) -> Option<&RuntimeNominalSubjects> {
        self.runtime_nominals.as_ref()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExecutableGraphBuilder {
    nominal_context: Option<Arc<anvl_semantic::CheckedNominalContext>>,
    schema: Box<str>,
    nodes: Vec<ExecutableNode>,
    node_offset: u32,
    definitions: Vec<ExecutableDefinition>,
    runtime_nominals: Option<RuntimeNominalSubjects>,
    target_pointer_width: TargetPointerWidth,
    /// Nodes added so far per owner, so a new node does not rescan the graph.
    owner_ordinals: rustc_hash::FxHashMap<DigestDescriptor, u64>,
}

impl ExecutableGraphBuilder {
    pub fn nominal_context(mut self, context: Arc<anvl_semantic::CheckedNominalContext>) -> Self {
        self.nominal_context = Some(context);
        self
    }

    pub fn new(schema: &str) -> Self {
        Self {
            nominal_context: None,
            schema: schema.into(),
            nodes: Vec::new(),
            node_offset: 0,
            definitions: Vec::new(),
            runtime_nominals: None,
            target_pointer_width: TargetPointerWidth::W64,
            owner_ordinals: rustc_hash::FxHashMap::default(),
        }
    }

    pub fn runtime_nominals(mut self, subjects: RuntimeNominalSubjects) -> Self {
        self.runtime_nominals = Some(subjects);
        self
    }

    pub fn target_pointer_width(mut self, width: TargetPointerWidth) -> Self {
        self.target_pointer_width = width;
        self
    }

    /// Reserve the preflight node count without moving a growing arena.
    pub fn reserve_nodes(&mut self, count: usize) {
        self.nodes.reserve(count);
    }

    /// Assign absolute indexes to a fragment before its ordered merge.
    pub fn node_offset(mut self, offset: u32) -> Self {
        self.node_offset = offset;
        self
    }

    /// Merge an unsealed body fragment. The complete graph still must pass finish.
    pub fn append_fragment(&mut self, mut fragment: Self) -> Result<(), GraphError> {
        let expected = self
            .node_offset
            .checked_add(u32::try_from(self.nodes.len()).map_err(|_| GraphError::TooManyNodes)?)
            .ok_or(GraphError::TooManyNodes)?;
        if fragment.node_offset != expected {
            return Err(GraphError::InvalidNodeIndex);
        }
        let same_context = match (&self.nominal_context, &fragment.nominal_context) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        if self.schema != fragment.schema
            || self.target_pointer_width != fragment.target_pointer_width
            || self.runtime_nominals != fragment.runtime_nominals
            || !same_context
            || !fragment.definitions.is_empty()
            || fragment
                .owner_ordinals
                .keys()
                .any(|owner| self.owner_ordinals.contains_key(owner))
        {
            return Err(GraphError::InvalidDefinition);
        }
        self.nodes
            .try_reserve(fragment.nodes.len())
            .map_err(|_| GraphError::Capacity)?;
        self.owner_ordinals
            .try_reserve(fragment.owner_ordinals.len())
            .map_err(|_| GraphError::Capacity)?;
        self.nodes.append(&mut fragment.nodes);
        self.owner_ordinals.extend(fragment.owner_ordinals);
        Ok(())
    }

    pub fn add_node(
        &mut self,
        owner: DigestDescriptor,
        operation: SemanticOp,
    ) -> Result<NodeIndex, GraphError> {
        self.add_node_with_facts(owner, ExecutableNodeFacts::synthetic(), operation)
    }

    pub fn add_typed_node(
        &mut self,
        owner: DigestDescriptor,
        facts: ExecutableNodeFacts,
        operation: SemanticOp,
    ) -> Result<NodeIndex, GraphError> {
        self.add_node_with_facts(owner, facts, operation)
    }

    fn add_node_with_facts(
        &mut self,
        owner: DigestDescriptor,
        facts: ExecutableNodeFacts,
        operation: SemanticOp,
    ) -> Result<NodeIndex, GraphError> {
        let index = u32::try_from(self.nodes.len())
            .map_err(|_| GraphError::TooManyNodes)?
            .checked_add(self.node_offset)
            .ok_or(GraphError::TooManyNodes)?;
        let count = self.owner_ordinals.get(&owner).copied().unwrap_or(0);
        let ordinal = u32::try_from(count).map_err(|_| GraphError::TooManyNodes)?;
        self.nodes
            .try_reserve(1)
            .map_err(|_| GraphError::Capacity)?;
        self.owner_ordinals.insert(owner.clone(), count + 1);
        self.nodes.push(ExecutableNode {
            subject: NodeSubject::new(owner, ordinal),
            facts,
            operation,
        });
        Ok(NodeIndex(index))
    }

    pub fn add_definition(
        &mut self,
        definition: ExecutableDefinition,
    ) -> Result<DefinitionIndex, GraphError> {
        let index =
            u32::try_from(self.definitions.len()).map_err(|_| GraphError::TooManyDefinitions)?;
        self.definitions
            .try_reserve(1)
            .map_err(|_| GraphError::Capacity)?;
        self.definitions.push(definition);
        Ok(DefinitionIndex(index))
    }

    pub fn finish(self, entry: DefinitionIndex) -> Result<ExecutableGraph, GraphError> {
        self.finish_inner(entry, None)
    }

    /// Repetition requires explicit bounded type admission, including raw graphs.
    /// The legacy builder remains unchanged for graphs without that operation.
    pub fn finish_with_admission_budget(
        self,
        entry: DefinitionIndex,
        budget: &mut AdmissionBudget,
    ) -> Result<ExecutableGraph, GraphError> {
        self.finish_inner(entry, Some(budget))
    }

    fn finish_inner(
        self,
        entry: DefinitionIndex,
        mut budget: Option<&mut AdmissionBudget>,
    ) -> Result<ExecutableGraph, GraphError> {
        if self.nominal_context.as_ref().is_some_and(|context| {
            context.target_pointer_width() != u16::from(self.target_pointer_width.bits())
        }) {
            return Err(GraphError::InvalidDefinition);
        }
        if self.schema.as_ref() != EXECUTABLE_GRAPH_SCHEMA {
            return Err(GraphError::UnknownSchema);
        }
        if usize::try_from(entry.0)
            .ok()
            .is_none_or(|index| index >= self.definitions.len())
        {
            return Err(GraphError::InvalidEntry);
        }
        let node_count = self.nodes.len();
        for node in &self.nodes {
            if node.subject.owner().domain() != "definition-v2" {
                return Err(GraphError::InvalidDefinition);
            }
            if node.operation.child_indexes().any(|index| {
                usize::try_from(index.0)
                    .ok()
                    .is_none_or(|value| value >= node_count)
            }) {
                return Err(GraphError::InvalidNodeIndex);
            }
        }
        for definition in &self.definitions {
            if definition.subject.domain() != "definition-v2" {
                return Err(GraphError::InvalidDefinition);
            }
            let body =
                usize::try_from(definition.body.0).map_err(|_| GraphError::InvalidDefinition)?;
            if body >= node_count || self.nodes[body].subject.owner() != &definition.subject {
                return Err(GraphError::InvalidDefinition);
            }
            for (phase, contracts) in [
                (ContractPhase::Requires, &definition.requires),
                (ContractPhase::Ensures, &definition.ensures),
            ] {
                for (ordinal, contract) in contracts.iter().enumerate() {
                    let contract =
                        usize::try_from(contract.0).map_err(|_| GraphError::InvalidDefinition)?;
                    if contract >= node_count
                        || self.nodes[contract].subject.owner() != &definition.subject
                        || !matches!(
                            self.nodes[contract].operation,
                            SemanticOp::ContractCheck {
                                phase: actual_phase,
                                ordinal: actual_ordinal,
                                ..
                            } if actual_phase == phase && usize::try_from(actual_ordinal) == Ok(ordinal)
                        )
                    {
                        return Err(GraphError::InvalidDefinition);
                    }
                }
            }
            if (!definition.ensures.is_empty() && definition.result_binder.is_none())
                || definition
                    .result_binder
                    .as_ref()
                    .is_some_and(|binder| binder.owner() != &definition.subject)
            {
                return Err(GraphError::InvalidDefinition);
            }
            if definition
                .parameters
                .iter()
                .any(|parameter| parameter.binder.owner() != &definition.subject)
            {
                return Err(GraphError::InvalidBinderOwner);
            }
            // Owners were checked above; only the two local integer ordinals differ.
            let key = |binder: &BinderId| (binder.scope_ordinal, binder.binder_ordinal);
            let mut binders = std::collections::BTreeSet::new();
            if definition
                .parameters
                .iter()
                .any(|parameter| !binders.insert(key(&parameter.binder)))
                || definition
                    .result_binder
                    .as_ref()
                    .is_some_and(|binder| !binders.insert(key(binder)))
            {
                return Err(GraphError::DuplicateBinder);
            }
        }
        let mut subjects = HashMap::with_capacity(self.definitions.len());
        if self
            .definitions
            .iter()
            .any(|definition| subjects.insert(&definition.subject, ()).is_some())
        {
            return Err(GraphError::DuplicateDefinition);
        }
        for node in &self.nodes {
            // `subjects` holds every definition subject (duplicates returned above).
            if !subjects.contains_key(node.subject.owner()) {
                return Err(GraphError::InvalidDefinition);
            }
            if operation_binders(&node.operation)
                .any(|binder| binder.owner() != node.subject.owner())
            {
                return Err(GraphError::InvalidBinderOwner);
            }
            validate_operation(
                &node.operation,
                &self.definitions,
                self.runtime_nominals.as_ref(),
                self.target_pointer_width,
            )?;
            if let SemanticOp::Convert {
                conversion,
                operand,
            } = &node.operation
                && (!conversion.matches_types(
                    self.nodes[operand.0 as usize].facts.canonical_type(),
                    node.facts.canonical_type(),
                ) || !conversion.matches_context(self.nominal_context.as_deref()))
            {
                return Err(GraphError::InvalidOperation);
            }
            if let SemanticOp::ArrayRepeat { seed, length } = &node.operation {
                validate_array_repeat_type(
                    node.facts.canonical_type(),
                    self.nodes[seed.0 as usize].facts.canonical_type(),
                    *length,
                    self.nominal_context.as_deref(),
                    self.target_pointer_width,
                    budget.as_deref_mut().ok_or(GraphError::InvalidDefinition)?,
                )
                .map_err(|_| GraphError::InvalidDefinition)?;
            }
            match &node.operation {
                SemanticOp::Literal(value @ RuntimeValue::Function { definition, .. }) => {
                    if !subjects.contains_key(definition) {
                        return Err(GraphError::InvalidCall);
                    }
                    let context = self
                        .nominal_context
                        .as_deref()
                        .ok_or(GraphError::InvalidDefinition)?;
                    admission::ValidatedValue::validate_untyped(
                        value,
                        node.facts.canonical_type(),
                        context,
                        self.target_pointer_width,
                        budget.as_deref_mut().ok_or(GraphError::InvalidDefinition)?,
                    )
                    .map_err(|_| GraphError::InvalidValue)?;
                }
                SemanticOp::FunctionView { operand } => {
                    let context = self
                        .nominal_context
                        .as_deref()
                        .ok_or(GraphError::InvalidDefinition)?;
                    let budget = budget.as_deref_mut().ok_or(GraphError::InvalidDefinition)?;
                    let actual = self.nodes[operand.0 as usize].facts.canonical_type();
                    context
                        .validate_closed_type(
                            actual,
                            u16::from(self.target_pointer_width.bits()),
                            budget,
                        )
                        .map_err(|_| GraphError::InvalidValue)?;
                    context
                        .validate_closed_type(
                            node.facts.canonical_type(),
                            u16::from(self.target_pointer_width.bits()),
                            budget,
                        )
                        .map_err(|_| GraphError::InvalidValue)?;
                    if !function_signatures_compatible(actual, node.facts.canonical_type()) {
                        return Err(GraphError::InvalidValue);
                    }
                }
                SemanticOp::IndirectCall { callee, arguments } => {
                    let context = self
                        .nominal_context
                        .as_deref()
                        .ok_or(GraphError::InvalidDefinition)?;
                    let budget = budget.as_deref_mut().ok_or(GraphError::InvalidDefinition)?;
                    let signature = self.nodes[callee.0 as usize].facts.canonical_type();
                    context
                        .validate_closed_type(
                            signature,
                            u16::from(self.target_pointer_width.bits()),
                            budget,
                        )
                        .map_err(|_| GraphError::InvalidCall)?;
                    let CanonicalType::Function {
                        parameters,
                        result,
                        effects,
                    } = signature
                    else {
                        return Err(GraphError::InvalidCall);
                    };
                    if parameters.len() != arguments.len()
                        || effects
                            .iter()
                            .any(|effect| !node.facts.effects().contains(effect))
                    {
                        return Err(GraphError::InvalidCall);
                    }
                    context
                        .compare_closed_types(
                            result,
                            node.facts.canonical_type(),
                            u16::from(self.target_pointer_width.bits()),
                            budget,
                        )
                        .map_err(|_| GraphError::InvalidCall)?;
                    for (parameter, argument) in parameters.iter().zip(arguments) {
                        let mode = match parameter.mode {
                            anvl_type::ParameterMode::Read => ParameterMode::Read,
                            anvl_type::ParameterMode::Write => ParameterMode::Inout,
                            anvl_type::ParameterMode::Take => ParameterMode::Take,
                        };
                        if mode != argument.mode
                            || (mode == ParameterMode::Inout) != argument.place.is_some()
                                && mode != ParameterMode::Take
                            || (!argument.projections.is_empty()
                                && (mode != ParameterMode::Inout || argument.place.is_none()))
                        {
                            return Err(GraphError::InvalidCall);
                        }
                        let actual_ty = if argument.projections.is_empty() {
                            self.nodes[argument.value.0 as usize]
                                .facts
                                .canonical_type()
                                .clone()
                        } else {
                            let mut current = self.nodes[argument.value.0 as usize]
                                .facts
                                .canonical_type()
                                .clone();
                            let width = u16::from(self.target_pointer_width.bits());
                            for step in &argument.projections {
                                current = match (step, current) {
                                    (
                                        PlaceProjection::Field(ordinal),
                                        CanonicalType::Nominal { symbol, arguments },
                                    ) => {
                                        let declaration = context
                                            .declaration(&symbol)
                                            .ok_or(GraphError::InvalidCall)?;
                                        let anvl_type::CheckedDeclarationShape::Record(fields) =
                                            declaration.shape()
                                        else {
                                            return Err(GraphError::InvalidCall);
                                        };
                                        let (_, template) = fields
                                            .get(*ordinal as usize)
                                            .ok_or(GraphError::InvalidCall)?;
                                        context
                                            .instantiate_closed_type(
                                                template, &arguments, width, budget,
                                            )
                                            .map_err(|_| GraphError::InvalidCall)?
                                    }
                                    (
                                        PlaceProjection::Index(index),
                                        CanonicalType::Array { element, .. },
                                    ) => {
                                        if self.nodes[index.0 as usize].facts.canonical_type()
                                            != &CanonicalType::Primitive(PrimitiveType::Usize)
                                        {
                                            return Err(GraphError::InvalidCall);
                                        }
                                        *element
                                    }
                                    _ => return Err(GraphError::InvalidCall),
                                };
                            }
                            current
                        };
                        context
                            .compare_closed_types(
                                &parameter.ty,
                                &actual_ty,
                                u16::from(self.target_pointer_width.bits()),
                                budget,
                            )
                            .map_err(|_| GraphError::InvalidCall)?;
                    }
                }
                _ => {}
            }
        }
        validate_acyclic(&self.nodes)?;
        validate_reachability(&self.nodes, &self.definitions)?;
        // Assign only validated local sites. Sort references during construction
        // so the finished graph keeps just one key per distinct binding.
        let mut sites = Vec::new();
        for (site, node) in self.nodes.iter().enumerate() {
            if let SemanticOp::LocalRead { binder } | SemanticOp::LocalWrite { binder, .. } =
                &node.operation
            {
                sites.try_reserve(1).map_err(|_| GraphError::Capacity)?;
                sites.push((site, binder));
            }
        }
        let mut local_keys = Vec::new();
        let mut local_slots = Vec::new();
        if let Some(&(last, _)) = sites.last() {
            local_slots
                .try_reserve_exact(last + 1)
                .map_err(|_| GraphError::Capacity)?;
            local_slots.resize(last + 1, 0);
            sites.sort_unstable_by(|a, b| a.1.cmp(b.1));
            for (site, binder) in sites {
                if local_keys.last() != Some(binder) {
                    local_keys
                        .try_reserve(1)
                        .map_err(|_| GraphError::Capacity)?;
                    local_keys.push(binder.clone());
                }
                local_slots[site] =
                    u32::try_from(local_keys.len() - 1).map_err(|_| GraphError::Capacity)?;
            }
        }
        let definition_indexes = self
            .definitions
            .iter()
            .enumerate()
            .map(|(index, definition)| {
                (
                    definition.subject.clone(),
                    DefinitionIndex::new(index as u32),
                )
            })
            .collect();
        Ok(ExecutableGraph {
            definition_indexes,
            local_keys,
            local_slots,
            nominal_context: self.nominal_context,
            schema: self.schema,
            nodes: self.nodes,
            definitions: self.definitions.into_boxed_slice(),
            entry,
            runtime_nominals: self.runtime_nominals,
            target_pointer_width: self.target_pointer_width,
        })
    }
}

/// Prove the compact operation's shape and Copy requirement at every length.
/// Ownership flags and an empty runtime payload are not Copy evidence.
pub fn validate_array_repeat_type(
    result: &CanonicalType,
    seed: &CanonicalType,
    length: u64,
    context: Option<&CheckedNominalContext>,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
) -> Result<(), AdmissionError> {
    budget.charge(1, false)?;
    let CanonicalType::Array {
        element,
        length: result_length,
    } = result
    else {
        return Err(AdmissionError::TypeMismatch);
    };
    if *result_length != length
        || (target == TargetPointerWidth::W32 && length > u64::from(u32::MAX))
    {
        return Err(AdmissionError::TypeMismatch);
    }
    if let Some(context) = context {
        let target = u16::from(target.bits());
        context.validate_closed_type(result, target, budget)?;
        context.compare_closed_types_at_depth(element, seed, target, budget, 2)?;
        return if context.is_copy_type_at_depth(seed, target, budget, 2)? {
            Ok(())
        } else {
            Err(AdmissionError::TypeMismatch)
        };
    }
    // Context-free compatibility is structural only. Visit one child at a time
    // so even a wide tuple cannot allocate a worklist before its fuel check.
    let mut pending = vec![(element.as_ref(), seed, 2usize, 0usize)];
    while let Some((left, right, depth, next)) = pending.pop() {
        if next == 0 {
            budget.charge(depth, false)?;
            budget.charge(depth, false)?;
        }
        let child = match (left, right) {
            (CanonicalType::Primitive(left), CanonicalType::Primitive(right))
                if left == right && *left != PrimitiveType::Text =>
            {
                None
            }
            (CanonicalType::Tuple(left), CanonicalType::Tuple(right))
                if left.len() == right.len() =>
            {
                left.get(next).zip(right.get(next))
            }
            (
                CanonicalType::Array {
                    element: left,
                    length: left_length,
                },
                CanonicalType::Array {
                    element: right,
                    length: right_length,
                },
            ) if left_length == right_length
                && (target != TargetPointerWidth::W32 || *left_length <= u64::from(u32::MAX)) =>
            {
                (next == 0).then_some((left.as_ref(), right.as_ref()))
            }
            _ => return Err(AdmissionError::TypeMismatch),
        };
        if let Some((child_left, child_right)) = child {
            pending.push((left, right, depth, next + 1));
            pending.push((child_left, child_right, depth + 1, 0));
        }
    }
    Ok(())
}

fn validate_operation(
    operation: &SemanticOp,
    definitions: &[ExecutableDefinition],
    runtime_nominals: Option<&RuntimeNominalSubjects>,
    target_pointer_width: TargetPointerWidth,
) -> Result<(), GraphError> {
    match operation {
        SemanticOp::TextQuery {
            operation, index, ..
        } if matches!(operation, TextQuery::ScalarAt { .. }) != index.is_some() => {
            return Err(GraphError::InvalidOperation);
        }
        SemanticOp::Literal(value)
            if !valid_runtime_value(value)
                || !runtime_value_matches_target(value, target_pointer_width) =>
        {
            return Err(GraphError::InvalidValue);
        }
        SemanticOp::Call {
            definition,
            arguments,
        } => {
            let definition = usize::try_from(definition.0)
                .ok()
                .and_then(|index| definitions.get(index))
                .ok_or(GraphError::InvalidCall)?;
            if definition.parameters.len() != arguments.len()
                || definition
                    .parameters
                    .iter()
                    .zip(arguments)
                    .any(|(parameter, argument)| parameter.mode != argument.mode)
                || arguments.iter().any(|argument| {
                    (argument.mode == ParameterMode::Inout && argument.place.is_none())
                        || (argument.mode == ParameterMode::Read && argument.place.is_some())
                        || (!argument.projections.is_empty()
                            && (argument.mode != ParameterMode::Inout || argument.place.is_none()))
                })
            {
                return Err(GraphError::InvalidCall);
            }
        }
        SemanticOp::ConstructRecord {
            field_count,
            fields_in_evaluation_order,
            ..
        } => {
            let field_count =
                usize::try_from(*field_count).map_err(|_| GraphError::InvalidOperation)?;
            let mut ordinals = fields_in_evaluation_order
                .iter()
                .map(|(ordinal, _)| *ordinal)
                .collect::<Vec<_>>();
            ordinals.sort_unstable();
            if ordinals.len() != field_count
                || ordinals
                    .iter()
                    .enumerate()
                    .any(|(expected, actual)| usize::try_from(*actual) != Ok(expected))
            {
                return Err(GraphError::InvalidOperation);
            }
        }
        SemanticOp::Match { arms, .. } => {
            for arm in arms {
                let mut binders = Vec::new();
                collect_pattern_binders(&arm.pattern, &mut binders);
                binders.sort();
                if binders.windows(2).any(|pair| pair[0] == pair[1]) {
                    return Err(GraphError::DuplicateBinder);
                }
            }
        }
        SemanticOp::Propagate { family, .. } => {
            let (success, failure) = match family {
                PropagationFamily::Option {
                    success_ordinal,
                    failure_ordinal,
                    ..
                }
                | PropagationFamily::Result {
                    success_ordinal,
                    failure_ordinal,
                    ..
                } => (*success_ordinal, *failure_ordinal),
            };
            if success == failure {
                return Err(GraphError::InvalidOperation);
            }
        }
        SemanticOp::Allocate {
            operation,
            arguments,
        } => {
            let expected = match operation {
                AllocationOperation::Box
                | AllocationOperation::TryBox
                | AllocationOperation::TextFromChar
                | AllocationOperation::TextClone
                | AllocationOperation::TryTextClone => 1,
                AllocationOperation::TextConcat | AllocationOperation::TryTextConcat => 2,
                AllocationOperation::TextSlice => 3,
            };
            if arguments.len() != expected {
                return Err(GraphError::InvalidOperation);
            }
            if operation.is_fallible() && runtime_nominals.is_none() {
                return Err(GraphError::InvalidOperation);
            }
        }
        SemanticOp::HostCall {
            capability,
            operation,
            ..
        } if capability.is_empty() || operation.is_empty() => {
            return Err(GraphError::InvalidOperation);
        }
        _ => {}
    }
    Ok(())
}

fn valid_runtime_value(root: &RuntimeValue) -> bool {
    let Some(shape) = root.checked_shape() else {
        return false;
    };
    if shape.maximum_depth > 256 || shape.elements > 1_000_000 || shape.bytes > 64 * 1024 * 1024 {
        return false;
    }
    let mut pending = vec![root];
    while let Some(value) = pending.pop() {
        match value {
            RuntimeValue::Signed { width, value } => {
                if matches!(width, IntegerWidth::Pointer32 | IntegerWidth::Pointer64)
                    || !signed_fits(*width, *value)
                {
                    return false;
                }
            }
            RuntimeValue::Unsigned { width, value } if !unsigned_fits(*width, *value) => {
                return false;
            }
            RuntimeValue::Tuple(values) | RuntimeValue::Array(values) => {
                pending.extend(values.iter());
            }
            RuntimeValue::Record { fields, .. } => pending.extend(fields.iter()),
            RuntimeValue::Variant { payload, .. } => {
                pending.extend(payload.iter().map(Box::as_ref));
            }
            RuntimeValue::LogicalBox { value, .. } => pending.push(value),
            _ => {}
        }
    }
    true
}

/// Visit the root at depth zero and children last-to-first, keeping only
/// the remaining siblings at each level. Scalars need no traversal allocation.
/// The third field counts fully inspected u8 children folded into an array
/// visit. Mixed arrays still yield every child, including malformed raw values.
/// A box is one node. Its content knows its own size.
fn value_nodes(root: &RuntimeValue) -> impl Iterator<Item = (&RuntimeValue, usize, usize)> {
    let mut siblings = std::slice::from_ref(root);
    let mut parents = Vec::new();
    std::iter::from_fn(move || {
        while siblings.is_empty() {
            siblings = parents.pop()?;
        }
        let (value, rest) = siblings.split_last()?;
        let depth = parents.len();
        siblings = rest;
        let children: &[RuntimeValue] = match value {
            RuntimeValue::Array(values)
                if values.iter().rev().all(|child| {
                    matches!(
                        child,
                        RuntimeValue::Unsigned {
                            width: IntegerWidth::W8,
                            value: 0..=255
                        }
                    )
                }) =>
            {
                return Some((value, depth, values.len()));
            }
            RuntimeValue::Tuple(values) | RuntimeValue::Array(values) => values,
            RuntimeValue::Record { fields, .. } => fields,
            RuntimeValue::Variant { payload, .. } => {
                payload.as_deref().map_or(&[], std::slice::from_ref)
            }
            _ => &[],
        };
        if !children.is_empty() {
            parents.push(rest);
            siblings = children;
        }
        Some((value, depth, 0))
    })
}

fn required_target(value: &RuntimeValue) -> Option<TargetPointerWidth> {
    match value {
        RuntimeValue::Function { target, .. } => Some(*target),
        RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer32,
            ..
        } => Some(TargetPointerWidth::W32),
        RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer64,
            ..
        } => Some(TargetPointerWidth::W64),
        _ => None,
    }
}

fn runtime_value_matches_target(root: &RuntimeValue, target: TargetPointerWidth) -> bool {
    value_nodes(root).all(|(value, _, _)| match value {
        RuntimeValue::LogicalBox { value, .. } => value.size().valid(target),
        _ => required_target(value).is_none_or(|width| width == target),
    })
}

/// The only contextual function conversion in EFF-003: identical signature,
/// with the caller's closed effect set permitting every target effect.
pub fn function_signatures_compatible(actual: &CanonicalType, view: &CanonicalType) -> bool {
    matches!((actual, view), (
        CanonicalType::Function { parameters: ap, result: ar, effects: ae },
        CanonicalType::Function { parameters: vp, result: vr, effects: ve }
    ) if ap == vp && ar == vr && ae.iter().all(|effect| ve.contains(effect)))
}

fn validate_reachability(
    nodes: &[ExecutableNode],
    definitions: &[ExecutableDefinition],
) -> Result<(), GraphError> {
    let mut seen = vec![false; nodes.len()];
    let mut pending = definitions
        .iter()
        .flat_map(|definition| {
            std::iter::once(definition.body)
                .chain(definition.requires.iter().copied())
                .chain(definition.ensures.iter().copied())
        })
        .collect::<Vec<_>>();
    while let Some(index) = pending.pop() {
        let index = usize::try_from(index.0).map_err(|_| GraphError::InvalidNodeIndex)?;
        if seen[index] {
            continue;
        }
        seen[index] = true;
        pending.extend(nodes[index].operation.child_indexes());
    }
    if seen.iter().any(|seen| !seen) {
        return Err(GraphError::UnreachableNode);
    }
    Ok(())
}

fn operation_binders(operation: &SemanticOp) -> impl Iterator<Item = &BinderId> {
    let mut binders = Vec::new();
    match operation {
        SemanticOp::LocalRead { binder }
        | SemanticOp::LocalWrite { binder, .. }
        | SemanticOp::IndexWrite { binder, .. }
        | SemanticOp::ProjectedWrite { binder, .. }
        | SemanticOp::Let { binder, .. }
        | SemanticOp::Move { binder }
        | SemanticOp::Drop { binder }
        | SemanticOp::ReplaceDrop { binder, .. } => binders.push(binder),
        SemanticOp::Call { arguments, .. } | SemanticOp::IndirectCall { arguments, .. } => {
            binders.extend(arguments.iter().filter_map(CallArgument::place));
        }
        SemanticOp::Match { arms, .. } => {
            for arm in arms {
                collect_pattern_binders(&arm.pattern, &mut binders);
            }
        }
        SemanticOp::For { binder, .. } => binders.extend(binder),
        _ => {}
    }
    binders.into_iter()
}

fn collect_pattern_binders<'pattern>(
    pattern: &'pattern CheckedPattern,
    output: &mut Vec<&'pattern BinderId>,
) {
    let mut pending = vec![pattern];
    while let Some(pattern) = pending.pop() {
        match pattern {
            CheckedPattern::Bind(binder) => output.push(binder),
            CheckedPattern::Tuple(patterns) => pending.extend(patterns.iter()),
            CheckedPattern::Record {
                fields_by_ordinal, ..
            } => pending.extend(fields_by_ordinal.iter().map(|(_, pattern)| pattern)),
            CheckedPattern::Variant { payload, .. } => {
                pending.extend(payload.iter().map(Box::as_ref))
            }
            CheckedPattern::Wildcard | CheckedPattern::Literal(_) => {}
        }
    }
}

fn validate_acyclic(nodes: &[ExecutableNode]) -> Result<(), GraphError> {
    let mut colors = vec![0_u8; nodes.len()];
    for root in 0..nodes.len() {
        if colors[root] != 0 {
            continue;
        }
        let mut stack = vec![(root, false)];
        while let Some((index, exiting)) = stack.pop() {
            if exiting {
                colors[index] = 2;
                continue;
            }
            match colors[index] {
                1 => return Err(GraphError::ExpressionCycle),
                2 => continue,
                _ => {}
            }
            colors[index] = 1;
            stack.push((index, true));
            for child in nodes[index].operation.child_indexes().rev() {
                let child = usize::try_from(child.0).map_err(|_| GraphError::InvalidNodeIndex)?;
                if colors[child] == 1 {
                    return Err(GraphError::ExpressionCycle);
                }
                if colors[child] == 0 {
                    stack.push((child, false));
                }
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocationResponse {
    Success,
    Failure,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllocationRequest {
    ordinal: u64,
    operation: AllocationOperation,
    fallible: bool,
    logical_extent: u64,
}

impl AllocationRequest {
    pub const fn ordinal(&self) -> u64 {
        self.ordinal
    }

    pub const fn operation(&self) -> AllocationOperation {
        self.operation
    }

    pub const fn fallible(&self) -> bool {
        self.fallible
    }

    pub const fn logical_extent(&self) -> u64 {
        self.logical_extent
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllocationTranscriptEntry {
    request: AllocationRequest,
    response: AllocationResponse,
}

impl AllocationTranscriptEntry {
    pub const fn new(
        ordinal: u64,
        operation: AllocationOperation,
        logical_extent: u64,
        response: AllocationResponse,
    ) -> Self {
        Self {
            request: AllocationRequest {
                ordinal,
                operation,
                fallible: operation.is_fallible(),
                logical_extent,
            },
            response,
        }
    }

    pub fn request(&self) -> &AllocationRequest {
        &self.request
    }

    pub const fn response(&self) -> AllocationResponse {
        self.response
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HostResponse {
    Value(RuntimeValue),
}

#[derive(Clone, Debug, PartialEq)]
pub struct HostRequest {
    ordinal: u64,
    capability: Box<str>,
    operation: Box<str>,
    arguments: Box<[RuntimeValue]>,
}

impl HostRequest {
    pub const fn ordinal(&self) -> u64 {
        self.ordinal
    }

    pub fn capability(&self) -> &str {
        &self.capability
    }

    pub fn operation(&self) -> &str {
        &self.operation
    }

    pub fn arguments(&self) -> &[RuntimeValue] {
        &self.arguments
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HostTranscriptEntry {
    request: HostRequest,
    response: HostResponse,
}

impl HostTranscriptEntry {
    pub fn new(
        ordinal: u64,
        capability: &str,
        operation: &str,
        arguments: impl IntoIterator<Item = RuntimeValue>,
        response: HostResponse,
    ) -> Self {
        Self {
            request: HostRequest {
                ordinal,
                capability: capability.into(),
                operation: operation.into(),
                arguments: arguments.into_iter().collect(),
            },
            response,
        }
    }

    pub fn request(&self) -> &HostRequest {
        &self.request
    }

    pub fn response(&self) -> &HostResponse {
        &self.response
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MachineLimits {
    transitions: u64,
    frames: usize,
    continuations: usize,
    locals: usize,
    heap_objects: usize,
    value_bytes: usize,
    value_elements: usize,
    value_depth: usize,
    trace_events: usize,
    allocator_requests: usize,
    host_requests: usize,
    report_frames: usize,
}

impl MachineLimits {
    /// Cumulative work limits for local development, not resident memory or
    /// permission to run without a supervisor. Services keep their own limits.
    pub const fn development() -> Self {
        Self::generous()
            .with_transitions(1_000_000_000)
            .with_value_elements(1_000_000_000)
            .with_value_bytes(2_000_000_000)
            .with_heap_objects(1_000_000)
            .with_trace_events(1_000_000)
            .with_allocator_requests(1_000_000)
    }

    pub const fn generous() -> Self {
        Self {
            transitions: 1_000_000,
            frames: 16_384,
            continuations: 65_536,
            locals: 65_536,
            heap_objects: 65_536,
            value_bytes: 64 * 1024 * 1024,
            value_elements: 1_000_000,
            value_depth: 256,
            trace_events: 65_536,
            allocator_requests: 65_536,
            host_requests: 65_536,
            report_frames: 4_096,
        }
    }

    pub const fn with_transitions(mut self, transitions: u64) -> Self {
        self.transitions = transitions;
        self
    }

    pub const fn with_frames(mut self, frames: usize) -> Self {
        self.frames = frames;
        self
    }

    pub const fn with_continuations(mut self, continuations: usize) -> Self {
        self.continuations = continuations;
        self
    }

    pub const fn with_locals(mut self, locals: usize) -> Self {
        self.locals = locals;
        self
    }

    pub const fn with_heap_objects(mut self, heap_objects: usize) -> Self {
        self.heap_objects = heap_objects;
        self
    }

    pub const fn with_value_bytes(mut self, value_bytes: usize) -> Self {
        self.value_bytes = value_bytes;
        self
    }

    pub const fn with_value_elements(mut self, value_elements: usize) -> Self {
        self.value_elements = value_elements;
        self
    }

    pub const fn with_value_depth(mut self, value_depth: usize) -> Self {
        self.value_depth = value_depth;
        self
    }

    pub const fn with_trace_events(mut self, trace_events: usize) -> Self {
        self.trace_events = trace_events;
        self
    }

    pub const fn with_allocator_requests(mut self, allocator_requests: usize) -> Self {
        self.allocator_requests = allocator_requests;
        self
    }

    pub const fn with_host_requests(mut self, host_requests: usize) -> Self {
        self.host_requests = host_requests;
        self
    }

    pub const fn with_report_frames(mut self, report_frames: usize) -> Self {
        self.report_frames = report_frames;
        self
    }

    pub const fn transitions(&self) -> u64 {
        self.transitions
    }

    pub const fn frames(&self) -> usize {
        self.frames
    }

    pub const fn continuations(&self) -> usize {
        self.continuations
    }

    pub const fn locals(&self) -> usize {
        self.locals
    }

    pub const fn heap_objects(&self) -> usize {
        self.heap_objects
    }

    pub const fn value_bytes(&self) -> usize {
        self.value_bytes
    }

    pub const fn value_elements(&self) -> usize {
        self.value_elements
    }

    pub const fn value_depth(&self) -> usize {
        self.value_depth
    }

    pub const fn trace_events(&self) -> usize {
        self.trace_events
    }

    pub const fn allocator_requests(&self) -> usize {
        self.allocator_requests
    }

    pub const fn host_requests(&self) -> usize {
        self.host_requests
    }

    pub const fn report_frames(&self) -> usize {
        self.report_frames
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InvalidInput {
    AllocatorOrdinal,
    HostOrdinal,
    MissingAllocatorResponse,
    ExtraAllocatorResponse,
    AllocatorRequestMismatch,
    MissingHostResponse,
    ExtraHostResponse,
    HostRequestMismatch,
    UnknownBinder,
    TypeMismatch,
    InvalidAllocationArguments,
    ValueSizeOverflow,
    ValueDepth,
    ValueElements,
}

impl fmt::Display for InvalidInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl Error for InvalidInput {}

#[derive(Clone, Debug, PartialEq)]
pub struct MachineInput {
    admission: Option<Arc<admission::InputAdmission>>,
    arguments: Box<[RuntimeValue]>,
    allocator: Box<[AllocationTranscriptEntry]>,
    host: Box<[HostTranscriptEntry]>,
    limits: MachineLimits,
    sufficient_resources: bool,
}

impl MachineInput {
    pub fn new(
        arguments: impl IntoIterator<Item = RuntimeValue>,
        allocator: impl IntoIterator<Item = AllocationTranscriptEntry>,
        host: impl IntoIterator<Item = HostTranscriptEntry>,
        limits: MachineLimits,
    ) -> Result<Self, InvalidInput> {
        let arguments = arguments.into_iter().collect::<Vec<_>>();
        let allocator = allocator.into_iter().collect::<Vec<_>>();
        if allocator
            .iter()
            .enumerate()
            .any(|(index, entry)| entry.request.ordinal != index as u64)
        {
            return Err(InvalidInput::AllocatorOrdinal);
        }
        let host = host.into_iter().collect::<Vec<_>>();
        if host
            .iter()
            .enumerate()
            .any(|(index, entry)| entry.request.ordinal != index as u64)
        {
            return Err(InvalidInput::HostOrdinal);
        }
        for value in &arguments {
            validate_input_value(value, limits)?;
        }
        for entry in &host {
            for value in entry.request.arguments.iter() {
                validate_input_value(value, limits)?;
            }
            let HostResponse::Value(value) = &entry.response;
            validate_input_value(value, limits)?;
        }
        Ok(Self {
            admission: None,
            arguments: arguments.into_boxed_slice(),
            allocator: allocator.into_boxed_slice(),
            host: host.into_boxed_slice(),
            limits,
            sufficient_resources: false,
        })
    }

    pub fn arguments(&self) -> &[RuntimeValue] {
        &self.arguments
    }

    pub fn allocator(&self) -> &[AllocationTranscriptEntry] {
        &self.allocator
    }

    /// Supply successful infallible allocations within the existing machine limits.
    /// Explicit transcript entries and fallible allocations retain strict replay.
    pub fn with_sufficient_resources(mut self) -> Self {
        self.sufficient_resources = true;
        self
    }

    pub const fn sufficient_resources(&self) -> bool {
        self.sufficient_resources
    }

    pub fn host(&self) -> &[HostTranscriptEntry] {
        &self.host
    }

    pub const fn limits(&self) -> MachineLimits {
        self.limits
    }
}

fn validate_input_value(value: &RuntimeValue, limits: MachineLimits) -> Result<(), InvalidInput> {
    let shape = value
        .checked_shape()
        .ok_or(InvalidInput::ValueSizeOverflow)?;
    if shape.maximum_depth > limits.value_depth {
        return Err(InvalidInput::ValueDepth);
    }
    if shape.elements > limits.value_elements {
        return Err(InvalidInput::ValueElements);
    }
    if shape.bytes > limits.value_bytes {
        return Err(InvalidInput::ValueSizeOverflow);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceAbort {
    OutOfMemory,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PanicInfo {
    definition: DigestDescriptor,
    node: NodeSubject,
    payload: PanicPayload,
}

impl PanicInfo {
    pub const fn new(
        definition: DigestDescriptor,
        node: NodeSubject,
        payload: PanicPayload,
    ) -> Self {
        Self {
            definition,
            node,
            payload,
        }
    }

    pub fn definition(&self) -> &DigestDescriptor {
        &self.definition
    }

    pub fn node(&self) -> &NodeSubject {
        &self.node
    }

    pub fn payload(&self) -> &PanicPayload {
        &self.payload
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Return(RuntimeValue),
    Panic(PanicInfo),
    ResourceAbort(ResourceAbort),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvaluationLimit {
    Transitions,
    Frames,
    Continuations,
    Locals,
    HeapObjects,
    ValueBytes,
    ValueElements,
    ValueDepth,
    TraceEvents,
    AllocatorRequests,
    HostRequests,
    ReportFrames,
    CounterOverflow,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HostEvent {
    request: HostRequest,
    response: RuntimeValue,
}

impl HostEvent {
    pub const fn new(request: HostRequest, response: RuntimeValue) -> Self {
        Self { request, response }
    }

    pub fn request(&self) -> &HostRequest {
        &self.request
    }

    pub fn response(&self) -> &RuntimeValue {
        &self.response
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditCounters {
    array_write_copies: u64,
    transitions: u64,
    maximum_continuations: usize,
    maximum_locals: usize,
    maximum_call_frames: usize,
    heap_objects: usize,
    value_bytes: usize,
    value_elements: usize,
    drops: Box<[BinderId]>,
    temporary_drops: Box<[NodeSubject]>,
}

impl AuditCounters {
    /// Physical copies caused by element writes, separate from logical charges.
    pub const fn array_write_copies(&self) -> u64 {
        self.array_write_copies
    }
    pub const fn transitions(&self) -> u64 {
        self.transitions
    }

    pub fn drops(&self) -> &[BinderId] {
        &self.drops
    }

    pub fn temporary_drops(&self) -> &[NodeSubject] {
        &self.temporary_drops
    }

    pub const fn maximum_continuations(&self) -> usize {
        self.maximum_continuations
    }

    pub const fn maximum_locals(&self) -> usize {
        self.maximum_locals
    }

    pub const fn maximum_call_frames(&self) -> usize {
        self.maximum_call_frames
    }

    pub const fn heap_objects(&self) -> usize {
        self.heap_objects
    }

    pub const fn value_bytes(&self) -> usize {
        self.value_bytes
    }

    pub const fn value_elements(&self) -> usize {
        self.value_elements
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    complete: bool,
    outcome: Option<Outcome>,
    limit: Option<EvaluationLimit>,
    invalid: Option<InvalidInput>,
    host_events: Box<[HostEvent]>,
    allocation_events: Box<[AllocationTranscriptEntry]>,
    inout_outputs: Box<[RuntimeValue]>,
    audit: AuditCounters,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SemanticObservation {
    complete: bool,
    outcome: Option<Outcome>,
    limit: Option<EvaluationLimit>,
    invalid: Option<InvalidInput>,
    host_events: Box<[HostEvent]>,
    allocation_events: Box<[AllocationTranscriptEntry]>,
    inout_outputs: Box<[RuntimeValue]>,
}

impl SemanticObservation {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        complete: bool,
        outcome: Option<Outcome>,
        limit: Option<EvaluationLimit>,
        invalid: Option<InvalidInput>,
        host_events: impl IntoIterator<Item = HostEvent>,
        allocation_events: impl IntoIterator<Item = AllocationTranscriptEntry>,
        inout_outputs: impl IntoIterator<Item = RuntimeValue>,
    ) -> Self {
        Self {
            complete,
            outcome,
            limit,
            invalid,
            host_events: host_events.into_iter().collect(),
            allocation_events: allocation_events.into_iter().collect(),
            inout_outputs: inout_outputs.into_iter().collect(),
        }
    }

    pub const fn complete(&self) -> bool {
        self.complete
    }

    pub fn outcome(&self) -> Option<&Outcome> {
        self.outcome.as_ref()
    }

    pub const fn limit(&self) -> Option<EvaluationLimit> {
        self.limit
    }

    pub fn invalid(&self) -> Option<&InvalidInput> {
        self.invalid.as_ref()
    }

    pub fn host_events(&self) -> &[HostEvent] {
        &self.host_events
    }

    pub fn allocation_events(&self) -> &[AllocationTranscriptEntry] {
        &self.allocation_events
    }

    pub fn inout_outputs(&self) -> &[RuntimeValue] {
        &self.inout_outputs
    }
}

impl Observation {
    /// Transfer semantic evidence without cloning payloads or event buffers.
    /// Like `semantic_observation`, this omits interpreter audit counters and
    /// establishes neither typed admissibility nor authentic external effects.
    pub fn into_semantic_observation(self) -> SemanticObservation {
        SemanticObservation {
            complete: self.complete,
            outcome: self.outcome,
            limit: self.limit,
            invalid: self.invalid,
            host_events: self.host_events,
            allocation_events: self.allocation_events,
            inout_outputs: self.inout_outputs,
        }
    }

    pub fn semantic_observation(&self) -> SemanticObservation {
        SemanticObservation::new(
            self.complete,
            self.outcome.clone(),
            self.limit,
            self.invalid.clone(),
            self.host_events.clone(),
            self.allocation_events.clone(),
            self.inout_outputs.clone(),
        )
    }

    pub const fn complete(&self) -> bool {
        self.complete
    }

    pub fn outcome(&self) -> Option<&Outcome> {
        self.outcome.as_ref()
    }

    pub const fn limit(&self) -> Option<EvaluationLimit> {
        self.limit
    }

    pub fn invalid(&self) -> Option<&InvalidInput> {
        self.invalid.as_ref()
    }

    pub fn host_events(&self) -> &[HostEvent] {
        &self.host_events
    }

    pub fn allocation_events(&self) -> &[AllocationTranscriptEntry] {
        &self.allocation_events
    }

    pub fn inout_outputs(&self) -> &[RuntimeValue] {
        &self.inout_outputs
    }

    pub const fn audit(&self) -> &AuditCounters {
        &self.audit
    }
}

#[derive(Clone, Debug)]
enum Signal {
    Value(RuntimeValue),
    Return(RuntimeValue),
    Break(RuntimeValue),
    Continue,
    Panic(PanicInfo),
    ResourceAbort(ResourceAbort),
    Limit(EvaluationLimit),
    Invalid(InvalidInput),
}

#[derive(Clone, Debug)]
enum MatchValue {
    Owned(RuntimeValue),
    Place(BinderId),
}

#[derive(Clone, Debug)]
enum Continuation<'graph> {
    Unbox,
    ProjectedReadIndex {
        base: StoredValue,
        path: Vec<ValueProjection>,
        subject: NodeSubject,
    },
    ProjectedWriteValue {
        binder: BinderId,
        projections: &'graph [PlaceProjection],
        subject: NodeSubject,
    },
    ProjectedWriteIndex {
        binder: BinderId,
        projections: &'graph [PlaceProjection],
        next: usize,
        path: Vec<ValueProjection>,
        value: RuntimeValue,
        subject: NodeSubject,
    },
    IndexWriteValue {
        binder: BinderId,
        index: NodeIndex,
        subject: NodeSubject,
    },
    IndexWriteIndex {
        binder: BinderId,
        value: RuntimeValue,
        subject: NodeSubject,
    },
    Convert {
        conversion: NumericConversion,
        subject: NodeSubject,
    },
    Unary {
        operator: UnaryOperator,
        subject: NodeSubject,
    },
    PanicExplicit {
        subject: NodeSubject,
    },
    BinaryLeft {
        operator: BinaryOperator,
        right: NodeIndex,
        subject: NodeSubject,
    },
    BinaryRight {
        operator: BinaryOperator,
        left: RuntimeValue,
        subject: NodeSubject,
    },
    ShortCircuitLeft {
        operator: ShortCircuitOperator,
        right: NodeIndex,
    },
    IfCondition {
        then_node: NodeIndex,
        else_node: NodeIndex,
    },
    Block {
        statements: &'graph [NodeIndex],
        next: usize,
        tail: Option<NodeIndex>,
    },
    LetInitializer {
        binder: BinderId,
        body: NodeIndex,
        affine: bool,
    },
    LetScope {
        binder: BinderId,
        previous: Option<StoredValue>,
        affine: bool,
    },
    LocalWrite {
        slot: u32,
    },
    ReplaceDrop {
        binder: BinderId,
    },
    LoopBody {
        body: NodeIndex,
    },
    WhileCondition {
        condition: NodeIndex,
        body: NodeIndex,
    },
    WhileBody {
        condition: NodeIndex,
        body: NodeIndex,
    },
    ForStart {
        binder: Option<&'graph BinderId>,
        end: NodeIndex,
        body: NodeIndex,
    },
    ForEnd {
        binder: Option<&'graph BinderId>,
        start: RuntimeValue,
        body: NodeIndex,
    },
    ForBody {
        binder: Option<&'graph BinderId>,
        at: RuntimeValue,
        end: RuntimeValue,
        body: NodeIndex,
    },
    BreakValue,
    Return,
    CallArguments {
        definition: DefinitionIndex,
        arguments: &'graph [CallArgument],
        next: usize,
        values: Vec<StoredValue>,
        paths: Vec<Option<Box<[ValueProjection]>>>,
        subject: NodeSubject,
    },
    CallArgumentIndex {
        definition: DefinitionIndex,
        arguments: &'graph [CallArgument],
        arg_index: usize,
        proj_next: usize,
        path: Vec<ValueProjection>,
        values: Vec<StoredValue>,
        paths: Vec<Option<Box<[ValueProjection]>>>,
        subject: NodeSubject,
    },
    CallCallee {
        arguments: &'graph [CallArgument],
        subject: NodeSubject,
    },
    FunctionView {
        signature: CanonicalType,
    },
    CallScope {
        saved: Vec<(BinderId, Option<StoredValue>)>,
        inout: Vec<(BinderId, BinderId, Box<[ValueProjection]>)>,
        ensures: &'graph [NodeIndex],
        result_binder: Option<BinderId>,
    },
    ContractSequence {
        contracts: &'graph [NodeIndex],
        next: usize,
        body: NodeIndex,
    },
    EnsureSequence {
        contracts: &'graph [NodeIndex],
        next: usize,
        result: RuntimeValue,
        result_binder: BinderId,
        previous_result: Option<StoredValue>,
        saved: Vec<(BinderId, Option<StoredValue>)>,
        inout: Vec<(BinderId, BinderId, Box<[ValueProjection]>)>,
    },
    AggregateElements {
        tuple: bool,
        elements: &'graph [NodeIndex],
        next: usize,
        values: Vec<RuntimeValue>,
    },
    ArrayRepeat {
        length: u64,
    },
    IndexBase {
        index: NodeIndex,
        subject: NodeSubject,
    },
    IndexValue {
        base: RuntimeValue,
        subject: NodeSubject,
    },
    IndexLocalValue {
        binder: BinderId,
        slot: usize,
        subject: NodeSubject,
    },
    IndexSnapshotValue {
        base: StoredValue,
        subject: NodeSubject,
    },
    Propagate {
        family: PropagationFamily,
    },
    Contract {
        phase: ContractPhase,
        ordinal: u32,
        subject: NodeSubject,
    },
    Assert {
        subject: NodeSubject,
    },
    RecordFields {
        definition: DigestDescriptor,
        field_count: u32,
        fields: &'graph [(u32, NodeIndex)],
        next: usize,
        values: Vec<(u32, RuntimeValue)>,
    },
    ProjectField {
        field_ordinal: u32,
    },
    VariantPayload {
        definition: DigestDescriptor,
        variant_ordinal: u32,
    },
    MatchScrutinee {
        arms: &'graph [MatchArm],
        place: Option<BinderId>,
    },
    MatchScope {
        saved: Vec<(BinderId, Option<StoredValue>)>,
    },
    MatchGuard {
        scrutinee: MatchValue,
        arms: &'graph [MatchArm],
        next: usize,
        body: NodeIndex,
        saved: Vec<(BinderId, Option<StoredValue>)>,
    },
    HostArguments {
        capability: Box<str>,
        operation: Box<str>,
        arguments: &'graph [NodeIndex],
        next: usize,
        values: Vec<RuntimeValue>,
    },
    TextQueryText {
        operation: TextQuery,
        index: Option<NodeIndex>,
    },
    TextQueryIndex {
        operation: TextQuery,
        text: StoredValue,
    },
    AllocationArguments {
        operation: AllocationOperation,
        arguments: &'graph [NodeIndex],
        next: usize,
        values: Vec<RuntimeValue>,
    },
    SliceText {
        start: NodeIndex,
        end: NodeIndex,
    },
    SliceStart {
        text: StoredValue,
        end: NodeIndex,
    },
    SliceEnd {
        text: StoredValue,
        start: RuntimeValue,
    },
}

/// Logical value accounting; physical sharing never determines a charge.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ReferenceCostPolicy {
    #[default]
    Legacy,
    /// One root charge for an already-borrowed literal/local index base; selected
    /// values and all other paths retain their proportional legacy charges.
    BorrowedIndexV1,
    /// Element access charges one element; scope forwarding moves without charge.
    /// Whole-value reads retain their proportional copy charge.
    ElementChargeV2,
    /// As `ElementChargeV2`, but what is not copied charges one element: an
    /// argument that is only read, a text that is asked for its length or for one
    /// character, and a box, whose content was charged when it was made.
    LentOnceV3,
}

impl ReferenceCostPolicy {
    pub const fn charges_elements(self) -> bool {
        matches!(self, Self::ElementChargeV2 | Self::LentOnceV3)
    }
}

pub struct Interpreter<'graph> {
    graph: &'graph ExecutableGraph,
    input: MachineInput,
    cost_policy: ReferenceCostPolicy,
}

impl<'graph> Interpreter<'graph> {
    /// Require a context/function-bound typed input. Executable graph admission
    /// remains a separate obligation during migration from the legacy API.
    pub fn new_with_admitted_input(
        graph: &'graph ExecutableGraph,
        input: MachineInput,
    ) -> Result<Self, anvl_semantic::AdmissionError> {
        let context = graph
            .nominal_context()
            .ok_or(anvl_semantic::AdmissionError::ContextMismatch)?;
        let entry = &graph.definitions[graph.entry.0 as usize];
        input.check_admission(&context, entry.subject(), graph.target_pointer_width())?;
        Ok(Self::new(graph, input))
    }

    pub const fn new(graph: &'graph ExecutableGraph, input: MachineInput) -> Self {
        Self {
            graph,
            input,
            cost_policy: ReferenceCostPolicy::Legacy,
        }
    }

    /// Opt in explicitly; legacy remains the default for all existing callers.
    pub const fn with_cost_policy(mut self, policy: ReferenceCostPolicy) -> Self {
        self.cost_policy = policy;
        self
    }

    pub fn run(self) -> Observation {
        Machine::new(self.graph, self.input, self.cost_policy).run()
    }

    /// Experimental callback boundary, not a host grant or containment proof.
    /// The trusted caller must validate each request and response before resumption.
    pub fn run_with_host(
        self,
        host: &mut impl FnMut(&HostRequest) -> Result<HostResponse, InvalidInput>,
    ) -> LiveObservation {
        let mut audit = live::LiveAudit::default();
        let mut machine = Machine::new(self.graph, self.input, self.cost_policy);
        // Never silently discard a supplied replay transcript to run effects.
        let observation = if machine.host.is_empty() {
            machine.live = Some(LiveHost {
                dispatch: host,
                audit: &mut audit,
            });
            machine.run()
        } else {
            machine.finish(Signal::Invalid(InvalidInput::ExtraHostResponse))
        };
        LiveObservation::new(observation, audit.finish())
    }
}

struct LiveHost<'host> {
    dispatch: &'host mut dyn FnMut(&HostRequest) -> Result<HostResponse, InvalidInput>,
    audit: &'host mut live::LiveAudit,
}

struct Machine<'graph, 'host> {
    graph: &'graph ExecutableGraph,
    allocator: Box<[AllocationTranscriptEntry]>,
    allocator_cursor: usize,
    sufficient_resources: bool,
    allocation_events: Vec<AllocationTranscriptEntry>,
    host: Box<[HostTranscriptEntry]>,
    host_cursor: usize,
    host_events: Vec<HostEvent>,
    live: Option<LiveHost<'host>>,
    limits: MachineLimits,
    environment: Environment<'graph>,
    cost_policy: ReferenceCostPolicy,
    input_argument_count: usize,
    entry_inout: Box<[BinderId]>,
    continuations: Vec<Continuation<'graph>>,
    drops: Vec<BinderId>,
    temporary_drops: Vec<NodeSubject>,
    counters: MachineCounters,
}

#[derive(Clone, Copy, Debug, Default)]
struct MachineCounters {
    transitions: u64,
    maximum_continuations: usize,
    maximum_locals: usize,
    heap_objects: usize,
    value_bytes: usize,
    value_elements: usize,
    call_frames: usize,
    maximum_call_frames: usize,
}

impl<'graph, 'host> Machine<'graph, 'host> {
    fn new(
        graph: &'graph ExecutableGraph,
        input: MachineInput,
        cost_policy: ReferenceCostPolicy,
    ) -> Self {
        let entry = &graph.definitions[graph.entry.0 as usize];
        let input_argument_count = input.arguments.len();
        let mut environment = Environment::new(&graph.local_keys, input.limits.locals);
        for (parameter, argument) in entry.parameters.iter().zip(input.arguments) {
            environment.insert(parameter.binder.clone(), argument);
        }
        let entry_inout = entry
            .parameters
            .iter()
            .filter(|parameter| parameter.mode == ParameterMode::Inout)
            .map(|parameter| parameter.binder.clone())
            .collect();
        Self {
            graph,
            allocator: input.allocator,
            allocator_cursor: 0,
            sufficient_resources: input.sufficient_resources,
            allocation_events: Vec::new(),
            host: input.host,
            host_cursor: 0,
            host_events: Vec::new(),
            live: None,
            limits: input.limits,
            environment,
            cost_policy,
            input_argument_count,
            entry_inout,
            continuations: Vec::new(),
            drops: Vec::new(),
            temporary_drops: Vec::new(),
            counters: MachineCounters {
                maximum_locals: entry.parameters.len(),
                ..MachineCounters::default()
            },
        }
    }

    fn run(mut self) -> Observation {
        let entry = &self.graph.definitions[self.graph.entry.0 as usize];
        if entry.parameters.len() != self.input_argument_count {
            return self.finish(Signal::Invalid(InvalidInput::TypeMismatch));
        }
        if self
            .environment
            .values()
            .any(|value| !runtime_value_matches_target(value, self.graph.target_pointer_width))
        {
            return self.finish(Signal::Invalid(InvalidInput::TypeMismatch));
        }
        if self.environment.len() > self.limits.locals {
            return self.finish(Signal::Limit(EvaluationLimit::Locals));
        }
        let body = entry.body;
        let requires = &entry.requires;
        let ensures = &entry.ensures;
        let result_binder = entry.result_binder.clone();
        if let Err(limit) = self.push(Continuation::CallScope {
            saved: Vec::new(),
            inout: Vec::new(),
            ensures,
            result_binder,
        }) {
            return self.finish(Signal::Limit(limit));
        }
        let mut control = if let Some(first) = requires.first().copied() {
            if let Err(limit) = self.push(Continuation::ContractSequence {
                contracts: requires,
                next: 1,
                body,
            }) {
                return self.finish(Signal::Limit(limit));
            }
            Some(first)
        } else {
            Some(body)
        };
        let mut signal = None;
        loop {
            if self
                .live
                .as_ref()
                .is_some_and(|live| live.audit.summary.counter_overflow)
            {
                return self.finish(Signal::Limit(EvaluationLimit::CounterOverflow));
            }
            if let Some(index) = control.take() {
                if let Err(limit) = self.charge_transition() {
                    signal = Some(Signal::Limit(limit));
                    continue;
                }
                match self.enter(index) {
                    Step::Control(next) => control = Some(next),
                    Step::Signal(next) => signal = Some(next),
                }
                continue;
            }

            let current = signal
                .take()
                .expect("machine always has control or a signal");
            if !matches!(current, Signal::Value(_)) {
                if let Signal::Return(value) = current {
                    match self.catch_return(value) {
                        Ok(Step::Control(next)) => control = Some(next),
                        Ok(Step::Signal(next)) => signal = Some(next),
                        Err(value) => return self.finish(Signal::Value(value)),
                    }
                    continue;
                }
                if matches!(current, Signal::Break(_) | Signal::Continue) {
                    match self.catch_loop(current) {
                        Step::Control(next) => control = Some(next),
                        Step::Signal(next) => signal = Some(next),
                    }
                    continue;
                }
                if matches!(current, Signal::Panic(_)) {
                    self.unwind_panic();
                } else if matches!(current, Signal::ResourceAbort(_)) {
                    self.commit_abrupt_inout();
                }
                return self.finish(current);
            }
            let Signal::Value(value) = current else {
                unreachable!()
            };
            let Some(continuation) = self.continuations.pop() else {
                return self.finish(Signal::Value(value));
            };
            match self.resume(continuation, value) {
                Step::Control(next) => control = Some(next),
                Step::Signal(next) => signal = Some(next),
            }
        }
    }

    fn enter(&mut self, site: NodeIndex) -> Step {
        let node = &self.graph.nodes[site.0 as usize];
        match &node.operation {
            SemanticOp::ProjectedWrite {
                binder,
                value,
                projections,
            } => self
                .push(Continuation::ProjectedWriteValue {
                    binder: binder.clone(),
                    projections,
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*value),
                ),
            SemanticOp::IndexWrite {
                binder,
                value,
                index,
            } => self
                .push(Continuation::IndexWriteValue {
                    binder: binder.clone(),
                    index: *index,
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*value),
                ),
            SemanticOp::Literal(value) => self.value(value.clone()),
            SemanticOp::FunctionView { operand } => self
                .push(Continuation::FunctionView {
                    signature: node.facts.canonical_type().clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*operand),
                ),
            SemanticOp::IndirectCall { callee, arguments } => self
                .push(Continuation::CallCallee {
                    arguments,
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*callee),
                ),
            SemanticOp::LocalRead { binder } => {
                self.read_local_at(binder, self.graph.local_slots[site.0 as usize] as usize)
            }
            SemanticOp::LocalWrite { value, .. } => self
                .push(Continuation::LocalWrite {
                    slot: self.graph.local_slots[site.0 as usize],
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*value),
                ),
            SemanticOp::Block { statements, tail } => {
                if let Some(first) = statements.first().copied() {
                    let continuation = Continuation::Block {
                        statements,
                        next: 1,
                        tail: *tail,
                    };
                    self.push(continuation).map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(first),
                    )
                } else if let Some(tail) = tail {
                    Step::Control(*tail)
                } else {
                    self.value(RuntimeValue::Unit)
                }
            }
            SemanticOp::Let {
                binder,
                initializer,
                body,
                affine,
            } => self
                .push(Continuation::LetInitializer {
                    binder: binder.clone(),
                    body: *body,
                    affine: *affine,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*initializer),
                ),
            SemanticOp::Binary {
                operator,
                left,
                right,
            } => self
                .push(Continuation::BinaryLeft {
                    operator: *operator,
                    right: *right,
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*left),
                ),
            SemanticOp::Convert {
                conversion,
                operand,
            } => self
                .push(Continuation::Convert {
                    conversion: conversion.clone(),
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*operand),
                ),
            SemanticOp::Unary { operator, operand } => self
                .push(Continuation::Unary {
                    operator: *operator,
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*operand),
                ),
            SemanticOp::ShortCircuit {
                operator,
                left,
                right,
            } => self
                .push(Continuation::ShortCircuitLeft {
                    operator: *operator,
                    right: *right,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*left),
                ),
            SemanticOp::If {
                condition,
                then_node,
                else_node,
            } => self
                .push(Continuation::IfCondition {
                    then_node: *then_node,
                    else_node: *else_node,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*condition),
                ),
            SemanticOp::Loop { body } => self
                .push(Continuation::LoopBody { body: *body })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*body),
                ),
            SemanticOp::While { condition, body } => self
                .push(Continuation::WhileCondition {
                    condition: *condition,
                    body: *body,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*condition),
                ),
            SemanticOp::For {
                binder,
                start,
                end,
                body,
            } => self
                .push(Continuation::ForStart {
                    binder: binder.as_ref(),
                    end: *end,
                    body: *body,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*start),
                ),
            SemanticOp::Break(Some(value)) => self.push(Continuation::BreakValue).map_or_else(
                |limit| Step::Signal(Signal::Limit(limit)),
                |_| Step::Control(*value),
            ),
            SemanticOp::Break(None) => Step::Signal(Signal::Break(RuntimeValue::Unit)),
            SemanticOp::Continue => Step::Signal(Signal::Continue),
            SemanticOp::Call {
                definition,
                arguments,
            } => self.prepare_call_argument(
                *definition,
                arguments,
                0,
                Vec::new(),
                Vec::new(),
                node.subject.clone(),
            ),
            SemanticOp::ConstructRecord {
                definition,
                field_count,
                fields_in_evaluation_order,
            } => {
                if let Some((_, first)) = fields_in_evaluation_order.first() {
                    self.push(Continuation::RecordFields {
                        definition: definition.clone(),
                        field_count: *field_count,
                        fields: fields_in_evaluation_order,
                        next: 1,
                        values: Vec::new(),
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(*first),
                    )
                } else if *field_count == 0 {
                    self.value(RuntimeValue::Record {
                        definition: definition.clone(),
                        fields: Box::new([]),
                    })
                } else {
                    Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch))
                }
            }
            SemanticOp::ProjectField {
                base,
                field_ordinal,
            } => self
                .push(Continuation::ProjectField {
                    field_ordinal: *field_ordinal,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*base),
                ),
            SemanticOp::ConstructVariant {
                definition,
                variant_ordinal,
                payload,
            } => {
                if let Some(payload) = payload {
                    self.push(Continuation::VariantPayload {
                        definition: definition.clone(),
                        variant_ordinal: *variant_ordinal,
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(*payload),
                    )
                } else {
                    self.value(RuntimeValue::Variant {
                        definition: definition.clone(),
                        variant_ordinal: *variant_ordinal,
                        payload: None,
                    })
                }
            }
            SemanticOp::Match { scrutinee, arms } => self
                .push(Continuation::MatchScrutinee {
                    arms,
                    place: self.match_read_place(*scrutinee),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*scrutinee),
                ),
            SemanticOp::ArrayRepeat { seed, length } => self
                .push(Continuation::ArrayRepeat { length: *length })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*seed),
                ),
            SemanticOp::Tuple(elements) | SemanticOp::Array(elements) => {
                if let Some(first) = elements.first().copied() {
                    self.push(Continuation::AggregateElements {
                        tuple: matches!(&node.operation, SemanticOp::Tuple(_)),
                        elements,
                        next: 1,
                        values: Vec::new(),
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(first),
                    )
                } else if matches!(&node.operation, SemanticOp::Tuple(_)) {
                    self.value(RuntimeValue::Tuple(Box::new([])))
                } else {
                    self.value(RuntimeValue::Array(Box::new([])))
                }
            }
            SemanticOp::Index { base, index } => self
                .push(Continuation::IndexBase {
                    index: *index,
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*base),
                ),
            SemanticOp::Propagate { family, operand } => self
                .push(Continuation::Propagate {
                    family: family.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*operand),
                ),
            SemanticOp::Unbox { operand } | SemanticOp::Contents { operand } => {
                self.wait(Continuation::Unbox, *operand)
            }
            SemanticOp::ContractCheck {
                phase,
                ordinal,
                proof_status: _,
                condition,
            } => self
                .push(Continuation::Contract {
                    phase: *phase,
                    ordinal: *ordinal,
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*condition),
                ),
            SemanticOp::Assert { condition } => self
                .push(Continuation::Assert {
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*condition),
                ),
            SemanticOp::Copy { operand } => Step::Control(*operand),
            SemanticOp::Move { binder } => self.environment.remove(binder).map_or(
                Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder)),
                |value| self.value(value.into_owned()),
            ),
            SemanticOp::Drop { binder } => {
                if self.environment.remove(binder).is_none() {
                    Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder))
                } else {
                    self.record_drop(binder.clone());
                    self.value(RuntimeValue::Unit)
                }
            }
            SemanticOp::ReplaceDrop { binder, value } => self
                .push(Continuation::ReplaceDrop {
                    binder: binder.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*value),
                ),
            SemanticOp::HostCall {
                capability,
                operation,
                arguments,
            } => {
                if let Some(first) = arguments.first().copied() {
                    self.push(Continuation::HostArguments {
                        capability: capability.clone(),
                        operation: operation.clone(),
                        arguments,
                        next: 1,
                        values: Vec::new(),
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(first),
                    )
                } else {
                    self.consume_host(capability, operation, Box::new([]))
                }
            }
            SemanticOp::Allocate {
                operation: AllocationOperation::TextSlice,
                arguments,
            } => {
                let [text, start, end] = **arguments else {
                    unreachable!("validated slice arguments");
                };
                self.wait(Continuation::SliceText { start, end }, text)
            }
            SemanticOp::Allocate {
                operation,
                arguments,
            } => {
                if let Some(first) = arguments.first().copied() {
                    self.push(Continuation::AllocationArguments {
                        operation: *operation,
                        arguments,
                        next: 1,
                        values: Vec::new(),
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(first),
                    )
                } else {
                    self.consume_allocation(*operation, Box::new([]))
                }
            }
            SemanticOp::TextQuery {
                operation,
                text,
                index,
            } => self
                .push(Continuation::TextQueryText {
                    operation: operation.clone(),
                    index: *index,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*text),
                ),
            SemanticOp::Panic(payload) => Step::Signal(Signal::Panic(PanicInfo {
                definition: node.subject.owner.clone(),
                node: node.subject.clone(),
                payload: payload.clone(),
            })),
            SemanticOp::PanicExplicit { message } => self
                .push(Continuation::PanicExplicit {
                    subject: node.subject.clone(),
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(*message),
                ),
            SemanticOp::Return(value) => self.push(Continuation::Return).map_or_else(
                |limit| Step::Signal(Signal::Limit(limit)),
                |_| Step::Control(*value),
            ),
        }
    }

    fn resume(&mut self, continuation: Continuation<'graph>, value: RuntimeValue) -> Step {
        match continuation {
            Continuation::FunctionView { signature } => match value {
                RuntimeValue::Function {
                    definition,
                    signature: actual,
                    target,
                } if function_signatures_compatible(&actual, &signature) => {
                    self.value(RuntimeValue::Function {
                        definition,
                        signature: signature.into(),
                        target,
                    })
                }
                _ => Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
            },
            Continuation::CallCallee { arguments, subject } => {
                let RuntimeValue::Function { definition, .. } = value else {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                };
                let Some(definition) = self.graph.definition_index(&definition) else {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                };
                self.prepare_call_argument(
                    definition,
                    arguments,
                    0,
                    Vec::new(),
                    Vec::new(),
                    subject,
                )
            }
            Continuation::Unbox => match value {
                RuntimeValue::LogicalBox { value, .. } => self.value(value.into_inner()),
                _ => Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
            },
            Continuation::TextQueryText { operation, index } => {
                self.begin_text_query(operation, index, value.into())
            }
            Continuation::TextQueryIndex { operation, text } => {
                self.finish_text_query(operation, text, Some(&value))
            }
            Continuation::SliceText { start, end } => {
                let text = value.into();
                self.wait(Continuation::SliceStart { text, end }, start)
            }
            Continuation::SliceStart { text, end } => {
                self.wait(Continuation::SliceEnd { text, start: value }, end)
            }
            Continuation::SliceEnd { text, start } => self.slice(&text, &start, &value),
            Continuation::ProjectedReadIndex {
                base,
                mut path,
                subject,
            } => {
                let Some(index) = runtime_index(&value) else {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                };
                path.push(ValueProjection::Index(index));
                if base.value().project(&path).is_none() {
                    return Step::Signal(Signal::Panic(PanicInfo {
                        definition: subject.owner.clone(),
                        node: subject,
                        payload: PanicPayload::Bounds,
                    }));
                }
                if matches!(
                    self.continuations.last(),
                    Some(Continuation::IndexBase { .. } | Continuation::ProjectField { .. })
                ) && let Err(limit) = self.charge_shape(ValueShape {
                    elements: 1,
                    bytes: 0,
                    maximum_depth: 1,
                }) {
                    return Step::Signal(Signal::Limit(limit));
                }
                self.advance_projected_read(base, path)
            }
            Continuation::ProjectedWriteValue {
                binder,
                projections,
                subject,
            } => self.advance_projected_write(binder, projections, 0, Vec::new(), value, subject),
            Continuation::ProjectedWriteIndex {
                binder,
                projections,
                next,
                mut path,
                value: replacement,
                subject,
            } => {
                let Some(index) = runtime_index(&value) else {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                };
                path.push(ValueProjection::Index(index));
                if self
                    .environment
                    .get(&binder)
                    .and_then(|root| root.project(&path))
                    .is_none()
                {
                    return Step::Signal(Signal::Panic(PanicInfo {
                        definition: subject.owner.clone(),
                        node: subject,
                        payload: PanicPayload::Bounds,
                    }));
                }
                self.advance_projected_write(binder, projections, next, path, replacement, subject)
            }
            Continuation::Convert {
                conversion,
                subject,
            } => match conversion.evaluate(value, self.graph.target_pointer_width) {
                Ok(value) => self.value(value),
                Err(ConversionError::Overflow) => Step::Signal(Signal::Panic(PanicInfo {
                    definition: subject.owner.clone(),
                    node: subject,
                    payload: PanicPayload::Overflow,
                })),
                Err(ConversionError::Invalid) => {
                    Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch))
                }
            },
            Continuation::Unary { operator, subject } => match apply_unary(operator, value) {
                Ok(value) => self.value(value),
                Err(BinaryError::Panic(payload)) => Step::Signal(Signal::Panic(PanicInfo {
                    definition: subject.owner.clone(),
                    node: subject,
                    payload,
                })),
                Err(BinaryError::Invalid) => {
                    Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch))
                }
            },
            Continuation::PanicExplicit { subject } => match value {
                RuntimeValue::Text(message) => Step::Signal(Signal::Panic(PanicInfo {
                    definition: subject.owner.clone(),
                    node: subject,
                    payload: PanicPayload::Explicit(message),
                })),
                _ => Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
            },
            Continuation::BinaryLeft {
                operator,
                right,
                subject,
            } => self
                .push(Continuation::BinaryRight {
                    operator,
                    left: value,
                    subject,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(right),
                ),
            Continuation::BinaryRight {
                operator,
                left,
                subject,
            } => match apply_binary(operator, left, value) {
                Ok(value) => self.value(value),
                Err(BinaryError::Panic(payload)) => Step::Signal(Signal::Panic(PanicInfo {
                    definition: subject.owner.clone(),
                    node: subject,
                    payload,
                })),
                Err(BinaryError::Invalid) => {
                    Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch))
                }
            },
            Continuation::ShortCircuitLeft { operator, right } => match value {
                RuntimeValue::Bool(left) => match (operator, left) {
                    (ShortCircuitOperator::And, false) => self.value(RuntimeValue::Bool(false)),
                    (ShortCircuitOperator::Or, true) => self.value(RuntimeValue::Bool(true)),
                    _ => Step::Control(right),
                },
                _ => Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
            },
            Continuation::IfCondition {
                then_node,
                else_node,
            } => match value {
                RuntimeValue::Bool(true) => Step::Control(then_node),
                RuntimeValue::Bool(false) => Step::Control(else_node),
                _ => Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
            },
            Continuation::Block {
                statements,
                next,
                tail,
            } => {
                if let Some(node) = statements.get(next).copied() {
                    self.push(Continuation::Block {
                        statements,
                        next: next + 1,
                        tail,
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(node),
                    )
                } else if let Some(tail) = tail {
                    Step::Control(tail)
                } else {
                    self.value(RuntimeValue::Unit)
                }
            }
            Continuation::LetInitializer {
                binder,
                body,
                affine,
            } => self.bind(binder, value, body, affine),
            Continuation::LetScope {
                binder,
                previous,
                affine,
            } => {
                self.close_binding(binder, previous, affine);
                self.forward(value)
            }
            Continuation::LocalWrite { slot } => {
                let binder = &self.graph.local_keys[slot as usize];
                if !self.environment.assign(binder, slot as usize, &value) {
                    return Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder));
                }
                self.forward(value)
            }
            Continuation::IndexWriteValue {
                binder,
                index,
                subject,
            } => self
                .push(Continuation::IndexWriteIndex {
                    binder,
                    value,
                    subject,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(index),
                ),
            Continuation::IndexWriteIndex {
                binder,
                value: replacement,
                subject,
            } => {
                let Some(index) = runtime_index(&value) else {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                };
                match self.environment.write_element(&binder, index, replacement) {
                    Err(reason) => return Step::Signal(Signal::Invalid(reason)),
                    Ok(false) => {
                        return Step::Signal(Signal::Panic(PanicInfo {
                            definition: subject.owner.clone(),
                            node: subject,
                            payload: PanicPayload::Bounds,
                        }));
                    }
                    Ok(true) => {}
                }
                self.value(RuntimeValue::Unit)
            }
            Continuation::ReplaceDrop { binder } => {
                if self.environment.insert(binder.clone(), value).is_some() {
                    self.record_drop(binder);
                }
                self.value(RuntimeValue::Unit)
            }
            Continuation::LoopBody { body } => {
                self.push(Continuation::LoopBody { body }).map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(body),
                )
            }
            Continuation::WhileCondition { condition, body } => match value {
                RuntimeValue::Bool(true) => self
                    .push(Continuation::WhileBody { condition, body })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(body),
                    ),
                RuntimeValue::Bool(false) => self.value(RuntimeValue::Unit),
                _ => Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
            },
            Continuation::WhileBody { condition, body } => self
                .push(Continuation::WhileCondition { condition, body })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(condition),
                ),
            Continuation::ForStart { binder, end, body } => self
                .push(Continuation::ForEnd {
                    binder,
                    start: value,
                    body,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(end),
                ),
            Continuation::ForEnd {
                binder,
                start,
                body,
            } => self.count(binder, start, value, body),
            Continuation::ForBody {
                binder,
                at,
                end,
                body,
            } => self.count_on(binder, at, end, body),
            Continuation::BreakValue => Step::Signal(Signal::Break(value)),
            Continuation::Return => Step::Signal(Signal::Return(value)),
            Continuation::CallArguments {
                definition,
                arguments,
                next,
                values,
                paths,
                subject,
            } => self.advance_call_argument(
                definition,
                arguments,
                next,
                values,
                paths,
                value.into(),
                None,
                subject,
            ),
            Continuation::CallArgumentIndex {
                definition,
                arguments,
                arg_index,
                proj_next,
                mut path,
                values,
                paths,
                subject,
            } => {
                let Some(index) = runtime_index(&value) else {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                };
                path.push(ValueProjection::Index(index));
                let Some(binder) = arguments[arg_index].place.as_ref() else {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                };
                let Some(root) = self.environment.get(binder) else {
                    return Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder));
                };
                if root.project(&path).is_none() {
                    return Step::Signal(Signal::Panic(PanicInfo {
                        definition: subject.owner.clone(),
                        node: subject,
                        payload: PanicPayload::Bounds,
                    }));
                }
                self.advance_call_projection(
                    definition, arguments, arg_index, proj_next, path, values, paths, subject,
                )
            }
            Continuation::CallScope {
                saved,
                inout,
                ensures,
                result_binder,
            } => self.complete_call_value(value, saved, inout, ensures, result_binder),
            Continuation::ContractSequence {
                contracts,
                next,
                body,
            } => {
                if let Some(contract) = contracts.get(next).copied() {
                    self.push(Continuation::ContractSequence {
                        contracts,
                        next: next + 1,
                        body,
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(contract),
                    )
                } else {
                    Step::Control(body)
                }
            }
            Continuation::EnsureSequence {
                contracts,
                next,
                result,
                result_binder,
                previous_result,
                saved,
                inout,
            } => {
                if let Some(contract) = contracts.get(next).copied() {
                    self.push(Continuation::EnsureSequence {
                        contracts,
                        next: next + 1,
                        result,
                        result_binder,
                        previous_result,
                        saved,
                        inout,
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(contract),
                    )
                } else {
                    self.environment.remove(&result_binder);
                    if let Some(previous) = previous_result {
                        self.environment.insert(result_binder, previous);
                    }
                    self.close_call(saved, inout);
                    self.forward(result)
                }
            }
            Continuation::ArrayRepeat { length } => {
                // Raw graph facts are not a proof about a caller-supplied payload.
                // Keep this defense even at N0; checked admission proves the type.
                if runtime_value_is_affine(&value) {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                }
                let preflight = || {
                    let length = usize::try_from(length).ok()?;
                    std::alloc::Layout::array::<RuntimeValue>(length).ok()?;
                    let shape = if length == 0 {
                        ValueShape {
                            bytes: 0,
                            elements: 1,
                            maximum_depth: 1,
                        }
                    } else {
                        let seed = value.checked_shape()?;
                        ValueShape {
                            bytes: seed.bytes.checked_mul(length)?,
                            elements: seed.elements.checked_mul(length)?.checked_add(1)?,
                            maximum_depth: seed.maximum_depth.checked_add(1)?,
                        }
                    };
                    Some((length, shape))
                };
                let Some((length, shape)) = preflight() else {
                    return Step::Signal(Signal::Invalid(InvalidInput::ValueSizeOverflow));
                };
                if let Err(limit) = self.charge_shape(shape) {
                    return Step::Signal(Signal::Limit(limit));
                }
                let mut values = Vec::new();
                if values.try_reserve_exact(length).is_err() {
                    return Step::Signal(Signal::ResourceAbort(ResourceAbort::OutOfMemory));
                }
                values.resize(length, value);
                // Already charged before reservation: ordinary self.value would double-charge.
                Step::Signal(Signal::Value(RuntimeValue::Array(
                    values.into_boxed_slice(),
                )))
            }
            Continuation::AggregateElements {
                tuple,
                elements,
                next,
                mut values,
            } => {
                values.push(value);
                if let Some(node) = elements.get(next).copied() {
                    self.push(Continuation::AggregateElements {
                        tuple,
                        elements,
                        next: next + 1,
                        values,
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(node),
                    )
                } else if tuple {
                    self.container_value(RuntimeValue::Tuple(values.into_boxed_slice()))
                } else {
                    self.container_value(RuntimeValue::Array(values.into_boxed_slice()))
                }
            }
            Continuation::IndexBase { index, subject } => self
                .push(Continuation::IndexValue {
                    base: value,
                    subject,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(index),
                ),
            continuation @ (Continuation::IndexValue { .. }
            | Continuation::IndexLocalValue { .. }
            | Continuation::IndexSnapshotValue { .. }) => {
                let (base, subject) = match &continuation {
                    Continuation::IndexValue { base, subject } => (base, subject),
                    Continuation::IndexSnapshotValue { base, subject } => (base.value(), subject),
                    Continuation::IndexLocalValue {
                        binder,
                        slot,
                        subject,
                    } => {
                        let Some(base) = self.environment.get_at(binder, *slot) else {
                            return Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder));
                        };
                        (base, subject)
                    }
                    _ => unreachable!(),
                };
                let Some(index) = runtime_index(&value) else {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                };
                let selected = match base {
                    RuntimeValue::Array(values) | RuntimeValue::Tuple(values) => {
                        values.get(index).cloned()
                    }
                    _ => return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
                };
                selected.map_or_else(
                    || {
                        Step::Signal(Signal::Panic(PanicInfo {
                            definition: subject.owner.clone(),
                            node: subject.clone(),
                            payload: PanicPayload::Bounds,
                        }))
                    },
                    |value| self.value(value),
                )
            }
            Continuation::Propagate { family } => match propagate(family, value) {
                Ok(value) => self.value(value),
                Err(value) => Step::Signal(Signal::Return(value)),
            },
            Continuation::Contract {
                phase,
                ordinal,
                subject,
            } => match value {
                RuntimeValue::Bool(true) => self.value(RuntimeValue::Unit),
                RuntimeValue::Bool(false) => Step::Signal(Signal::Panic(PanicInfo {
                    definition: subject.owner.clone(),
                    node: subject,
                    payload: PanicPayload::ContractViolation { phase, ordinal },
                })),
                _ => Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
            },
            Continuation::Assert { subject } => match value {
                RuntimeValue::Bool(true) => self.value(RuntimeValue::Unit),
                RuntimeValue::Bool(false) => Step::Signal(Signal::Panic(PanicInfo {
                    definition: subject.owner.clone(),
                    node: subject,
                    payload: PanicPayload::AssertionFailed,
                })),
                _ => Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
            },
            Continuation::RecordFields {
                definition,
                field_count,
                fields,
                next,
                mut values,
            } => {
                values.push((fields[next - 1].0, value));
                if let Some(node) = fields.get(next).map(|(_, node)| *node) {
                    self.push(Continuation::RecordFields {
                        definition,
                        field_count,
                        fields,
                        next: next + 1,
                        values,
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(node),
                    )
                } else {
                    let Ok(field_count) = usize::try_from(field_count) else {
                        return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                    };
                    if values.len() != field_count {
                        return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                    }
                    values.sort_by_key(|(ordinal, _)| *ordinal);
                    if values
                        .iter()
                        .enumerate()
                        .any(|(expected, (actual, _))| usize::try_from(*actual) != Ok(expected))
                    {
                        return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                    }
                    self.container_value(RuntimeValue::Record {
                        definition,
                        fields: values
                            .into_iter()
                            .map(|(_, value)| value)
                            .collect::<Vec<_>>()
                            .into_boxed_slice(),
                    })
                }
            }
            Continuation::ProjectField { field_ordinal } => {
                let RuntimeValue::Record { fields, .. } = value else {
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                };
                usize::try_from(field_ordinal)
                    .ok()
                    .and_then(|ordinal| fields.get(ordinal).cloned())
                    .map_or(
                        Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
                        |value| self.value(value),
                    )
            }
            Continuation::VariantPayload {
                definition,
                variant_ordinal,
            } => self.value(RuntimeValue::Variant {
                definition,
                variant_ordinal,
                payload: Some(Box::new(value)),
            }),
            Continuation::MatchScrutinee { arms, place } => self.begin_match(
                place.map_or_else(|| MatchValue::Owned(value), MatchValue::Place),
                arms,
                0,
            ),
            Continuation::MatchScope { saved } => {
                self.restore_bindings(saved);
                self.value(value)
            }
            Continuation::MatchGuard {
                scrutinee,
                arms,
                next,
                body,
                saved,
            } => match value {
                RuntimeValue::Bool(true) => {
                    self.push(Continuation::MatchScope { saved }).map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(body),
                    )
                }
                RuntimeValue::Bool(false) => {
                    self.restore_bindings(saved);
                    self.begin_match(scrutinee, arms, next)
                }
                _ => Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
            },
            Continuation::HostArguments {
                capability,
                operation,
                arguments,
                next,
                mut values,
            } => {
                values.push(value);
                if let Some(node) = arguments.get(next).copied() {
                    self.push(Continuation::HostArguments {
                        capability,
                        operation,
                        arguments,
                        next: next + 1,
                        values,
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(node),
                    )
                } else {
                    self.consume_host(&capability, &operation, values.into_boxed_slice())
                }
            }
            Continuation::AllocationArguments {
                operation,
                arguments,
                next,
                mut values,
            } => {
                values.push(value);
                if let Some(node) = arguments.get(next).copied() {
                    self.push(Continuation::AllocationArguments {
                        operation,
                        arguments,
                        next: next + 1,
                        values,
                    })
                    .map_or_else(
                        |limit| Step::Signal(Signal::Limit(limit)),
                        |_| Step::Control(node),
                    )
                } else {
                    self.consume_allocation(operation, values.into_boxed_slice())
                }
            }
        }
    }

    fn consume_host(
        &mut self,
        capability: &str,
        operation: &str,
        arguments: Box<[RuntimeValue]>,
    ) -> Step {
        if self.host_cursor >= self.limits.host_requests {
            return Step::Signal(Signal::Limit(EvaluationLimit::HostRequests));
        }
        if let Some(live) = &mut self.live {
            // TraceEvents retains its existing accepted-host-event meaning,
            // independent of whether event payloads are retained.
            if self.host_cursor >= self.limits.trace_events {
                return Step::Signal(Signal::Limit(EvaluationLimit::TraceEvents));
            }
            let Ok(ordinal) = u64::try_from(self.host_cursor) else {
                return Step::Signal(Signal::Limit(EvaluationLimit::CounterOverflow));
            };
            let request = HostRequest {
                ordinal,
                capability: capability.into(),
                operation: operation.into(),
                arguments,
            };
            live.audit.event(0, &request);
            if live.audit.summary.counter_overflow {
                return Step::Signal(Signal::Limit(EvaluationLimit::CounterOverflow));
            }
            let value = match (live.dispatch)(&request) {
                Ok(HostResponse::Value(value)) => value,
                Err(error) => {
                    live.audit.event(5, &error);
                    return Step::Signal(Signal::Invalid(error));
                }
            };
            // The cursor cannot overflow: it is strictly below the usize cap.
            self.host_cursor += 1;
            // The trusted adapter validates every response. Defend this lower
            // raw boundary too: never recursively format an unbounded payload.
            match validate_input_value(&value, self.limits) {
                Ok(()) => live.audit.event(1, &value),
                Err(error) => {
                    live.audit.event(1, &"response omitted");
                    live.audit.event(6, &error);
                }
            }
            // Record the returned response BEFORE cumulative value accounting,
            // so a later resource stop cannot erase a callback's effects.
            return self.value(value);
        }
        let Some(entry) = self.host.get(self.host_cursor).cloned() else {
            return Step::Signal(Signal::Invalid(InvalidInput::MissingHostResponse));
        };
        let request = HostRequest {
            ordinal: self.host_cursor as u64,
            capability: capability.into(),
            operation: operation.into(),
            arguments,
        };
        if entry.request != request {
            return Step::Signal(Signal::Invalid(InvalidInput::HostRequestMismatch));
        }
        if self.host_events.len() >= self.limits.trace_events {
            return Step::Signal(Signal::Limit(EvaluationLimit::TraceEvents));
        }
        self.host_cursor += 1;
        let HostResponse::Value(value) = entry.response;
        self.host_events.push(HostEvent {
            request,
            response: value.clone(),
        });
        self.value(value)
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_call_argument(
        &mut self,
        definition: DefinitionIndex,
        arguments: &'graph [CallArgument],
        next: usize,
        values: Vec<StoredValue>,
        paths: Vec<Option<Box<[ValueProjection]>>>,
        subject: NodeSubject,
    ) -> Step {
        let Some(argument) = arguments.get(next) else {
            return self.begin_call(
                definition,
                arguments,
                values.into_boxed_slice(),
                paths.into_boxed_slice(),
            );
        };
        if argument.projections.is_empty() {
            let value = argument.value;
            self.push(Continuation::CallArguments {
                definition,
                arguments,
                next: next + 1,
                values,
                paths,
                subject,
            })
            .map_or_else(
                |limit| Step::Signal(Signal::Limit(limit)),
                |_| Step::Control(value),
            )
        } else {
            self.advance_call_projection(
                definition,
                arguments,
                next,
                0,
                Vec::new(),
                values,
                paths,
                subject,
            )
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn advance_call_projection(
        &mut self,
        definition: DefinitionIndex,
        arguments: &'graph [CallArgument],
        arg_index: usize,
        mut proj_next: usize,
        mut path: Vec<ValueProjection>,
        values: Vec<StoredValue>,
        paths: Vec<Option<Box<[ValueProjection]>>>,
        subject: NodeSubject,
    ) -> Step {
        let argument = &arguments[arg_index];
        let Some(binder) = argument.place.as_ref() else {
            return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
        };
        while let Some(step) = argument.projections.get(proj_next) {
            proj_next += 1;
            match step {
                PlaceProjection::Field(ordinal) => {
                    path.push(ValueProjection::Field(*ordinal));
                    let Some(root) = self.environment.get(binder) else {
                        return Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder));
                    };
                    if root.project(&path).is_none() {
                        return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                    }
                }
                PlaceProjection::Index(index) => {
                    let index = *index;
                    return self
                        .push(Continuation::CallArgumentIndex {
                            definition,
                            arguments,
                            arg_index,
                            proj_next,
                            path,
                            values,
                            paths,
                            subject,
                        })
                        .map_or_else(
                            |limit| Step::Signal(Signal::Limit(limit)),
                            |_| Step::Control(index),
                        );
                }
            }
        }
        let Some(root) = self.environment.get(binder) else {
            return Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder));
        };
        let Some(slot) = root.project(&path).cloned() else {
            return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
        };
        let target = Some(self.graph.target_pointer_width);
        let boxed = self.cost_policy != ReferenceCostPolicy::LentOnceV3;
        let shape = match slot.shape_for(target, boxed) {
            Ok(shape) => shape,
            Err(invalid) => return Step::Signal(Signal::Invalid(invalid)),
        };
        let charge = if self.cost_policy.charges_elements() {
            ValueShape {
                elements: 1,
                bytes: 0,
                maximum_depth: shape.maximum_depth,
            }
        } else {
            shape
        };
        if let Err(limit) = self.charge_shape(charge) {
            return Step::Signal(Signal::Limit(limit));
        }
        self.advance_call_argument(
            definition,
            arguments,
            arg_index + 1,
            values,
            paths,
            slot.into(),
            Some(path.into_boxed_slice()),
            subject,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn advance_call_argument(
        &mut self,
        definition: DefinitionIndex,
        arguments: &'graph [CallArgument],
        next: usize,
        mut values: Vec<StoredValue>,
        mut paths: Vec<Option<Box<[ValueProjection]>>>,
        value: StoredValue,
        path: Option<Box<[ValueProjection]>>,
        subject: NodeSubject,
    ) -> Step {
        values.push(value);
        paths.push(path);
        self.prepare_call_argument(definition, arguments, next, values, paths, subject)
    }

    fn advance_projected_write(
        &mut self,
        binder: BinderId,
        projections: &'graph [PlaceProjection],
        mut next: usize,
        mut path: Vec<ValueProjection>,
        value: RuntimeValue,
        subject: NodeSubject,
    ) -> Step {
        while let Some(step) = projections.get(next) {
            next += 1;
            match step {
                PlaceProjection::Field(ordinal) => path.push(ValueProjection::Field(*ordinal)),
                PlaceProjection::Index(index) => {
                    let index = *index;
                    return self
                        .push(Continuation::ProjectedWriteIndex {
                            binder,
                            projections,
                            next,
                            path,
                            value,
                            subject,
                        })
                        .map_or_else(
                            |limit| Step::Signal(Signal::Limit(limit)),
                            |_| Step::Control(index),
                        );
                }
            }
        }
        match self.environment.write_path(&binder, &path, value) {
            Err(reason) => Step::Signal(Signal::Invalid(reason)),
            Ok(false) => Step::Signal(Signal::Panic(PanicInfo {
                definition: subject.owner.clone(),
                node: subject,
                payload: PanicPayload::Bounds,
            })),
            Ok(true) => self.value(RuntimeValue::Unit),
        }
    }

    fn begin_call(
        &mut self,
        definition: DefinitionIndex,
        arguments: &[CallArgument],
        values: Box<[StoredValue]>,
        paths: Box<[Option<Box<[ValueProjection]>>]>,
    ) -> Step {
        let Some(definition) = usize::try_from(definition.0)
            .ok()
            .and_then(|index| self.graph.definitions.get(index))
        else {
            return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
        };
        if definition.parameters.len() != values.len()
            || arguments.len() != values.len()
            || paths.len() != values.len()
            || definition
                .parameters
                .iter()
                .zip(arguments)
                .any(|(parameter, argument)| parameter.mode != argument.mode)
            || arguments
                .iter()
                .any(|argument| argument.mode == ParameterMode::Inout && argument.place.is_none())
        {
            return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
        }
        if self.counters.call_frames >= self.limits.frames {
            return Step::Signal(Signal::Limit(EvaluationLimit::Frames));
        }
        if self
            .environment
            .len()
            .checked_add(definition.parameters.len())
            .is_none_or(|count| count > self.limits.locals)
        {
            return Step::Signal(Signal::Limit(EvaluationLimit::Locals));
        }
        let body = definition.body;
        let parameters = &definition.parameters;
        let requires = &definition.requires;
        let ensures = &definition.ensures;
        let result_binder = definition.result_binder.clone();
        let mut saved = Vec::new();
        let mut inout = Vec::new();
        if saved.try_reserve(parameters.len()).is_err()
            || inout.try_reserve(parameters.len()).is_err()
        {
            return Step::Signal(Signal::Limit(EvaluationLimit::Locals));
        }
        if self.continuations.len() >= self.limits.continuations {
            return Step::Signal(Signal::Limit(EvaluationLimit::Continuations));
        }
        if self.cost_policy.charges_elements() {
            // Clear every whole-variable caller slot before recursive parameter
            // IDs can shadow it. Projected inout places keep the enclosing whole.
            for argument in arguments.iter().filter(|argument| {
                argument.mode == ParameterMode::Inout && argument.projections.is_empty()
            }) {
                self.environment
                    .insert(argument.place.clone().unwrap(), RuntimeValue::Unit);
            }
        }
        for (((parameter, argument), value), path) in
            parameters.iter().zip(arguments).zip(values).zip(paths)
        {
            if argument.mode == ParameterMode::Take
                && let Some(place) = &argument.place
                && self.environment.remove(place).is_none()
            {
                return Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder));
            }
            let previous = self.environment.insert(parameter.binder.clone(), value);
            saved.push((parameter.binder.clone(), previous));
            if argument.mode == ParameterMode::Inout {
                inout.push((
                    parameter.binder.clone(),
                    argument.place.clone().unwrap(),
                    path.unwrap_or_default(),
                ));
            }
        }
        if let Err(limit) = self.push(Continuation::CallScope {
            saved,
            inout,
            ensures,
            result_binder,
        }) {
            return Step::Signal(Signal::Limit(limit));
        }
        self.counters.call_frames += 1;
        self.counters.maximum_call_frames = self
            .counters
            .maximum_call_frames
            .max(self.counters.call_frames);
        self.counters.maximum_locals = self.counters.maximum_locals.max(self.environment.len());
        if let Some(first) = requires.first().copied() {
            self.push(Continuation::ContractSequence {
                contracts: requires,
                next: 1,
                body,
            })
            .map_or_else(
                |limit| Step::Signal(Signal::Limit(limit)),
                |_| Step::Control(first),
            )
        } else {
            Step::Control(body)
        }
    }

    fn match_read_place(&self, scrutinee: NodeIndex) -> Option<BinderId> {
        let SemanticOp::LocalRead { binder } = &self.graph.nodes[scrutinee.0 as usize].operation
        else {
            return None;
        };
        // Use declared ownership, not the current payload: an enum can be
        // affine even while its active variant contains only Copy fields.
        let affine = self
            .continuations
            .iter()
            .rev()
            .find_map(|continuation| match continuation {
                Continuation::LetScope {
                    binder: bound,
                    affine,
                    ..
                } if bound == binder => Some(*affine),
                _ => None,
            })
            .or_else(|| {
                (binder.scope_ordinal() == 0)
                    .then(|| {
                        self.graph
                            .nominal_context
                            .as_ref()?
                            .function_parameter_copy(binder.owner())?
                            .get(binder.binder_ordinal() as usize)
                            .map(|copy| !copy)
                    })
                    .flatten()
            })
            .or_else(|| self.environment.is_affine(binder))?;
        affine.then(|| binder.clone())
    }

    fn begin_match(&mut self, value: MatchValue, arms: &'graph [MatchArm], start: usize) -> Step {
        for index in start..arms.len() {
            let arm = &arms[index];
            let scrutinee = match &value {
                MatchValue::Owned(value) => value,
                MatchValue::Place(binder) => {
                    let Some(value) = self.environment.get(binder) else {
                        return Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder));
                    };
                    value
                }
            };
            let Some(bindings) = pattern_bindings(&arm.pattern, scrutinee) else {
                continue;
            };
            if self
                .environment
                .len()
                .checked_add(bindings.len())
                .is_none_or(|count| count > self.limits.locals)
            {
                return Step::Signal(Signal::Limit(EvaluationLimit::Locals));
            }
            let mut saved = Vec::new();
            if saved.try_reserve(bindings.len()).is_err() {
                return Step::Signal(Signal::Limit(EvaluationLimit::Locals));
            }
            for (binder, value) in bindings {
                let previous = self.environment.insert(binder.clone(), value);
                saved.push((binder, previous));
            }
            self.counters.maximum_locals = self.counters.maximum_locals.max(self.environment.len());
            let body = arm.body;
            return if let Some(guard) = arm.guard {
                self.push(Continuation::MatchGuard {
                    scrutinee: value,
                    arms,
                    next: index + 1,
                    body,
                    saved,
                })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(guard),
                )
            } else {
                self.push(Continuation::MatchScope { saved }).map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(body),
                )
            };
        }
        Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch))
    }

    /// Evaluate `node` and hand its value to `continuation`.
    fn wait(&mut self, continuation: Continuation<'graph>, node: NodeIndex) -> Step {
        self.push(continuation).map_or_else(
            |limit| Step::Signal(Signal::Limit(limit)),
            |_| Step::Control(node),
        )
    }

    fn slice(&mut self, text: &StoredValue, start: &RuntimeValue, end: &RuntimeValue) -> Step {
        let positions = slice_positions(start, end, self.graph.target_pointer_width);
        let (Some((start, end)), RuntimeValue::Text(whole)) = (positions, text.value()) else {
            return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
        };
        let piece = match text {
            StoredValue::Text(text) => text.slice(start, end),
            _ => text_slice(whole, start, end),
        };
        match piece {
            Some(piece) => {
                let piece = Box::new([RuntimeValue::Text(piece.into())]);
                self.consume_allocation(AllocationOperation::TextSlice, piece)
            }
            None => self.option(None),
        }
    }

    fn option(&mut self, payload: Option<RuntimeValue>) -> Step {
        let context = self.graph.nominal_context.as_deref();
        let Some(definition) = context.and_then(|context| context.builtin_subject("Option")) else {
            return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
        };
        self.value(RuntimeValue::Variant {
            definition: definition.clone(),
            variant_ordinal: u32::from(payload.is_none()),
            payload: payload.map(Box::new),
        })
    }

    /// `arguments` holds what is built, and for a slice the piece itself.
    fn consume_allocation(
        &mut self,
        operation: AllocationOperation,
        arguments: Box<[RuntimeValue]>,
    ) -> Step {
        let extent =
            match allocation_extent(operation, &arguments, self.graph.target_pointer_width) {
                Ok(value) => value,
                Err(AllocationExtentError::Overflow) if operation.is_fallible() => {
                    let subjects =
                        self.graph.runtime_nominals.as_ref().expect(
                            "fallible operations require validated runtime nominal subjects",
                        );
                    return self.value(RuntimeValue::allocation_result(
                        subjects,
                        Err(AllocError::CapacityOverflow),
                    ));
                }
                Err(AllocationExtentError::Overflow) => {
                    return Step::Signal(Signal::ResourceAbort(ResourceAbort::OutOfMemory));
                }
                Err(AllocationExtentError::Arguments) => {
                    return Step::Signal(Signal::Invalid(InvalidInput::InvalidAllocationArguments));
                }
            };
        if self.allocator_cursor >= self.limits.allocator_requests {
            return Step::Signal(Signal::Limit(EvaluationLimit::AllocatorRequests));
        }
        let Some(entry) = self
            .allocator
            .get(self.allocator_cursor)
            .cloned()
            .or_else(|| {
                (self.sufficient_resources && !operation.is_fallible()).then(|| {
                    AllocationTranscriptEntry::new(
                        self.allocator_cursor as u64,
                        operation,
                        extent,
                        AllocationResponse::Success,
                    )
                })
            })
        else {
            return Step::Signal(Signal::Invalid(InvalidInput::MissingAllocatorResponse));
        };
        let request = AllocationRequest {
            ordinal: self.allocator_cursor as u64,
            operation,
            fallible: operation.is_fallible(),
            logical_extent: extent,
        };
        if entry.request != request {
            return Step::Signal(Signal::Invalid(InvalidInput::AllocatorRequestMismatch));
        }
        self.allocator_cursor += 1;
        if let Some(live) = &mut self.live {
            live.audit.event(2, &entry);
        } else {
            self.allocation_events.push(entry.clone());
        }
        match entry.response {
            AllocationResponse::Failure if operation.is_fallible() => {
                let subjects = self
                    .graph
                    .runtime_nominals
                    .as_ref()
                    .expect("fallible operations require validated runtime nominal subjects");
                self.value(RuntimeValue::allocation_result(
                    subjects,
                    Err(AllocError::OutOfMemory),
                ))
            }
            AllocationResponse::Failure => {
                Step::Signal(Signal::ResourceAbort(ResourceAbort::OutOfMemory))
            }
            AllocationResponse::Success => {
                let result = match operation {
                    AllocationOperation::Box | AllocationOperation::TryBox => {
                        if self.counters.heap_objects >= self.limits.heap_objects {
                            return Step::Signal(Signal::Limit(EvaluationLimit::HeapObjects));
                        }
                        self.counters.heap_objects += 1;
                        RuntimeValue::LogicalBox {
                            allocation_ordinal: request.ordinal,
                            value: Boxed::new(arguments[0].clone()),
                        }
                    }
                    AllocationOperation::TextSlice => {
                        return self.option(Some(arguments[0].clone()));
                    }
                    AllocationOperation::TextClone | AllocationOperation::TryTextClone => {
                        arguments[0].clone()
                    }
                    AllocationOperation::TextFromChar
                    | AllocationOperation::TextConcat
                    | AllocationOperation::TryTextConcat => {
                        let mut text = String::new();
                        if text.try_reserve(extent as usize).is_err() {
                            return Step::Signal(Signal::ResourceAbort(ResourceAbort::OutOfMemory));
                        }
                        match arguments.as_ref() {
                            [RuntimeValue::Character(value)] => text.push(*value),
                            [RuntimeValue::Text(left), RuntimeValue::Text(right)] => {
                                text.push_str(left);
                                text.push_str(right);
                            }
                            _ => {
                                return Step::Signal(Signal::Invalid(
                                    InvalidInput::InvalidAllocationArguments,
                                ));
                            }
                        }
                        RuntimeValue::Text(text.into_boxed_str())
                    }
                };
                if operation.is_fallible() {
                    let subjects =
                        self.graph.runtime_nominals.as_ref().expect(
                            "fallible operations require validated runtime nominal subjects",
                        );
                    self.value(RuntimeValue::allocation_result(subjects, Ok(result)))
                } else {
                    self.value(result)
                }
            }
        }
    }

    fn charge_transition(&mut self) -> Result<(), EvaluationLimit> {
        if self.counters.transitions >= self.limits.transitions {
            return Err(EvaluationLimit::Transitions);
        }
        self.counters.transitions = self
            .counters
            .transitions
            .checked_add(1)
            .ok_or(EvaluationLimit::CounterOverflow)?;
        Ok(())
    }

    fn push(&mut self, continuation: Continuation<'graph>) -> Result<(), EvaluationLimit> {
        if self.continuations.len() >= self.limits.continuations {
            return Err(EvaluationLimit::Continuations);
        }
        self.continuations
            .try_reserve(1)
            .map_err(|_| EvaluationLimit::Continuations)?;
        self.continuations.push(continuation);
        self.counters.maximum_continuations = self
            .counters
            .maximum_continuations
            .max(self.continuations.len());
        Ok(())
    }

    fn value(&mut self, value: RuntimeValue) -> Step {
        self.validated_value(value, false)
    }

    fn forward(&mut self, value: RuntimeValue) -> Step {
        if self.cost_policy.charges_elements() {
            Step::Signal(Signal::Value(value))
        } else {
            self.value(value)
        }
    }

    fn container_value(&mut self, value: RuntimeValue) -> Step {
        self.validated_value(value, self.cost_policy.charges_elements())
    }

    fn validated_value(&mut self, value: RuntimeValue, container_only: bool) -> Step {
        let target = Some(self.graph.target_pointer_width);
        let boxed = self.cost_policy != ReferenceCostPolicy::LentOnceV3;
        let mut shape = match value.shape_for(target, boxed) {
            Ok(shape) => shape,
            Err(invalid) => return Step::Signal(Signal::Invalid(invalid)),
        };
        if container_only {
            shape.elements = 1;
            shape.bytes = 0;
        }
        match self.charge_shape(shape) {
            Ok(()) => Step::Signal(Signal::Value(value)),
            Err(limit) => Step::Signal(Signal::Limit(limit)),
        }
    }

    fn charge_shape(&mut self, shape: ValueShape) -> Result<(), EvaluationLimit> {
        if shape.maximum_depth > self.limits.value_depth {
            return Err(EvaluationLimit::ValueDepth);
        }
        let Some(next_elements) = self.counters.value_elements.checked_add(shape.elements) else {
            return Err(EvaluationLimit::CounterOverflow);
        };
        if next_elements > self.limits.value_elements {
            return Err(EvaluationLimit::ValueElements);
        }
        let Some(next) = self.counters.value_bytes.checked_add(shape.bytes) else {
            return Err(EvaluationLimit::CounterOverflow);
        };
        if next > self.limits.value_bytes {
            return Err(EvaluationLimit::ValueBytes);
        }
        self.counters.value_elements = next_elements;
        self.counters.value_bytes = next;
        Ok(())
    }

    fn advance_projected_read(
        &mut self,
        base: StoredValue,
        mut path: Vec<ValueProjection>,
    ) -> Step {
        loop {
            match self.continuations.last() {
                Some(Continuation::ProjectField { .. }) => {
                    let Some(Continuation::ProjectField { field_ordinal }) =
                        self.continuations.pop()
                    else {
                        unreachable!()
                    };
                    path.push(ValueProjection::Field(field_ordinal));
                    if base.value().project(&path).is_none() {
                        return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                    }
                }
                Some(Continuation::IndexBase { .. }) => {
                    let Some(Continuation::IndexBase { index, subject }) = self.continuations.pop()
                    else {
                        unreachable!()
                    };
                    self.continuations.push(Continuation::ProjectedReadIndex {
                        base,
                        path,
                        subject,
                    });
                    return Step::Control(index);
                }
                _ => {
                    return self.value(
                        base.value()
                            .project(&path)
                            .expect("validated projection")
                            .clone(),
                    );
                }
            }
        }
    }

    fn begin_text_query(
        &mut self,
        operation: TextQuery,
        index: Option<NodeIndex>,
        text: StoredValue,
    ) -> Step {
        if let Some(index) = index {
            self.push(Continuation::TextQueryIndex { operation, text })
                .map_or_else(
                    |limit| Step::Signal(Signal::Limit(limit)),
                    |_| Step::Control(index),
                )
        } else {
            self.finish_text_query(operation, text, None)
        }
    }

    fn finish_text_query(
        &mut self,
        operation: TextQuery,
        text: StoredValue,
        index: Option<&RuntimeValue>,
    ) -> Step {
        let target = self.graph.target_pointer_width;
        let result = match &text {
            StoredValue::Text(snapshot) => snapshot.query(&operation, index, target),
            _ => evaluate_text_query(&operation, text.value(), index, target),
        };
        match result {
            Ok(value) => self.value(value),
            Err(invalid) => Step::Signal(Signal::Invalid(invalid)),
        }
    }

    #[cfg(test)]
    fn read_local(&mut self, binder: &BinderId) -> Step {
        self.read_local_at(
            binder,
            self.graph
                .local_keys
                .binary_search(binder)
                .unwrap_or(usize::MAX),
        )
    }

    fn read_local_at(&mut self, binder: &BinderId, slot: usize) -> Step {
        let Some(value) = self.environment.get_at(binder, slot) else {
            return Step::Signal(Signal::Invalid(InvalidInput::UnknownBinder));
        };
        if self.cost_policy.charges_elements()
            && matches!(value, RuntimeValue::Array(_) | RuntimeValue::Record { .. })
            && matches!(
                self.continuations.last(),
                Some(Continuation::IndexBase { .. } | Continuation::ProjectField { .. })
            )
        {
            let shape = match self.environment.indexed_shape_at(
                binder,
                slot,
                self.graph.target_pointer_width,
            ) {
                Ok(shape) => shape,
                Err(invalid) => return Step::Signal(Signal::Invalid(invalid)),
            };
            if let Err(limit) = self.charge_shape(ValueShape {
                elements: 0,
                bytes: 0,
                maximum_depth: shape.maximum_depth,
            }) {
                return Step::Signal(Signal::Limit(limit));
            }
            let base = self
                .environment
                .snapshot_at(binder, slot)
                .expect("read binding exists");
            return self.advance_projected_read(base, Vec::new());
        }
        if let Some(Continuation::IndexBase { index, .. }) = self.continuations.last()
            && matches!(value, RuntimeValue::Array(_) | RuntimeValue::Tuple(_))
        {
            let safe_index = matches!(
                self.graph.nodes[index.0 as usize].operation,
                SemanticOp::Literal(_) | SemanticOp::LocalRead { .. }
            );
            // Validate the entire exact-version base even when borrowing one
            // element. Only the explicit experiment changes the debit; cached
            // facts and physical Rc counts never decide its cost.
            let shape = match self.environment.indexed_shape_at(
                binder,
                slot,
                self.graph.target_pointer_width,
            ) {
                Ok(shape) => shape,
                Err(invalid) => return Step::Signal(Signal::Invalid(invalid)),
            };
            let charge = match self.cost_policy {
                ReferenceCostPolicy::Legacy => shape,
                ReferenceCostPolicy::BorrowedIndexV1 => {
                    if safe_index {
                        ValueShape {
                            elements: 1,
                            bytes: 0,
                            maximum_depth: shape.maximum_depth,
                        }
                    } else {
                        shape
                    }
                }
                ReferenceCostPolicy::ElementChargeV2 | ReferenceCostPolicy::LentOnceV3 => {
                    ValueShape {
                        // The selected value below is the one-element charge.
                        elements: 0,
                        bytes: 0,
                        maximum_depth: shape.maximum_depth,
                    }
                }
            };
            if let Err(limit) = self.charge_shape(charge) {
                return Step::Signal(Signal::Limit(limit));
            }
            let Some(Continuation::IndexBase { index, subject }) = self.continuations.pop() else {
                unreachable!()
            };
            // Reuse the just-popped slot: identical continuation high-water
            // mark and no skipped control-node transition.
            if safe_index {
                self.continuations.push(Continuation::IndexLocalValue {
                    binder: binder.clone(),
                    slot,
                    subject,
                });
            } else {
                let base = self
                    .environment
                    .snapshot_at(binder, slot)
                    .expect("read binding exists");
                self.continuations
                    .push(Continuation::IndexSnapshotValue { base, subject });
            }
            return Step::Control(index);
        }
        // Capture the text before the index runs. Only a read argument can
        // share affine text across a call. The full logical charge still applies.
        let snapshot_mode = match self.continuations.last() {
            Some(Continuation::TextQueryText { .. } | Continuation::SliceText { .. })
                if matches!(value, RuntimeValue::Text(_)) =>
            {
                Some(ParameterMode::Read)
            }
            Some(Continuation::CallArguments {
                arguments, values, ..
            }) => arguments.get(values.len()).and_then(|argument| {
                if !matches!(&self.graph.nodes[argument.value.0 as usize].operation,
                        SemanticOp::LocalRead { binder: original } if original == binder)
                {
                    return None;
                }
                match value {
                    RuntimeValue::Text(_) if argument.mode == ParameterMode::Read => {
                        Some(argument.mode)
                    }
                    RuntimeValue::Array(_)
                    | RuntimeValue::Tuple(_)
                    | RuntimeValue::Record { .. }
                        if (argument.mode == ParameterMode::Read
                            || (argument.mode == ParameterMode::Inout
                                && argument.place.as_ref() == Some(binder)))
                            && !self
                                .environment
                                .is_affine_at(binder, slot)
                                .expect("read binding exists") =>
                    {
                        Some(argument.mode)
                    }
                    _ => None,
                }
            }),
            _ => None,
        };
        if let Some(mode) = snapshot_mode {
            // Same target/shape validation and cumulative charge as self.value.
            // The existing cache is bound to this exact logical value version.
            // An inout snapshot captures this argument now; later writes split
            // it through Environment::get_mut, and existing copyback stays ordered.
            let shape = match self.environment.indexed_shape_at(
                binder,
                slot,
                self.graph.target_pointer_width,
            ) {
                Ok(shape) => shape,
                Err(invalid) => return Step::Signal(Signal::Invalid(invalid)),
            };
            // Counting the characters goes over the whole text.
            let counted = matches!(
                self.continuations.last(),
                Some(Continuation::TextQueryText {
                    operation: TextQuery::ScalarCount,
                    ..
                })
            );
            let lent = match self.cost_policy {
                ReferenceCostPolicy::ElementChargeV2 => mode == ParameterMode::Inout,
                ReferenceCostPolicy::LentOnceV3 => !counted,
                ReferenceCostPolicy::Legacy | ReferenceCostPolicy::BorrowedIndexV1 => false,
            };
            let charge = if lent {
                ValueShape {
                    elements: 1,
                    bytes: 0,
                    maximum_depth: shape.maximum_depth,
                }
            } else {
                shape
            };
            if let Err(limit) = self.charge_shape(charge) {
                return Step::Signal(Signal::Limit(limit));
            }
            let value = self
                .environment
                .snapshot_at(binder, slot)
                .expect("read binding exists");
            // Signal/resume does not charge a transition. Reuse the popped
            // continuation slot so the high-water mark stays unchanged.
            return match self.continuations.pop() {
                Some(Continuation::TextQueryText { operation, index }) => {
                    self.begin_text_query(operation, index, value)
                }
                Some(Continuation::SliceText { start, end }) => {
                    self.wait(Continuation::SliceStart { text: value, end }, start)
                }
                Some(Continuation::CallArguments {
                    definition,
                    arguments,
                    next,
                    values,
                    paths,
                    subject,
                }) => self.advance_call_argument(
                    definition, arguments, next, values, paths, value, None, subject,
                ),
                _ => unreachable!(),
            };
        }
        let value = value.clone();
        self.value(value)
    }

    /// Run `body` with `binder` holding `value`.
    fn bind(
        &mut self,
        binder: BinderId,
        value: RuntimeValue,
        body: NodeIndex,
        affine: bool,
    ) -> Step {
        if self.environment.len() >= self.limits.locals {
            return Step::Signal(Signal::Limit(EvaluationLimit::Locals));
        }
        let previous = self.environment.insert(binder.clone(), value);
        self.counters.maximum_locals = self.counters.maximum_locals.max(self.environment.len());
        self.push(Continuation::LetScope {
            binder,
            previous,
            affine,
        })
        .map_or_else(
            |limit| Step::Signal(Signal::Limit(limit)),
            |_| Step::Control(body),
        )
    }

    /// Start a pass of a `for` loop at `at`, or leave the loop.
    fn count(
        &mut self,
        binder: Option<&'graph BinderId>,
        at: RuntimeValue,
        end: RuntimeValue,
        body: NodeIndex,
    ) -> Step {
        use RuntimeValue::{Signed, Unsigned};
        let more = match (&at, &end) {
            (Signed { width, value }, Signed { width: w, value: v }) if width == w => value < v,
            (Unsigned { width, value }, Unsigned { width: w, value: v }) if width == w => value < v,
            _ => return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
        };
        if !more {
            return self.value(RuntimeValue::Unit);
        }
        let number = at.clone();
        let pass = Continuation::ForBody {
            binder,
            at,
            end,
            body,
        };
        match (self.push(pass), binder) {
            (Err(limit), _) => Step::Signal(Signal::Limit(limit)),
            (Ok(()), Some(binder)) => self.bind(binder.clone(), number, body, false),
            (Ok(()), None) => Step::Control(body),
        }
    }

    /// Go on to the number after `at`. It is at most `end`, so it exists.
    fn count_on(
        &mut self,
        binder: Option<&'graph BinderId>,
        mut at: RuntimeValue,
        end: RuntimeValue,
        body: NodeIndex,
    ) -> Step {
        match &mut at {
            RuntimeValue::Signed { value, .. } => *value += 1,
            RuntimeValue::Unsigned { value, .. } => *value += 1,
            _ => return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch)),
        }
        self.count(binder, at, end, body)
    }

    fn close_binding(&mut self, binder: BinderId, previous: Option<StoredValue>, affine: bool) {
        let removed = self.environment.remove(&binder);
        if affine && removed.is_some() {
            self.record_drop(binder.clone());
        }
        if let Some(value) = previous {
            self.environment.insert(binder, value);
        }
    }

    fn record_drop(&mut self, binder: BinderId) {
        if let Some(live) = &mut self.live {
            live.audit.event(3, &binder);
        } else {
            self.drops.push(binder);
        }
    }

    fn record_temporary_drop(&mut self, subject: NodeSubject) {
        if let Some(live) = &mut self.live {
            live.audit.event(4, &subject);
        } else {
            self.temporary_drops.push(subject);
        }
    }

    fn unwind_panic(&mut self) {
        while let Some(continuation) = self.continuations.pop() {
            match continuation {
                Continuation::LetScope {
                    binder,
                    previous,
                    affine,
                } => self.close_binding(binder, previous, affine),
                Continuation::MatchScope { saved } | Continuation::MatchGuard { saved, .. } => {
                    self.restore_bindings(saved)
                }
                Continuation::CallScope { saved, inout, .. } => self.unwind_call(saved, inout),
                Continuation::EnsureSequence {
                    result_binder,
                    previous_result,
                    saved,
                    inout,
                    ..
                } => {
                    self.environment.remove(&result_binder);
                    if let Some(previous) = previous_result {
                        self.environment.insert(result_binder, previous);
                    }
                    self.unwind_call(saved, inout);
                }
                Continuation::AggregateElements {
                    elements, values, ..
                } => {
                    for (index, value) in values.iter().enumerate().rev() {
                        if runtime_value_is_affine(value) {
                            let node = elements[index];
                            self.record_temporary_drop(
                                self.graph.nodes[node.0 as usize].subject.clone(),
                            );
                        }
                    }
                }
                Continuation::RecordFields { fields, values, .. } => {
                    for (index, (_, value)) in values.iter().enumerate().rev() {
                        if runtime_value_is_affine(value) {
                            let node = fields[index].1;
                            self.record_temporary_drop(
                                self.graph.nodes[node.0 as usize].subject.clone(),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Close a call that panicked. It may have taken an `inout` value and not
    /// replaced it yet, and then the caller has no value left to drop either.
    fn unwind_call(
        &mut self,
        saved: Vec<(BinderId, Option<StoredValue>)>,
        inout: Vec<(BinderId, BinderId, Box<[ValueProjection]>)>,
    ) {
        let empty = inout
            .iter()
            .filter(|(parameter, _, path)| {
                path.is_empty() && self.environment.get(parameter).is_none()
            })
            .map(|(_, caller, _)| caller.clone())
            .collect::<Vec<_>>();
        self.close_call(saved, inout);
        for caller in empty {
            self.environment.remove(&caller);
        }
    }

    fn commit_abrupt_inout(&mut self) {
        while let Some(continuation) = self.continuations.pop() {
            match continuation {
                Continuation::CallScope { saved, inout, .. } => self.close_call(saved, inout),
                Continuation::EnsureSequence {
                    result_binder,
                    previous_result,
                    saved,
                    inout,
                    ..
                } => {
                    self.environment.remove(&result_binder);
                    if let Some(previous) = previous_result {
                        self.environment.insert(result_binder, previous);
                    }
                    self.close_call(saved, inout);
                }
                _ => {}
            }
        }
    }

    fn catch_return(&mut self, value: RuntimeValue) -> Result<Step, RuntimeValue> {
        while let Some(continuation) = self.continuations.pop() {
            match continuation {
                Continuation::LetScope {
                    binder,
                    previous,
                    affine,
                } => self.close_binding(binder, previous, affine),
                Continuation::MatchScope { saved } | Continuation::MatchGuard { saved, .. } => {
                    self.restore_bindings(saved)
                }
                Continuation::CallScope {
                    saved,
                    inout,
                    ensures,
                    result_binder,
                } => {
                    return Ok(self.complete_call_value(
                        value,
                        saved,
                        inout,
                        ensures,
                        result_binder,
                    ));
                }
                Continuation::EnsureSequence { .. } => {
                    return Err(value);
                }
                _ => {}
            }
        }
        Err(value)
    }

    fn catch_loop(&mut self, signal: Signal) -> Step {
        let break_value = match signal {
            Signal::Break(value) => Some(value),
            Signal::Continue => None,
            other => return Step::Signal(other),
        };
        while let Some(continuation) = self.continuations.pop() {
            match continuation {
                Continuation::LetScope {
                    binder,
                    previous,
                    affine,
                } => self.close_binding(binder, previous, affine),
                Continuation::MatchScope { saved } | Continuation::MatchGuard { saved, .. } => {
                    self.restore_bindings(saved)
                }
                Continuation::LoopBody { body } => {
                    return if let Some(value) = break_value {
                        self.value(value)
                    } else {
                        self.push(Continuation::LoopBody { body }).map_or_else(
                            |limit| Step::Signal(Signal::Limit(limit)),
                            |_| Step::Control(body),
                        )
                    };
                }
                Continuation::WhileBody { condition, body } => {
                    return if let Some(value) = break_value {
                        self.value(value)
                    } else {
                        self.push(Continuation::WhileCondition { condition, body })
                            .map_or_else(
                                |limit| Step::Signal(Signal::Limit(limit)),
                                |_| Step::Control(condition),
                            )
                    };
                }
                Continuation::ForBody {
                    binder,
                    at,
                    end,
                    body,
                } => {
                    return match break_value {
                        Some(value) => self.value(value),
                        None => self.count_on(binder, at, end, body),
                    };
                }
                Continuation::CallScope { saved, inout, .. } => {
                    self.close_call(saved, inout);
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                }
                Continuation::EnsureSequence {
                    result_binder,
                    previous_result,
                    saved,
                    inout,
                    ..
                } => {
                    self.environment.remove(&result_binder);
                    if let Some(previous) = previous_result {
                        self.environment.insert(result_binder, previous);
                    }
                    self.close_call(saved, inout);
                    return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
                }
                _ => {}
            }
        }
        Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch))
    }

    fn restore_bindings(&mut self, saved: Vec<(BinderId, Option<StoredValue>)>) {
        for (binder, previous) in saved.into_iter().rev() {
            self.environment.remove(&binder);
            if let Some(value) = previous {
                self.environment.insert(binder, value);
            }
        }
    }

    fn close_call(
        &mut self,
        saved: Vec<(BinderId, Option<StoredValue>)>,
        inout: Vec<(BinderId, BinderId, Box<[ValueProjection]>)>,
    ) {
        // Stage every callee value before restoring recursive caller bindings.
        // These slots are discarded by restoration; move their COW storage.
        let updates = inout
            .into_iter()
            .filter_map(|(parameter, caller, path)| {
                self.environment
                    .remove(&parameter)
                    .map(|value| (caller, path, value))
            })
            .collect::<Vec<_>>();
        self.restore_bindings(saved);
        for (caller, path, value) in updates {
            if path.is_empty() {
                self.environment.insert(caller, value);
            } else {
                let _ = self
                    .environment
                    .write_path(&caller, &path, value.into_owned());
            }
        }
        self.counters.call_frames = self.counters.call_frames.saturating_sub(1);
    }

    fn complete_call_value(
        &mut self,
        value: RuntimeValue,
        saved: Vec<(BinderId, Option<StoredValue>)>,
        inout: Vec<(BinderId, BinderId, Box<[ValueProjection]>)>,
        ensures: &'graph [NodeIndex],
        result_binder: Option<BinderId>,
    ) -> Step {
        let Some(first) = ensures.first().copied() else {
            self.close_call(saved, inout);
            return self.forward(value);
        };
        let Some(result_binder) = result_binder else {
            self.close_call(saved, inout);
            return Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch));
        };
        let previous_result = self
            .environment
            .insert(result_binder.clone(), value.clone());
        let continuation = Continuation::EnsureSequence {
            contracts: ensures,
            next: 1,
            result: value,
            result_binder: result_binder.clone(),
            previous_result,
            saved,
            inout,
        };
        let push_error = if self.continuations.len() >= self.limits.continuations {
            Some(EvaluationLimit::Continuations)
        } else {
            self.continuations
                .try_reserve(1)
                .err()
                .map(|_| EvaluationLimit::Continuations)
        };
        if let Some(limit) = push_error {
            let Continuation::EnsureSequence {
                previous_result,
                saved,
                inout,
                ..
            } = continuation
            else {
                unreachable!()
            };
            self.environment.remove(&result_binder);
            if let Some(previous) = previous_result {
                self.environment.insert(result_binder, previous);
            }
            self.close_call(saved, inout);
            Step::Signal(Signal::Limit(limit))
        } else {
            self.continuations.push(continuation);
            self.counters.maximum_continuations = self
                .counters
                .maximum_continuations
                .max(self.continuations.len());
            Step::Control(first)
        }
    }

    fn current_inout_value(&self, binder: &BinderId) -> Option<RuntimeValue> {
        self.current_inout_value_from(binder, 0)
    }

    fn current_inout_value_from(&self, binder: &BinderId, start: usize) -> Option<RuntimeValue> {
        let mut current = binder;
        for (index, continuation) in self.continuations.iter().enumerate().skip(start) {
            let (saved, inout) = match continuation {
                Continuation::CallScope { saved, inout, .. }
                | Continuation::EnsureSequence { saved, inout, .. } => (saved, inout),
                _ => continue,
            };
            let matching: Vec<_> = inout
                .iter()
                .filter(|(_, caller, _)| caller == current)
                .collect();
            if let Some((callee, _, path)) = matching.first()
                && path.is_empty()
            {
                current = callee;
                continue;
            }
            if !matching.is_empty() {
                let mut base = saved
                    .iter()
                    .find(|(shadowed, _)| shadowed == current)
                    .and_then(|(_, previous)| previous.as_ref().map(|v| v.value().clone()))
                    .or_else(|| self.environment.get(current).cloned())?;
                for (callee, _, path) in matching {
                    if let Some(updated) = self.current_inout_value_from(callee, index + 1)
                        && let Some(slot) = base.project_mut(path)
                    {
                        *slot = updated;
                    }
                }
                return Some(base);
            }
            if let Some((_, Some(previous))) =
                saved.iter().find(|(shadowed, _)| shadowed == current)
            {
                return Some(previous.value().clone());
            }
        }
        self.environment.get(current).cloned()
    }

    fn finish(mut self, signal: Signal) -> Observation {
        let signal = match signal {
            Signal::Return(value) | Signal::Value(value) => Signal::Value(value),
            other => other,
        };
        let signal = if self
            .live
            .as_ref()
            .is_some_and(|live| live.audit.summary.counter_overflow)
        {
            Signal::Limit(EvaluationLimit::CounterOverflow)
        } else if matches!(signal, Signal::Panic(_)) && self.limits.report_frames == 0 {
            Signal::Limit(EvaluationLimit::ReportFrames)
        } else if !matches!(signal, Signal::Limit(_) | Signal::Invalid(_))
            && self.allocator_cursor < self.allocator.len()
        {
            Signal::Invalid(InvalidInput::ExtraAllocatorResponse)
        } else if !matches!(signal, Signal::Limit(_) | Signal::Invalid(_))
            && self.live.is_none()
            && self.host_cursor != self.host.len()
        {
            Signal::Invalid(InvalidInput::ExtraHostResponse)
        } else {
            signal
        };
        let (complete, outcome, limit, invalid) = match signal {
            Signal::Value(value) => (true, Some(Outcome::Return(value)), None, None),
            Signal::Panic(info) => (true, Some(Outcome::Panic(info)), None, None),
            Signal::ResourceAbort(abort) => (true, Some(Outcome::ResourceAbort(abort)), None, None),
            Signal::Limit(limit) => (false, None, Some(limit), None),
            Signal::Invalid(invalid) => (false, None, None, Some(invalid)),
            Signal::Return(_) | Signal::Break(_) | Signal::Continue => unreachable!(),
        };
        let inout_outputs = if self.cost_policy.charges_elements() {
            // Stopped calls still own the current value in their innermost frame.
            self.entry_inout
                .iter()
                .filter_map(|binder| self.current_inout_value(binder))
                .collect::<Vec<_>>()
        } else {
            self.entry_inout
                .iter()
                .filter_map(|binder| self.environment.remove(binder).map(StoredValue::into_owned))
                .collect::<Vec<_>>()
        }
        .into_boxed_slice();
        Observation {
            complete,
            outcome,
            limit,
            invalid,
            host_events: self.host_events.into_boxed_slice(),
            allocation_events: self.allocation_events.into_boxed_slice(),
            inout_outputs,
            audit: AuditCounters {
                array_write_copies: self.environment.array_write_copies(),
                transitions: self.counters.transitions,
                maximum_continuations: self.counters.maximum_continuations,
                maximum_locals: self.counters.maximum_locals,
                maximum_call_frames: self.counters.maximum_call_frames,
                heap_objects: self.counters.heap_objects,
                value_bytes: self.counters.value_bytes,
                value_elements: self.counters.value_elements,
                drops: self.drops.into_boxed_slice(),
                temporary_drops: self.temporary_drops.into_boxed_slice(),
            },
        }
    }
}

/// Payload defense for raw execution; this is not a declaration-aware Copy proof.
pub fn runtime_value_is_affine(root: &RuntimeValue) -> bool {
    let mut pending = vec![root];
    while let Some(value) = pending.pop() {
        match value {
            RuntimeValue::Text(_)
            | RuntimeValue::LogicalBox { .. }
            | RuntimeValue::Function { .. } => return true,
            RuntimeValue::Tuple(values) | RuntimeValue::Array(values) => {
                pending.extend(values.iter());
            }
            RuntimeValue::Record { fields, .. } => {
                pending.extend(fields.iter());
            }
            RuntimeValue::Variant { payload, .. } => {
                if let Some(value) = payload.as_deref() {
                    pending.push(value);
                }
            }
            RuntimeValue::Unit
            | RuntimeValue::Bool(_)
            | RuntimeValue::Character(_)
            | RuntimeValue::Signed { .. }
            | RuntimeValue::Unsigned { .. }
            | RuntimeValue::Float32(_)
            | RuntimeValue::Float64(_) => {}
        }
    }
    false
}

enum Step {
    Control(NodeIndex),
    Signal(Signal),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AllocationExtentError {
    Overflow,
    Arguments,
}

fn allocation_extent(
    operation: AllocationOperation,
    arguments: &[RuntimeValue],
    target_pointer_width: TargetPointerWidth,
) -> Result<u64, AllocationExtentError> {
    match operation {
        AllocationOperation::Box | AllocationOperation::TryBox if arguments.len() == 1 => Ok(1),
        AllocationOperation::TextFromChar => {
            let [RuntimeValue::Character(value)] = arguments else {
                return Err(AllocationExtentError::Arguments);
            };
            checked_text_extent(value.len_utf8() as u64, 0, target_pointer_width)
        }
        AllocationOperation::TextClone
        | AllocationOperation::TryTextClone
        | AllocationOperation::TextSlice
            if matches!(arguments, [RuntimeValue::Text(_)]) =>
        {
            let RuntimeValue::Text(text) = &arguments[0] else {
                unreachable!()
            };
            let length = u64::try_from(text.len()).map_err(|_| AllocationExtentError::Overflow)?;
            checked_text_extent(length, 0, target_pointer_width)
        }
        AllocationOperation::TextConcat | AllocationOperation::TryTextConcat
            if matches!(arguments, [RuntimeValue::Text(_), RuntimeValue::Text(_)]) =>
        {
            let (RuntimeValue::Text(left), RuntimeValue::Text(right)) =
                (&arguments[0], &arguments[1])
            else {
                unreachable!()
            };
            let left = u64::try_from(left.len()).map_err(|_| AllocationExtentError::Overflow)?;
            let right = u64::try_from(right.len()).map_err(|_| AllocationExtentError::Overflow)?;
            checked_text_extent(left, right, target_pointer_width)
        }
        _ => Err(AllocationExtentError::Arguments),
    }
}

fn checked_text_extent(
    left: u64,
    right: u64,
    target_pointer_width: TargetPointerWidth,
) -> Result<u64, AllocationExtentError> {
    let extent = left
        .checked_add(right)
        .ok_or(AllocationExtentError::Overflow)?;
    if extent > target_pointer_width.maximum_extent() {
        Err(AllocationExtentError::Overflow)
    } else {
        Ok(extent)
    }
}

fn pattern_bindings(
    pattern: &CheckedPattern,
    value: &RuntimeValue,
) -> Option<Vec<(BinderId, RuntimeValue)>> {
    let mut pending = vec![(pattern, value)];
    let mut bindings = BTreeMap::new();
    while let Some((pattern, value)) = pending.pop() {
        match pattern {
            CheckedPattern::Wildcard => {}
            CheckedPattern::Bind(binder) => {
                if bindings.insert(binder.clone(), value.clone()).is_some() {
                    return None;
                }
            }
            CheckedPattern::Literal(expected) if language_equal(expected, value) => {}
            CheckedPattern::Literal(_) => return None,
            CheckedPattern::Tuple(patterns) => {
                let RuntimeValue::Tuple(values) = value else {
                    return None;
                };
                if patterns.len() != values.len() {
                    return None;
                }
                pending.extend(patterns.iter().zip(values.iter()));
            }
            CheckedPattern::Record {
                definition,
                fields_by_ordinal,
            } => {
                let RuntimeValue::Record {
                    definition: actual,
                    fields,
                } = value
                else {
                    return None;
                };
                if definition != actual {
                    return None;
                }
                for (ordinal, pattern) in fields_by_ordinal {
                    let field = usize::try_from(*ordinal)
                        .ok()
                        .and_then(|ordinal| fields.get(ordinal))?;
                    pending.push((pattern, field));
                }
            }
            CheckedPattern::Variant {
                definition,
                variant_ordinal,
                payload,
            } => {
                let RuntimeValue::Variant {
                    definition: actual,
                    variant_ordinal: actual_ordinal,
                    payload: actual_payload,
                } = value
                else {
                    return None;
                };
                if definition != actual || variant_ordinal != actual_ordinal {
                    return None;
                }
                match (payload, actual_payload) {
                    (None, None) => {}
                    (Some(pattern), Some(value)) => pending.push((pattern, value)),
                    _ => return None,
                }
            }
        }
    }
    Some(bindings.into_iter().collect())
}

fn runtime_index(value: &RuntimeValue) -> Option<usize> {
    match value {
        RuntimeValue::Unsigned { value, .. } => usize::try_from(*value).ok(),
        _ => None,
    }
}

pub fn evaluate_text_query(
    operation: &TextQuery,
    text: &RuntimeValue,
    index: Option<&RuntimeValue>,
    target: TargetPointerWidth,
) -> Result<RuntimeValue, InvalidInput> {
    let RuntimeValue::Text(text) = text else {
        return Err(InvalidInput::TypeMismatch);
    };
    query_text(operation, text, index, target, |i| text.chars().nth(i))
}

fn query_text(
    operation: &TextQuery,
    text: &str,
    index: Option<&RuntimeValue>,
    target: TargetPointerWidth,
    scalar_at: impl FnOnce(usize) -> Option<char>,
) -> Result<RuntimeValue, InvalidInput> {
    let width = target.usize_width();
    match (operation, index) {
        (TextQuery::ByteLen | TextQuery::ScalarCount, None) => {
            let count = if *operation == TextQuery::ByteLen {
                text.len()
            } else {
                text.chars().count()
            };
            if target == TargetPointerWidth::W32 && u32::try_from(count).is_err() {
                return Err(InvalidInput::TypeMismatch);
            }
            Ok(RuntimeValue::Unsigned {
                width,
                value: count as u128,
            })
        }
        (
            TextQuery::ScalarAt { definition },
            Some(RuntimeValue::Unsigned {
                width: index_width,
                value,
            }),
        ) if *index_width == width => {
            let selected = usize::try_from(*value).ok().and_then(scalar_at);
            Ok(RuntimeValue::Variant {
                definition: definition.clone(),
                variant_ordinal: if selected.is_some() { 0 } else { 1 },
                payload: selected.map(|character| Box::new(RuntimeValue::Character(character))),
            })
        }
        _ => Err(InvalidInput::TypeMismatch),
    }
}
fn propagate(family: PropagationFamily, value: RuntimeValue) -> Result<RuntimeValue, RuntimeValue> {
    let (definition, success_ordinal, failure_ordinal) = match family {
        PropagationFamily::Option {
            definition,
            success_ordinal,
            failure_ordinal,
        }
        | PropagationFamily::Result {
            definition,
            success_ordinal,
            failure_ordinal,
        } => (definition, success_ordinal, failure_ordinal),
    };
    let RuntimeValue::Variant {
        definition: actual,
        variant_ordinal,
        payload,
    } = &value
    else {
        return Err(value);
    };
    if actual != &definition {
        return Err(value);
    }
    if *variant_ordinal == failure_ordinal {
        return Err(value);
    }
    if *variant_ordinal != success_ordinal {
        return Err(value);
    }
    Ok(payload.as_deref().cloned().unwrap_or(RuntimeValue::Unit))
}

enum BinaryError {
    Panic(PanicPayload),
    Invalid,
}

fn apply_binary(
    operator: BinaryOperator,
    left: RuntimeValue,
    right: RuntimeValue,
) -> Result<RuntimeValue, BinaryError> {
    if matches!(
        operator,
        BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight
    ) {
        return shift_binary(operator, left, right);
    }
    match (&left, &right) {
        (
            RuntimeValue::Signed {
                width: left_width,
                value: left,
            },
            RuntimeValue::Signed {
                width: right_width,
                value: right,
            },
        ) if left_width == right_width => {
            return signed_binary(operator, *left_width, *left, *right);
        }
        (
            RuntimeValue::Unsigned {
                width: left_width,
                value: left,
            },
            RuntimeValue::Unsigned {
                width: right_width,
                value: right,
            },
        ) if left_width == right_width => {
            return unsigned_binary(operator, *left_width, *left, *right);
        }
        (RuntimeValue::Float32(left), RuntimeValue::Float32(right)) => {
            return float32_binary(operator, *left, *right);
        }
        (RuntimeValue::Float64(left), RuntimeValue::Float64(right)) => {
            return float64_binary(operator, *left, *right);
        }
        _ => {}
    }
    match operator {
        BinaryOperator::Equal => Ok(RuntimeValue::Bool(language_equal(&left, &right))),
        BinaryOperator::NotEqual => Ok(RuntimeValue::Bool(!language_equal(&left, &right))),
        BinaryOperator::Less
        | BinaryOperator::LessEqual
        | BinaryOperator::Greater
        | BinaryOperator::GreaterEqual => ordered_binary(operator, &left, &right),
        _ => Err(BinaryError::Invalid),
    }
}

fn shift_binary(
    operator: BinaryOperator,
    left: RuntimeValue,
    right: RuntimeValue,
) -> Result<RuntimeValue, BinaryError> {
    let width = match &left {
        RuntimeValue::Signed { width, value }
            if !matches!(width, IntegerWidth::Pointer32 | IntegerWidth::Pointer64)
                && signed_fits(*width, *value) =>
        {
            *width
        }
        RuntimeValue::Unsigned { width, value } if unsigned_fits(*width, *value) => *width,
        _ => return Err(BinaryError::Invalid),
    };
    let count = match right {
        RuntimeValue::Signed { width, value }
            if !matches!(width, IntegerWidth::Pointer32 | IntegerWidth::Pointer64)
                && signed_fits(width, value) =>
        {
            u128::try_from(value).map_err(|_| BinaryError::Panic(PanicPayload::InvalidShift))?
        }
        RuntimeValue::Unsigned { width, value } if unsigned_fits(width, value) => value,
        _ => return Err(BinaryError::Invalid),
    };
    if count >= u128::from(width.bits()) {
        return Err(BinaryError::Panic(PanicPayload::InvalidShift));
    }
    let count = count as u32;
    match left {
        RuntimeValue::Signed { value, .. } => {
            let shifted = if operator == BinaryOperator::ShiftLeft {
                value << count
            } else {
                value >> count
            };
            let extension = 128 - width.bits();
            Ok(RuntimeValue::Signed {
                width,
                value: (shifted << extension) >> extension,
            })
        }
        RuntimeValue::Unsigned { value, .. } => {
            let mask = u128::MAX >> (128 - width.bits());
            let shifted = if operator == BinaryOperator::ShiftLeft {
                value << count
            } else {
                value >> count
            };
            Ok(RuntimeValue::Unsigned {
                width,
                value: shifted & mask,
            })
        }
        _ => unreachable!("integer left operand was checked above"),
    }
}

fn signed_binary(
    operator: BinaryOperator,
    width: IntegerWidth,
    left: i128,
    right: i128,
) -> Result<RuntimeValue, BinaryError> {
    let value = match operator {
        BinaryOperator::Add => left.checked_add(right),
        BinaryOperator::Subtract => left.checked_sub(right),
        BinaryOperator::Multiply => left.checked_mul(right),
        BinaryOperator::Divide if right == 0 => {
            return Err(BinaryError::Panic(PanicPayload::DivideByZero));
        }
        BinaryOperator::Divide => left.checked_div(right),
        BinaryOperator::Remainder if right == 0 => {
            return Err(BinaryError::Panic(PanicPayload::DivideByZero));
        }
        BinaryOperator::Remainder
            if right == -1
                && left
                    .checked_neg()
                    .is_none_or(|value| !signed_fits(width, value)) =>
        {
            return Err(BinaryError::Panic(PanicPayload::Overflow));
        }
        BinaryOperator::Remainder => left.checked_rem(right),
        BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight => {
            unreachable!("shifts dispatch before same-type arithmetic")
        }
        BinaryOperator::BitAnd => Some(left & right),
        BinaryOperator::BitOr => Some(left | right),
        BinaryOperator::BitXor => Some(left ^ right),
        BinaryOperator::Equal => return Ok(RuntimeValue::Bool(left == right)),
        BinaryOperator::NotEqual => return Ok(RuntimeValue::Bool(left != right)),
        BinaryOperator::Less => return Ok(RuntimeValue::Bool(left < right)),
        BinaryOperator::LessEqual => return Ok(RuntimeValue::Bool(left <= right)),
        BinaryOperator::Greater => return Ok(RuntimeValue::Bool(left > right)),
        BinaryOperator::GreaterEqual => return Ok(RuntimeValue::Bool(left >= right)),
    }
    .filter(|value| signed_fits(width, *value))
    .ok_or(BinaryError::Panic(PanicPayload::Overflow))?;
    Ok(RuntimeValue::Signed { width, value })
}

fn unsigned_binary(
    operator: BinaryOperator,
    width: IntegerWidth,
    left: u128,
    right: u128,
) -> Result<RuntimeValue, BinaryError> {
    let value = match operator {
        BinaryOperator::Add => left.checked_add(right),
        BinaryOperator::Subtract => left.checked_sub(right),
        BinaryOperator::Multiply => left.checked_mul(right),
        BinaryOperator::Divide if right == 0 => {
            return Err(BinaryError::Panic(PanicPayload::DivideByZero));
        }
        BinaryOperator::Divide => left.checked_div(right),
        BinaryOperator::Remainder if right == 0 => {
            return Err(BinaryError::Panic(PanicPayload::DivideByZero));
        }
        BinaryOperator::Remainder => left.checked_rem(right),
        BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight => {
            unreachable!("shifts dispatch before same-type arithmetic")
        }
        BinaryOperator::BitAnd => Some(left & right),
        BinaryOperator::BitOr => Some(left | right),
        BinaryOperator::BitXor => Some(left ^ right),
        BinaryOperator::Equal => return Ok(RuntimeValue::Bool(left == right)),
        BinaryOperator::NotEqual => return Ok(RuntimeValue::Bool(left != right)),
        BinaryOperator::Less => return Ok(RuntimeValue::Bool(left < right)),
        BinaryOperator::LessEqual => return Ok(RuntimeValue::Bool(left <= right)),
        BinaryOperator::Greater => return Ok(RuntimeValue::Bool(left > right)),
        BinaryOperator::GreaterEqual => return Ok(RuntimeValue::Bool(left >= right)),
    }
    .filter(|value| unsigned_fits(width, *value))
    .ok_or(BinaryError::Panic(PanicPayload::Overflow))?;
    Ok(RuntimeValue::Unsigned { width, value })
}

fn signed_fits(width: IntegerWidth, value: i128) -> bool {
    let bits = width.bits();
    bits == 128 || {
        let limit = 1_i128 << (bits - 1);
        (-limit..limit).contains(&value)
    }
}

fn unsigned_fits(width: IntegerWidth, value: u128) -> bool {
    width.bits() == 128 || value < (1_u128 << width.bits())
}

fn float32_binary(
    operator: BinaryOperator,
    left_bits: u32,
    right_bits: u32,
) -> Result<RuntimeValue, BinaryError> {
    let left = f32::from_bits(left_bits);
    let right = f32::from_bits(right_bits);
    match operator {
        BinaryOperator::Add
        | BinaryOperator::Subtract
        | BinaryOperator::Multiply
        | BinaryOperator::Divide
        | BinaryOperator::Remainder => {
            let result = match operator {
                BinaryOperator::Add => left + right,
                BinaryOperator::Subtract => left - right,
                BinaryOperator::Multiply => left * right,
                BinaryOperator::Divide => left / right,
                BinaryOperator::Remainder => left % right,
                _ => unreachable!(),
            };
            Ok(RuntimeValue::Float32(if result.is_nan() {
                0x7fc0_0000
            } else {
                result.to_bits()
            }))
        }
        BinaryOperator::Equal => Ok(RuntimeValue::Bool(left == right)),
        BinaryOperator::NotEqual => Ok(RuntimeValue::Bool(left != right)),
        BinaryOperator::Less => Ok(RuntimeValue::Bool(left < right)),
        BinaryOperator::LessEqual => Ok(RuntimeValue::Bool(left <= right)),
        BinaryOperator::Greater => Ok(RuntimeValue::Bool(left > right)),
        BinaryOperator::GreaterEqual => Ok(RuntimeValue::Bool(left >= right)),
        BinaryOperator::ShiftLeft
        | BinaryOperator::ShiftRight
        | BinaryOperator::BitAnd
        | BinaryOperator::BitOr
        | BinaryOperator::BitXor => Err(BinaryError::Invalid),
    }
}

fn float64_binary(
    operator: BinaryOperator,
    left_bits: u64,
    right_bits: u64,
) -> Result<RuntimeValue, BinaryError> {
    let left = f64::from_bits(left_bits);
    let right = f64::from_bits(right_bits);
    match operator {
        BinaryOperator::Add
        | BinaryOperator::Subtract
        | BinaryOperator::Multiply
        | BinaryOperator::Divide
        | BinaryOperator::Remainder => {
            let result = match operator {
                BinaryOperator::Add => left + right,
                BinaryOperator::Subtract => left - right,
                BinaryOperator::Multiply => left * right,
                BinaryOperator::Divide => left / right,
                BinaryOperator::Remainder => left % right,
                _ => unreachable!(),
            };
            Ok(RuntimeValue::Float64(if result.is_nan() {
                0x7ff8_0000_0000_0000
            } else {
                result.to_bits()
            }))
        }
        BinaryOperator::Equal => Ok(RuntimeValue::Bool(left == right)),
        BinaryOperator::NotEqual => Ok(RuntimeValue::Bool(left != right)),
        BinaryOperator::Less => Ok(RuntimeValue::Bool(left < right)),
        BinaryOperator::LessEqual => Ok(RuntimeValue::Bool(left <= right)),
        BinaryOperator::Greater => Ok(RuntimeValue::Bool(left > right)),
        BinaryOperator::GreaterEqual => Ok(RuntimeValue::Bool(left >= right)),
        BinaryOperator::ShiftLeft
        | BinaryOperator::ShiftRight
        | BinaryOperator::BitAnd
        | BinaryOperator::BitOr
        | BinaryOperator::BitXor => Err(BinaryError::Invalid),
    }
}

fn ordered_binary(
    operator: BinaryOperator,
    left: &RuntimeValue,
    right: &RuntimeValue,
) -> Result<RuntimeValue, BinaryError> {
    let order = match (left, right) {
        (RuntimeValue::Character(left), RuntimeValue::Character(right)) => left.partial_cmp(right),
        (RuntimeValue::Text(left), RuntimeValue::Text(right)) => left.partial_cmp(right),
        _ => return Err(BinaryError::Invalid),
    };
    let result = match operator {
        BinaryOperator::Less => order.is_some_and(|order| order.is_lt()),
        BinaryOperator::LessEqual => order.is_some_and(|order| order.is_le()),
        BinaryOperator::Greater => order.is_some_and(|order| order.is_gt()),
        BinaryOperator::GreaterEqual => order.is_some_and(|order| order.is_ge()),
        _ => return Err(BinaryError::Invalid),
    };
    Ok(RuntimeValue::Bool(result))
}

fn apply_unary(operator: UnaryOperator, value: RuntimeValue) -> Result<RuntimeValue, BinaryError> {
    match (operator, value) {
        (UnaryOperator::LogicalNot, RuntimeValue::Bool(value)) => Ok(RuntimeValue::Bool(!value)),
        (UnaryOperator::Negate, RuntimeValue::Float32(bits)) => {
            Ok(RuntimeValue::Float32(if f32::from_bits(bits).is_nan() {
                0x7fc0_0000
            } else {
                bits ^ 0x8000_0000
            }))
        }
        (UnaryOperator::Negate, RuntimeValue::Float64(bits)) => {
            Ok(RuntimeValue::Float64(if f64::from_bits(bits).is_nan() {
                0x7ff8_0000_0000_0000
            } else {
                bits ^ 0x8000_0000_0000_0000
            }))
        }
        (UnaryOperator::Negate, RuntimeValue::Signed { width, value }) => value
            .checked_neg()
            .filter(|value| signed_fits(width, *value))
            .map(|value| RuntimeValue::Signed { width, value })
            .ok_or(BinaryError::Panic(PanicPayload::Overflow)),
        (UnaryOperator::BitwiseNot, RuntimeValue::Signed { width, value }) => {
            let value = if width.bits() == 128 {
                !value
            } else {
                let shift = 128 - width.bits();
                (!value << shift) >> shift
            };
            Ok(RuntimeValue::Signed { width, value })
        }
        (UnaryOperator::BitwiseNot, RuntimeValue::Unsigned { width, value }) => {
            let mask = if width.bits() == 128 {
                u128::MAX
            } else {
                (1_u128 << width.bits()) - 1
            };
            Ok(RuntimeValue::Unsigned {
                width,
                value: !value & mask,
            })
        }
        _ => Err(BinaryError::Invalid),
    }
}

/// Compare checked values by ANVL equality, ignoring logical box allocation ordinals.
pub fn language_equal(left: &RuntimeValue, right: &RuntimeValue) -> bool {
    let mut pending = vec![(left, right)];
    while let Some((left, right)) = pending.pop() {
        match (left, right) {
            (RuntimeValue::Unit, RuntimeValue::Unit) => {}
            (RuntimeValue::Bool(left), RuntimeValue::Bool(right)) if left == right => {}
            (RuntimeValue::Character(left), RuntimeValue::Character(right)) if left == right => {}
            (
                RuntimeValue::Signed {
                    width: left_width,
                    value: left,
                },
                RuntimeValue::Signed {
                    width: right_width,
                    value: right,
                },
            ) if left_width == right_width && left == right => {}
            (
                RuntimeValue::Unsigned {
                    width: left_width,
                    value: left,
                },
                RuntimeValue::Unsigned {
                    width: right_width,
                    value: right,
                },
            ) if left_width == right_width && left == right => {}
            (RuntimeValue::Float32(left), RuntimeValue::Float32(right))
                if f32::from_bits(*left) == f32::from_bits(*right) => {}
            (RuntimeValue::Float64(left), RuntimeValue::Float64(right))
                if f64::from_bits(*left) == f64::from_bits(*right) => {}
            (RuntimeValue::Text(left), RuntimeValue::Text(right)) if left == right => {}
            (RuntimeValue::Tuple(left), RuntimeValue::Tuple(right))
            | (RuntimeValue::Array(left), RuntimeValue::Array(right))
                if left.len() == right.len() =>
            {
                pending.extend(left.iter().zip(right.iter()));
            }
            (
                RuntimeValue::Record {
                    definition: left_definition,
                    fields: left,
                },
                RuntimeValue::Record {
                    definition: right_definition,
                    fields: right,
                },
            ) if left_definition == right_definition && left.len() == right.len() => {
                pending.extend(left.iter().zip(right.iter()));
            }
            (
                RuntimeValue::Variant {
                    definition: left_definition,
                    variant_ordinal: left_ordinal,
                    payload: left,
                },
                RuntimeValue::Variant {
                    definition: right_definition,
                    variant_ordinal: right_ordinal,
                    payload: right,
                },
            ) if left_definition == right_definition && left_ordinal == right_ordinal => {
                match (left, right) {
                    (None, None) => {}
                    (Some(left), Some(right)) => pending.push((left, right)),
                    _ => return false,
                }
            }
            (
                RuntimeValue::LogicalBox { value: left, .. },
                RuntimeValue::LogicalBox { value: right, .. },
            ) => pending.push((left, right)),
            _ => return false,
        }
    }
    true
}

#[cfg(test)]
mod metadata_probe;

#[cfg(test)]
mod tests {
    use super::{AllocationExtentError, TargetPointerWidth, checked_text_extent};

    #[test]
    fn byte_runs_charge_every_leaf_and_check_target_before_limits() {
        use super::*;
        let owner =
            DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
                .unwrap();
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
            .target_pointer_width(TargetPointerWidth::W32);
        let body = builder
            .add_node(owner.clone(), SemanticOp::Literal(RuntimeValue::Unit))
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(owner.clone(), [], body))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let mut machine = Machine::new(
            &graph,
            MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
            ReferenceCostPolicy::ElementChargeV2,
        );
        let byte = |value| RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        };
        let mut slots = vec![byte(0); 4096];
        slots[4095] = byte(255);
        let record = |slots: Vec<RuntimeValue>| RuntimeValue::Record {
            definition: owner.clone(),
            fields: vec![
                RuntimeValue::Array(slots.into()),
                RuntimeValue::Array(Box::new([])),
            ]
            .into(),
        };
        // Three structural visits, but 4096 leaves plus both arrays and the record are charged.
        let input = record(slots.clone());
        assert_eq!(value_nodes(&input).count(), 3);
        assert_eq!(
            input.checked_shape(),
            Some(ValueShape {
                bytes: 4096,
                elements: 4099,
                maximum_depth: 3
            })
        );
        let mut facts = ValueFacts::new(&input);
        assert_eq!(facts.shape(), Some((4096, 4099, 3)));
        let RuntimeValue::Record { fields, .. } = &input else {
            unreachable!()
        };
        facts.replace(&fields[0], &RuntimeValue::Unit, 2);
        assert_eq!(facts.shape(), Some((0, 3, 2)));
        machine.limits = machine
            .limits
            .with_value_elements(4099)
            .with_value_bytes(4096);
        assert!(matches!(
            machine.value(input),
            Step::Signal(Signal::Value(_))
        ));
        // The last slot in storage and the last child visited by the reverse scan.
        for position in [4095, 0] {
            let mut slots = slots.clone();
            slots[position] = RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value: 0,
            };
            let mixed = record(slots);
            assert!(!runtime_value_matches_target(
                &mixed,
                TargetPointerWidth::W32
            ));
            assert!(runtime_value_matches_target(
                &mixed,
                TargetPointerWidth::W64
            ));
            let facts = ValueFacts::new(&mixed);
            assert_eq!(facts.shape(), Some((4103, 4099, 3)));
            assert!(!facts.valid(TargetPointerWidth::W32));
            assert!(facts.valid(TargetPointerWidth::W64));
            assert!(matches!(
                machine.value(mixed),
                Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch))
            ));
        }
        assert!(matches!(
            machine.value(byte(0)),
            Step::Signal(Signal::Limit(EvaluationLimit::ValueElements))
        ));
        assert_eq!(
            (
                machine.counters.value_bytes,
                machine.counters.value_elements
            ),
            (4096, 4099)
        );
    }

    #[test]
    fn byte_runs_exclude_malformed_and_mixed_interiors() {
        use super::*;
        let byte = |value| RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        };
        let array = |middle| RuntimeValue::Array(vec![byte(1), middle, byte(2)].into());
        let malformed = array(byte(256));
        assert_eq!(value_nodes(&malformed).count(), 4);
        assert!(!valid_runtime_value(&malformed));
        // Raw metadata describes width, even when admission rejects the payload.
        assert_eq!(ValueFacts::new(&malformed).shape(), Some((3, 4, 2)));
        let mixed = array(RuntimeValue::Text("xyz".into()));
        let facts = ValueFacts::new(&mixed);
        assert!(facts.is_affine());
        assert_eq!(facts.shape(), Some((5, 4, 2)));
        assert_eq!(
            mixed.checked_shape(),
            Some(ValueShape {
                bytes: 5,
                elements: 4,
                maximum_depth: 2
            })
        );
    }

    #[test]
    fn sparse_local_sites_preserve_owners_and_recursive_copyback() {
        use super::Signal::{Invalid, Limit, Value};
        use super::*;
        use RuntimeValue::{Bool, Unit};
        use Step::{Control, Signal as Done};
        let key = |digit: &str| {
            BinderId::new(
                DigestDescriptor::parse(
                    "anvl-digest/1",
                    "definition-v2",
                    "sha256",
                    &digit.repeat(64),
                )
                .unwrap(),
                u32::MAX,
                u32::MAX,
            )
        };
        let a = key("a");
        let b = key("b");
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
        let mut add = |binder: &BinderId| {
            let owner = binder.owner().clone();
            let read = builder
                .add_node(
                    owner.clone(),
                    SemanticOp::LocalRead {
                        binder: binder.clone(),
                    },
                )
                .unwrap();
            let write = builder
                .add_node(
                    owner.clone(),
                    SemanticOp::LocalWrite {
                        binder: binder.clone(),
                        value: read,
                    },
                )
                .unwrap();
            builder
                .add_definition(ExecutableDefinition::new(owner, [], write))
                .unwrap()
        };
        let entry = add(&b);
        add(&a);
        let graph = builder.finish(entry).unwrap();
        assert_eq!(graph.local_keys, [a.clone(), b.clone()]);
        // b was emitted first, but a sorts first. Both uses of each key share one slot.
        assert_eq!(graph.local_slots, [1, 1, 0, 0]);
        let mut machine = Machine::new(
            &graph,
            MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
            ReferenceCostPolicy::Legacy,
        );
        assert!(matches!(
            machine.enter(NodeIndex(0)),
            Done(Invalid(InvalidInput::UnknownBinder))
        ));
        assert!(matches!(machine.enter(NodeIndex(1)), Control(NodeIndex(0))));
        let write = machine.continuations.pop().unwrap();
        assert!(matches!(
            machine.resume(write, Unit),
            Done(Invalid(InvalidInput::UnknownBinder))
        ));
        assert_eq!(machine.environment.len(), 0);
        machine.environment.insert(a.clone(), Bool(true));
        machine.environment.insert(b.clone(), Unit);
        // A separately parsed equal key shadows the caller. The colliding
        // caller destination must receive the callee version before restore.
        let saved_a = machine.environment.insert(key("a"), Unit);
        machine.counters.call_frames = 1;
        assert!(matches!(machine.enter(NodeIndex(3)), Control(NodeIndex(2))));
        let write = machine.continuations.pop().unwrap();
        assert!(matches!(
            machine.resume(write, Bool(false)),
            Done(Value(Bool(false)))
        ));
        assert_eq!(machine.environment.len(), 2);
        assert!(matches!(
            machine.enter(NodeIndex(2)),
            Done(Value(Bool(false)))
        ));
        assert!(matches!(machine.enter(NodeIndex(0)), Done(Value(Unit))));
        // Legacy charged one forwarded write and two scalar reads.
        assert_eq!(machine.counters.value_elements, 3);
        machine.limits = machine.limits.with_value_elements(3);
        assert!(matches!(
            machine.enter(NodeIndex(2)),
            Done(Limit(EvaluationLimit::ValueElements))
        ));
        assert!(matches!(
            machine.read_local(&key("c")),
            Done(Invalid(InvalidInput::UnknownBinder))
        ));
        assert_eq!(machine.counters.value_elements, 3);
        machine.close_call(
            vec![(a.clone(), saved_a)],
            vec![(a.clone(), b.clone(), Box::new([]))],
        );
        assert_eq!(machine.environment.get(&a), Some(&Bool(true)));
        assert_eq!(machine.environment.get(&b), Some(&Bool(false)));
        assert_eq!(machine.environment.len(), 2);
    }

    #[test]
    fn borrowed_base_guard_checks_depth_target_and_cached_budget_before_index() {
        use super::*;
        let owner =
            DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
                .unwrap();
        let binder = BinderId::new(owner.clone(), 0, 0);
        let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
            .target_pointer_width(TargetPointerWidth::W32);
        let index = builder
            .add_node(
                owner.clone(),
                SemanticOp::Literal(RuntimeValue::Unsigned {
                    width: IntegerWidth::Pointer32,
                    value: 0,
                }),
            )
            .unwrap();
        let entry = builder
            .add_definition(ExecutableDefinition::new(owner, [], index))
            .unwrap();
        let graph = builder.finish(entry).unwrap();
        let subject = graph.nodes[index.0 as usize].subject.clone();
        let mut machine = Machine::new(
            &graph,
            MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
            ReferenceCostPolicy::BorrowedIndexV1,
        );
        // Deliberately exercise the private read boundary AFTER input admission.
        // Public entry-admission rejection cannot stand in for these defenses.
        machine.environment.insert(
            binder.clone(),
            RuntimeValue::Array(vec![RuntimeValue::Array(vec![RuntimeValue::Unit].into())].into()),
        );
        machine.limits = machine.limits.with_value_depth(2);
        machine.continuations.push(Continuation::IndexBase {
            index,
            subject: subject.clone(),
        });
        assert!(matches!(
            machine.read_local(&binder),
            Step::Signal(Signal::Limit(EvaluationLimit::ValueDepth))
        ));
        assert_eq!(machine.counters.value_elements, 0);
        machine.limits = machine.limits.with_value_depth(256);
        machine.environment.insert(
            binder.clone(),
            RuntimeValue::Array(
                vec![
                    RuntimeValue::Unit,
                    RuntimeValue::Unsigned {
                        width: IntegerWidth::Pointer64,
                        value: 0,
                    },
                ]
                .into(),
            ),
        );
        assert!(matches!(
            machine.read_local(&binder),
            Step::Signal(Signal::Invalid(InvalidInput::TypeMismatch))
        ));
        machine.environment.insert(
            binder.clone(),
            RuntimeValue::Array(vec![RuntimeValue::Unit; 4].into()),
        );
        machine.limits = machine.limits.with_value_elements(1);
        assert!(matches!(machine.read_local(&binder), Step::Control(next) if next == index));
        assert_eq!(
            (
                machine.counters.value_elements,
                machine.counters.value_bytes
            ),
            (1, 0)
        );
        machine.continuations.clear();
        machine
            .continuations
            .push(Continuation::IndexBase { index, subject });
        assert!(matches!(
            machine.read_local(&binder),
            Step::Signal(Signal::Limit(EvaluationLimit::ValueElements))
        ));
        machine.limits = machine.limits.with_value_elements(usize::MAX);
        machine.counters.value_elements = usize::MAX;
        machine.counters.value_bytes = 13;
        assert!(matches!(
            machine.read_local(&binder),
            Step::Signal(Signal::Limit(EvaluationLimit::CounterOverflow))
        ));
        assert_eq!(
            (
                machine.counters.value_elements,
                machine.counters.value_bytes
            ),
            (usize::MAX, 13)
        );
    }

    #[test]
    fn consuming_observation_preserves_payload_buffers_and_stopped_evidence() {
        use super::*;
        for stopped in [false, true] {
            let observation = Observation {
                complete: !stopped,
                outcome: (!stopped).then(|| Outcome::Return(RuntimeValue::Text("return".into()))),
                limit: stopped.then_some(EvaluationLimit::Transitions),
                invalid: None,
                host_events: Box::new([]),
                allocation_events: Box::new([]),
                inout_outputs: Box::new([RuntimeValue::Text("inout".into())]),
                audit: AuditCounters {
                    array_write_copies: 0,
                    transitions: 1,
                    maximum_continuations: 0,
                    maximum_locals: 0,
                    maximum_call_frames: 0,
                    heap_objects: 0,
                    value_bytes: 0,
                    value_elements: 0,
                    drops: Box::new([]),
                    temporary_drops: Box::new([]),
                },
            };
            let expected = observation.semantic_observation();
            let inout_pointer = observation.inout_outputs.as_ptr();
            let RuntimeValue::Text(inout) = &observation.inout_outputs[0] else {
                panic!()
            };
            let text_pointer = inout.as_ptr();
            let return_pointer = match &observation.outcome {
                Some(Outcome::Return(RuntimeValue::Text(value))) => Some(value.as_ptr()),
                _ => None,
            };
            let semantic = observation.into_semantic_observation();
            assert_eq!(semantic, expected);
            assert_eq!(semantic.inout_outputs.as_ptr(), inout_pointer);
            let RuntimeValue::Text(inout) = &semantic.inout_outputs[0] else {
                panic!()
            };
            assert_eq!(inout.as_ptr(), text_pointer);
            if let Some(Outcome::Return(RuntimeValue::Text(value))) = &semantic.outcome {
                assert_eq!(Some(value.as_ptr()), return_pointer);
            }
        }
    }

    #[test]
    fn logical_text_extent_respects_the_explicit_target_width() {
        let overflow = checked_text_extent(u32::MAX as u64, 1, TargetPointerWidth::W32);
        assert_eq!(overflow, Err(AllocationExtentError::Overflow));
        assert_eq!(
            checked_text_extent(u32::MAX as u64, 1, TargetPointerWidth::W64),
            Ok(u32::MAX as u64 + 1)
        );
    }
}
