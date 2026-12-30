use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use anvl_runtime::{
    AllocError, AllocationOperation, AllocationResponse, BinaryOperator, EvaluationLimit,
    HostEvent, HostResponse, IntegerWidth, InvalidInput, MachineInput, Outcome, PanicInfo,
    PanicPayload, ReferenceCostPolicy, ResourceAbort, RuntimeValue, SemanticObservation,
    TargetPointerWidth, TextSnapshot, UnaryOperator, ValueFacts, ValueProjection,
};
use anvl_type::{CanonicalType, PrimitiveType};

use super::{
    Block, CheckedOperation, Constant, Edge, EdgeArgument, Operation, PatternShape, PatternStep,
    PatternValue, ProjectionKind, PureOperation, SsaType, Terminator, ValueId, VerifiedFunction,
    VerifiedProgram,
};

#[derive(Clone, Debug)]
enum MachineValue {
    Language(StoredValue),
    Panic(PanicInfo),
    Access,
    Checked(CheckedValue),
    Accounting {
        shape: Option<(usize, usize, usize)>,
        valid32: bool,
        valid64: bool,
        borrowed: bool,
    },
}

// Interpreter-private immutable storage. Sharing does not change logical limit
// accounting: each SSA binding still contributes its full shape at every step.
#[derive(Clone, Debug)]
struct StoredValue {
    value: Rc<StoredData>,
    shape: Option<(usize, usize, usize)>,
    valid32: bool,
    valid64: bool,
    // Only a projected write needs the per-depth counts. Share them with
    // snapshots until a write detaches the corresponding value.
    facts: Option<Rc<ValueFacts>>,
}

#[derive(Clone, Debug)]
enum StoredData {
    Value(RuntimeValue),
    Text(TextSnapshot),
    Bytes(Box<[u8]>),
    View {
        root: Rc<StoredData>,
        path: Box<[ValueProjection]>,
    },
    /// What a panicking call hands back for an `inout` value it had taken. The
    /// caller only drops it or passes it on.
    Gone,
}

impl StoredData {
    fn borrowed(&self, path: &[ValueProjection]) -> Option<&RuntimeValue> {
        match self {
            Self::Value(value) => value.project(path),
            Self::Text(text) => text.value().project(path),
            Self::View { root, path: prefix } => root.borrowed(prefix)?.project(path),
            Self::Bytes(_) | Self::Gone => None,
        }
    }
    fn has_path(&self, path: &[ValueProjection]) -> bool {
        match self {
            Self::Value(value) => value.project(path).is_some(),
            Self::Text(_) => path.is_empty(),
            Self::Gone => false,
            Self::Bytes(bytes) => {
                matches!(path, [ValueProjection::Index(index)] if *index < bytes.len())
            }
            Self::View { root, path: prefix } => {
                root.has_path(&prefix.iter().chain(path).copied().collect::<Vec<_>>())
            }
        }
    }

    fn path_value(&self, path: &[ValueProjection]) -> Option<RuntimeValue> {
        match self {
            Self::Value(value) => value.project(path).cloned(),
            Self::Text(text) => text.value().project(path).cloned(),
            Self::Bytes(_) => match path {
                [] => Some(self.to_runtime()),
                [ValueProjection::Index(index)] => self.index(*index),
                _ => None,
            },
            Self::Gone => None,
            Self::View { root, path: prefix } => {
                root.path_value(&prefix.iter().chain(path).copied().collect::<Vec<_>>())
            }
        }
    }
    fn to_runtime(&self) -> RuntimeValue {
        match self {
            Self::Value(value) => value.clone(),
            Self::Text(text) => text.value().clone(),
            Self::View { root, path } => root.path_value(path).expect("validated view"),
            Self::Gone => unreachable!("only dropped or passed on"),
            Self::Bytes(bytes) => RuntimeValue::Array(
                bytes
                    .iter()
                    .map(|byte| RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: u128::from(*byte),
                    })
                    .collect(),
            ),
        }
    }

    fn index(&self, index: usize) -> Option<RuntimeValue> {
        match self {
            Self::Bytes(bytes) => bytes.get(index).map(|byte| RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: u128::from(*byte),
            }),
            Self::Value(RuntimeValue::Tuple(values) | RuntimeValue::Array(values)) => {
                values.get(index).cloned()
            }
            Self::View { .. } => self.borrowed(&[ValueProjection::Index(index)]).cloned(),
            value => panic!("verified index base was invalid: {value:?}"),
        }
    }
}

impl MachineValue {
    fn uncharged_snapshot(&self) -> bool {
        match self {
            Self::Language(value) => {
                value.shape == Some((0, 0, 0))
                    && matches!(value.value.as_ref(), StoredData::View { .. })
            }
            Self::Accounting { borrowed, .. } => *borrowed,
            _ => false,
        }
    }
    fn language(value: RuntimeValue) -> Self {
        Self::Language(StoredValue::new(value))
    }
}

impl StoredValue {
    fn snapshot(&self, policy: ReferenceCostPolicy) -> Self {
        let (root, path) = match self.value.as_ref() {
            StoredData::View { root, path } => (root.clone(), path.clone()),
            _ => (self.value.clone(), Box::new([]) as Box<[ValueProjection]>),
        };
        Self {
            value: Rc::new(StoredData::View { root, path }),
            shape: if policy.charges_elements() {
                self.shape.map(|shape| (0, 1, shape.2))
            } else {
                Some((0, 0, 0))
            },
            valid32: self.valid32,
            valid64: self.valid64,
            facts: None,
        }
    }
    fn copied(self) -> Self {
        if matches!(self.value.as_ref(), StoredData::View { .. }) {
            Self::new(self.value.to_runtime())
        } else {
            self
        }
    }

    fn project(&self, step: ValueProjection, policy: ReferenceCostPolicy) -> Option<Self> {
        if policy.charges_elements()
            && self.value.borrowed(&[step]).is_some_and(|value| {
                matches!(
                    value,
                    RuntimeValue::Array(_) | RuntimeValue::Record { .. } | RuntimeValue::Tuple(_)
                )
            })
        {
            let (root, mut path) = match self.value.as_ref() {
                StoredData::View { root, path } => (root.clone(), path.to_vec()),
                _ => (self.value.clone(), Vec::new()),
            };
            path.push(step);
            Some(Self {
                value: Rc::new(StoredData::View {
                    root,
                    path: path.into(),
                }),
                shape: self.shape.map(|shape| (0, 1, shape.2)),
                valid32: self.valid32,
                valid64: self.valid64,
                facts: None,
            })
        } else {
            self.value.path_value(&[step]).map(Self::new)
        }
    }
    fn place_update(
        mut self,
        path: &[ValueProjection],
        replacement: RuntimeValue,
    ) -> Result<Self, PanicPayload> {
        self = self.copied();
        if !self.value.has_path(path) {
            return Err(PanicPayload::Bounds);
        }
        if matches!(self.value.as_ref(), StoredData::Text(_)) {
            // has_path accepts only replacement of the entire text.
            return Ok(Self::new(replacement));
        }
        let value = match Rc::make_mut(&mut self.value) {
            StoredData::Bytes(bytes) => {
                let [ValueProjection::Index(index)] = path else {
                    unreachable!()
                };
                let RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value,
                } = replacement
                else {
                    unreachable!("verified byte replacement");
                };
                bytes[*index] = u8::try_from(value).expect("verified byte range");
                return Ok(self);
            }
            StoredData::Value(value) => value,
            StoredData::View { .. } | StoredData::Text(_) | StoredData::Gone => {
                unreachable!("no projected write")
            }
        };
        let facts = self
            .facts
            .get_or_insert_with(|| Rc::new(ValueFacts::new(value)));
        let facts = Rc::make_mut(facts);
        let slot = value.project_mut(path).expect("verified place");
        facts.replace(slot, &replacement, path.len() + 1);
        *slot = replacement;
        self.shape = facts.shape();
        self.valid32 = facts.valid(TargetPointerWidth::W32);
        self.valid64 = facts.valid(TargetPointerWidth::W64);
        Ok(self)
    }
    fn new(value: RuntimeValue) -> Self {
        Self::from_runtime(Cow::Owned(value))
    }

    fn from_runtime(value: Cow<'_, RuntimeValue>) -> Self {
        // Compact byte inputs directly from the argument slice before taking
        // ownership, avoiding a temporary clone of every expanded element.
        if let RuntimeValue::Array(values) = value.as_ref()
            && values.iter().all(|value| matches!(value, RuntimeValue::Unsigned { width: IntegerWidth::W8, value } if *value <= u128::from(u8::MAX))) {
            return Self::bytes(values.iter().map(|value| match value {
                RuntimeValue::Unsigned { value, .. } => *value as u8,
                _ => unreachable!(),
            }).collect());
        }
        let value = value.into_owned();
        let shape = value_shape(&value);
        let valid32 = value_matches_target(&value, TargetPointerWidth::W32);
        let valid64 = value_matches_target(&value, TargetPointerWidth::W64);
        Self {
            facts: None,
            value: Rc::new(match value {
                RuntimeValue::Text(text) => StoredData::Text(TextSnapshot::new(text)),
                other => StoredData::Value(other),
            }),
            shape,
            valid32,
            valid64,
        }
    }

    fn bytes(bytes: Box<[u8]>) -> Self {
        let length = bytes.len();
        Self {
            value: Rc::new(StoredData::Bytes(bytes)),
            shape: length
                .checked_add(1)
                .map(|elements| (length, elements, if length == 0 { 1 } else { 2 })),
            valid32: true,
            valid64: true,
            facts: None,
        }
    }

    fn array_update(
        self,
        index: Option<usize>,
        replacement: RuntimeValue,
    ) -> Result<Self, PanicPayload> {
        let index = index.ok_or(PanicPayload::Bounds)?;
        self.place_update(&[ValueProjection::Index(index)], replacement)
    }
}

#[derive(Clone, Debug)]
enum CheckedValue {
    Success(Box<[MachineValue]>),
    Panic(Box<[MachineValue]>),
}

#[derive(Default)]
struct LiveTotals {
    locals: usize,
    bytes: u128,
    elements: u128,
    depths: BTreeMap<usize, usize>,
    invalid32: usize,
    invalid64: usize,
    invalid_shapes: usize,
    visits: u64,
}

impl LiveTotals {
    fn update(&mut self, value: &MachineValue, adding: bool, policy: ReferenceCostPolicy) {
        fn count(total: &mut usize, amount: usize, adding: bool) {
            if adding {
                *total += amount;
            } else {
                *total -= amount;
            }
        }
        count(
            &mut self.locals,
            usize::from(policy.charges_elements() || !value.uncharged_snapshot()),
            adding,
        );
        visit_language_values(value, &mut |shape, valid32, valid64| {
            self.visits = self.visits.saturating_add(1);
            count(&mut self.invalid32, usize::from(!valid32), adding);
            count(&mut self.invalid64, usize::from(!valid64), adding);
            if let Some((bytes, elements, depth)) = shape {
                if adding {
                    self.bytes += bytes as u128;
                    self.elements += elements as u128;
                    *self.depths.entry(depth).or_default() += 1;
                } else {
                    self.bytes -= bytes as u128;
                    self.elements -= elements as u128;
                    let amount = self.depths.get_mut(&depth).expect("accounted depth");
                    *amount -= 1;
                    if *amount == 0 {
                        self.depths.remove(&depth);
                    }
                }
            } else {
                count(&mut self.invalid_shapes, 1, adding);
            }
            Ok(())
        })
        .expect("accounting visits cannot fail");
    }
}

struct ValueStore {
    entries: BTreeMap<ValueId, MachineValue>,
    totals: Rc<RefCell<LiveTotals>>,
    policy: ReferenceCostPolicy,
}

impl ValueStore {
    fn new(
        values: impl IntoIterator<Item = (ValueId, MachineValue)>,
        totals: Rc<RefCell<LiveTotals>>,
        policy: ReferenceCostPolicy,
    ) -> Self {
        let mut store = Self {
            entries: BTreeMap::new(),
            totals,
            policy,
        };
        for (id, value) in values {
            store.insert(id, value);
        }
        store
    }
    fn insert(&mut self, id: ValueId, value: MachineValue) {
        let mut totals = self.totals.borrow_mut();
        if let Some(old) = self.entries.insert(id, value) {
            totals.update(&old, false, self.policy);
        }
        totals.update(&self.entries[&id], true, self.policy);
    }
    fn remove(&mut self, id: &ValueId) -> Option<MachineValue> {
        let value = self.entries.remove(id)?;
        self.totals.borrow_mut().update(&value, false, self.policy);
        Some(value)
    }
    fn get(&self, id: &ValueId) -> Option<&MachineValue> {
        self.entries.get(id)
    }
    fn retain(&mut self, mut keep: impl FnMut(&ValueId, &MachineValue) -> bool) {
        let mut totals = self.totals.borrow_mut();
        self.entries.retain(|id, value| {
            if keep(id, value) {
                true
            } else {
                totals.update(value, false, self.policy);
                false
            }
        });
    }
}

impl std::ops::Index<&ValueId> for ValueStore {
    type Output = MachineValue;
    fn index(&self, id: &ValueId) -> &Self::Output {
        &self.entries[id]
    }
}

impl Drop for ValueStore {
    fn drop(&mut self) {
        let mut totals = self.totals.borrow_mut();
        for value in self.entries.values() {
            totals.update(value, false, self.policy);
        }
    }
}

struct Frame<'program> {
    function: &'program VerifiedFunction,
    block: usize,
    next_instruction: usize,
    values: ValueStore,
    entry_inout: Box<[EntryInout]>,
    entry_inout_ids: Box<[ValueId]>,
    uses: Rc<UsePlan>,
    policy: ReferenceCostPolicy,
    deferred_drops: BTreeSet<ValueId>,
}

enum EntryInout {
    Bound(ValueId),
    Pending {
        outcome: ValueId,
        path: Box<[ValueProjection]>,
        old: RuntimeValue,
    },
    Suspended,
    /// Taken, and not filled again yet.
    Empty,
}

