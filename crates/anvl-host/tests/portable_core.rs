use anvl_host::{EngineKind, Failure, execute_portable_core};
use wasm_encoder::{
    CodeSection, ExportKind, ExportSection, Function, FunctionSection, Instruction, Module,
    TypeSection, ValType,
};

fn module(value: i64) -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([], [ValType::I64]);
    let mut functions = FunctionSection::new();
    functions.function(0);
    let mut exports = ExportSection::new();
    exports.export(anvl_wasm::EXPORT, ExportKind::Func, 0);
    let mut function = Function::new([]);
    function
        .instruction(&Instruction::I64Const(value))
        .instruction(&Instruction::End);
    let mut code = CodeSection::new();
    code.function(&function);
    let mut module = Module::new();
    module
        .section(&types)
        .section(&functions)
        .section(&exports)
        .section(&code);
    module.finish()
}

#[test]
fn executes_the_exact_portable_core_with_both_engines() {
    for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
        assert_eq!(execute_portable_core(engine, &module(42)), Ok(42));
    }
}

#[test]
fn rejects_a_non_wasm_subject_before_execution() {
    for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
        assert_eq!(
            execute_portable_core(engine, b"not wasm"),
            Err(Failure::ProtocolViolation)
        );
    }
}
