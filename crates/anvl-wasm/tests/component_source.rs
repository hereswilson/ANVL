//! Actual checked-source inputs, not hand-authored semantic replacements.
mod common;
#[path = "support/component_mutants.rs"]
mod component_mutants;

use anvl_elaborate::{Compilation, compile_source};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, RuntimeValue, TargetPointerWidth,
};
use anvl_ssa::{SsaInterpreter, SsaType};
use serde_json::{Value, json};
use wasm_encoder::Encode;

fn misplaced_stores(bytes: &[u8]) -> Vec<u8> {
    let mut mutated = bytes.to_vec();
    let mut changed = 0;
    for payload in wasmparser::Parser::new(0).parse_all(bytes) {
        if let wasmparser::Payload::CodeSectionEntry(body) = payload.unwrap() {
            let mut operators = body.get_operators_reader().unwrap();
            while !operators.eof() {
                let (operator, start) = operators.read_with_offset().unwrap();
                if let wasmparser::Operator::I64Store { memarg } = operator {
                    assert_eq!(memarg.offset, 0);
                    let mut replacement = Vec::new();
                    wasm_encoder::Instruction::I64Store(wasm_encoder::MemArg {
                        offset: 8,
                        align: memarg.align as u32,
                        memory_index: memarg.memory,
                    })
                    .encode(&mut replacement);
                    let range = start as usize..operators.original_position() as usize;
                    assert_eq!(range.len(), replacement.len());
                    mutated[range].copy_from_slice(&replacement);
                    changed += 1;
                }
            }
        }
    }
    assert!(changed > 0);
    wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
        .validate_all(&mutated)
        .unwrap();
    mutated
}

fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: value.into(),
    }
}

