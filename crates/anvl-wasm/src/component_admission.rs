//! Independent structural admission for the experimental Component profile.
use super::*;
use wasmparser::{
    CanonicalFunction, CanonicalOption, ComponentDefinedType, ComponentExternalKind,
    ComponentInstance, ComponentType, ComponentValType, Encoding, ExternalKind, Instance, Operator,
    Parser, Payload, PrimitiveValType, TypeRef, ValidPayload, Validator, WasmFeatures,
};

/// Recomputed facts. Metadata declarations are compared to these by the artifact gate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentResources {
    pub component_bytes: usize,
    pub core_modules: usize,
    pub core_functions: usize,
    pub function_locals: u32,
    pub function_operators: u32,
    pub control_depth: u32,
    pub operand_stack: u32,
    pub memory_pages: u64,
    pub core_instances: usize,
    pub tables: usize,
    pub handles: usize,
    pub start_functions: usize,
}

#[derive(Default)]
struct ModuleFacts {
    imports: Vec<(String, String, TypeRef)>,
    exports: Vec<(String, ExternalKind)>,
    functions: usize,
    memories: u64,
    saw_memory_import: bool,
}

/// Validate exact bound inputs, every nested module and the complete scaffolding.
/// This authenticates no producer, grants no capability and never authorizes execution.
pub fn admit_component(
    bytes: &[u8],
    semantic_core: &[u8],
    adapter: &[u8],
    export_name: &str,
    trace: bool,
) -> Result<ComponentResources> {
    if bytes.len() > MAX_MODULE_BYTES
        || semantic_core.len() > MAX_MODULE_BYTES
        || adapter.len() > MAX_MODULE_BYTES
    {
        return Err("component byte budget exceeded".into());
    }
    let mut resources = ComponentResources {
        component_bytes: bytes.len(),
        core_modules: 0,
        core_functions: 0,
        function_locals: 0,
        function_operators: 0,
        control_depth: 0,
        operand_stack: 0,
        memory_pages: 0,
        core_instances: 0,
        tables: 0,
        handles: 0,
        start_functions: 0,
    };
    let mut validator =
        Validator::new_with_features(WasmFeatures::WASM1 | WasmFeatures::COMPONENT_MODEL);
    let mut depth = 0usize;
    let mut current_module = None;
    let mut modules = Vec::<ModuleFacts>::new();
    let mut component_imports = Vec::new();
    let mut component_exports = Vec::new();
    let mut canonical_lifts = 0;
    let mut canonical_lowers = 0;
    let mut export_instances = 0;
    let mut host_instances = 0;
    let mut instance_topology = Vec::new();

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
                encoding: Encoding::Component,
                ..
            } if depth == 0 => {}
            Payload::Version {
                num: 1,
                encoding: Encoding::Module,
                ..
            } if depth == 1 => {}
            Payload::ModuleSection {
                unchecked_range, ..
            } if depth == 0 => {
                let nested = &bytes[unchecked_range.start as usize..unchecked_range.end as usize];
                let expected = match resources.core_modules {
                    0 => semantic_core,
                    1 => adapter,
                    _ => return Err("excess or reordered nested Core module".into()),
                };
                if nested != expected {
                    return Err("nested Core binding mismatch".into());
                }
                current_module = Some(resources.core_modules);
                resources.core_modules += 1;
                modules.push(ModuleFacts::default());
                depth = 1;
            }
            Payload::ComponentSection { .. } => {
                return Err("nested Components are outside the profile".into());
            }
            Payload::End(_) if depth == 1 => {
                depth = 0;
                current_module = None;
            }
            Payload::End(_) if depth == 0 => {}
            Payload::TypeSection(reader) if depth == 1 => {
                for ty in reader.clone().into_iter_err_on_gc_types() {
                    let ty = ty.map_err(|error| error.to_string())?;
                    if ty.params().len() > 128
                        || ty.results().len() > 1
                        || !ty.params().iter().chain(ty.results()).all(|ty| {
                            matches!(ty, wasmparser::ValType::I32 | wasmparser::ValType::I64)
                        })
                    {
                        return Err("out-of-profile Core function type".into());
                    }
                }
            }
            Payload::ImportSection(reader) if depth == 1 => {
                let module = current_module.ok_or("missing module context")?;
                for import in reader.clone().into_imports() {
                    let import = import.map_err(|error| error.to_string())?;
                    match import.ty {
                        TypeRef::Func(_) => {}
                        TypeRef::Memory(memory) if module == 1 && fixed_memory(memory) => {
                            modules[module].saw_memory_import = true
                        }
                        TypeRef::Table(_) => {
                            return Err("tables are outside the Component profile".into());
                        }
                        _ => return Err("out-of-profile Core import".into()),
                    }
                    modules[module].imports.push((
                        import.module.into(),
                        import.name.into(),
                        import.ty,
                    ));
                }
            }
            Payload::FunctionSection(reader) if depth == 1 => {
                let count = reader.count() as usize;
                modules[current_module.unwrap()].functions += count;
                resources.core_functions += count;
                if resources.core_functions > 256 {
                    return Err("complete Component function budget exceeded".into());
                }
            }
            Payload::MemorySection(reader) if depth == 1 => {
                let module = current_module.unwrap();
                for memory in reader.clone() {
                    let memory = memory.map_err(|error| error.to_string())?;
                    if module != 0 || !fixed_memory(memory) {
                        return Err("nonfixed or excess Component memory".into());
                    }
                    modules[module].memories += memory.initial;
                    resources.memory_pages += memory.initial;
                    if resources.memory_pages > 2 {
                        return Err("complete Component memory budget exceeded".into());
                    }
                }
            }
            Payload::TableSection(_) if depth == 1 => {
                return Err("tables are outside the Component profile".into());
            }
            Payload::StartSection { .. } if depth == 1 => {
                return Err("unapproved Core initializer".into());
            }
            Payload::ExportSection(reader) if depth == 1 => {
                let module = current_module.unwrap();
                for export in reader.clone() {
                    let export = export.map_err(|error| error.to_string())?;
                    modules[module]
                        .exports
                        .push((export.name.into(), export.kind));
                }
            }
            Payload::CodeSectionStart { .. } | Payload::CodeSectionEntry(_) if depth == 1 => {}
            Payload::CustomSection(_) if depth <= 1 => {}
            Payload::ComponentTypeSection(reader) if depth == 0 => {
                for ty in reader.clone() {
                    check_component_type(&ty.map_err(|error| error.to_string())?)?;
                }
            }
            Payload::ComponentImportSection(reader) if depth == 0 => {
                for import in reader.clone() {
                    let import = import.map_err(|error| error.to_string())?;
                    component_imports.push((import.name.name.to_owned(), import.ty.kind()));
                }
            }
            Payload::InstanceSection(reader) if depth == 0 => {
                for instance in reader.clone() {
                    match instance.map_err(|error| error.to_string())? {
                        Instance::Instantiate { module_index, args } => {
                            resources.core_instances += 1;
                            if resources.core_instances > 4 {
                                return Err("complete Component instance budget exceeded".into());
                            }
                            instance_topology.push((
                                module_index,
                                args.iter()
                                    .map(|arg| (arg.name.to_owned(), arg.index))
                                    .collect::<Vec<_>>(),
                            ));
                        }
                        Instance::FromExports(exports) => {
                            if exports.len() != 1
                                || exports[0].name != TRACE_OPERATION
                                || exports[0].kind != ExternalKind::Func
                            {
                                return Err("unapproved export-only Core instance".into());
                            }
                            host_instances += 1;
                        }
                    }
                }
            }
            Payload::ComponentCanonicalSection(reader) if depth == 0 => {
                for function in reader.clone() {
                    match function.map_err(|error| error.to_string())? {
                        CanonicalFunction::Lower { options, .. } if options.is_empty() => {
                            canonical_lowers += 1
                        }
                        CanonicalFunction::Lift { options, .. }
                            if options.len() == 2
                                && matches!(options[0], CanonicalOption::Memory(_))
                                && matches!(options[1], CanonicalOption::Realloc(_)) =>
                        {
                            canonical_lifts += 1
                        }
                        _ => return Err("unsupported Canonical ABI operation or option".into()),
                    }
                }
            }
            Payload::ComponentInstanceSection(reader) if depth == 0 => {
                for instance in reader.clone() {
                    match instance.map_err(|error| error.to_string())? {
                        ComponentInstance::FromExports(exports)
                            if exports
                                .iter()
                                .map(|item| (item.name.name, item.kind))
                                .collect::<Vec<_>>()
                                == [
                                    ("digest", ComponentExternalKind::Type),
                                    ("panic-payload", ComponentExternalKind::Type),
                                    ("panic-info", ComponentExternalKind::Type),
                                    ("observation", ComponentExternalKind::Type),
                                    ("invoke", ComponentExternalKind::Func),
                                ] =>
                        {
                            export_instances += 1
                        }
                        _ => return Err("unsupported Component instance".into()),
                    }
                }
            }
            Payload::ComponentExportSection(reader) if depth == 0 => {
                for export in reader.clone() {
                    let export = export.map_err(|error| error.to_string())?;
                    component_exports.push((export.name.name.to_owned(), export.kind));
                }
            }
            Payload::ComponentAliasSection(_) if depth == 0 => {}
            _ => return Err(format!("out-of-profile Component section: {payload:?}")),
        }
        if let ValidPayload::Func(function, body) = valid {
            inspect_body(
                function,
                body,
                current_module.ok_or("function outside nested module")?,
                &mut resources,
            )?;
        }
    }
    if depth != 0
        || resources.core_modules != 2
        || modules.len() != 2
        || modules[0].functions + modules[1].functions != resources.core_functions
    {
        return Err("incomplete nested Core closure".into());
    }
    let semantic_imports = if trace {
        vec![(
            TRACE_CAPABILITY.into(),
            TRACE_OPERATION.into(),
            TypeRef::Func(0),
        )]
    } else {
        vec![]
    };
    if modules[0].imports != semantic_imports
        || modules[0].exports
            != [
                (COMPONENT_CORE_EXPORT.into(), ExternalKind::Func),
                (COMPONENT_CORE_MEMORY.into(), ExternalKind::Memory),
            ]
        || modules[0].memories != 1
        || modules[1].imports.len() != 2
        || modules[1].imports[0].0 != "semantic"
        || modules[1].imports[0].1 != COMPONENT_CORE_EXPORT
        || !matches!(modules[1].imports[0].2, TypeRef::Func(_))
        || modules[1].imports[1].0 != "semantic"
        || modules[1].imports[1].1 != COMPONENT_CORE_MEMORY
        || !modules[1].saw_memory_import
        || modules[1].exports
            != [
                ("invoke".into(), ExternalKind::Func),
                ("realloc".into(), ExternalKind::Func),
            ]
    {
        return Err("incorrect nested Core import/export closure".into());
    }
    let expected_imports = if trace {
        vec![(TRACE_CAPABILITY.to_owned(), ComponentExternalKind::Instance)]
    } else {
        vec![]
    };
    let expected_topology = if trace {
        vec![
            (0, vec![(TRACE_CAPABILITY.to_owned(), 0)]),
            (1, vec![("semantic".to_owned(), 1)]),
        ]
    } else {
        vec![(0, vec![]), (1, vec![("semantic".to_owned(), 0)])]
    };
    if component_imports != expected_imports
        || host_instances != usize::from(trace)
        || canonical_lowers != usize::from(trace)
        || instance_topology != expected_topology
        || canonical_lifts != 1
        || export_instances != 1
        || component_exports != [(export_name.to_owned(), ComponentExternalKind::Instance)]
    {
        return Err("incorrect Component capability or export closure".into());
    }
    Ok(resources)
}

