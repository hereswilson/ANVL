use anvl_elaborate::compile_source;
use anvl_runtime::TargetPointerWidth;
use wasm_encoder::{
    BlockType, CodeSection, Component, ComponentBuilder, ComponentTypeSection, Function,
    FunctionSection, Instruction, MemorySection, MemoryType, Module, PrimitiveValType, RefType,
    StartSection, TableSection, TableType, TypeSection, ValType,
};

#[path = "support/component_mutants.rs"]
#[allow(dead_code)]
mod component_mutants;

#[test]
fn typed_projection_packages_the_exact_shared_semantic_core_deterministically() {
    for source in [
        "module main; fn main(value: u8) -> u8 !{} { value }",
        "module main; fn main(inout flag: bool) -> bool !{} { flag = true; flag }",
        "module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 2_u8; 1_u8 / 0_u8 } fn main(inout value: u8) -> u8 !{panic} { leaf(inout value) }",
    ] {
        let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W32).unwrap();
        let expected = anvl_wasm::emit_component_core(&compiled.program).unwrap();
        let component = anvl_wasm::emit_component(&compiled.program)
            .expect("approved typed projection must be implemented");
        assert_eq!(
            component.resources().component_bytes,
            component.bytes().len()
        );
        assert_eq!(component.core().bytes(), expected.bytes());
        assert_eq!(&component.bytes()[..8], b"\0asm\x0d\0\x01\0");
        assert!(component.bytes().len() <= anvl_wasm::MAX_MODULE_BYTES);
        assert!(
            component
                .bytes()
                .windows(expected.bytes().len())
                .any(|bytes| bytes == expected.bytes())
        );
        assert!(
            component
                .bytes()
                .windows(component.adapter().len())
                .any(|bytes| bytes == component.adapter())
        );
        assert!(component.wit().contains("panic-info"));
        assert!(component.wit().contains("observation"));
        let again = anvl_wasm::emit_component(&compiled.program).unwrap();
        assert_eq!(component.bytes(), again.bytes());
        assert_eq!(component.wit(), again.wit());
        assert!(anvl_wasm::validate(component.bytes()).is_err());
    }
}

#[test]
fn complete_nested_resources_are_recomputed_before_admission() {
    let compiled = compile_source(
        b"module main; fn main(inout value: u8, flag: bool) -> u8 !{} { value = 7_u8; if flag { value } else { 9_u8 } }",
        TargetPointerWidth::W32,
    )
    .unwrap();
    let component = anvl_wasm::emit_component(&compiled.program).unwrap();
    let resources = anvl_wasm::admit_component(
        component.bytes(),
        component.core().bytes(),
        component.adapter(),
        component.export_name(),
        false,
    )
    .expect("actual nested Component must be independently admitted");
    assert_eq!(resources.component_bytes, component.bytes().len());
    assert_eq!(resources.core_modules, 2);
    assert_eq!(resources.core_instances, 2);
    assert_eq!(resources.memory_pages, 1);
    assert_eq!(resources.tables, 0);
    assert_eq!(resources.handles, 0);
    assert_eq!(resources.start_functions, 0);
    assert_eq!(
        resources.core_functions,
        compiled.program.functions().len() + 2
    );
    assert!(resources.function_locals <= 4096);
    assert!(resources.function_operators <= 100_000);
    assert!(resources.control_depth <= 64);
    assert!(resources.operand_stack <= 4096);
}

fn excessive_module(functions: usize, locals: u32, operators: usize) -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([], []);
    let mut declarations = FunctionSection::new();
    let mut code = CodeSection::new();
    for index in 0..functions {
        declarations.function(0);
        let mut function = Function::new(
            (index == 0 && locals > 0).then_some((locals, wasm_encoder::ValType::I64)),
        );
        for _ in 0..operators {
            function.instruction(&wasm_encoder::Instruction::Nop);
        }
        function.instruction(&wasm_encoder::Instruction::End);
        code.function(&function);
    }
    let mut module = Module::new();
    module.section(&types).section(&declarations).section(&code);
    module.finish()
}

fn control_or_stack_module(control_depth: usize, operand_stack: usize) -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([], []);
    let mut declarations = FunctionSection::new();
    declarations.function(0);
    let mut function = Function::new([]);
    for _ in 0..control_depth {
        function.instruction(&Instruction::I32Const(1));
        function.instruction(&Instruction::If(BlockType::Empty));
    }
    for _ in 0..control_depth {
        function.instruction(&Instruction::End);
    }
    for _ in 0..operand_stack {
        function.instruction(&Instruction::I32Const(0));
    }
    for _ in 0..operand_stack {
        function.instruction(&Instruction::Drop);
    }
    function.instruction(&Instruction::End);
    let mut code = CodeSection::new();
    code.function(&function);
    let mut module = Module::new();
    module.section(&types).section(&declarations).section(&code);
    module.finish()
}

fn component_with_modules(first: &[u8], second: &[u8]) -> Vec<u8> {
    let mut component = ComponentBuilder::default();
    component.core_module_raw(None, first);
    component.core_module_raw(None, second);
    component.finish()
}