fn case(id: &str, source: &str, compiled: &Compilation, arguments: Vec<RuntimeValue>) -> Value {
    let input = MachineInput::new(arguments.clone(), [], [], MachineLimits::generous()).unwrap();
    let expected = Interpreter::new(&compiled.graph, input.clone())
        .run()
        .semantic_observation();
    assert_eq!(
        expected,
        SsaInterpreter::new(&compiled.program, input).run()
    );
    let mut ordinal_maps = serde_json::Map::new();
    let definitions = compiled.graph.definitions().iter().map(|definition| {
        let function = compiled.program.functions().iter().find(|function| function.function().subject() == definition.subject()).unwrap().function();
        let signature = function.signature();
        let mut ordinals = Vec::new();
        let body = common::node(&compiled.graph, definition.body(), &mut ordinals);
        ordinal_maps.insert(definition.subject().digest().to_owned(), json!(ordinals));
        let parameters = definition.parameters().iter().zip(signature.parameters()).map(|(parameter, ty)| {
            let SsaType::Language(ty) = ty else { panic!("nonlanguage source parameter") };
            json!({"binder":format!("{:?}",parameter.binder()),"mode":format!("{:?}",parameter.mode()).to_lowercase(),"ownership":"copy","type":common::type_name(ty)})
        }).collect::<Vec<_>>();
        let SsaType::Language(result) = signature.result() else { panic!("nonlanguage source result") };
        let effects = function.declared_effects().iter().map(|effect| format!("{effect:?}").to_lowercase()).collect::<Vec<_>>();
        json!({"id":definition.subject().digest(),"parameters":parameters,"result_type":common::type_name(result),"effects":effects,"requires":[],"ensures":[],"body":body})
    }).collect::<Vec<_>>();
    let mut row = json!({"id":id,"source":source,"expected":common::observation(id,&expected),"ordinal_maps":ordinal_maps,
        "program":{"schema":"anvl-m1f-program/1","id":id,"target_width":compiled.program.target_pointer_width().bits(),"entry":compiled.program.entry().digest(),
            "definitions":definitions,"arguments":arguments.iter().map(|value| match value {
                RuntimeValue::Bool(value) => json!({"type":"bool","value":value}),
                RuntimeValue::Unsigned { width: IntegerWidth::W8, value } => json!({"type":"u8","value":value}),
                _ => panic!("unsupported source argument"),
            }).collect::<Vec<_>>(),"host":[],"allocator":[],"limits":{}}});
    if compiled.program.target_pointer_width() == TargetPointerWidth::W32 {
        let artifact = anvl_wasm::emit_component_core(&compiled.program).unwrap();
        assert_eq!(
            artifact.bytes(),
            anvl_wasm::emit_component_core(&compiled.program)
                .unwrap()
                .bytes()
        );
        assert!(
            anvl_wasm::validate(artifact.bytes()).is_err(),
            "component Core accepted by old profile"
        );
        row["core"] = json!({"wasm":artifact.bytes(),"encoded":artifact.encode_observation(&expected).unwrap().to_string(),
            "inout_offset":artifact.inout_offset(),"inout_count":artifact.inout_count(),"sites":artifact.panic_sites().iter().map(common::panic).collect::<Vec<_>>()});
        let component = anvl_wasm::emit_component(&compiled.program).unwrap();
        assert_eq!(component.core().bytes(), artifact.bytes());
        row["component"] = json!({"wasm":component.bytes(),"adapter":component.adapter(),"wit":component.wit(),"export_name":component.export_name(),"resources":common::component_resources(component.resources())});
        if id == "mixed-32" {
            // The first pair of stores belongs to an untaken early-panic exit;
            // this input executes the second pair (normal return).
            let mutants = [("negative-u8", 2, -1), ("too-wide-u8", 2, 256), ("invalid-bool", 3, 2)]
                .into_iter().map(|(name, slot, value)| {
                    let core = component_mutants::corrupt_inout(artifact.bytes(), slot, value);
                    json!({"name":name,"wasm":component_mutants::replace_module(component.bytes(), artifact.bytes(), &core)})
                }).collect::<Vec<_>>();
            row["component"]["invalid_inout_mutants"] = json!(mutants);
        }
        if matches!(id, "mixed-32" | "panic-32-10") {
            let faults = if id == "mixed-32" {
                vec!["pointer", "discriminant"]
            } else {
                vec![
                    "definition",
                    "owner",
                    "ordinal",
                    "payload",
                    "invalid-payload",
                ]
            };
            let mut mutants = faults.into_iter().map(|fault| {
                let adapter = component_mutants::corrupt_adapter(component.adapter(), fault);
                json!({"name":fault,"failure":if matches!(fault, "pointer" | "discriminant" | "invalid-payload") {"invalid-abi"} else {"mismatch"},
                    "wasm":component_mutants::replace_module(component.bytes(), component.adapter(), &adapter)})
            }).collect::<Vec<_>>();
            if id == "mixed-32" {
                let core = component_mutants::corrupt_inout(artifact.bytes(), 2, 6);
                mutants.push(json!({"name":"wrong-update","failure":"mismatch","wasm":component_mutants::replace_module(component.bytes(), artifact.bytes(), &core)}));
            }
            row["component"]["mutants"] = json!(mutants);
        }
        if matches!(id, "nested-32-0" | "panic-32-10" | "mixed-32") {
            row["core"]["mutated"] = json!(misplaced_stores(artifact.bytes()));
        }
    }
    row
}

