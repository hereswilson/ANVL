use anvl_elaborate::compile_source;
use anvl_runtime::{
    EvaluationLimit, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload,
    RuntimeValue, SemanticObservation, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;

fn u32_value(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W32,
        value,
    }
}

fn run(
    source: &str,
    target: TargetPointerWidth,
    values: Vec<RuntimeValue>,
    limits: MachineLimits,
) -> [SemanticObservation; 2] {
    [
        run_engine(source, target, values.clone(), limits, false),
        run_engine(source, target, values, limits, true),
    ]
}

fn run_engine(
    source: &str,
    target: TargetPointerWidth,
    values: Vec<RuntimeValue>,
    limits: MachineLimits,
    ssa: bool,
) -> SemanticObservation {
    let compiled =
        compile_source(source.as_bytes(), target).expect("repeat execution must compile");
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1_000_000, 10_000, 128).unwrap());
    let program = compiled.program.admit(&mut budget).unwrap();
    let context = program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(program.entry()).unwrap()
    else {
        panic!("entry must have a checked signature")
    };
    assert_eq!(values.len(), parameters.len());
    let typed = values
        .into_iter()
        .zip(parameters)
        .map(|(value, parameter)| {
            let ty = context
                .instantiate_closed_type(&parameter.ty, &[], u16::from(target.bits()), &mut budget)
                .unwrap();
            ValidatedValue::from_untyped(value, ty, context.clone(), target, &mut budget).unwrap()
        })
        .collect();
    let input = MachineInput::from_typed(
        typed,
        [],
        [],
        limits,
        context,
        program.entry(),
        target,
        &mut budget,
    )
    .unwrap();
    if ssa {
        SsaInterpreter::new_with_admitted_input(&program, input)
            .unwrap()
            .run()
    } else {
        Interpreter::new_with_admitted_input(&compiled.graph, input)
            .unwrap()
            .run()
            .semantic_observation()
    }
}

fn assert_return(observation: &SemanticObservation, value: RuntimeValue) {
    assert!(observation.complete(), "{observation:?}");
    assert_eq!(observation.invalid(), None);
    assert_eq!(observation.limit(), None);
    assert_eq!(observation.outcome(), Some(&Outcome::Return(value)));
    assert!(observation.host_events().is_empty());
    assert!(observation.allocation_events().is_empty());
}

#[test]
fn repeat_evaluates_seed_once_at_zero_one_and_many() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for length in [0, 1, 3] {
            let source = format!(
                "module main; fn seed(inout count: u32) -> u32 !{{panic}} {{ count = count + 1_u32; 7_u32 }} fn main(inout count: u32) -> u32 !{{panic}} {{ let values = [seed(inout count); {length}]; count }}"
            );
            for observation in run(
                &source,
                target,
                vec![u32_value(10)],
                MachineLimits::generous(),
            ) {
                assert_return(&observation, u32_value(11));
                assert_eq!(observation.inout_outputs(), &[u32_value(11)]);
            }
        }
    }
}

#[test]
fn zero_repeat_preserves_seed_failure_and_suppresses_later_effects() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for length in [0, 1, 3] {
            let source = format!(
                "module main; fn seed(inout count: u32) -> u32 !{{panic}} {{ count = 7_u32; 1_u32 / 0_u32 }} fn main(inout count: u32) -> u32 !{{panic}} {{ let values = [seed(inout count); {length}]; count = 99_u32; count }}"
            );
            for observation in run(
                &source,
                target,
                vec![u32_value(0)],
                MachineLimits::generous(),
            ) {
                assert!(observation.complete(), "{observation:?}");
                assert!(
                    matches!(observation.outcome(), Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::DivideByZero)
                );
                assert_eq!(observation.inout_outputs(), &[u32_value(7)]);
                assert!(observation.host_events().is_empty());
            }
        }
    }
}

#[test]
fn repeated_nested_values_preserve_siblings_and_original() {
    let source = "module main; fn main() -> u32 !{panic} { var seed = [2_u32; 2]; var rows = [seed; 3]; seed[0_usize] = 40_u32; var first = rows[0_usize]; first[0_usize] = 9_u32; rows[0_usize] = first; rows[0_usize][0_usize] + rows[1_usize][0_usize] + rows[2_usize][1_usize] + seed[0_usize] }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for observation in run(source, target, vec![], MachineLimits::generous()) {
            assert_return(&observation, u32_value(53));
        }
    }
}

