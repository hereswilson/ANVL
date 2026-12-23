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
    admit(bytes, semantic_core, adapter, export_name, trace, None)
}

/// Structural admission plus an exact WIT check for the signed package CLI.
pub fn admit_signed_component(
    bytes: &[u8],
    semantic_core: &[u8],
    adapter: &[u8],
    export_name: &str,
    wit: &[u8],
) -> Result<ComponentResources> {
    if !export_name.ends_with("/entry@0.2.0") {
        return Err("expected signed Component".into());
    }
    admit(bytes, semantic_core, adapter, export_name, false, Some(wit))
}

fn admit(
    bytes: &[u8],
    semantic_core: &[u8],
    adapter: &[u8],
    export_name: &str,
    trace: bool,
    bound_wit: Option<&[u8]>,
) -> Result<ComponentResources> {
    if bytes.len() > MAX_MODULE_BYTES
        || semantic_core.len() > MAX_MODULE_BYTES
        || adapter.len() > MAX_MODULE_BYTES
    {
        return Err("component byte budget exceeded".into());
    }
    let signed = export_name.ends_with("/entry@0.2.0");
    if signed && trace {
        return Err("signed Component cannot import a capability".into());
    }
    let mut signed_types = Vec::new();
    let mut signed_invoke = None;
    let mut aliases = 0;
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
                    if signed
                        && current_module == Some(0)
                        && (ty.params().len() > 16
                            || !ty.params().iter().all(|p| *p == wasmparser::ValType::I64)
                            || ty.results() != [wasmparser::ValType::I64])
                    {
                        return Err("invalid signed Component Core signature".into());
                    }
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
                    if signed
                        && module == 1
                        && export.index != 1 + modules[module].exports.len() as u32
                    {
                        return Err("invalid signed Component adapter export".into());
                    }
                    modules[module]
                        .exports
                        .push((export.name.into(), export.kind));
                }
            }
            Payload::CodeSectionStart { .. } | Payload::CodeSectionEntry(_) if depth == 1 => {}
            Payload::CustomSection(_) if depth <= 1 => {}
            Payload::ComponentTypeSection(reader) if depth == 0 => {
                for ty in reader.clone() {
                    let ty = ty.map_err(|error| error.to_string())?;
                    if signed {
                        if signed_types.len() == 6 {
                            return Err("excess signed Component types".into());
                        }
                        signed_types.push(ty);
                    } else {
                        check_component_type(&ty)?;
                    }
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
                        CanonicalFunction::Lift {
                            core_func_index,
                            type_index,
                            options,
                        } if options.len() == 2
                            && matches!(options[0], CanonicalOption::Memory(_))
                            && matches!(options[1], CanonicalOption::Realloc(_)) =>
                        {
                            if signed
                                && (core_func_index != 0
                                    || type_index != 5
                                    || !matches!(options[0], CanonicalOption::Memory(0))
                                    || !matches!(options[1], CanonicalOption::Realloc(1)))
                            {
                                return Err("invalid signed Component lift".into());
                            }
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
                            if signed && !exports.iter().map(|e| e.index).eq([0, 1, 2, 4, 0]) {
                                return Err("invalid signed Component interface".into());
                            }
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
            Payload::ComponentAliasSection(reader) if depth == 0 => {
                if signed {
                    let expected = [
                        (0, ExternalKind::Memory, COMPONENT_CORE_MEMORY),
                        (1, ExternalKind::Func, "invoke"),
                        (1, ExternalKind::Func, "realloc"),
                    ];
                    for alias in reader.clone() {
                        match alias.map_err(|error| error.to_string())? {
                            wasmparser::ComponentAlias::CoreInstanceExport {
                                instance_index,
                                kind,
                                name,
                            } if expected.get(aliases) == Some(&(instance_index, kind, name)) => {
                                aliases += 1
                            }
                            _ => return Err("invalid signed Component alias".into()),
                        }
                    }
                }
            }
            _ => return Err(format!("out-of-profile Component section: {payload:?}")),
        }
        if let ValidPayload::Func(function, body) = valid {
            if signed && current_module == Some(1) && signed_invoke.is_none() {
                signed_invoke = Some(body.clone());
            }
            inspect_body(
                function,
                body,
                current_module.ok_or("function outside nested module")?,
                signed,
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
    // Defer name checking until after structural errors (including resource limits).
    let suffix = if signed {
        "/entry@0.2.0"
    } else {
        "/entry@0.1.0"
    };
    let digest = export_name
        .strip_prefix("anvl:artifact-h")
        .and_then(|name| name.strip_suffix(suffix))
        .filter(|digest| {
            digest.len() == 64
                && digest
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
        .ok_or("invalid Component export version or identity")?;
    if signed {
        if aliases != 3 || modules[1].functions != 2 {
            return Err("invalid signed Component adapter closure".into());
        }
        check_signed_abi(
            &signed_types,
            signed_invoke.ok_or("missing signed Component invoke")?,
            digest,
            bound_wit,
        )?;
    }
    Ok(resources)
}

// Only the signed profile has separate status and value lanes. Validate the
// concrete canonical signature and its direct adapter before accepting it.
fn check_signed_abi(
    types: &[ComponentType<'_>],
    invoke: wasmparser::FunctionBody<'_>,
    digest: &str,
    bound_wit: Option<&[u8]>,
) -> Result<()> {
    use ComponentDefinedType::{Enum, Record, Result as Outcome};
    use ComponentType::{Defined, Func};
    use ComponentValType::{Primitive as P, Type as T};
    use PrimitiveValType::{Bool, S64, U32, U64};
    const BAD: &str = "invalid signed Component ABI";
    let [
        Defined(Record(digest_fields)),
        Defined(Enum(payload)),
        Defined(Record(panic)),
        Defined(Outcome {
            ok: Some(P(result)),
            err: Some(T(2)),
        }),
        Defined(Record(observation)),
        Func(entry),
    ] = types
    else {
        return Err(BAD.into());
    };
    if digest_fields.as_ref() != [("a", P(U64)), ("b", P(U64)), ("c", P(U64)), ("d", P(U64))]
        || payload.as_ref() != ["overflow", "divide-by-zero"]
        || panic.as_ref()
            != [
                ("definition", T(0)),
                ("owner", T(0)),
                ("ordinal", P(U32)),
                ("payload", T(1)),
            ]
        || observation.as_ref() != [("outcome", T(3))]
        || entry.async_
        || entry.params.len() > 16
        || entry.result != Some(T(4))
        || !matches!(result, Bool | S64)
        || (*result != S64 && !entry.params.iter().any(|(_, ty)| *ty == P(S64)))
    {
        return Err(BAD.into());
    }

    // Validate just the fixed prefix through the success return. Panic sites
    // depend on the bound semantic program and are not inferred from its bytes.
    use Operator::*;
    let mut ops = invoke.get_operators_reader().map_err(|e| e.to_string())?;
    let mut expect = |expected: Operator<'_>| -> Result<()> {
        if ops.read().map_err(|e| e.to_string())? != expected {
            return Err(BAD.into());
        }
        Ok(())
    };
    let memarg = wasmparser::MemArg {
        align: 0,
        max_align: 3,
        offset: 0,
        memory: 0,
    };
    let byte = wasmparser::MemArg {
        max_align: 0,
        ..memarg
    };
    expect(I32Const { value: 0 })?;
    expect(I64Const { value: 0 })?;
    expect(I64Store { memarg })?;
    for (index, (name, ty)) in entry.params.iter().enumerate() {
        if *name != format!("p{index}") || !matches!(ty, P(S64 | Bool)) {
            return Err(BAD.into());
        }
        expect(LocalGet {
            local_index: index as u32,
        })?;
        if *ty == P(Bool) {
            expect(I64ExtendI32U)?;
        }
    }
    let local_index = entry.params.len() as u32;
    let branch = || If {
        blockty: wasmparser::BlockType::Empty,
    };
    expect(Call { function_index: 0 })?;
    expect(LocalSet { local_index })?;
    expect(I32Const { value: 0 })?;
    expect(I64Load { memarg })?;
    expect(LocalTee {
        local_index: local_index + 1,
    })?;
    expect(I64Eqz)?;
    expect(branch())?;
    if *result == Bool {
        expect(LocalGet { local_index })?;
        expect(I64Const { value: 1 })?;
        expect(I64GtU)?;
        expect(branch())?;
        expect(Unreachable)?;
        expect(End)?;
    }
    expect(I32Const { value: 65024 })?;
    expect(I32Const { value: 0 })?;
    expect(I32Store8 { memarg: byte })?;
    expect(I32Const { value: 65032 })?;
    expect(LocalGet { local_index })?;
    if *result == S64 {
        expect(I64Store { memarg })?;
    } else {
        expect(I32WrapI64)?;
        expect(I32Store8 { memarg: byte })?;
    }
    expect(I32Const { value: 65024 })?;
    expect(Return)?;
    expect(End)?;
    if let Some(wit) = bound_wit {
        let params = entry
            .params
            .iter()
            .map(|(_, ty)| if *ty == P(S64) { "s64" } else { "bool" });
        let result = if *result == S64 { "s64" } else { "bool" };
        if component::wit(digest, "0.2.0", params, result, &[], false).as_bytes() != wit {
            return Err("signed Component WIT mismatch".into());
        }
    }
    Ok(())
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
    signed: bool,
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
        let signed_semantic = signed
            && module == 0
            && matches!(
                operator,
                Operator::I64DivS
                    | Operator::I64RemS
                    | Operator::I64LtS
                    | Operator::I64GtS
                    | Operator::I64LeS
                    | Operator::I64GeS
                    | Operator::I64Ne
                    | Operator::I32And
                    | Operator::I32Xor
            );
        if !(common || semantic || adapter || signed_semantic) {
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
