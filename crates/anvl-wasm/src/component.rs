//! Separately versioned typed projection; not ANVL semantic authority.
use super::*;
use wasm_encoder::{
    CanonicalOption, ComponentBuilder, ComponentExportKind as Kind, ComponentExportSection,
    ComponentInstanceSection, ComponentSection, ComponentTypeRef, ComponentValType as CVal, Encode,
    EntityType, ImportSection, InstanceType, MemArg, MemoryType, ModuleArg, PrimitiveValType as P,
};

const RESULT: i32 = 65024;
const ARGUMENTS: i32 = 65280;
const MEMORY: MemArg = MemArg {
    offset: 0,
    align: 0,
    memory_index: 0,
};

pub struct ComponentArtifact {
    core: Artifact,
    adapter: Vec<u8>,
    wit: String,
    bytes: Vec<u8>,
    export_name: String,
    resources: ComponentResources,
}

impl ComponentArtifact {
    pub fn core(&self) -> &Artifact {
        &self.core
    }
    pub fn adapter(&self) -> &[u8] {
        &self.adapter
    }
    pub fn wit(&self) -> &str {
        &self.wit
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn export_name(&self) -> &str {
        &self.export_name
    }
    pub fn resources(&self) -> &ComponentResources {
        &self.resources
    }
}

pub fn emit_component(program: &VerifiedProgram) -> Result<ComponentArtifact> {
    if program.functions().len() + 2 > 256 {
        return Err("complete Component function budget exceeded".into());
    }
    let core = emit_component_core(program)?;
    if core.inout_memory_end > RESULT as u32 {
        return Err("no bounded canonical scratch space remains".into());
    }
    let function = program
        .functions()
        .iter()
        .find(|function| function.function().subject() == program.entry())
        .ok_or("missing Component entry")?
        .function();
    let signature = function.signature();
    if core.signed_profile()
        && (core.trace_import
            || !core.inout_types.is_empty()
            || signature.parameters().len() > 16
            || signature
                .parameter_modes()
                .iter()
                .any(|m| *m != anvl_runtime::ParameterMode::Read))
    {
        return Err("unsupported signed Component entry".into());
    }
    let adapter = adapter(&core, signature)?;
    let mut component = ComponentBuilder::default();
    let semantic_module = component.core_module_raw(Some("semantic-core"), core.bytes());
    let adapter_module = component.core_module_raw(Some("canonical-adapter"), &adapter);
    let mut imports = Vec::new();
    if core.trace_import {
        let mut interface = InstanceType::new();
        interface
            .ty()
            .function()
            .params([("value", P::U8)])
            .result(Some(P::U8.into()));
        interface.export(TRACE_OPERATION, ComponentTypeRef::Func(0));
        let ty = component.type_instance(Some("trace-interface"), &interface);
        let host = component.import(TRACE_CAPABILITY, ComponentTypeRef::Instance(ty));
        let echo = component.alias_export(host, TRACE_OPERATION, Kind::Func);
        let lowered = component.lower_func(Some("trace-echo"), echo, []);
        let instance = component
            .core_instantiate_exports(None, [(TRACE_OPERATION, ExportKind::Func, lowered)]);
        imports.push((TRACE_CAPABILITY, ModuleArg::Instance(instance)));
    }
    let semantic = component.core_instantiate(Some("semantic"), semantic_module, imports);
    let memory =
        component.core_alias_export(None, semantic, COMPONENT_CORE_MEMORY, ExportKind::Memory);
    let adapter_instance = component.core_instantiate(
        Some("adapter"),
        adapter_module,
        [("semantic", ModuleArg::Instance(semantic))],
    );
    let entry = component.core_alias_export(None, adapter_instance, "invoke", ExportKind::Func);
    let realloc = component.core_alias_export(None, adapter_instance, "realloc", ExportKind::Func);

    let (digest, encoder) = component.type_defined(Some("digest"));
    encoder.record([("a", P::U64), ("b", P::U64), ("c", P::U64), ("d", P::U64)]);
    let (payload, encoder) = component.type_defined(Some("panic-payload"));
    encoder.enum_type(["overflow", "divide-by-zero"]);
    let (panic, encoder) = component.type_defined(Some("panic-info"));
    encoder.record([
        ("definition", CVal::Type(digest)),
        ("owner", CVal::Type(digest)),
        ("ordinal", P::U32.into()),
        ("payload", CVal::Type(payload)),
    ]);
    let (outcome, encoder) = component.type_defined(Some("outcome"));
    encoder.result(
        Some(component_type(signature.result()).into()),
        Some(CVal::Type(panic)),
    );
    let mut fields = vec![("outcome".to_owned(), CVal::Type(outcome))];
    for (index, ty) in core.inout_types.iter().enumerate() {
        fields.push((format!("updated{index}"), component_type(ty).into()));
    }
    let (observation, encoder) = component.type_defined(Some("observation"));
    encoder.record(fields.iter().map(|(name, ty)| (name.as_str(), *ty)));
    let parameters = signature
        .parameters()
        .iter()
        .enumerate()
        .map(|(index, ty)| (format!("p{index}"), component_type(ty)))
        .collect::<Vec<_>>();
    let (function_type, mut encoder) = component.type_function(Some("invoke"));
    encoder
        .params(parameters.iter().map(|(name, ty)| (name.as_str(), *ty)))
        .result(Some(CVal::Type(observation)));
    let invoke = component.lift_func(
        Some("invoke"),
        entry,
        function_type,
        [
            CanonicalOption::Memory(memory),
            CanonicalOption::Realloc(realloc),
        ],
    );
    let export_instance = component.instance_count();
    let mut bytes = component.finish();
    // Builder does not expose export-only Component instances. Append two ordinary
    // sections with its reported next instance index; no private binary encoding.
    let mut interface = ComponentInstanceSection::new();
    interface.export_items([
        ("digest", Kind::Type, digest),
        ("panic-payload", Kind::Type, payload),
        ("panic-info", Kind::Type, panic),
        ("observation", Kind::Type, observation),
        ("invoke", Kind::Func, invoke),
    ]);
    bytes.push(interface.id());
    interface.encode(&mut bytes);
    let version = if core.signed_profile() {
        "0.2.0"
    } else {
        "0.1.0"
    };
    let export_name = format!(
        "anvl:artifact-h{}/entry@{version}",
        program.entry().digest()
    );
    let mut exports = ComponentExportSection::new();
    exports.export(export_name.as_str(), Kind::Instance, export_instance, None);
    bytes.push(exports.id());
    exports.encode(&mut bytes);
    if bytes.len() > MAX_MODULE_BYTES {
        return Err("complete Component byte budget exceeded".into());
    }
    wasmparser::Validator::new_with_features(
        wasmparser::WasmFeatures::WASM1 | wasmparser::WasmFeatures::COMPONENT_MODEL,
    )
    .validate_all(&bytes)
    .map_err(|error| error.to_string())?;
    let wit = wit(
        program.entry().digest(),
        version,
        signature.parameters().iter().map(type_name),
        type_name(signature.result()),
        &core.inout_types,
        core.trace_import,
    );
    let resources = admit_component(
        &bytes,
        core.bytes(),
        &adapter,
        &export_name,
        core.trace_import,
    )?;
    Ok(ComponentArtifact {
        core,
        adapter,
        wit,
        bytes,
        export_name,
        resources,
    })
}

fn component_type(ty: &SsaType) -> P {
    match ty {
        SsaType::Language(CanonicalType::Primitive(PrimitiveType::I64)) => P::S64,
        _ if u8_type(ty) => P::U8,
        _ => P::Bool,
    }
}
fn type_name(ty: &SsaType) -> &'static str {
    match component_type(ty) {
        P::S64 => "s64",
        P::U8 => "u8",
        _ => "bool",
    }
}

