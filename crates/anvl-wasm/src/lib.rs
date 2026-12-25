#![forbid(unsafe_code)]

mod component;
mod component_admission;
mod component_core;
mod restricted_admission;
mod signed;
pub use component::{ComponentArtifact, emit_component};
pub use component_admission::{ComponentResources, admit_component, admit_signed_component};
pub use component_core::{
    COMPONENT_CORE_EXPORT, COMPONENT_CORE_MEMORY, TRACE_CAPABILITY, TRACE_OPERATION,
    emit_component_core,
};
pub use restricted_admission::{RestrictedCoreResources, admit_restricted_host_core};

use anvl_runtime::{
    BinaryOperator, HostEvent, IntegerWidth, Outcome, PanicInfo, PanicPayload, RuntimeValue,
    SemanticObservation, TargetPointerWidth,
};
use anvl_ssa::{
    CheckedOperation, Constant, Edge, EdgeArgument, Operation, Ownership, PureOperation, SsaType,
    Terminator, ValueId, VerifiedProgram,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};
use std::collections::BTreeMap;
use wasm_encoder::{
    BlockType, CodeSection, ExportKind, ExportSection, Function, FunctionSection, Instruction as W,
    Module, TypeSection, ValType,
};

pub const OBSERVATION_ENCODING: &str = "anvl-private-wasm-observation/1";
pub const EXPORT: &str = "anvl_observe_v1";
pub const MAX_MODULE_BYTES: usize = 1_048_576;
type Result<T> = std::result::Result<T, String>;

/// Validated compiler output, not an execution permit or a stable ABI.
pub struct Artifact {
    bytes: Vec<u8>,
    bool_result: bool,
    signed_profile: bool,
    panics: Vec<PanicInfo>,
    inout_types: Vec<SsaType>,
    inout_offset: u32,
    trace_import: bool,
    inout_memory_end: u32,
}

impl Artifact {
    /// This Core returns a full-width value and writes its status at memory[0..8].
    pub fn signed_profile(&self) -> bool {
        self.signed_profile
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn panic_sites(&self) -> &[PanicInfo] {
        &self.panics
    }
    pub fn inout_offset(&self) -> u32 {
        self.inout_offset
    }
    pub fn inout_count(&self) -> usize {
        self.inout_types.len()
    }
    pub fn requires_trace(&self) -> bool {
        self.trace_import
    }

    pub fn decode(&self, encoded: i64) -> Result<SemanticObservation> {
        self.decode_with_inout(encoded, &[])
    }

    /// Decode the compiler-private outcome and ordered inout slots. The caller
    /// must obtain these from the same completed invocation; this is not admission.
    pub fn decode_with_inout(&self, encoded: i64, updates: &[i64]) -> Result<SemanticObservation> {
        if self.trace_import {
            return Err("host-capable artifact requires an explicit collected trace".into());
        }
        self.decode_observation(encoded, updates, &[])
    }

    /// Include the host-owned trace from this same invocation, never a guest's
    /// claimed transcript. Permission/resource enforcement is the host's job.
    pub fn decode_observation(
        &self,
        encoded: i64,
        updates: &[i64],
        host: &[HostEvent],
    ) -> Result<SemanticObservation> {
        if self.signed_profile {
            return Err("signed component Core requires a separate status word".into());
        }
        if (!self.trace_import && !host.is_empty()) || host.len() > 128 {
            return Err("unexpected or oversized host trace".into());
        }
        for (ordinal, event) in host.iter().enumerate() {
            let request = event.request();
            if request.ordinal() != ordinal as u64
                || request.capability() != TRACE_CAPABILITY
                || request.operation() != TRACE_OPERATION
                || request.arguments().len() != 1
                || !matches!(event.response(), RuntimeValue::Unsigned { width: IntegerWidth::W8, value } if *value <= 255)
                || request.arguments()[0] != *event.response()
            {
                return Err("invalid echo trace".into());
            }
        }
        if updates.len() != self.inout_types.len() {
            return Err("wrong inout observation arity".into());
        }
        let updates = updates
            .iter()
            .zip(&self.inout_types)
            .map(|(value, ty)| {
                if u8_type(ty) && (0..=255).contains(value) {
                    Ok(RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: *value as u128,
                    })
                } else if !u8_type(ty) && (0..=1).contains(value) {
                    Ok(RuntimeValue::Bool(*value == 1))
                } else {
                    Err("invalid inout scalar".to_owned())
                }
            })
            .collect::<Result<Vec<_>>>()?;
        let outcome = if (0..=255).contains(&encoded) {
            if self.bool_result {
                if encoded > 1 {
                    return Err("invalid bool observation".into());
                }
                Outcome::Return(RuntimeValue::Bool(encoded == 1))
            } else {
                Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: encoded as u128,
                })
            }
        } else {
            let site = (encoded as u64 >> 32)
                .checked_sub(1)
                .ok_or("invalid panic site")?;
            let info = self.panics.get(site as usize).ok_or("unknown panic site")?;
            if encoded != panic_word(site as usize, info.payload()) {
                return Err("invalid panic payload".into());
            }
            Outcome::Panic(info.clone())
        };
        Ok(SemanticObservation::new(
            true,
            Some(outcome),
            None,
            None,
            host.iter().cloned(),
            [],
            updates,
        ))
    }

    /// Differential-test helper; never used to generate Wasm instructions.
    pub fn encode_observation(&self, observation: &SemanticObservation) -> Result<i64> {
        if self.signed_profile {
            return Err("signed component Core requires a separate status word".into());
        }
        let encoded = match observation.outcome() {
            Some(Outcome::Return(RuntimeValue::Bool(value))) if self.bool_result => {
                i64::from(*value)
            }
            Some(Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value,
            })) if !self.bool_result && *value <= 255 => *value as i64,
            Some(Outcome::Panic(info)) => {
                let site = self
                    .panics
                    .iter()
                    .position(|candidate| candidate == info)
                    .ok_or("unknown panic")?;
                panic_word(site, info.payload())
            }
            _ => return Err("unsupported observation".into()),
        };
        let updates = observation
            .inout_outputs()
            .iter()
            .map(|value| match value {
                RuntimeValue::Bool(value) => Ok(i64::from(*value)),
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value,
                } if *value <= 255 => Ok(*value as i64),
                _ => Err("unsupported inout observation".to_owned()),
            })
            .collect::<Result<Vec<_>>>()?;
        if self.decode_observation(encoded, &updates, observation.host_events())? != *observation {
            return Err("incomplete or effectful observation".into());
        }
        Ok(encoded)
    }
}

