use super::*;

const MAX_WASM_STACK_BYTES: usize = 512 * 1024;

pub(super) fn wasmtime_portable_core(module: &[u8]) -> Result<i64, Failure> {
    use wasmtime::{Config, Engine, Instance, Module, Store, WasmFeatures};
    let mut config = Config::new();
    config
        .consume_fuel(true)
        .max_wasm_stack(MAX_WASM_STACK_BYTES);
    config.wasm_features(WasmFeatures::all(), false);
    config.wasm_features(WasmFeatures::FLOATS | WasmFeatures::MUTABLE_GLOBAL, true);
    let engine = Engine::new(&config).map_err(|_| Failure::ResourceExhausted)?;
    let module = Module::from_binary(&engine, module).map_err(|_| Failure::ProtocolViolation)?;
    let mut store = Store::new(&engine, ());
    store
        .set_fuel(MAX_FUEL)
        .map_err(|_| Failure::ResourceExhausted)?;
    let instance = Instance::new(&mut store, &module, &[]).map_err(classify_wasmtime)?;
    let function = instance
        .get_typed_func::<(), i64>(&mut store, anvl_wasm::EXPORT)
        .map_err(|_| Failure::ProtocolViolation)?;
    function.call(&mut store, ()).map_err(classify_wasmtime)
}

pub(super) fn wasmi_portable_core(module: &[u8]) -> Result<i64, Failure> {
    use wasmi::{CompilationMode, Config, Engine, Linker, Module, Store};
    let mut config = Config::default();
    config
        .consume_fuel(true)
        .compilation_mode(CompilationMode::Eager)
        .floats(true)
        .wasm_bulk_memory(false)
        .wasm_custom_page_sizes(false)
        .wasm_extended_const(false)
        .wasm_multi_memory(false)
        .wasm_multi_value(false)
        .wasm_reference_types(false)
        .wasm_tail_call(false)
        .set_max_stack_height(MAX_WASM_STACK_BYTES);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, module).map_err(|_| Failure::ProtocolViolation)?;
    let mut store = Store::new(&engine, ());
    store
        .set_fuel(MAX_FUEL)
        .map_err(|_| Failure::ResourceExhausted)?;
    let instance = Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .map_err(classify_wasmi)?;
    let function = instance
        .get_typed_func::<(), i64>(&store, anvl_wasm::EXPORT)
        .map_err(|_| Failure::ProtocolViolation)?;
    function.call(&mut store, ()).map_err(classify_wasmi)
}

fn read_inout(memory: &[u8], offset: u32, count: usize) -> Result<Vec<i64>, Failure> {
    let start = offset as usize;
    let end = start
        .checked_add(count.checked_mul(8).ok_or(Failure::ResourceExhausted)?)
        .ok_or(Failure::ResourceExhausted)?;
    let bytes = memory.get(start..end).ok_or(Failure::GuestTrap)?;
    Ok(bytes
        .chunks_exact(8)
        .map(|chunk| i64::from_le_bytes(chunk.try_into().expect("eight bytes")))
        .collect())
}

