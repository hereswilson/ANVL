//! Test-only bridge. It projects checked input and identities, never execution rules.
use anvl_elaborate::compile_source;
use anvl_runtime::{Interpreter, MachineInput, MachineLimits, TargetPointerWidth};
use anvl_ssa::SsaInterpreter;
use anvl_wasm::{emit, validate};
use serde_json::{Value, json};
use wasm_encoder::{Encode, Instruction as W};

mod common;
use common::{node, observation, panic};

fn wrong_code(bytes: &[u8], kind: &str) -> Vec<u8> {
    for payload in wasmparser::Parser::new(0).parse_all(bytes) {
        if let wasmparser::Payload::CodeSectionEntry(body) = payload.unwrap() {
            let mut reader = body.get_operators_reader().unwrap();
            while !reader.eof() {
                let (op, start) = reader.read_with_offset().unwrap();
                let replacement = match (kind, op) {
                    ("literal", wasmparser::Operator::I64Const { value: 42 }) => W::I64Const(43),
                    ("overflow", wasmparser::Operator::I64GtU) => W::I64LeU,
                    ("branch", wasmparser::Operator::I64Const { value: 1 }) => W::I64Const(0),
                    (
                        "panic-site",
                        wasmparser::Operator::I64Const {
                            value: 4_294_967_298,
                        },
                    ) => W::I64Const(8_589_934_594),
                    _ => continue,
                };
                let mut encoded = Vec::new();
                replacement.encode(&mut encoded);
                let mut changed = bytes.to_vec();
                let range = start as usize..reader.original_position() as usize;
                assert_eq!(
                    range.len(),
                    encoded.len(),
                    "mutation retains section lengths"
                );
                changed[range].copy_from_slice(&encoded);
                validate(&changed).expect("wrong-code control must pass binary validation");
                return changed;
            }
        }
    }
    panic!("mutation {kind} did not fire");
}

fn case(id: &str, expression: &str, mutation: Option<&str>) -> Value {
    let ty = if matches!(expression, "true" | "false") {
        "bool"
    } else {
        "u8"
    };
    let source = format!("module main; fn main() -> {ty} !{{panic}} {{ {expression} }}");
    let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W32).unwrap();
    let artifact = emit(&compiled.program).unwrap();
    assert_eq!(artifact.bytes(), emit(&compiled.program).unwrap().bytes());
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let expected = Interpreter::new(&compiled.graph, input.clone())
        .run()
        .semantic_observation();
    assert_eq!(
        expected,
        SsaInterpreter::new(&compiled.program, input).run()
    );
    let definition = &compiled.graph.definitions()[compiled.graph.entry().get() as usize];
    let mut ordinals = Vec::new();
    let body = node(&compiled.graph, definition.body(), &mut ordinals);
    let identity = definition.subject().digest();
    let mutated = mutation.map(|kind| wrong_code(artifact.bytes(), kind));
    json!({"id":id,"source":source,"type":ty,"wasm":artifact.bytes(),"mutation":mutation,"mutated":mutated,
        "expected":observation(id, &expected),"encoded":artifact.encode_observation(&expected).unwrap().to_string(),
        "sites":artifact.panic_sites().iter().map(panic).collect::<Vec<_>>(),"ordinal_map":ordinals,
        "program":{"schema":"anvl-m1f-program/1","id":id,"target_width":32,"entry":identity,
            "definitions":[{"id":identity,"parameters":[],"result_type":ty,"effects":["panic"],"requires":[],"ensures":[],"body":body}],
            "arguments":[],"host":[],"allocator":[],"limits":{}}})
}

fn random(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed >> 24
}

fn expression(seed: &mut u32, depth: usize) -> String {
    let choice = random(seed);
    if depth == 0 || choice.is_multiple_of(4) {
        return format!("{}_u8", random(seed));
    }
    let left = expression(seed, depth - 1);
    let right = expression(seed, depth - 1);
    if choice % 4 == 1 {
        format!("if {} {{ {left} }} else {{ {right} }}", choice & 4 != 0)
    } else {
        let operator = ["+", "-", "*", "/", "%"][(choice % 5) as usize];
        format!("({left}) {operator} ({right})")
    }
}

#[test]
fn generated_checked_programs_and_real_wrong_code_controls() {
    let mut rows = Vec::new();
    for (index, expression) in [
        "true",
        "false",
        "255_u8 + 1_u8",
        "0_u8 - 1_u8",
        "16_u8 * 16_u8",
        "1_u8 / 0_u8",
        "1_u8 % 0_u8",
        "(1_u8 / 0_u8) + (255_u8 + 1_u8)",
    ]
    .iter()
    .enumerate()
    {
        rows.push(case(&format!("edge-{index}"), expression, None));
    }
    let mut seed = 0x2003_0051_u32;
    for index in 0..256 {
        let mut text = expression(&mut seed, 3);
        if index % 4 == 0 {
            text = format!("let local = {text}; local");
        }
        rows.push(case(&format!("generated-{index}"), &text, None));
    }
    for (kind, text) in [
        ("literal", "42_u8"),
        ("overflow", "255_u8 + 1_u8"),
        ("branch", "if true { 42_u8 } else { 7_u8 }"),
        ("panic-site", "(1_u8 / 0_u8) + (2_u8 / 0_u8)"),
    ] {
        // Exhaust all subsets of three removable pure statements. The external
        // engine is the interestingness predicate, not a marker-string lookup.
        for mask in 0..8 {
            let mut wrapped = String::new();
            for (index, statement) in [
                "let spare_a = 9_u8; ",
                "let spare_b = 13_u8; ",
                "let spare_c = 21_u8; ",
            ]
            .iter()
            .enumerate()
            {
                if mask & (1 << index) != 0 {
                    wrapped.push_str(statement);
                }
            }
            wrapped.push_str(text);
            rows.push(case(&format!("{kind}-{mask}"), &wrapped, Some(kind)));
        }
    }
    if let Some(directory) = std::env::var_os("ANVL_WASM_VALIDATION_CORPUS") {
        std::fs::write(
            std::path::PathBuf::from(directory).join("semantic-campaign.json"),
            serde_json::to_vec(&rows).unwrap(),
        )
        .unwrap();
    }
    assert_eq!(rows.len(), 296);
    println!(
        "{} checked-source cases; deterministic bytes; primary = SSA; 32 valid wrong-code artifacts",
        rows.len()
    );
}