#[test]
fn checked_source_inout_corpus_agrees_before_backend_projection() {
    let mut rows = Vec::new();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (name, source) in [
            (
                "nested",
                "module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 2_u8; x } fn wrap(inout y: u8) -> u8 !{panic} { leaf(inout y); y = y + 3_u8; y } fn main(inout value: u8) -> u8 !{panic} { wrap(inout value); value = value + 1_u8; value }",
            ),
            (
                "panic",
                "module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 2_u8; 1_u8 / 0_u8 } fn wrap(inout y: u8) -> u8 !{panic} { leaf(inout y); y = 99_u8; y } fn main(inout value: u8) -> u8 !{panic} { wrap(inout value) }",
            ),
        ] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            for value in 0..=255 {
                rows.push(case(
                    &format!("{name}-{}-{value}", target.bits()),
                    source,
                    &compiled,
                    vec![byte(value)],
                ));
            }
        }
        let source = "module main; fn main(inout value: u8, flag: bool) -> u8 !{panic} { if flag { value = 5_u8; value } else { value = 7_u8; value }; value = value + 2_u8; 1_u8 / 0_u8 }";
        let compiled = compile_source(source.as_bytes(), target).unwrap();
        for flag in [false, true] {
            rows.push(case(
                &format!("branch-{}-{flag}", target.bits()),
                source,
                &compiled,
                vec![byte(0), RuntimeValue::Bool(flag)],
            ));
        }
        for (name, source, arguments) in [
            (
                "local",
                "module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 1_u8; x } fn main() -> u8 !{panic} { var value = 41_u8; leaf(inout value); value }",
                vec![],
            ),
            (
                "mixed",
                "module main; fn main(first: u8, inout slot: u8, inout flag: bool, last: u8) -> u8 !{panic} { slot = slot + first; flag = true; slot + last }",
                vec![byte(2), byte(3), RuntimeValue::Bool(false), byte(4)],
            ),
            (
                "bool-call",
                "module main; fn leaf(inout x: bool) -> bool !{} { x = true; x } fn main(inout value: bool) -> bool !{} { leaf(inout value); value }",
                vec![RuntimeValue::Bool(false)],
            ),
            (
                "read-call",
                "module main; fn leaf(value: bool) -> bool !{} { value } fn main(value: bool) -> bool !{} { leaf(value) }",
                vec![RuntimeValue::Bool(true)],
            ),
        ] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            rows.push(case(
                &format!("{name}-{}", target.bits()),
                source,
                &compiled,
                arguments,
            ));
        }
    }
    assert_eq!(rows.len(), 1036);
    if let Some(directory) = std::env::var_os("ANVL_COMPONENT_SOURCE_CORPUS") {
        std::fs::write(
            std::path::PathBuf::from(directory).join("checked-source.json"),
            serde_json::to_vec(&rows).unwrap(),
        )
        .unwrap();
    }
    println!(
        "1036 actual checked-source/argument/target cases: primary = SSA, including complete panic/inout observations"
    );
}

#[test]
fn canonical_argument_boundary_corpus_preserves_all_ordered_updates() {
    let mut rows = Vec::new();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for count in [16, 17, 128] {
            let parameters = (0..count)
                .map(|i| format!("inout p{i}: {}", if i % 2 == 0 { "u8" } else { "bool" }))
                .collect::<Vec<_>>()
                .join(", ");
            let arguments = (0..count)
                .map(|i| {
                    if i % 2 == 0 {
                        byte(i as u8)
                    } else {
                        RuntimeValue::Bool(i % 4 == 1)
                    }
                })
                .collect::<Vec<_>>();
            for panic in [false, true] {
                let tail = if panic { "1_u8 / 0_u8" } else { "p0" };
                let last = if count % 2 == 0 { "false" } else { "255_u8" };
                let source = format!(
                    "module main; fn main({parameters}) -> u8 !{{panic}} {{ p0 = 7_u8; p1 = true; p{} = {last}; {tail} }}",
                    count - 1
                );
                let compiled = compile_source(source.as_bytes(), target).unwrap();
                rows.push(case(
                    &format!("arguments-{count}-{}-{panic}", target.bits()),
                    &source,
                    &compiled,
                    arguments.clone(),
                ));
            }
        }
    }
    assert_eq!(rows.len(), 12);
    if let Some(directory) = std::env::var_os("ANVL_COMPONENT_SOURCE_CORPUS") {
        std::fs::write(
            std::path::PathBuf::from(directory).join("component-boundary.json"),
            serde_json::to_vec(&rows).unwrap(),
        )
        .unwrap();
    }
}