pub(super) fn wasmtime(invocation: &Invocation, control: Control) -> Result<Execution, Failure> {
    use wasmtime::{
        Caller, Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Val,
        WasmFeatures,
    };
    struct State {
        control: Control,
        limits: StoreLimits,
    }
    let mut config = Config::new();
    config
        .consume_fuel(true)
        .max_wasm_stack(MAX_WASM_STACK_BYTES);
    config.wasm_features(WasmFeatures::all(), false);
    // Wasmparser's WASM1 convenience set also carries its internal GC_TYPES
    // parser flag. This build intentionally omits Wasmtime's GC feature, so
    // enable the two executable WebAssembly 1.0 flags explicitly.
    config.wasm_features(WasmFeatures::FLOATS | WasmFeatures::MUTABLE_GLOBAL, true);
    let engine = Engine::new(&config).map_err(|_| Failure::ResourceExhausted)?;
    let module =
        Module::from_binary(&engine, &invocation.module).map_err(|_| Failure::ProtocolViolation)?;
    let limits = StoreLimitsBuilder::new()
        .instances(1)
        .memories(1)
        .tables(0)
        .memory_size(65_536)
        .build();
    let mut store = Store::new(
        &engine,
        State {
            control: control.clone(),
            limits,
        },
    );
    store.limiter(|state| &mut state.limits);
    store
        .set_fuel(MAX_FUEL)
        .map_err(|_| Failure::ResourceExhausted)?;
    let mut linker = Linker::new(&engine);
    linker
        .func_wrap(
            anvl_wasm::TRACE_CAPABILITY,
            anvl_wasm::TRACE_OPERATION,
            |caller: Caller<'_, State>, value: i32| -> wasmtime::Result<i32> {
                caller
                    .data()
                    .control
                    .echo(value)
                    .map_err(wasmtime::Error::new)
            },
        )
        .map_err(|_| Failure::ProtocolViolation)?;
    let instance = linker
        .instantiate(&mut store, &module)
        .map_err(classify_wasmtime)?;
    let function = instance
        .get_func(&mut store, anvl_wasm::COMPONENT_CORE_EXPORT)
        .ok_or(Failure::ProtocolViolation)?;
    let signature = function.ty(&store);
    if signature.params().len() != invocation.arguments.len()
        || signature
            .params()
            .any(|ty| !matches!(ty, wasmtime::ValType::I64))
        || signature.results().len() != 1
        || !matches!(signature.results().next(), Some(wasmtime::ValType::I64))
    {
        return Err(Failure::ProtocolViolation);
    }
    let arguments = invocation
        .arguments
        .iter()
        .copied()
        .map(Val::I64)
        .collect::<Vec<_>>();
    let mut results = [Val::I64(0)];
    if let Err(error) = function.call(&mut store, &arguments, &mut results) {
        control.check()?;
        return Err(classify_wasmtime(error));
    }
    let encoded = results[0].i64().ok_or(Failure::ProtocolViolation)?;
    let memory = instance
        .get_memory(&mut store, anvl_wasm::COMPONENT_CORE_MEMORY)
        .ok_or(Failure::ProtocolViolation)?;
    let inout = read_inout(
        memory.data(&store),
        invocation.inout_offset,
        invocation.inout_count,
    )?;
    let remaining = store.get_fuel().map_err(|_| Failure::ResourceExhausted)?;
    Ok(Execution {
        encoded,
        inout,
        trace: control.trace(),
        fuel_consumed: MAX_FUEL - remaining,
    })
}

fn classify_wasmtime(error: wasmtime::Error) -> Failure {
    if let Some(failure) = error.downcast_ref::<Failure>() {
        return *failure;
    }
    if error.downcast_ref::<wasmtime::Trap>() == Some(&wasmtime::Trap::OutOfFuel) {
        return Failure::FuelExhausted;
    }
    Failure::GuestTrap
}

pub(super) fn wasmi(invocation: &Invocation, control: Control) -> Result<Execution, Failure> {
    use wasmi::{
        CompilationMode, Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder,
        Val,
    };
    struct State {
        control: Control,
        limits: StoreLimits,
    }
    let mut config = Config::default();
    config
        .consume_fuel(true)
        .compilation_mode(CompilationMode::Eager)
        .floats(true)
        .wasm_bulk_memory(false)
        .wasm_custom_page_sizes(false)
        .wasm_extended_const(false)
        .wasm_multi_memory(false)
        .wasm_multi_value(false)
        .wasm_reference_types(false)
        .wasm_tail_call(false)
        .set_max_stack_height(MAX_WASM_STACK_BYTES);
    let engine = Engine::new(&config);
    let module =
        Module::new(&engine, &invocation.module).map_err(|_| Failure::ProtocolViolation)?;
    let limits = StoreLimitsBuilder::new()
        .instances(1)
        .memories(1)
        .tables(0)
        .memory_size(65_536)
        .build();
    let mut store = Store::new(
        &engine,
        State {
            control: control.clone(),
            limits,
        },
    );
    store.limiter(|state| &mut state.limits);
    store
        .set_fuel(MAX_FUEL)
        .map_err(|_| Failure::ResourceExhausted)?;
    let mut linker = Linker::new(&engine);
    linker
        .func_wrap(
            anvl_wasm::TRACE_CAPABILITY,
            anvl_wasm::TRACE_OPERATION,
            |caller: wasmi::Caller<'_, State>, value: i32| -> Result<i32, wasmi::Error> {
                caller
                    .data()
                    .control
                    .echo(value)
                    .map_err(wasmi::Error::host)
            },
        )
        .map_err(|_| Failure::ProtocolViolation)?;
    let instance = linker
        .instantiate_and_start(&mut store, &module)
        .map_err(classify_wasmi)?;
    let function = instance
        .get_func(&store, anvl_wasm::COMPONENT_CORE_EXPORT)
        .ok_or(Failure::ProtocolViolation)?;
    let signature = function.ty(&store);
    if signature.params().len() != invocation.arguments.len()
        || signature
            .params()
            .iter()
            .any(|ty| !matches!(ty, wasmi::ValType::I64))
        || signature.results() != [wasmi::ValType::I64]
    {
        return Err(Failure::ProtocolViolation);
    }
    let arguments = invocation
        .arguments
        .iter()
        .copied()
        .map(Val::I64)
        .collect::<Vec<_>>();
    let mut results = [Val::I64(0)];
    if let Err(error) = function.call(&mut store, &arguments, &mut results) {
        control.check()?;
        return Err(classify_wasmi(error));
    }
    let encoded = results[0].i64().ok_or(Failure::ProtocolViolation)?;
    let memory = instance
        .get_memory(&store, anvl_wasm::COMPONENT_CORE_MEMORY)
        .ok_or(Failure::ProtocolViolation)?;
    let inout = read_inout(
        memory.data(&store),
        invocation.inout_offset,
        invocation.inout_count,
    )?;
    let remaining = store.get_fuel().map_err(|_| Failure::ResourceExhausted)?;
    Ok(Execution {
        encoded,
        inout,
        trace: control.trace(),
        fuel_consumed: MAX_FUEL - remaining,
    })
}