pub(super) fn wit(
    digest: &str,
    version: &str,
    parameters: impl Iterator<Item = &'static str>,
    result: &str,
    updates: &[SsaType],
    trace_import: bool,
) -> String {
    let mut text = format!(
        "package anvl:artifact-h{digest}@{version};\n\ninterface entry {{\n    record digest {{ a: u64, b: u64, c: u64, d: u64 }}\n    enum panic-payload {{ overflow, divide-by-zero }}\n    record panic-info {{ definition: digest, owner: digest, ordinal: u32, payload: panic-payload }}\n    record observation {{\n        outcome: result<{}, panic-info>,\n",
        result
    );
    for (index, ty) in updates.iter().enumerate() {
        text.push_str(&format!("        updated{index}: {},\n", type_name(ty)));
    }
    let params = parameters
        .enumerate()
        .map(|(index, ty)| format!("p{index}: {ty}"))
        .collect::<Vec<_>>()
        .join(", ");
    text.push_str(&format!(
        "    }}\n    invoke: func({params}) -> observation;\n}}\n\nworld run {{\n"
    ));
    if trace_import {
        text.push_str("    import anvl:test/trace@0.1.0;\n");
    }
    text.push_str("    export entry;\n}\n");
    if trace_import {
        // A standard nested package keeps the exact dependency closure in the
        // single WIT object bound by the artifact's approved `wit` input role.
        text.push_str("\npackage anvl:test@0.1.0 {\n    interface trace {\n        echo: func(value: u8) -> u8;\n    }\n}\n");
    }
    text
}

