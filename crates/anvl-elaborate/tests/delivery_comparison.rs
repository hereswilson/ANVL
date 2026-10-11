use anvl_elaborate::compile_source;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;

fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: value.into(),
    }
}

#[test]
fn equivalent_telemetry_sources_preserve_full_observations() {
    let baseline = include_str!("../../../examples/telemetry-validation/validator.anvl");
    let compact = baseline.split_whitespace().collect::<Vec<_>>().join(" ");
    let inline = include_str!("../../../experiments/delivery-closure-001/telemetry-inline.anvl");
    for (name, source) in [
        ("baseline", baseline),
        ("compact", compact.as_str()),
        ("inline", inline),
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let mut cases = 0;
            for reading in [0, 1, 10, 11, 100, 101, 255] {
                for low in [0, 1, 10, 11, 100, 101, 255] {
                    for high in [0, 1, 10, 11, 100, 101, 255] {
                        for valid in [false, true] {
                            for enabled in [false, true] {
                                let expected = if low > high {
                                    2
                                } else if !valid || !enabled {
                                    1
                                } else if reading < low {
                                    3
                                } else if reading > high {
                                    4
                                } else {
                                    0
                                };
                                let input = MachineInput::new(
                                    [
                                        byte(reading),
                                        byte(low),
                                        byte(high),
                                        RuntimeValue::Bool(valid),
                                        RuntimeValue::Bool(enabled),
                                    ],
                                    [],
                                    [],
                                    MachineLimits::generous(),
                                )
                                .unwrap();
                                let primary = Interpreter::new(&compiled.graph, input.clone())
                                    .run()
                                    .semantic_observation();
                                let ssa = SsaInterpreter::new(&compiled.program, input).run();
                                assert_eq!(
                                    primary, ssa,
                                    "{name}: {reading}/{low}/{high}/{valid}/{enabled}"
                                );
                                assert!(primary.complete());
                                assert_eq!(primary.invalid(), None);
                                assert_eq!(primary.limit(), None);
                                assert_eq!(
                                    primary.outcome(),
                                    Some(&Outcome::Return(byte(expected)))
                                );
                                assert!(primary.host_events().is_empty());
                                assert!(primary.allocation_events().is_empty());
                                assert!(primary.inout_outputs().is_empty());
                                cases += 1;
                            }
                        }
                    }
                }
            }
            assert_eq!(cases, 1372);
            println!(
                "DELIVERY_SOURCE name={name} bytes={} target={target:?} cases={cases} full_observations_equal=true",
                source.len()
            );
        }
    }
}
