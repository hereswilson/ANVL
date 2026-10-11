//! Actual source and independent expectations; admission is not engine execution.
use anvl_elaborate::{Compilation, compile_source};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    SemanticObservation, SemanticOp, ShortCircuitOperator, TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;

const VALIDATOR: &[u8] = include_bytes!("../../../examples/telemetry-validation/validator.anvl");
const BOUNDARIES: [u8; 11] = [0, 1, 2, 63, 64, 127, 128, 129, 253, 254, 255];

fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: value.into(),
    }
}

fn compile(source: &str, target: TargetPointerWidth) -> Compilation {
    compile_source(source.as_bytes(), target).unwrap_or_else(|error| panic!("{error}: {source}"))
}

fn observe(compiled: &Compilation, arguments: Vec<RuntimeValue>) -> SemanticObservation {
    let input = MachineInput::new(arguments, [], [], MachineLimits::generous()).unwrap();
    let reference = Interpreter::new(&compiled.graph, input.clone())
        .run()
        .semantic_observation();
    assert_eq!(
        reference,
        SsaInterpreter::new(&compiled.program, input).run()
    );
    reference
}

fn returned(value: RuntimeValue) -> SemanticObservation {
    SemanticObservation::new(true, Some(Outcome::Return(value)), None, None, [], [], [])
}

fn admit(compiled: &Compilation) {
    if compiled.program.target_pointer_width() == TargetPointerWidth::W32 {
        let artifact = anvl_wasm::emit_component_core(&compiled.program).expect("source must emit");
        assert_eq!(
            artifact.bytes(),
            anvl_wasm::emit_component_core(&compiled.program)
                .unwrap()
                .bytes()
        );
        // The host-capable restricted profile requires its exact trace import;
        // a pure component must instead pass the zero-capability Component path.
        assert!(anvl_wasm::admit_restricted_host_core(artifact.bytes()).is_err());
        let component = anvl_wasm::emit_component(&compiled.program).unwrap();
        assert_eq!(artifact.bytes(), component.core().bytes());
        let resources = anvl_wasm::admit_component(
            component.bytes(),
            artifact.bytes(),
            component.adapter(),
            component.export_name(),
            false,
        )
        .unwrap();
        assert_eq!(resources.memory_pages, 1);
        assert!(!artifact.requires_trace());
        assert_eq!(artifact.inout_count(), 0);
    }
}

#[test]
fn source_predicates_preserve_typed_operator_meaning() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for operator in ["==", "!=", "<", "<=", ">", ">="] {
            let source =
                format!("module main; fn main(a: u8, b: u8) -> bool !{{}} {{ a {operator} b }}");
            let compiled = compile(&source, target);
            admit(&compiled);
            for a in BOUNDARIES {
                for b in BOUNDARIES {
                    let expected = match operator {
                        "==" => a == b,
                        "!=" => a != b,
                        "<" => a < b,
                        "<=" => a <= b,
                        ">" => a > b,
                        ">=" => a >= b,
                        _ => unreachable!(),
                    };
                    assert_eq!(
                        observe(&compiled, vec![byte(a), byte(b)]),
                        returned(RuntimeValue::Bool(expected))
                    );
                }
            }
        }
        for operator in ["==", "!=", "&&", "||"] {
            let compiled = compile(
                &format!(
                    "module main; fn main(a: bool, b: bool) -> bool !{{}} {{ a {operator} b }}"
                ),
                target,
            );
            admit(&compiled);
            for a in [false, true] {
                for b in [false, true] {
                    let expected = match operator {
                        "==" => a == b,
                        "!=" => a != b,
                        "&&" => a && b,
                        "||" => a || b,
                        _ => unreachable!(),
                    };
                    assert_eq!(
                        observe(
                            &compiled,
                            vec![RuntimeValue::Bool(a), RuntimeValue::Bool(b)]
                        ),
                        returned(RuntimeValue::Bool(expected))
                    );
                }
            }
        }
    }
}

#[test]
fn source_short_circuit_keeps_lazy_nodes_precedence_and_panic_observations() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (expression, expected, panic) in [
            ("false && (1_u8 / 0_u8 == 0_u8)", false, false),
            ("true || (1_u8 / 0_u8 == 0_u8)", true, false),
            ("true && (1_u8 / 0_u8 == 0_u8)", false, true),
            ("false || (1_u8 / 0_u8 == 0_u8)", false, true),
            ("true || false && false", true, false),
            ("(true || false) && false", false, false),
            ("false && false || true", true, false),
            ("1_u8 + 2_u8 < 4_u8 && 9_u8 >= 8_u8", true, false),
            ("true && true && false || true", true, false),
        ] {
            let compiled = compile(
                &format!("module main; fn main() -> bool !{{panic}} {{ {expression} }}"),
                target,
            );
            let actual = observe(&compiled, vec![]);
            admit(&compiled);
            let artifact = (target == TargetPointerWidth::W32)
                .then(|| anvl_wasm::emit(&compiled.program).unwrap());
            if panic {
                assert!(
                    matches!(actual.outcome(), Some(Outcome::Panic(info)) if *info.payload() == PanicPayload::DivideByZero)
                );
                assert!(actual.complete());
                assert!(
                    actual.host_events().is_empty()
                        && actual.allocation_events().is_empty()
                        && actual.inout_outputs().is_empty()
                );
            } else {
                assert_eq!(actual, returned(RuntimeValue::Bool(expected)));
            }
            if let Some(artifact) = artifact {
                anvl_wasm::validate(artifact.bytes()).unwrap();
                assert_eq!(
                    artifact
                        .decode(artifact.encode_observation(&actual).unwrap())
                        .unwrap(),
                    actual
                );
            }
        }
        let compiled = compile(
            "module main; fn rhs() -> bool !{panic} { 1_u8 / 0_u8 == 0_u8 } fn main() -> bool !{panic} { false && rhs() }",
            target,
        );
        assert_eq!(
            observe(&compiled, vec![]),
            returned(RuntimeValue::Bool(false))
        );
        assert!(compiled.graph.nodes().iter().any(|node| matches!(
            node.operation(),
            SemanticOp::ShortCircuit {
                operator: ShortCircuitOperator::And,
                ..
            }
        )));
        admit(&compiled);
        assert!(
            compile_source(
                b"module main; fn main() -> bool !{} { false && (1_u8 / 0_u8 == 0_u8) }",
                target
            )
            .is_err()
        );
    }
}