// These additions qualify the current implementation, not an original TDD red.
#[test]
fn repeated_records_with_array_fields_preserve_each_sibling_and_original() {
    // Field assignment is not in the executable source subset. Copy the field
    // array, mutate it, and replace the whole record through supported writes.
    let template = r#"module main;
struct Cell { values: [u32; 2], tag: u32, }
fn main() -> [u32; 12] !{panic} {
    var seed = Cell { values: [2_u32; 2], tag: 5_u32 };
    var rows = CONSTRUCTOR;
    var original_values = seed.values;
    original_values[0_usize] = 40_u32;
    seed = Cell { values: original_values, tag: 50_u32 };
    var first_values = rows[0_usize].values;
    first_values[1_usize] = 9_u32;
    rows[0_usize] = Cell { values: first_values, tag: 7_u32 };
    var second_values = rows[1_usize].values;
    second_values[0_usize] = 6_u32;
    rows[1_usize] = Cell { values: second_values, tag: 8_u32 };
    [seed.values[0_usize], seed.values[1_usize], seed.tag,
     rows[0_usize].values[0_usize], rows[0_usize].values[1_usize], rows[0_usize].tag,
     rows[1_usize].values[0_usize], rows[1_usize].values[1_usize], rows[1_usize].tag,
     rows[2_usize].values[0_usize], rows[2_usize].values[1_usize], rows[2_usize].tag]
}"#;
    // Check every field separately: a checksum could conceal compensating errors.
    let expected = RuntimeValue::Array(
        [40, 2, 50, 2, 9, 7, 6, 2, 8, 2, 2, 5]
            .into_iter()
            .map(u32_value)
            .collect(),
    );
    for constructor in ["[seed; 3]", "[seed, seed, seed]"] {
        let source = template.replace("CONSTRUCTOR", constructor);
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            for ssa in [false, true] {
                let observation =
                    run_engine(&source, target, vec![], MachineLimits::generous(), ssa);
                assert_return(&observation, expected.clone());
                assert!(observation.inout_outputs().is_empty());
            }
        }
    }
}

#[test]
fn compact_repeat_and_explicit_lists_match_independent_literal_values() {
    let cases = [
        (
            "[u32; 0]",
            "[7_u32; 0]",
            "[]",
            RuntimeValue::Array(Box::new([])),
        ),
        (
            "[u32; 1]",
            "[7_u32; 1]",
            "[7_u32]",
            RuntimeValue::Array(vec![u32_value(7)].into()),
        ),
        (
            "[u32; 3]",
            "[7_u32; 3]",
            "[7_u32, 7_u32, 7_u32]",
            RuntimeValue::Array(vec![u32_value(7), u32_value(7), u32_value(7)].into()),
        ),
        (
            "[[u32; 2]; 3]",
            "[[2_u32, 5_u32]; 3]",
            "[[2_u32, 5_u32], [2_u32, 5_u32], [2_u32, 5_u32]]",
            RuntimeValue::Array(
                vec![
                    RuntimeValue::Array(vec![u32_value(2), u32_value(5)].into()),
                    RuntimeValue::Array(vec![u32_value(2), u32_value(5)].into()),
                    RuntimeValue::Array(vec![u32_value(2), u32_value(5)].into()),
                ]
                .into(),
            ),
        ),
    ];
    for (result_type, compact, explicit, expected) in cases {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            for ssa in [false, true] {
                for expression in [compact, explicit] {
                    let source =
                        format!("module main; fn main() -> {result_type} !{{}} {{ {expression} }}");
                    let observation =
                        run_engine(&source, target, vec![], MachineLimits::generous(), ssa);
                    // Each engine/form must return the independently specified tree;
                    // agreement between two empty, incomplete or wrong runs cannot pass.
                    assert_return(&observation, expected.clone());
                    assert!(observation.inout_outputs().is_empty());
                }
            }
        }
    }
}

#[test]
fn real_source_buffer_sizes_construct_without_expanding_source_nodes() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for length in [256, 4096, 65536] {
            let source = format!(
                "module main; fn main() -> u8 !{{}} {{ let bytes = [7_u8; {length}]; bytes[{}_usize] }}",
                length - 1
            );
            for observation in run(&source, target, vec![], MachineLimits::generous()) {
                assert_return(
                    &observation,
                    RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: 7,
                    },
                );
            }
        }
    }
}