fn panic_word(site: usize, payload: &PanicPayload) -> i64 {
    (((site as i64) + 1) << 32)
        | if *payload == PanicPayload::Overflow {
            1
        } else {
            2
        }
}

fn scalar(ty: &SsaType) -> bool {
    matches!(
        ty,
        SsaType::Language(CanonicalType::Primitive(
            PrimitiveType::U8 | PrimitiveType::Bool
        ))
    )
}
fn u8_type(ty: &SsaType) -> bool {
    *ty == SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8))
}
fn edges(term: &Terminator) -> Result<Vec<&Edge>> {
    Ok(match term {
        Terminator::Return(_)
        | Terminator::Panic(_)
        | Terminator::ReturnWithInout { .. }
        | Terminator::PanicWithInout { .. } => vec![],
        Terminator::Jump(edge) => vec![edge],
        Terminator::Branch {
            then_edge,
            else_edge,
            ..
        } => vec![then_edge, else_edge],
        Terminator::CheckedSwitch { success, panic, .. } => vec![success, panic],
        _ => return Err("unsupported control flow".into()),
    })
}

pub fn emit(program: &VerifiedProgram) -> Result<Artifact> {
    if program.target_pointer_width() != TargetPointerWidth::W32
        || program.functions().len() != 1
        || program.runtime_nominals().is_some()
    {
        return Err("requires wasm32, one function and no runtime nominals".into());
    }
    let function = program.functions()[0].function();
    let mut panics = Vec::new();
    let body = emit_function(function, None, false, &mut panics)?;
    let bytes = module(body, &[], EXPORT);
    validate(&bytes)?;
    Ok(Artifact {
        bytes,
        bool_result: !u8_type(function.signature().result()),
        signed_profile: false,
        panics,
        inout_types: Vec::new(),
        inout_offset: 0,
        trace_import: false,
        inout_memory_end: 0,
    })
}

