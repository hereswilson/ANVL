//! Hand witnesses for the signed Core. Engine execution is a separate gate.
use anvl_elaborate::compile_source;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;
use anvl_wasm::{emit, emit_component_core, validate};

fn signed(x: i64) -> RuntimeValue {
    RuntimeValue::Signed {
        width: IntegerWidth::W64,
        value: x.into(),
    }
}

fn probe(source: &str, args: Vec<RuntimeValue>, expected: Result<RuntimeValue, PanicPayload>) {
    let compilation = compile_source(source.as_bytes(), TargetPointerWidth::W32).unwrap();
    let input = MachineInput::new(args, [], [], MachineLimits::generous()).unwrap();
    let observation = Interpreter::new(&compilation.graph, input.clone())
        .run()
        .semantic_observation();
    assert_eq!(
        observation,
        SsaInterpreter::new(&compilation.program, input).run()
    );
    let core = emit_component_core(&compilation.program).unwrap();
    wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
        .validate_all(core.bytes())
        .unwrap();
    assert!(!core.requires_trace());
    assert_eq!(core.inout_count(), 0);
    assert!(emit(&compilation.program).is_err());
    assert!(validate(core.bytes()).is_err());
    // No raw i64, even a canonical bool or a panic-shaped value, is a status.
    for word in [0, 1, -1, 4294967297, i64::MIN, i64::MAX] {
        assert!(core.decode(word).is_err());
        assert!(core.decode_with_inout(word, &[]).is_err());
        assert!(core.decode_observation(word, &[], &[]).is_err());
    }
    assert!(core.encode_observation(&observation).is_err());
    match (expected, observation.outcome()) {
        (Ok(value), Some(Outcome::Return(actual))) => assert_eq!(actual, &value),
        (Err(payload), Some(Outcome::Panic(info))) => {
            assert_eq!(info.payload(), &payload);
            assert!(
                core.panic_sites().contains(info),
                "missing exact definition, node or payload"
            );
        }
        pair => panic!("unexpected observation {pair:?}"),
    }
}

#[test]
fn signed_nested_calls_keep_full_results_and_distinct_panic_sites() {
    let source = "module main;
        fn valid(x: i64) -> bool { x >= 0_i64 && x <= 99999999999_i64 }
        fn price(x: i64, fee: i64, included: bool) -> i64 !{panic} {
            if !valid(x) || fee < 0_i64 { return -1_i64; };
            x + (if included { 0_i64 } else { fee })
        }
        fn main(x: i64, fee: i64, included: bool) -> i64 !{panic} {
            price(x, fee, included) * 1_i64
        }";
    for (x, fee, flag, want) in [
        (4294967296, 1, false, Ok(signed(4294967297))),
        (99, 1, true, Ok(signed(99))),
        (-1, i64::MAX, false, Ok(signed(-1))),
        (1, i64::MAX, false, Err(PanicPayload::Overflow)),
    ] {
        probe(
            source,
            vec![signed(x), signed(fee), RuntimeValue::Bool(flag)],
            want,
        );
    }
    probe(
        "module main; fn main(x: i64) -> bool { x > 0_i64 && x != 2_i64 }",
        vec![signed(-3)],
        Ok(RuntimeValue::Bool(false)),
    );
}

#[test]
fn signed_checked_boundaries_preserve_each_cause() {
    use PanicPayload::{DivideByZero, Overflow};
    for (expression, x, y, expected) in [
        ("x + y", i64::MAX, 1, Err(Overflow)),
        ("x - y", i64::MIN, 1, Err(Overflow)),
        ("x * y", i64::MIN, -1, Err(Overflow)),
        ("x * y", -1, i64::MIN, Err(Overflow)),
        ("x * y", i64::MIN, 0, Ok(signed(0))),
        ("x / y", -7, 3, Ok(signed(-2))),
        ("x % y", -7, 3, Ok(signed(-1))),
        ("x / y", i64::MIN, -1, Err(Overflow)),
        ("x % y", i64::MIN, -1, Err(Overflow)),
        ("x / y", 8, 0, Err(DivideByZero)),
        ("x % y", 8, 0, Err(DivideByZero)),
        ("-x", i64::MIN, 0, Err(Overflow)),
    ] {
        let source =
            format!("module main; fn main(x: i64, y: i64) -> i64 !{{panic}} {{ {expression} }}");
        probe(&source, vec![signed(x), signed(y)], expected);
    }
}

#[test]
fn signed_profile_is_selected_only_by_entry_and_never_extends_legacy() {
    let params = (0..17)
        .map(|i| format!("p{i}: i64"))
        .collect::<Vec<_>>()
        .join(", ");
    for (body, reason) in [
        (
            "fn main(x: i64, b: u8) -> i64 { x }",
            "parameter 2: expected i64 or bool",
        ),
        ("fn main(inout x: i64) -> i64 { x }", "read-only"),
        ("fn main(x: i64) -> i64 { main(x) }", "recursive"),
        (
            "fn main(x: i64) -> i64 { while false { }; x }",
            "source loops",
        ),
        (
            "fn inner(x: i64) -> bool { x == 0_i64 } fn main() -> bool { inner(0_i64) }",
            "expected u8 or bool",
        ),
        (&format!("fn main({params}) -> i64 {{ p0 }}"), "at most 16"),
    ] {
        let src = format!("module main; {body}");
        let compiled = compile_source(src.as_bytes(), TargetPointerWidth::W32).unwrap();
        let error = emit_component_core(&compiled.program)
            .err()
            .expect("unsupported Core");
        assert!(error.contains(reason), "{body}: {error}");
    }
}
