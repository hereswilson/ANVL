use anvl_elaborate::compile_source;
use anvl_runtime::TargetPointerWidth;
use anvl_wasm::{emit, emit_component_core};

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
