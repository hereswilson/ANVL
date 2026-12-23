use anvl_elaborate::compile_source;
use anvl_runtime::TargetPointerWidth;
use anvl_wasm::{emit, emit_component_core};

fn rejection(source: &[u8]) -> String {
    let compiled = compile_source(source, TargetPointerWidth::W32).unwrap();
    emit_component_core(&compiled.program)
        .err()
        .expect("unsupported signature accepted")
}

#[test]
fn unsupported_parameter_names_its_position_and_type() {
    let error = rejection(b"module main; fn main(x: u8, y: i32) -> u8 !{} { x }");
    assert!(
        error.contains("parameter 2") && error.contains("i32") && error.contains("u8 or bool"),
        "{error}"
    );
}

#[test]
fn unsupported_return_names_its_type() {
    let error = rejection(b"module main; fn main(x: bool) -> i32 !{} { 1_i32 }");
    assert!(
        error.contains("return") && error.contains("i32") && error.contains("u8 or bool"),
        "{error}"
    );
}

#[test]
fn unsupported_mode_does_not_blame_the_scalar_type() {
    let error = rejection(b"module main; fn main(take x: u8) -> u8 !{} { x }");
    assert_eq!(error, "unsupported component Core parameters");
}

#[test]
fn i64_identity_is_outside_the_current_component_boundary() {
    let error = rejection(b"module main; fn main(x: i64) -> i64 !{} { x }");
    assert!(
        error.contains("parameter 1") && error.contains("i64") && error.contains("u8 or bool"),
        "{error}"
    );
}

#[test]
fn recursive_calls_wrong_targets_and_incomplete_observations_fail_closed() {
    let recursive = compile_source(
        b"module main; fn main(value: u8) -> u8 !{} { main(value) }",
        TargetPointerWidth::W32,
    )
    .unwrap();
    assert!(
        emit_component_core(&recursive.program)
            .err()
            .unwrap()
            .contains("recursive")
    );
    let source = b"module main; fn main(inout value: bool) -> bool !{} { value }";
    let wide = compile_source(source, TargetPointerWidth::W64).unwrap();
    assert!(emit_component_core(&wide.program).is_err());
    let narrow = compile_source(source, TargetPointerWidth::W32).unwrap();
    let artifact = emit_component_core(&narrow.program).unwrap();
    assert!(artifact.decode(0).is_err());
    assert!(artifact.decode_with_inout(0, &[2]).is_err());
    assert!(artifact.decode_with_inout(0, &[-1]).is_err());
    assert!(artifact.decode_with_inout(0, &[0, 1]).is_err());
    assert!(artifact.decode_with_inout(0, &[1]).is_ok());
    assert!(artifact.decode_with_inout(2, &[0]).is_err());
}

#[test]
fn the_shared_emitter_accepts_bounded_scalar_calls_and_inout_only_in_new_mode() {
    for source in [
        "module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 2_u8; x } fn main(inout value: u8) -> u8 !{panic} { leaf(inout value); value }",
        "module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 2_u8; 1_u8 / 0_u8 } fn main(inout value: u8) -> u8 !{panic} { leaf(inout value); value }",
        "module main; fn leaf(inout x: bool) -> bool !{} { x = true; x } fn main(inout value: bool) -> bool !{} { leaf(inout value); value }",
    ] {
        let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W32).unwrap();
        assert!(
            emit(&compiled.program).is_err(),
            "old restricted mode widened"
        );
        let artifact = emit_component_core(&compiled.program).unwrap();
        assert_eq!(
            artifact.bytes(),
            emit_component_core(&compiled.program).unwrap().bytes()
        );
        wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
            .validate_all(artifact.bytes())
            .unwrap();
    }
}