struct UsePlan {
    last_use: Vec<BTreeMap<ValueId, usize>>,
    last_instruction_use: Vec<BTreeMap<ValueId, usize>>,
    drops: Vec<Vec<Vec<ValueId>>>,
    live_in: Vec<BTreeSet<ValueId>>,
}

impl UsePlan {
    fn new(function: &VerifiedFunction) -> Self {
        let blocks = function.function().blocks_ref();
        let mut live_in = vec![BTreeSet::new(); blocks.len()];
        loop {
            let mut changed = false;
            for (index, block) in blocks.iter().enumerate().rev() {
                let mut live = block
                    .terminator()
                    .direct_operands()
                    .collect::<BTreeSet<_>>();
                for edge in block.terminator().edges() {
                    live.extend(live_in[edge.target().get() as usize].iter().copied());
                    live.extend(edge.arguments().iter().map(super::edge_argument_id));
                }
                for instruction in block.instructions().iter().rev() {
                    for result in instruction.results() {
                        live.remove(&result.id());
                    }
                    live.extend(instruction.operation().operands());
                }
                for parameter in block.parameters() {
                    live.remove(&parameter.id());
                }
                if live != live_in[index] {
                    live_in[index] = live;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut last_instruction_use = Vec::new();
        let mut drops = Vec::new();
        let last_use = blocks
            .iter()
            .map(|block| {
                let mut live = block
                    .terminator()
                    .direct_operands()
                    .collect::<BTreeSet<_>>();
                for edge in block.terminator().edges() {
                    live.extend(live_in[edge.target().get() as usize].iter().copied());
                    live.extend(edge.arguments().iter().map(super::edge_argument_id));
                }
                let mut last = BTreeMap::new();
                for (index, instruction) in block.instructions().iter().enumerate() {
                    for operand in instruction.operation().operands() {
                        last.insert(operand, index);
                    }
                }
                last_instruction_use.push(last.clone());
                for value in live {
                    last.insert(value, block.instructions().len());
                }
                let mut dead = vec![Vec::new(); block.instructions().len()];
                for (value, position) in &last {
                    if *position < dead.len() {
                        dead[*position].push(*value);
                    }
                }
                for (index, instruction) in block.instructions().iter().enumerate() {
                    for result in instruction.results() {
                        if !last.contains_key(&result.id()) {
                            dead[index].push(result.id());
                        }
                    }
                }
                drops.push(dead);
                last
            })
            .collect();
        Self {
            last_use,
            last_instruction_use,
            drops,
            live_in,
        }
    }
}

impl<'program> Frame<'program> {
    fn new(
        function: &'program VerifiedFunction,
        arguments: impl IntoIterator<Item = StoredValue>,
        uses: Rc<UsePlan>,
        policy: ReferenceCostPolicy,
        totals: Rc<RefCell<LiveTotals>>,
    ) -> Self {
        let arguments = arguments.into_iter().collect::<Box<[_]>>();
        let block = &function.function().blocks_ref()[0];
        let values = ValueStore::new(
            block
                .parameters()
                .iter()
                .zip(arguments)
                .map(|(parameter, value)| (parameter.id(), MachineValue::Language(value))),
            totals,
            policy,
        );
        let entry_inout = function
            .function()
            .signature()
            .parameter_modes()
            .iter()
            .zip(block.parameters())
            .filter(|(mode, _)| **mode == anvl_runtime::ParameterMode::Inout)
            .map(|(_, value)| EntryInout::Bound(value.id()))
            .collect();
        let entry_inout_ids = function
            .function()
            .signature()
            .parameter_modes()
            .iter()
            .zip(block.parameters())
            .filter(|(mode, _)| **mode == anvl_runtime::ParameterMode::Inout)
            .map(|(_, parameter)| parameter.id())
            .collect();
        Self {
            function,
            block: 0,
            next_instruction: 0,
            values,
            entry_inout,
            entry_inout_ids,
            uses,
            policy,
            deferred_drops: BTreeSet::new(),
        }
    }

    fn block(&self) -> &'program Block {
        &self.function.function().blocks_ref()[self.block]
    }

    fn language(&self, value: ValueId) -> RuntimeValue {
        self.stored(value).value.to_runtime()
    }

    fn stored(&self, value: ValueId) -> &StoredValue {
        match self.values.get(&value) {
            Some(MachineValue::Language(value)) => value,
            other => panic!("verified language value {value:?} was unavailable: {other:?}"),
        }
    }

    fn last_use(&self, value: ValueId) -> bool {
        self.uses.last_use[self.block]
            .get(&value)
            .is_none_or(|position| *position < self.next_instruction)
    }

    fn take(&mut self, value: ValueId) -> MachineValue {
        if !self.last_use(value)
            || self
                .entry_inout
                .iter()
                .any(|root| matches!(root, EntryInout::Bound(id) if *id == value))
        {
            return self.values[&value].clone();
        }
        self.move_value(value)
    }

    fn move_value(&mut self, value: ValueId) -> MachineValue {
        let value_data = self.values.remove(&value).expect("verified last use");
        if !self.policy.charges_elements() {
            self.values.insert(value, accounting(&value_data));
        }
        value_data
    }

    fn update_last_use(&self, value: ValueId) -> bool {
        if self.uses.last_instruction_use[self.block]
            .get(&value)
            .is_some_and(|position| *position >= self.next_instruction)
        {
            return false;
        }
        let Terminator::CheckedSwitch { success, .. } = self.block().terminator() else {
            return self.last_use(value);
        };
        !self.uses.live_in[success.target().get() as usize].contains(&value)
            && !success
                .arguments()
                .iter()
                .any(|argument| super::edge_argument_id(argument) == value)
    }

    fn root_value(&self, ordinal: usize) -> Option<RuntimeValue> {
        match &self.entry_inout[ordinal] {
            EntryInout::Bound(value) => {
                let value = &self.stored(*value).value;
                (!matches!(value.as_ref(), StoredData::Gone)).then(|| value.to_runtime())
            }
            EntryInout::Pending { outcome, path, old } => {
                let MachineValue::Checked(CheckedValue::Success(values)) = &self.values[outcome]
                else {
                    panic!("pending successful write");
                };
                let MachineValue::Language(value) = &values[0] else {
                    panic!("pending array value");
                };
                let mut value = value.value.to_runtime();
                *value.project_mut(path).expect("pending place") = old.clone();
                Some(value)
            }
            EntryInout::Suspended => panic!("active callee supplies suspended inout"),
            EntryInout::Empty => None,
        }
    }

    fn take_stored(&mut self, value: ValueId) -> StoredValue {
        match self.take(value) {
            MachineValue::Language(value) => value,
            _ => panic!("verified language last use"),
        }
    }
}

fn accounting(value: &MachineValue) -> MachineValue {
    let mut shape = Some((0_usize, 0_usize, 0_usize));
    let mut valid32 = true;
    let mut valid64 = true;
    visit_language_values(value, &mut |value_shape, value_valid32, value_valid64| {
        valid32 &= value_valid32;
        valid64 &= value_valid64;
        shape = shape.zip(value_shape).and_then(|(left, right)| {
            Some((
                left.0.checked_add(right.0)?,
                left.1.checked_add(right.1)?,
                left.2.max(right.2),
            ))
        });
        Ok(())
    })
    .expect("infallible metadata retention");
    MachineValue::Accounting {
        shape,
        valid32,
        valid64,
        borrowed: value.uncharged_snapshot(),
    }
}

struct Continuation<'program> {
    caller: Frame<'program>,
    results: Box<[ValueId]>,
    checked: bool,
    entry_inout_ordinals: Box<[Option<usize>]>,
}

fn root_inout(frame: &Frame<'_>, continuations: &[Continuation<'_>]) -> Box<[RuntimeValue]> {
    let mut current = (0..frame.entry_inout.len())
        .map(|ordinal| Some(frame.root_value(ordinal)))
        .collect::<Vec<_>>();
    for continuation in continuations.iter().rev() {
        let mut caller = (0..continuation.caller.entry_inout.len())
            .map(|ordinal| {
                if continuation.entry_inout_ordinals.contains(&Some(ordinal)) {
                    None
                } else {
                    Some(continuation.caller.root_value(ordinal))
                }
            })
            .collect::<Vec<_>>();
        for (value, ordinal) in current
            .iter_mut()
            .zip(continuation.entry_inout_ordinals.iter())
        {
            if let Some(ordinal) = ordinal {
                caller[*ordinal] = value.take();
            }
        }
        current = caller;
    }
    current
        .into_iter()
        .filter_map(|value| value.expect("root inout supplied"))
        .collect()
}

pub struct SsaInterpreter<'program> {
    program: &'program VerifiedProgram,
    input: MachineInput,
    policy: ReferenceCostPolicy,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SsaAuditCounters {
    pub transitions: u64,
    pub peak_value_elements: usize,
    pub peak_value_bytes: usize,
    pub array_copies: u64,
    pub accounting_value_visits: u64,
    pub liveness_entries: usize,
    pub retirement_value_visits: u64,
}

/// Constructed only by an admitted SSA run, never from caller-built observations.
#[derive(Debug)]
pub struct AdmittedSsaOutput(anvl_runtime::StructurallyValidatedOutput);

impl AdmittedSsaOutput {
    pub fn into_output(self) -> anvl_runtime::StructurallyValidatedOutput {
        self.0
    }
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)] // Keep late-error evidence without allocating an error box.
pub enum TypedExecutionError {
    BeforeExecution(anvl_semantic::AdmissionError),
    AfterExecution(anvl_runtime::OutputValidationFailure),
}

impl<'program> SsaInterpreter<'program> {
    /// Validate binding before execution; output failures preserve executed evidence.
    #[allow(clippy::result_large_err)]
    pub fn run_with_typed_output(
        self,
        budget: &mut anvl_semantic::AdmissionBudget,
    ) -> Result<AdmittedSsaOutput, TypedExecutionError> {
        let Self {
            program,
            input,
            policy,
        } = self;
        let admitted = Self::new_with_admitted_input(program, input)
            .map_err(TypedExecutionError::BeforeExecution)?;
        let context = program.nominal_context().expect("admitted context");
        admitted
            .with_cost_policy(policy)
            .run()
            .validate_structure(
                context,
                program.entry(),
                program.target_pointer_width(),
                budget,
            )
            .map(AdmittedSsaOutput)
            .map_err(TypedExecutionError::AfterExecution)
    }
    /// Require both checked-linker admission and the context-bound input proof.
    pub fn new_with_admitted_input(
        program: &'program VerifiedProgram,
        input: MachineInput,
    ) -> Result<Self, anvl_semantic::AdmissionError> {
        if !program.admitted {
            return Err(anvl_semantic::AdmissionError::ContextMismatch);
        }
        let context = program
            .nominal_context()
            .ok_or(anvl_semantic::AdmissionError::ContextMismatch)?;
        input.check_admission(&context, program.entry(), program.target_pointer_width())?;
        Ok(Self {
            program,
            input,
            policy: ReferenceCostPolicy::Legacy,
        })
    }

    pub const fn new(program: &'program VerifiedProgram, input: MachineInput) -> Self {
        Self {
            program,
            input,
            policy: ReferenceCostPolicy::Legacy,
        }
    }

    pub const fn with_cost_policy(mut self, policy: ReferenceCostPolicy) -> Self {
        self.policy = policy;
        self
    }

    pub fn run(self) -> SemanticObservation {
        self.run_with_audit().0
    }

    pub fn run_with_audit(self) -> (SemanticObservation, SsaAuditCounters) {
        let mut audit = SsaAuditCounters::default();
        let observation = self.execute(&mut audit);
        (observation, audit)
    }

