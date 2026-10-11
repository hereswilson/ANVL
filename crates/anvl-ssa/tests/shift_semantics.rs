use anvl_runtime::{
    BinaryOperator, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraph,
    ExecutableGraphBuilder, ExecutableNodeFacts, GraphError, IntegerWidth, Interpreter,
    MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue, SemanticObservation,
    SemanticOp, TargetPointerWidth,
};
use anvl_semantic::{AccessTransition, DigestDescriptor, ValueCategory};
use anvl_ssa::{
    Block, BlockId, Function, FunctionSignature, Instruction, LoweringSignature, Operation,
    Ownership, PureOperation, ResultDef, SsaInterpreter, SsaLimits, SsaType, Terminator, ValueId,
    lower_program, verify,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};

fn signed(width: IntegerWidth, value: i128) -> RuntimeValue {
    RuntimeValue::Signed { width, value }
}

fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

fn primitive(value: &RuntimeValue) -> PrimitiveType {
    use IntegerWidth::*;
    match value {
        RuntimeValue::Signed { width, .. } => match width {
            W8 => PrimitiveType::I8,
            W16 => PrimitiveType::I16,
            W32 => PrimitiveType::I32,
            W64 => PrimitiveType::I64,
            W128 => PrimitiveType::I128,
            _ => panic!("no signed pointer primitive"),
        },
        RuntimeValue::Unsigned { width, .. } => match width {
            W8 => PrimitiveType::U8,
            W16 => PrimitiveType::U16,
            W32 => PrimitiveType::U32,
            W64 => PrimitiveType::U64,
            W128 => PrimitiveType::U128,
            Pointer32 | Pointer64 => PrimitiveType::Usize,
        },
        RuntimeValue::Bool(_) => PrimitiveType::Bool,
        _ => panic!("unexpected fixture type"),
    }
}

fn subject() -> DigestDescriptor {
    DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"51".repeat(32)).unwrap()
}

fn ty(value: &RuntimeValue) -> SsaType {
    SsaType::Language(CanonicalType::Primitive(primitive(value)))
}

fn limits() -> SsaLimits {
    SsaLimits::new(32, 32, 64, 128, 64, 128, 256, 512, 128, 32).unwrap()
}

fn graph(
    target: TargetPointerWidth,
    operator: BinaryOperator,
    left: RuntimeValue,
    right: RuntimeValue,
) -> Result<ExecutableGraph, GraphError> {
    graph_with_shift(target, operator, left, right, false)
}

fn graph_with_shift(
    target: TargetPointerWidth,
    operator: BinaryOperator,
    left: RuntimeValue,
    right: RuntimeValue,
    shift_left: bool,
) -> Result<ExecutableGraph, GraphError> {
    let mut builder =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
    let facts = |value: &RuntimeValue, effects: Vec<Effect>, ordinal| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive(value)),
            effects,
            ValueCategory::Value,
            AccessTransition::None,
            ordinal,
        )
    };
    let mut left_id = builder
        .add_typed_node(
            subject(),
            facts(&left, vec![], 0),
            SemanticOp::Literal(left.clone()),
        )
        .unwrap();
    let right_id = builder
        .add_typed_node(
            subject(),
            facts(&right, vec![], 1),
            SemanticOp::Literal(right),
        )
        .unwrap();
    if shift_left {
        let count = unsigned(IntegerWidth::W8, 1);
        let count_id = builder
            .add_typed_node(
                subject(),
                facts(&count, vec![], 2),
                SemanticOp::Literal(count),
            )
            .unwrap();
        left_id = builder
            .add_typed_node(
                subject(),
                facts(&left, vec![Effect::Panic], 3),
                SemanticOp::Binary {
                    operator: BinaryOperator::ShiftLeft,
                    left: left_id,
                    right: count_id,
                },
            )
            .unwrap();
    }
    let root = builder
        .add_typed_node(
            subject(),
            facts(&left, vec![Effect::Panic], if shift_left { 4 } else { 2 }),
            SemanticOp::Binary {
                operator,
                left: left_id,
                right: right_id,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(subject(), [], root))
        .unwrap();
    builder.finish(entry)
}

#[test]
fn signed_minimum_remainder_negative_one_overflows_at_every_width() {
    use IntegerWidth::*;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (width, minimum) in [
            (W8, -128),
            (W16, -32768),
            (W32, -2147483648),
            (W64, -9223372036854775808),
            (W128, i128::MIN),
        ] {
            check(
                target,
                BinaryOperator::Remainder,
                signed(width, minimum),
                signed(width, -1),
                Err(PanicPayload::Overflow),
            );
            check(
                target,
                BinaryOperator::Remainder,
                signed(width, minimum),
                signed(width, 1),
                Ok(signed(width, 0)),
            );
            check(
                target,
                BinaryOperator::Remainder,
                signed(width, minimum + 1),
                signed(width, -1),
                Ok(signed(width, 0)),
            );
        }
    }
}

