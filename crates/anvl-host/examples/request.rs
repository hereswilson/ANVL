use anvl_host::{AUDIENCE, Grant, ISSUER, POLICY, SCOPE, module_sha256};
use base64::Engine as _;
use serde_json::json;
use wasm_encoder::{
    CodeSection, EntityType, ExportKind, ExportSection, Function, FunctionSection, ImportSection,
    Instruction, MemArg, MemorySection, MemoryType, Module, TypeSection, ValType,
};

fn append_u32_leb(output: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        output.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn main() {
    let engine = std::env::args().nth(1).expect("engine");
    let id = std::env::args()
        .nth(2)
        .unwrap_or_else(|| format!("contained-{engine}"));
    let scenario = std::env::args().nth(3).unwrap_or_else(|| "echo".into());
    let mut types = TypeSection::new();
    types.ty().function([ValType::I32], [ValType::I32]);
    types.ty().function([ValType::I64], [ValType::I64]);
    let mut imports = ImportSection::new();
    imports.import(
        anvl_wasm::TRACE_CAPABILITY,
        anvl_wasm::TRACE_OPERATION,
        EntityType::Function(0),
    );
    let defined_functions = if scenario == "max" { 256 } else { 1 };
    let mut functions = FunctionSection::new();
    for _ in 0..defined_functions {
        functions.function(1);
    }
    let mut memories = MemorySection::new();
    memories.memory(MemoryType {
        minimum: 1,
        maximum: Some(1),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut exports = ExportSection::new();
    exports.export(anvl_wasm::COMPONENT_CORE_EXPORT, ExportKind::Func, 1);
    exports.export(anvl_wasm::COMPONENT_CORE_MEMORY, ExportKind::Memory, 0);
    let mut function = if scenario == "max" {
        Function::new([(15, ValType::I64)])
    } else {
        Function::new([])
    };
    match scenario.as_str() {
        "echo" => {
            function
                .instruction(&Instruction::I32Const(0))
                .instruction(&Instruction::LocalGet(0))
                .instruction(&Instruction::I32WrapI64)
                .instruction(&Instruction::Call(0))
                .instruction(&Instruction::I64ExtendI32U)
                .instruction(&Instruction::I64Store(MemArg {
                    offset: 0,
                    align: 3,
                    memory_index: 0,
                }))
                .instruction(&Instruction::LocalGet(0))
                .instruction(&Instruction::End);
        }
        "fuel" => {
            function
                .instruction(&Instruction::Loop(wasm_encoder::BlockType::Empty))
                .instruction(&Instruction::Br(0))
                .instruction(&Instruction::End)
                .instruction(&Instruction::LocalGet(0))
                .instruction(&Instruction::End);
        }
        "trap" => {
            function
                .instruction(&Instruction::Unreachable)
                .instruction(&Instruction::LocalGet(0))
                .instruction(&Instruction::End);
        }
        "bad-conversion" => {
            function
                .instruction(&Instruction::F32Const(wasm_encoder::Ieee32::new(
                    0x7fc0_0000,
                )))
                .instruction(&Instruction::I64TruncF32S)
                .instruction(&Instruction::End);
        }
        "panic" => {
            function
                .instruction(&Instruction::I64Const(256))
                .instruction(&Instruction::End);
        }
        "max" => {
            for _ in 0..99_992 {
                function.instruction(&Instruction::Nop);
            }
            function
                .instruction(&Instruction::I32Const(0))
                .instruction(&Instruction::LocalGet(0))
                .instruction(&Instruction::I32WrapI64)
                .instruction(&Instruction::Call(0))
                .instruction(&Instruction::I64ExtendI32U)
                .instruction(&Instruction::I64Store(MemArg {
                    offset: 0,
                    align: 3,
                    memory_index: 0,
                }))
                .instruction(&Instruction::LocalGet(0))
                .instruction(&Instruction::End);
        }
        _ => panic!("unknown scenario"),
    }
    let mut code = CodeSection::new();
    code.function(&function);
    for _ in 1..defined_functions {
        let mut helper = Function::new([(15, ValType::I64)]);
        helper
            .instruction(&Instruction::LocalGet(0))
            .instruction(&Instruction::End);
        code.function(&helper);
    }
    let mut module = Module::new();
    module
        .section(&types)
        .section(&imports)
        .section(&functions)
        .section(&memories)
        .section(&exports)
        .section(&code);
    let mut module = module.finish();
    if scenario == "max" {
        let remaining = 1_048_576usize
            .checked_sub(module.len())
            .expect("base module below maximum");
        let payload_len = (1..remaining)
            .find(|length| {
                let mut encoded = Vec::new();
                append_u32_leb(&mut encoded, *length as u32);
                1 + encoded.len() + length == remaining
            })
            .expect("custom section fits exact maximum");
        module.push(0);
        append_u32_leb(&mut module, payload_len as u32);
        module.resize(1_048_576, 0);
    }
    let grant = Grant {
        schema: "anvl-capability-grant/0.1".into(),
        id: format!("grant-{id}"),
        issuer: ISSUER.into(),
        subject_sha256: module_sha256(&module),
        audience: AUDIENCE.into(),
        resource: anvl_wasm::TRACE_CAPABILITY.into(),
        action: anvl_wasm::TRACE_OPERATION.into(),
        scope: SCOPE.into(),
        policy: POLICY.into(),
        not_before: 10,
        not_after: 20,
        lineage: format!("lineage-{id}"),
        generation: 1,
    };
    println!(
        "{}",
        json!({"schema":"anvl-host-request/0.1","invocation_id":id,"engine":engine,"module_base64":base64::engine::general_purpose::STANDARD.encode(module),"arguments":[42],"inout_offset":0,"inout_count":if scenario == "echo" || scenario == "max" {1} else {0},"now":15,"grant":grant,"revocations":[]})
    );
}
