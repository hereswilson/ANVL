//! Bounded, import-free Core Wasm for a single read-only text entry.
//! This is a private browser ABI, separate from restricted Core and Component admission.
#![forbid(unsafe_code)]

mod cells;
mod emit;
mod heap;
mod layout;
mod numeric;
mod utf8;

use anvl_elaborate::library;
use anvl_runtime::{ParameterMode, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::{SsaType, VerifiedProgram};
use anvl_type::{CanonicalType, PrimitiveType};
use layout::Layouts;
use std::{
    collections::BTreeMap,
    env, fs,
    io::{Read, Write},
    path::Path,
    process::ExitCode,
};
use wasm_encoder::{
    BlockType::Empty,
    CodeSection, ConstExpr, CustomSection, ExportKind, ExportSection, Function, FunctionSection,
    GlobalSection, GlobalType, MemorySection, MemoryType, Module, TypeSection,
    ValType::{I32, I64},
};

type Result<T> = std::result::Result<T, String>;

// Page 0 is overwritten with each input. Its decoded text object precedes the
// return area. Data segments and the per-invocation arena start on page 6.
const INPUT: u32 = 65_536;
const RESULT: u32 = INPUT + 8 + 4 * 65_536;
const STATIC: u32 = 6 * 65_536;
const MEMORY_END: u32 = 16 * 1024 * 1024;
// Calls in progress share this many cells of the engine's stack.
const CALL_CELLS: u32 = 49_152;
// Blocks run and characters compared, unless the page gives `run` a limit.
const DEFAULT_WORK: i32 = 2_000_000;
const STATUS: u32 = 0;
const CELLS: u32 = 1;
const FUEL: u32 = 2;
// The function to name when a limit stops the program, counted from one.
const WHERE: u32 = 3;
const BUMP: u32 = 4;
const ALLOC: u32 = 1;
const FROM_CHAR: u32 = 2;
const CONCAT: u32 = 3;
const EQUAL: u32 = 4;
const WIDE_TO_FLOAT: u32 = 5;
const ENCODE: u32 = 6;
const SLICE: u32 = 7;
const FIRST_USER: u32 = 8;

/// (length: i32, work: i32) -> i32. Zero work selects the default limit. The
/// result is the address of the return cells. For a program that returns text
/// it is the address of a u32 length and that many UTF-8 bytes.
fn entry(index: u32, start: u32, globals: u32, text: bool) -> Function {
    let mut f = Function::new([]);
    // A trap can leave consumed boxes linked into the previous arena.
    for head in BUMP + 1..globals {
        f.instructions().i32_const(0).global_set(head);
    }
    let mut c = f.instructions();
    c.i32_const(0)
        .global_set(STATUS)
        .i32_const(0)
        .global_set(WHERE)
        .i32_const(CALL_CELLS as i32)
        .global_set(CELLS)
        .i32_const(DEFAULT_WORK)
        .local_get(1)
        .local_get(1)
        .i32_eqz()
        .select()
        .global_set(FUEL)
        .i32_const(start as i32)
        .global_set(BUMP)
        .local_get(0)
        .i32_const(65536)
        .i32_gt_u()
        .if_(Empty)
        .i32_const(3)
        .global_set(STATUS)
        .unreachable()
        .end()
        .i32_const(INPUT as i32)
        .local_get(0)
        .i32_store(word(0))
        .i32_const(INPUT as i32)
        .local_get(0)
        .call(0)
        .i32_store(word(4))
        .i64_const(INPUT.into())
        .call(index)
        .i32_const(RESULT as i32);
    if text {
        c.i32_const(0)
            .global_set(WHERE)
            .i64_load(word(0))
            .i32_wrap_i64()
            .call(ENCODE);
    }
    c.end();
    f
}

fn word(offset: u32) -> wasm_encoder::MemArg {
    wasm_encoder::MemArg {
        offset: offset.into(),
        align: 2,
        memory_index: 0,
    }
}

#[derive(Default)]
struct Symbols<'a> {
    functions: BTreeMap<&'a anvl_semantic::DigestDescriptor, u32>,
    // All guest parameters use i64 cells. All results use the return area.
    signatures: BTreeMap<u32, u32>,
    // One private free-list head per recycled payload width, in i64 cells.
    box_heads: BTreeMap<u32, u32>,
    literals: BTreeMap<&'a str, u32>,
    data: Vec<u8>,
}