#[test]
fn zero_argument_panicking_calls_are_not_misclassified_as_legacy_ssa() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for body in ["42_u8", "255_u8 + 1_u8"] {
            let source = format!(
                "module main; fn leaf() -> u8 !{{panic}} {{ {body} }} fn main() -> u8 !{{panic}} {{ leaf() }}"
            );
            let compiled = compile(&source, target);
            let actual = observe(&compiled, vec![]);
            if body == "42_u8" {
                assert_eq!(actual, returned(byte(42)));
            } else {
                assert!(
                    matches!(actual.outcome(), Some(Outcome::Panic(info)) if *info.payload() == PanicPayload::Overflow)
                );
            }
            admit(&compiled);
        }
    }
}

#[test]
fn zero_argument_call_fix_retains_fail_closed_ssa_metadata_checks() {
    use anvl_ssa::{
        Block, CheckedOperation, Instruction, Operation, ResultDef, SsaLimits, SsaType, verify,
    };
    use anvl_type::{CanonicalType, PrimitiveType};
    let compiled = compile(
        "module main; fn leaf() -> u8 !{panic} { 42_u8 } fn main() -> u8 !{panic} { leaf() }",
        TargetPointerWidth::W32,
    );
    let original = compiled
        .program
        .functions()
        .iter()
        .find(|function| function.function().subject() == compiled.program.entry())
        .unwrap()
        .function();
    for fault in 0..5 {
        let mut function = original.clone();
        let mut changed = 0;
        for block in function.blocks_mut() {
            let instructions = block
                .instructions()
                .iter()
                .map(|instruction| {
                    if !matches!(
                        instruction.operation(),
                        Operation::Checked {
                            operation: CheckedOperation::Call { .. },
                            ..
                        }
                    ) {
                        return instruction.clone();
                    }
                    changed += 1;
                    let mut operation = instruction.operation().clone();
                    let u8_type = SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8));
                    let result = &instruction.results()[0];
                    let ty = match fault {
                        0 => SsaType::CheckedCall {
                            result: Box::new(SsaType::Language(CanonicalType::Primitive(
                                PrimitiveType::Bool,
                            ))),
                            inout: Box::new([]),
                        },
                        1 => SsaType::CheckedCall {
                            result: Box::new(u8_type.clone()),
                            inout: Box::new([u8_type]),
                        },
                        2 => SsaType::Checked(Box::new(u8_type)),
                        _ => result.ty().clone(),
                    };
                    if let Operation::Checked {
                        argument_modes,
                        access_tokens,
                        ..
                    } = &mut operation
                    {
                        if fault == 3 {
                            *argument_modes = Box::new([anvl_runtime::ParameterMode::Read]);
                        }
                        if fault == 4 {
                            *access_tokens = Box::new([None]);
                        }
                    }
                    Instruction::new(
                        [ResultDef::new(result.id(), ty, result.ownership())],
                        operation,
                        instruction.semantic_subject().cloned(),
                        instruction.report_provenance(),
                    )
                })
                .collect::<Vec<_>>();
            *block = Block::new(
                block.id(),
                block.parameters().to_vec(),
                instructions,
                block.terminator().clone(),
            );
        }
        assert_eq!(changed, 1);
        assert!(
            verify(
                function,
                SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65536, 4096, 128).unwrap()
            )
            .is_err(),
            "malformed zero-argument call accepted: {fault}"
        );
    }
}

#[test]
fn telemetry_source_matches_independent_boundary_product() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(VALIDATOR, target).unwrap();
        admit(&compiled);
        for reading in BOUNDARIES {
            for low in BOUNDARIES {
                for high in BOUNDARIES {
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
                            assert_eq!(
                                observe(
                                    &compiled,
                                    vec![
                                        byte(reading),
                                        byte(low),
                                        byte(high),
                                        RuntimeValue::Bool(valid),
                                        RuntimeValue::Bool(enabled)
                                    ]
                                ),
                                returned(byte(expected))
                            );
                        }
                    }
                }
            }
        }
    }
}
