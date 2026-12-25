//! Conservative source-bound LLVM emission with scalar entry transport.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    fmt::Write,
};

use anvl_runtime::{
    BinaryOperator, IntegerWidth, PanicInfo, PanicPayload, ParameterMode, RuntimeValue,
};
use anvl_semantic::AdmissionBudget;
use anvl_ssa::{
    BlockId, CheckedOperation, Constant, Edge, EdgeArgument, Function, Operation, Ownership,
    PureOperation, SsaType, Terminator, ValueId,
};
use anvl_type::CanonicalType;

use crate::{
    NativeInput,
    layout::{TypeLayout, layout_for},
    scalar::{
        ABI_VERSION, DATA_LAYOUT, ScalarContract, ScalarError, ScalarKind, ScalarObservation,
        maximum,
    },
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EmitError {
    Layout(crate::layout::LayoutError),
    UnsupportedSignature,
    UnsupportedType,
    UnsupportedOperation,
    UnsupportedControlFlow,
    Limit,
}

/// Holds the admitted input and derived ABI together; not an execution permit.
#[derive(Debug)]
pub struct ScalarArtifact<'a> {
    contract: ScalarContract<'a>,
    ir: String,
    panics: Box<[PanicInfo]>,
    scratch_bytes: u64,
    storage_version: Option<&'static str>,
}

#[derive(Debug, PartialEq)]
pub enum ArtifactObservation {
    Return(RuntimeValue),
    Panic(PanicInfo),
    InvalidInvocation,
}

impl ScalarArtifact<'_> {
    pub fn ir(&self) -> &str {
        &self.ir
    }
    pub fn contract(&self) -> &ScalarContract<'_> {
        &self.contract
    }
    pub fn panics(&self) -> &[PanicInfo] {
        &self.panics
    }
    pub const fn scratch_bytes(&self) -> u64 {
        self.scratch_bytes
    }
    pub const fn storage_version(&self) -> Option<&'static str> {
        self.storage_version
    }
    /// Resolves transport against this source-owned table, not proof that these
    /// words were produced by executing this artifact. The caller must bind that.
    pub fn decode_output(&self, words: [u64; 3]) -> Result<ArtifactObservation, ScalarError> {
        Ok(
            match self
                .contract
                .decode_output(words, self.panics.len() as u64)?
            {
                ScalarObservation::Return(value) => ArtifactObservation::Return(value),
                ScalarObservation::PanicIndex(index) => {
                    ArtifactObservation::Panic(self.panics[index as usize].clone())
                }
                ScalarObservation::InvalidInvocation => ArtifactObservation::InvalidInvocation,
            },
        )
    }
}

#[derive(Clone, Copy)]
enum NativeType {
    Scalar(ScalarKind),
    Aggregate(usize),
    Checked(Option<usize>),
    Panic,
    Call,
    Access,
}

impl NativeType {
    fn admit<'a>(
        ty: &SsaType,
        input: &'a NativeInput,
        budget: &mut Option<&mut AdmissionBudget>,
        layouts: &mut Vec<TypeLayout<'a>>,
        cached: &mut HashMap<CanonicalType, usize>,
    ) -> Result<Self, EmitError> {
        Ok(match ty {
            SsaType::CheckedCall { .. } => Self::Call,
            SsaType::AccessToken => Self::Access,
            SsaType::Checked(inner) => match Self::admit(inner, input, budget, layouts, cached)? {
                Self::Scalar(_) => Self::Checked(None),
                Self::Aggregate(index) => Self::Checked(Some(index)),
                _ => return Err(EmitError::UnsupportedType),
            },
            SsaType::PanicInfo => Self::Panic,
            _ => {
                if let Ok(scalar) = ScalarKind::from_type(ty) {
                    Self::Scalar(scalar)
                } else {
                    let SsaType::Language(ty) = ty else {
                        return Err(EmitError::UnsupportedType);
                    };
                    let fuel = budget.as_deref_mut().ok_or(EmitError::UnsupportedType)?;
                    let index = if let Some(index) = cached.get(ty) {
                        fuel.charge(1, false).map_err(|error| {
                            EmitError::Layout(crate::layout::LayoutError::Admission(error))
                        })?;
                        *index
                    } else {
                        let layout = layout_for(input, ty, fuel).map_err(EmitError::Layout)?;
                        let index = layouts.len();
                        layouts.push(layout);
                        cached.insert(ty.clone(), index);
                        index
                    };
                    Self::Aggregate(index)
                }
            }
        })
    }
    fn llvm(self, _layouts: &[TypeLayout<'_>]) -> String {
        match self {
            Self::Aggregate(_) => "ptr".into(),
            Self::Checked(Some(_)) => "{ i1, ptr, i64 }".into(),
            Self::Checked(None) => "{ i1, i64, i64 }".into(),
            Self::Call => "{ i1, ptr }".into(),
            _ => "i64".into(),
        }
    }
}

/// Scalar external entry with private compact aggregates/calls. Layout fuel is
/// caller-owned; this is neither a public aggregate ABI nor an execution permit.
pub fn lower_scalar_with_layouts<'a>(
    input: &'a NativeInput,
    budget: &mut AdmissionBudget,
) -> Result<ScalarArtifact<'a>, EmitError> {
    lower(input, Some(budget))
}

pub fn lower_scalar(input: &NativeInput) -> Result<ScalarArtifact<'_>, EmitError> {
    lower(input, None)
}

fn check_ir_size(ir: &str) -> Result<(), EmitError> {
    if ir.len() > 1_048_576 {
        Err(EmitError::Limit)
    } else {
        Ok(())
    }
}

fn lower<'a>(
    input: &'a NativeInput,
    mut budget: Option<&mut AdmissionBudget>,
) -> Result<ScalarArtifact<'a>, EmitError> {
    let contract = ScalarContract::admit(input).map_err(|_| EmitError::UnsupportedSignature)?;
    let functions: BTreeMap<_, _> = input
        .program()
        .functions()
        .iter()
        .enumerate()
        .map(|(index, verified)| (verified.function().subject(), (index, verified.function())))
        .collect();
    let mut pending = VecDeque::from([input.program().entry()]);
    let mut reachable = BTreeSet::new();
    let mut dependencies = BTreeMap::new();
    while let Some(subject) = pending.pop_front() {
        if !reachable.insert(subject) {
            continue;
        }
        let (_, function) = functions
            .get(subject)
            .ok_or(EmitError::UnsupportedSignature)?;
        let callees: BTreeSet<_> = function
            .blocks_ref()
            .iter()
            .flat_map(|b| b.instructions())
            .filter_map(|i| call(i.operation()).map(|(callee, _)| callee))
            .collect();
        pending.extend(callees.iter().copied());
        dependencies.insert(subject, callees);
    }
    let mut finished = BTreeSet::new();
    loop {
        let before = finished.len();
        for (subject, callees) in &dependencies {
            if callees.iter().all(|callee| finished.contains(callee)) {
                finished.insert(*subject);
            }
        }
        if finished.len() == reachable.len() {
            break;
        }
        if before == finished.len() {
            return Err(EmitError::UnsupportedControlFlow);
        }
    }
    let mut ir = format!(
        "; {ABI_VERSION}\n; source entry {}\ntarget datalayout = \"{DATA_LAYOUT}\"\ntarget triple = \"{}\"\n",
        input.program().entry().qualified(),
        crate::TARGET_TRIPLE
    );
    let mut panics = vec![];
    let mut declarations = BTreeSet::new();
    let mut scratch_bytes = 0_u64;
    let mut storage = false;
    for subject in reachable {
        let (index, function) = functions[subject];
        let (body, scratch, aggregates) = lower_function(
            input,
            &contract,
            function,
            index,
            &functions,
            &mut budget,
            &mut panics,
            &mut declarations,
        )?;
        scratch_bytes = scratch_bytes.checked_add(scratch).ok_or(EmitError::Limit)?;
        if scratch_bytes > 4_194_304 {
            return Err(EmitError::Limit);
        }
        ir.push_str(&body);
        check_ir_size(&ir)?;
        storage |= aggregates;
    }
    for (bits, intrinsic) in declarations {
        writeln!(
            ir,
            "declare {{ i{bits}, i1 }} @llvm.{intrinsic}.with.overflow.i{bits}(i{bits}, i{bits})"
        )
        .unwrap();
    }
    let storage_version = storage.then_some("anvl-private-native-storage/1");
    if let Some(version) = storage_version {
        writeln!(ir, "; storage {version}").unwrap();
        ir.push_str("declare void @llvm.memcpy.inline.p0.p0.i64(ptr, ptr, i64 immarg, i1 immarg)\ndeclare void @llvm.memset.inline.p0.i64(ptr, i8, i64 immarg, i1 immarg)\n");
    }
    check_ir_size(&ir)?;
    Ok(ScalarArtifact {
        contract,
        ir,
        panics: panics.into_boxed_slice(),
        scratch_bytes,
        storage_version,
    })
}