#[test]
fn repeat_result_preflight_counts_seed_and_expanded_tree_once() {
    let source = "module main; fn main() -> [u8; 3] !{} { [7_u8; 3] }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for ssa in [false, true] {
            // Construction is seed (1 element/1 byte) plus result (4/3).
            // Reference also charges the root function return (4/3); SSA keeps live bindings.
            let (elements, bytes) = if ssa { (5, 4) } else { (9, 7) };
            let exact = MachineLimits::generous()
                .with_value_elements(elements)
                .with_value_bytes(bytes)
                .with_value_depth(2);
            {
                let observation = run_engine(source, target, vec![], exact, ssa);
                assert_return(
                    &observation,
                    RuntimeValue::Array(
                        vec![
                            RuntimeValue::Unsigned {
                                width: IntegerWidth::W8,
                                value: 7
                            };
                            3
                        ]
                        .into(),
                    ),
                );
            }
            for (limits, expected) in [
                (
                    exact.with_value_elements(elements - 1),
                    EvaluationLimit::ValueElements,
                ),
                (
                    exact.with_value_bytes(bytes - 1),
                    EvaluationLimit::ValueBytes,
                ),
                (exact.with_value_depth(1), EvaluationLimit::ValueDepth),
            ] {
                {
                    let observation = run_engine(source, target, vec![], limits, ssa);
                    assert_eq!(observation.limit(), Some(expected), "{observation:?}");
                    assert_eq!(observation.invalid(), None);
                    assert_eq!(observation.outcome(), None);
                }
            }
        }
    }
}

#[test]
fn zero_byte_and_nested_results_obey_expanded_limits() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for observation in run(
            "module main; fn main() -> [(); 1048576] !{} { [(); 1048576] }",
            target,
            vec![],
            MachineLimits::generous(),
        ) {
            assert_eq!(
                observation.limit(),
                Some(EvaluationLimit::ValueElements),
                "{observation:?}"
            );
            assert_eq!(observation.invalid(), None);
        }
        let source = "module main; fn main() -> [[(); 2]; 3] !{} { [[(); 2]; 3] }";
        for ssa in [false, true] {
            // Seed scalar (1), inner array (3), outer array (10), all zero bytes.
            // Reference additionally charges the function return (10).
            let elements = if ssa { 14 } else { 24 };
            let exact = MachineLimits::generous()
                .with_value_elements(elements)
                .with_value_bytes(0)
                .with_value_depth(3);
            {
                let observation = run_engine(source, target, vec![], exact, ssa);
                assert_return(
                    &observation,
                    RuntimeValue::Array(
                        vec![RuntimeValue::Array(vec![RuntimeValue::Unit; 2].into()); 3].into(),
                    ),
                );
            }
            {
                let observation = run_engine(
                    source,
                    target,
                    vec![],
                    exact.with_value_elements(elements - 1),
                    ssa,
                );
                assert_eq!(
                    observation.limit(),
                    Some(EvaluationLimit::ValueElements),
                    "{observation:?}"
                );
            }
        }
    }
}

