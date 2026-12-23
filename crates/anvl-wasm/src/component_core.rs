//! Compiler-private call layout. No typed Component or host admission is implied.
use super::*;
use anvl_runtime::ParameterMode;
use anvl_semantic::DigestDescriptor;
use wasm_encoder::{EntityType, ImportSection, MemArg, MemorySection, MemoryType};

pub const COMPONENT_CORE_EXPORT: &str = "anvl_component_core_v1";
pub const COMPONENT_CORE_MEMORY: &str = "anvl_component_memory_v1";
pub const TRACE_CAPABILITY: &str = "anvl:test/trace@0.1.0";
pub const TRACE_OPERATION: &str = "echo";
pub(super) const MEMARG: MemArg = MemArg {
    offset: 0,
    align: 3,
    memory_index: 0,
};

pub(super) struct CallLayout {
    pub index: u32,
    pub offset: u32,
    pub updates: u32,
}
pub(super) type CallTable = BTreeMap<DigestDescriptor, CallLayout>;

fn signature_type_name(ty: &SsaType) -> &'static str {
    match ty {
        SsaType::Language(CanonicalType::Primitive(primitive)) => primitive.as_str(),
        SsaType::Language(CanonicalType::Tuple(_)) => "tuple",
        SsaType::Language(CanonicalType::Array { .. }) => "array",
        SsaType::Language(CanonicalType::Function { .. }) => "function",
        SsaType::Language(CanonicalType::Nominal { .. }) => "nominal type",
        SsaType::Language(CanonicalType::Parameter { .. }) => "type parameter",
        _ => "internal SSA type",
    }
}

