//! Test-only pure-Core execution. This does not broaden the restricted host's authority.
use anvl_elaborate::compile_source;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, RuntimeValue, SemanticObservation,
    TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;
use sha2::{Digest, Sha256};
use wasm_encoder::{Encode, Instruction as W};

type Runner = Box<dyn FnMut(&[i64]) -> Result<i64, String>>;

fn runners(bytes: &[u8]) -> [Runner; 2] {
    // Inputs here are owned compiler fixtures, independently admitted before
    // execution. Both engines are already pinned dependencies; neither gets imports.
    let mut config = wasmtime::Config::new();
    config.consume_fuel(true).max_wasm_stack(512 * 1024);
    let engine = wasmtime::Engine::new(&config).unwrap();
    let module = wasmtime::Module::from_binary(&engine, bytes).unwrap();
    assert_eq!(module.imports().len(), 0);
    let mut store = wasmtime::Store::new(&engine, ());
    store.set_fuel(1_000_000).unwrap();
    let instance = wasmtime::Instance::new(&mut store, &module, &[]).unwrap();
    let function = instance
        .get_func(&mut store, anvl_wasm::COMPONENT_CORE_EXPORT)
        .unwrap();
    let compiled: Runner = Box::new(move |arguments| {
        store.set_fuel(1_000_000).unwrap();
        let arguments = arguments
            .iter()
            .map(|value| wasmtime::Val::I64(*value))
            .collect::<Vec<_>>();
        let mut result = [wasmtime::Val::I64(0)];
        function
            .call(&mut store, &arguments, &mut result)
            .map_err(|error| error.to_string())?;
        result[0].i64().ok_or_else(|| "not an i64".into())
    });

    let mut config = wasmi::Config::default();
    config
        .consume_fuel(true)
        .compilation_mode(wasmi::CompilationMode::Eager)
        .set_max_stack_height(512 * 1024);
    let engine = wasmi::Engine::new(&config);
    let module = wasmi::Module::new(&engine, bytes).unwrap();
    assert_eq!(module.imports().len(), 0);
    let mut store = wasmi::Store::new(&engine, ());
    store.set_fuel(1_000_000).unwrap();
    let instance = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .unwrap();
    let function = instance
        .get_func(&store, anvl_wasm::COMPONENT_CORE_EXPORT)
        .unwrap();
    let interpreted: Runner = Box::new(move |arguments| {
        store.set_fuel(1_000_000).unwrap();
        let arguments = arguments
            .iter()
            .map(|value| wasmi::Val::I64(*value))
            .collect::<Vec<_>>();
        let mut result = [wasmi::Val::I64(0)];
        function
            .call(&mut store, &arguments, &mut result)
            .map_err(|error| error.to_string())?;
        result[0].i64().ok_or_else(|| "not an i64".into())
    });
    [compiled, interpreted]
}

fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: value.into(),
    }
}

fn record(digest: &mut Sha256, id: &str, args: &[i64], result: i64) {
    digest.update(format!("{id}:{args:?}:{result}\n"));
}

fn hex(digest: Sha256) -> String {
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn source_predicates_execute_exhaustively_in_both_existing_engines() {
    let mut digest = Sha256::new();
    let mut count = 0;
    for operator in ["==", "!=", "<", "<=", ">", ">="] {
        let source =
            format!("module main; fn main(a: u8, b: u8) -> bool !{{}} {{ a {operator} b }}");
        let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W32).unwrap();
        let artifact = anvl_wasm::emit_component_core(&compiled.program).unwrap();
        let mut engines = runners(artifact.bytes());
        for a in 0_u8..=255 {
            for b in 0_u8..=255 {
                let expected = match operator {
                    "==" => a == b,
                    "!=" => a != b,
                    "<" => a < b,
                    "<=" => a <= b,
                    ">" => a > b,
                    ">=" => a >= b,
                    _ => unreachable!(),
                };
                for engine in &mut engines {
                    let result = engine(&[a.into(), b.into()]).unwrap();
                    assert_eq!(
                        artifact.decode(result).unwrap(),
                        SemanticObservation::new(
                            true,
                            Some(anvl_runtime::Outcome::Return(RuntimeValue::Bool(expected))),
                            None,
                            None,
                            [],
                            [],
                            []
                        )
                    );
                    record(&mut digest, operator, &[a.into(), b.into()], result);
                    count += 1;
                }
            }
        }
        for engine in &mut engines {
            for args in [[-1, 0], [0, -1], [256, 0], [0, 256], [i64::MAX, 0]] {
                assert!(
                    engine(&args).is_err(),
                    "out-of-domain foreign value accepted"
                );
            }
        }
    }
    assert_eq!(count, 786432);
    println!("delivery-predicates cases={count} sha256={}", hex(digest));
}