#[test]
fn raw_repeat_seed_return_and_break_preserve_terminal_flow() {
    use anvl_runtime::{
        BinderId, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder,
        ExecutableNodeFacts, Parameter, ParameterMode, SemanticOp,
    };
    use anvl_semantic::{AccessTransition, DigestDescriptor, ValueCategory};
    use anvl_ssa::{LoweringParameter, LoweringSignature, Ownership, SsaType, lower_program};
    use anvl_type::PrimitiveType;

    // Validation-first raw-graph qualification. Source return/break statements
    // remain outside the executable source subset; this does not promote them.
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for is_break in [false, true] {
            for length in [0, 1, 3] {
                let owner = DigestDescriptor::parse(
                    "anvl-digest/1",
                    "definition-v2",
                    "sha256",
                    &"c".repeat(64),
                )
                .unwrap();
                let counter = BinderId::new(owner.clone(), 0, 0);
                let u32_type = CanonicalType::Primitive(PrimitiveType::U32);
                let unit_type = CanonicalType::Primitive(PrimitiveType::Unit);
                let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
                    .target_pointer_width(target);
                let mut ordinal = 0;
                let mut add = |ty, operation| {
                    let facts = ExecutableNodeFacts::new(
                        ty,
                        [],
                        ValueCategory::Value,
                        AccessTransition::None,
                        ordinal,
                    );
                    ordinal += 1;
                    builder
                        .add_typed_node(owner.clone(), facts, operation)
                        .unwrap()
                };
                let seven = add(u32_type.clone(), SemanticOp::Literal(u32_value(7)));
                let write_seven = add(
                    unit_type.clone(),
                    SemanticOp::LocalWrite {
                        binder: counter.clone(),
                        value: seven,
                    },
                );
                let forty_two = add(u32_type.clone(), SemanticOp::Literal(u32_value(42)));
                let terminal = add(
                    u32_type.clone(),
                    if is_break {
                        SemanticOp::Break(Some(forty_two))
                    } else {
                        SemanticOp::Return(forty_two)
                    },
                );
                let seed = add(
                    u32_type.clone(),
                    SemanticOp::Block {
                        statements: Box::new([write_seven]),
                        tail: Some(terminal),
                    },
                );
                let repeat = add(
                    CanonicalType::Array {
                        element: Box::new(u32_type.clone()),
                        length,
                    },
                    SemanticOp::ArrayRepeat { seed, length },
                );
                let ninety_nine = add(u32_type.clone(), SemanticOp::Literal(u32_value(99)));
                let write_later = add(
                    unit_type,
                    SemanticOp::LocalWrite {
                        binder: counter.clone(),
                        value: ninety_nine,
                    },
                );
                let after_repeat = add(
                    u32_type.clone(),
                    SemanticOp::Block {
                        statements: Box::new([repeat, write_later]),
                        tail: Some(ninety_nine),
                    },
                );
                let body = if is_break {
                    add(u32_type.clone(), SemanticOp::Loop { body: after_repeat })
                } else {
                    after_repeat
                };
                let entry = builder
                    .add_definition(ExecutableDefinition::new(
                        owner,
                        [Parameter::new(counter.clone(), ParameterMode::Inout)],
                        body,
                    ))
                    .unwrap();
                let graph = builder
                    .finish_with_admission_budget(
                        entry,
                        &mut AdmissionBudget::new(AdmissionLimits::new(32, 1, 8).unwrap()),
                    )
                    .expect("terminal repeat graph must pass explicit type admission");
                let program = lower_program(
                    &graph,
                    [(entry, LoweringSignature::new(
                        [LoweringParameter::new(
                            counter, SsaType::Language(u32_type.clone()), Ownership::Copy,
                        ).with_mode(ParameterMode::Inout)],
                        SsaType::Language(u32_type), [],
                    ))],
                    anvl_elaborate::CompilationLimits::default().ssa,
                ).unwrap_or_else(|error| panic!(
                    "raw terminal lowering rejected target={target:?}, break={is_break}, N={length}: {error:?}"
                ));
                let input =
                    MachineInput::new([u32_value(0)], [], [], MachineLimits::generous()).unwrap();
                for observation in [
                    Interpreter::new(&graph, input.clone())
                        .run()
                        .semantic_observation(),
                    SsaInterpreter::new(&program, input).run(),
                ] {
                    assert_return(&observation, u32_value(42));
                    assert_eq!(
                        observation.inout_outputs(),
                        &[u32_value(7)],
                        "target={target:?}, break={is_break}, N={length}"
                    );
                }
            }
        }
    }
}

#[test]
fn raw_affine_seed_cannot_hide_behind_copy_metadata_even_at_zero() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for length in [0, 1, 3] {
            let source = format!(
                "module main; fn main(seed: u8) -> [u8; {length}] !{{}} {{ [seed; {length}] }}"
            );
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let input = MachineInput::new(
                [RuntimeValue::Text("affine".into())],
                [],
                [],
                MachineLimits::generous(),
            )
            .unwrap();
            for observation in [
                Interpreter::new(&compiled.graph, input.clone())
                    .run()
                    .semantic_observation(),
                SsaInterpreter::new(&compiled.program, input).run(),
            ] {
                assert_eq!(
                    observation.invalid(),
                    Some(&anvl_runtime::InvalidInput::TypeMismatch),
                    "{observation:?}"
                );
                assert_eq!(observation.outcome(), None);
            }
        }
    }
}

