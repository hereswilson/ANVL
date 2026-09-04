use anvl_elaborate::compile_source;
use anvl_runtime::{Interpreter, MachineInput, MachineLimits, TargetPointerWidth};
use anvl_ssa::SsaInterpreter;
use anvl_wasm::{emit, validate};

#[test]
fn deterministic_validated_modules_preserve_success_and_full_panics() {
    for expression in [
        "42_u8",
        "true",
        "40_u8 + 2_u8",
        "255_u8 + 1_u8",
        "0_u8 - 1_u8",
        "16_u8 * 16_u8",
        "1_u8 / 0_u8",
        "1_u8 % 0_u8",
        "if true { 42_u8 } else { 1_u8 / 0_u8 }",
    ] {
        let ty = if expression == "true" { "bool" } else { "u8" };
        let source = format!("module main; fn main() -> {ty} !{{panic}} {{ {expression} }}");
        let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W32).unwrap();
        let artifact = emit(&compiled.program).unwrap();
        assert_eq!(artifact.bytes(), emit(&compiled.program).unwrap().bytes());
        validate(artifact.bytes()).unwrap();
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        let reference = Interpreter::new(&compiled.graph, input.clone())
            .run()
            .semantic_observation();
        assert_eq!(
            reference,
            SsaInterpreter::new(&compiled.program, input).run()
        );
        // The engine-backed suite checks generated execution; this checks codec strictness.
        assert_eq!(
            artifact
                .decode(artifact.encode_observation(&reference).unwrap())
                .unwrap(),
            reference
        );
        assert!(artifact.decode(-1).is_err());
        assert!(artifact.decode(256).is_err());
    }
}

#[test]
fn wrong_target_and_general_calls_are_rejected() {
    let simple = b"module main; fn main() -> u8 { 1_u8 }";
    assert!(
        emit(
            &compile_source(simple, TargetPointerWidth::W64)
                .unwrap()
                .program
        )
        .is_err()
    );
    let calls = b"module main; fn other() -> u8 { 1_u8 } fn main() -> u8 { other() }";
    assert!(
        emit(
            &compile_source(calls, TargetPointerWidth::W32)
                .unwrap()
                .program
        )
        .is_err()
    );
}

#[test]
fn malformed_or_out_of_profile_wasm_is_rejected() {
    for bytes in [
        &b"not wasm"[..],
        &b"\0asm\x01\0\0\0"[..],
        &b"\0asm\x01\0\0\0\x05\x03\x01\x00\x01"[..],
    ] {
        assert!(validate(bytes).is_err());
    }
    assert!(validate(&vec![0; 1_048_577]).is_err());
}