fn store8(body: &mut Function, address: i32, value: i32) {
    body.instruction(&W::I32Const(address))
        .instruction(&W::I32Const(value))
        .instruction(&W::I32Store8(MEMORY));
}

fn adapter(core: &Artifact, signature: &anvl_ssa::FunctionSignature) -> Result<Vec<u8>> {
    let parameters = signature.parameters().len() as u32;
    let indirect = parameters > 16;
    let abi_parameters = if indirect { 1 } else { parameters };
    let mut types = TypeSection::new();
    types.ty().function(
        std::iter::repeat_n(ValType::I64, parameters as usize),
        [ValType::I64],
    );
    if core.signed_profile() {
        types.ty().function(
            signature.parameters().iter().map(|ty| {
                if component_type(ty) == P::S64 {
                    ValType::I64
                } else {
                    ValType::I32
                }
            }),
            [ValType::I32],
        );
    } else {
        types.ty().function(
            std::iter::repeat_n(ValType::I32, abi_parameters as usize),
            [ValType::I32],
        );
    }
    types.ty().function([ValType::I32; 4], [ValType::I32]);
    let mut imports = ImportSection::new();
    imports.import("semantic", COMPONENT_CORE_EXPORT, EntityType::Function(0));
    imports.import(
        "semantic",
        COMPONENT_CORE_MEMORY,
        EntityType::Memory(MemoryType {
            minimum: 1,
            maximum: Some(1),
            memory64: false,
            shared: false,
            page_size_log2: None,
        }),
    );
    let mut functions = FunctionSection::new();
    functions.function(1).function(2);
    let mut body = Function::new([(2, ValType::I64)]);
    if core.signed_profile() {
        // The full i64 range is data. Keep the panic word separate across invocations.
        body.instruction(&W::I32Const(0))
            .instruction(&W::I64Const(0))
            .instruction(&W::I64Store(MEMORY));
    }
    for index in 0..parameters {
        if indirect {
            body.instruction(&W::LocalGet(0))
                .instruction(&W::I32Load8U(MemArg {
                    offset: index as u64,
                    ..MEMORY
                }));
        } else {
            body.instruction(&W::LocalGet(index));
        }
        if component_type(&signature.parameters()[index as usize]) != P::S64 {
            body.instruction(&W::I64ExtendI32U);
        }
    }
    let outcome = abi_parameters;
    body.instruction(&W::Call(0))
        .instruction(&W::LocalSet(outcome));
    for (index, ty) in core.inout_types.iter().enumerate() {
        body.instruction(&W::I32Const(core.inout_offset as i32 + index as i32 * 8))
            .instruction(&W::I64Load(MEMORY))
            .instruction(&W::LocalTee(outcome + 1))
            .instruction(&W::I64Const(if u8_type(ty) { 255 } else { 1 }))
            .instruction(&W::I64GtU)
            .instruction(&W::If(BlockType::Empty))
            .instruction(&W::Unreachable)
            .instruction(&W::End)
            .instruction(&W::I32Const(RESULT + 80 + index as i32))
            .instruction(&W::LocalGet(outcome + 1))
            .instruction(&W::I32WrapI64)
            .instruction(&W::I32Store8(MEMORY));
    }
    let status = if core.signed_profile() {
        body.instruction(&W::I32Const(0))
            .instruction(&W::I64Load(MEMORY))
            .instruction(&W::LocalTee(outcome + 1))
            .instruction(&W::I64Eqz);
        outcome + 1
    } else {
        body.instruction(&W::LocalGet(outcome))
            .instruction(&W::I64Const(if core.bool_result { 1 } else { 255 }))
            .instruction(&W::I64LeU);
        outcome
    };
    body.instruction(&W::If(BlockType::Empty));
    if core.signed_profile() && component_type(signature.result()) == P::Bool {
        body.instruction(&W::LocalGet(outcome))
            .instruction(&W::I64Const(1))
            .instruction(&W::I64GtU)
            .instruction(&W::If(BlockType::Empty))
            .instruction(&W::Unreachable)
            .instruction(&W::End);
    }
    store8(&mut body, RESULT, 0);
    body.instruction(&W::I32Const(RESULT + 8))
        .instruction(&W::LocalGet(outcome));
    if component_type(signature.result()) == P::S64 {
        body.instruction(&W::I64Store(MEMORY));
    } else {
        body.instruction(&W::I32WrapI64)
            .instruction(&W::I32Store8(MEMORY));
    }
    body.instruction(&W::I32Const(RESULT))
        .instruction(&W::Return)
        .instruction(&W::End);
    for (index, info) in core.panics.iter().enumerate() {
        body.instruction(&W::LocalGet(status))
            .instruction(&W::I64Const(panic_word(index, info.payload())))
            .instruction(&W::I64Eq)
            .instruction(&W::If(BlockType::Empty));
        store8(&mut body, RESULT, 1);
        for (base, digest) in [
            (RESULT + 8, info.definition().digest()),
            (RESULT + 40, info.node().owner().digest()),
        ] {
            for word in 0..4 {
                let mut bytes = [0u8; 8];
                for (i, byte) in bytes.iter_mut().enumerate() {
                    *byte =
                        u8::from_str_radix(&digest[word * 16 + i * 2..word * 16 + i * 2 + 2], 16)
                            .map_err(|_| "invalid panic digest")?;
                }
                body.instruction(&W::I32Const(base + word as i32 * 8))
                    .instruction(&W::I64Const(u64::from_le_bytes(bytes) as i64))
                    .instruction(&W::I64Store(MEMORY));
            }
        }
        body.instruction(&W::I32Const(RESULT + 72))
            .instruction(&W::I32Const(info.node().structural_ordinal() as i32))
            .instruction(&W::I32Store(MEMORY));
        store8(
            &mut body,
            RESULT + 76,
            if *info.payload() == PanicPayload::Overflow {
                0
            } else {
                1
            },
        );
        body.instruction(&W::I32Const(RESULT))
            .instruction(&W::Return)
            .instruction(&W::End);
    }
    body.instruction(&W::Unreachable).instruction(&W::End);
    // A single fixed argument record, valid only for the synchronous scalar ABI.
    // No allocator, growth, live overlapping records or general realloc support.
    let mut realloc = Function::new([]);
    for parameter in [0, 1] {
        realloc
            .instruction(&W::LocalGet(parameter))
            .instruction(&W::If(BlockType::Empty))
            .instruction(&W::Unreachable)
            .instruction(&W::End);
    }
    realloc
        .instruction(&W::LocalGet(2))
        .instruction(&W::I32Const(1))
        .instruction(&W::I32Ne)
        .instruction(&W::If(BlockType::Empty))
        .instruction(&W::Unreachable)
        .instruction(&W::End)
        .instruction(&W::LocalGet(3))
        .instruction(&W::I32Const(parameters as i32))
        .instruction(&W::I32GtU)
        .instruction(&W::If(BlockType::Empty))
        .instruction(&W::Unreachable)
        .instruction(&W::End)
        .instruction(&W::I32Const(ARGUMENTS))
        .instruction(&W::End);
    let mut code = CodeSection::new();
    code.function(&body).function(&realloc);
    let mut exports = ExportSection::new();
    exports
        .export("invoke", ExportKind::Func, 1)
        .export("realloc", ExportKind::Func, 2);
    let mut module = Module::new();
    module
        .section(&types)
        .section(&imports)
        .section(&functions)
        .section(&exports)
        .section(&code);
    let bytes = module.finish();
    wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
        .validate_all(&bytes)
        .map_err(|error| error.to_string())?;
    Ok(bytes)
}