#[test]
fn raw_nominal_payload_cannot_smuggle_affine_fields_into_repeat() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for length in [0, 1, 3] {
            let source = format!(
                "module main; struct Cell {{ value: u8, }} fn main(seed: Cell) -> [Cell; {length}] !{{}} {{ [seed; {length}] }}"
            );
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let symbol = compiled
                .graph
                .nodes()
                .iter()
                .find_map(|node| match node.facts().canonical_type() {
                    CanonicalType::Nominal { symbol, .. } => Some(symbol),
                    _ => None,
                })
                .unwrap();
            let context = compiled.program.nominal_context().unwrap();
            let definition = context.declaration(symbol).unwrap().subject().clone();
            let input = MachineInput::new(
                [RuntimeValue::Record {
                    definition,
                    fields: vec![RuntimeValue::Text("affine".into())].into(),
                }],
                [],
                [],
                MachineLimits::generous(),
            )
            .unwrap();
            for observation in [
                Interpreter::new(&compiled.graph, input.clone())
                    .run()
                    .semantic_observation(),
                SsaInterpreter::new(&compiled.program, input).run(),
            ] {
                assert_eq!(
                    observation.invalid(),
                    Some(&anvl_runtime::InvalidInput::TypeMismatch),
                    "{observation:?}"
                );
                assert_eq!(observation.outcome(), None);
            }
        }
    }
}

#[test]
fn impossible_layout_is_rejected_before_reservation_and_after_ssa_locals() {
    let source =
        "module main; fn main() -> [(); 18446744073709551615] !{} { [(); 18446744073709551615] }";
    let reference = run_engine(
        source,
        TargetPointerWidth::W64,
        vec![],
        MachineLimits::generous(),
        false,
    );
    assert_eq!(
        reference.invalid(),
        Some(&anvl_runtime::InvalidInput::ValueSizeOverflow)
    );
    let ssa = run_engine(
        source,
        TargetPointerWidth::W64,
        vec![],
        MachineLimits::generous(),
        true,
    );
    assert_eq!(ssa.limit(), Some(EvaluationLimit::CounterOverflow));
    let ssa = run_engine(
        source,
        TargetPointerWidth::W64,
        vec![],
        MachineLimits::generous().with_locals(1),
        true,
    );
    assert_eq!(ssa.limit(), Some(EvaluationLimit::Locals));
}

#[test]
fn ssa_repeat_preflight_includes_suspended_caller_bindings() {
    let source = "module main; fn make() -> [u8; 3] !{} { [7_u8; 3] } fn main() -> [u8; 3] !{} { let keep = 9_u8; make() }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        // Suspended keep, callee seed, and prospective array require three locals.
        let exact = run_engine(
            source,
            target,
            vec![],
            MachineLimits::generous().with_locals(3),
            true,
        );
        assert_return(
            &exact,
            RuntimeValue::Array(
                vec![
                    RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: 7
                    };
                    3
                ]
                .into(),
            ),
        );
        let below = run_engine(
            source,
            target,
            vec![],
            MachineLimits::generous().with_locals(2),
            true,
        );
        assert_eq!(below.limit(), Some(EvaluationLimit::Locals));
    }
}

#[test]
fn malformed_ssa_repeat_arity_length_and_ownership_are_rejected() {
    use anvl_ssa::{Block, Instruction, Operation, Ownership, PureOperation, SsaLimits, verify};
    let compiled = compile_source(
        b"module main; fn main() -> [u8; 3] !{} { [7_u8; 3] }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let function = compiled.program.functions()[0].function();
    for mutant in 0..4 {
        let mut changed = 0;
        let blocks = function
            .blocks_ref()
            .iter()
            .map(|block| {
                Block::new(
                    block.id(),
                    block.parameters().iter().cloned(),
                    block.instructions().iter().map(|instruction| {
                        let mut operation = instruction.operation().clone();
                        let mut results = instruction.results().to_vec();
                        if let Operation::Pure {
                            operation: PureOperation::ArrayRepeat { length },
                            arguments,
                            ..
                        } = &mut operation
                        {
                            changed += 1;
                            match mutant {
                                0 => *arguments = Box::new([]),
                                1 => *arguments = vec![arguments[0]; 2].into(),
                                2 => *length = 2,
                                3 => {
                                    results[0] = anvl_ssa::ResultDef::new(
                                        results[0].id(),
                                        results[0].ty().clone(),
                                        Ownership::Affine,
                                    )
                                }
                                _ => unreachable!(),
                            }
                        }
                        Instruction::new(
                            results,
                            operation,
                            instruction.semantic_subject().cloned(),
                            instruction.report_provenance(),
                        )
                    }),
                    block.terminator().clone(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(changed, 1);
        assert!(
            verify(
                function.clone().blocks(blocks),
                SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65536, 4096, 128).unwrap()
            )
            .is_err(),
            "mutant {mutant}"
        );
    }
}
