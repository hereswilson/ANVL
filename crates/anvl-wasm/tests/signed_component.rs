use anvl_elaborate::compile_source;
use anvl_runtime::TargetPointerWidth;
use anvl_wasm::{ComponentArtifact, admit_component, emit_component};
use wasmparser::{Operator, Parser, Payload, Validator, WasmFeatures};

#[path = "support/component_mutants.rs"]
#[allow(dead_code)]
mod component_mutants;

fn project(source: &str) -> ComponentArtifact {
    let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W32).unwrap();
    emit_component(&compiled.program).unwrap()
}

#[test]
fn signed_projection_keeps_full_width_values_and_boolean_lanes_distinct() {
    let mixed =
        project("module main; fn main(x: i64, b: bool) -> i64 !{} { if b { x } else { 0_i64 } }");
    assert!(mixed.export_name().ends_with("/entry@0.2.0"));
    assert!(mixed.wit().lines().next().unwrap().ends_with("@0.2.0;"));
    assert!(mixed.wit().contains("invoke: func(p0: s64, p1: bool)"));
    assert!(mixed.wit().contains("result<s64, panic-info>"));
    assert!(!mixed.wit().contains("import "));
    assert_eq!(mixed.resources().memory_pages, 1);
    assert_eq!(mixed.resources().core_instances, 2);
    let cmp = project("module main; fn main(x: i64, y: i64) -> bool !{} { x < y }");
    assert!(cmp.wit().contains("result<bool, panic-info>"));
    assert!(cmp.export_name().ends_with("/entry@0.2.0"));
    let old = project("module main; fn main(b: bool) -> bool !{} { b }");
    assert!(old.export_name().ends_with("/entry@0.1.0"));
    assert!(old.wit().lines().next().unwrap().ends_with("@0.1.0;"));
}

fn reject(c: &ComponentArtifact, bytes: &[u8], adapter: &[u8], name: &str, reason: &str) {
    // Ensure each mutation reaches profile admission with an otherwise valid Component.
    Validator::new_with_features(WasmFeatures::WASM1 | WasmFeatures::COMPONENT_MODEL)
        .validate_all(bytes)
        .unwrap();
    let error = admit_component(bytes, c.core().bytes(), adapter, name, false).unwrap_err();
    assert!(error.contains(reason), "{error}");
}

#[test]
fn version_must_match_the_actual_signature_even_if_the_supplied_name_agrees() {
    for (ty, version, reason) in [
        ("bool", "0.2.0", "signed Component"),
        ("i64", "0.1.0", "unsupported primitive"),
        ("bool", "0.3.0", "Component export version"),
    ] {
        let c = project(&format!(
            "module main; fn main(x: {ty}) -> {ty} !{{}} {{ x }}"
        ));
        let original = c.export_name();
        let name = format!("{}@{version}", original.split_once('@').unwrap().0);
        let mut bytes = c.bytes().to_vec();
        let at = bytes
            .windows(original.len())
            .position(|b| b == original.as_bytes())
            .unwrap();
        bytes[at..at + name.len()].copy_from_slice(name.as_bytes());
        reject(&c, &bytes, c.adapter(), &name, reason);
    }
}

#[test]
fn signed_abi_rejects_unsigned_result_and_misplaced_status_load() {
    let c = project("module main; fn main(x: i64) -> i64 !{} { x }");
    let mut bytes = c.bytes().to_vec();
    // result<some s64, some type 2> with an equally wide unsigned success lane.
    let at = bytes
        .windows(5)
        .position(|b| b == [0x6a, 1, 0x78, 1, 2])
        .unwrap();
    bytes[at + 2] = 0x77;
    reject(&c, &bytes, c.adapter(), c.export_name(), "signed Component");

    let mut adapter = c.adapter().to_vec();
    let mut loads = 0;
    for payload in Parser::new(0).parse_all(c.adapter()) {
        if let Payload::CodeSectionEntry(body) = payload.unwrap() {
            let mut reader = body.get_operators_reader().unwrap();
            while !reader.eof() {
                if let Operator::I64Load { memarg } = reader.read().unwrap() {
                    assert_eq!(memarg.offset, 0);
                    adapter[reader.original_position() as usize - 1] = 8;
                    loads += 1;
                }
            }
        }
    }
    assert_eq!(loads, 1);
    let bytes = component_mutants::replace_module(c.bytes(), c.adapter(), &adapter);
    reject(&c, &bytes, &adapter, c.export_name(), "signed Component");
}

#[test]
fn signed_overflow_uses_the_status_lane_even_when_the_return_could_equal_a_panic_word() {
    let c = project("module main; fn main(x: i64, y: i64) -> i64 !{panic} { x + y }");
    let mut sites = 0;
    for payload in Parser::new(0).parse_all(c.adapter()) {
        if let Payload::CodeSectionEntry(body) = payload.unwrap() {
            let ops = body
                .get_operators_reader()
                .unwrap()
                .into_iter()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            // The same local loaded from memory must be compared with site 0, payload 1.
            let status = ops.windows(2).find_map(|pair| match pair {
                [Operator::I64Load { .. }, Operator::LocalTee { local_index }] => {
                    Some(*local_index)
                }
                _ => None,
            });
            for window in ops.windows(3) {
                if let [
                    Operator::LocalGet { local_index },
                    Operator::I64Const {
                        value: 0x1_0000_0001,
                    },
                    Operator::I64Eq,
                ] = window
                {
                    assert_eq!(status, Some(*local_index));
                    sites += 1;
                }
            }
        }
    }
    assert_eq!(sites, 1);
    let error = admit_component(
        c.bytes(),
        c.core().bytes(),
        c.adapter(),
        c.export_name(),
        true,
    )
    .unwrap_err();
    assert!(error.contains("signed Component cannot import"), "{error}");
}
