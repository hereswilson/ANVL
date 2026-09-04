//! Test-only byte mutations. Use the pinned parser/encoder, not emitter internals.
use wasm_encoder::{CodeSection, Component, Encode, Module, RawSection};
use wasmparser::{Operator, Parser, Payload};

pub fn replace_module(component: &[u8], original: &[u8], replacement: &[u8]) -> Vec<u8> {
    let mut output = Component::new();
    let mut skip_until = 0;
    let mut replaced = 0;
    for payload in Parser::new(0).parse_all(component) {
        let payload = payload.unwrap();
        if let Some((id, range)) = payload.as_section() {
            if range.start < skip_until {
                continue;
            }
            skip_until = range.end;
            let data = &component[range.start as usize..range.end as usize];
            if matches!(payload, Payload::ModuleSection { .. }) && data == original {
                output.section(&RawSection {
                    id,
                    data: replacement,
                });
                replaced += 1;
            } else {
                output.section(&RawSection { id, data });
            }
        }
    }
    assert_eq!(replaced, 1);
    let bytes = output.finish();
    wasmparser::Validator::new_with_features(
        wasmparser::WasmFeatures::WASM1 | wasmparser::WasmFeatures::COMPONENT_MODEL,
    )
    .validate_all(&bytes)
    .unwrap();
    bytes
}

pub fn corrupt_inout(core: &[u8], slot: usize, value: i64) -> Vec<u8> {
    let mut stores = 0;
    rewrite_code(core, |operators, index| {
        if matches!(operators[index], Operator::LocalGet { .. })
            && matches!(operators.get(index + 1), Some(Operator::I64Store { .. }))
        {
            let selected = stores == slot;
            stores += 1;
            selected.then(|| encoded(wasm_encoder::Instruction::I64Const(value)))
        } else {
            None
        }
    })
}

pub fn corrupt_adapter(adapter: &[u8], fault: &str) -> Vec<u8> {
    rewrite_code(adapter, |operators, index| {
        use wasm_encoder::Instruction as W;
        let previous = index.checked_sub(1).and_then(|i| operators.get(i));
        match (fault, previous, &operators[index]) {
            ("pointer", _, Operator::I32Const { value: 65024 })
                if matches!(operators.get(index + 1), Some(Operator::Return)) =>
            {
                Some(encoded(W::I32Const(65536)))
            }
            (
                "discriminant",
                Some(Operator::I32Const { value: 65024 }),
                Operator::I32Const { .. },
            ) => Some(encoded(W::I32Const(2))),
            (
                "definition",
                Some(Operator::I32Const { value: 65032 }),
                Operator::I64Const { value },
            )
            | ("owner", Some(Operator::I32Const { value: 65064 }), Operator::I64Const { value }) => {
                Some(encoded(W::I64Const(value ^ 1)))
            }
            (
                "ordinal",
                Some(Operator::I32Const { value: 65096 }),
                Operator::I32Const { value },
            ) => Some(encoded(W::I32Const(value + 1))),
            (
                "payload",
                Some(Operator::I32Const { value: 65100 }),
                Operator::I32Const { value },
            ) => Some(encoded(W::I32Const(value ^ 1))),
            (
                "invalid-payload",
                Some(Operator::I32Const { value: 65100 }),
                Operator::I32Const { .. },
            ) => Some(encoded(W::I32Const(2))),
            ("growth", _, Operator::I32Load8U { .. }) => Some(vec![0x40, 0x00, 0x01]),
            _ => None,
        }
    })
}

fn encoded(instruction: wasm_encoder::Instruction<'_>) -> Vec<u8> {
    let mut bytes = Vec::new();
    instruction.encode(&mut bytes);
    bytes
}

fn rewrite_code(
    core: &[u8],
    mut mutate: impl FnMut(&[Operator<'_>], usize) -> Option<Vec<u8>>,
) -> Vec<u8> {
    let mut code = CodeSection::new();
    let mut changed = 0;
    for payload in Parser::new(0).parse_all(core) {
        if let Payload::CodeSectionEntry(body) = payload.unwrap() {
            let range = body.range();
            let mut bytes = core[range.start as usize..range.end as usize].to_vec();
            let mut reader = body.get_operators_reader().unwrap();
            let mut operators = Vec::new();
            let mut ranges = Vec::new();
            while !reader.eof() {
                let (operator, start) = reader.read_with_offset().unwrap();
                operators.push(operator);
                ranges.push(
                    (start - range.start) as usize
                        ..(reader.original_position() - range.start) as usize,
                );
            }
            let mut edits = Vec::new();
            for (index, range) in ranges.iter().enumerate() {
                if let Some(replacement) = mutate(&operators, index) {
                    edits.push((range.clone(), replacement));
                    changed += 1;
                }
            }
            for (range, replacement) in edits.into_iter().rev() {
                bytes.splice(range, replacement);
            }
            code.raw(&bytes);
        }
    }
    assert!(changed > 0, "mutation must change an actual instruction");
    let mut output = Module::new();
    for payload in Parser::new(0).parse_all(core) {
        if let Some((id, range)) = payload.unwrap().as_section() {
            if id == 10 {
                output.section(&code);
            } else {
                output.section(&RawSection {
                    id,
                    data: &core[range.start as usize..range.end as usize],
                });
            }
        }
    }
    let bytes = output.finish();
    wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
        .validate_all(&bytes)
        .unwrap();
    bytes
}

#[allow(dead_code)]
pub fn append_module(component: &[u8], module: &[u8]) -> Vec<u8> {
    let mut output = Component::new();
    let mut skip_until = 0;
    let mut modules = 0;
    for payload in Parser::new(0).parse_all(component) {
        let payload = payload.unwrap();
        if let Some((id, range)) = payload.as_section() {
            if range.start < skip_until {
                continue;
            }
            skip_until = range.end;
            output.section(&RawSection {
                id,
                data: &component[range.start as usize..range.end as usize],
            });
            if matches!(payload, Payload::ModuleSection { .. }) {
                modules += 1;
                if modules == 2 {
                    output.section(&RawSection { id, data: module });
                }
            }
        }
    }
    assert_eq!(modules, 2);
    let bytes = output.finish();
    wasmparser::Validator::new_with_features(
        wasmparser::WasmFeatures::WASM1 | wasmparser::WasmFeatures::COMPONENT_MODEL,
    )
    .validate_all(&bytes)
    .unwrap();
    bytes
}