    fn execute(self, audit: &mut SsaAuditCounters) -> SemanticObservation {
        let entry = self
            .program
            .function(self.program.entry())
            .expect("verified program entry must exist");
        let initial_inout = || {
            entry
                .function()
                .signature()
                .parameter_modes()
                .iter()
                .zip(self.input.arguments())
                .filter(|(mode, _)| **mode == anvl_runtime::ParameterMode::Inout)
                .map(|(_, value)| value.clone())
                .collect::<Box<[_]>>()
        };
        if entry.function().signature().parameters().len() != self.input.arguments().len()
            || entry
                .function()
                .signature()
                .parameters()
                .iter()
                .zip(self.input.arguments())
                .any(|(ty, value)| {
                    !value_matches_type(value, ty, self.program.target_pointer_width())
                })
            || self
                .input
                .arguments()
                .iter()
                .any(|value| !value_matches_target(value, self.program.target_pointer_width()))
        {
            return halted(
                None,
                Some(InvalidInput::TypeMismatch),
                Vec::new(),
                Vec::new(),
                initial_inout(),
            );
        }
        if self.input.limits().frames() == 0 {
            return halted(
                Some(EvaluationLimit::Frames),
                None,
                Vec::new(),
                Vec::new(),
                initial_inout(),
            );
        }
        if self.input.limits().continuations() == 0 {
            return halted(
                Some(EvaluationLimit::Continuations),
                None,
                Vec::new(),
                Vec::new(),
                initial_inout(),
            );
        }
        let plans = self
            .program
            .functions()
            .iter()
            .map(|function| {
                (
                    function.function().subject().clone(),
                    Rc::new(UsePlan::new(function)),
                )
            })
            .collect::<BTreeMap<_, _>>();
        audit.liveness_entries = plans
            .values()
            .map(|plan| {
                plan.last_use.iter().map(BTreeMap::len).sum::<usize>()
                    + plan
                        .last_instruction_use
                        .iter()
                        .map(BTreeMap::len)
                        .sum::<usize>()
                    + plan.drops.iter().flatten().map(Vec::len).sum::<usize>()
                    + plan.live_in.iter().map(BTreeSet::len).sum::<usize>()
            })
            .sum();
        let mut frame = Frame::new(
            entry,
            self.input
                .arguments()
                .iter()
                .map(|value| StoredValue::from_runtime(Cow::Borrowed(value))),
            plans[entry.function().subject()].clone(),
            self.policy,
            Rc::new(RefCell::new(LiveTotals::default())),
        );
        let mut continuations = Vec::<Continuation<'program>>::new();
        let mut host_cursor = 0usize;
        let mut host_events = Vec::new();
        let mut allocation_cursor = 0usize;
        let mut allocation_events = Vec::new();
        let mut heap_objects = 0usize;
        let mut transitions = 0u64;

        loop {
            commit_pending_entry_inout(&mut frame);
            // Historical policies retain the pre-snapshot SSA counters.
            if !self.policy.charges_elements()
                && let Some(instruction) = frame.block().instructions().get(frame.next_instruction)
                && let Operation::Pure {
                    operation: PureOperation::ArraySnapshot,
                    arguments,
                    ..
                } = instruction.operation()
            {
                let snapshot = frame.stored(arguments[0]).snapshot(self.policy);
                insert_single(&mut frame, instruction, MachineValue::Language(snapshot));
                frame.next_instruction += 1;
                continue;
            }
            if transitions >= self.input.limits().transitions() {
                return halted(
                    Some(EvaluationLimit::Transitions),
                    None,
                    host_events,
                    allocation_events,
                    root_inout(&frame, &continuations),
                );
            }
            transitions = match transitions.checked_add(1) {
                Some(value) => value,
                None => {
                    return halted(
                        Some(EvaluationLimit::CounterOverflow),
                        None,
                        host_events,
                        allocation_events,
                        root_inout(&frame, &continuations),
                    );
                }
            };
            audit.transitions = transitions;
            if let Some(limit) = live_value_limit(
                &frame,
                self.input.limits(),
                self.program.target_pointer_width(),
                None,
                audit,
            ) {
                return halted(
                    Some(limit),
                    None,
                    host_events,
                    allocation_events,
                    root_inout(&frame, &continuations),
                );
            }
            let block = frame.block();
            if frame.next_instruction < block.instructions().len() {
                let instruction = &block.instructions()[frame.next_instruction];
                frame.next_instruction += 1;
                match instruction.operation() {
                    Operation::Constant(constant) => {
                        insert_single(
                            &mut frame,
                            instruction,
                            MachineValue::language(constant_value(constant)),
                        );
                    }
                    Operation::BeginAccess { .. } => {
                        insert_single(&mut frame, instruction, MachineValue::Access);
                    }
                    Operation::EndAccess { .. } | Operation::Drop { .. } => {}
                    Operation::CommitEntryInout { ordinal, value } => {
                        let value_id = *value;
                        let ordinal =
                            usize::try_from(*ordinal).expect("verified entry inout ordinal");
                        frame.entry_inout[ordinal] = EntryInout::Bound(value_id);
                        frame.entry_inout_ids[ordinal] = value_id;
                    }
                    operation @ (Operation::Copy { value } | Operation::Move { value }) => {
                        if matches!(operation, Operation::Move { .. }) {
                            for root in &mut frame.entry_inout {
                                if matches!(root, EntryInout::Bound(id) if id == value) {
                                    *root = EntryInout::Empty;
                                }
                            }
                        }
                        let mut value = frame.take(*value);
                        if matches!(operation, Operation::Copy { .. })
                            && let MachineValue::Language(stored) = value
                        {
                            value = MachineValue::Language(stored.copied());
                        }
                        insert_single(&mut frame, instruction, value);
                    }
                    Operation::Checked {
                        operation: CheckedOperation::Binary(operator),
                        arguments,
                        ..
                    } => {
                        let left = frame.language(arguments[0]);
                        let right = frame.language(arguments[1]);
                        let checked = match checked_binary(*operator, left, right) {
                            Ok(value) => CheckedValue::Success(
                                vec![MachineValue::language(value)].into_boxed_slice(),
                            ),
                            Err(payload) => CheckedValue::Panic(
                                vec![MachineValue::Panic(PanicInfo::new(
                                    frame.function.function().subject().clone(),
                                    instruction
                                        .semantic_subject()
                                        .expect("verified checked operation has a subject")
                                        .clone(),
                                    payload,
                                ))]
                                .into_boxed_slice(),
                            ),
                        };
                        insert_single(&mut frame, instruction, MachineValue::Checked(checked));
                    }
                    Operation::Checked {
                        operation: CheckedOperation::Convert(conversion),
                        arguments,
                        ..
                    } => {
                        let result = conversion
                            .evaluate(
                                frame.language(arguments[0]),
                                self.program.target_pointer_width(),
                            )
                            .map_err(|error| match error {
                                anvl_runtime::ConversionError::Overflow => PanicPayload::Overflow,
                                anvl_runtime::ConversionError::Invalid => {
                                    panic!("verified conversion operand was invalid")
                                }
                            });
                        let checked = checked_outcome(result, &frame, instruction);
                        insert_single(&mut frame, instruction, MachineValue::Checked(checked));
                    }
                    Operation::Checked {
                        operation: CheckedOperation::Unary(operator),
                        arguments,
                        ..
                    } => {
                        let operand = frame.language(arguments[0]);
                        let checked =
                            checked_outcome(checked_unary(*operator, operand), &frame, instruction);
                        insert_single(&mut frame, instruction, MachineValue::Checked(checked));
                    }
                    Operation::Checked {
                        operation: CheckedOperation::Bounds,
                        arguments,
                        ..
                    } => {
                        let index = runtime_index(frame.language(arguments[1]));
                        let result = index
                            .and_then(|index| {
                                frame
                                    .stored(arguments[0])
                                    .project(ValueProjection::Index(index), frame.policy)
                            })
                            .ok_or(PanicPayload::Bounds);
                        let checked = checked_machine_outcome(
                            result.map(MachineValue::Language),
                            &frame,
                            instruction,
                        );
                        insert_single(&mut frame, instruction, MachineValue::Checked(checked));
                    }
                    Operation::Checked {
                        operation: CheckedOperation::ArrayUpdate,
                        arguments,
                        ..
                    } => {
                        let index = runtime_index(frame.language(arguments[1]));
                        let replacement = frame.language(arguments[2]);
                        let base_id = arguments[0];
                        let old = index.and_then(|index| frame.stored(base_id).value.index(index));
                        let reuse = old.is_some() && frame.update_last_use(base_id);
                        let roots = if reuse {
                            frame
                                .entry_inout
                                .iter()
                                .enumerate()
                                .filter_map(|(ordinal, root)| {
                                    matches!(root, EntryInout::Bound(value) if *value == base_id)
                                        .then_some(ordinal)
                                })
                                .collect::<Vec<_>>()
                        } else {
                            Vec::new()
                        };
                        let base = if reuse {
                            match frame.move_value(base_id) {
                                MachineValue::Language(value) => value,
                                _ => unreachable!(),
                            }
                        } else {
                            frame.stored(base_id).clone()
                        };
                        if Rc::strong_count(&base.value) > 1
                            && index.is_some_and(|index| match base.value.as_ref() {
                                StoredData::Bytes(values) => index < values.len(),
                                StoredData::Value(RuntimeValue::Array(values)) => {
                                    index < values.len()
                                }
                                _ => false,
                            })
                        {
                            audit.array_copies += 1;
                        }
                        let result = base.array_update(index, replacement);
                        let checked = checked_machine_outcome(
                            result.map(MachineValue::Language),
                            &frame,
                            instruction,
                        );
                        insert_single(&mut frame, instruction, MachineValue::Checked(checked));
                        for ordinal in roots {
                            frame.entry_inout[ordinal] = EntryInout::Pending {
                                outcome: instruction.results()[0].id(),
                                path: vec![ValueProjection::Index(index.unwrap())].into(),
                                old: old.clone().unwrap(),
                            };
                        }
                    }
                    Operation::Checked {
                        operation: CheckedOperation::PlaceBounds { path },
                        arguments,
                        ..
                    } => {
                        let path = resolved_path(&frame, path, &arguments[1..]);
                        let result = path
                            .filter(|path| frame.stored(arguments[0]).value.has_path(path))
                            .map(|_| RuntimeValue::Unit)
                            .ok_or(PanicPayload::Bounds);
                        let checked = checked_outcome(result, &frame, instruction);
                        insert_single(&mut frame, instruction, MachineValue::Checked(checked));
                    }
                    Operation::Checked {
                        operation: CheckedOperation::PlaceUpdate { path },
                        arguments,
                        ..
                    } => {
                        let path = resolved_path(&frame, path, &arguments[1..arguments.len() - 1]);
                        let replacement = frame.language(*arguments.last().unwrap());
                        let base_id = arguments[0];
                        let old = path
                            .as_ref()
                            .and_then(|path| frame.stored(base_id).value.path_value(path));
                        let reuse = old.is_some() && frame.update_last_use(base_id);
                        let roots = if reuse {
                            frame
                                .entry_inout
                                .iter()
                                .enumerate()
                                .filter_map(|(ordinal, root)| {
                                    matches!(root, EntryInout::Bound(value) if *value == base_id)
                                        .then_some(ordinal)
                                })
                                .collect::<Vec<_>>()
                        } else {
                            Vec::new()
                        };
                        let base = if reuse {
                            match frame.move_value(base_id) {
                                MachineValue::Language(value) => value,
                                _ => unreachable!(),
                            }
                        } else {
                            frame.stored(base_id).clone()
                        };
                        if old.is_some() && Rc::strong_count(&base.value) > 1 {
                            audit.array_copies += 1;
                        }
                        let result = path
                            .as_ref()
                            .ok_or(PanicPayload::Bounds)
                            .and_then(|path| base.place_update(path, replacement));
                        let checked = checked_machine_outcome(
                            result.map(MachineValue::Language),
                            &frame,
                            instruction,
                        );
                        insert_single(&mut frame, instruction, MachineValue::Checked(checked));
                        for ordinal in roots {
                            frame.entry_inout[ordinal] = EntryInout::Pending {
                                outcome: instruction.results()[0].id(),
                                path: path.clone().unwrap().into(),
                                old: old.clone().unwrap(),
                            };
                        }
                    }
                    Operation::Checked {
                        operation:
                            operation @ (CheckedOperation::Assert | CheckedOperation::Contract { .. }),
                        arguments,
                        ..
                    } => {
                        let condition = frame.language(arguments[0]);
                        let checked = match condition {
                            RuntimeValue::Bool(true) => CheckedValue::Success(
                                vec![MachineValue::language(RuntimeValue::Unit)].into_boxed_slice(),
                            ),
                            RuntimeValue::Bool(false) => {
                                let payload = match operation {
                                    CheckedOperation::Assert => PanicPayload::AssertionFailed,
                                    CheckedOperation::Contract { phase, ordinal } => {
                                        PanicPayload::ContractViolation {
                                            phase: *phase,
                                            ordinal: *ordinal,
                                        }
                                    }
                                    _ => unreachable!(),
                                };
                                CheckedValue::Panic(
                                    vec![MachineValue::Panic(PanicInfo::new(
                                        frame.function.function().subject().clone(),
                                        instruction
                                            .semantic_subject()
                                            .expect("verified check has a subject")
                                            .clone(),
                                        payload,
                                    ))]
                                    .into_boxed_slice(),
                                )
                            }
                            value => panic!("verified check condition was invalid: {value:?}"),
                        };
                        insert_single(&mut frame, instruction, MachineValue::Checked(checked));
                    }
                    Operation::Pure {
                        operation: PureOperation::ArraySnapshot,
                        arguments,
                        ..
                    } => {
                        let snapshot = frame.stored(arguments[0]).snapshot(frame.policy);
                        insert_single(&mut frame, instruction, MachineValue::Language(snapshot));
                    }
                    Operation::Pure {
                        operation: PureOperation::ArrayRepeat { length },
                        arguments,
                        ..
                    } => {
                        let seed = frame.stored(arguments[0]).clone().copied();
                        if let Some(value) = seed.value.borrowed(&[])
                            && anvl_runtime::runtime_value_is_affine(value)
                        {
                            return halted(
                                None,
                                Some(InvalidInput::TypeMismatch),
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        if let Some(limit) = live_value_limit(
                            &frame,
                            self.input.limits(),
                            self.program.target_pointer_width(),
                            Some((*length, &seed)),
                            audit,
                        ) {
                            return halted(
                                Some(limit),
                                None,
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        let length = usize::try_from(*length).expect("preflight repeat length");
                        let mut values = Vec::new();
                        if values.try_reserve_exact(length).is_err() {
                            return finish_complete(
                                Outcome::ResourceAbort(ResourceAbort::OutOfMemory),
                                root_inout(&frame, &continuations),
                                &self.input,
                                host_cursor,
                                allocation_cursor,
                                host_events,
                                allocation_events,
                            );
                        }
                        if length != 0 {
                            values.resize(length, seed.value.to_runtime());
                        }
                        insert_single(
                            &mut frame,
                            instruction,
                            MachineValue::language(RuntimeValue::Array(values.into_boxed_slice())),
                        );
                    }
                    Operation::Pure {
                        operation: PureOperation::ProjectField { field_ordinal },
                        arguments,
                        ..
                    } => {
                        let value = frame
                            .stored(arguments[0])
                            .project(ValueProjection::Field(*field_ordinal), frame.policy)
                            .expect("verified field projection");
                        insert_single(&mut frame, instruction, MachineValue::Language(value));
                    }
                    Operation::Pure {
                        operation: PureOperation::TextQuery { operation, target },
                        arguments,
                        ..
                    } => {
                        let text = &frame.stored(arguments[0]).value;
                        let index = arguments.get(1).map(|i| frame.language(*i));
                        let value = match text.as_ref() {
                            StoredData::Text(text) => {
                                text.query(operation, index.as_ref(), *target)
                            }
                            _ => anvl_runtime::evaluate_text_query(
                                operation,
                                text.borrowed(&[]).expect("verified text"),
                                index.as_ref(),
                                *target,
                            ),
                        }
                        .expect("verified text query");
                        insert_single(&mut frame, instruction, MachineValue::language(value));
                    }
                    Operation::UnpackPattern { value, paths } => {
                        let value = frame.language(*value);
                        for (result, path) in instruction.results().iter().zip(paths) {
                            frame.values.insert(
                                result.id(),
                                MachineValue::language(project_pattern(&value, path)),
                            );
                        }
                    }
                    Operation::Pure {
                        operation,
                        arguments,
                        ..
                    } => {
                        if *operation == PureOperation::MatchFailure {
                            return halted(
                                None,
                                Some(InvalidInput::TypeMismatch),
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        let language_arguments =
                            if matches!(operation, PureOperation::PatternBorrow { .. }) {
                                &arguments[..1]
                            } else {
                                arguments.as_ref()
                            };
                        let arguments = language_arguments
                            .iter()
                            .map(|value| frame.language(*value))
                            .collect::<Box<[_]>>();
                        let value = pure_operation(
                            operation,
                            arguments,
                            self.program.target_pointer_width(),
                        );
                        insert_single(&mut frame, instruction, MachineValue::language(value));
                    }
                    Operation::MakePanic { payload, message } => {
                        let payload = payload.clone().unwrap_or_else(|| {
                            let message = message
                                .map(|value| frame.language(value))
                                .expect("verified explicit panic has a message");
                            let RuntimeValue::Text(message) = message else {
                                panic!("verified panic message was not text")
                            };
                            PanicPayload::Explicit(message)
                        });
                        let info = PanicInfo::new(
                            frame.function.function().subject().clone(),
                            instruction
                                .semantic_subject()
                                .expect("verified panic has a subject")
                                .clone(),
                            payload,
                        );
                        insert_single(&mut frame, instruction, MachineValue::Panic(info));
                    }
                    Operation::HostCall {
                        capability,
                        operation,
                        arguments,
                        ..
                    } => {
                        if host_cursor >= self.input.limits().host_requests() {
                            return halted(
                                Some(EvaluationLimit::HostRequests),
                                None,
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        let Some(entry) = self.input.host().get(host_cursor) else {
                            return halted(
                                None,
                                Some(InvalidInput::MissingHostResponse),
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        };
                        if host_events.len() + allocation_events.len()
                            >= self.input.limits().trace_events()
                        {
                            return halted(
                                Some(EvaluationLimit::TraceEvents),
                                None,
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        let values = arguments
                            .iter()
                            .map(|value| frame.language(*value))
                            .collect::<Box<[_]>>();
                        let request = entry.request();
                        if request.ordinal() != host_cursor as u64
                            || request.capability() != capability.as_ref()
                            || request.operation() != operation.as_ref()
                            || request.arguments() != values.as_ref()
                        {
                            return halted(
                                None,
                                Some(InvalidInput::HostRequestMismatch),
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        let HostResponse::Value(value) = entry.response();
                        let value = value.clone();
                        host_events.push(HostEvent::new(request.clone(), value.clone()));
                        host_cursor += 1;
                        if !value_matches_target(&value, self.program.target_pointer_width()) {
                            return halted(
                                None,
                                Some(InvalidInput::TypeMismatch),
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        insert_single(&mut frame, instruction, MachineValue::language(value));
                    }
                    Operation::Allocate {
                        operation,
                        arguments,
                        ..
                    } => {
                        let target = self.program.target_pointer_width();
                        let arguments = if *operation == AllocationOperation::TextSlice {
                            let Some(piece) = slice(&frame, arguments, target) else {
                                // Nothing to copy, so nothing is requested.
                                let value = MachineValue::language(option(self.program, None));
                                insert_single(&mut frame, instruction, value);
                                continue;
                            };
                            Box::new([piece])
                        } else {
                            arguments
                                .iter()
                                .map(|value| frame.language(*value))
                                .collect::<Box<[_]>>()
                        };
                        let extent = match allocation_extent(
                            *operation,
                            &arguments,
                            self.program.target_pointer_width(),
                        ) {
                            Ok(extent) => extent,
                            Err(AllocationExtentError::Overflow) if operation.is_fallible() => {
                                let value = allocation_result(
                                    self.program
                                        .runtime_nominals()
                                        .expect("verified fallible allocation nominals"),
                                    Err(AllocError::CapacityOverflow),
                                );
                                insert_single(
                                    &mut frame,
                                    instruction,
                                    MachineValue::language(value),
                                );
                                continue;
                            }
                            Err(AllocationExtentError::Overflow) => {
                                return finish_complete(
                                    Outcome::ResourceAbort(ResourceAbort::OutOfMemory),
                                    root_inout(&frame, &continuations),
                                    &self.input,
                                    host_cursor,
                                    allocation_cursor,
                                    host_events,
                                    allocation_events,
                                );
                            }
                            Err(AllocationExtentError::Arguments) => {
                                return halted(
                                    None,
                                    Some(InvalidInput::InvalidAllocationArguments),
                                    host_events,
                                    allocation_events,
                                    root_inout(&frame, &continuations),
                                );
                            }
                        };
                        if allocation_cursor >= self.input.limits().allocator_requests() {
                            return halted(
                                Some(EvaluationLimit::AllocatorRequests),
                                None,
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        let Some(entry) = self
                            .input
                            .allocator()
                            .get(allocation_cursor)
                            .cloned()
                            .or_else(|| {
                                (self.input.sufficient_resources() && !operation.is_fallible())
                                    .then(|| {
                                        anvl_runtime::AllocationTranscriptEntry::new(
                                            allocation_cursor as u64,
                                            *operation,
                                            extent,
                                            AllocationResponse::Success,
                                        )
                                    })
                            })
                        else {
                            return halted(
                                None,
                                Some(InvalidInput::MissingAllocatorResponse),
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        };
                        if host_events.len() + allocation_events.len()
                            >= self.input.limits().trace_events()
                        {
                            return halted(
                                Some(EvaluationLimit::TraceEvents),
                                None,
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        let request = entry.request();
                        if request.ordinal() != allocation_cursor as u64
                            || request.operation() != *operation
                            || request.fallible() != operation.is_fallible()
                            || request.logical_extent() != extent
                        {
                            return halted(
                                None,
                                Some(InvalidInput::AllocatorRequestMismatch),
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        let ordinal = request.ordinal();
                        let response = entry.response();
                        allocation_events.push(entry.clone());
                        allocation_cursor += 1;
                        let value = match response {
                            AllocationResponse::Failure if operation.is_fallible() => {
                                allocation_result(
                                    self.program
                                        .runtime_nominals()
                                        .expect("verified fallible allocation nominals"),
                                    Err(AllocError::OutOfMemory),
                                )
                            }
                            AllocationResponse::Failure => {
                                return finish_complete(
                                    Outcome::ResourceAbort(ResourceAbort::OutOfMemory),
                                    root_inout(&frame, &continuations),
                                    &self.input,
                                    host_cursor,
                                    allocation_cursor,
                                    host_events,
                                    allocation_events,
                                );
                            }
                            AllocationResponse::Success => {
                                let value = match operation {
                                    AllocationOperation::Box | AllocationOperation::TryBox => {
                                        if heap_objects >= self.input.limits().heap_objects() {
                                            return halted(
                                                Some(EvaluationLimit::HeapObjects),
                                                None,
                                                host_events,
                                                allocation_events,
                                                root_inout(&frame, &continuations),
                                            );
                                        }
                                        heap_objects += 1;
                                        RuntimeValue::LogicalBox {
                                            allocation_ordinal: ordinal,
                                            value: anvl_runtime::Boxed::new(arguments[0].clone()),
                                        }
                                    }
                                    AllocationOperation::TextSlice => {
                                        option(self.program, Some(arguments[0].clone()))
                                    }
                                    AllocationOperation::TextClone
                                    | AllocationOperation::TryTextClone => arguments[0].clone(),
                                    AllocationOperation::TextFromChar
                                    | AllocationOperation::TextConcat
                                    | AllocationOperation::TryTextConcat => {
                                        let mut text = String::new();
                                        if text.try_reserve(extent as usize).is_err() {
                                            return finish_complete(
                                                Outcome::ResourceAbort(ResourceAbort::OutOfMemory),
                                                root_inout(&frame, &continuations),
                                                &self.input,
                                                host_cursor,
                                                allocation_cursor,
                                                host_events,
                                                allocation_events,
                                            );
                                        }
                                        match arguments.as_ref() {
                                            [RuntimeValue::Character(value)] => text.push(*value),
                                            [
                                                RuntimeValue::Text(left),
                                                RuntimeValue::Text(right),
                                            ] => {
                                                text.push_str(left);
                                                text.push_str(right);
                                            }
                                            _ => unreachable!("validated allocation arguments"),
                                        }
                                        RuntimeValue::Text(text.into_boxed_str())
                                    }
                                };
                                if operation.is_fallible() {
                                    allocation_result(
                                        self.program
                                            .runtime_nominals()
                                            .expect("verified fallible allocation nominals"),
                                        Ok(value),
                                    )
                                } else {
                                    value
                                }
                            }
                        };
                        insert_single(&mut frame, instruction, MachineValue::language(value));
                    }
                    Operation::Checked {
                        operation:
                            super::CheckedOperation::Call { .. }
                            | super::CheckedOperation::IndirectCall { .. },
                        arguments,
                        argument_modes,
                        ..
                    }
                    | Operation::Call {
                        arguments,
                        argument_modes,
                        ..
                    }
                    | Operation::IndirectCall {
                        arguments,
                        argument_modes,
                        ..
                    } => {
                        let (callee, arguments, argument_modes) = match instruction.operation() {
                            Operation::Call { callee, .. }
                            | Operation::Checked {
                                operation: CheckedOperation::Call { callee, .. },
                                ..
                            } => (callee.clone(), arguments.as_ref(), argument_modes.as_ref()),
                            _ => {
                                let RuntimeValue::Function { definition, .. } =
                                    frame.language(arguments[0])
                                else {
                                    unreachable!("verified function operand")
                                };
                                (definition, &arguments[1..], &argument_modes[1..])
                            }
                        };
                        if continuations.len() + 1 >= self.input.limits().frames() {
                            return halted(
                                Some(EvaluationLimit::Frames),
                                None,
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        if continuations.len() >= self.input.limits().continuations() {
                            return halted(
                                Some(EvaluationLimit::Continuations),
                                None,
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        }
                        let checked = matches!(instruction.operation(), Operation::Checked { .. });
                        let Some(callee) = self.program.function(&callee) else {
                            return halted(
                                None,
                                Some(InvalidInput::TypeMismatch),
                                host_events,
                                allocation_events,
                                root_inout(&frame, &continuations),
                            );
                        };
                        let entry_inout_ordinals = arguments
                            .iter()
                            .zip(argument_modes)
                            .filter(|(_, mode)| **mode == anvl_runtime::ParameterMode::Inout)
                            .map(|(value, _)| {
                                frame.entry_inout_ids.iter().position(|root| root == value)
                            })
                            .collect();
                        let mut remaining = BTreeMap::<ValueId, usize>::new();
                        for value in arguments {
                            *remaining.entry(*value).or_default() += 1;
                        }
                        let arguments = arguments
                            .iter()
                            .zip(argument_modes)
                            // Internal calls preserve immutable storage. Expanding
                            // packed arrays at this boundary needlessly copies them;
                            // each binding still carries its full logical shape.
                            .map(|(value, mode)| {
                                let count = remaining.get_mut(value).unwrap();
                                *count -= 1;
                                if *mode == anvl_runtime::ParameterMode::Inout {
                                    let can_move = *count == 0
                                        && (frame.update_last_use(*value)
                                            || frame.last_use(*value));
                                    for root in &mut frame.entry_inout {
                                        if matches!(root, EntryInout::Bound(id) if *id == *value) {
                                            *root = EntryInout::Suspended;
                                        }
                                    }
                                    if can_move {
                                        match frame.move_value(*value) {
                                            MachineValue::Language(value) => value,
                                            _ => unreachable!(),
                                        }
                                    } else {
                                        frame.stored(*value).clone()
                                    }
                                } else if *count == 0 {
                                    frame.take_stored(*value).copied()
                                } else {
                                    frame.stored(*value).clone().copied()
                                }
                            })
                            .collect::<Box<[_]>>();
                        let results = instruction
                            .results()
                            .iter()
                            .map(|result| result.id())
                            .collect();
                        let totals = frame.values.totals.clone();
                        if frame.policy.charges_elements() {
                            // Caller retirement resumes after its next instruction, as before.
                            frame.deferred_drops.extend(
                                frame.uses.drops[frame.block][frame.next_instruction - 1]
                                    .iter()
                                    .copied(),
                            );
                        }
                        continuations.push(Continuation {
                            caller: frame,
                            results,
                            checked,
                            entry_inout_ordinals,
                        });
                        frame = Frame::new(
                            callee,
                            arguments,
                            plans[callee.function().subject()].clone(),
                            self.policy,
                            totals,
                        );
                    }
                }
                if frame.policy.charges_elements() && frame.next_instruction != 0 {
                    let drops = &frame.uses.drops[frame.block][frame.next_instruction - 1];
                    for id in drops
                        .iter()
                        .copied()
                        .chain(std::mem::take(&mut frame.deferred_drops))
                    {
                        audit.retirement_value_visits += 1;
                        if frame
                            .entry_inout
                            .iter()
                            .any(|root| matches!(root, EntryInout::Bound(value) if *value == id))
                        {
                            frame.deferred_drops.insert(id);
                        } else {
                            frame.values.remove(&id);
                        }
                    }
                }
                continue;
            }

            match frame.block().terminator().clone() {
                Terminator::Jump(edge) => enter_edge(&mut frame, &edge),
                Terminator::Branch {
                    condition,
                    then_edge,
                    else_edge,
                } => match frame.language(condition) {
                    RuntimeValue::Bool(true) => enter_edge(&mut frame, &then_edge),
                    RuntimeValue::Bool(false) => enter_edge(&mut frame, &else_edge),
                    value => panic!("verified branch condition was not Boolean: {value:?}"),
                },
                Terminator::Switch {
                    scrutinee,
                    cases,
                    default,
                } => {
                    let value = integer_case(frame.language(scrutinee));
                    let edge = cases
                        .iter()
                        .find(|case| Some(case.value) == value)
                        .map_or(&default, |case| &case.edge);
                    enter_edge(&mut frame, edge);
                }
                Terminator::CheckedSwitch {
                    outcome,
                    success,
                    panic,
                } => match frame.values[&outcome] {
                    MachineValue::Checked(CheckedValue::Success(_)) => {
                        enter_edge(&mut frame, &success)
                    }
                    MachineValue::Checked(CheckedValue::Panic(_)) => enter_edge(&mut frame, &panic),
                    ref value => panic!("verified checked switch had invalid value: {value:?}"),
                },
                Terminator::Return(result) => {
                    let value = frame.take_stored(result).copied();
                    if let Some(continuation) = continuations.pop() {
                        frame = resume_return(continuation, value, Box::new([]));
                    } else {
                        return finish_complete(
                            Outcome::Return(value.value.to_runtime()),
                            Box::new([]),
                            &self.input,
                            host_cursor,
                            allocation_cursor,
                            host_events,
                            allocation_events,
                        );
                    }
                }
                Terminator::ReturnWithInout { result, inout } => {
                    let value = frame.take_stored(result).copied();
                    let inout = inout
                        .iter()
                        .map(|value| frame.take_stored(*value))
                        .collect::<Box<[_]>>();
                    if let Some(continuation) = continuations.pop() {
                        frame = resume_return(continuation, value, inout);
                    } else {
                        return finish_complete(
                            Outcome::Return(value.value.to_runtime()),
                            inout.iter().map(|value| value.value.to_runtime()).collect(),
                            &self.input,
                            host_cursor,
                            allocation_cursor,
                            host_events,
                            allocation_events,
                        );
                    }
                }
                Terminator::Panic(info) => {
                    let info = panic_info(&frame, info);
                    if let Some(continuation) = continuations.pop() {
                        frame = resume_panic(continuation, info, Box::new([]));
                    } else {
                        return finish_complete(
                            Outcome::Panic(info),
                            Box::new([]),
                            &self.input,
                            host_cursor,
                            allocation_cursor,
                            host_events,
                            allocation_events,
                        );
                    }
                }
                Terminator::PanicWithInout { info, inout, empty } => {
                    let info = panic_info(&frame, info);
                    let mut inout = inout
                        .iter()
                        .map(|value| frame.take_stored(*value))
                        .collect::<Vec<_>>();
                    if let Some(continuation) = continuations.pop() {
                        for ordinal in &empty {
                            let MachineValue::Language(mut gone) =
                                MachineValue::language(RuntimeValue::Unit)
                            else {
                                unreachable!()
                            };
                            gone.value = Rc::new(StoredData::Gone);
                            inout.insert(*ordinal as usize, gone);
                        }
                        frame = resume_panic(continuation, info, inout.into_boxed_slice());
                    } else {
                        return finish_complete(
                            Outcome::Panic(info),
                            inout
                                .iter()
                                .filter(|value| !matches!(value.value.as_ref(), StoredData::Gone))
                                .map(|value| value.value.to_runtime())
                                .collect(),
                            &self.input,
                            host_cursor,
                            allocation_cursor,
                            host_events,
                            allocation_events,
                        );
                    }
                }
            }
        }

        #[allow(unreachable_code)]
        finish_complete(
            Outcome::ResourceAbort(anvl_runtime::ResourceAbort::OutOfMemory),
            root_inout(&frame, &continuations),
            &self.input,
            host_cursor,
            allocation_cursor,
            host_events,
            allocation_events,
        )
    }
}

fn resolved_path(
    frame: &Frame<'_>,
    path: &[ProjectionKind],
    indices: &[ValueId],
) -> Option<Vec<ValueProjection>> {
    let mut indices = indices.iter();
    path.iter()
        .map(|step| match step {
            ProjectionKind::Field(ordinal) => Some(ValueProjection::Field(*ordinal)),
            ProjectionKind::Index => Some(ValueProjection::Index(runtime_index(
                frame.language(*indices.next()?),
            )?)),
        })
        .collect()
}

fn commit_pending_entry_inout(frame: &mut Frame<'_>) {
    loop {
        let Some(instruction) = frame.block().instructions().get(frame.next_instruction) else {
            return;
        };
        let Operation::CommitEntryInout { ordinal, value } = instruction.operation() else {
            return;
        };
        let ordinal = usize::try_from(*ordinal).expect("verified entry inout ordinal");
        let value_id = *value;
        frame.entry_inout[ordinal] = EntryInout::Bound(value_id);
        frame.entry_inout_ids[ordinal] = value_id;
        frame.next_instruction += 1;
    }
}

fn insert_single(frame: &mut Frame<'_>, instruction: &super::Instruction, value: MachineValue) {
    let result = instruction
        .results()
        .first()
        .expect("verified result-producing instruction");
    frame.values.insert(result.id(), value);
}

fn resume_return<'program>(
    continuation: Continuation<'program>,
    result: StoredValue,
    inout: Box<[StoredValue]>,
) -> Frame<'program> {
    let mut frame = continuation.caller;
    if continuation.checked {
        let values = std::iter::once(MachineValue::Language(result))
            .chain(inout.into_iter().map(MachineValue::Language))
            .collect();
        frame.values.insert(
            continuation.results[0],
            MachineValue::Checked(CheckedValue::Success(values)),
        );
    } else {
        for (id, value) in continuation
            .results
            .iter()
            .zip(std::iter::once(result).chain(inout))
        {
            frame.values.insert(*id, MachineValue::Language(value));
        }
    }
    frame
}

fn resume_panic<'program>(
    continuation: Continuation<'program>,
    info: PanicInfo,
    inout: Box<[StoredValue]>,
) -> Frame<'program> {
    assert!(continuation.checked, "verified non-panicking call panicked");
    let mut frame = continuation.caller;
    let values = std::iter::once(MachineValue::Panic(info))
        .chain(inout.into_iter().map(MachineValue::Language))
        .collect();
    frame.values.insert(
        continuation.results[0],
        MachineValue::Checked(CheckedValue::Panic(values)),
    );
    frame
}

fn enter_edge(frame: &mut Frame<'_>, edge: &Edge) {
    let target = usize::try_from(edge.target().get()).expect("verified block index");
    let uses = Rc::clone(&frame.uses);
    let live = &uses.live_in[target];
    let arguments: Box<[_]> = if let [argument] = edge.arguments() {
        // The only argument is necessarily the last use on this edge. The
        // target can still need the original value, including a checked outcome.
        let last = !live.contains(&edge_key(argument).0);
        Box::new([edge_value(frame, argument, last)])
    } else {
        let mut remaining = BTreeMap::<(ValueId, Option<(bool, u32)>), usize>::new();
        for argument in edge.arguments() {
            *remaining.entry(edge_key(argument)).or_default() += 1;
        }
        edge.arguments()
            .iter()
            .map(|argument| {
                let key = edge_key(argument);
                let count = remaining.get_mut(&key).unwrap();
                *count -= 1;
                edge_value(frame, argument, !live.contains(&key.0) && *count == 0)
            })
            .collect::<Box<[_]>>()
    };
    if frame.policy.charges_elements() {
        frame.values.retain(|id, _| {
            live.contains(id)
                || frame
                    .entry_inout
                    .iter()
                    .any(|root| matches!(root, EntryInout::Bound(value) if value == id))
        });
    }
    let parameters = frame.function.function().blocks_ref()[target].parameters();
    for ((parameter, value), argument) in parameters.iter().zip(arguments).zip(edge.arguments()) {
        if let EdgeArgument::Value(old) = argument {
            for (ordinal, root) in frame.entry_inout.iter_mut().enumerate() {
                if matches!(root, EntryInout::Bound(value) if value == old) {
                    *root = EntryInout::Bound(parameter.id());
                    frame.entry_inout_ids[ordinal] = parameter.id();
                }
            }
        }
        frame.values.insert(parameter.id(), value);
    }
    frame.block = target;
    frame.next_instruction = 0;
}

fn edge_key(argument: &EdgeArgument) -> (ValueId, Option<(bool, u32)>) {
    match argument {
        EdgeArgument::Value(value) => (*value, None),
        EdgeArgument::CheckedSuccess(value) => (*value, Some((true, 0))),
        EdgeArgument::CheckedPanic(value) => (*value, Some((false, 0))),
        EdgeArgument::CheckedSuccessAt { outcome, index } => (*outcome, Some((true, *index))),
        EdgeArgument::CheckedPanicAt { outcome, index } => (*outcome, Some((false, *index))),
    }
}

fn edge_value(frame: &mut Frame<'_>, argument: &EdgeArgument, last: bool) -> MachineValue {
    match argument {
        EdgeArgument::Value(value) if last => {
            let data = frame.values.remove(value).expect("edge last use");
            if !frame.policy.charges_elements() {
                frame.values.insert(*value, accounting(&data));
            }
            data
        }
        EdgeArgument::Value(value) => frame.values[value].clone(),
        EdgeArgument::CheckedSuccess(value) => checked_projection(frame, *value, true, 0, last),
        EdgeArgument::CheckedPanic(value) => checked_projection(frame, *value, false, 0, last),
        EdgeArgument::CheckedSuccessAt { outcome, index } => {
            checked_projection(frame, *outcome, true, *index, last)
        }
        EdgeArgument::CheckedPanicAt { outcome, index } => {
            checked_projection(frame, *outcome, false, *index, last)
        }
    }
}

fn checked_projection(
    frame: &mut Frame<'_>,
    outcome: ValueId,
    success: bool,
    index: u32,
    last: bool,
) -> MachineValue {
    let mut data = frame.values.remove(&outcome).unwrap();
    let values = match &mut data {
        MachineValue::Checked(CheckedValue::Success(values)) if success => values,
        MachineValue::Checked(CheckedValue::Panic(values)) if !success => values,
        value => panic!("verified checked projection was invalid: {value:?}"),
    };
    let value = &mut values[usize::try_from(index).expect("verified projection index")];
    let result = if last {
        let old = accounting(value);
        std::mem::replace(value, old)
    } else {
        value.clone()
    };
    frame.values.insert(outcome, data);
    result
}

fn panic_info(frame: &Frame<'_>, value: ValueId) -> PanicInfo {
    match &frame.values[&value] {
        MachineValue::Panic(info) => info.clone(),
        value => panic!("verified panic terminator had invalid value: {value:?}"),
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_complete(
    outcome: Outcome,
    inout: Box<[RuntimeValue]>,
    input: &MachineInput,
    host_cursor: usize,
    allocation_cursor: usize,
    host_events: Vec<HostEvent>,
    allocation_events: Vec<anvl_runtime::AllocationTranscriptEntry>,
) -> SemanticObservation {
    if matches!(&outcome, Outcome::Panic(_)) && input.limits().report_frames() == 0 {
        return SemanticObservation::new(
            false,
            None,
            Some(EvaluationLimit::ReportFrames),
            None,
            host_events,
            allocation_events,
            inout,
        );
    }
    let invalid = if allocation_cursor < input.allocator().len() {
        Some(InvalidInput::ExtraAllocatorResponse)
    } else if host_cursor != input.host().len() {
        Some(InvalidInput::ExtraHostResponse)
    } else {
        None
    };
    if let Some(invalid) = invalid {
        SemanticObservation::new(
            false,
            None,
            None,
            Some(invalid),
            host_events,
            allocation_events,
            inout,
        )
    } else {
        SemanticObservation::new(
            true,
            Some(outcome),
            None,
            None,
            host_events,
            allocation_events,
            inout,
        )
    }
}

fn live_value_limit(
    frame: &Frame<'_>,
    limits: anvl_runtime::MachineLimits,
    target: TargetPointerWidth,
    repeat: Option<(u64, &StoredValue)>,
    audit: &mut SsaAuditCounters,
) -> Option<EvaluationLimit> {
    let totals = frame.values.totals.borrow();
    audit.accounting_value_visits = totals.visits;
    let local_count = totals.locals.checked_add(usize::from(repeat.is_some()));
    let Some(local_count) = local_count else {
        return Some(EvaluationLimit::CounterOverflow);
    };
    if local_count > limits.locals() {
        return Some(EvaluationLimit::Locals);
    }
    let shape = || {
        let Some((length, seed)) = repeat else {
            return Some((0, 0, 0));
        };
        let length = usize::try_from(length).ok()?;
        std::alloc::Layout::array::<RuntimeValue>(length).ok()?;
        if length == 0 {
            return Some((0, 1, 1));
        }
        let seed = seed.shape?;
        Some((
            seed.0.checked_mul(length)?,
            seed.1.checked_mul(length)?.checked_add(1)?,
            seed.2.checked_add(1)?,
        ))
    };
    let Some((bytes, elements, maximum_depth)) = shape() else {
        return Some(EvaluationLimit::CounterOverflow);
    };
    if match target {
        TargetPointerWidth::W32 => totals.invalid32,
        TargetPointerWidth::W64 => totals.invalid64,
    } != 0
    {
        return Some(EvaluationLimit::ValueBytes);
    }
    let bytes = totals.bytes + bytes as u128;
    let elements = totals.elements + elements as u128;
    if totals.invalid_shapes != 0 || bytes > usize::MAX as u128 || elements > usize::MAX as u128 {
        return Some(EvaluationLimit::CounterOverflow);
    }
    let bytes = bytes as usize;
    let elements = elements as usize;
    let maximum_depth = maximum_depth.max(
        totals
            .depths
            .last_key_value()
            .map_or(0, |(depth, _)| *depth),
    );
    audit.peak_value_elements = audit.peak_value_elements.max(elements);
    audit.peak_value_bytes = audit.peak_value_bytes.max(bytes);
    if maximum_depth > limits.value_depth() {
        Some(EvaluationLimit::ValueDepth)
    } else if elements > limits.value_elements() {
        Some(EvaluationLimit::ValueElements)
    } else if bytes > limits.value_bytes() {
        Some(EvaluationLimit::ValueBytes)
    } else {
        None
    }
}

fn visit_language_values(
    value: &MachineValue,
    visitor: &mut impl FnMut(Option<(usize, usize, usize)>, bool, bool) -> Result<(), EvaluationLimit>,
) -> Result<(), EvaluationLimit> {
    match value {
        MachineValue::Language(value) => visitor(value.shape, value.valid32, value.valid64),
        MachineValue::Accounting {
            shape,
            valid32,
            valid64,
            ..
        } => visitor(*shape, *valid32, *valid64),
        MachineValue::Checked(CheckedValue::Success(values))
        | MachineValue::Checked(CheckedValue::Panic(values)) => {
            for value in values {
                visit_language_values(value, visitor)?;
            }
            Ok(())
        }
        MachineValue::Panic(_) | MachineValue::Access => Ok(()),
    }
}

fn value_shape(root: &RuntimeValue) -> Option<(usize, usize, usize)> {
    let mut bytes = 0usize;
    let mut elements = 0usize;
    let mut maximum_depth = 0usize;
    let mut pending = vec![(root, 1usize)];
    while let Some((value, depth)) = pending.pop() {
        elements = elements.checked_add(1)?;
        maximum_depth = maximum_depth.max(depth);
        let own_bytes = match value {
            RuntimeValue::Unit => 0,
            RuntimeValue::Bool(_) => 1,
            RuntimeValue::Character(_) => 4,
            RuntimeValue::Signed { width, .. } | RuntimeValue::Unsigned { width, .. } => {
                usize::from(width.bits() / 8)
            }
            RuntimeValue::Float32(_) => 4,
            RuntimeValue::Float64(_) => 8,
            RuntimeValue::Text(text) => text.len(),
            RuntimeValue::Function { target, .. } => usize::from(target.bits() / 8),
            RuntimeValue::Tuple(values) | RuntimeValue::Array(values) => {
                let next = depth.checked_add(1)?;
                pending.extend(values.iter().map(|value| (value, next)));
                0
            }
            RuntimeValue::Record { fields, .. } => {
                let next = depth.checked_add(1)?;
                pending.extend(fields.iter().map(|value| (value, next)));
                0
            }
            RuntimeValue::Variant { payload, .. } => {
                if let Some(value) = payload {
                    pending.push((value, depth.checked_add(1)?));
                }
                0
            }
            // A box knows the size of what it holds.
            RuntimeValue::LogicalBox { value, .. } => {
                let (inside, count, inner) = value.size().shape?;
                elements = elements.checked_add(count)?;
                maximum_depth = maximum_depth.max(depth.checked_add(inner)?);
                inside
            }
        };
        bytes = bytes.checked_add(own_bytes)?;
    }
    Some((bytes, elements, maximum_depth))
}

fn value_matches_target(root: &RuntimeValue, target: TargetPointerWidth) -> bool {
    let mut pending = vec![root];
    while let Some(value) = pending.pop() {
        match value {
            RuntimeValue::Function { target: actual, .. } => {
                if *actual != target {
                    return false;
                }
            }
            RuntimeValue::Signed {
                width: IntegerWidth::Pointer32,
                ..
            }
            | RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer32,
                ..
            } if target != TargetPointerWidth::W32 => return false,
            RuntimeValue::Signed {
                width: IntegerWidth::Pointer64,
                ..
            }
            | RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                ..
            } if target != TargetPointerWidth::W64 => return false,
            RuntimeValue::Tuple(values) | RuntimeValue::Array(values) => {
                pending.extend(values.iter())
            }
            RuntimeValue::Record { fields, .. } => pending.extend(fields.iter()),
            RuntimeValue::Variant { payload, .. } => {
                pending.extend(payload.iter().map(Box::as_ref))
            }
            RuntimeValue::LogicalBox { value, .. } if !value.size().valid(target) => {
                return false;
            }
            RuntimeValue::LogicalBox { .. }
            | RuntimeValue::Unit
            | RuntimeValue::Bool(_)
            | RuntimeValue::Character(_)
            | RuntimeValue::Signed { .. }
            | RuntimeValue::Unsigned { .. }
            | RuntimeValue::Float32(_)
            | RuntimeValue::Float64(_)
            | RuntimeValue::Text(_) => {}
        }
    }
    true
}

fn value_matches_type(value: &RuntimeValue, ty: &SsaType, target: TargetPointerWidth) -> bool {
    let SsaType::Language(ty) = ty else {
        return false;
    };
    match (value, ty) {
        (
            RuntimeValue::Function {
                signature,
                target: actual,
                ..
            },
            CanonicalType::Function { .. },
        ) => signature.as_ref() == ty && *actual == target,
        (RuntimeValue::Unit, CanonicalType::Primitive(PrimitiveType::Unit))
        | (RuntimeValue::Bool(_), CanonicalType::Primitive(PrimitiveType::Bool))
        | (RuntimeValue::Character(_), CanonicalType::Primitive(PrimitiveType::Char))
        | (RuntimeValue::Float32(_), CanonicalType::Primitive(PrimitiveType::F32))
        | (RuntimeValue::Float64(_), CanonicalType::Primitive(PrimitiveType::F64))
        | (RuntimeValue::Text(_), CanonicalType::Primitive(PrimitiveType::Text)) => true,
        (RuntimeValue::Signed { width, .. }, CanonicalType::Primitive(primitive)) => matches!(
            (width, primitive),
            (IntegerWidth::W8, PrimitiveType::I8)
                | (IntegerWidth::W16, PrimitiveType::I16)
                | (IntegerWidth::W32, PrimitiveType::I32)
                | (IntegerWidth::W64, PrimitiveType::I64)
                | (IntegerWidth::W128, PrimitiveType::I128)
        ),
        (RuntimeValue::Unsigned { width, .. }, CanonicalType::Primitive(primitive)) => {
            match (width, primitive) {
                (IntegerWidth::W8, PrimitiveType::U8)
                | (IntegerWidth::W16, PrimitiveType::U16)
                | (IntegerWidth::W32, PrimitiveType::U32)
                | (IntegerWidth::W64, PrimitiveType::U64)
                | (IntegerWidth::W128, PrimitiveType::U128) => true,
                (IntegerWidth::Pointer32, PrimitiveType::Usize) => {
                    target == TargetPointerWidth::W32
                }
                (IntegerWidth::Pointer64, PrimitiveType::Usize) => {
                    target == TargetPointerWidth::W64
                }
                _ => false,
            }
        }
        (RuntimeValue::Tuple(values), CanonicalType::Tuple(types)) => {
            values.len() == types.len()
                && values.iter().zip(types.iter()).all(|(value, ty)| {
                    value_matches_type(value, &SsaType::Language(ty.clone()), target)
                })
        }
        (RuntimeValue::Array(values), CanonicalType::Array { element, length }) => {
            u64::try_from(values.len()).ok() == Some(*length)
                && values.iter().all(|value| {
                    value_matches_type(value, &SsaType::Language((**element).clone()), target)
                })
        }
        (
            RuntimeValue::Record { .. }
            | RuntimeValue::Variant { .. }
            | RuntimeValue::LogicalBox { .. },
            CanonicalType::Nominal { .. },
        ) => true,
        _ => false,
    }
}

fn halted(
    limit: Option<EvaluationLimit>,
    invalid: Option<InvalidInput>,
    host_events: Vec<HostEvent>,
    allocation_events: Vec<anvl_runtime::AllocationTranscriptEntry>,
    inout: Box<[RuntimeValue]>,
) -> SemanticObservation {
    SemanticObservation::new(
        false,
        None,
        limit,
        invalid,
        host_events,
        allocation_events,
        inout,
    )
}

/// The piece of a text that a slice copies, if there is such a range.
fn slice(
    frame: &Frame<'_>,
    arguments: &[ValueId],
    target: TargetPointerWidth,
) -> Option<RuntimeValue> {
    let [text, start, end] = arguments else {
        unreachable!("verified slice arguments")
    };
    let (start, end) = (frame.language(*start), frame.language(*end));
    let (start, end) =
        anvl_runtime::slice_positions(&start, &end, target).expect("verified slice positions");
    let text = &frame.stored(*text).value;
    let piece = match (text.as_ref(), text.borrowed(&[])) {
        (StoredData::Text(text), _) => text.slice(start, end)?,
        (_, Some(RuntimeValue::Text(text))) => anvl_runtime::text_slice(text, start, end)?,
        _ => unreachable!("verified text"),
    };
    Some(RuntimeValue::Text(piece.into()))
}

fn option(program: &VerifiedProgram, payload: Option<RuntimeValue>) -> RuntimeValue {
    let context = program.nominal_context().expect("verified slice context");
    let definition = context.builtin_subject("Option");
    RuntimeValue::Variant {
        definition: definition.expect("built-in type").clone(),
        variant_ordinal: u32::from(payload.is_none()),
        payload: payload.map(Box::new),
    }
}

#[derive(Clone, Copy)]
enum AllocationExtentError {
    Overflow,
    Arguments,
}

fn allocation_extent(
    operation: AllocationOperation,
    arguments: &[RuntimeValue],
    target: TargetPointerWidth,
) -> Result<u64, AllocationExtentError> {
    let extent = match operation {
        AllocationOperation::Box | AllocationOperation::TryBox if arguments.len() == 1 => 1,
        AllocationOperation::TextFromChar => {
            let [RuntimeValue::Character(value)] = arguments else {
                return Err(AllocationExtentError::Arguments);
            };
            value.len_utf8() as u64
        }
        AllocationOperation::TextClone
        | AllocationOperation::TryTextClone
        | AllocationOperation::TextSlice
            if matches!(arguments, [RuntimeValue::Text(_)]) =>
        {
            let RuntimeValue::Text(text) = &arguments[0] else {
                unreachable!()
            };
            bounded_extent(
                u64::try_from(text.len()).map_err(|_| AllocationExtentError::Overflow)?,
                0,
                target,
            )?
        }
        AllocationOperation::TextConcat | AllocationOperation::TryTextConcat
            if matches!(arguments, [RuntimeValue::Text(_), RuntimeValue::Text(_)]) =>
        {
            let (RuntimeValue::Text(left), RuntimeValue::Text(right)) =
                (&arguments[0], &arguments[1])
            else {
                unreachable!()
            };
            bounded_extent(
                u64::try_from(left.len()).map_err(|_| AllocationExtentError::Overflow)?,
                u64::try_from(right.len()).map_err(|_| AllocationExtentError::Overflow)?,
                target,
            )?
        }
        _ => return Err(AllocationExtentError::Arguments),
    };
    bounded_extent(extent, 0, target)
}

fn bounded_extent(
    left: u64,
    right: u64,
    target: TargetPointerWidth,
) -> Result<u64, AllocationExtentError> {
    let extent = left
        .checked_add(right)
        .ok_or(AllocationExtentError::Overflow)?;
    let maximum = match target {
        TargetPointerWidth::W32 => u64::from(u32::MAX),
        TargetPointerWidth::W64 => u64::MAX,
    };
    (extent <= maximum)
        .then_some(extent)
        .ok_or(AllocationExtentError::Overflow)
}

fn allocation_result(
    subjects: &anvl_runtime::RuntimeNominalSubjects,
    result: Result<RuntimeValue, AllocError>,
) -> RuntimeValue {
    let (variant_ordinal, payload) = match result {
        Ok(value) => (0, value),
        Err(error) => {
            let error = RuntimeValue::Variant {
                definition: subjects.alloc_error().clone(),
                variant_ordinal: match error {
                    AllocError::OutOfMemory => 0,
                    AllocError::CapacityOverflow => 1,
                },
                payload: None,
            };
            (1, error)
        }
    };
    RuntimeValue::Variant {
        definition: subjects.result().clone(),
        variant_ordinal,
        payload: Some(Box::new(payload)),
    }
}

fn constant_value(constant: &Constant) -> RuntimeValue {
    match constant {
        Constant::Function {
            definition,
            signature,
            target,
        } => RuntimeValue::Function {
            definition: definition.clone(),
            signature: signature.clone().into(),
            target: *target,
        },
        Constant::Unit => RuntimeValue::Unit,
        Constant::Bool(value) => RuntimeValue::Bool(*value),
        Constant::Signed { width, value } => RuntimeValue::Signed {
            width: integer_width(*width),
            value: *value,
        },
        Constant::Unsigned { width, value } => RuntimeValue::Unsigned {
            width: integer_width(*width),
            value: *value,
        },
        Constant::Usize { width, value } => RuntimeValue::Unsigned {
            width: match width {
                32 => IntegerWidth::Pointer32,
                64 => IntegerWidth::Pointer64,
                _ => unreachable!("verified usize constant width"),
            },
            value: *value,
        },
        Constant::Float32(value) => RuntimeValue::Float32(*value),
        Constant::Float64(value) => RuntimeValue::Float64(*value),
        Constant::Character(value) => RuntimeValue::Character(*value),
        Constant::Text(value) => RuntimeValue::Text(value.clone()),
    }
}

fn integer_width(width: u16) -> IntegerWidth {
    match width {
        8 => IntegerWidth::W8,
        16 => IntegerWidth::W16,
        32 => IntegerWidth::W32,
        64 => IntegerWidth::W64,
        128 => IntegerWidth::W128,
        _ => unreachable!("verified integer width"),
    }
}

fn integer_case(value: RuntimeValue) -> Option<u128> {
    match value {
        RuntimeValue::Unsigned { value, .. } => Some(value),
        RuntimeValue::Signed { value, .. } => u128::try_from(value).ok(),
        _ => None,
    }
}

fn checked_binary(
    operator: BinaryOperator,
    left: RuntimeValue,
    right: RuntimeValue,
) -> Result<RuntimeValue, PanicPayload> {
    if matches!(
        operator,
        BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight
    ) {
        let bits = match &left {
            RuntimeValue::Signed { width, .. } | RuntimeValue::Unsigned { width, .. } => {
                width.bits()
            }
            _ => panic!("verified shift left operand was not an integer"),
        };
        let count = match right {
            RuntimeValue::Signed { value, .. } => u128::try_from(value).ok(),
            RuntimeValue::Unsigned { value, .. } => Some(value),
            _ => panic!("verified shift count was not an integer"),
        }
        .filter(|count| *count < u128::from(bits))
        .ok_or(PanicPayload::InvalidShift)? as u32;
        return match left {
            RuntimeValue::Signed { width, value } => {
                let value = if operator == BinaryOperator::ShiftLeft {
                    // Keep only the low LHS-width bits, then sign-extend that bit pattern.
                    let shifted = (value as u128) << count;
                    ((shifted << (128 - bits)) as i128) >> (128 - bits)
                } else {
                    value >> count
                };
                Ok(RuntimeValue::Signed { width, value })
            }
            RuntimeValue::Unsigned { width, value } => {
                let value = if operator == BinaryOperator::ShiftLeft {
                    (value << count) & (u128::MAX >> (128 - bits))
                } else {
                    value >> count
                };
                Ok(RuntimeValue::Unsigned { width, value })
            }
            _ => unreachable!("verified integer shift operand"),
        };
    }
    match (left, right) {
        (
            RuntimeValue::Signed { width, value: left },
            RuntimeValue::Signed {
                width: right_width,
                value: right,
            },
        ) if width == right_width => {
            let value = match operator {
                BinaryOperator::Add => left.checked_add(right).ok_or(PanicPayload::Overflow)?,
                BinaryOperator::Subtract => {
                    left.checked_sub(right).ok_or(PanicPayload::Overflow)?
                }
                BinaryOperator::Multiply => {
                    left.checked_mul(right).ok_or(PanicPayload::Overflow)?
                }
                BinaryOperator::Divide if right == 0 => {
                    return Err(PanicPayload::DivideByZero);
                }
                BinaryOperator::Divide => left.checked_div(right).ok_or(PanicPayload::Overflow)?,
                BinaryOperator::Remainder if right == 0 => {
                    return Err(PanicPayload::DivideByZero);
                }
                BinaryOperator::Remainder
                    if right == -1
                        && left
                            .checked_neg()
                            .is_none_or(|value| !signed_fits(width.bits(), value)) =>
                {
                    return Err(PanicPayload::Overflow);
                }
                BinaryOperator::Remainder => {
                    left.checked_rem(right).ok_or(PanicPayload::Overflow)?
                }
                _ => panic!("verified checked signed operator was invalid: {operator:?}"),
            };
            if signed_fits(width.bits(), value) {
                Ok(RuntimeValue::Signed { width, value })
            } else {
                Err(PanicPayload::Overflow)
            }
        }
        (
            RuntimeValue::Unsigned { width, value: left },
            RuntimeValue::Unsigned {
                width: right_width,
                value: right,
            },
        ) if width == right_width => {
            let value = match operator {
                BinaryOperator::Add => left.checked_add(right).ok_or(PanicPayload::Overflow)?,
                BinaryOperator::Subtract => {
                    left.checked_sub(right).ok_or(PanicPayload::Overflow)?
                }
                BinaryOperator::Multiply => {
                    left.checked_mul(right).ok_or(PanicPayload::Overflow)?
                }
                BinaryOperator::Divide if right == 0 => {
                    return Err(PanicPayload::DivideByZero);
                }
                BinaryOperator::Divide => left / right,
                BinaryOperator::Remainder if right == 0 => {
                    return Err(PanicPayload::DivideByZero);
                }
                BinaryOperator::Remainder => left % right,
                _ => panic!("verified checked unsigned operator was invalid: {operator:?}"),
            };
            if unsigned_fits(width.bits(), value) {
                Ok(RuntimeValue::Unsigned { width, value })
            } else {
                Err(PanicPayload::Overflow)
            }
        }
        values => panic!("verified checked binary operands were invalid: {values:?}"),
    }
}

fn checked_unary(
    operator: UnaryOperator,
    operand: RuntimeValue,
) -> Result<RuntimeValue, PanicPayload> {
    match (operator, operand) {
        (UnaryOperator::Negate, RuntimeValue::Signed { width, value }) => value
            .checked_neg()
            .filter(|value| signed_fits(width.bits(), *value))
            .map(|value| RuntimeValue::Signed { width, value })
            .ok_or(PanicPayload::Overflow),
        values => panic!("verified checked unary operand was invalid: {values:?}"),
    }
}

fn checked_outcome(
    result: Result<RuntimeValue, PanicPayload>,
    frame: &Frame<'_>,
    instruction: &super::Instruction,
) -> CheckedValue {
    checked_machine_outcome(result.map(MachineValue::language), frame, instruction)
}

fn checked_machine_outcome(
    result: Result<MachineValue, PanicPayload>,
    frame: &Frame<'_>,
    instruction: &super::Instruction,
) -> CheckedValue {
    match result {
        Ok(value) => CheckedValue::Success(vec![value].into_boxed_slice()),
        Err(payload) => CheckedValue::Panic(
            vec![MachineValue::Panic(PanicInfo::new(
                frame.function.function().subject().clone(),
                instruction
                    .semantic_subject()
                    .expect("verified checked operation has a subject")
                    .clone(),
                payload,
            ))]
            .into_boxed_slice(),
        ),
    }
}

fn pure_operation(
    operation: &PureOperation,
    arguments: Box<[RuntimeValue]>,
    target: TargetPointerWidth,
) -> RuntimeValue {
    match operation {
        PureOperation::FunctionView { signature } => {
            let RuntimeValue::Function {
                definition, target, ..
            } = arguments[0].clone()
            else {
                unreachable!("verified function view")
            };
            RuntimeValue::Function {
                definition,
                signature: signature.clone().into(),
                target,
            }
        }
        PureOperation::Unbox | PureOperation::Contents => {
            let RuntimeValue::LogicalBox { value, .. } = arguments.into_vec().remove(0) else {
                unreachable!("verified unbox")
            };
            value.into_inner()
        }
        PureOperation::Binary(operator) => {
            pure_binary(*operator, arguments[0].clone(), arguments[1].clone())
        }
        PureOperation::Unary(operator) => pure_unary(*operator, arguments[0].clone()),
        PureOperation::Next => next_number(arguments[0].clone()),
        PureOperation::Convert(conversion) => conversion
            .evaluate(arguments[0].clone(), target)
            .expect("verified conversion operand"),
        PureOperation::Tuple => RuntimeValue::Tuple(arguments),
        PureOperation::Array => RuntimeValue::Array(arguments),
        PureOperation::ArrayRepeat { .. } => {
            unreachable!("repeat preflight precedes operand unpacking")
        }
        PureOperation::ArraySnapshot => unreachable!("snapshot keeps interpreter storage"),
        PureOperation::ConstructRecord {
            definition,
            field_ordinals,
        } => {
            let mut fields = field_ordinals
                .iter()
                .copied()
                .zip(arguments)
                .collect::<Vec<_>>();
            fields.sort_by_key(|(ordinal, _)| *ordinal);
            RuntimeValue::Record {
                definition: definition.clone(),
                fields: fields.into_iter().map(|(_, value)| value).collect(),
            }
        }
        PureOperation::ProjectField { field_ordinal } => {
            let RuntimeValue::Record { fields, .. } = &arguments[0] else {
                panic!("verified field projection base was invalid")
            };
            fields[usize::try_from(*field_ordinal).expect("verified field ordinal")].clone()
        }
        PureOperation::ConstructVariant {
            definition,
            variant_ordinal,
        } => RuntimeValue::Variant {
            definition: definition.clone(),
            variant_ordinal: *variant_ordinal,
            payload: arguments.first().cloned().map(Box::new),
        },
        PureOperation::PatternTest { pattern } => {
            RuntimeValue::Bool(pattern_matches(pattern, &arguments[0]))
        }
        PureOperation::PatternProject { path } | PureOperation::PatternBorrow { path } => {
            project_pattern(&arguments[0], path)
        }
        PureOperation::MatchFailure => unreachable!("failed match halts before evaluation"),
        PureOperation::TextQuery { .. } => unreachable!("text queries borrow interpreter storage"),
    }
}

fn pure_binary(operator: BinaryOperator, left: RuntimeValue, right: RuntimeValue) -> RuntimeValue {
    match (&left, &right) {
        (
            RuntimeValue::Signed { width, value: left },
            RuntimeValue::Signed {
                width: right_width,
                value: right,
            },
        ) if width == right_width => match operator {
            BinaryOperator::BitAnd => RuntimeValue::Signed {
                width: *width,
                value: left & right,
            },
            BinaryOperator::BitOr => RuntimeValue::Signed {
                width: *width,
                value: left | right,
            },
            BinaryOperator::BitXor => RuntimeValue::Signed {
                width: *width,
                value: left ^ right,
            },
            BinaryOperator::Equal => RuntimeValue::Bool(left == right),
            BinaryOperator::NotEqual => RuntimeValue::Bool(left != right),
            BinaryOperator::Less => RuntimeValue::Bool(left < right),
            BinaryOperator::LessEqual => RuntimeValue::Bool(left <= right),
            BinaryOperator::Greater => RuntimeValue::Bool(left > right),
            BinaryOperator::GreaterEqual => RuntimeValue::Bool(left >= right),
            _ => panic!("verified pure signed operator was invalid: {operator:?}"),
        },
        (
            RuntimeValue::Unsigned { width, value: left },
            RuntimeValue::Unsigned {
                width: right_width,
                value: right,
            },
        ) if width == right_width => match operator {
            BinaryOperator::BitAnd => RuntimeValue::Unsigned {
                width: *width,
                value: left & right,
            },
            BinaryOperator::BitOr => RuntimeValue::Unsigned {
                width: *width,
                value: left | right,
            },
            BinaryOperator::BitXor => RuntimeValue::Unsigned {
                width: *width,
                value: left ^ right,
            },
            BinaryOperator::Equal => RuntimeValue::Bool(left == right),
            BinaryOperator::NotEqual => RuntimeValue::Bool(left != right),
            BinaryOperator::Less => RuntimeValue::Bool(left < right),
            BinaryOperator::LessEqual => RuntimeValue::Bool(left <= right),
            BinaryOperator::Greater => RuntimeValue::Bool(left > right),
            BinaryOperator::GreaterEqual => RuntimeValue::Bool(left >= right),
            _ => panic!("verified pure unsigned operator was invalid: {operator:?}"),
        },
        (RuntimeValue::Float32(left), RuntimeValue::Float32(right)) => {
            float32_binary(operator, *left, *right)
        }
        (RuntimeValue::Float64(left), RuntimeValue::Float64(right)) => {
            float64_binary(operator, *left, *right)
        }
        _ => match operator {
            BinaryOperator::Equal => RuntimeValue::Bool(language_equal(&left, &right)),
            BinaryOperator::NotEqual => RuntimeValue::Bool(!language_equal(&left, &right)),
            BinaryOperator::Less
            | BinaryOperator::LessEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterEqual => ordered_binary(operator, &left, &right),
            _ => panic!("verified pure binary operands were invalid: {left:?}, {right:?}"),
        },
    }
}

fn next_number(number: RuntimeValue) -> RuntimeValue {
    match number {
        RuntimeValue::Signed { width, value } => {
            let shift = 128 - width.bits();
            RuntimeValue::Signed {
                width,
                value: (value.wrapping_add(1) << shift) >> shift,
            }
        }
        RuntimeValue::Unsigned { width, value } => {
            let shift = 128 - width.bits();
            RuntimeValue::Unsigned {
                width,
                value: (value.wrapping_add(1) << shift) >> shift,
            }
        }
        value => panic!("verified integer was invalid: {value:?}"),
    }
}

fn pure_unary(operator: UnaryOperator, operand: RuntimeValue) -> RuntimeValue {
    match (operator, operand) {
        (UnaryOperator::LogicalNot, RuntimeValue::Bool(value)) => RuntimeValue::Bool(!value),
        (UnaryOperator::Negate, RuntimeValue::Float32(bits)) => {
            RuntimeValue::Float32(if f32::from_bits(bits).is_nan() {
                0x7fc0_0000
            } else {
                bits ^ 0x8000_0000
            })
        }
        (UnaryOperator::Negate, RuntimeValue::Float64(bits)) => {
            RuntimeValue::Float64(if f64::from_bits(bits).is_nan() {
                0x7ff8_0000_0000_0000
            } else {
                bits ^ 0x8000_0000_0000_0000
            })
        }
        (UnaryOperator::BitwiseNot, RuntimeValue::Signed { width, value }) => {
            let value = if width.bits() == 128 {
                !value
            } else {
                let shift = 128 - width.bits();
                (!value << shift) >> shift
            };
            RuntimeValue::Signed { width, value }
        }
        (UnaryOperator::BitwiseNot, RuntimeValue::Unsigned { width, value }) => {
            let mask = if width.bits() == 128 {
                u128::MAX
            } else {
                (1_u128 << width.bits()) - 1
            };
            RuntimeValue::Unsigned {
                width,
                value: !value & mask,
            }
        }
        values => panic!("verified pure unary operand was invalid: {values:?}"),
    }
}

fn float32_binary(operator: BinaryOperator, left: u32, right: u32) -> RuntimeValue {
    let left = f32::from_bits(left);
    let right = f32::from_bits(right);
    match operator {
        BinaryOperator::Add
        | BinaryOperator::Subtract
        | BinaryOperator::Multiply
        | BinaryOperator::Divide
        | BinaryOperator::Remainder => {
            let value = match operator {
                BinaryOperator::Add => left + right,
                BinaryOperator::Subtract => left - right,
                BinaryOperator::Multiply => left * right,
                BinaryOperator::Divide => left / right,
                BinaryOperator::Remainder => left % right,
                _ => unreachable!(),
            };
            RuntimeValue::Float32(if value.is_nan() {
                0x7fc0_0000
            } else {
                value.to_bits()
            })
        }
        BinaryOperator::Equal => RuntimeValue::Bool(left == right),
        BinaryOperator::NotEqual => RuntimeValue::Bool(left != right),
        BinaryOperator::Less => RuntimeValue::Bool(left < right),
        BinaryOperator::LessEqual => RuntimeValue::Bool(left <= right),
        BinaryOperator::Greater => RuntimeValue::Bool(left > right),
        BinaryOperator::GreaterEqual => RuntimeValue::Bool(left >= right),
        _ => panic!("verified float32 operator was invalid: {operator:?}"),
    }
}

fn float64_binary(operator: BinaryOperator, left: u64, right: u64) -> RuntimeValue {
    let left = f64::from_bits(left);
    let right = f64::from_bits(right);
    match operator {
        BinaryOperator::Add
        | BinaryOperator::Subtract
        | BinaryOperator::Multiply
        | BinaryOperator::Divide
        | BinaryOperator::Remainder => {
            let value = match operator {
                BinaryOperator::Add => left + right,
                BinaryOperator::Subtract => left - right,
                BinaryOperator::Multiply => left * right,
                BinaryOperator::Divide => left / right,
                BinaryOperator::Remainder => left % right,
                _ => unreachable!(),
            };
            RuntimeValue::Float64(if value.is_nan() {
                0x7ff8_0000_0000_0000
            } else {
                value.to_bits()
            })
        }
        BinaryOperator::Equal => RuntimeValue::Bool(left == right),
        BinaryOperator::NotEqual => RuntimeValue::Bool(left != right),
        BinaryOperator::Less => RuntimeValue::Bool(left < right),
        BinaryOperator::LessEqual => RuntimeValue::Bool(left <= right),
        BinaryOperator::Greater => RuntimeValue::Bool(left > right),
        BinaryOperator::GreaterEqual => RuntimeValue::Bool(left >= right),
        _ => panic!("verified float64 operator was invalid: {operator:?}"),
    }
}

fn ordered_binary(
    operator: BinaryOperator,
    left: &RuntimeValue,
    right: &RuntimeValue,
) -> RuntimeValue {
    let order = match (left, right) {
        (RuntimeValue::Character(left), RuntimeValue::Character(right)) => left.partial_cmp(right),
        (RuntimeValue::Text(left), RuntimeValue::Text(right)) => left.partial_cmp(right),
        _ => None,
    };
    RuntimeValue::Bool(match operator {
        BinaryOperator::Less => order.is_some_and(|order| order.is_lt()),
        BinaryOperator::LessEqual => order.is_some_and(|order| order.is_le()),
        BinaryOperator::Greater => order.is_some_and(|order| order.is_gt()),
        BinaryOperator::GreaterEqual => order.is_some_and(|order| order.is_ge()),
        _ => unreachable!("verified ordered operator"),
    })
}

fn pattern_matches(pattern: &PatternShape, value: &RuntimeValue) -> bool {
    match (pattern, value) {
        (PatternShape::Wildcard, _) => true,
        (PatternShape::Literal(pattern), value) => pattern_value_matches(pattern, value),
        (PatternShape::Tuple(patterns), RuntimeValue::Tuple(values)) => {
            patterns.len() == values.len()
                && patterns
                    .iter()
                    .zip(values)
                    .all(|(pattern, value)| pattern_matches(pattern, value))
        }
        (
            PatternShape::Record { definition, fields },
            RuntimeValue::Record {
                definition: actual,
                fields: values,
            },
        ) => {
            definition == actual
                && fields.iter().all(|(ordinal, pattern)| {
                    usize::try_from(*ordinal)
                        .ok()
                        .and_then(|ordinal| values.get(ordinal))
                        .is_some_and(|value| pattern_matches(pattern, value))
                })
        }
        (
            PatternShape::Variant {
                definition,
                variant_ordinal,
                payload,
            },
            RuntimeValue::Variant {
                definition: actual,
                variant_ordinal: actual_ordinal,
                payload: actual_payload,
            },
        ) => {
            definition == actual
                && variant_ordinal == actual_ordinal
                && match (payload, actual_payload) {
                    (None, None) => true,
                    (Some(pattern), Some(value)) => pattern_matches(pattern, value),
                    _ => false,
                }
        }
        _ => false,
    }
}

fn pattern_value_matches(pattern: &PatternValue, value: &RuntimeValue) -> bool {
    match (pattern, value) {
        (PatternValue::Unit, RuntimeValue::Unit) => true,
        (PatternValue::Bool(left), RuntimeValue::Bool(right)) => left == right,
        (PatternValue::Character(left), RuntimeValue::Character(right)) => left == right,
        (
            PatternValue::Signed { width, value: left },
            RuntimeValue::Signed {
                width: right_width,
                value: right,
            },
        ) => *width == right_width.bits() && left == right,
        (
            PatternValue::Unsigned { width, value: left },
            RuntimeValue::Unsigned {
                width: right_width,
                value: right,
            },
        ) => *width == right_width.bits() && left == right,
        (
            PatternValue::Usize { width, value: left },
            RuntimeValue::Unsigned {
                width: right_width @ (IntegerWidth::Pointer32 | IntegerWidth::Pointer64),
                value: right,
            },
        ) => *width == right_width.bits() && left == right,
        (PatternValue::Float32(left), RuntimeValue::Float32(right)) => {
            f32::from_bits(*left) == f32::from_bits(*right)
        }
        (PatternValue::Float64(left), RuntimeValue::Float64(right)) => {
            f64::from_bits(*left) == f64::from_bits(*right)
        }
        (PatternValue::Text(left), RuntimeValue::Text(right)) => left == right,
        (PatternValue::Tuple(left), RuntimeValue::Tuple(right))
        | (PatternValue::Array(left), RuntimeValue::Array(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right)
                    .all(|(left, right)| pattern_value_matches(left, right))
        }
        (
            PatternValue::Record { definition, fields },
            RuntimeValue::Record {
                definition: actual,
                fields: actual_fields,
            },
        ) => {
            definition == actual
                && fields.len() == actual_fields.len()
                && fields
                    .iter()
                    .zip(actual_fields)
                    .all(|(left, right)| pattern_value_matches(left, right))
        }
        (
            PatternValue::Variant {
                definition,
                variant_ordinal,
                payload,
            },
            RuntimeValue::Variant {
                definition: actual,
                variant_ordinal: actual_ordinal,
                payload: actual_payload,
            },
        ) => {
            definition == actual
                && variant_ordinal == actual_ordinal
                && match (payload, actual_payload) {
                    (None, None) => true,
                    (Some(left), Some(right)) => pattern_value_matches(left, right),
                    _ => false,
                }
        }
        _ => false,
    }
}

fn project_pattern(value: &RuntimeValue, path: &[PatternStep]) -> RuntimeValue {
    let mut current = value;
    for step in path {
        current = match (step, current) {
            (PatternStep::Tuple(ordinal), RuntimeValue::Tuple(values)) => {
                &values[usize::try_from(*ordinal).expect("verified tuple projection")]
            }
            (PatternStep::Field(ordinal), RuntimeValue::Record { fields, .. }) => {
                &fields[usize::try_from(*ordinal).expect("verified field projection")]
            }
            (
                PatternStep::VariantPayload,
                RuntimeValue::Variant {
                    payload: Some(value),
                    ..
                },
            ) => value,
            _ => panic!("verified pattern projection was invalid"),
        };
    }
    current.clone()
}

fn runtime_index(value: RuntimeValue) -> Option<usize> {
    match value {
        RuntimeValue::Unsigned { value, .. } => usize::try_from(value).ok(),
        RuntimeValue::Signed { value, .. } => usize::try_from(value).ok(),
        _ => None,
    }
}

fn language_equal(left: &RuntimeValue, right: &RuntimeValue) -> bool {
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
                pending.extend(left.iter().zip(right));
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
                pending.extend(left.iter().zip(right));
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

fn signed_fits(width: u16, value: i128) -> bool {
    width == 128 || {
        let bound = 1_i128 << (width - 1);
        (-bound..bound).contains(&value)
    }
}

fn unsigned_fits(width: u16, value: u128) -> bool {
    width == 128 || value < (1_u128 << width)
}

#[cfg(test)]
mod tests {
    use anvl_runtime::TargetPointerWidth;

    use super::{AllocationExtentError, bounded_extent};

    #[test]
    fn running_totals_charge_shared_values_and_remove_replaced_frames_exactly() {
        use super::{
            CheckedValue, IntegerWidth, LiveTotals, MachineValue, ReferenceCostPolicy,
            RuntimeValue, StoredValue, ValueId, ValueStore,
        };
        use std::{cell::RefCell, rc::Rc};
        let byte = RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7,
        };
        let pair = RuntimeValue::Tuple(vec![RuntimeValue::Bool(true), byte.clone()].into());
        let nested = RuntimeValue::Array(vec![pair.clone(), pair.clone()].into());
        for policy in [
            ReferenceCostPolicy::Legacy,
            ReferenceCostPolicy::BorrowedIndexV1,
            ReferenceCostPolicy::ElementChargeV2,
        ] {
            let totals = Rc::new(RefCell::new(LiveTotals::default()));
            {
                let mut caller = ValueStore::new(
                    [(ValueId::new(0), MachineValue::language(pair.clone()))],
                    totals.clone(),
                    policy,
                );
                let mut callee = ValueStore::new(
                    [(ValueId::new(0), MachineValue::language(byte.clone()))],
                    totals.clone(),
                    policy,
                );
                let assert_shape = |locals, bytes, elements, depth| {
                    let totals = totals.borrow();
                    assert_eq!(
                        (
                            totals.locals,
                            totals.bytes,
                            totals.elements,
                            totals.depths.last_key_value().map_or(0, |(d, _)| *d)
                        ),
                        (locals, bytes, elements, depth)
                    );
                };
                assert_shape(2, 3, 4, 2);
                caller.insert(ValueId::new(0), MachineValue::language(nested.clone()));
                assert_shape(2, 5, 8, 3);
                callee.insert(
                    ValueId::new(1),
                    MachineValue::Checked(CheckedValue::Success(
                        vec![
                            MachineValue::language(pair.clone()),
                            MachineValue::language(byte.clone()),
                        ]
                        .into(),
                    )),
                );
                assert_shape(3, 8, 12, 3);
                callee.remove(&ValueId::new(0));
                assert_shape(2, 7, 11, 3);
                caller.remove(&ValueId::new(0));
                assert_shape(1, 3, 4, 2);
                let snapshot = StoredValue::new(pair.clone()).snapshot(policy);
                caller.insert(ValueId::new(2), MachineValue::Language(snapshot));
                if policy == ReferenceCostPolicy::ElementChargeV2 {
                    assert_shape(2, 3, 5, 2);
                } else {
                    assert_shape(1, 3, 4, 2);
                }
                caller.remove(&ValueId::new(2));
                caller.insert(
                    ValueId::new(3),
                    MachineValue::language(RuntimeValue::Unsigned {
                        width: IntegerWidth::Pointer64,
                        value: 0,
                    }),
                );
                assert_eq!(
                    (totals.borrow().invalid32, totals.borrow().invalid64),
                    (1, 0)
                );
            }
            let totals = totals.borrow();
            assert_eq!(
                (
                    totals.locals,
                    totals.bytes,
                    totals.elements,
                    totals.invalid32,
                    totals.invalid64
                ),
                (0, 0, 0, 0, 0)
            );
            assert!(totals.depths.is_empty());
        }
    }

    #[test]
    fn compact_bytes_preserve_values_shapes_snapshots_and_bounds() {
        use super::{
            IntegerWidth, PanicPayload, RuntimeValue, StoredData, StoredValue, value_shape,
        };
        let byte = |value| RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        };
        let original = RuntimeValue::Array((0..=255).map(byte).collect());
        let stored = StoredValue::new(original.clone());
        assert!(matches!(stored.value.as_ref(), StoredData::Bytes(bytes) if bytes.len() == 256));
        assert_eq!(stored.value.to_runtime(), original);
        assert_eq!(stored.shape, value_shape(&original));
        assert!(stored.valid32 && stored.valid64);
        for index in 0..256 {
            assert_eq!(stored.value.index(index), Some(byte(index as u128)));
        }
        assert_eq!(stored.value.index(256), None);
        let snapshot = stored.clone();
        let changed = stored.clone().array_update(Some(255), byte(7)).unwrap();
        assert_eq!(changed.value.index(255), Some(byte(7)));
        assert_eq!(snapshot.value.index(255), Some(byte(255)));
        assert_eq!(
            stored.clone().array_update(Some(256), byte(7)).unwrap_err(),
            PanicPayload::Bounds
        );
        assert_eq!(
            stored.clone().array_update(None, byte(7)).unwrap_err(),
            PanicPayload::Bounds
        );
        assert_eq!(stored.value.to_runtime(), original);
        let empty = StoredValue::new(RuntimeValue::Array(Box::new([])));
        assert_eq!(empty.shape, Some((0, 1, 1)));
        assert_eq!(
            empty.array_update(Some(0), byte(7)).unwrap_err(),
            PanicPayload::Bounds
        );
    }

    #[test]
    fn compact_bytes_do_not_coerce_other_arrays() {
        use super::{IntegerWidth, RuntimeValue, StoredData, StoredValue, value_shape};
        for element in [
            RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: 7,
            },
            RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 256,
            },
            RuntimeValue::Array(vec![RuntimeValue::Bool(true)].into_boxed_slice()),
        ] {
            let original = RuntimeValue::Array(vec![element.clone()].into_boxed_slice());
            let stored = StoredValue::new(original.clone());
            assert!(matches!(stored.value.as_ref(), StoredData::Value(_)));
            assert_eq!(stored.value.to_runtime(), original);
            assert_eq!(stored.shape, value_shape(&original));
            assert_eq!(
                stored
                    .array_update(Some(0), element)
                    .unwrap()
                    .value
                    .to_runtime(),
                original
            );
        }
    }

    #[test]
    fn shared_storage_retains_exact_logical_shape_and_target_checks() {
        use super::{IntegerWidth, MachineValue, RuntimeValue};
        let value = MachineValue::language(RuntimeValue::Array(
            vec![
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 1,
                },
                RuntimeValue::Array(
                    vec![RuntimeValue::Unsigned {
                        width: IntegerWidth::Pointer64,
                        value: 0,
                    }]
                    .into_boxed_slice(),
                ),
            ]
            .into_boxed_slice(),
        ));
        let copy = value.clone();
        let (MachineValue::Language(original), MachineValue::Language(copy)) = (value, copy) else {
            unreachable!()
        };
        assert!(std::rc::Rc::ptr_eq(&original.value, &copy.value));
        assert_eq!(original.shape, Some((9, 4, 3)));
        assert!(!original.valid32);
        assert!(original.valid64);
    }

    #[test]
    fn target_extent_is_not_derived_from_the_host() {
        let overflow = bounded_extent(u64::from(u32::MAX), 1, TargetPointerWidth::W32);
        assert!(matches!(overflow, Err(AllocationExtentError::Overflow)));
        assert_eq!(
            bounded_extent(u64::from(u32::MAX), 1, TargetPointerWidth::W64).ok(),
            Some(u64::from(u32::MAX) + 1)
        );
    }
}