impl<'a> Symbols<'a> {
    fn literal(&mut self, s: &'a str) -> Result<()> {
        if self.literals.contains_key(s) {
            return Ok(());
        }
        self.literals.insert(s, STATIC + self.data.len() as u32);
        self.data.extend((s.len() as u32).to_le_bytes());
        self.data.extend((s.chars().count() as u32).to_le_bytes());
        for ch in s.chars() {
            self.data.extend((ch as u32).to_le_bytes());
        }
        if self.data.len() > anvl_wasm::MAX_MODULE_BYTES {
            return Err("literal budget exceeded".into());
        }
        Ok(())
    }
}

fn module(
    program: &VerifiedProgram,
    layouts: &mut Layouts<'_>,
    name: impl Fn(&anvl_semantic::DigestDescriptor) -> String,
    label: impl Fn(&anvl_semantic::DigestDescriptor) -> String,
) -> Result<Vec<u8>> {
    use anvl_ssa::{Constant, Operation, PureOperation};
    use wasm_encoder::{DataSection, ElementSection, Elements, RefType, TableSection, TableType};
    if program.target_pointer_width() != TargetPointerWidth::W32 || program.functions().len() > 128
    {
        return Err("requires a W32 program with at most 128 functions".into());
    }
    let mut types = TypeSection::new();
    let mut functions = FunctionSection::new();
    let mut code = CodeSection::new();
    for (params, result, body) in [
        (&[I32][..], I32, utf8::decoder()),
        (&[I32], I32, heap::allocator()),
        (&[I64], I64, heap::from_char()),
        (&[I64, I64], I64, heap::concat()),
        (&[I64, I64], I32, heap::equal()),
        (&[I64, I64, I32, I32], I64, numeric::wide_to_float()),
        (&[I32], I32, utf8::encoder()),
        (&[I64, I64, I64], I64, heap::slice()),
    ] {
        functions.function(types.len());
        types.ty().function(params.iter().copied(), [result]);
        code.function(&body);
    }
    let mut symbols = Symbols::default();
    let mut allocating = false;
    for (i, item) in program.functions().iter().enumerate() {
        let fun = item.function();
        symbols
            .functions
            .insert(fun.subject(), FIRST_USER + i as u32);
        let mut cells = 0;
        for ty in fun.signature().parameters() {
            let layout = layouts.layout(ty);
            cells += layout.map_err(|e| name(fun.subject()) + &e)?.words();
        }
        if cells > 1000 {
            return Err(name(fun.subject()) + "its parameters need more than 1000 cells");
        }
        let signature = symbols.signatures.entry(cells).or_insert_with(|| {
            let index = types.len();
            types
                .ty()
                .function(std::iter::repeat_n(I64, cells as usize), []);
            index
        });
        functions.function(*signature);
        for ins in fun.blocks_ref().iter().flat_map(|b| b.instructions()) {
            match ins.operation() {
                Operation::Constant(Constant::Text(s)) => symbols.literal(s)?,
                Operation::Pure {
                    operation: PureOperation::Unbox,
                    result_type,
                    ..
                } => {
                    let words = layouts.layout(result_type)?.words();
                    if words != 0 {
                        let head = BUMP + 1 + symbols.box_heads.len() as u32;
                        symbols.box_heads.entry(words).or_insert(head);
                    }
                }
                Operation::Allocate { .. } => {
                    allocating = true;
                    symbols.literal("")?;
                }
                _ => {}
            }
        }
    }
    let index = symbols.functions[program.entry()];
    let signature = program.functions()[(index - FIRST_USER) as usize]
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
    let text =
        *signature.result() == SsaType::Language(CanonicalType::Primitive(PrimitiveType::Text));
    allocating |= text;
    for (number, item) in (1..).zip(program.functions()) {
        let body = emit::function(item, number, &symbols, layouts)
            .map_err(|e| name(item.function().subject()) + &e)?;
        code.function(&body);
        if code.byte_len() > anvl_wasm::MAX_MODULE_BYTES {
            return Err("text module too large".into());
        }
    }
    let start = (STATIC + symbols.data.len() as u32).next_multiple_of(8);
    let wrapper = functions.len();
    functions.function(types.len());
    types.ty().function([I32, I32], [I32]);
    let global_count = BUMP + 1 + symbols.box_heads.len() as u32;
    code.function(&entry(index, start, global_count, text));
    for global in [STATUS, WHERE] {
        functions.function(types.len());
        let mut read = Function::new([]);
        read.instructions().global_get(global).end();
        code.function(&read);
    }
    types.ty().function([], [I32]);

    let mut memory = MemorySection::new();
    let pages = if allocating {
        MEMORY_END / 65536
    } else {
        start.div_ceil(65536)
    };
    memory.memory(MemoryType {
        minimum: pages.into(),
        maximum: Some(pages.into()),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    // Only verified ANVL functions can be used as comparator or copy callbacks.
    let mut tables = TableSection::new();
    let size = program.functions().len() as u64;
    tables.table(TableType {
        element_type: RefType::FUNCREF,
        minimum: size,
        maximum: Some(size),
        table64: false,
        shared: false,
    });
    let mut elements = ElementSection::new();
    elements.active(
        None,
        &ConstExpr::i32_const(0),
        Elements::Functions((FIRST_USER..wrapper).collect::<Vec<_>>().into()),
    );
    let mut data = DataSection::new();
    if !symbols.data.is_empty() {
        data.active(0, &ConstExpr::i32_const(STATIC as i32), symbols.data);
    }
    let mut globals = GlobalSection::new();
    for _ in 0..global_count {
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
        .export("status", ExportKind::Func, wrapper + 1)
        .export("where", ExportKind::Func, wrapper + 2);
    let labels = program.functions().iter();
    let labels = labels.map(|item| label(item.function().subject()));
    let labels = serde_json::Value::from(labels.collect::<Vec<_>>());
    let mut module = Module::new();
    module
        .section(&types)
        .section(&functions)
        .section(&tables)
        .section(&memory)
        .section(&globals)
        .section(&exports)
        .section(&elements)
        .section(&code)
        .section(&data)
        .section(&CustomSection {
            name: "anvl.text.result.v1".into(),
            data: description.to_string().into_bytes().into(),
        })
        .section(&CustomSection {
            name: "anvl.text.functions.v1".into(),
            data: labels.to_string().into_bytes().into(),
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

fn compile(path: &Path, program: &[u8], with_library: bool) -> Result<Vec<u8>> {
    let mut source = program.to_vec();
    if with_library {
        library::append(&mut source);
    }
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap());
    let mut diagnostic = None;
    let compiled = anvl_elaborate::compile_source_with_admission_and_diagnostics(
        &source,
        TargetPointerWidth::W32,
        &mut budget,
        &mut diagnostic,
    )
    .map_err(|e| {
        let (text, path) = match &mut diagnostic {
            Some(issue) => library::relocate(program, path, issue),
            None => (program, path),
        };
        e.report(diagnostic.as_ref(), path, text)
    })?;
    let context = compiled
        .program
        .nominal_context()
        .ok_or("missing nominal context")?;
    // A function's name in its source and where that declares it. A text
    // operation used as a function value has no declaration.
    let declared = |subject: &anvl_semantic::DigestDescriptor, path: &Path| {
        let mut copies = context.function_instantiations();
        let origin = copies.find_map(|(copy, origin, _)| (copy == subject).then_some(origin));
        let place = compiled.function_places.get(origin.unwrap_or(subject))?;
        let name = compiled.instance_names.get(subject).unwrap_or(&place.name);
        let position = match library::locate(program.len(), place.offset) {
            Some((file, text, at)) => {
                anvl_elaborate::source_position(Path::new(file), text.as_bytes(), at)
            }
            None => anvl_elaborate::source_position(path, program, place.offset),
        };
        Some((name.clone(), position))
    };
    let name = |subject: &_| match declared(subject, path) {
        Some((name, position)) => format!("{position}: function `{name}`: "),
        None => "built-in function: ".into(),
    };
    // A page can be published, so it must not reveal the folders of this computer.
    let file = Path::new(path.file_name().unwrap_or_default());
    let label = |subject: &_| match declared(subject, file) {
        Some((name, position)) => format!("`{name}` ({position})"),
        None => "a built-in function".into(),
    };
    module(
        &compiled.program,
        &mut Layouts {
            context: &context,
            names: &compiled.display_names,
            budget: &mut budget,
        },
        name,
        label,
    )
}

fn run() -> Result<()> {
    let args = env::args_os().skip(1).take(4).collect::<Vec<_>>();
    let (path, out, with_library) = match args.as_slice() {
        [path, out] => (path, out, false),
        [path, out, flag] if flag == "--std" => (path, out, true),
        _ => return Err("usage: anvl-text FILE.anvl NEW_FILE.wasm [--std]".into()),
    };
    let mut source = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(65537).read_to_end(&mut source))
        .map_err(|e| e.to_string())?;
    if source.len() > 65536 {
        return Err("source exceeds 65536 bytes".into());
    }
    let wasm = compile(Path::new(path), &source, with_library)?;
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
    use super::{Path, Result};

    fn compile(source: impl AsRef<[u8]>) -> Result<Vec<u8>> {
        super::compile(Path::new("page.anvl"), source.as_ref(), false)
    }

    fn compile_with_library(source: impl AsRef<[u8]>) -> Result<Vec<u8>> {
        super::compile(Path::new("page.anvl"), source.as_ref(), true)
    }

    #[test]
    fn text_values_and_collection_programs_compile() {
        for source in [
            "module main; fn main(src:text)->text { \"abc\" }",
            "module main; fn main(src:text)->usize { text::byte_len(\"abc\") }",
            "module main; fn main(src:text)->u8 { match text::byte_len(src) { 0_usize=>1_u8, _=>2_u8, } }",
        ] {
            compile(source).unwrap();
        }
        compile_with_library(include_bytes!("../../../../examples/word_frequency.anvl")).unwrap();
    }

    #[test]
    fn rejects_unsupported_entries_and_outputs_before_emission() {
        for (source, reason) in [
            (
                "fn main(v:i64)->i64 { v }",
                "expected one read-only text parameter",
            ),
            (
                "fn main(src:text)->Box<usize> !{alloc} { box(1_usize) }",
                "invalid entry return",
            ),
        ] {
            assert_eq!(
                compile(format!("module main; {source}")).unwrap_err(),
                reason
            );
        }
    }

    // Positions are counted by hand. Decision 0004 counts a CRLF as one line
    // break and columns in Unicode scalars. The advice is what anvl check adds.
    #[test]
    fn source_errors_name_a_line_a_column_and_advice() {
        for (source, report) in [
            (
                "module main;\n\nfn main(src: text) -> i64 { missing }\n",
                "page.anvl:3:29: N2001: Nothing here is named `missing`.",
            ),
            (
                "module main;\r\nfn main(src: text) -> i64 {\r\n    let a = \"水🦀\"; i64(a)\r\n}",
                "page.anvl:3:23: T3001: `text` cannot be converted to `i64`.",
            ),
            (
                "module main;\nfn main(src: text) -> usize { let u8 = 1_usize; u8 }",
                "page.anvl:2:35: N2002: Declaration duplicates or shadows a visible name. \
                 Choose a distinct name, for example `u8_1`.",
            ),
            (
                "module main;\nfn main(src: text) -> usize { let a = 1_usize a }",
                "page.anvl:2:47: P1101: Expected `;` before `a`.",
            ),
        ] {
            assert_eq!(
                compile(source).unwrap_err(),
                format!("source admission failed: {report}")
            );
        }
    }

    #[test]
    fn a_name_the_library_also_uses_is_reported_where_the_page_declares_it() {
        let page =
            include_str!("../../../../examples/basics/app_feedback/reports/std_name_clash.anvl");
        let report = compile_with_library(page).unwrap_err();
        for part in [
            "page.anvl:3:4: N2002: `value` is also a name in library/vec.anvl:",
            "which --std adds to this file. Choose a distinct name, for example `value_1`.",
        ] {
            assert!(report.contains(part), "{report}");
        }
        // Without the library the name is free.
        compile(page).unwrap();
    }
}