#[test]
fn admission_rejects_nested_binding_feature_and_resource_mutations() {
    let parameters = (0..17)
        .map(|index| format!("inout p{index}: u8"))
        .collect::<Vec<_>>()
        .join(", ");
    let source = format!("module main; fn main({parameters}) -> u8 !{{}} {{ p0 }}");
    let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W32).unwrap();
    let artifact = anvl_wasm::emit_component(&compiled.program).unwrap();
    let admit = |bytes: &[u8], core: &[u8], adapter: &[u8]| {
        anvl_wasm::admit_component(bytes, core, adapter, artifact.export_name(), false)
    };
    assert!(
        admit(
            artifact.bytes(),
            artifact.adapter(),
            artifact.core().bytes()
        )
        .is_err()
    );
    assert!(
        anvl_wasm::admit_component(
            artifact.bytes(),
            artifact.core().bytes(),
            artifact.adapter(),
            "wrong",
            false,
        )
        .is_err()
    );

    let growth = component_mutants::corrupt_adapter(artifact.adapter(), "growth");
    let component =
        component_mutants::replace_module(artifact.bytes(), artifact.adapter(), &growth);
    assert!(
        admit(&component, artifact.core().bytes(), &growth)
            .unwrap_err()
            .contains("instruction")
    );

    let empty = Module::new().finish();
    let component = component_mutants::append_module(artifact.bytes(), &empty);
    assert!(admit(&component, artifact.core().bytes(), artifact.adapter()).is_err());

    for (functions, locals, operators, expected) in [
        (257, 0, 0, "function budget"),
        (1, 4097, 0, "local budget"),
        (1, 0, 100_001, "operator budget"),
    ] {
        let hostile = excessive_module(functions, locals, operators);
        let mut component = ComponentBuilder::default();
        component.core_module_raw(None, &hostile);
        component.core_module_raw(None, &empty);
        let bytes = component.finish();
        assert!(
            anvl_wasm::admit_component(&bytes, &hostile, &empty, "unused", false)
                .unwrap_err()
                .contains(expected)
        );
    }

    for (hostile, expected) in [
        (control_or_stack_module(65, 0), "control depth"),
        (control_or_stack_module(0, 4097), "operand stack"),
    ] {
        let bytes = component_with_modules(&hostile, &empty);
        assert!(
            anvl_wasm::admit_component(&bytes, &hostile, &empty, "unused", false)
                .unwrap_err()
                .contains(expected)
        );
    }

    let mut memories = MemorySection::new();
    memories.memory(MemoryType {
        minimum: 3,
        maximum: Some(3),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut hostile_memory = Module::new();
    hostile_memory.section(&memories);
    let hostile_memory = hostile_memory.finish();
    let bytes = component_with_modules(&hostile_memory, &empty);
    assert!(
        anvl_wasm::admit_component(&bytes, &hostile_memory, &empty, "unused", false)
            .unwrap_err()
            .contains("memory")
    );

    let mut tables = TableSection::new();
    tables.table(TableType {
        element_type: RefType::FUNCREF,
        table64: false,
        minimum: 0,
        maximum: Some(0),
        shared: false,
    });
    let mut hostile_table = Module::new();
    hostile_table.section(&tables);
    let hostile_table = hostile_table.finish();
    let bytes = component_with_modules(&hostile_table, &empty);
    assert!(
        anvl_wasm::admit_component(&bytes, &hostile_table, &empty, "unused", false)
            .unwrap_err()
            .contains("tables")
    );

    let mut hostile_start = Module::new();
    let mut start_types = TypeSection::new();
    start_types.ty().function([], []);
    let mut start_functions = FunctionSection::new();
    start_functions.function(0);
    let mut start_code = CodeSection::new();
    let mut start_body = Function::new([]);
    start_body.instruction(&Instruction::End);
    start_code.function(&start_body);
    hostile_start
        .section(&start_types)
        .section(&start_functions)
        .section(&StartSection { function_index: 0 })
        .section(&start_code);
    let hostile_start = hostile_start.finish();
    let bytes = component_with_modules(&hostile_start, &empty);
    assert!(
        anvl_wasm::admit_component(&bytes, &hostile_start, &empty, "unused", false)
            .unwrap_err()
            .contains("initializer")
    );

    assert!(
        anvl_wasm::admit_component(
            &vec![0; anvl_wasm::MAX_MODULE_BYTES + 1],
            &[],
            &[],
            "unused",
            false,
        )
        .unwrap_err()
        .contains("byte budget")
    );
}

#[test]
fn admission_rejects_deep_aggregate_handle_and_async_component_types() {
    let mut deep = ComponentTypeSection::new();
    deep.defined_type()
        .record([("hidden", PrimitiveValType::String)]);
    let mut component = Component::new();
    component.section(&deep);
    assert!(
        anvl_wasm::admit_component(&component.finish(), &[], &[], "unused", false)
            .unwrap_err()
            .contains("type")
    );

    let mut handle = ComponentTypeSection::new();
    handle.resource(ValType::I32, None);
    let mut component = Component::new();
    component.section(&handle);
    assert!(
        anvl_wasm::admit_component(&component.finish(), &[], &[], "unused", false)
            .unwrap_err()
            .contains("handles")
    );

    let mut asynchronous = ComponentTypeSection::new();
    asynchronous
        .function()
        .async_(true)
        .params([] as [(&str, PrimitiveValType); 0])
        .result(None);
    let mut component = Component::new();
    component.section(&asynchronous);
    assert!(
        anvl_wasm::admit_component(&component.finish(), &[], &[], "unused", false)
            .unwrap_err()
            .contains("async")
    );
}