fn call(operation: &Operation) -> Option<(&anvl_semantic::DigestDescriptor, &[ValueId])> {
    match operation {
        Operation::Call {
            callee, arguments, ..
        }
        | Operation::Checked {
            operation: CheckedOperation::Call { callee, .. },
            arguments,
            ..
        } => Some((callee, arguments)),
        _ => None,
    }
}

struct CallSite {
    callee: usize,
    fields: Vec<NativeType>,
}
impl CallSite {
    fn llvm(&self, layouts: &[TypeLayout<'_>]) -> String {
        format!(
            "{{ i64, i64, {} }}",
            self.fields
                .iter()
                .map(|ty| ty.llvm(layouts))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn lower_function<'a>(
    input: &'a NativeInput,
    contract: &ScalarContract<'a>,
    function: &Function,
    function_index: usize,
    functions: &BTreeMap<&anvl_semantic::DigestDescriptor, (usize, &Function)>,
    budget: &mut Option<&mut AdmissionBudget>,
    panics: &mut Vec<PanicInfo>,
    declarations: &mut BTreeSet<(u16, &'static str)>,
) -> Result<(String, u64, bool), EmitError> {
    let external = function.subject() == input.program().entry();
    let blocks = function.blocks_ref();
    let entry = blocks.first().ok_or(EmitError::UnsupportedControlFlow)?;
    if blocks.len() > 512 {
        return Err(EmitError::Limit);
    }
    let mut incoming: BTreeMap<BlockId, Vec<&Edge>> = BTreeMap::new();
    let mut types = BTreeMap::new();
    let mut instructions = 0_usize;
    let mut definitions = 0_usize;
    let mut arguments = 0_usize;
    let mut layouts = Vec::new();
    let mut cached = HashMap::new();
    let mut spills = BTreeMap::new();
    let mut spill_bytes = 0_u64;
    let output = if external {
        None
    } else {
        Some(CallSite {
            callee: function_index,
            fields: std::iter::once(function.signature().result())
                .chain(
                    function
                        .signature()
                        .parameters()
                        .iter()
                        .zip(function.signature().parameter_modes())
                        .filter_map(|(ty, mode)| (*mode == ParameterMode::Inout).then_some(ty)),
                )
                .map(|ty| NativeType::admit(ty, input, budget, &mut layouts, &mut cached))
                .collect::<Result<_, _>>()?,
        })
    };
    let mut calls = BTreeMap::new();
    for block in blocks {
        if block
            .parameters()
            .iter()
            .any(|parameter| matches!(parameter.ty(), SsaType::CheckedCall { .. }))
        {
            return Err(EmitError::UnsupportedControlFlow);
        }
        instructions = instructions.saturating_add(block.instructions().len());
        for definition in block.parameters().iter().chain(
            block
                .instructions()
                .iter()
                .flat_map(|instruction| instruction.results()),
        ) {
            definitions = definitions.saturating_add(1);
            if definition.ownership() != Ownership::Copy && definition.ty() != &SsaType::AccessToken
            {
                return Err(EmitError::UnsupportedType);
            }
            types.insert(
                definition.id(),
                NativeType::admit(definition.ty(), input, budget, &mut layouts, &mut cached)?,
            );
        }
        for instruction in block.instructions() {
            if instruction
                .results()
                .iter()
                .any(|result| matches!(result.ty(), SsaType::CheckedCall { .. }))
                && !matches!(
                    instruction.operation(),
                    Operation::Checked {
                        operation: CheckedOperation::Call { .. },
                        ..
                    }
                )
            {
                return Err(EmitError::UnsupportedControlFlow);
            }
            if let Some((callee, _)) = call(instruction.operation()) {
                let id = instruction
                    .results()
                    .first()
                    .ok_or(EmitError::UnsupportedOperation)?
                    .id();
                if matches!(types[&id], NativeType::Call)
                    && !matches!(block.terminator(), Terminator::CheckedSwitch { outcome, .. } if *outcome == id)
                {
                    return Err(EmitError::UnsupportedControlFlow);
                }
                let (index, callee) = functions
                    .get(callee)
                    .ok_or(EmitError::UnsupportedOperation)?;
                let fields = std::iter::once(callee.signature().result())
                    .chain(
                        callee
                            .signature()
                            .parameters()
                            .iter()
                            .zip(callee.signature().parameter_modes())
                            .filter_map(|(ty, mode)| (*mode == ParameterMode::Inout).then_some(ty)),
                    )
                    .map(|ty| NativeType::admit(ty, input, budget, &mut layouts, &mut cached))
                    .collect::<Result<Vec<_>, _>>()?;
                spill_bytes = spill_bytes
                    .checked_add(16 + 8 * fields.len() as u64)
                    .ok_or(EmitError::Limit)?;
                for (ordinal, field) in fields.iter().enumerate() {
                    if let NativeType::Aggregate(index) = field {
                        spills.insert(format!("call{}_data{ordinal}", id.get()), *index);
                    }
                }
                calls.insert(
                    id,
                    CallSite {
                        callee: *index,
                        fields,
                    },
                );
            }
        }
        for edge in edges(block.terminator())?.into_iter().flatten() {
            arguments = arguments.saturating_add(edge.arguments().len());
            for (ordinal, argument) in edge.arguments().iter().enumerate() {
                edge_value(edge, ordinal, argument)?;
            }
            incoming.entry(edge.target()).or_default().push(edge);
        }
        if instructions > 4096 || definitions > 8192 || arguments > 8192 {
            return Err(EmitError::Limit);
        }
    }
    let block_map: BTreeMap<_, _> = blocks.iter().map(|block| (block.id(), block)).collect();
    let mut degrees: BTreeMap<_, _> = blocks
        .iter()
        .map(|block| (block.id(), incoming.get(&block.id()).map_or(0, Vec::len)))
        .collect();
    let mut ready: VecDeque<_> = degrees
        .iter()
        .filter_map(|(id, degree)| (*degree == 0).then_some(*id))
        .collect();
    let mut visited = 0;
    while let Some(id) = ready.pop_front() {
        visited += 1;
        for edge in edges(block_map[&id].terminator())?.into_iter().flatten() {
            let degree = degrees
                .get_mut(&edge.target())
                .ok_or(EmitError::UnsupportedControlFlow)?;
            *degree -= 1;
            if *degree == 0 {
                ready.push_back(edge.target());
            }
        }
    }
    let acyclic = visited == blocks.len();
    // ponytail: immutable views only for acyclic, read-only admitted functions.
    // Cycles use explicit snapshots; liveness/copy elision needs its own evidence.
    for block in blocks {
        if !acyclic {
            for parameter in block.parameters() {
                match types[&parameter.id()] {
                    NativeType::Aggregate(index) => {
                        spills.insert(format!("v{}", parameter.id().get()), index);
                    }
                    NativeType::Checked(Some(index)) => {
                        spills.insert(format!("checked{}", parameter.id().get()), index);
                    }
                    _ => {}
                }
            }
        }
        for instruction in block.instructions() {
            for result in instruction.results() {
                match types[&result.id()] {
                    NativeType::Aggregate(index)
                        if (!acyclic
                            && !matches!(
                                instruction.operation(),
                                Operation::Pure {
                                    operation: PureOperation::ArraySnapshot,
                                    ..
                                }
                            ))
                            || matches!(
                                instruction.operation(),
                                Operation::Pure {
                                    operation: PureOperation::Array
                                        | PureOperation::ArrayRepeat { .. }
                                        | PureOperation::ConstructRecord { .. },
                                    ..
                                }
                            ) =>
                    {
                        spills.insert(format!("v{}", result.id().get()), index);
                    }
                    NativeType::Checked(Some(index))
                        if !acyclic
                            || matches!(
                                instruction.operation(),
                                Operation::Checked {
                                    operation: CheckedOperation::ArrayUpdate,
                                    ..
                                }
                            ) =>
                    {
                        spills.insert(format!("checked{}", result.id().get()), index);
                    }
                    _ => {}
                }
            }
        }
        if !acyclic {
            for edge in edges(block.terminator())?.into_iter().flatten() {
                for (ordinal, parameter) in
                    block_map[&edge.target()].parameters().iter().enumerate()
                {
                    if let NativeType::Aggregate(index) | NativeType::Checked(Some(index)) =
                        types[&parameter.id()]
                    {
                        spills.insert(format!("edge_buf{}_{ordinal}", edge.id().get()), index);
                    }
                }
            }
        }
    }
    for index in spills.values() {
        spill_bytes = spill_bytes
            .checked_add(layouts[*index].root().size())
            .ok_or(EmitError::Limit)?;
        if spill_bytes > 4_194_304 {
            return Err(EmitError::Limit);
        }
    }
    // Only fixed internal identifiers and admitted numeric words enter LLVM text.
    // Scalar words are i64; internal aggregate memory remains compact.
    let mut ir = "define void @anvl_entry_v1(ptr %out, i64 %a0, i64 %a1, i64 %a2) {\nentry:\n  %out_value = getelementptr i64, ptr %out, i64 1\n  %out_reserved = getelementptr i64, ptr %out, i64 2\n  store i64 0, ptr %out_value, align 8\n  store i64 0, ptr %out_reserved, align 8\n"
        .to_owned();
    if let Some(output) = &output {
        let parameters = function
            .signature()
            .parameters()
            .iter()
            .enumerate()
            .map(|(ordinal, ty)| {
                let ty = NativeType::admit(ty, input, budget, &mut layouts, &mut cached)?;
                Ok(format!(", {} %a{ordinal}", ty.llvm(&layouts)))
            })
            .collect::<Result<Vec<_>, EmitError>>()?
            .join("");
        ir = format!(
            "; private definition {}\ndefine internal void @anvl_f{function_index}(ptr %out{parameters}) {{\nentry:\n  %out_value = getelementptr {}, ptr %out, i64 0, i32 1\n  store i64 0, ptr %out_value, align 8\n",
            function.subject().qualified(),
            output.llvm(&layouts)
        );
        for (ordinal, ty) in output.fields.iter().enumerate() {
            writeln!(
                ir,
                "  %out_field{ordinal} = getelementptr {}, ptr %out, i64 0, i32 {}",
                output.llvm(&layouts),
                ordinal + 2
            )
            .unwrap();
            if matches!(ty, NativeType::Aggregate(_)) {
                writeln!(
                    ir,
                    "  %out_data{ordinal} = load ptr, ptr %out_field{ordinal}, align 8"
                )
                .unwrap();
            }
        }
    }
    for (name, index) in &spills {
        let shape = layouts[*index].root();
        writeln!(
            ir,
            "  %{name} = alloca {}, align {}",
            shape.llvm_type(),
            shape.alignment()
        )
        .unwrap();
    }
    for (id, site) in &calls {
        writeln!(
            ir,
            "  %call{} = alloca {}, align 8",
            id.get(),
            site.llvm(&layouts)
        )
        .unwrap();
    }
    if external {
        for index in 0..3 {
            let bound = match contract.parameters().get(index) {
                Some(ScalarKind::Unsigned(width)) => {
                    maximum(*width).map_err(|_| EmitError::UnsupportedType)?
                }
                Some(ScalarKind::Bool) => 1,
                _ => 0,
            };
            writeln!(ir, "  %bad{index} = icmp ugt i64 %a{index}, {bound}").unwrap();
        }
        writeln!(ir, "  %bad01 = or i1 %bad0, %bad1\n  %bad = or i1 %bad01, %bad2\n  br i1 %bad, label %invalid, label %dispatch\ninvalid:\n  store i64 2, ptr %out, align 8\n  ret void\ndispatch:").unwrap();
    } else {
        ir.push_str("  br label %dispatch\ndispatch:\n");
    }
    if !acyclic {
        for (ordinal, parameter) in entry.parameters().iter().enumerate() {
            if let NativeType::Aggregate(index) = types[&parameter.id()] {
                copy_memory(
                    &mut ir,
                    &format!("%v{}", parameter.id().get()),
                    &format!("%a{ordinal}"),
                    layouts[index].root(),
                );
            }
        }
    }
    writeln!(ir, "  br label %b{}", entry.id().get()).unwrap();
    for block in blocks {
        writeln!(ir, "b{}:", block.id().get()).unwrap();
        let mut active_block = format!("b{}", block.id().get());
        for (ordinal, parameter) in block.parameters().iter().enumerate() {
            if !acyclic && matches!(types[&parameter.id()], NativeType::Aggregate(_)) {
                continue;
            }
            let mut pairs = Vec::new();
            if block.id() == entry.id() {
                pairs.push(format!("[ %a{ordinal}, %dispatch ]"));
            }
            for edge in incoming.get(&block.id()).into_iter().flatten() {
                let argument = edge
                    .arguments()
                    .get(ordinal)
                    .ok_or(EmitError::UnsupportedControlFlow)?;
                pairs.push(format!(
                    "[ {}, %e{} ]",
                    if !acyclic && matches!(types[&parameter.id()], NativeType::Checked(Some(_))) {
                        format!("%edge_checked{}_{ordinal}", edge.id().get())
                    } else {
                        edge_value(edge, ordinal, argument)?
                    },
                    edge.id().get()
                ));
            }
            if pairs.is_empty() {
                return Err(EmitError::UnsupportedControlFlow);
            }
            writeln!(
                ir,
                "  %v{} = phi {} {}",
                parameter.id().get(),
                types[&parameter.id()].llvm(&layouts),
                pairs.join(", ")
            )
            .unwrap();
        }
        for instruction in block.instructions() {
            check_ir_size(&ir)?;
            match instruction.operation() {
                Operation::Drop { .. } | Operation::EndAccess { .. }
                    if instruction.results().is_empty() =>
                {
                    continue;
                }
                Operation::CommitEntryInout { ordinal, value }
                    if instruction.results().is_empty() =>
                {
                    let output = output.as_ref().ok_or(EmitError::UnsupportedSignature)?;
                    write_output(&mut ir, *ordinal as usize + 1, *value, output, &layouts)?;
                    continue;
                }
                _ => {}
            }
            if let Some((_, arguments)) = call(instruction.operation()) {
                let id = instruction.results()[0].id();
                let number = id.get();
                let site = &calls[&id];
                let shape = site.llvm(&layouts);
                writeln!(
                    ir,
                    "  store {shape} zeroinitializer, ptr %call{number}, align 8"
                )
                .unwrap();
                for (ordinal, ty) in site.fields.iter().enumerate() {
                    if let NativeType::Aggregate(index) = ty {
                        fill_memory(
                            &mut ir,
                            &format!("%call{number}_data{ordinal}"),
                            "0",
                            layouts[*index].root(),
                        );
                        writeln!(ir, "  %call{number}_field{ordinal} = getelementptr {shape}, ptr %call{number}, i64 0, i32 {}\n  store ptr %call{number}_data{ordinal}, ptr %call{number}_field{ordinal}, align 8", ordinal + 2).unwrap();
                    }
                }
                let operands = arguments
                    .iter()
                    .map(|argument| {
                        format!(", {} %v{}", types[argument].llvm(&layouts), argument.get())
                    })
                    .collect::<Vec<_>>()
                    .join("");
                writeln!(
                    ir,
                    "  call void @anvl_f{}(ptr %call{number}{operands})",
                    site.callee
                )
                .unwrap();
                if matches!(types[&id], NativeType::Call) {
                    writeln!(ir, "  %call_status{number} = load i64, ptr %call{number}, align 8\n  %call_ok{number} = icmp eq i64 %call_status{number}, 0\n  %call_tag{number} = insertvalue {{ i1, ptr }} zeroinitializer, i1 %call_ok{number}, 0\n  %v{number} = insertvalue {{ i1, ptr }} %call_tag{number}, ptr %call{number}, 1").unwrap();
                } else {
                    if instruction.results().len() != site.fields.len() {
                        return Err(EmitError::UnsupportedOperation);
                    }
                    for (ordinal, result) in instruction.results().iter().enumerate() {
                        read_call_output(
                            &mut ir,
                            &format!("call{number}_result{ordinal}"),
                            &format!("%v{}", result.id().get()),
                            &format!("%call{number}"),
                            ordinal + 2,
                            site,
                            &layouts,
                            acyclic,
                        )?;
                    }
                }
                continue;
            }
            let [result] = instruction.results() else {
                return Err(EmitError::UnsupportedOperation);
            };
            let id = result.id().get();
            match instruction.operation() {
                Operation::BeginAccess { .. } => {
                    writeln!(ir, "  %v{id} = add i64 0, 0").unwrap();
                    continue;
                }
                Operation::Pure {
                    operation: PureOperation::ArraySnapshot,
                    arguments,
                    ..
                } => {
                    let [base] = arguments.as_ref() else {
                        return Err(EmitError::UnsupportedOperation);
                    };
                    // Native updates preserve old SSA storage; snapshots borrow that version.
                    writeln!(
                        ir,
                        "  %v{id} = getelementptr i8, ptr %v{}, i64 0",
                        base.get()
                    )
                    .unwrap();
                    continue;
                }
                Operation::Pure {
                    operation: PureOperation::Array | PureOperation::ConstructRecord { .. },
                    arguments,
                    ..
                } => {
                    let NativeType::Aggregate(index) = types[&result.id()] else {
                        return Err(EmitError::UnsupportedType);
                    };
                    let shape = layouts[index].root();
                    let ordinals: Vec<usize> = match instruction.operation() {
                        Operation::Pure {
                            operation: PureOperation::ConstructRecord { field_ordinals, .. },
                            ..
                        } => field_ordinals.iter().map(|v| *v as usize).collect(),
                        _ => (0..arguments.len()).collect(),
                    };
                    if shape.definition().is_some() {
                        fill_memory(&mut ir, &format!("%v{id}"), "0", shape);
                    }
                    for (ordinal, (field, argument)) in ordinals.iter().zip(arguments).enumerate() {
                        let member = if shape.length().is_some() {
                            shape.element().ok_or(EmitError::UnsupportedType)?
                        } else {
                            shape
                                .fields()
                                .get(*field)
                                .ok_or(EmitError::UnsupportedType)?
                                .layout()
                        };
                        let address = format!("%construct{id}_{ordinal}");
                        if shape.length().is_some() {
                            writeln!(
                                ir,
                                "  {address} = getelementptr {}, ptr %v{id}, i64 0, i64 {field}",
                                shape.llvm_type()
                            )
                            .unwrap();
                        } else {
                            writeln!(
                                ir,
                                "  {address} = getelementptr {}, ptr %v{id}, i64 0, i32 {field}",
                                shape.llvm_type()
                            )
                            .unwrap();
                        }
                        write_memory(
                            &mut ir,
                            &format!("construct{id}_{ordinal}"),
                            &address,
                            *argument,
                            member,
                        );
                        check_ir_size(&ir)?;
                    }
                    continue;
                }
                Operation::Pure {
                    operation: PureOperation::ArrayRepeat { length },
                    arguments,
                    ..
                } => {
                    let [seed] = arguments.as_ref() else {
                        return Err(EmitError::UnsupportedOperation);
                    };
                    let NativeType::Aggregate(index) = types[&result.id()] else {
                        return Err(EmitError::UnsupportedType);
                    };
                    let shape = layouts[index].root();
                    let member = shape.element().ok_or(EmitError::UnsupportedType)?;
                    if shape.size() == 0 {
                        continue;
                    }
                    if matches!(
                        member.scalar(),
                        Some(ScalarKind::Bool | ScalarKind::Unsigned(IntegerWidth::W8))
                    ) {
                        let operand = to_memory(&mut ir, &format!("repeat{id}"), *seed, member);
                        fill_memory(&mut ir, &format!("%v{id}"), &operand, shape);
                    } else {
                        writeln!(ir,"  br label %repeat_test{id}\nrepeat_test{id}:\n  %repeat_index{id} = phi i64 [ 0, %{active_block} ], [ %repeat_next{id}, %repeat_body{id} ]\n  %repeat_more{id} = icmp ult i64 %repeat_index{id}, {length}\n  br i1 %repeat_more{id}, label %repeat_body{id}, label %repeat_done{id}\nrepeat_body{id}:\n  %repeat_ptr{id} = getelementptr {}, ptr %v{id}, i64 0, i64 %repeat_index{id}",shape.llvm_type()).unwrap();
                        write_memory(
                            &mut ir,
                            &format!("repeat{id}"),
                            &format!("%repeat_ptr{id}"),
                            *seed,
                            member,
                        );
                        writeln!(ir,"  %repeat_next{id} = add i64 %repeat_index{id}, 1\n  br label %repeat_test{id}\nrepeat_done{id}:").unwrap();
                        active_block = format!("repeat_done{id}");
                    }
                    continue;
                }
                Operation::Pure {
                    operation: PureOperation::ProjectField { field_ordinal },
                    arguments,
                    ..
                } => {
                    let [base] = arguments.as_ref() else {
                        return Err(EmitError::UnsupportedOperation);
                    };
                    let NativeType::Aggregate(index) = types[base] else {
                        return Err(EmitError::UnsupportedType);
                    };
                    let shape = layouts[index].root();
                    let member = shape
                        .fields()
                        .get(*field_ordinal as usize)
                        .ok_or(EmitError::UnsupportedType)?
                        .layout();
                    writeln!(
                        ir,
                        "  %field{id} = getelementptr {}, ptr %v{}, i64 0, i32 {field_ordinal}",
                        shape.llvm_type(),
                        base.get()
                    )
                    .unwrap();
                    read_memory(
                        &mut ir,
                        &format!("%v{id}"),
                        &format!("%field{id}"),
                        member,
                        acyclic,
                    );
                    continue;
                }
                Operation::Checked {
                    operation: CheckedOperation::ArrayUpdate,
                    arguments,
                    ..
                } => {
                    let [base, position, replacement] = arguments.as_ref() else {
                        return Err(EmitError::UnsupportedOperation);
                    };
                    let NativeType::Aggregate(index) = types[base] else {
                        return Err(EmitError::UnsupportedType);
                    };
                    if !matches!(types[&result.id()], NativeType::Checked(Some(output)) if output == index)
                    {
                        return Err(EmitError::UnsupportedType);
                    }
                    let shape = layouts[index].root();
                    let length = shape.length().ok_or(EmitError::UnsupportedType)?;
                    let member = shape.element().ok_or(EmitError::UnsupportedType)?;
                    let slot = panics.len();
                    panics.push(PanicInfo::new(
                        function.subject().clone(),
                        instruction
                            .semantic_subject()
                            .ok_or(EmitError::UnsupportedOperation)?
                            .clone(),
                        PanicPayload::Bounds,
                    ));
                    // ponytail: O(array bytes) immutable replacement baseline.
                    // Reuse requires proven last-use/liveness plus snapshot tests.
                    copy_memory(
                        &mut ir,
                        &format!("%checked{id}"),
                        &format!("%v{}", base.get()),
                        shape,
                    );
                    writeln!(ir, "  %ok{id} = icmp ult i64 %v{}, {length}\n  br i1 %ok{id}, label %update_store{id}, label %update_done{id}\nupdate_store{id}:\n  %update_ptr{id} = getelementptr {}, ptr %checked{id}, i64 0, i64 %v{}", position.get(), shape.llvm_type(), position.get()).unwrap();
                    write_memory(
                        &mut ir,
                        &format!("update{id}"),
                        &format!("%update_ptr{id}"),
                        *replacement,
                        member,
                    );
                    writeln!(ir, "  br label %update_done{id}\nupdate_done{id}:\n  %word{id} = getelementptr i8, ptr %checked{id}, i64 0\n  %tag{id} = insertvalue {{ i1, ptr, i64 }} zeroinitializer, i1 %ok{id}, 0\n  %value{id} = insertvalue {{ i1, ptr, i64 }} %tag{id}, ptr %word{id}, 1\n  %v{id} = insertvalue {{ i1, ptr, i64 }} %value{id}, i64 {slot}, 2").unwrap();
                    active_block = format!("update_done{id}");
                    continue;
                }
                Operation::Checked {
                    operation: CheckedOperation::Bounds,
                    arguments,
                    ..
                } => {
                    let [base, index] = arguments.as_ref() else {
                        return Err(EmitError::UnsupportedOperation);
                    };
                    let NativeType::Aggregate(shape_index) = types[base] else {
                        return Err(EmitError::UnsupportedType);
                    };
                    let shape = layouts[shape_index].root();
                    let length = shape.length().ok_or(EmitError::UnsupportedType)?;
                    let member = shape.element().ok_or(EmitError::UnsupportedType)?;
                    let slot = panics.len();
                    panics.push(PanicInfo::new(
                        function.subject().clone(),
                        instruction
                            .semantic_subject()
                            .ok_or(EmitError::UnsupportedOperation)?
                            .clone(),
                        PanicPayload::Bounds,
                    ));
                    writeln!(ir, "  %ok{id} = icmp ult i64 %v{}, {length}", index.get()).unwrap();
                    if length == 0 {
                        if matches!(types[&result.id()], NativeType::Checked(Some(_))) {
                            if acyclic {
                                writeln!(ir, "  %word{id} = freeze ptr null").unwrap();
                            } else {
                                fill_memory(&mut ir, &format!("%checked{id}"), "0", member);
                                writeln!(
                                    ir,
                                    "  %word{id} = getelementptr i8, ptr %checked{id}, i64 0"
                                )
                                .unwrap();
                            }
                        } else {
                            writeln!(ir, "  %word{id} = add i64 0, 0").unwrap();
                        }
                    } else {
                        writeln!(ir,"  %safe_index{id} = select i1 %ok{id}, i64 %v{}, i64 0\n  %index_ptr{id} = getelementptr {}, ptr %v{}, i64 0, i64 %safe_index{id}",index.get(),shape.llvm_type(),base.get()).unwrap();
                        if member.scalar().is_none() && !acyclic {
                            copy_memory(
                                &mut ir,
                                &format!("%checked{id}"),
                                &format!("%index_ptr{id}"),
                                member,
                            );
                            writeln!(
                                ir,
                                "  %word{id} = getelementptr i8, ptr %checked{id}, i64 0"
                            )
                            .unwrap();
                        } else {
                            read_memory(
                                &mut ir,
                                &format!("%word{id}"),
                                &format!("%index_ptr{id}"),
                                member,
                                true,
                            );
                        }
                    }
                    let checked = types[&result.id()].llvm(&layouts);
                    let value = match types[&result.id()] {
                        NativeType::Checked(Some(_)) => "ptr",
                        _ => "i64",
                    };
                    writeln!(ir,"  %tag{id} = insertvalue {checked} zeroinitializer, i1 %ok{id}, 0\n  %value{id} = insertvalue {checked} %tag{id}, {value} %word{id}, 1\n  %v{id} = insertvalue {checked} %value{id}, i64 {slot}, 2").unwrap();
                    continue;
                }
                Operation::Checked {
                    operation: CheckedOperation::Binary(operator),
                    arguments,
                    ..
                } => {
                    let [left, right] = arguments.as_ref() else {
                        return Err(EmitError::UnsupportedOperation);
                    };
                    let NativeType::Scalar(ScalarKind::Unsigned(width)) = types[left] else {
                        return Err(EmitError::UnsupportedType);
                    };
                    let payload = match operator {
                        BinaryOperator::Add
                        | BinaryOperator::Subtract
                        | BinaryOperator::Multiply => PanicPayload::Overflow,
                        BinaryOperator::Divide | BinaryOperator::Remainder => {
                            PanicPayload::DivideByZero
                        }
                        BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight => {
                            PanicPayload::InvalidShift
                        }
                        _ => return Err(EmitError::UnsupportedOperation),
                    };
                    let slot = panics.len();
                    panics.push(PanicInfo::new(
                        function.subject().clone(),
                        instruction
                            .semantic_subject()
                            .ok_or(EmitError::UnsupportedOperation)?
                            .clone(),
                        payload,
                    ));
                    checked_binary(
                        &mut ir,
                        id,
                        *operator,
                        [*left, *right],
                        width,
                        slot,
                        declarations,
                    )?;
                    continue;
                }
                Operation::Pure {
                    operation: PureOperation::Next,
                    arguments,
                    ..
                } => {
                    let [number] = arguments.as_ref() else {
                        return Err(EmitError::UnsupportedOperation);
                    };
                    if !matches!(types[number], NativeType::Scalar(_)) {
                        return Err(EmitError::UnsupportedOperation);
                    }
                    writeln!(ir, "  %v{id} = add i64 %v{}, 1", number.get()).unwrap();
                    continue;
                }
                Operation::Pure {
                    operation: PureOperation::Binary(operator),
                    arguments,
                    ..
                } => {
                    let [left, right] = arguments.as_ref() else {
                        return Err(EmitError::UnsupportedOperation);
                    };
                    if !matches!(types[left], NativeType::Scalar(_))
                        || !matches!(types[right], NativeType::Scalar(_))
                    {
                        return Err(EmitError::UnsupportedOperation);
                    }
                    let predicate = match operator {
                        BinaryOperator::Equal => "eq",
                        BinaryOperator::NotEqual => "ne",
                        BinaryOperator::Less => "ult",
                        BinaryOperator::LessEqual => "ule",
                        BinaryOperator::Greater => "ugt",
                        BinaryOperator::GreaterEqual => "uge",
                        _ => return Err(EmitError::UnsupportedOperation),
                    };
                    writeln!(ir, "  %cmp{id} = icmp {predicate} i64 %v{}, %v{}\n  %v{id} = zext i1 %cmp{id} to i64", left.get(), right.get()).unwrap();
                    continue;
                }
                Operation::Copy { value }
                    if matches!(
                        types[&result.id()],
                        NativeType::Checked(_) | NativeType::Aggregate(_)
                    ) =>
                {
                    match types[&result.id()] {
                        NativeType::Aggregate(index) => {
                            if acyclic {
                                writeln!(
                                    ir,
                                    "  %v{id} = getelementptr i8, ptr %v{}, i64 0",
                                    value.get()
                                )
                                .unwrap();
                            } else {
                                copy_memory(
                                    &mut ir,
                                    &format!("%v{id}"),
                                    &format!("%v{}", value.get()),
                                    layouts[index].root(),
                                );
                            }
                            continue;
                        }
                        NativeType::Checked(Some(index)) if !acyclic => {
                            let ty = types[&result.id()].llvm(&layouts);
                            writeln!(
                                ir,
                                "  %copy_payload{id} = extractvalue {ty} %v{}, 1",
                                value.get()
                            )
                            .unwrap();
                            copy_memory(
                                &mut ir,
                                &format!("%checked{id}"),
                                &format!("%copy_payload{id}"),
                                layouts[index].root(),
                            );
                            writeln!(
                                ir,
                                "  %v{id} = insertvalue {ty} %v{}, ptr %checked{id}, 1",
                                value.get()
                            )
                            .unwrap();
                            continue;
                        }
                        _ => {}
                    }
                    writeln!(
                        ir,
                        "  %v{id} = freeze {} %v{}",
                        types[&result.id()].llvm(&layouts),
                        value.get()
                    )
                    .unwrap();
                    continue;
                }
                _ => {}
            }
            let operand = match instruction.operation() {
                Operation::Constant(constant) => match constant {
                    Constant::Unit => "0".into(),
                    Constant::Bool(value) => u64::from(*value).to_string(),
                    Constant::Unsigned { value, .. } | Constant::Usize { value, .. } => {
                        u64::try_from(*value)
                            .map_err(|_| EmitError::UnsupportedType)?
                            .to_string()
                    }
                    _ => return Err(EmitError::UnsupportedType),
                },
                Operation::Copy { value } => format!("%v{}", value.get()),
                _ => return Err(EmitError::UnsupportedOperation),
            };
            writeln!(ir, "  %v{} = add i64 0, {operand}", result.id().get()).unwrap();
        }
        match block.terminator() {
            Terminator::PanicWithInout { empty, .. } if !empty.is_empty() => {
                return Err(EmitError::UnsupportedType);
            }
            Terminator::Return(value)
            | Terminator::ReturnWithInout { result: value, .. }
            | Terminator::Panic(value)
            | Terminator::PanicWithInout { info: value, .. } => {
                let panic = matches!(
                    block.terminator(),
                    Terminator::Panic(_) | Terminator::PanicWithInout { .. }
                );
                if let Some(output) = &output {
                    if !panic {
                        write_output(&mut ir, 0, *value, output, &layouts)?;
                    }
                    if let Terminator::ReturnWithInout { inout, .. }
                    | Terminator::PanicWithInout { inout, .. } = block.terminator()
                    {
                        for (ordinal, value) in inout.iter().enumerate() {
                            write_output(&mut ir, ordinal + 1, *value, output, &layouts)?;
                        }
                    }
                }
                writeln!(ir, "  store i64 {}, ptr %out, align 8", u8::from(panic)).unwrap();
                if panic || external {
                    writeln!(ir, "  store i64 %v{}, ptr %out_value, align 8", value.get()).unwrap();
                }
                ir.push_str("  ret void\n");
            }
            Terminator::Jump(edge) => {
                writeln!(ir, "  br label %e{}", edge.id().get()).unwrap();
            }
            Terminator::Branch {
                condition,
                then_edge,
                else_edge,
            } => {
                writeln!(ir, "  %condition{} = icmp eq i64 %v{}, 1\n  br i1 %condition{}, label %e{}, label %e{}", block.id().get(), condition.get(), block.id().get(), then_edge.id().get(), else_edge.id().get()).unwrap();
            }
            Terminator::CheckedSwitch {
                outcome,
                success,
                panic,
            } => {
                writeln!(ir, "  %checked_condition{} = extractvalue {} %v{}, 0\n  br i1 %checked_condition{}, label %e{}, label %e{}", block.id().get(), types[outcome].llvm(&layouts), outcome.get(), block.id().get(), success.id().get(), panic.id().get()).unwrap();
            }
            _ => return Err(EmitError::UnsupportedControlFlow),
        }
    }
    // A distinct trampoline per SSA edge preserves incoming values even when
    // two edges have the same predecessor and target. LLVM may fold them later.
    for block in blocks {
        for edge in edges(block.terminator())?.into_iter().flatten() {
            check_ir_size(&ir)?;
            writeln!(ir, "e{}:", edge.id().get()).unwrap();
            for (ordinal, argument) in edge.arguments().iter().enumerate() {
                let projection = match argument {
                    EdgeArgument::Value(_) => None,
                    EdgeArgument::CheckedSuccessAt { outcome, index }
                        if matches!(types[outcome], NativeType::Call) =>
                    {
                        Some((outcome, *index as usize + 2))
                    }
                    EdgeArgument::CheckedPanicAt { outcome, index }
                        if matches!(types[outcome], NativeType::Call) =>
                    {
                        Some((outcome, if *index == 0 { 1 } else { *index as usize + 2 }))
                    }
                    EdgeArgument::CheckedSuccess(outcome)
                    | EdgeArgument::CheckedSuccessAt { outcome, index: 0 } => Some((outcome, 1)),
                    EdgeArgument::CheckedPanic(outcome)
                    | EdgeArgument::CheckedPanicAt { outcome, index: 0 } => Some((outcome, 2)),
                    _ => return Err(EmitError::UnsupportedControlFlow),
                };
                if let Some((outcome, field)) = projection {
                    if matches!(types[outcome], NativeType::Call) {
                        read_call_output(
                            &mut ir,
                            &format!("edge{}_arg{ordinal}", edge.id().get()),
                            &format!("%e{}_arg{ordinal}", edge.id().get()),
                            &format!("%call{}", outcome.get()),
                            field,
                            &calls[outcome],
                            &layouts,
                            true,
                        )?;
                    } else {
                        writeln!(
                            ir,
                            "  %e{}_arg{ordinal} = extractvalue {} %v{}, {field}",
                            edge.id().get(),
                            types[outcome].llvm(&layouts),
                            outcome.get()
                        )
                        .unwrap();
                    }
                }
            }
            if !acyclic {
                // Parallel transport: snapshot ALL sources before overwriting
                // ANY parameter buffer, including when roots cross on backedges.
                for (ordinal, parameter) in
                    block_map[&edge.target()].parameters().iter().enumerate()
                {
                    let argument = edge
                        .arguments()
                        .get(ordinal)
                        .ok_or(EmitError::UnsupportedControlFlow)?;
                    let operand = edge_value(edge, ordinal, argument)?;
                    match types[&parameter.id()] {
                        NativeType::Aggregate(index) => copy_memory(
                            &mut ir,
                            &format!("%edge_buf{}_{ordinal}", edge.id().get()),
                            &operand,
                            layouts[index].root(),
                        ),
                        NativeType::Checked(Some(index)) => {
                            writeln!(
                                ir,
                                "  %edge_payload{}_{ordinal} = extractvalue {} {operand}, 1",
                                edge.id().get(),
                                types[&parameter.id()].llvm(&layouts)
                            )
                            .unwrap();
                            copy_memory(
                                &mut ir,
                                &format!("%edge_buf{}_{ordinal}", edge.id().get()),
                                &format!("%edge_payload{}_{ordinal}", edge.id().get()),
                                layouts[index].root(),
                            );
                        }
                        _ => {}
                    }
                }
                for (ordinal, parameter) in
                    block_map[&edge.target()].parameters().iter().enumerate()
                {
                    match types[&parameter.id()] {
                        NativeType::Aggregate(index) => copy_memory(
                            &mut ir,
                            &format!("%v{}", parameter.id().get()),
                            &format!("%edge_buf{}_{ordinal}", edge.id().get()),
                            layouts[index].root(),
                        ),
                        NativeType::Checked(Some(index)) => {
                            copy_memory(
                                &mut ir,
                                &format!("%checked{}", parameter.id().get()),
                                &format!("%edge_buf{}_{ordinal}", edge.id().get()),
                                layouts[index].root(),
                            );
                            // Its incoming phi uses this rebound small metadata,
                            // not a pointer to a source slot that may be overwritten.
                            let operand = edge_value(edge, ordinal, &edge.arguments()[ordinal])?;
                            writeln!(ir,"  %edge_checked{}_{ordinal} = insertvalue {} {operand}, ptr %checked{}, 1",edge.id().get(),types[&parameter.id()].llvm(&layouts),parameter.id().get()).unwrap();
                        }
                        _ => {}
                    }
                }
            }
            writeln!(ir, "  br label %b{}", edge.target().get()).unwrap();
        }
    }
    ir.push_str("}\n");
    check_ir_size(&ir)?;
    Ok((ir, spill_bytes, !layouts.is_empty()))
}

fn write_output(
    ir: &mut String,
    ordinal: usize,
    value: ValueId,
    site: &CallSite,
    layouts: &[TypeLayout<'_>],
) -> Result<(), EmitError> {
    match site
        .fields
        .get(ordinal)
        .ok_or(EmitError::UnsupportedSignature)?
    {
        NativeType::Scalar(_) => writeln!(
            ir,
            "  store i64 %v{}, ptr %out_field{ordinal}, align 8",
            value.get()
        )
        .unwrap(),
        NativeType::Aggregate(index) => copy_memory(
            ir,
            &format!("%out_data{ordinal}"),
            &format!("%v{}", value.get()),
            layouts[*index].root(),
        ),
        _ => return Err(EmitError::UnsupportedType),
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn read_call_output(
    ir: &mut String,
    suffix: &str,
    result: &str,
    output: &str,
    field: usize,
    site: &CallSite,
    layouts: &[TypeLayout<'_>],
    view: bool,
) -> Result<(), EmitError> {
    let ty = if field == 1 {
        NativeType::Panic
    } else {
        *site
            .fields
            .get(
                field
                    .checked_sub(2)
                    .ok_or(EmitError::UnsupportedControlFlow)?,
            )
            .ok_or(EmitError::UnsupportedControlFlow)?
    };
    writeln!(
        ir,
        "  %{suffix}_ptr = getelementptr {}, ptr {output}, i64 0, i32 {field}",
        site.llvm(layouts)
    )
    .unwrap();
    match ty {
        NativeType::Scalar(_) | NativeType::Panic => {
            writeln!(ir, "  {result} = load i64, ptr %{suffix}_ptr, align 8").unwrap()
        }
        NativeType::Aggregate(index) if !view => {
            writeln!(
                ir,
                "  %{suffix}_source = load ptr, ptr %{suffix}_ptr, align 8"
            )
            .unwrap();
            copy_memory(
                ir,
                result,
                &format!("%{suffix}_source"),
                layouts[index].root(),
            );
        }
        NativeType::Aggregate(_) => {
            writeln!(ir, "  {result} = load ptr, ptr %{suffix}_ptr, align 8").unwrap()
        }
        _ => return Err(EmitError::UnsupportedType),
    }
    Ok(())
}

fn to_memory(
    ir: &mut String,
    suffix: &str,
    argument: ValueId,
    shape: &crate::layout::MemoryLayout,
) -> String {
    match shape.scalar() {
        Some(ScalarKind::Unit) => "zeroinitializer".into(),
        Some(ScalarKind::Bool | ScalarKind::Unsigned(IntegerWidth::W8 | IntegerWidth::W32)) => {
            writeln!(
                ir,
                "  %narrow_{suffix} = trunc i64 %v{} to {}",
                argument.get(),
                shape.llvm_type()
            )
            .unwrap();
            format!("%narrow_{suffix}")
        }
        _ => format!("%v{}", argument.get()),
    }
}
fn memory_value(ir: &mut String, result: &str, operand: &str, shape: &crate::layout::MemoryLayout) {
    match shape.scalar() {
        Some(ScalarKind::Unit) => writeln!(ir, "  {result} = add i64 0, 0"),
        Some(ScalarKind::Bool | ScalarKind::Unsigned(IntegerWidth::W8 | IntegerWidth::W32)) => {
            writeln!(
                ir,
                "  {result} = zext {} {operand} to i64",
                shape.llvm_type()
            )
        }
        _ => writeln!(ir, "  {result} = freeze {} {operand}", shape.llvm_type()),
    }
    .unwrap();
}
fn copy_memory(
    ir: &mut String,
    destination: &str,
    source: &str,
    shape: &crate::layout::MemoryLayout,
) {
    if shape.size() != 0 {
        // Owned roots and edge staging keep the copied regions disjoint.
        writeln!(ir, "  call void @llvm.memcpy.inline.p0.p0.i64(ptr align {} {destination}, ptr align {} {source}, i64 {}, i1 false)", shape.alignment(), shape.alignment(), shape.size()).unwrap();
    }
}

fn fill_memory(
    ir: &mut String,
    destination: &str,
    byte: &str,
    shape: &crate::layout::MemoryLayout,
) {
    if shape.size() != 0 {
        writeln!(ir, "  call void @llvm.memset.inline.p0.i64(ptr align {} {destination}, i8 {byte}, i64 {}, i1 false)", shape.alignment(), shape.size()).unwrap();
    }
}

fn write_memory(
    ir: &mut String,
    suffix: &str,
    destination: &str,
    source: ValueId,
    shape: &crate::layout::MemoryLayout,
) {
    match shape.scalar() {
        Some(ScalarKind::Unit) => {}
        Some(_) => {
            let operand = to_memory(ir, suffix, source, shape);
            writeln!(
                ir,
                "  store {} {operand}, ptr {destination}, align {}",
                shape.llvm_type(),
                shape.alignment()
            )
            .unwrap();
        }
        None => copy_memory(ir, destination, &format!("%v{}", source.get()), shape),
    }
}

fn read_memory(
    ir: &mut String,
    result: &str,
    address: &str,
    shape: &crate::layout::MemoryLayout,
    view: bool,
) {
    match shape.scalar() {
        Some(ScalarKind::Unit) => memory_value(ir, result, "0", shape),
        Some(_) => {
            let loaded = format!("%loaded_{}", result.trim_start_matches('%'));
            writeln!(
                ir,
                "  {loaded} = load {}, ptr {address}, align {}",
                shape.llvm_type(),
                shape.alignment()
            )
            .unwrap();
            memory_value(ir, result, &loaded, shape);
        }
        None if view => {
            writeln!(ir, "  {result} = getelementptr i8, ptr {address}, i64 0").unwrap();
        }
        None => copy_memory(ir, result, address, shape),
    }
}

fn edge_value(edge: &Edge, ordinal: usize, argument: &EdgeArgument) -> Result<String, EmitError> {
    Ok(match argument {
        EdgeArgument::Value(value) => format!("%v{}", value.get()),
        EdgeArgument::CheckedSuccess(_)
        | EdgeArgument::CheckedPanic(_)
        | EdgeArgument::CheckedSuccessAt { .. }
        | EdgeArgument::CheckedPanicAt { .. } => {
            format!("%e{}_arg{ordinal}", edge.id().get())
        }
    })
}

fn checked_binary(
    ir: &mut String,
    id: u32,
    operator: BinaryOperator,
    [left, right]: [ValueId; 2],
    width: IntegerWidth,
    slot: usize,
    declarations: &mut BTreeSet<(u16, &'static str)>,
) -> Result<(), EmitError> {
    let bits = width.bits();
    let bound = maximum(width).map_err(|_| EmitError::UnsupportedType)?;
    let left = left.get();
    let right = right.get();
    match operator {
        BinaryOperator::Add | BinaryOperator::Subtract | BinaryOperator::Multiply => {
            let intrinsic = match operator {
                BinaryOperator::Add => "uadd",
                BinaryOperator::Subtract => "usub",
                _ => "umul",
            };
            declarations.insert((bits, intrinsic));
            let (a, b) = if bits == 64 {
                (format!("%v{left}"), format!("%v{right}"))
            } else {
                writeln!(ir, "  %left{id} = trunc i64 %v{left} to i{bits}\n  %right{id} = trunc i64 %v{right} to i{bits}").unwrap();
                (format!("%left{id}"), format!("%right{id}"))
            };
            writeln!(ir, "  %arithmetic{id} = call {{ i{bits}, i1 }} @llvm.{intrinsic}.with.overflow.i{bits}(i{bits} {a}, i{bits} {b})\n  %raw{id} = extractvalue {{ i{bits}, i1 }} %arithmetic{id}, 0\n  %bad_arithmetic{id} = extractvalue {{ i{bits}, i1 }} %arithmetic{id}, 1\n  %ok{id} = xor i1 %bad_arithmetic{id}, true").unwrap();
            if bits == 64 {
                writeln!(ir, "  %word{id} = add i64 0, %raw{id}").unwrap();
            } else {
                writeln!(ir, "  %word{id} = zext i{bits} %raw{id} to i64").unwrap();
            }
        }
        BinaryOperator::Divide | BinaryOperator::Remainder => {
            let opcode = if operator == BinaryOperator::Divide {
                "udiv"
            } else {
                "urem"
            };
            // The actual executed operand is safe even on the failure path.
            writeln!(ir, "  %ok{id} = icmp ne i64 %v{right}, 0\n  %denominator{id} = select i1 %ok{id}, i64 %v{right}, i64 1\n  %word{id} = {opcode} i64 %v{left}, %denominator{id}").unwrap();
        }
        BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight => {
            let opcode = if operator == BinaryOperator::ShiftLeft {
                "shl"
            } else {
                "lshr"
            };
            writeln!(ir, "  %ok{id} = icmp ult i64 %v{right}, {bits}\n  %count{id} = select i1 %ok{id}, i64 %v{right}, i64 0\n  %shift{id} = {opcode} i64 %v{left}, %count{id}\n  %word{id} = and i64 %shift{id}, {bound}").unwrap();
        }
        _ => return Err(EmitError::UnsupportedOperation),
    }
    writeln!(ir, "  %tag{id} = insertvalue {{ i1, i64, i64 }} zeroinitializer, i1 %ok{id}, 0\n  %value{id} = insertvalue {{ i1, i64, i64 }} %tag{id}, i64 %word{id}, 1\n  %v{id} = insertvalue {{ i1, i64, i64 }} %value{id}, i64 {slot}, 2").unwrap();
    Ok(())
}

fn edges(terminator: &Terminator) -> Result<[Option<&Edge>; 2], EmitError> {
    Ok(match terminator {
        Terminator::Return(_)
        | Terminator::Panic(_)
        | Terminator::ReturnWithInout { .. }
        | Terminator::PanicWithInout { .. } => [None, None],
        Terminator::Jump(edge) => [Some(edge), None],
        Terminator::Branch {
            then_edge,
            else_edge,
            ..
        } => [Some(then_edge), Some(else_edge)],
        Terminator::CheckedSwitch { success, panic, .. } => [Some(success), Some(panic)],
        _ => return Err(EmitError::UnsupportedControlFlow),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anvl_runtime::{ParameterMode, TargetPointerWidth};
    use anvl_semantic::DigestDescriptor;
    use anvl_ssa::{
        Block, EdgeId, Function, FunctionSignature, Instruction, ResultDef, SsaLimits, SsaType,
        ValueId, link_program, verify,
    };
    use anvl_type::{CanonicalType, PrimitiveType};

    // Isolate emitter limits from the stricter source/SSA admission limits.
    // This private test seam cannot admit production source or execute native code.
    fn limit_input(signature: FunctionSignature, blocks: Vec<Block>) -> NativeInput {
        let subject =
            DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"0".repeat(64))
                .unwrap();
        let function = Function::new(subject.clone(), signature, []).blocks(blocks);
        let verified = verify(
            function,
            SsaLimits::new(
                1024,
                20_000,
                10_000,
                20_000,
                2048,
                20_000,
                40_000,
                100_000_000,
                1,
                1,
            )
            .unwrap(),
        )
        .unwrap();
        NativeInput {
            program: link_program(subject, TargetPointerWidth::W64, None, [verified]).unwrap(),
        }
    }

    fn word() -> SsaType {
        SsaType::Language(CanonicalType::Primitive(PrimitiveType::U64))
    }

    #[test]
    fn ir_byte_limit_accepts_exactly_one_mib_and_rejects_one_extra_byte() {
        assert_eq!(check_ir_size(&"x".repeat(1_048_576)), Ok(()));
        assert_eq!(check_ir_size(&"x".repeat(1_048_577)), Err(EmitError::Limit));
    }
    fn word_def(id: u32) -> ResultDef {
        ResultDef::new(ValueId::new(id), word(), Ownership::Copy)
    }
    fn constant(id: u32) -> Instruction {
        Instruction::new(
            [word_def(id)],
            Operation::Constant(Constant::Unsigned {
                width: 64,
                value: 7,
            }),
            None,
            None,
        )
    }

    #[test]
    fn block_limit_accepts_512_and_rejects_513_verified_blocks() {
        for count in [512, 513] {
            let blocks = (0..count)
                .map(|id| {
                    Block::new(
                        BlockId::new(id),
                        [],
                        if id == 0 { vec![constant(0)] } else { vec![] },
                        if id + 1 == count {
                            Terminator::Return(ValueId::new(0))
                        } else {
                            Terminator::Jump(Edge::new(EdgeId::new(id), BlockId::new(id + 1), []))
                        },
                    )
                })
                .collect();
            let input = limit_input(FunctionSignature::new([], word()), blocks);
            if count == 512 {
                assert!(lower_scalar(&input).is_ok());
            } else {
                assert_eq!(lower_scalar(&input).unwrap_err(), EmitError::Limit);
            }
        }
    }

    #[test]
    fn instruction_limit_accepts_4096_and_rejects_4097() {
        for count in [4096, 4097] {
            let input = limit_input(
                FunctionSignature::new([], word()),
                vec![Block::new(
                    BlockId::new(0),
                    [],
                    (0..count).map(constant),
                    Terminator::Return(ValueId::new(count - 1)),
                )],
            );
            if count == 4096 {
                assert!(lower_scalar(&input).is_ok());
            } else {
                assert_eq!(lower_scalar(&input).unwrap_err(), EmitError::Limit);
            }
        }
    }

    #[test]
    fn definition_limit_is_independent_of_instruction_and_edge_argument_limits() {
        for count in [8192, 8193] {
            let input = limit_input(
                FunctionSignature::new([], word()),
                vec![
                    Block::new(
                        BlockId::new(0),
                        [],
                        [constant(0)],
                        Terminator::Jump(Edge::new(
                            EdgeId::new(0),
                            BlockId::new(1),
                            (1..count).map(|_| EdgeArgument::Value(ValueId::new(0))),
                        )),
                    ),
                    Block::new(
                        BlockId::new(1),
                        (1..count).map(word_def),
                        [],
                        Terminator::Return(ValueId::new(1)),
                    ),
                ],
            );
            if count == 8192 {
                assert!(lower_scalar(&input).is_ok());
            } else {
                assert_eq!(lower_scalar(&input).unwrap_err(), EmitError::Limit);
            }
        }
    }

    #[test]
    fn edge_argument_limit_accepts_8192_and_rejects_8193_with_fewer_definitions() {
        for extra in [false, true] {
            let boolean = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
            let edge = |id| {
                Edge::new(
                    EdgeId::new(id),
                    BlockId::new(1),
                    (0..4096).map(|_| EdgeArgument::Value(ValueId::new(1))),
                )
            };
            let mut blocks = vec![
                Block::new(
                    BlockId::new(0),
                    [ResultDef::new(
                        ValueId::new(0),
                        boolean.clone(),
                        Ownership::Copy,
                    )],
                    [constant(1)],
                    Terminator::Branch {
                        condition: ValueId::new(0),
                        then_edge: edge(0),
                        else_edge: edge(1),
                    },
                ),
                Block::new(
                    BlockId::new(1),
                    (2..4098).map(word_def),
                    [],
                    if extra {
                        Terminator::Jump(Edge::new(
                            EdgeId::new(2),
                            BlockId::new(2),
                            [EdgeArgument::Value(ValueId::new(2))],
                        ))
                    } else {
                        Terminator::Return(ValueId::new(2))
                    },
                ),
            ];
            if extra {
                blocks.push(Block::new(
                    BlockId::new(2),
                    [word_def(4098)],
                    [],
                    Terminator::Return(ValueId::new(4098)),
                ));
            }
            let signature = FunctionSignature::new([boolean], word())
                .with_parameter_metadata([ParameterMode::Read], [Ownership::Copy]);
            let input = limit_input(signature, blocks);
            if extra {
                assert_eq!(lower_scalar(&input).unwrap_err(), EmitError::Limit);
            } else {
                assert!(lower_scalar(&input).is_ok());
            }
        }
    }

    #[test]
    fn distinct_edges_from_same_predecessor_to_same_target_keep_exact_values() {
        // Synthetic structurally verified SSA tests the internal emitter seam,
        // not source-context admission. Only this crate's test module can make
        // the private NativeInput directly; production still requires admit().
        let subject =
            DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"0".repeat(64))
                .unwrap();
        let word = SsaType::Language(CanonicalType::Primitive(PrimitiveType::U64));
        let boolean = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
        let def = |index, ty| ResultDef::new(ValueId::new(index), ty, Ownership::Copy);
        let signature =
            FunctionSignature::new([word.clone(), word.clone(), boolean.clone()], word.clone())
                .with_parameter_metadata([ParameterMode::Read; 3], [Ownership::Copy; 3]);
        let edge = |index, value| {
            Edge::new(
                EdgeId::new(index),
                BlockId::new(1),
                [EdgeArgument::Value(ValueId::new(value))],
            )
        };
        let function = Function::new(subject.clone(), signature, []).blocks([
            Block::new(
                BlockId::new(0),
                [def(0, word.clone()), def(1, word.clone()), def(2, boolean)],
                [],
                Terminator::Branch {
                    condition: ValueId::new(2),
                    then_edge: edge(0, 0),
                    else_edge: edge(1, 1),
                },
            ),
            Block::new(
                BlockId::new(1),
                [def(3, word)],
                [],
                Terminator::Return(ValueId::new(3)),
            ),
        ]);
        let verified = verify(
            function,
            SsaLimits::new(8, 8, 8, 8, 8, 8, 16, 100, 8, 8).unwrap(),
        )
        .unwrap();
        let input = NativeInput {
            program: link_program(subject, TargetPointerWidth::W64, None, [verified]).unwrap(),
        };
        let artifact = lower_scalar(&input).unwrap();
        assert!(
            artifact
                .ir()
                .contains("%v3 = phi i64 [ %v0, %e0 ], [ %v1, %e1 ]")
        );
        assert!(
            artifact
                .ir()
                .contains("br i1 %condition0, label %e0, label %e1")
        );
        assert!(
            artifact
                .ir()
                .contains("e0:\n  br label %b1\ne1:\n  br label %b1")
        );
    }
}