#[test]
fn actual_telemetry_source_has_complete_two_engine_observations() {
    telemetry_observations(
        include_bytes!("../../../examples/telemetry-validation/validator.anvl"),
        &[0, 1, 2, 63, 64, 127, 128, 129, 253, 254, 255],
        10648,
        3,
    );
}

#[test]
fn equivalent_telemetry_variants_execute_in_both_engines() {
    let baseline = include_str!("../../../examples/telemetry-validation/validator.anvl");
    let compact = baseline.split_whitespace().collect::<Vec<_>>().join(" ");
    let inline = include_str!("../../../experiments/delivery-closure-001/telemetry-inline.anvl");
    for (name, source) in [
        ("baseline", baseline),
        ("compact", compact.as_str()),
        ("inline", inline),
    ] {
        println!("delivery-comparison candidate={name}");
        telemetry_observations(source.as_bytes(), &[0, 1, 10, 11, 100, 101, 255], 2744, 3);
    }
}

#[test]
fn committed_telemetry_candidate_executes_in_both_engines() {
    let source = include_bytes!("../../../experiments/delivery-closure-001/telemetry-change.anvl");
    assert_eq!(
        hex(Sha256::new_with_prefix(source)),
        "ea37f0e789978870608786ee751214aded7bb5d1b53a3959440047cad5c1d288"
    );
    telemetry_observations(source, &[0, 1, 10, 11, 100, 101, 255], 2744, 5);
}

