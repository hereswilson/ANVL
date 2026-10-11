//! Independent admission for the host-capable restricted Core projection.
use super::*;
use wasmparser::{
    Encoding, ExternalKind, Parser, Payload, TypeRef, ValidPayload, Validator, WasmFeatures,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestrictedCoreResources {
    pub module_bytes: usize,
    pub functions: usize,
    pub total_function_locals: u32,
    pub max_function_locals: u32,
    pub max_function_operators: u32,
    pub max_control_depth: u32,
    pub max_operand_stack: u32,
    pub compiler_private_memory_pages: u64,
    pub host_imports: usize,
}

/// Admit only the deterministic Core module emitted for the bounded Component
/// projection. The one fixed page is compiler-private inout transport, not a
/// general guest-memory grant, and cannot grow.
pub fn admit_restricted_host_core(bytes: &[u8]) -> Result<RestrictedCoreResources> {
    if bytes.is_empty() || bytes.len() > MAX_MODULE_BYTES {
        return Err("restricted Core byte budget exceeded".into());
    }
    let mut validator = Validator::new_with_features(WasmFeatures::WASM1);
    let mut resources = RestrictedCoreResources {
        module_bytes: bytes.len(),
        functions: 0,
        total_function_locals: 0,
        max_function_locals: 0,
        max_function_operators: 0,
        max_control_depth: 0,
        max_operand_stack: 0,
        compiler_private_memory_pages: 0,
        host_imports: 0,
    };
    let mut imports = Vec::new();
    let mut trace_signature = false;
    let mut exports = Vec::new();
    let mut memories = 0;
    let mut code_bodies = 0;
    for payload in Parser::new(0).parse_all(bytes) {
        let payload = payload.map_err(|error| error.to_string())?;
        if let Payload::TypeSection(reader) = &payload {
            precheck_core_types(bytes, reader, 128)?;
        }
        let valid = validator
            .payload(&payload)
            .map_err(|error| error.to_string())?;
        match &payload {
            Payload::Version {
                num: 1,
                encoding: Encoding::Module,
                ..
            } => {}
            Payload::TypeSection(reader) => {
                for (index, ty) in reader.clone().into_iter_err_on_gc_types().enumerate() {
                    let ty = ty.map_err(|error| error.to_string())?;
                    if index == 0 {
                        trace_signature = ty.params() == [wasmparser::ValType::I32]
                            && ty.results() == [wasmparser::ValType::I32];
                    }
                    if ty.params().len() > 128
                        || ty.results().len() != 1
                        || !ty.params().iter().chain(ty.results()).all(|ty| {
                            matches!(ty, wasmparser::ValType::I32 | wasmparser::ValType::I64)
                        })
                    {
                        return Err("out-of-profile restricted Core type".into());
                    }
                }
            }
            Payload::ImportSection(reader) => {
                for import in reader.clone().into_imports() {
                    let import = import.map_err(|error| error.to_string())?;
                    if !matches!(import.ty, TypeRef::Func(0)) {
                        return Err("non-function restricted Core import".into());
                    }
                    if !trace_signature {
                        return Err("invalid restricted Core trace import signature".into());
                    }
                    imports.push((import.module.to_owned(), import.name.to_owned()));
                }
            }
            Payload::FunctionSection(reader) => {
                resources.functions = reader.count() as usize;
                if resources.functions == 0 || resources.functions > 256 {
                    return Err("restricted Core function budget exceeded".into());
                }
            }
            Payload::MemorySection(reader) => {
                for memory in reader.clone() {
                    let memory = memory.map_err(|error| error.to_string())?;
                    memories += 1;
                    if memories != 1
                        || memory.initial != 1
                        || memory.maximum != Some(1)
                        || memory.memory64
                        || memory.shared
                        || memory.page_size_log2.is_some()
                    {
                        return Err("requires one fixed compiler-private memory page".into());
                    }
                    resources.compiler_private_memory_pages = 1;
                }
            }
            Payload::ExportSection(reader) => {
                for export in reader.clone() {
                    let export = export.map_err(|error| error.to_string())?;
                    exports.push((export.name.to_owned(), export.kind));
                }
            }
            Payload::CodeSectionStart { count, .. } if *count as usize == resources.functions => {}
            Payload::CodeSectionEntry(_) => {
                code_bodies += 1;
            }
            Payload::CustomSection(_) | Payload::End(_) => {}
            _ => {
                return Err(format!(
                    "out-of-profile restricted Core section: {payload:?}"
                ));
            }
        }
        if let ValidPayload::Func(function, body) = valid {
            inspect_restricted_body(function, body, &mut resources)?;
        }
    }
    let expected_imports = [(TRACE_CAPABILITY.to_owned(), TRACE_OPERATION.to_owned())];
    let expected_exports = [
        (COMPONENT_CORE_EXPORT.to_owned(), ExternalKind::Func),
        (COMPONENT_CORE_MEMORY.to_owned(), ExternalKind::Memory),
    ];
    if imports != expected_imports
        || exports != expected_exports
        || memories != 1
        || code_bodies != resources.functions
    {
        return Err("incorrect restricted Core import/export closure".into());
    }
    resources.host_imports = 1;
    Ok(resources)
}

fn inspect_restricted_body(
    function: wasmparser::FuncToValidate<wasmparser::ValidatorResources>,
    body: wasmparser::FunctionBody<'_>,
    resources: &mut RestrictedCoreResources,
) -> Result<()> {
    let mut function = function.into_validator(Default::default());
    precheck_core_locals(
        &body,
        function.len_locals(),
        4096 - resources.total_function_locals,
        "restricted Core local budget exceeded",
    )?;
    function
        .read_locals(&mut body.get_binary_reader())
        .map_err(|error| error.to_string())?;
    let locals = function.len_locals();
    resources.total_function_locals = resources
        .total_function_locals
        .checked_add(locals)
        .ok_or("restricted Core local budget overflow")?;
    resources.max_function_locals = resources.max_function_locals.max(locals);
    if resources.total_function_locals > 4096 {
        return Err("restricted Core local budget exceeded".into());
    }
    let mut operators = body
        .get_operators_reader()
        .map_err(|error| error.to_string())?;
    let mut work = 0;
    while !operators.eof() {
        work += 1;
        if work > 100_000 {
            return Err("restricted Core operator budget exceeded".into());
        }
        let (operator, offset) = operators
            .read_with_offset()
            .map_err(|error| error.to_string())?;
        function
            .op(offset, &operator)
            .map_err(|error| error.to_string())?;
        resources.max_control_depth = resources
            .max_control_depth
            .max(function.control_stack_height());
        if resources.max_control_depth > 64 {
            return Err("restricted Core control depth budget exceeded".into());
        }
        resources.max_operand_stack = resources
            .max_operand_stack
            .max(function.operand_stack_height());
        if resources.max_operand_stack > 4096 {
            return Err("restricted Core operand stack budget exceeded".into());
        }
    }
    resources.max_function_operators = resources.max_function_operators.max(work);
    operators.finish().map_err(|error| error.to_string())?;
    Ok(())
}