#[test]
fn shifted_signed_minimum_still_triggers_remainder_overflow() {
    use IntegerWidth::*;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (width, high) in [(W8, 64), (W128, 85070591730234615865843651857942052864)] {
            let left = signed(width, high);
            let graph = graph_with_shift(
                target,
                BinaryOperator::Remainder,
                left.clone(),
                signed(width, -1),
                true,
            )
            .unwrap();
            let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
            let program = lower_program(
                &graph,
                [(
                    graph.entry(),
                    LoweringSignature::new([], ty(&left), [Effect::Panic]),
                )],
                limits(),
            )
            .unwrap();
            expect(
                &Interpreter::new(&graph, input.clone())
                    .run()
                    .semantic_observation(),
                &Err(PanicPayload::Overflow),
            );
            expect(
                &SsaInterpreter::new(&program, input).run(),
                &Err(PanicPayload::Overflow),
            );
        }
    }
}

fn expect(observation: &SemanticObservation, expected: &Result<RuntimeValue, PanicPayload>) {
    assert!(observation.complete(), "{observation:?}");
    assert_eq!(observation.invalid(), None);
    assert_eq!(observation.limit(), None);
    match expected {
        Ok(value) => assert_eq!(observation.outcome(), Some(&Outcome::Return(value.clone()))),
        Err(payload) => {
            let Some(Outcome::Panic(panic)) = observation.outcome() else {
                panic!("expected {payload:?}, got {observation:?}");
            };
            assert_eq!(panic.payload(), payload);
            assert_eq!(panic.definition(), &subject());
        }
    }
}

fn check(
    target: TargetPointerWidth,
    operator: BinaryOperator,
    left: RuntimeValue,
    right: RuntimeValue,
    expected: Result<RuntimeValue, PanicPayload>,
) {
    let graph = graph(target, operator, left.clone(), right.clone()).unwrap();
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let program = lower_program(
        &graph,
        [(
            graph.entry(),
            LoweringSignature::new([], ty(&left), [Effect::Panic]),
        )],
        limits(),
    )
    .unwrap_or_else(|error| panic!("{left:?} {operator:?} {right:?}: {error:?}"));
    // Each execution is checked against a literal oracle, not only against its sibling.
    expect(
        &Interpreter::new(&graph, input.clone())
            .run()
            .semantic_observation(),
        &expected,
    );
    expect(&SsaInterpreter::new(&program, input).run(), &expected);
}

#[test]
fn every_integer_count_kind_is_accepted_without_changing_the_left_type() {
    use IntegerWidth::*;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let pointer = if target == TargetPointerWidth::W32 {
            Pointer32
        } else {
            Pointer64
        };
        let mut values = Vec::new();
        for width in [W8, W16, W32, W64, W128] {
            values.push((signed(width, 1), signed(width, 2)));
            values.push((unsigned(width, 1), unsigned(width, 2)));
        }
        values.push((unsigned(pointer, 1), unsigned(pointer, 2)));
        for (left, expected) in &values {
            for (count, _) in &values {
                check(
                    target,
                    BinaryOperator::ShiftLeft,
                    left.clone(),
                    count.clone(),
                    Ok(expected.clone()),
                );
                check(
                    target,
                    BinaryOperator::ShiftRight,
                    expected.clone(),
                    count.clone(),
                    Ok(left.clone()),
                );
            }
        }
    }
}

#[test]
fn left_shift_discards_bits_and_signed_results_reinterpret_the_left_width() {
    use IntegerWidth::*;
    // Independent boundary values: no production mask/shift helper computes the oracle.
    let cases = [
        (unsigned(W8, 128), unsigned(W8, 0)),
        (unsigned(W16, 32768), unsigned(W16, 0)),
        (unsigned(W32, 2147483648), unsigned(W32, 0)),
        (unsigned(W64, 9223372036854775808), unsigned(W64, 0)),
        (
            unsigned(W128, 170141183460469231731687303715884105728),
            unsigned(W128, 0),
        ),
        (signed(W8, 127), signed(W8, -2)),
        (signed(W16, 32767), signed(W16, -2)),
        (signed(W32, 2147483647), signed(W32, -2)),
        (signed(W64, 9223372036854775807), signed(W64, -2)),
        (signed(W128, i128::MAX), signed(W128, -2)),
        (signed(W8, -128), signed(W8, 0)),
        (signed(W128, i128::MIN), signed(W128, 0)),
    ];
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (left, expected) in &cases {
            check(
                target,
                BinaryOperator::ShiftLeft,
                left.clone(),
                unsigned(W8, 1),
                Ok(expected.clone()),
            );
        }
        let (pointer, high) = if target == TargetPointerWidth::W32 {
            (Pointer32, 2147483648)
        } else {
            (Pointer64, 9223372036854775808)
        };
        check(
            target,
            BinaryOperator::ShiftLeft,
            unsigned(pointer, high),
            signed(W8, 1),
            Ok(unsigned(pointer, 0)),
        );
    }
}

