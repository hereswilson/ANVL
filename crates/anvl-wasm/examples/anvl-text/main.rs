//! Bounded, import-free Core Wasm for a single read-only text entry.
//! This is a private browser ABI, separate from restricted Core and Component admission.
#![forbid(unsafe_code)]

mod emit;
mod layout;
mod numeric;
mod utf8;

use anvl_runtime::{ParameterMode, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::{SsaType, VerifiedProgram};
use anvl_type::{CanonicalType, PrimitiveType};
use layout::Layouts;
use std::{
    collections::BTreeMap,
    env, fs,
    io::{Read, Write},
    process::ExitCode,
};
use wasm_encoder::{
    BlockType::Empty,
    CodeSection, ConstExpr, CustomSection, ExportKind, ExportSection, Function, FunctionSection,
    GlobalSection, GlobalType, MemorySection, MemoryType, Module, TypeSection,
    ValType::{I32, I64},
};

type Result<T> = std::result::Result<T, String>;

// First page for UTF-8, four for decoded scalars, last page for return cells.
const RESULT: u32 = 5 * 65536;
const STATUS: u32 = 0;
const DEPTH: u32 = 1;
const FUEL: u32 = 2;
const SCALARS: u32 = 3;

fn entry(index: u32) -> Function {
    let mut f = Function::new([]);
    f.instructions()
        .i32_const(0)
        .global_set(STATUS)
        .i32_const(0)
        .global_set(DEPTH)
        .i32_const(2_000_000)
        .global_set(FUEL)
        .local_get(0)
        .i32_const(65536)
        .i32_gt_u()
        .if_(Empty)
        .i32_const(3)
        .global_set(STATUS)
        .unreachable()
        .end()
        .local_get(0)
        .call(0)
        .global_set(SCALARS)
        .local_get(0)
        .i64_extend_i32_u()
        .call(index)
        .i32_const(RESULT as i32)
        .end();
    f
}

fn module(program: &VerifiedProgram, layouts: &mut Layouts<'_>) -> Result<Vec<u8>> {
    if program.target_pointer_width() != TargetPointerWidth::W32 || program.functions().len() > 128
    {
        return Err("requires a W32 program with at most 128 functions".into());
    }
    let mut types = TypeSection::new();
    let mut functions = FunctionSection::new();
    let mut code = CodeSection::new();
    types.ty().function([I32], [I32]);
    functions.function(0);
    code.function(&utf8::decoder());
    let calls = program
        .functions()
        .iter()
        .enumerate()
        .map(|(i, f)| (f.function().subject(), 1 + i as u32))
        .collect::<BTreeMap<_, _>>();
    let index = calls[program.entry()];
    let signature = program.functions()[index as usize - 1]
        .function()
        .signature();
    if signature.parameters()
        != [SsaType::Language(CanonicalType::Primitive(
            PrimitiveType::Text,
        ))]
        || signature.parameter_modes() != [ParameterMode::Read]
    {
        return Err("expected one read-only text parameter".into());
    }
    let description = layouts.layout(signature.result())?.describe()?;
    for item in program.functions() {
        let fun = item.function();
        let (params, body) = emit::function(fun, &calls, layouts)?;
        types
            .ty()
            .function(std::iter::repeat_n(I64, params as usize), []);
        functions.function(calls[fun.subject()]);
        code.function(&body);
        if code.byte_len() > anvl_wasm::MAX_MODULE_BYTES {
            return Err("text module too large".into());
        }
    }
    let wrapper = functions.len();
    functions.function(0);
    code.function(&entry(index));
    types.ty().function([], [I32]);
    functions.function(wrapper);
    let mut status = Function::new([]);
    status.instructions().global_get(STATUS).end();
    code.function(&status);

    let mut memory = MemorySection::new();
    memory.memory(MemoryType {
        minimum: 6,
        maximum: Some(6),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut globals = GlobalSection::new();
    for _ in 0..4 {
        globals.global(
            GlobalType {
                val_type: I32,
                mutable: true,
                shared: false,
            },
            &ConstExpr::i32_const(0),
        );
    }
    let mut exports = ExportSection::new();
    exports
        .export("memory", ExportKind::Memory, 0)
        .export("run", ExportKind::Func, wrapper)
        .export("status", ExportKind::Func, wrapper + 1);
    let mut module = Module::new();
    module
        .section(&types)
        .section(&functions)
        .section(&memory)
        .section(&globals)
        .section(&exports)
        .section(&code)
        .section(&CustomSection {
            name: "anvl.text.result.v1".into(),
            data: description.to_string().into_bytes().into(),
        });
    let bytes = module.finish();
    if bytes.len() > anvl_wasm::MAX_MODULE_BYTES {
        return Err("text module too large".into());
    }
    wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
        .validate_all(&bytes)
        .map_err(|e| format!("invalid emitted Wasm: {e}"))?;
    Ok(bytes)
}

fn compile(source: &[u8]) -> Result<Vec<u8>> {
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1_000_000, 100_000, 256).unwrap());
    let compiled =
        anvl_elaborate::compile_source_with_admission(source, TargetPointerWidth::W32, &mut budget)
            .map_err(|e| format!("source admission failed: {e:?}"))?;
    let context = compiled
        .program
        .nominal_context()
        .ok_or("missing nominal context")?;
    module(
        &compiled.program,
        &mut Layouts {
            context: &context,
            names: &compiled.display_names,
            budget: &mut budget,
        },
    )
}

fn run() -> Result<()> {
    let args = env::args_os().skip(1).take(3).collect::<Vec<_>>();
    let [path, out] = args.as_slice() else {
        return Err("usage: anvl-text FILE.anvl NEW_FILE.wasm".into());
    };
    let mut source = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(65537).read_to_end(&mut source))
        .map_err(|e| e.to_string())?;
    if source.len() > 65536 {
        return Err("source exceeds 65536 bytes".into());
    }
    let wasm = compile(&source)?;
    fs::File::create_new(out)
        .and_then(|mut f| f.write_all(&wasm))
        .map_err(|e| format!("cannot create output: {e}"))?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("anvl-text: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::compile;

    #[test]
    fn rejects_unsupported_entries_and_outputs_before_emission() {
        for (source, reason) in [
            (
                "fn main(v:i64)->i64 { v }",
                "expected one read-only text parameter",
            ),
            (
                "fn main(src:text)->text { \"abc\" }",
                "text returns are unsupported",
            ),
            (
                "fn main(src:text)->usize { text::byte_len(\"abc\") }",
                "only scalar constants are supported",
            ),
        ] {
            let source = format!("module main; {source}");
            assert_eq!(compile(source.as_bytes()).unwrap_err(), reason);
        }
    }
}
