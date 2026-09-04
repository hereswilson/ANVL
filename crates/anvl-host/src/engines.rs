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
    if function.ty(&store).params().len() != invocation.arguments.len() {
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
    if function.ty(&store).params().len() != invocation.arguments.len() {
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