fn emit_function(
    function: &anvl_ssa::Function,
    calls: Option<&component_core::CallTable>,
    signed: bool,
    panics: &mut Vec<PanicInfo>,
) -> Result<Function> {
    let extended = calls.is_some();
    let accepts: fn(&SsaType) -> bool = if signed { signed::scalar } else { scalar };
    if (!extended && !function.signature().parameters().is_empty())
        || !accepts(function.signature().result())
        || function.declared_effects().iter().any(|effect| {
            *effect != Effect::Panic && !(extended && !signed && *effect == Effect::Io)
        })
    {
        return Err("unsupported signature or effect".into());
    }
    let blocks = function.blocks_ref();
    if blocks.is_empty()
        || blocks.len() > 256
        || blocks.iter().map(|b| b.instructions().len()).sum::<usize>() > 4096
    {
        return Err("block or instruction budget exceeded".into());
    }
    let mut locals = BTreeMap::new();
    let mut types = BTreeMap::new();
    let pc = function.signature().parameters().len() as u32;
    let mut next_local = pc + 1;
    for result in blocks.iter().flat_map(|b| {
        b.parameters()
            .iter()
            .chain(b.instructions().iter().flat_map(|i| i.results()))
    }) {
        let token = extended
            && !signed
            && *result.ty() == SsaType::AccessToken
            && result.ownership() == Ownership::Affine;
        // Checked outcomes on the signed path occupy two consecutive locals:
        // raw result then status. Neither value is reserved as a sentinel.
        let tuple = match result.ty() {
            SsaType::Checked(inner) if signed && accepts(inner) => Some(1),
            SsaType::CheckedCall { result, inout }
                if signed && accepts(result) && inout.is_empty() =>
            {
                Some(1)
            }
            SsaType::CheckedCall { result, inout }
                if extended && !signed && scalar(result) && inout.iter().all(scalar) =>
            {
                Some(inout.len() as u32)
            }
            _ => None,
        };
        if !token
            && (result.ownership() != Ownership::Copy
                || !(accepts(result.ty())
                    || *result.ty() == SsaType::PanicInfo
                    || matches!(result.ty(), SsaType::Checked(inner) if !signed && u8_type(inner))
                    || tuple.is_some()
                    || extended
                        && *result.ty()
                            == SsaType::Language(CanonicalType::Primitive(PrimitiveType::Unit))))
        {
            return Err("unsupported value type or ownership".into());
        }
        locals.insert(result.id(), next_local);
        next_local += 1 + tuple.unwrap_or(0);
        if next_local >= 4096 {
            return Err("local budget exceeded".into());
        }
        types.insert(result.id(), result.ty());
    }
    // Kahn's algorithm accepts backward-numbered DAG edges but rejects source loops.
    let mut incoming = vec![0usize; blocks.len()];
    for block in blocks {
        for edge in edges(block.terminator())? {
            let count = incoming
                .get_mut(edge.target().get() as usize)
                .ok_or("unknown block")?;
            *count += 1;
        }
    }
    let mut ready = incoming
        .iter()
        .enumerate()
        .filter_map(|(i, n)| (*n == 0).then_some(i))
        .collect::<Vec<_>>();
    let mut visited = 0;
    while let Some(index) = ready.pop() {
        visited += 1;
        for edge in edges(blocks[index].terminator())? {
            let target = edge.target().get() as usize;
            incoming[target] -= 1;
            if incoming[target] == 0 {
                ready.push(target);
            }
        }
    }
    if visited != blocks.len() {
        return Err("source loops are not supported".into());
    }

    let local = |value: &ValueId| {
        locals
            .get(value)
            .copied()
            .ok_or_else(|| "unknown local".to_owned())
    };
    let scratch = next_local;
    let mut body = Function::new([(1, ValType::I32), (next_local - pc, ValType::I64)]);
    if extended {
        for (index, (parameter, ty)) in blocks[0]
            .parameters()
            .iter()
            .zip(function.signature().parameters())
            .enumerate()
        {
            if signed && signed::i64_type(ty) {
                body.instruction(&W::LocalGet(index as u32))
                    .instruction(&W::LocalSet(local(&parameter.id())?));
                continue;
            }
            body.instruction(&W::LocalGet(index as u32))
                .instruction(&W::I64Const(if u8_type(ty) { 255 } else { 1 }))
                .instruction(&W::I64GtU)
                .instruction(&W::If(BlockType::Empty))
                .instruction(&W::Unreachable)
                .instruction(&W::End)
                .instruction(&W::LocalGet(index as u32))
                .instruction(&W::LocalSet(local(&parameter.id())?));
        }
    }
    // ponytail: bounded PC dispatch avoids a new CFG structurer. Revisit with M2 measurements.
    body.instruction(&W::Loop(BlockType::Empty));
    for block in blocks {
        body.instruction(&W::LocalGet(pc))
            .instruction(&W::I32Const(block.id().get() as i32))
            .instruction(&W::I32Eq)
            .instruction(&W::If(BlockType::Empty));
        for instruction in block.instructions() {
            if let Some(calls) = calls
                && component_core::emit_extended_instruction(
                    instruction,
                    calls,
                    signed,
                    &locals,
                    &types,
                    &mut body,
                )?
            {
                continue;
            }
            if instruction.results().len() != 1 {
                return Err("requires single-result instructions".into());
            }
            match instruction.operation() {
                Operation::Constant(Constant::Signed { width: 64, value }) if signed => {
                    body.instruction(&W::I64Const(
                        i64::try_from(*value).map_err(|_| "invalid i64 literal")?,
                    ));
                }
                Operation::Pure {
                    operation: PureOperation::Unary(anvl_runtime::UnaryOperator::LogicalNot),
                    arguments,
                    ..
                } if signed && arguments.len() == 1 => {
                    body.instruction(&W::LocalGet(local(&arguments[0])?))
                        .instruction(&W::I64Eqz)
                        .instruction(&W::I64ExtendI32U);
                }
                Operation::Pure {
                    operation: PureOperation::Next,
                    arguments,
                    result_type,
                } if signed && arguments.len() == 1 && signed::i64_type(result_type) => {
                    body.instruction(&W::LocalGet(local(&arguments[0])?))
                        .instruction(&W::I64Const(1))
                        .instruction(&W::I64Add);
                }
                Operation::Pure {
                    operation: PureOperation::Binary(operator),
                    arguments,
                    ..
                } if signed
                    && arguments.len() == 2
                    && arguments
                        .iter()
                        .all(|v| types.get(v).is_some_and(|t| signed::i64_type(t))) =>
                {
                    body.instruction(&W::LocalGet(local(&arguments[0])?))
                        .instruction(&W::LocalGet(local(&arguments[1])?))
                        .instruction(&signed::comparison(*operator)?)
                        .instruction(&W::I64ExtendI32U);
                }
                Operation::Checked {
                    operation,
                    arguments,
                    result_type,
                    ..
                } if signed
                    && signed::i64_type(result_type)
                    && arguments
                        .iter()
                        .all(|v| types.get(v).is_some_and(|t| signed::i64_type(t))) =>
                {
                    let subject = instruction
                        .semantic_subject()
                        .ok_or("missing panic subject")?;
                    let args = arguments.iter().map(local).collect::<Result<Vec<_>>>()?;
                    signed::checked(
                        &mut body,
                        operation,
                        &args,
                        local(&instruction.results()[0].id())?,
                        |payload| {
                            let word = panic_word(panics.len(), &payload);
                            panics.push(PanicInfo::new(
                                function.subject().clone(),
                                subject.clone(),
                                payload,
                            ));
                            word
                        },
                    )?;
                }
                Operation::Constant(Constant::Bool(value)) => {
                    body.instruction(&W::I64Const(i64::from(*value)));
                }
                Operation::Constant(Constant::Unsigned { width: 8, value }) if *value <= 255 => {
                    body.instruction(&W::I64Const(*value as i64));
                }
                Operation::Copy { value } => {
                    body.instruction(&W::LocalGet(local(value)?));
                }
                Operation::Pure {
                    operation: PureOperation::Binary(operator),
                    arguments,
                    result_type,
                } if arguments.len() == 2
                    && *result_type
                        == SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool))
                    && arguments
                        .iter()
                        .all(|v| types.get(v).is_some_and(|ty| scalar(ty)))
                    && types.get(&arguments[0]) == types.get(&arguments[1])
                    && (types.get(&arguments[0]).is_some_and(|ty| u8_type(ty))
                        || matches!(
                            operator,
                            BinaryOperator::Equal | BinaryOperator::NotEqual
                        )) =>
                {
                    let (left, right) = if matches!(
                        operator,
                        BinaryOperator::Less | BinaryOperator::GreaterEqual
                    ) {
                        (&arguments[1], &arguments[0])
                    } else {
                        (&arguments[0], &arguments[1])
                    };
                    body.instruction(&W::LocalGet(local(left)?))
                        .instruction(&W::LocalGet(local(right)?));
                    match operator {
                        BinaryOperator::Equal | BinaryOperator::NotEqual => {
                            // Equality of canonical u8/bool values: wrapping subtraction
                            // is zero exactly when equal. No new opcode admission needed.
                            body.instruction(&W::I64Sub).instruction(&W::I64Eqz);
                        }
                        BinaryOperator::Less | BinaryOperator::Greater => {
                            body.instruction(&W::I64GtU);
                        }
                        BinaryOperator::LessEqual | BinaryOperator::GreaterEqual => {
                            body.instruction(&W::I64LeU);
                        }
                        _ => return Err("unsupported pure operator".into()),
                    }
                    let inverted = *operator == BinaryOperator::NotEqual;
                    body.instruction(&W::If(BlockType::Result(ValType::I64)))
                        .instruction(&W::I64Const(i64::from(!inverted)))
                        .instruction(&W::Else)
                        .instruction(&W::I64Const(i64::from(inverted)))
                        .instruction(&W::End);
                }
                Operation::Checked {
                    operation: CheckedOperation::Binary(operator),
                    arguments,
                    result_type,
                    ..
                } if arguments.len() == 2
                    && u8_type(result_type)
                    && arguments
                        .iter()
                        .all(|v| types.get(v).is_some_and(|ty| u8_type(ty))) =>
                {
                    let payload = match operator {
                        BinaryOperator::Add
                        | BinaryOperator::Subtract
                        | BinaryOperator::Multiply => PanicPayload::Overflow,
                        BinaryOperator::Divide | BinaryOperator::Remainder => {
                            PanicPayload::DivideByZero
                        }
                        _ => return Err("unsupported checked operator".into()),
                    };
                    let word = panic_word(panics.len(), &payload);
                    panics.push(PanicInfo::new(
                        function.subject().clone(),
                        instruction
                            .semantic_subject()
                            .ok_or("missing panic subject")?
                            .clone(),
                        payload,
                    ));
                    checked_arithmetic(
                        &mut body,
                        *operator,
                        local(&arguments[0])?,
                        local(&arguments[1])?,
                        scratch,
                        word,
                    );
                }
                _ => return Err("unsupported instruction".into()),
            }
            body.instruction(&W::LocalSet(local(&instruction.results()[0].id())?));
        }
        let transfer = |edge: &Edge, body: &mut Function| -> Result<()> {
            for argument in edge.arguments() {
                let location = match argument {
                    EdgeArgument::CheckedPanic(value)
                    | EdgeArgument::CheckedPanicAt {
                        outcome: value,
                        index: 0,
                    } if signed => local(value)? + 1,
                    EdgeArgument::Value(value)
                    | EdgeArgument::CheckedSuccess(value)
                    | EdgeArgument::CheckedPanic(value) => local(value)?,
                    EdgeArgument::CheckedSuccessAt { outcome, index }
                    | EdgeArgument::CheckedPanicAt { outcome, index }
                        if extended =>
                    {
                        local(outcome)? + index
                    }
                    _ => return Err("unsupported edge argument".into()),
                };
                body.instruction(&W::LocalGet(location));
            }
            for parameter in blocks[edge.target().get() as usize]
                .parameters()
                .iter()
                .rev()
            {
                body.instruction(&W::LocalSet(local(&parameter.id())?));
            }
            body.instruction(&W::I32Const(edge.target().get() as i32))
                .instruction(&W::LocalSet(pc));
            Ok(())
        };
        match block.terminator() {
            Terminator::PanicWithInout { empty, .. } if !empty.is_empty() => {
                return Err("unsupported empty inout value".into());
            }
            Terminator::ReturnWithInout { result, inout }
            | Terminator::PanicWithInout {
                info: result,
                inout,
                ..
            } if extended => {
                let layout = &calls.ok_or("missing call layout")?[function.subject()];
                for (index, value) in inout.iter().enumerate() {
                    body.instruction(&W::I32Const((layout.offset + index as u32 * 8) as i32))
                        .instruction(&W::LocalGet(local(value)?))
                        .instruction(&W::I64Store(component_core::MEMARG));
                }
                if signed {
                    signed::exit(
                        &mut body,
                        local(result)?,
                        matches!(block.terminator(), Terminator::PanicWithInout { .. }),
                    );
                } else {
                    body.instruction(&W::LocalGet(local(result)?))
                        .instruction(&W::Return);
                }
            }
            Terminator::Return(value) | Terminator::Panic(value) => {
                if signed {
                    signed::exit(
                        &mut body,
                        local(value)?,
                        matches!(block.terminator(), Terminator::Panic(_)),
                    );
                } else {
                    body.instruction(&W::LocalGet(local(value)?))
                        .instruction(&W::Return);
                }
            }
            Terminator::Jump(edge) => {
                transfer(edge, &mut body)?;
                body.instruction(&W::Br(1));
            }
            Terminator::Branch {
                condition,
                then_edge,
                else_edge,
            } => {
                body.instruction(&W::LocalGet(local(condition)?))
                    .instruction(&W::I64Eqz)
                    .instruction(&W::If(BlockType::Empty));
                transfer(else_edge, &mut body)?;
                body.instruction(&W::Else);
                transfer(then_edge, &mut body)?;
                body.instruction(&W::End).instruction(&W::Br(1));
            }
            Terminator::CheckedSwitch {
                outcome,
                success,
                panic,
            } => {
                if signed {
                    body.instruction(&W::LocalGet(local(outcome)? + 1))
                        .instruction(&W::I64Eqz);
                } else {
                    body.instruction(&W::LocalGet(local(outcome)?))
                        .instruction(&W::I64Const(255))
                        .instruction(&W::I64LeU);
                }
                body.instruction(&W::If(BlockType::Empty));
                transfer(success, &mut body)?;
                body.instruction(&W::Else);
                transfer(panic, &mut body)?;
                body.instruction(&W::End).instruction(&W::Br(1));
            }
            _ => return Err("unsupported terminator".into()),
        }
        body.instruction(&W::End);
    }
    body.instruction(&W::Unreachable)
        .instruction(&W::End)
        .instruction(&W::Unreachable)
        .instruction(&W::End);
    Ok(body)
}