fn fixed_memory(memory: wasmparser::MemoryType) -> bool {
    memory.initial == 1
        && memory.maximum == Some(1)
        && !memory.memory64
        && !memory.shared
        && memory.page_size_log2.is_none()
}

fn check_component_type(ty: &ComponentType<'_>) -> Result<()> {
    match ty {
        ComponentType::Func(function) if !function.async_ && function.params.len() <= 128 => {
            for (_, parameter) in &function.params {
                check_component_value_type(*parameter)?;
            }
            if let Some(result) = function.result {
                check_component_value_type(result)?;
            }
            Ok(())
        }
        ComponentType::Defined(ComponentDefinedType::Primitive(
            PrimitiveValType::Bool
            | PrimitiveValType::U8
            | PrimitiveValType::U32
            | PrimitiveValType::U64,
        ))
        | ComponentType::Defined(ComponentDefinedType::Enum(_)) => Ok(()),
        ComponentType::Defined(ComponentDefinedType::Record(fields)) => {
            for (_, field) in fields {
                check_component_value_type(*field)?;
            }
            Ok(())
        }
        ComponentType::Defined(ComponentDefinedType::Result { ok, err }) => {
            if let Some(ok) = ok {
                check_component_value_type(*ok)?;
            }
            if let Some(err) = err {
                check_component_value_type(*err)?;
            }
            Ok(())
        }
        ComponentType::Instance(declarations) => {
            for declaration in declarations {
                match declaration {
                    wasmparser::InstanceTypeDeclaration::Type(inner) => {
                        check_component_type(inner)?
                    }
                    wasmparser::InstanceTypeDeclaration::Export {
                        ty: wasmparser::ComponentTypeRef::Func(_),
                        ..
                    } => {}
                    _ => return Err("unsupported Component instance type".into()),
                }
            }
            Ok(())
        }
        _ => Err("async, handles or aggregate Component type outside approved subset".into()),
    }
}