#[test]
fn counts_use_the_left_width_and_are_checked_before_any_narrowing() {
    use IntegerWidth::*;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (left, highest) in [
            (signed(W8, 1), signed(W8, -128)),
            (unsigned(W8, 1), unsigned(W8, 128)),
            (signed(W128, 1), signed(W128, i128::MIN)),
            (
                unsigned(W128, 1),
                unsigned(W128, 170141183460469231731687303715884105728),
            ),
        ] {
            let bits = match &left {
                RuntimeValue::Signed { width, .. } | RuntimeValue::Unsigned { width, .. } => {
                    width.bits()
                }
                _ => unreachable!(),
            };
            check(
                target,
                BinaryOperator::ShiftLeft,
                left.clone(),
                signed(W128, 0),
                Ok(left.clone()),
            );
            check(
                target,
                BinaryOperator::ShiftLeft,
                left.clone(),
                unsigned(W128, u128::from(bits - 1)),
                Ok(highest),
            );
            for count in [
                signed(W8, -1),
                signed(W128, i128::MIN),
                signed(W128, i128::MAX),
                unsigned(W128, u128::MAX),
                unsigned(W64, 4294967296),
                unsigned(W128, u128::from(bits)),
            ] {
                for operator in [BinaryOperator::ShiftLeft, BinaryOperator::ShiftRight] {
                    check(
                        target,
                        operator,
                        left.clone(),
                        count.clone(),
                        Err(PanicPayload::InvalidShift),
                    );
                }
            }
        }
        check(
            target,
            BinaryOperator::ShiftRight,
            signed(W8, -128),
            unsigned(W128, 7),
            Ok(signed(W8, -1)),
        );
        check(
            target,
            BinaryOperator::ShiftRight,
            signed(W128, i128::MIN),
            unsigned(W8, 127),
            Ok(signed(W128, -1)),
        );
        check(
            target,
            BinaryOperator::ShiftRight,
            unsigned(W128, u128::MAX),
            signed(W8, 127),
            Ok(unsigned(W128, 1)),
        );
    }
}

#[test]
fn malformed_inputs_and_mixed_arithmetic_do_not_become_language_shift_panics() {
    use IntegerWidth::*;
    for (operator, left, right) in [
        (BinaryOperator::Add, signed(W8, 1), unsigned(W8, 1)),
        (BinaryOperator::Add, unsigned(W8, 1), unsigned(W16, 1)),
        (
            BinaryOperator::ShiftLeft,
            signed(W8, 1),
            RuntimeValue::Bool(true),
        ),
        (
            BinaryOperator::ShiftLeft,
            RuntimeValue::Bool(true),
            signed(W8, -1),
        ),
    ] {
        let graph = graph(TargetPointerWidth::W64, operator, left.clone(), right).unwrap();
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        let observed = Interpreter::new(&graph, input).run().semantic_observation();
        assert!(observed.invalid().is_some(), "{observed:?}");
        assert_eq!(observed.outcome(), None);
        assert!(
            lower_program(
                &graph,
                [(
                    graph.entry(),
                    LoweringSignature::new([], ty(&left), [Effect::Panic])
                )],
                limits()
            )
            .is_err()
        );
    }
    for count in [unsigned(W8, 256), signed(W8, 128), signed(W8, -129)] {
        assert!(
            graph(
                TargetPointerWidth::W64,
                BinaryOperator::ShiftLeft,
                signed(W8, 1),
                count
            )
            .is_err()
        );
    }
    check(
        TargetPointerWidth::W64,
        BinaryOperator::Add,
        unsigned(W8, 255),
        unsigned(W8, 1),
        Err(PanicPayload::Overflow),
    );
}

#[test]
fn shifts_cannot_bypass_checked_control_flow_as_pure_operations() {
    let ty = ty(&signed(IntegerWidth::W8, 1));
    for operator in [BinaryOperator::ShiftLeft, BinaryOperator::ShiftRight] {
        let function = Function::new(
            subject(),
            FunctionSignature::new([ty.clone(), ty.clone()], ty.clone()),
            [],
        )
        .blocks([Block::new(
            BlockId::new(0),
            [
                ResultDef::new(ValueId::new(0), ty.clone(), Ownership::Copy),
                ResultDef::new(ValueId::new(1), ty.clone(), Ownership::Copy),
            ],
            [Instruction::new(
                [ResultDef::new(ValueId::new(2), ty.clone(), Ownership::Copy)],
                Operation::Pure {
                    operation: PureOperation::Binary(operator),
                    arguments: vec![ValueId::new(0), ValueId::new(1)].into_boxed_slice(),
                    result_type: ty.clone(),
                },
                None,
                None,
            )],
            Terminator::Return(ValueId::new(2)),
        )]);
        assert_eq!(
            verify(function, limits()).unwrap_err().code(),
            "SSA-OPERATION"
        );
    }
}