fn checked_arithmetic(
    body: &mut Function,
    operator: BinaryOperator,
    left: u32,
    right: u32,
    scratch: u32,
    panic: i64,
) {
    if matches!(operator, BinaryOperator::Divide | BinaryOperator::Remainder) {
        body.instruction(&W::LocalGet(right))
            .instruction(&W::I64Eqz)
            .instruction(&W::If(BlockType::Result(ValType::I64)))
            .instruction(&W::I64Const(panic))
            .instruction(&W::Else);
        body.instruction(&W::LocalGet(left))
            .instruction(&W::LocalGet(right))
            .instruction(&if operator == BinaryOperator::Divide {
                W::I64DivU
            } else {
                W::I64RemU
            });
        body.instruction(&W::End);
    } else {
        body.instruction(&W::LocalGet(left))
            .instruction(&W::LocalGet(right))
            .instruction(&match operator {
                BinaryOperator::Add => W::I64Add,
                BinaryOperator::Subtract => W::I64Sub,
                BinaryOperator::Multiply => W::I64Mul,
                _ => unreachable!(),
            });
        body.instruction(&W::LocalTee(scratch))
            .instruction(&W::I64Const(255))
            .instruction(&W::I64GtU)
            .instruction(&W::If(BlockType::Result(ValType::I64)))
            .instruction(&W::I64Const(panic))
            .instruction(&W::Else)
            .instruction(&W::LocalGet(scratch))
            .instruction(&W::End);
    }
}