fn telemetry_observations(source: &[u8], boundaries: &[u8], expected_count: usize, below_code: u8) {
    let compiled = compile_source(source, TargetPointerWidth::W32).unwrap();
    let component = anvl_wasm::emit_component(&compiled.program).unwrap();
    anvl_wasm::admit_component(
        component.bytes(),
        component.core().bytes(),
        component.adapter(),
        component.export_name(),
        false,
    )
    .unwrap();
    let artifact = component.core();
    let mut engines = runners(artifact.bytes());
    let mut digest = Sha256::new();
    let mut count = 0;
    for &reading in boundaries {
        for &low in boundaries {
            for &high in boundaries {
                for valid in [false, true] {
                    for enabled in [false, true] {
                        let values = vec![
                            byte(reading),
                            byte(low),
                            byte(high),
                            RuntimeValue::Bool(valid),
                            RuntimeValue::Bool(enabled),
                        ];
                        let input =
                            MachineInput::new(values, [], [], MachineLimits::generous()).unwrap();
                        let expected = Interpreter::new(&compiled.graph, input.clone())
                            .run()
                            .semantic_observation();
                        assert_eq!(
                            expected,
                            SsaInterpreter::new(&compiled.program, input).run()
                        );
                        let code = if low > high {
                            2
                        } else if !valid || !enabled {
                            1
                        } else if reading < low {
                            below_code
                        } else if reading > high {
                            4
                        } else {
                            0
                        };
                        assert_eq!(
                            expected.outcome(),
                            Some(&anvl_runtime::Outcome::Return(byte(code)))
                        );
                        let args = [
                            reading.into(),
                            low.into(),
                            high.into(),
                            valid.into(),
                            enabled.into(),
                        ];
                        for engine in &mut engines {
                            let result = engine(&args).unwrap();
                            assert_eq!(artifact.decode(result).unwrap(), expected);
                            record(&mut digest, "telemetry", &args, result);
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    for engine in &mut engines {
        for args in [[0, 0, 255, 2, 1], [0, 0, 255, 1, -1], [-1, 0, 255, 1, 1]] {
            assert!(engine(&args).is_err());
        }
    }
    assert_eq!(count, expected_count);
    println!(
        "delivery-telemetry cases={count} core_bytes={} component_bytes={} sha256={}",
        artifact.bytes().len(),
        component.bytes().len(),
        hex(digest)
    );
}

fn mutate_literal(bytes: &[u8], from: i64, to: i64) -> Vec<u8> {
    // Same-size valid wrong code, not a checksum/admission failure.
    for payload in wasmparser::Parser::new(0).parse_all(bytes) {
        if let wasmparser::Payload::CodeSectionEntry(body) = payload.unwrap() {
            let mut operators = body.get_operators_reader().unwrap();
            while !operators.eof() {
                let (operator, start) = operators.read_with_offset().unwrap();
                if matches!(operator, wasmparser::Operator::I64Const { value } if value == from) {
                    let start = usize::try_from(start).unwrap();
                    let end = usize::try_from(operators.original_position()).unwrap();
                    let mut encoded = Vec::new();
                    W::I64Const(to).encode(&mut encoded);
                    assert_eq!(encoded.len(), end - start);
                    let mut changed = bytes.to_vec();
                    changed[start..end].copy_from_slice(&encoded);
                    wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
                        .validate_all(&changed)
                        .unwrap();
                    return changed;
                }
            }
        }
    }
    panic!("literal mutation did not fire");
}

#[test]
fn lazy_panic_calls_and_valid_wrong_code_are_checked_in_both_engines() {
    use anvl_runtime::{Outcome, PanicPayload};
    let mut cases = vec![];
    for (operator, a, b) in [
        ("==", 1, 1),
        ("!=", 1, 2),
        ("<", 1, 2),
        ("<=", 1, 1),
        (">", 2, 1),
        (">=", 1, 1),
    ] {
        cases.push((
            format!("module main; fn main(a: u8, b: u8) -> bool !{{}} {{ a {operator} b }}"),
            vec![byte(a), byte(b)],
            vec![i64::from(a), i64::from(b)],
            Some((1, 0)),
            None,
        ));
    }
    for (expression, mutation, panic) in [
        ("false && (1_u8 / 0_u8 == 0_u8)", Some((0, 1)), None),
        ("true || (1_u8 / 0_u8 == 0_u8)", Some((1, 0)), None),
        ("true && rhs()", None, Some(PanicPayload::DivideByZero)),
        ("false || rhs()", None, Some(PanicPayload::DivideByZero)),
        ("false && rhs()", None, None),
        ("true || rhs()", None, None),
        (
            "(255_u8 + 1_u8 == 0_u8) && (1_u8 / 0_u8 == 0_u8)",
            None,
            Some(PanicPayload::Overflow),
        ),
        (
            "(1_u8 / 0_u8 == 0_u8) || (255_u8 + 1_u8 == 0_u8)",
            None,
            Some(PanicPayload::DivideByZero),
        ),
    ] {
        let helper = if expression.contains("rhs") {
            "fn rhs() -> bool !{panic} { 1_u8 / 0_u8 == 0_u8 }"
        } else {
            ""
        };
        cases.push((
            format!("module main; {helper} fn main() -> bool !{{panic}} {{ {expression} }}"),
            vec![],
            vec![],
            mutation,
            panic,
        ));
    }
    cases.push((
        "module main; fn leaf() -> u8 !{panic} { 42_u8 } fn main() -> u8 !{panic} { leaf() }"
            .into(),
        vec![],
        vec![],
        Some((42, 43)),
        None,
    ));
    let mut killed = 0;
    for (source, values, args, mutation, panic) in cases {
        let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W32).unwrap();
        let input = MachineInput::new(values, [], [], MachineLimits::generous()).unwrap();
        let expected = Interpreter::new(&compiled.graph, input.clone())
            .run()
            .semantic_observation();
        assert_eq!(
            expected,
            SsaInterpreter::new(&compiled.program, input).run()
        );
        if let Some(payload) = panic {
            assert!(
                matches!(expected.outcome(), Some(Outcome::Panic(info)) if *info.payload() == payload)
            );
        } else {
            assert!(matches!(expected.outcome(), Some(Outcome::Return(_))));
        }
        let artifact = anvl_wasm::emit_component_core(&compiled.program).unwrap();
        for engine in &mut runners(artifact.bytes()) {
            assert_eq!(artifact.decode(engine(&args).unwrap()).unwrap(), expected);
        }
        if let Some((from, to)) = mutation {
            let mutant = mutate_literal(artifact.bytes(), from, to);
            for engine in &mut runners(&mutant) {
                assert_ne!(
                    engine(&args).and_then(|result| artifact.decode(result)),
                    Ok(expected.clone()),
                    "valid wrong code escaped detection: {source}"
                );
                killed += 1;
            }
        }
    }
    assert_eq!(killed, 18);
    println!("delivery-lazy original_engine_cases=30 valid_wrong_code_detected={killed}");
}