fn check_component_value_type(ty: ComponentValType) -> Result<()> {
    match ty {
        ComponentValType::Primitive(
            PrimitiveValType::Bool
            | PrimitiveValType::U8
            | PrimitiveValType::U32
            | PrimitiveValType::U64,
        )
        | ComponentValType::Type(_) => Ok(()),
        _ => Err("unsupported primitive nested in Component type".into()),
    }
}

fn inspect_body(
    function: wasmparser::FuncToValidate<wasmparser::ValidatorResources>,
    body: wasmparser::FunctionBody<'_>,
    module: usize,
    resources: &mut ComponentResources,
) -> Result<()> {
    let mut function = function.into_validator(Default::default());
    precheck_core_locals(
        &body,
        function.len_locals(),
        4096,
        "Component local budget exceeded",
    )?;
    function
        .read_locals(&mut body.get_binary_reader())
        .map_err(|error| error.to_string())?;
    resources.function_locals = resources.function_locals.max(function.len_locals());
    if resources.function_locals > 4096 {
        return Err("Component local budget exceeded".into());
    }
    let mut operators = body
        .get_operators_reader()
        .map_err(|error| error.to_string())?;
    let mut work = 0;
    while !operators.eof() {
        work += 1;
        if work > 100_000 {
            return Err("Component operator budget exceeded".into());
        }
        let (operator, offset) = operators
            .read_with_offset()
            .map_err(|error| error.to_string())?;
        let common = matches!(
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
                | Operator::I64Eq
                | Operator::I64Add
                | Operator::I64Sub
                | Operator::I64Mul
                | Operator::I64DivU
                | Operator::I64RemU
                | Operator::Nop
                | Operator::Drop
        );
        let semantic = module == 0
            && matches!(
                operator,
                Operator::Call { .. }
                    | Operator::I64Load { .. }
                    | Operator::I64Store { .. }
                    | Operator::I32WrapI64
                    | Operator::I64ExtendI32U
            );
        let adapter = module == 1
            && matches!(
                operator,
                Operator::Call { .. }
                    | Operator::I64Load { .. }
                    | Operator::I64Store { .. }
                    | Operator::I32Store { .. }
                    | Operator::I32Store8 { .. }
                    | Operator::I32Load8U { .. }
                    | Operator::I32WrapI64
                    | Operator::I64ExtendI32U
                    | Operator::I32Ne
                    | Operator::I32GtU
            );
        if !(common || semantic || adapter) {
            return Err("out-of-profile nested instruction".into());
        }
        if matches!(operator, Operator::Loop { .. } | Operator::If { .. })
            && function.control_stack_height() >= 64
        {
            return Err("Component control depth budget exceeded".into());
        }
        function
            .op(offset, &operator)
            .map_err(|error| error.to_string())?;
        resources.control_depth = resources.control_depth.max(function.control_stack_height());
        resources.operand_stack = resources.operand_stack.max(function.operand_stack_height());
        if resources.operand_stack > 4096 {
            return Err("Component operand stack budget exceeded".into());
        }
    }
    resources.function_operators = resources.function_operators.max(work);
    operators.finish().map_err(|error| error.to_string())?;
    Ok(())
}