fn module(body: Function, params: &[ValType], export: &str) -> Vec<u8> {
    let mut module = Module::new();
    let mut types = TypeSection::new();
    types.ty().function(params.iter().copied(), [ValType::I64]);
    let mut functions = FunctionSection::new();
    functions.function(0);
    let mut exports = ExportSection::new();
    exports.export(export, ExportKind::Func, 0);
    let mut code = CodeSection::new();
    code.function(&body);
    module
        .section(&types)
        .section(&functions)
        .section(&exports)
        .section(&code);
    module.finish()
}

fn precheck_core_types(
    bytes: &[u8],
    section: &wasmparser::TypeSectionReader<'_>,
    max_params: u32,
) -> Result<()> {
    let offset = section.original_position();
    let mut reader = wasmparser::BinaryReader::new(
        &bytes[offset as usize..section.range().end as usize],
        offset,
    );
    // Check tags and arities before the general decoder reserves type storage.
    for _ in 0..section.count() {
        if reader.read_u8().map_err(|error| error.to_string())? != 0x60 {
            return Err("non-Core-1 type form".into());
        }
        for limit in [max_params, 1] {
            let count = reader.read_var_u32().map_err(|error| error.to_string())?;
            if count > limit {
                return Err("Core function type arity budget exceeded".into());
            }
            if !reader
                .read_bytes(count as usize)
                .map_err(|error| error.to_string())?
                .iter()
                .all(|ty| matches!(ty, 0x7f | 0x7e))
            {
                return Err("out-of-profile Core value type".into());
            }
        }
    }
    Ok(())
}