/// Emit only the semantic Core, using the shared lowering. This does not package
/// or admit a Component and must not be accepted as an old restricted artifact.
pub fn emit_component_core(program: &VerifiedProgram) -> Result<Artifact> {
    if program.target_pointer_width() != TargetPointerWidth::W32
        || program.runtime_nominals().is_some()
        || program.functions().is_empty()
        || program.functions().len() > 256
    {
        return Err("unsupported component Core program".into());
    }
    let entry_signature = program
        .functions()
        .iter()
        .map(|f| f.function())
        .find(|f| f.subject() == program.entry())
        .ok_or("missing entry")?
        .signature();
    let signed = signed::i64_type(entry_signature.result())
        || entry_signature.parameters().iter().any(signed::i64_type);
    let accepts: fn(&SsaType) -> bool = if signed { signed::scalar } else { scalar };
    let expected = if signed { "i64 or bool" } else { "u8 or bool" };
    let imports = u32::from(program.functions().iter().any(|function| {
        function.function().blocks_ref().iter().any(|block| {
            block
                .instructions()
                .iter()
                .any(|instruction| matches!(instruction.operation(), Operation::HostCall { .. }))
        })
    }));
    if signed && imports != 0 {
        return Err("signed component Core does not allow host calls".into());
    }
    let mut calls = CallTable::new();
    let mut offset = 0u32;
    for (index, function) in program.functions().iter().enumerate() {
        let function = function.function();
        let signature = function.signature();
        if signed
            && (signature.parameters().len() > 16
                || signature
                    .parameter_modes()
                    .iter()
                    .any(|m| *m != ParameterMode::Read))
        {
            return Err("signed component Core requires at most 16 read-only parameters".into());
        }
        if signature.parameters().len() > 128
            || signature.parameter_modes().len() != signature.parameters().len()
            || signature
                .parameter_modes()
                .iter()
                .any(|mode| !matches!(mode, ParameterMode::Read | ParameterMode::Inout))
            || signature
                .parameter_ownerships()
                .iter()
                .any(|ownership| *ownership != Ownership::Copy)
        {
            return Err("unsupported component Core parameters".into());
        }
        for (position, ty) in signature.parameters().iter().enumerate() {
            if !accepts(ty) {
                return Err(format!(
                    "unsupported component Core parameter {}: expected {expected}, got {}",
                    position + 1,
                    signature_type_name(ty)
                ));
            }
        }
        if !accepts(signature.result()) {
            return Err(format!(
                "unsupported component Core return type: expected {expected}, got {}",
                signature_type_name(signature.result())
            ));
        }
        let updates = signature
            .parameter_modes()
            .iter()
            .filter(|mode| **mode == ParameterMode::Inout)
            .count() as u32;
        calls.insert(
            function.subject().clone(),
            CallLayout {
                index: index as u32 + imports,
                offset,
                updates,
            },
        );
        offset += updates * 8;
        if offset > 65_536 {
            return Err("fixed inout memory budget exceeded".into());
        }
    }
    // Kahn over the call graph; even unreachable recursion must fail closed.
    let mut outgoing = vec![Vec::new(); calls.len()];
    let mut incoming = vec![0usize; calls.len()];
    for (index, function) in program.functions().iter().enumerate() {
        for instruction in function
            .function()
            .blocks_ref()
            .iter()
            .flat_map(|block| block.instructions())
        {
            let callee = match instruction.operation() {
                Operation::Call { callee, .. }
                | Operation::Checked {
                    operation: CheckedOperation::Call { callee, .. },
                    ..
                } => callee,
                _ => continue,
            };
            let target = (calls.get(callee).ok_or("unknown call target")?.index - imports) as usize;
            outgoing[index].push(target);
            incoming[target] += 1;
        }
    }
    let mut ready = incoming
        .iter()
        .enumerate()
        .filter_map(|(index, count)| (*count == 0).then_some(index))
        .collect::<Vec<_>>();
    let mut visited = 0;
    while let Some(index) = ready.pop() {
        visited += 1;
        for target in &outgoing[index] {
            incoming[*target] -= 1;
            if incoming[*target] == 0 {
                ready.push(*target);
            }
        }
    }
    if visited != calls.len() {
        return Err("recursive component Core calls are unsupported".into());
    }

    let mut types = TypeSection::new();
    let mut import_section = ImportSection::new();
    if imports != 0 {
        types.ty().function([ValType::I32], [ValType::I32]);
        import_section.import(TRACE_CAPABILITY, TRACE_OPERATION, EntityType::Function(0));
    }
    let mut functions = FunctionSection::new();
    let mut code = CodeSection::new();
    let mut panics = Vec::new();
    for (index, function) in program.functions().iter().enumerate() {
        let function = function.function();
        types.ty().function(
            std::iter::repeat_n(ValType::I64, function.signature().parameters().len()),
            [ValType::I64],
        );
        functions.function(index as u32 + imports);
        code.function(&emit_function(function, Some(&calls), signed, &mut panics)?);
    }
    let entry = calls.get(program.entry()).ok_or("missing entry")?;
    let signature = program.functions()[(entry.index - imports) as usize]
        .function()
        .signature();
    let mut memory = MemorySection::new();
    memory.memory(MemoryType {
        minimum: 1,
        maximum: Some(1),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut exports = ExportSection::new();
    exports.export(COMPONENT_CORE_EXPORT, ExportKind::Func, entry.index);
    exports.export(COMPONENT_CORE_MEMORY, ExportKind::Memory, 0);
    let mut module = Module::new();
    module.section(&types);
    if imports != 0 {
        module.section(&import_section);
    }
    module
        .section(&functions)
        .section(&memory)
        .section(&exports)
        .section(&code);
    let bytes = module.finish();
    if bytes.len() > MAX_MODULE_BYTES {
        return Err("module byte budget exceeded".into());
    }
    // Validate generated Core bytes here; raw nested Component admission is separate.
    let mut validator = wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1);
    for payload in wasmparser::Parser::new(0).parse_all(&bytes) {
        let payload = payload.map_err(|error| error.to_string())?;
        if let wasmparser::ValidPayload::Func(function, body) = validator
            .payload(&payload)
            .map_err(|error| error.to_string())?
        {
            validate_function_body(function, body, true, signed)?;
        }
    }
    Ok(Artifact {
        bytes,
        bool_result: !u8_type(signature.result()) && !signed::i64_type(signature.result()),
        signed_profile: signed,
        panics,
        inout_offset: entry.offset,
        trace_import: imports != 0,
        inout_memory_end: if signed { 8 } else { offset },
        inout_types: signature
            .parameters()
            .iter()
            .zip(signature.parameter_modes())
            .filter(|(_, mode)| **mode == ParameterMode::Inout)
            .map(|(ty, _)| ty.clone())
            .collect(),
    })
}

pub(super) fn emit_extended_instruction(
    instruction: &anvl_ssa::Instruction,
    calls: &CallTable,
    signed: bool,
    locals: &BTreeMap<ValueId, u32>,
    types: &BTreeMap<ValueId, &SsaType>,
    body: &mut Function,
) -> Result<bool> {
    let local = |value: &ValueId| {
        locals
            .get(value)
            .copied()
            .ok_or_else(|| "unknown local".to_owned())
    };
    match instruction.operation() {
        Operation::HostCall {
            capability,
            operation,
            arguments,
            result_type,
            effect,
        } => {
            if capability.as_ref() != TRACE_CAPABILITY
                || operation.as_ref() != TRACE_OPERATION
                || *effect != Effect::Io
                || !u8_type(result_type)
                || arguments.len() != 1
                || !types.get(&arguments[0]).is_some_and(|ty| u8_type(ty))
                || instruction.results().len() != 1
                || !u8_type(instruction.results()[0].ty())
            {
                return Err("unapproved component Core host call".into());
            }
            let result = local(&instruction.results()[0].id())?;
            body.instruction(&W::LocalGet(local(&arguments[0])?))
                .instruction(&W::I32WrapI64)
                .instruction(&W::Call(0))
                .instruction(&W::I64ExtendI32U)
                .instruction(&W::LocalTee(result))
                .instruction(&W::I64Const(255))
                .instruction(&W::I64GtU)
                .instruction(&W::If(BlockType::Empty))
                .instruction(&W::Unreachable)
                .instruction(&W::End);
        }
        Operation::EndAccess { .. } | Operation::CommitEntryInout { .. } => {
            // Verified token consumption and exit tuples already carry these facts.
            if !instruction.results().is_empty() {
                return Err("invalid effect result".into());
            }
        }
        Operation::Constant(Constant::Unit) | Operation::BeginAccess { .. } => {
            if instruction.results().len() != 1 {
                return Err("invalid erased result".into());
            }
            body.instruction(&W::I64Const(0))
                .instruction(&W::LocalSet(local(&instruction.results()[0].id())?));
        }
        Operation::Call {
            callee, arguments, ..
        }
        | Operation::Checked {
            operation: CheckedOperation::Call { callee, .. },
            arguments,
            ..
        } => {
            let layout = calls.get(callee).ok_or("unknown call target")?;
            let checked = matches!(instruction.operation(), Operation::Checked { .. });
            if instruction.results().len()
                != if checked {
                    1
                } else {
                    1 + layout.updates as usize
                }
            {
                return Err("invalid call result arity".into());
            }
            for argument in arguments {
                body.instruction(&W::LocalGet(local(argument)?));
            }
            let result = local(&instruction.results()[0].id())?;
            body.instruction(&W::Call(layout.index))
                .instruction(&W::LocalSet(result));
            if signed {
                // Capture immediately. Later calls share the same boundary word.
                body.instruction(&W::I32Const(0))
                    .instruction(&W::I64Load(MEMARG));
                if checked {
                    body.instruction(&W::LocalSet(result + 1));
                } else {
                    // An infallible callee returning failure violates the private ABI.
                    body.instruction(&W::I64Const(0))
                        .instruction(&W::I64Ne)
                        .instruction(&W::If(BlockType::Empty))
                        .instruction(&W::Unreachable)
                        .instruction(&W::End);
                }
            }
            for index in 0..layout.updates {
                let target = if checked {
                    result + 1 + index
                } else {
                    local(&instruction.results()[index as usize + 1].id())?
                };
                body.instruction(&W::I32Const((layout.offset + index * 8) as i32))
                    .instruction(&W::I64Load(MEMARG))
                    .instruction(&W::LocalSet(target));
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}