fn classify_wasmi(error: wasmi::Error) -> Failure {
    if error.as_trap_code() == Some(wasmi::TrapCode::OutOfFuel) {
        Failure::FuelExhausted
    } else if let Some(failure) = error.downcast_ref::<Failure>() {
        *failure
    } else {
        Failure::GuestTrap
    }
}

impl wasmi::errors::HostError for Failure {}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_encoder::{
        CodeSection, ExportKind, ExportSection, Function, FunctionSection, Instruction,
        MemorySection, MemoryType, Module, TypeSection, ValType,
    };

    #[test]
    fn received_sequence_zero_cancellation_overrides_actual_guest_fuel_trap() {
        let mut types = TypeSection::new();
        types.ty().function([ValType::I64], [ValType::I64]);
        let mut functions = FunctionSection::new();
        functions.function(0);
        let mut memories = MemorySection::new();
        memories.memory(MemoryType {
            minimum: 1,
            maximum: Some(1),
            memory64: false,
            shared: false,
            page_size_log2: None,
        });
        let mut exports = ExportSection::new();
        exports.export(anvl_wasm::COMPONENT_CORE_EXPORT, ExportKind::Func, 0);
        exports.export(anvl_wasm::COMPONENT_CORE_MEMORY, ExportKind::Memory, 0);
        let mut function = Function::new([]);
        function
            .instruction(&Instruction::Loop(wasm_encoder::BlockType::Empty))
            .instruction(&Instruction::Br(0))
            .instruction(&Instruction::End)
            .instruction(&Instruction::LocalGet(0))
            .instruction(&Instruction::End);
        let mut code = CodeSection::new();
        code.function(&function);
        let mut module = Module::new();
        module
            .section(&types)
            .section(&functions)
            .section(&memories)
            .section(&exports)
            .section(&code);
        // Direct private engine entry intentionally bypasses execute_worker's
        // pre-execution control check. The effect-free loop really exhausts
        // fuel, then exercises each engine's post-call cancellation precedence.
        // This proves received-control handling, not asynchronous receipt timing.
        let invocation = Invocation {
            id: "terminal-precedence".into(),
            module: module.finish(),
            arguments: vec![42],
            inout_offset: 0,
            inout_count: 1,
            now: 15,
            grant: Grant {
                schema: "anvl-capability-grant/0.1".into(),
                id: "test".into(),
                issuer: ISSUER.into(),
                subject_sha256: String::new(),
                audience: AUDIENCE.into(),
                resource: anvl_wasm::TRACE_CAPABILITY.into(),
                action: anvl_wasm::TRACE_OPERATION.into(),
                scope: SCOPE.into(),
                policy: POLICY.into(),
                not_before: 10,
                not_after: 20,
                lineage: "test".into(),
                generation: 1,
            },
            revocations: vec![],
        };
        for engine in [wasmtime, wasmi] {
            let control = Control::supervised(|_, _| panic!("effect-free guest"));
            assert_eq!(
                engine(&invocation, control.clone()),
                Err(Failure::FuelExhausted)
            );
            assert!(control.trace().is_empty());
            assert_eq!(control.cancel_at(1), Err(Failure::ProtocolViolation));
            control.cancel_at(0).unwrap();
            assert_eq!(control.check(), Err(Failure::Cancelled));
            assert_eq!(
                engine(&invocation, control.clone()),
                Err(Failure::Cancelled)
            );
            assert!(control.trace().is_empty());
        }
    }
}