fn precheck_core_locals(
    body: &wasmparser::FunctionBody<'_>,
    params: u32,
    limit: u32,
    error: &str,
) -> Result<()> {
    let mut count = u64::from(params);
    if count > u64::from(limit) {
        return Err(error.into());
    }
    for group in body
        .get_locals_reader()
        .map_err(|error| error.to_string())?
    {
        let (locals, _) = group.map_err(|error| error.to_string())?;
        count += u64::from(locals);
        if count > u64::from(limit) {
            return Err(error.into());
        }
    }
    Ok(())
}

/// Independent binary/type validation plus the stricter first-emitter profile.
/// This does not authorize execution, prove termination, or authenticate provenance.
pub fn validate(bytes: &[u8]) -> Result<()> {
    use wasmparser::{
        ExternalKind, Parser, Payload, ValType as P, ValidPayload, Validator, WasmFeatures,
    };
    if bytes.len() > MAX_MODULE_BYTES {
        return Err("module byte budget exceeded".into());
    }
    let mut sections = 0;
    let mut validator = Validator::new_with_features(WasmFeatures::WASM1);
    for payload in Parser::new(0).parse_all(bytes) {
        let payload = payload.map_err(|e| e.to_string())?;
        match &payload {
            Payload::Version {
                num: 1,
                encoding: wasmparser::Encoding::Module,
                ..
            }
            | Payload::End(_) => {}
            Payload::TypeSection(reader) => {
                if reader.count() != 1 {
                    return Err("requires one function type".into());
                }
                precheck_core_types(bytes, reader, 0)?;
                let ty = reader
                    .clone()
                    .into_iter_err_on_gc_types()
                    .next()
                    .ok_or("missing type")?
                    .map_err(|e| e.to_string())?;
                if !ty.params().is_empty() || ty.results() != [P::I64] {
                    return Err("invalid observation signature".into());
                }
                sections |= 1;
            }
            Payload::FunctionSection(reader) => {
                if reader.count() != 1
                    || reader
                        .clone()
                        .into_iter()
                        .next()
                        .ok_or("missing function")?
                        .map_err(|e| e.to_string())?
                        != 0
                {
                    return Err("invalid function section".into());
                }
                sections |= 2;
            }
            Payload::ExportSection(reader) => {
                if reader.count() != 1 {
                    return Err("requires one export".into());
                }
                let export = reader
                    .clone()
                    .into_iter()
                    .next()
                    .ok_or("missing export")?
                    .map_err(|e| e.to_string())?;
                if export.name != EXPORT || export.kind != ExternalKind::Func || export.index != 0 {
                    return Err("invalid export".into());
                }
                sections |= 4;
            }
            Payload::CodeSectionStart { count: 1, .. } => {
                sections |= 8;
            }
            Payload::CodeSectionEntry(body) => {
                let mut count = 0u64;
                let locals = body.get_locals_reader().map_err(|e| e.to_string())?;
                if locals.get_count() > 4096 {
                    return Err("local group budget exceeded".into());
                }
                for group in locals {
                    let (n, ty) = group.map_err(|e| e.to_string())?;
                    count += u64::from(n);
                    if count > 4096 || !matches!(ty, P::I32 | P::I64) {
                        return Err("invalid or excessive locals".into());
                    }
                }
            }
            _ => return Err("out-of-profile section".into()),
        }
        // Profile bounds precede upstream allocations. Its incremental type checker
        // also exposes stack heights; do not duplicate Wasm's polymorphic-stack rules.
        if let ValidPayload::Func(function, body) =
            validator.payload(&payload).map_err(|e| e.to_string())?
        {
            validate_function_body(function, body, false, false)?;
        }
    }
    if sections != 15 {
        return Err("incomplete module".into());
    }
    Ok(())
}

fn validate_function_body(
    function: wasmparser::FuncToValidate<wasmparser::ValidatorResources>,
    body: wasmparser::FunctionBody<'_>,
    extended: bool,
    signed: bool,
) -> Result<()> {
    use wasmparser::Operator;
    let mut function = function.into_validator(Default::default());
    function
        .read_locals(&mut body.get_binary_reader())
        .map_err(|e| e.to_string())?;
    let mut operators = body.get_operators_reader().map_err(|e| e.to_string())?;
    let mut work = 0;
    while !operators.eof() {
        work += 1;
        if work > 100_000 {
            return Err("operator budget exceeded".into());
        }
        let (operator, offset) = operators.read_with_offset().map_err(|e| e.to_string())?;
        let extension = extended
            && matches!(
                operator,
                Operator::Call { .. }
                    | Operator::I64Load { .. }
                    | Operator::I64Store { .. }
                    | Operator::I32WrapI64
                    | Operator::I64ExtendI32U
            );
        let signed_op = signed
            && matches!(
                operator,
                Operator::I64DivS
                    | Operator::I64RemS
                    | Operator::I64LtS
                    | Operator::I64GtS
                    | Operator::I64LeS
                    | Operator::I64GeS
                    | Operator::I64Ne
                    | Operator::I64Eq
                    | Operator::I32And
                    | Operator::I32Xor
            );
        if !(extension
            || signed_op
            || matches!(
                operator,
                Operator::Loop { .. }
                    | Operator::If { .. }
                    | Operator::Else
                    | Operator::End
                    | Operator::Br { .. }
                    | Operator::Return
                    | Operator::Unreachable
                    | Operator::LocalGet { .. }
                    | Operator::LocalSet { .. }
                    | Operator::LocalTee { .. }
                    | Operator::I32Const { .. }
                    | Operator::I64Const { .. }
                    | Operator::I32Eq
                    | Operator::I64Eqz
                    | Operator::I64LeU
                    | Operator::I64GtU
                    | Operator::I64Add
                    | Operator::I64Sub
                    | Operator::I64Mul
                    | Operator::I64DivU
                    | Operator::I64RemU
            ))
        {
            return Err("out-of-subset instruction".into());
        }
        // Includes the implicit function frame, even in unreachable code.
        if matches!(operator, Operator::Loop { .. } | Operator::If { .. })
            && function.control_stack_height() >= 64
        {
            return Err("control depth budget exceeded".into());
        }
        function.op(offset, &operator).map_err(|e| e.to_string())?;
        if function.operand_stack_height() > 4096 {
            return Err("operand stack budget exceeded".into());
        }
    }
    operators.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod probes {
    use super::*;

    #[test]
    #[ignore = "test-only parameterized modules for the focused V8 exhaustive comparison"]
    fn write_arithmetic_probe_modules() {
        let directory = std::path::PathBuf::from(
            std::env::var_os("ANVL_WASM_PROBES").expect("focused gate must set probe directory"),
        );
        for (name, operator) in [
            ("add", BinaryOperator::Add),
            ("subtract", BinaryOperator::Subtract),
            ("multiply", BinaryOperator::Multiply),
            ("divide", BinaryOperator::Divide),
            ("remainder", BinaryOperator::Remainder),
        ] {
            let mut body = Function::new([(1, ValType::I64)]);
            let payload = if matches!(operator, BinaryOperator::Divide | BinaryOperator::Remainder)
            {
                PanicPayload::DivideByZero
            } else {
                PanicPayload::Overflow
            };
            checked_arithmetic(&mut body, operator, 0, 1, 2, panic_word(0, &payload));
            body.instruction(&W::End);
            let bytes = module(body, &[ValType::I64, ValType::I64], "probe");
            wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
                .validate_all(&bytes)
                .unwrap();
            std::fs::write(directory.join(format!("{name}.wasm")), bytes).unwrap();
        }
        for (name, instruction) in [("raw-add", W::I64Add), ("raw-divide", W::I64DivU)] {
            let mut body = Function::new([]);
            body.instruction(&W::LocalGet(0))
                .instruction(&W::LocalGet(1))
                .instruction(&instruction)
                .instruction(&W::End);
            std::fs::write(
                directory.join(format!("{name}.wasm")),
                module(body, &[ValType::I64, ValType::I64], "probe"),
            )
            .unwrap();
        }
    }
}
