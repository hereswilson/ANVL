use anvl_elaborate::compile_source;
use anvl_runtime::TargetPointerWidth;
use anvl_type::CanonicalType;
use std::collections::BTreeSet;

fn nominal_identities(declarations: &str, target: TargetPointerWidth) -> BTreeSet<String> {
    let source = format!("module main; {declarations} fn main() -> u32 !{{}} {{ 0_u32 }}");
    let compiled = compile_source(source.as_bytes(), target).unwrap();
    compiled
        .semantic
        .nodes()
        .iter()
        .filter_map(|node| match node.ty() {
            CanonicalType::Nominal { symbol, .. } => {
                Some(format!("{:?}", compiled.semantic.subject(symbol).unwrap()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn closed_copy_classification_uses_stored_fields_and_shared_limits() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_type::PrimitiveType;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (declaration, phantom) in [
            ("struct Item<T> { field: T, }", false),
            ("struct Phantom<T> { flag: bool, }", true),
        ] {
            let source = format!("module main; {declaration} fn main() -> bool !{{}} {{ true }}");
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let context = compiled.semantic.nominal_context().unwrap();
            let symbol = compiled
                .semantic
                .nodes()
                .iter()
                .find_map(|node| match node.ty() {
                    CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
                    _ => None,
                })
                .unwrap();
            let nominal = |argument| CanonicalType::Nominal {
                symbol: symbol.clone(),
                arguments: Box::new([argument]),
            };
            let classify = |ty: &CanonicalType, nodes, depth| {
                context.is_copy_type_at_depth(
                    ty,
                    u16::from(target.bits()),
                    &mut AdmissionBudget::new(AdmissionLimits::new(nodes, 100, depth).unwrap()),
                    1,
                )
            };
            let boolean = nominal(CanonicalType::Primitive(PrimitiveType::Bool));
            let exact = if phantom { 5 } else { 6 };
            assert_eq!(classify(&boolean, exact, 2), Ok(true));
            assert_eq!(
                classify(&boolean, exact - 1, 2),
                Err(AdmissionError::Limit(AdmissionLimit::Nodes))
            );
            assert_eq!(
                classify(&boolean, 100, 1),
                Err(AdmissionError::Limit(AdmissionLimit::Depth))
            );
            assert_eq!(
                classify(
                    &nominal(CanonicalType::Primitive(PrimitiveType::Text)),
                    100,
                    3
                ),
                Ok(phantom)
            );
            assert_eq!(
                classify(&nominal(boolean), if phantom { 6 } else { 11 }, 3),
                Ok(true)
            );
            assert_eq!(
                classify(
                    &nominal(CanonicalType::Nominal {
                        symbol: "unknown".into(),
                        arguments: Box::new([])
                    }),
                    100,
                    3
                ),
                Err(AdmissionError::TypeMismatch)
            );
            let mut zero = AdmissionBudget::new(AdmissionLimits::new(1, 1, 1).unwrap());
            let wrong_target = if target == TargetPointerWidth::W32 {
                64
            } else {
                32
            };
            assert_eq!(
                context.is_copy_type_at_depth(
                    &CanonicalType::Primitive(PrimitiveType::Bool),
                    wrong_target,
                    &mut zero,
                    1
                ),
                Err(AdmissionError::ContextMismatch)
            );
        }
    }
}

#[test]
fn checked_internal_admission_rejects_copy_marked_text() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Ownership, ResultDef, SsaLimits, SsaType,
        Terminator, ValueId, verify,
    };
    use anvl_type::PrimitiveType;
    let compiled = compile_source(
        b"module main; fn main() -> bool !{} { true }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let context = compiled.semantic.nominal_context().unwrap();
    let ty = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Text));
    let raw = Function::new(
        compiled.program.entry().clone(),
        FunctionSignature::new([ty.clone()], ty.clone()),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [ResultDef::new(ValueId::new(0), ty, Ownership::Copy)],
        [],
        Terminator::Return(ValueId::new(0)),
    )]);
    let verified = verify(
        raw,
        SsaLimits::new(10, 10, 10, 10, 10, 10, 10, 100, 10, 10).unwrap(),
    )
    .unwrap();
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(100, 100, 10).unwrap());
    assert_eq!(
        verified.admit_internal_types(&context, TargetPointerWidth::W64, &mut budget),
        Err(AdmissionError::TypeMismatch)
    );
}

#[test]
fn source_text_lowering_has_checked_affine_ownership() {
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};
    use anvl_ssa::Ownership;
    let compiled = compile_source(
        b"module main; fn main() -> text !{} { \"hello\" }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let function = &compiled.program.functions()[0];
    assert!(
        function
            .function()
            .blocks_ref()
            .iter()
            .flat_map(|block| block.instructions())
            .flat_map(|instruction| instruction.results())
            .any(|result| result.ownership() == Ownership::Affine)
    );
    assert_eq!(
        function.admit_internal_types(
            &compiled.program.nominal_context().unwrap(),
            TargetPointerWidth::W64,
            &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap())
        ),
        Ok(())
    );
}

#[test]
fn consuming_text_match_has_checked_affine_ownership() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; fn main() -> text !{} { let word = \"hello\"; match take word { value => take value, } }",target).unwrap();
        assert!(
            compiled
                .program
                .functions()
                .iter()
                .flat_map(|function| function.function().blocks_ref())
                .flat_map(|block| block.instructions())
                .any(|instruction| matches!(
                    instruction.operation(),
                    anvl_ssa::Operation::UnpackPattern { .. }
                ))
        );
        compile_source(b"module main; fn main() -> text !{} { let word = \"hello\"; match take word { value if false => take value, value => take value, } }",target).unwrap();
    }
}

#[test]
fn owned_pattern_unpack_rejects_overlapping_paths_and_wrong_field_types() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_ssa::{Block, Instruction, Operation, SsaLimits, verify};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled=compile_source(br#"module main; enum Pair { Values(text,text), } fn main()->text !{} { match Pair::Values("left","right") { Pair::Values(left,right)=>if left=="left" { take right } else { take left }, } }"#,target).unwrap();
        let function=compiled.program.functions().iter().find(|function| function.function().blocks_ref().iter().flat_map(|block| block.instructions()).any(|instruction| matches!(instruction.operation(),Operation::UnpackPattern { paths,.. } if paths.len()==2))).unwrap().function();
        for fault in [false, true] {
            let raw = function
                .clone()
                .blocks(function.blocks_ref().iter().map(|block| {
                    Block::new(
                        block.id(),
                        block.parameters().to_vec(),
                        block.instructions().iter().map(|instruction| {
                            let mut operation = instruction.operation().clone();
                            if let Operation::UnpackPattern { paths, .. } = &mut operation {
                                if fault {
                                    paths[1] = paths[0].clone();
                                } else {
                                    paths[1] = Box::new([]);
                                }
                            }
                            Instruction::new(
                                instruction.results().to_vec(),
                                operation,
                                instruction.semantic_subject().cloned(),
                                instruction.report_provenance(),
                            )
                        }),
                        block.terminator().clone(),
                    )
                }));
            let verified = verify(
                raw,
                SsaLimits::new(
                    1000, 1000, 1000, 1000, 1000, 1000, 1000, 100_000, 1000, 1000,
                )
                .unwrap(),
            )
            .unwrap();
            assert_eq!(
                verified.admit_operations(
                    &compiled.program.nominal_context().unwrap(),
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
                ),
                Err(AdmissionError::TypeMismatch)
            );
        }
    }
}

#[test]
fn allocation_and_aggregate_operands_follow_take_and_read_contracts() {
    use anvl_runtime::AllocationOperation;
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Instruction, Operation, Ownership,
        PureOperation, ResultDef, SsaLimits, SsaType, Terminator, ValueId, VerificationCode,
        VerificationError, verify,
    };
    use anvl_type::{Effect, PrimitiveType};
    let compiled = compile_source(
        b"module main; struct Item<T> { field: T, } struct Marker { value: Option<bool>, } fn main() -> bool !{} { true }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let record_symbol = compiled
        .semantic
        .nodes()
        .iter()
        .find_map(|node| match node.ty() {
            CanonicalType::Nominal { symbol, arguments }
                if arguments
                    .iter()
                    .any(|argument| matches!(argument, CanonicalType::Parameter { .. })) =>
            {
                Some(symbol.clone())
            }
            _ => None,
        })
        .unwrap();
    let nominal = |name: &str, arguments: Vec<CanonicalType>| CanonicalType::Nominal {
        symbol: anvl_spec::PRELUDE_NOMINAL_TYPES
            .iter()
            .find(|item| item.name == name)
            .unwrap()
            .symbol
            .into(),
        arguments: arguments.into_boxed_slice(),
    };
    let text = CanonicalType::Primitive(PrimitiveType::Text);
    for mode in 0..11 {
        for drop_input in [true, false] {
            let consumes = matches!(mode, 0 | 1 | 6..=10);
            let duplicate = mode == 8;
            let arity = if matches!(mode, 4 | 5 | 8) { 2 } else { 1 };
            let arguments = vec![ValueId::new(0); arity].into_boxed_slice();
            let base = if mode <= 1 {
                nominal("Box", vec![text.clone()])
            } else {
                text.clone()
            };
            let result = SsaType::Language(match mode {
                1 | 3 | 5 => nominal("Result", vec![base, nominal("AllocError", vec![])]),
                6 | 8 => CanonicalType::Tuple(vec![text.clone(); arity].into_boxed_slice()),
                7 => CanonicalType::Array {
                    element: Box::new(text.clone()),
                    length: 1,
                },
                9 => CanonicalType::Nominal {
                    symbol: record_symbol.clone(),
                    arguments: Box::new([text.clone()]),
                },
                10 => nominal("Option", vec![text.clone()]),
                _ => base,
            });
            let operation = if mode >= 6 {
                Operation::Pure {
                    operation: match mode {
                        7 => PureOperation::Array,
                        9 => PureOperation::ConstructRecord {
                            definition: compiled.semantic.subject(&record_symbol).unwrap().clone(),
                            field_ordinals: Box::new([0]),
                        },
                        10 => PureOperation::ConstructVariant {
                            definition: compiled
                                .semantic
                                .nominal_context()
                                .unwrap()
                                .builtin_subject("Option")
                                .unwrap()
                                .clone(),
                            variant_ordinal: 1,
                        },
                        _ => PureOperation::Tuple,
                    },
                    arguments,
                    result_type: result.clone(),
                }
            } else {
                Operation::Allocate {
                    operation: [
                        AllocationOperation::Box,
                        AllocationOperation::TryBox,
                        AllocationOperation::TextClone,
                        AllocationOperation::TryTextClone,
                        AllocationOperation::TextConcat,
                        AllocationOperation::TryTextConcat,
                    ][mode],
                    arguments,
                    result_type: result.clone(),
                }
            };
            let mut instructions = vec![Instruction::new(
                [ResultDef::new(
                    ValueId::new(1),
                    result.clone(),
                    Ownership::Affine,
                )],
                operation,
                Some(anvl_runtime::NodeSubject::new(
                    compiled.program.entry().clone(),
                    0,
                )),
                None,
            )];
            if drop_input {
                instructions.push(Instruction::new(
                    [],
                    Operation::Drop {
                        value: ValueId::new(0),
                    },
                    None,
                    None,
                ));
            }
            let parameter = SsaType::Language(text.clone());
            let raw = Function::new(
                compiled.program.entry().clone(),
                FunctionSignature::new([parameter.clone()], result),
                if mode < 6 {
                    vec![Effect::Alloc]
                } else {
                    vec![]
                },
            )
            .blocks([Block::new(
                BlockId::new(0),
                [ResultDef::new(
                    ValueId::new(0),
                    parameter,
                    Ownership::Affine,
                )],
                instructions,
                Terminator::Return(ValueId::new(1)),
            )]);
            let outcome = verify(
                raw,
                SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 100).unwrap(),
            )
            .map(|_| ());
            if duplicate || drop_input == consumes {
                assert!(
                    matches!(
                        outcome,
                        Err(VerificationError::Invalid(VerificationCode::Ownership))
                    ),
                    "mode {mode}, drop {drop_input}: {outcome:?}"
                );
            } else {
                assert!(
                    outcome.is_ok(),
                    "mode {mode}, drop {drop_input}: {outcome:?}"
                );
            }
        }
    }
}

#[test]
fn instructions_cannot_read_stale_affine_ids_after_transfer() {
    use anvl_runtime::BinaryOperator;
    use anvl_ssa::{
        Block, BlockId, Edge, EdgeArgument, EdgeId, Function, FunctionSignature, Instruction,
        Operation, Ownership, PureOperation, ResultDef, SsaLimits, SsaType, Terminator, ValueId,
        VerificationCode, VerificationError, verify,
    };
    use anvl_type::PrimitiveType;
    let compiled = compile_source(
        b"module main; fn main() -> bool !{} { true }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    for stale in [false, true] {
        let text = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Text));
        let boolean = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
        let operand = ValueId::new(if stale { 0 } else { 1 });
        let compare = Instruction::new(
            [ResultDef::new(
                ValueId::new(2),
                boolean.clone(),
                Ownership::Copy,
            )],
            Operation::Pure {
                operation: PureOperation::Binary(BinaryOperator::Equal),
                arguments: Box::new([operand, operand]),
                result_type: boolean.clone(),
            },
            None,
            None,
        );
        let drop = Instruction::new(
            [],
            Operation::Drop {
                value: ValueId::new(1),
            },
            None,
            None,
        );
        let instructions = if stale {
            vec![drop, compare]
        } else {
            vec![compare, drop]
        };
        let raw = Function::new(
            compiled.program.entry().clone(),
            FunctionSignature::new([text.clone()], boolean),
            [],
        )
        .blocks([
            Block::new(
                BlockId::new(0),
                [ResultDef::new(
                    ValueId::new(0),
                    text.clone(),
                    Ownership::Affine,
                )],
                [],
                Terminator::Jump(Edge::new(
                    EdgeId::new(0),
                    BlockId::new(1),
                    [EdgeArgument::Value(ValueId::new(0))],
                )),
            ),
            Block::new(
                BlockId::new(1),
                [ResultDef::new(ValueId::new(1), text, Ownership::Affine)],
                instructions,
                Terminator::Return(ValueId::new(2)),
            ),
        ]);
        let outcome = verify(
            raw,
            SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 100).unwrap(),
        )
        .map(|_| ());
        if stale {
            assert!(
                matches!(
                    outcome,
                    Err(VerificationError::Invalid(VerificationCode::Ownership))
                ),
                "{outcome:?}"
            );
        } else {
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    }
}

#[test]
fn cfg_edges_cannot_revive_consumed_affine_values() {
    use anvl_ssa::{
        Block, BlockId, Edge, EdgeArgument, EdgeId, Function, FunctionSignature, Instruction,
        Operation, Ownership, ResultDef, SsaLimits, SsaType, Terminator, ValueId, VerificationCode,
        VerificationError, verify,
    };
    use anvl_type::PrimitiveType;
    let compiled = compile_source(
        b"module main; fn main() -> bool !{} { true }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    for fault in 0..3 {
        let ty = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Text));
        let instructions = if fault == 1 {
            vec![Instruction::new(
                [],
                Operation::Drop {
                    value: ValueId::new(0),
                },
                None,
                None,
            )]
        } else {
            vec![]
        };
        let target_instructions = if fault == 2 {
            vec![Instruction::new(
                [],
                Operation::Drop {
                    value: ValueId::new(1),
                },
                None,
                None,
            )]
        } else {
            vec![]
        };
        let raw = Function::new(
            compiled.program.entry().clone(),
            FunctionSignature::new([ty.clone()], ty.clone()),
            [],
        )
        .blocks([
            Block::new(
                BlockId::new(0),
                [ResultDef::new(
                    ValueId::new(0),
                    ty.clone(),
                    Ownership::Affine,
                )],
                instructions,
                Terminator::Jump(Edge::new(
                    EdgeId::new(0),
                    BlockId::new(1),
                    [EdgeArgument::Value(ValueId::new(0))],
                )),
            ),
            Block::new(
                BlockId::new(1),
                [ResultDef::new(ValueId::new(1), ty, Ownership::Affine)],
                target_instructions,
                Terminator::Return(ValueId::new(if fault == 2 { 0 } else { 1 })),
            ),
        ]);
        let outcome = verify(
            raw,
            SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 100).unwrap(),
        )
        .map(|_| ());
        if fault != 0 {
            assert!(
                matches!(
                    outcome,
                    Err(VerificationError::Invalid(VerificationCode::Ownership))
                ),
                "fault {fault}: {outcome:?}"
            );
        } else {
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    }
}

#[test]
fn returning_a_dropped_affine_value_is_rejected() {
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Instruction, Operation, Ownership, ResultDef,
        SsaLimits, SsaType, Terminator, ValueId, VerificationCode, VerificationError, verify,
    };
    use anvl_type::PrimitiveType;
    let compiled = compile_source(
        b"module main; fn main() -> bool !{} { true }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let ty = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Text));
    let raw = Function::new(
        compiled.program.entry().clone(),
        FunctionSignature::new([ty.clone()], ty.clone()),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [ResultDef::new(ValueId::new(0), ty, Ownership::Affine)],
        [Instruction::new(
            [],
            Operation::Drop {
                value: ValueId::new(0),
            },
            None,
            None,
        )],
        Terminator::Return(ValueId::new(0)),
    )]);
    let outcome = verify(
        raw,
        SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 100).unwrap(),
    )
    .map(|_| ());
    assert!(
        matches!(
            outcome,
            Err(VerificationError::Invalid(VerificationCode::Ownership))
        ),
        "{outcome:?}"
    );
}

#[test]
fn returning_an_affine_result_cannot_duplicate_its_inout_value() {
    use anvl_runtime::ParameterMode;
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Ownership, ResultDef, SsaLimits, SsaType,
        Terminator, ValueId, VerificationCode, VerificationError, verify,
    };
    use anvl_type::PrimitiveType;
    let compiled = compile_source(
        b"module main; fn main() -> bool !{} { true }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    for (primitive, ownership) in [
        (PrimitiveType::Bool, Ownership::Copy),
        (PrimitiveType::Text, Ownership::Affine),
    ] {
        let ty = SsaType::Language(CanonicalType::Primitive(primitive));
        let raw = Function::new(
            compiled.program.entry().clone(),
            FunctionSignature::new([ty.clone()], ty.clone())
                .with_parameter_metadata([ParameterMode::Inout], [ownership]),
            [],
        )
        .blocks([Block::new(
            BlockId::new(0),
            [ResultDef::new(ValueId::new(0), ty, ownership)],
            [],
            Terminator::ReturnWithInout {
                result: ValueId::new(0),
                inout: Box::new([ValueId::new(0)]),
            },
        )]);
        let outcome = verify(
            raw,
            SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 100).unwrap(),
        )
        .map(|_| ());
        if ownership == Ownership::Copy {
            assert!(outcome.is_ok(), "{outcome:?}");
        } else {
            assert!(
                matches!(
                    outcome,
                    Err(VerificationError::Invalid(VerificationCode::Ownership))
                ),
                "{outcome:?}"
            );
        }
    }
}

#[test]
fn affine_checked_outcomes_reject_duplicate_and_wrong_branch_transfers() {
    use anvl_ssa::{
        Block, Edge, EdgeArgument, SsaLimits, Terminator, VerificationCode, VerificationError,
        verify,
    };
    let source = "module main; fn other(inout first: bool, inout second: bool) -> text !{panic} { first = true; second = true; \"hello\" } fn main() -> text !{panic} { var first = false; var second = false; other(inout first, inout second) }";
    let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
    let function = compiled.program.functions().iter().find(|function| function.function().blocks_ref().iter().any(|block| matches!(block.terminator(), Terminator::CheckedSwitch { success, .. } if success.arguments().len() >= 3))).unwrap();
    for fault in 0..5 {
        let mut changed = false;
        let blocks = function
            .function()
            .blocks_ref()
            .iter()
            .map(|block| {
                let mut terminator = block.terminator().clone();
                if let Terminator::CheckedSwitch { success, panic, .. } = &mut terminator {
                    let success = if matches!(fault, 2 | 4) {
                        panic
                    } else {
                        success
                    };
                    let mut arguments = success.arguments().to_vec();
                    if arguments.len() >= 3 {
                        if fault == 0 {
                            arguments[2] = arguments[1].clone();
                        } else if fault >= 3 {
                            let original = block
                                .instructions()
                                .iter()
                                .find_map(|instruction| match instruction.operation() {
                                    anvl_ssa::Operation::Checked { arguments, .. } => {
                                        arguments.first().copied()
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            arguments[1] = EdgeArgument::Value(original);
                        } else {
                            arguments[1] = match arguments[1] {
                                EdgeArgument::CheckedSuccessAt { outcome, index } => {
                                    EdgeArgument::CheckedPanicAt { outcome, index }
                                }
                                EdgeArgument::CheckedPanicAt { outcome, index } => {
                                    EdgeArgument::CheckedSuccessAt { outcome, index }
                                }
                                _ => panic!("expected checked inout projection"),
                            };
                        }
                        *success = Edge::new(success.id(), success.target(), arguments);
                        changed = true;
                    }
                }
                Block::new(
                    block.id(),
                    block.parameters().iter().cloned(),
                    block.instructions().iter().cloned(),
                    terminator,
                )
            })
            .collect::<Vec<_>>();
        assert!(changed);
        let outcome = verify(
            function.function().clone().blocks(blocks),
            SsaLimits::new(1000, 1000, 1000, 1000, 1000, 1000, 1000, 100000, 1000, 1000).unwrap(),
        )
        .map(|_| ());
        assert!(
            matches!(outcome,
                Err(VerificationError::Invalid(code)) if code == if fault == 0 { VerificationCode::Ownership } else { VerificationCode::CheckedControl }
            ),
            "fault {fault}: {outcome:?}"
        );
    }
}

#[test]
fn source_text_control_flow_runs_through_checked_linking_and_input() {
    use anvl_runtime::{Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue};
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (source, panics) in [
            ("module main; fn main() -> text !{} { \"hello\" }", false),
            (
                "module main; fn main() -> text !{} { if true { \"hello\" } else { \"bye\" } }",
                false,
            ),
            (
                "module main; fn other() -> text !{} { \"hello\" } fn main() -> text !{} { other() }",
                false,
            ),
            (
                "module main; fn other(divisor: u8) -> text !{panic} { let result = 1_u8 / divisor; \"hello\" } fn main() -> text !{panic} { other(1_u8) }",
                false,
            ),
            (
                "module main; fn other(inout flag: bool) -> text !{panic} { flag = true; \"hello\" } fn main() -> text !{panic} { var flag = false; other(inout flag) }",
                false,
            ),
            (
                "module main; fn other(divisor: u8) -> text !{panic} { let result = 1_u8 / divisor; \"hello\" } fn main() -> text !{panic} { other(0_u8) }",
                true,
            ),
        ] {
            let compiled = compile_source(source.as_bytes(), target)
                .unwrap_or_else(|error| panic!("{source}: {error:?}"));
            let context = compiled.program.nominal_context().unwrap();
            let fuel = || AdmissionBudget::new(AdmissionLimits::new(10000, 1000, 100).unwrap());
            let program = anvl_ssa::link_program_with_admission(
                compiled.program.entry().clone(),
                target,
                None,
                compiled.program.functions().iter().cloned(),
                context.clone(),
                &mut fuel(),
            )
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
            let input = MachineInput::from_typed(
                vec![],
                [],
                [],
                MachineLimits::generous(),
                context,
                program.entry(),
                target,
                &mut fuel(),
            )
            .unwrap();
            let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
                .unwrap()
                .run()
                .semantic_observation();
            let ssa = anvl_ssa::SsaInterpreter::new_with_admitted_input(&program, input)
                .unwrap()
                .run();
            assert_eq!(direct, ssa, "{source}");
            assert!(direct.complete());
            if panics {
                assert!(matches!(direct.outcome(), Some(Outcome::Panic(_))));
            } else {
                assert_eq!(
                    direct.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Text("hello".into())))
                );
            }
        }
    }
}

#[test]
fn checked_array_reads_require_exact_element_and_usize_index_types() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, CheckedOperation, Edge, EdgeArgument, EdgeId, Function, FunctionSignature,
        Instruction, Operation, Ownership, ResultDef, SsaLimits, SsaType, Terminator, ValueId,
        verify,
    };
    use anvl_type::{Effect, PrimitiveType};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; struct Item<T> { field: T, } fn main() -> bool !{} { true }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let symbol = compiled
            .semantic
            .nodes()
            .iter()
            .find_map(|node| match node.ty() {
                CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
                _ => None,
            })
            .unwrap();
        for length in [0, 2] {
            for fault in [0, 1, 2, 3, 4] {
                let element = CanonicalType::Nominal {
                    symbol: symbol.clone(),
                    arguments: Box::new([if fault == 3 {
                        CanonicalType::Nominal {
                            symbol: "unknown".into(),
                            arguments: Box::new([]),
                        }
                    } else {
                        CanonicalType::Primitive(PrimitiveType::Bool)
                    }]),
                };
                let base = SsaType::Language(if fault == 1 {
                    CanonicalType::Tuple(Box::new([element.clone()]))
                } else {
                    CanonicalType::Array {
                        element: Box::new(element.clone()),
                        length,
                    }
                });
                let index = SsaType::Language(CanonicalType::Primitive(if fault == 2 {
                    PrimitiveType::U8
                } else {
                    PrimitiveType::Usize
                }));
                let result = SsaType::Language(if fault == 0 {
                    CanonicalType::Primitive(PrimitiveType::Bool)
                } else {
                    element
                });
                let raw = Function::new(
                    compiled.program.entry().clone(),
                    FunctionSignature::new([base.clone(), index.clone()], result.clone()),
                    [Effect::Panic],
                )
                .blocks([
                    Block::new(
                        BlockId::new(0),
                        [
                            ResultDef::new(ValueId::new(0), base, Ownership::Copy),
                            ResultDef::new(ValueId::new(1), index, Ownership::Copy),
                        ],
                        [Instruction::new(
                            [ResultDef::new(
                                ValueId::new(2),
                                SsaType::Checked(Box::new(result.clone())),
                                Ownership::Copy,
                            )],
                            Operation::Checked {
                                operation: CheckedOperation::Bounds,
                                arguments: Box::new([ValueId::new(0), ValueId::new(1)]),
                                argument_modes: Box::new([]),
                                access_tokens: Box::new([]),
                                result_type: result.clone(),
                                result_ownership: Ownership::Copy,
                            },
                            Some(anvl_runtime::NodeSubject::new(
                                compiled.program.entry().clone(),
                                0,
                            )),
                            None,
                        )],
                        Terminator::CheckedSwitch {
                            outcome: ValueId::new(2),
                            success: Edge::new(
                                EdgeId::new(0),
                                BlockId::new(1),
                                [EdgeArgument::CheckedSuccess(ValueId::new(2))],
                            ),
                            panic: Edge::new(
                                EdgeId::new(1),
                                BlockId::new(2),
                                [EdgeArgument::CheckedPanic(ValueId::new(2))],
                            ),
                        },
                    ),
                    Block::new(
                        BlockId::new(1),
                        [ResultDef::new(ValueId::new(3), result, Ownership::Copy)],
                        [],
                        Terminator::Return(ValueId::new(3)),
                    ),
                    Block::new(
                        BlockId::new(2),
                        [ResultDef::new(
                            ValueId::new(4),
                            SsaType::PanicInfo,
                            Ownership::Copy,
                        )],
                        [],
                        Terminator::Panic(ValueId::new(4)),
                    ),
                ]);
                let verified = verify(
                    raw,
                    SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
                )
                .unwrap();
                assert_eq!(
                    verified.admit_operations(
                        &context,
                        target,
                        &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap())
                    ),
                    if fault == 4 {
                        Ok(())
                    } else {
                        Err(AdmissionError::TypeMismatch)
                    },
                    "{target:?} length {length} fault {fault}"
                );
                if fault == 4 {
                    // Thirteen index/walk visits, three base type visits,
                    // two index comparison visits and four element comparisons.
                    for (limits, expected) in [
                        (AdmissionLimits::new(22, 100, 3).unwrap(), Ok(())),
                        (
                            AdmissionLimits::new(21, 100, 3).unwrap(),
                            Err(AdmissionError::Limit(AdmissionLimit::Nodes)),
                        ),
                        (
                            AdmissionLimits::new(1000, 100, 2).unwrap(),
                            Err(AdmissionError::Limit(AdmissionLimit::Depth)),
                        ),
                    ] {
                        assert_eq!(
                            verified.admit_operations(
                                &context,
                                target,
                                &mut AdmissionBudget::new(limits)
                            ),
                            expected
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn source_array_read_and_update_run_through_explicit_checked_admission() {
    use anvl_runtime::{
        IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
        ValidatedValue,
    };
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};
    use anvl_type::PrimitiveType;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; fn main(index: usize) -> bool !{panic} { var values = [false, false]; values[index] = true; values[index] }",target).unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let fuel = || AdmissionBudget::new(AdmissionLimits::new(10000, 1000, 100).unwrap());
        let program = anvl_ssa::link_program_with_admission(
            compiled.program.entry().clone(),
            target,
            None,
            compiled.program.functions().iter().cloned(),
            context.clone(),
            &mut fuel(),
        )
        .unwrap();
        for index in [0, 1, 2] {
            let value = RuntimeValue::Unsigned {
                width: if target == TargetPointerWidth::W32 {
                    IntegerWidth::Pointer32
                } else {
                    IntegerWidth::Pointer64
                },
                value: index,
            };
            let typed = ValidatedValue::from_untyped(
                value,
                CanonicalType::Primitive(PrimitiveType::Usize),
                context.clone(),
                target,
                &mut fuel(),
            )
            .unwrap();
            let input = MachineInput::from_typed(
                vec![typed],
                [],
                [],
                MachineLimits::generous(),
                context.clone(),
                program.entry(),
                target,
                &mut fuel(),
            )
            .unwrap();
            let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
                .unwrap()
                .run()
                .semantic_observation();
            let ssa = anvl_ssa::SsaInterpreter::new_with_admitted_input(&program, input)
                .unwrap()
                .run();
            assert_eq!(direct, ssa);
            assert!(direct.complete());
            if index < 2 {
                assert_eq!(
                    direct.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Bool(true)))
                );
            } else {
                assert!(matches!(direct.outcome(), Some(Outcome::Panic(_))));
            }
        }
    }
}

#[test]
fn usize_constant_admission_requires_the_checked_target_width() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Constant, Function, FunctionSignature, Instruction, Operation, Ownership,
        ResultDef, SsaLimits, Terminator, ValueId, verify,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source(b"module main; fn main() -> usize !{} { 0_usize }", target).unwrap();
        for width in [32, 64] {
            let constant = Constant::Usize { width, value: 1 };
            let ty = constant.ssa_type();
            let raw = Function::new(
                compiled.program.entry().clone(),
                FunctionSignature::new([], ty.clone()),
                [],
            )
            .blocks([Block::new(
                BlockId::new(0),
                [],
                [Instruction::new(
                    [ResultDef::new(ValueId::new(0), ty, Ownership::Copy)],
                    Operation::Constant(constant),
                    None,
                    None,
                )],
                Terminator::Return(ValueId::new(0)),
            )]);
            let verified = verify(
                raw,
                SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
            )
            .unwrap();
            assert_eq!(
                verified.admit_operations(
                    &compiled.semantic.nominal_context().unwrap(),
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(100, 100, 20).unwrap())
                ),
                if width == u16::from(target.bits()) {
                    Ok(())
                } else {
                    Err(AdmissionError::TypeMismatch)
                },
                "{target:?} W{width}"
            );
        }
    }
}

#[test]
fn pattern_trees_validate_aggregates_generics_literals_and_shared_limits() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Instruction, Operation, Ownership,
        PatternShape, PatternValue, PureOperation, ResultDef, SsaLimits, SsaType, Terminator,
        ValueId, verify,
    };
    use anvl_type::PrimitiveType;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; struct Pair<T> { first: T, second: bool, } fn main() -> bool !{} { true }", target).unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let symbol = compiled
            .semantic
            .nodes()
            .iter()
            .find_map(|node| match node.ty() {
                CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
                _ => None,
            })
            .unwrap();
        let definition = compiled.semantic.subject(&symbol).unwrap().clone();
        let boolean = CanonicalType::Primitive(PrimitiveType::Bool);
        let pair = CanonicalType::Nominal {
            symbol,
            arguments: Box::new([boolean.clone()]),
        };
        let record = |fields: Vec<(u32, PatternShape)>| PatternShape::Record {
            definition: definition.clone(),
            fields: fields.into_boxed_slice(),
        };
        let literal = PatternShape::Literal(PatternValue::Bool(true));
        let usize_literal =
            |width, value| PatternShape::Literal(PatternValue::Usize { width, value });
        let (target_width, target_max) = match target {
            TargetPointerWidth::W32 => (32, 4_294_967_295),
            TargetPointerWidth::W64 => (64, 18_446_744_073_709_551_615),
        };
        let tuple = CanonicalType::Tuple(Box::new([boolean.clone(), pair.clone()]));
        let admit = |ty: CanonicalType, pattern: PatternShape, limits: AdmissionLimits| {
            let parameter = SsaType::Language(ty);
            let result = SsaType::Language(boolean.clone());
            let raw = Function::new(
                compiled.program.entry().clone(),
                FunctionSignature::new([parameter.clone()], result.clone()),
                [],
            )
            .blocks([Block::new(
                BlockId::new(0),
                [ResultDef::new(ValueId::new(0), parameter, Ownership::Copy)],
                [Instruction::new(
                    [ResultDef::new(
                        ValueId::new(1),
                        result.clone(),
                        Ownership::Copy,
                    )],
                    Operation::Pure {
                        operation: PureOperation::PatternTest { pattern },
                        arguments: Box::new([ValueId::new(0)]),
                        result_type: result,
                    },
                    None,
                    None,
                )],
                Terminator::Return(ValueId::new(1)),
            )]);
            verify(
                raw,
                SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 100).unwrap(),
            )
            .unwrap()
            .admit_operations(&context, target, &mut AdmissionBudget::new(limits))
        };
        let cases = vec![
            (
                pair.clone(),
                record(vec![(1, literal.clone()), (0, literal.clone())]),
                true,
            ),
            (pair.clone(), record(vec![(1, literal.clone())]), true),
            (pair.clone(), record(vec![]), true),
            (
                pair.clone(),
                record(vec![
                    (0, literal.clone()),
                    (1, literal.clone()),
                    (0, literal.clone()),
                ]),
                false,
            ),
            (
                pair.clone(),
                record(vec![(u32::MAX, PatternShape::Wildcard)]),
                false,
            ),
            (
                pair.clone(),
                record(vec![(0, PatternShape::Literal(PatternValue::Unit))]),
                false,
            ),
            (
                pair.clone(),
                PatternShape::Record {
                    definition: compiled.program.entry().clone(),
                    fields: Box::new([]),
                },
                false,
            ),
            (
                pair.clone(),
                PatternShape::Literal(PatternValue::Record {
                    definition: definition.clone(),
                    fields: Box::new([PatternValue::Bool(true), PatternValue::Bool(false)]),
                }),
                true,
            ),
            (
                pair.clone(),
                PatternShape::Literal(PatternValue::Record {
                    definition: definition.clone(),
                    fields: Box::new([PatternValue::Bool(true)]),
                }),
                false,
            ),
            (
                tuple.clone(),
                PatternShape::Tuple(Box::new([
                    literal.clone(),
                    record(vec![(0, literal.clone())]),
                ])),
                true,
            ),
            (
                tuple.clone(),
                PatternShape::Tuple(Box::new([literal.clone()])),
                false,
            ),
            (
                CanonicalType::Tuple(Box::new([boolean.clone()])),
                PatternShape::Literal(PatternValue::Tuple(Box::new([PatternValue::Bool(true)]))),
                true,
            ),
            (
                CanonicalType::Array {
                    element: Box::new(boolean.clone()),
                    length: 2,
                },
                PatternShape::Literal(PatternValue::Array(Box::new([
                    PatternValue::Bool(true),
                    PatternValue::Bool(false),
                ]))),
                true,
            ),
            (
                CanonicalType::Array {
                    element: Box::new(boolean.clone()),
                    length: 2,
                },
                PatternShape::Literal(PatternValue::Array(Box::new([
                    PatternValue::Bool(true),
                    PatternValue::Unit,
                ]))),
                false,
            ),
            (
                CanonicalType::Array {
                    element: Box::new(boolean.clone()),
                    length: 0,
                },
                PatternShape::Literal(PatternValue::Array(Box::new([]))),
                true,
            ),
            (
                CanonicalType::Array {
                    element: Box::new(CanonicalType::Nominal {
                        symbol: "unknown".into(),
                        arguments: Box::new([]),
                    }),
                    length: 0,
                },
                PatternShape::Literal(PatternValue::Array(Box::new([]))),
                false,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::U8),
                PatternShape::Literal(PatternValue::Unsigned {
                    width: 8,
                    value: 255,
                }),
                true,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::U8),
                PatternShape::Literal(PatternValue::Unsigned {
                    width: 8,
                    value: 256,
                }),
                false,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::U128),
                PatternShape::Literal(PatternValue::Unsigned { width: 7, value: 1 }),
                false,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::I8),
                PatternShape::Literal(PatternValue::Signed {
                    width: 8,
                    value: -128,
                }),
                true,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::I8),
                PatternShape::Literal(PatternValue::Signed {
                    width: 8,
                    value: -129,
                }),
                false,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::Usize),
                PatternShape::Literal(PatternValue::Unsigned {
                    width: u16::from(target.bits()),
                    value: 1,
                }),
                false,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::Usize),
                usize_literal(target_width, target_max),
                true,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::Usize),
                usize_literal(target_width, target_max + 1),
                false,
            ),
            // The other target's width.
            (
                CanonicalType::Primitive(PrimitiveType::Usize),
                usize_literal(96 - target_width, 1),
                false,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::U32),
                usize_literal(32, 1),
                false,
            ),
            (
                CanonicalType::Primitive(PrimitiveType::U64),
                usize_literal(64, 1),
                false,
            ),
        ];
        for (index, (ty, pattern, valid)) in cases.into_iter().enumerate() {
            assert_eq!(
                admit(ty, pattern, AdmissionLimits::new(10000, 1000, 100).unwrap()),
                if valid {
                    Ok(())
                } else {
                    Err(AdmissionError::TypeMismatch)
                },
                "{target:?} case {index}"
            );
        }
        // The nested generic field reaches depth three; no per-child budget reset.
        let nested = PatternShape::Tuple(Box::new([
            literal.clone(),
            record(vec![(0, literal.clone())]),
        ]));
        assert_eq!(
            admit(
                tuple.clone(),
                nested.clone(),
                AdmissionLimits::new(1000, 100, 2).unwrap()
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Depth))
        );
        assert_eq!(
            admit(
                tuple.clone(),
                nested.clone(),
                AdmissionLimits::new(1000, 1, 20).unwrap()
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Instantiations))
        );
        assert_eq!(
            admit(tuple, nested, AdmissionLimits::new(1000, 100, 3).unwrap()),
            Ok(())
        );
    }
}

#[test]
fn standalone_variant_tests_require_checked_metadata_even_without_projection() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Instruction, Operation, Ownership,
        PatternShape, PatternValue, PureOperation, ResultDef, SsaLimits, SsaType, Terminator,
        ValueId, verify,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; struct Holder { value: Option<bool>, } fn main() -> bool !{} { true }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let option = anvl_spec::PRELUDE_NOMINAL_TYPES
            .iter()
            .find(|entry| entry.name == "Option")
            .unwrap();
        let some = option
            .variants
            .iter()
            .position(|variant| variant.name == "Some")
            .unwrap() as u32;
        let none = option
            .variants
            .iter()
            .position(|variant| variant.name == "None")
            .unwrap() as u32;
        for fault in [6, 8, 1, 2, 3, 4, 0, 5, 7] {
            let boolean =
                SsaType::Language(CanonicalType::Primitive(anvl_type::PrimitiveType::Bool));
            let parameter = SsaType::Language(CanonicalType::Nominal {
                symbol: option.symbol.into(),
                arguments: Box::new([CanonicalType::Primitive(anvl_type::PrimitiveType::Bool)]),
            });
            let raw = Function::new(
                compiled.program.entry().clone(),
                FunctionSignature::new([parameter.clone()], boolean.clone()),
                [],
            )
            .blocks([Block::new(
                BlockId::new(0),
                [ResultDef::new(ValueId::new(0), parameter, Ownership::Copy)],
                [Instruction::new(
                    [ResultDef::new(
                        ValueId::new(1),
                        boolean.clone(),
                        Ownership::Copy,
                    )],
                    Operation::Pure {
                        operation: PureOperation::PatternTest {
                            pattern: PatternShape::Variant {
                                definition: if fault == 1 {
                                    compiled.program.entry().clone()
                                } else {
                                    compiled.semantic.subject(option.symbol).unwrap().clone()
                                },
                                variant_ordinal: if fault == 2 {
                                    u32::MAX
                                } else if fault == 4 || fault == 5 {
                                    none
                                } else {
                                    some
                                },
                                payload: if fault == 3 || fault == 5 {
                                    None
                                } else if fault == 6 {
                                    Some(Box::new(PatternShape::Tuple(Box::new([]))))
                                } else if fault == 7 {
                                    Some(Box::new(PatternShape::Literal(PatternValue::Bool(true))))
                                } else if fault == 8 {
                                    Some(Box::new(PatternShape::Literal(PatternValue::Unsigned {
                                        width: 8,
                                        value: 1,
                                    })))
                                } else {
                                    Some(Box::new(PatternShape::Wildcard))
                                },
                            },
                        },
                        arguments: Box::new([ValueId::new(0)]),
                        result_type: boolean,
                    },
                    None,
                    None,
                )],
                Terminator::Return(ValueId::new(1)),
            )]);
            let verified = verify(
                raw,
                SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
            )
            .unwrap();
            assert_eq!(
                verified.admit_operations(
                    &context,
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap())
                ),
                if fault == 0 || fault == 5 || fault == 7 {
                    Ok(())
                } else {
                    Err(AdmissionError::TypeMismatch)
                },
                "{target:?} fault {fault}"
            );
            if fault == 0 || fault == 5 {
                // Six index/walk visits, two closed-type visits, one pattern head;
                // unary payload adds two substitution visits and one pattern visit.
                let required = if fault == 0 { 12 } else { 9 };
                for (nodes, expected) in [
                    (required, Ok(())),
                    (
                        required - 1,
                        Err(AdmissionError::Limit(AdmissionLimit::Nodes)),
                    ),
                ] {
                    assert_eq!(
                        verified.admit_operations(
                            &context,
                            target,
                            &mut AdmissionBudget::new(
                                AdmissionLimits::new(nodes, 100, 20).unwrap()
                            )
                        ),
                        expected
                    );
                }
            }
        }
    }
}

#[test]
fn variant_payload_projection_requires_the_matching_true_edge() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Constant, Edge, EdgeId, Function, FunctionSignature, Instruction,
        Operation, Ownership, PatternShape, PatternStep, PureOperation, ResultDef, SsaLimits,
        SsaType, Terminator, ValueId, verify,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; struct Holder { value: Option<bool>, } fn main() -> bool !{} { true }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let option = anvl_spec::PRELUDE_NOMINAL_TYPES
            .iter()
            .find(|entry| entry.name == "Option")
            .unwrap();
        let some = option
            .variants
            .iter()
            .position(|variant| variant.name == "Some")
            .unwrap() as u32;
        let boolean = SsaType::Language(CanonicalType::Primitive(anvl_type::PrimitiveType::Bool));
        let optional = SsaType::Language(CanonicalType::Nominal {
            symbol: option.symbol.into(),
            arguments: Box::new([CanonicalType::Primitive(anvl_type::PrimitiveType::Bool)]),
        });
        for fault in [0, 2, 3, 4, 5, 6, 1] {
            let test = if fault == 0 {
                Operation::Constant(Constant::Bool(true))
            } else {
                Operation::Pure {
                    operation: PureOperation::PatternTest {
                        pattern: PatternShape::Variant {
                            definition: if fault == 4 {
                                compiled.program.entry().clone()
                            } else {
                                compiled.semantic.subject(option.symbol).unwrap().clone()
                            },
                            variant_ordinal: if fault == 5 {
                                u32::MAX
                            } else if fault == 6 {
                                option
                                    .variants
                                    .iter()
                                    .position(|variant| variant.name == "None")
                                    .unwrap() as u32
                            } else {
                                some
                            },
                            payload: Some(Box::new(PatternShape::Wildcard)),
                        },
                    },
                    arguments: Box::new([ValueId::new(0)]),
                    result_type: boolean.clone(),
                }
            };
            let raw = Function::new(
                compiled.program.entry().clone(),
                FunctionSignature::new([optional.clone()], boolean.clone()),
                [],
            )
            .blocks([
                Block::new(
                    BlockId::new(0),
                    [ResultDef::new(
                        ValueId::new(0),
                        optional.clone(),
                        Ownership::Copy,
                    )],
                    [Instruction::new(
                        [ResultDef::new(
                            ValueId::new(1),
                            boolean.clone(),
                            Ownership::Copy,
                        )],
                        test,
                        None,
                        None,
                    )],
                    Terminator::Branch {
                        condition: ValueId::new(1),
                        then_edge: Edge::new(
                            EdgeId::new(0),
                            BlockId::new(if fault == 2 { 2 } else { 1 }),
                            [],
                        ),
                        else_edge: Edge::new(
                            EdgeId::new(1),
                            BlockId::new(if fault == 2 { 1 } else { 2 }),
                            [],
                        ),
                    },
                ),
                Block::new(
                    BlockId::new(1),
                    [],
                    [Instruction::new(
                        [ResultDef::new(
                            ValueId::new(2),
                            boolean.clone(),
                            Ownership::Copy,
                        )],
                        Operation::Pure {
                            operation: PureOperation::PatternProject {
                                path: Box::new([PatternStep::VariantPayload]),
                            },
                            arguments: Box::new([ValueId::new(0)]),
                            result_type: boolean.clone(),
                        },
                        None,
                        None,
                    )],
                    Terminator::Return(ValueId::new(2)),
                ),
                Block::new(
                    BlockId::new(2),
                    [],
                    [Instruction::new(
                        [ResultDef::new(
                            ValueId::new(3),
                            boolean.clone(),
                            Ownership::Copy,
                        )],
                        Operation::Constant(Constant::Bool(false)),
                        None,
                        None,
                    )],
                    if fault == 3 {
                        Terminator::Jump(Edge::new(EdgeId::new(2), BlockId::new(1), []))
                    } else {
                        Terminator::Return(ValueId::new(3))
                    },
                ),
            ]);
            let verified = verify(
                raw,
                SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
            )
            .unwrap();
            assert_eq!(
                verified.admit_operations(
                    &context,
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap())
                ),
                if fault == 1 {
                    Ok(())
                } else {
                    Err(AdmissionError::TypeMismatch)
                },
                "{target:?} fault {fault}"
            );
            if fault == 1 {
                // Sixteen indexing/traversal visits, two base-type visits, three
                // guard-search visits, four reachability visits, two substitution
                // visits and two comparison visits, plus three variant-test
                // head visits (two closed-type nodes and the nominal pattern),
                // and three unary payload substitution/pattern visits.
                let admit = |nodes| {
                    verified.admit_operations(
                        &context,
                        target,
                        &mut AdmissionBudget::new(AdmissionLimits::new(nodes, 100, 20).unwrap()),
                    )
                };
                // General paths also charge the path step and selected guard node.
                assert_eq!(admit(37), Ok(()));
                assert_eq!(admit(36), Err(AdmissionError::Limit(AdmissionLimit::Nodes)));
            }
        }
    }
}

#[test]
fn aggregate_operation_admission_checks_closed_nominals_and_repeated_type_visits() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Instruction, Operation, Ownership,
        PureOperation, ResultDef, SsaLimits, SsaType, Terminator, ValueId, verify,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; struct Marker { flag: bool, } fn main() -> bool !{} { true }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let symbol = compiled
            .semantic
            .nodes()
            .iter()
            .find_map(|node| match node.ty() {
                CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
                _ => None,
            })
            .unwrap();
        for operation in [PureOperation::Array, PureOperation::Tuple] {
            for count in [0_usize, 2] {
                for unknown in [true, false] {
                    let element = CanonicalType::Nominal {
                        symbol: if unknown {
                            "unknown".into()
                        } else {
                            symbol.clone()
                        },
                        arguments: Box::new([]),
                    };
                    let result_type = SsaType::Language(if operation == PureOperation::Array {
                        CanonicalType::Array {
                            element: Box::new(element.clone()),
                            length: count as u64,
                        }
                    } else {
                        CanonicalType::Tuple(vec![element.clone(); count].into_boxed_slice())
                    });
                    let parameter = SsaType::Language(element);
                    let raw = Function::new(
                        compiled.program.entry().clone(),
                        FunctionSignature::new([parameter.clone()], parameter.clone()),
                        [],
                    )
                    .blocks([Block::new(
                        BlockId::new(0),
                        [ResultDef::new(ValueId::new(0), parameter, Ownership::Copy)],
                        [Instruction::new(
                            [ResultDef::new(
                                ValueId::new(1),
                                result_type.clone(),
                                Ownership::Copy,
                            )],
                            Operation::Pure {
                                operation: operation.clone(),
                                arguments: vec![ValueId::new(0); count].into_boxed_slice(),
                                result_type,
                            },
                            None,
                            None,
                        )],
                        Terminator::Return(ValueId::new(0)),
                    )]);
                    let verified = verify(
                        raw,
                        SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
                    )
                    .unwrap();
                    let admit = |nodes| {
                        verified.admit_operations(
                            &context,
                            target,
                            &mut AdmissionBudget::new(
                                AdmissionLimits::new(nodes, 100, 20).unwrap(),
                            ),
                        )
                    };
                    // Empty tuple contains no nominal: the unused parameter is
                    // the separate internal/signature pass's responsibility.
                    if unknown && (count != 0 || operation == PureOperation::Array) {
                        assert_eq!(admit(1000), Err(AdmissionError::TypeMismatch));
                    } else {
                        let nodes = if operation == PureOperation::Array {
                            8 + 2 * count
                        } else {
                            7 + 3 * count
                        };
                        assert_eq!(admit(nodes), Ok(()));
                        assert_eq!(
                            admit(nodes - 1),
                            Err(AdmissionError::Limit(AdmissionLimit::Nodes))
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn checked_signature_admission_rejects_forged_parameter_ownership() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Ownership, ResultDef, SsaLimits, SsaType,
        Terminator, ValueId, VerificationCode, VerificationError, verify,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; fn main(flag: bool) -> bool !{} { flag }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let ty = SsaType::Language(CanonicalType::Primitive(anvl_type::PrimitiveType::Bool));
        for (ownership, explicit) in [Ownership::Affine, Ownership::Copy]
            .into_iter()
            .flat_map(|ownership| [true, false].map(|explicit| (ownership, explicit)))
        {
            let signature = FunctionSignature::new([ty.clone()], ty.clone());
            let signature = if explicit {
                signature.with_parameter_metadata([anvl_runtime::ParameterMode::Read], [ownership])
            } else {
                signature
            };
            let raw = Function::new(compiled.program.entry().clone(), signature, []).blocks([
                Block::new(
                    BlockId::new(0),
                    [ResultDef::new(ValueId::new(0), ty.clone(), ownership)],
                    [],
                    Terminator::Return(ValueId::new(0)),
                ),
            ]);
            let verified = verify(
                raw,
                SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
            );
            if explicit && ownership == Ownership::Affine {
                // The caller would still own this value, so the verifier
                // already refuses to return it.
                let access = VerificationError::Invalid(VerificationCode::Access);
                assert_eq!(verified.unwrap_err(), access);
                continue;
            }
            let verified = verified.unwrap();
            assert_eq!(
                verified.admit_signature(
                    &context,
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(100, 100, 20).unwrap())
                ),
                if ownership == Ownership::Copy {
                    Ok(())
                } else {
                    Err(AdmissionError::TypeMismatch)
                }
            );
        }
    }
}

#[test]
fn typed_machine_input_validates_aggregate_arguments_across_execution() {
    use anvl_runtime::{
        Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, TypedInputError,
        ValidatedValue,
    };
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_type::PrimitiveType;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut compiled = compile_source(b"module main; fn main(first: [bool; 1], second: [bool; 1]) -> bool !{panic} { first[0_usize] && second[0_usize] }", target).unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let fuel = || AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap());
        compiled.program = compiled.program.admit(&mut fuel()).unwrap();
        let value = |element| {
            ValidatedValue::from_untyped(
                RuntimeValue::Array(Box::new([if element == PrimitiveType::Bool {
                    RuntimeValue::Bool(true)
                } else {
                    RuntimeValue::Unsigned {
                        width: anvl_runtime::IntegerWidth::W8,
                        value: 7,
                    }
                }])),
                CanonicalType::Array {
                    element: Box::new(CanonicalType::Primitive(element)),
                    length: 1,
                },
                context.clone(),
                target,
                &mut fuel(),
            )
            .unwrap()
        };
        let input = MachineInput::from_typed(
            vec![value(PrimitiveType::Bool), value(PrimitiveType::Bool)],
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            compiled.program.entry(),
            target,
            &mut fuel(),
        )
        .unwrap();
        let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = anvl_ssa::SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(direct, ssa);
        assert_eq!(
            ssa.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
        // The final aggregate argument must be checked before any transcript.
        // But a later argument's type mismatch must not overtake exhaustion in
        // the FIRST argument's payload. Four type visits then five payload/type
        // visits are required for the first [bool;1]; eight cannot finish it.
        let limited = MachineInput::from_typed(
            vec![value(PrimitiveType::Bool), value(PrimitiveType::U8)],
            std::iter::from_fn(|| -> Option<anvl_runtime::AllocationTranscriptEntry> {
                panic!("allocator polled before first argument limit")
            }),
            [],
            MachineLimits::generous(),
            context.clone(),
            compiled.program.entry(),
            target,
            &mut AdmissionBudget::new(AdmissionLimits::new(8, 100, 20).unwrap()),
        );
        assert!(matches!(
            limited,
            Err(TypedInputError::Admission(AdmissionError::Limit(
                AdmissionLimit::Nodes
            )))
        ));
        let result = MachineInput::from_typed(
            vec![value(PrimitiveType::Bool), value(PrimitiveType::U8)],
            std::iter::from_fn(|| -> Option<anvl_runtime::AllocationTranscriptEntry> {
                panic!("allocator polled before last argument rejection")
            }),
            std::iter::from_fn(|| -> Option<anvl_runtime::HostTranscriptEntry> {
                panic!("host polled before last argument rejection")
            }),
            MachineLimits::generous(),
            context,
            compiled.program.entry(),
            target,
            &mut fuel(),
        );
        assert!(matches!(
            result,
            Err(TypedInputError::Admission(AdmissionError::TypeMismatch))
        ));
    }
}

#[test]
fn typed_machine_input_is_shared_by_both_interpreters_and_rejects_before_transcripts() {
    use anvl_runtime::{
        Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, ValidatedValue,
    };
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_type::PrimitiveType;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = b"module main; fn main(flag: bool) -> bool !{} { flag }";
        let mut compiled = compile_source(source, target).unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let fuel = |nodes| AdmissionBudget::new(AdmissionLimits::new(nodes, 100, 20).unwrap());
        compiled.program = compiled.program.admit(&mut fuel(1000)).unwrap();
        let value = || {
            ValidatedValue::from_untyped(
                RuntimeValue::Bool(true),
                CanonicalType::Primitive(PrimitiveType::Bool),
                context.clone(),
                target,
                &mut fuel(100),
            )
            .unwrap()
        };
        let input = MachineInput::from_typed(
            vec![value()],
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            compiled.program.entry(),
            target,
            &mut fuel(5),
        )
        .unwrap();
        let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa =
            anvl_ssa::SsaInterpreter::new_with_admitted_input(&compiled.program, input.clone())
                .unwrap()
                .run();
        assert_eq!(direct, ssa);
        assert_eq!(
            ssa.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
        let fresh = compile_source(source, target).unwrap();
        assert!(matches!(
            Interpreter::new_with_admitted_input(&fresh.graph, input.clone()),
            Err(AdmissionError::ContextMismatch)
        ));
        assert!(matches!(
            anvl_ssa::SsaInterpreter::new_with_admitted_input(&fresh.program, input),
            Err(AdmissionError::ContextMismatch)
        ));
        let raw = MachineInput::new(
            [RuntimeValue::Bool(true)],
            [],
            [],
            MachineLimits::generous(),
        )
        .unwrap();
        assert!(matches!(
            Interpreter::new_with_admitted_input(&compiled.graph, raw.clone()),
            Err(AdmissionError::ContextMismatch)
        ));
        assert!(matches!(
            anvl_ssa::SsaInterpreter::new_with_admitted_input(&compiled.program, raw),
            Err(AdmissionError::ContextMismatch)
        ));
        // Insufficient admission fuel must reject before either transcript is polled.
        let result = MachineInput::from_typed(
            vec![value()],
            std::iter::from_fn(|| -> Option<anvl_runtime::AllocationTranscriptEntry> {
                panic!("allocator touched before admission")
            }),
            std::iter::from_fn(|| -> Option<anvl_runtime::HostTranscriptEntry> {
                panic!("host touched before admission")
            }),
            MachineLimits::generous(),
            context.clone(),
            compiled.program.entry(),
            target,
            &mut fuel(4),
        );
        assert!(matches!(
            result,
            Err(anvl_runtime::TypedInputError::Admission(
                AdmissionError::Limit(_)
            ))
        ));
        let wrong = ValidatedValue::from_untyped(
            RuntimeValue::Unsigned {
                width: anvl_runtime::IntegerWidth::W8,
                value: 7,
            },
            CanonicalType::Primitive(PrimitiveType::U8),
            context.clone(),
            target,
            &mut fuel(100),
        )
        .unwrap();
        let result = MachineInput::from_typed(
            vec![wrong],
            std::iter::from_fn(|| -> Option<anvl_runtime::AllocationTranscriptEntry> {
                panic!("allocator touched before type rejection")
            }),
            [],
            MachineLimits::generous(),
            context,
            compiled.program.entry(),
            target,
            &mut fuel(100),
        );
        assert!(matches!(
            result,
            Err(anvl_runtime::TypedInputError::Admission(
                AdmissionError::TypeMismatch
            ))
        ));
    }
}

#[test]
fn runtime_allocation_subjects_require_exact_checked_builtins_before_linking() {
    use anvl_runtime::RuntimeNominalSubjects;
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; struct Inventory { value: Result<u8, AllocError>, } fn main() -> bool !{} { true }", target).unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let subject = |name| {
            let symbol = anvl_spec::PRELUDE_NOMINAL_TYPES
                .iter()
                .find(|binding| binding.name == name)
                .unwrap()
                .symbol;
            compiled.semantic.subject(symbol).unwrap().clone()
        };
        let correct = RuntimeNominalSubjects::new(subject("Result"), subject("AllocError"));
        let historical = anvl_semantic::DigestDescriptor::parse(
            correct.result().schema(),
            "definition-v1",
            correct.result().algorithm(),
            correct.result().digest(),
        )
        .unwrap();
        let substituted = anvl_semantic::DigestDescriptor::parse(
            correct.result().schema(),
            correct.result().domain(),
            correct.result().algorithm(),
            &"0".repeat(64),
        )
        .unwrap();
        let fuel = |nodes| AdmissionBudget::new(AdmissionLimits::new(nodes, 1, 1).unwrap());
        assert_eq!(correct.admit(&context, target, &mut fuel(2)), Ok(()));
        assert_eq!(
            correct.admit(&context, target, &mut fuel(1)),
            Err(AdmissionError::Limit(AdmissionLimit::Nodes))
        );
        let other_target = if target == TargetPointerWidth::W32 {
            TargetPointerWidth::W64
        } else {
            TargetPointerWidth::W32
        };
        assert_eq!(
            correct.admit(&context, other_target, &mut fuel(1)),
            Err(AdmissionError::ContextMismatch)
        );
        for wrong in [
            RuntimeNominalSubjects::new(historical, subject("AllocError")),
            RuntimeNominalSubjects::new(substituted, subject("AllocError")),
            RuntimeNominalSubjects::new(subject("AllocError"), subject("Result")),
            RuntimeNominalSubjects::new(compiled.program.entry().clone(), subject("AllocError")),
            RuntimeNominalSubjects::new(subject("Result"), compiled.program.entry().clone()),
        ] {
            assert_eq!(
                wrong.admit(&context, target, &mut fuel(2)),
                Err(AdmissionError::ContextMismatch)
            );
            assert!(matches!(
                anvl_ssa::link_program_with_admission(
                    compiled.program.entry().clone(),
                    target,
                    Some(wrong),
                    compiled.program.functions().iter().cloned(),
                    context.clone(),
                    &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap())
                ),
                Err(anvl_ssa::LoweringError::Admission(
                    AdmissionError::ContextMismatch
                ))
            ));
        }
        // Authentic subjects do not authorize supplying unused runtime metadata.
        assert!(matches!(
            anvl_ssa::link_program_with_admission(
                compiled.program.entry().clone(),
                target,
                Some(correct),
                compiled.program.functions().iter().cloned(),
                context,
                &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap())
            ),
            Err(anvl_ssa::LoweringError::Signature)
        ));
    }
}

#[test]
fn allocation_admission_checks_operation_type_relationships() {
    use anvl_runtime::AllocationOperation;
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Instruction, Operation, Ownership, ResultDef,
        SsaLimits, SsaType, Terminator, ValueId, verify,
    };
    use anvl_type::PrimitiveType;
    let nominal = |name: &str, arguments: Vec<CanonicalType>| CanonicalType::Nominal {
        symbol: anvl_spec::PRELUDE_NOMINAL_TYPES
            .iter()
            .find(|entry| entry.name == name)
            .unwrap()
            .symbol
            .into(),
        arguments: arguments.into_boxed_slice(),
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; struct Inventory { slot: Result<Box<u8>, AllocError>, piece: Option<text>, } fn main(flag: bool) -> bool !{} { flag }", target).unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        for operation in [
            AllocationOperation::Box,
            AllocationOperation::TryBox,
            AllocationOperation::TextClone,
            AllocationOperation::TryTextClone,
            AllocationOperation::TextConcat,
            AllocationOperation::TryTextConcat,
            AllocationOperation::TextFromChar,
            AllocationOperation::TextSlice,
        ] {
            let slice = operation == AllocationOperation::TextSlice;
            let is_box = matches!(
                operation,
                AllocationOperation::Box | AllocationOperation::TryBox
            );
            let count = if matches!(
                operation,
                AllocationOperation::TextConcat | AllocationOperation::TryTextConcat
            ) {
                2
            } else {
                1
            };
            for fault in [1, 2, 3, 4, 0] {
                let input = CanonicalType::Primitive(if is_box {
                    PrimitiveType::U8
                } else if operation == AllocationOperation::TextFromChar {
                    PrimitiveType::Char
                } else {
                    PrimitiveType::Text
                });
                let success = if is_box {
                    nominal("Box", vec![input.clone()])
                } else {
                    CanonicalType::Primitive(PrimitiveType::Text)
                };
                let mut output = if operation.is_fallible() {
                    nominal(
                        "Result",
                        vec![
                            success,
                            if fault == 4 {
                                CanonicalType::Primitive(PrimitiveType::Bool)
                            } else {
                                nominal("AllocError", vec![])
                            },
                        ],
                    )
                } else if slice {
                    nominal("Option", vec![success])
                } else {
                    success
                };
                if fault == 1 || (fault == 4 && !operation.is_fallible()) {
                    output = CanonicalType::Primitive(PrimitiveType::Bool);
                }
                let parameter = SsaType::Language(if fault == 2 {
                    CanonicalType::Primitive(PrimitiveType::Bool)
                } else {
                    input
                });
                let result_type = SsaType::Language(output);
                // Both positions of a slice are the second parameter.
                let mut parameters = vec![parameter.clone()];
                let mut arguments = vec![ValueId::new(0); count];
                if slice {
                    parameters.push(SsaType::Language(CanonicalType::Primitive(
                        PrimitiveType::Usize,
                    )));
                    arguments.extend([ValueId::new(1); 2]);
                }
                if fault == 3 {
                    arguments.clear();
                }
                let result = ValueId::new(parameters.len() as u32);
                let binders = parameters
                    .iter()
                    .zip(0..)
                    .map(|(ty, id)| ResultDef::new(ValueId::new(id), ty.clone(), Ownership::Copy));
                let raw = Function::new(
                    compiled.program.entry().clone(),
                    FunctionSignature::new(parameters.clone(), parameter),
                    [anvl_type::Effect::Alloc],
                )
                .blocks([Block::new(
                    BlockId::new(0),
                    binders.collect::<Vec<_>>(),
                    [Instruction::new(
                        [ResultDef::new(result, result_type.clone(), Ownership::Copy)],
                        Operation::Allocate {
                            operation,
                            arguments: arguments.into_boxed_slice(),
                            result_type,
                        },
                        Some(anvl_runtime::NodeSubject::new(
                            compiled.program.entry().clone(),
                            0,
                        )),
                        None,
                    )],
                    Terminator::Return(ValueId::new(0)),
                )]);
                let verified = verify(
                    raw,
                    SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
                );
                if (slice || operation == AllocationOperation::TextFromChar) && fault != 0 {
                    // The verifier knows these types itself, so it rejects them before admission.
                    assert_eq!(
                        verified.unwrap_err(),
                        anvl_ssa::VerificationError::Invalid(anvl_ssa::VerificationCode::Operation)
                    );
                    continue;
                }
                let verified = verified.unwrap();
                let result = verified.admit_operations(
                    &context,
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap()),
                );
                assert_eq!(
                    result,
                    if fault == 0 {
                        Ok(())
                    } else {
                        Err(AdmissionError::TypeMismatch)
                    },
                    "{target:?} {operation:?} fault {fault}"
                );
                if fault == 0 {
                    // Six index/traversal visits plus the closed result tree
                    // and two comparison visits per operand (including repeats).
                    let (nodes, depth) = match operation {
                        AllocationOperation::Box => (10, 2),
                        AllocationOperation::TryBox => (12, 3),
                        AllocationOperation::TextClone | AllocationOperation::TextFromChar => {
                            (9, 1)
                        }
                        AllocationOperation::TryTextClone => (11, 2),
                        AllocationOperation::TextConcat => (11, 1),
                        AllocationOperation::TryTextConcat => (13, 2),
                        // Two parameters, two types in the result, three operands.
                        AllocationOperation::TextSlice => (15, 2),
                    };
                    let admit = |nodes, depth| {
                        verified.admit_operations(
                            &context,
                            target,
                            &mut AdmissionBudget::new(
                                AdmissionLimits::new(nodes, 100, depth).unwrap(),
                            ),
                        )
                    };
                    assert_eq!(admit(nodes, depth), Ok(()));
                    assert_eq!(
                        admit(nodes - 1, depth),
                        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
                    );
                    if depth > 1 {
                        assert_eq!(
                            admit(1000, depth - 1),
                            Err(AdmissionError::Limit(AdmissionLimit::Depth))
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn checked_inout_call_admission_accepts_source_and_rejects_wrong_callee_type() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_ssa::{
        Block, CheckedOperation, Function, Instruction, Operation, SsaLimits, SsaType, verify,
    };
    use anvl_type::PrimitiveType;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 1_u8; x } fn wrong(flag: bool) -> bool !{panic} { let unused = 1_u8 / 0_u8; flag } fn main(inout value: u8) -> u8 !{panic} { leaf(inout value) }", target).unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let fuel = || AdmissionBudget::new(AdmissionLimits::new(10000, 100, 20).unwrap());
        for function in compiled.program.functions() {
            assert_eq!(
                function.admit_operations(&context, target, &mut fuel()),
                Ok(())
            );
        }
        let original = compiled
            .program
            .functions()
            .iter()
            .find(|f| f.function().subject() == compiled.program.entry())
            .unwrap()
            .function();
        let wrong = compiled
            .program
            .functions()
            .iter()
            .find(|f| {
                f.function().signature().result()
                    == &SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool))
            })
            .unwrap()
            .function()
            .subject();
        let mut changed = 0;
        let blocks = original
            .blocks_ref()
            .iter()
            .map(|block| {
                Block::new(
                    block.id(),
                    block.parameters().iter().cloned(),
                    block
                        .instructions()
                        .iter()
                        .map(|instruction| {
                            let mut operation = instruction.operation().clone();
                            if let Operation::Checked {
                                operation: CheckedOperation::Call { callee, .. },
                                ..
                            } = &mut operation
                            {
                                *callee = wrong.clone();
                                changed += 1;
                            }
                            Instruction::new(
                                instruction.results().iter().cloned(),
                                operation,
                                instruction.semantic_subject().cloned(),
                                instruction.report_provenance(),
                            )
                        })
                        .collect::<Vec<_>>(),
                    block.terminator().clone(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(changed, 1);
        let raw = Function::new(
            original.subject().clone(),
            original.signature().clone(),
            original.declared_effects().iter().copied(),
        )
        .source_subjects_unverified(original.source_subjects().iter().cloned())
        .blocks(blocks);
        let verified = verify(
            raw,
            SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
        )
        .unwrap();
        assert_eq!(
            verified.admit_operations(&context, target, &mut fuel()),
            Err(AdmissionError::TypeMismatch)
        );
    }
}

#[test]
fn call_operation_admission_uses_trusted_types_modes_effects_and_fuel() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_ssa::{
        Block, Function, Instruction, Operation, ResultDef, SsaLimits, SsaType, verify,
    };
    use anvl_type::{Effect, PrimitiveType};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; fn other(flag: bool) -> bool !{} { flag } fn byte(value: u8) -> u8 !{} { value } fn main(flag: bool) -> bool !{} { let unused = other(flag); flag }", target).unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let original = compiled
            .program
            .functions()
            .iter()
            .find(|f| f.function().subject() == compiled.program.entry())
            .unwrap()
            .function();
        let byte = compiled
            .program
            .functions()
            .iter()
            .find(|f| {
                f.function().signature().result()
                    == &SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8))
            })
            .unwrap()
            .function()
            .subject();
        for fault in (1..6).chain(std::iter::once(0)) {
            let blocks = original.blocks_ref().iter().map(|block| {
                Block::new(
                    block.id(),
                    block.parameters().iter().cloned(),
                    block.instructions().iter().map(|instruction| {
                        let mut operation = instruction.operation().clone();
                        let mut results = instruction.results().to_vec();
                        if let Operation::Call {
                            callee,
                            arguments,
                            argument_modes,
                            access_tokens,
                            result_type,
                            effects,
                        } = &mut operation
                        {
                            match fault {
                                1 => *callee = byte.clone(),
                                2 => {
                                    *result_type = SsaType::Language(CanonicalType::Primitive(
                                        PrimitiveType::U8,
                                    ));
                                    results[0] = ResultDef::new(
                                        results[0].id(),
                                        result_type.clone(),
                                        results[0].ownership(),
                                    );
                                }
                                3 => *effects = Box::new([Effect::Io]),
                                4 => argument_modes[0] = anvl_runtime::ParameterMode::Take,
                                5 => {
                                    *arguments = Box::new([]);
                                    *argument_modes = Box::new([]);
                                    *access_tokens = Box::new([]);
                                }
                                _ => {}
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
            });
            let effects = if fault == 3 { vec![Effect::Io] } else { vec![] };
            let raw = Function::new(
                original.subject().clone(),
                original.signature().clone(),
                effects,
            )
            .source_subjects_unverified(original.source_subjects().iter().cloned())
            .blocks(blocks);
            let verified = verify(
                raw,
                SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
            )
            .unwrap();
            let admit = |nodes| {
                verified.admit_operations(
                    &context,
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(nodes, 100, 20).unwrap()),
                )
            };
            if fault == 0 {
                assert_eq!(admit(1000), Ok(()));
            } else {
                assert_eq!(
                    admit(1000),
                    Err(AdmissionError::TypeMismatch),
                    "{target:?} fault {fault}"
                );
            }
            if fault == 0 {
                // Six indexing/traversal visits, two function roots, four type
                // comparison visits and one argument mode/token visit.
                assert_eq!(admit(13), Ok(()));
                assert_eq!(admit(12), Err(AdmissionError::Limit(AdmissionLimit::Nodes)));
            }
        }
    }
}

#[test]
fn generic_record_operations_use_checked_substitution_and_shared_fuel() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Instruction, Operation, Ownership,
        PureOperation, ResultDef, SsaLimits, SsaType, Terminator, ValueId, verify,
    };
    use anvl_type::PrimitiveType;
    // Generic source construction is not yet supported. Obtain only the declaration
    // from the real checker; independently build structurally verified SSA operations.
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; struct Item<T, U> { field: T, } fn main(flag: bool) -> bool !{} { flag }", target).unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let symbol = compiled
            .semantic
            .nodes()
            .iter()
            .find_map(|node| match node.ty() {
                CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
                _ => None,
            })
            .unwrap();
        let boolean = CanonicalType::Primitive(PrimitiveType::Bool);
        let byte = CanonicalType::Primitive(PrimitiveType::U8);
        let bool_type = SsaType::Language(boolean.clone());
        for fault in 0..6 {
            let mut arguments = vec![boolean.clone(), byte.clone()];
            match fault {
                1 => {
                    arguments.pop();
                }
                2 => arguments[1] = CanonicalType::Parameter { ordinal: 0 },
                3 => arguments[0] = byte.clone(),
                4 => {
                    arguments[1] = CanonicalType::Nominal {
                        symbol: "unknown".into(),
                        arguments: Box::new([]),
                    }
                }
                _ => {}
            }
            let record_type = SsaType::Language(CanonicalType::Nominal {
                symbol: symbol.clone(),
                arguments: arguments.into_boxed_slice(),
            });
            let projected_type = if fault == 5 {
                SsaType::Language(byte.clone())
            } else {
                bool_type.clone()
            };
            let raw = Function::new(
                compiled.program.entry().clone(),
                FunctionSignature::new([bool_type.clone()], bool_type.clone()),
                [],
            )
            .blocks([Block::new(
                BlockId::new(0),
                [ResultDef::new(
                    ValueId::new(0),
                    bool_type.clone(),
                    Ownership::Copy,
                )],
                [
                    Instruction::new(
                        [ResultDef::new(
                            ValueId::new(1),
                            record_type.clone(),
                            Ownership::Copy,
                        )],
                        Operation::Pure {
                            operation: PureOperation::ConstructRecord {
                                definition: compiled.semantic.subject(&symbol).unwrap().clone(),
                                field_ordinals: Box::new([0]),
                            },
                            arguments: Box::new([ValueId::new(0)]),
                            result_type: record_type,
                        },
                        None,
                        None,
                    ),
                    Instruction::new(
                        [ResultDef::new(
                            ValueId::new(2),
                            projected_type.clone(),
                            Ownership::Copy,
                        )],
                        Operation::Pure {
                            operation: PureOperation::ProjectField { field_ordinal: 0 },
                            arguments: Box::new([ValueId::new(1)]),
                            result_type: projected_type,
                        },
                        None,
                        None,
                    ),
                ],
                Terminator::Return(ValueId::new(0)),
            )]);
            let verified = verify(
                raw,
                SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
            )
            .unwrap();
            let admit = |nodes| {
                verified.admit_operations(
                    &context,
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(nodes, 100, 20).unwrap()),
                )
            };
            if fault == 0 {
                // Nine indexing/traversal visits; constructor 3+1+2+2;
                // projection 3+2+2. Parameter substitution visits both template
                // and replacement. The unused phantom argument is still checked.
                assert_eq!(admit(24), Ok(()));
                assert_eq!(admit(23), Err(AdmissionError::Limit(AdmissionLimit::Nodes)));
            } else {
                assert_eq!(
                    admit(1000),
                    Err(AdmissionError::TypeMismatch),
                    "{target:?} fault {fault}"
                );
            }
        }
    }
}

#[test]
fn record_operation_admission_checks_identity_ordinals_and_field_types() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_ssa::{Block, Function, Instruction, Operation, PureOperation, SsaLimits, verify};
    let compiled = compile_source(b"module main; struct Item { left: u32, right: bool, tail: u32, } fn main() -> bool !{} { let item = Item { left: 7_u32, right: true, tail: 8_u32 }; let unused = item.left; true }", TargetPointerWidth::W64).unwrap();
    let context = compiled.program.nominal_context().unwrap();
    let original = compiled.program.functions()[0].function();
    for fault in 0..8 {
        let blocks = original.blocks_ref().iter().map(|block| {
            Block::new(
                block.id(),
                block.parameters().iter().cloned(),
                block.instructions().iter().map(|instruction| {
                    let mut operation = instruction.operation().clone();
                    let mut results = instruction.results().to_vec();
                    if let Operation::Pure {
                        operation:
                            PureOperation::ConstructRecord {
                                definition,
                                field_ordinals,
                            },
                        arguments,
                        ..
                    } = &mut operation
                    {
                        match fault {
                            1 => *definition = compiled.program.entry().clone(),
                            2 => field_ordinals.swap(0, 1),
                            4 => {
                                *arguments = arguments[..1].into();
                                *field_ordinals = field_ordinals[..1].into();
                            }
                            5 => {
                                arguments.swap(0, 1);
                                field_ordinals.swap(0, 1);
                            }
                            6 => field_ordinals[2] = 0,
                            _ => {}
                        }
                    }
                    if fault == 3
                        && let Operation::Pure {
                            operation: PureOperation::ProjectField { field_ordinal },
                            ..
                        } = &mut operation
                    {
                        *field_ordinal = 99;
                    }
                    if fault == 7
                        && let Operation::Pure {
                            operation: PureOperation::ProjectField { .. },
                            result_type,
                            ..
                        } = &mut operation
                    {
                        *result_type = anvl_ssa::SsaType::Language(CanonicalType::Primitive(
                            anvl_type::PrimitiveType::Bool,
                        ));
                        results[0] = anvl_ssa::ResultDef::new(
                            results[0].id(),
                            result_type.clone(),
                            results[0].ownership(),
                        );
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
        });
        let raw = Function::new(
            original.subject().clone(),
            original.signature().clone(),
            original.declared_effects().iter().copied(),
        )
        .source_subjects_unverified(original.source_subjects().iter().cloned())
        .blocks(blocks);
        let verified = verify(
            raw,
            SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 1000, 100, 100).unwrap(),
        )
        .unwrap();
        let result = verified.admit_operations(
            &context,
            TargetPointerWidth::W64,
            &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap()),
        );
        if fault == 0 || fault == 5 {
            assert_eq!(result, Ok(()), "control {fault}");
        } else {
            assert_eq!(result, Err(AdmissionError::TypeMismatch), "fault {fault}");
        }
    }
}

#[test]
fn ssa_internal_admission_rejects_unregistered_nominal_types() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_ssa::{
        Block, BlockId, Constant, Edge, EdgeId, Function, FunctionSignature, Instruction,
        Operation, Ownership, PureOperation, ResultDef, SsaLimits, SsaType, Terminator, ValueId,
        verify,
    };
    use anvl_type::PrimitiveType;
    let compiled = compile_source(
        b"module main; fn main() -> bool !{} { true }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let context = compiled.program.nominal_context().unwrap();
    let bool_type = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
    let unknown = SsaType::Language(CanonicalType::Nominal {
        symbol: "unregistered".into(),
        arguments: Box::new([]),
    });
    let boolean = |id, value| {
        Instruction::new(
            [ResultDef::new(
                ValueId::new(id),
                bool_type.clone(),
                Ownership::Copy,
            )],
            Operation::Constant(Constant::Bool(value)),
            None,
            None,
        )
    };
    // Both CFG edges exist, but the malformed nominal is in the statically false
    // branch. Admission must inspect it even though execution would not.
    let raw = Function::new(
        compiled.program.entry().clone(),
        FunctionSignature::new([], bool_type.clone()),
        [],
    )
    .blocks([
        Block::new(
            BlockId::new(0),
            [],
            [boolean(0, false)],
            Terminator::Branch {
                condition: ValueId::new(0),
                then_edge: Edge::new(EdgeId::new(0), BlockId::new(1), []),
                else_edge: Edge::new(EdgeId::new(1), BlockId::new(2), []),
            },
        ),
        Block::new(
            BlockId::new(1),
            [],
            [
                boolean(1, true),
                Instruction::new(
                    [ResultDef::new(
                        ValueId::new(2),
                        unknown.clone(),
                        Ownership::Copy,
                    )],
                    Operation::Pure {
                        operation: PureOperation::ConstructRecord {
                            definition: compiled.program.entry().clone(),
                            field_ordinals: Box::new([]),
                        },
                        arguments: Box::new([]),
                        result_type: unknown,
                    },
                    None,
                    None,
                ),
            ],
            Terminator::Return(ValueId::new(1)),
        ),
        Block::new(
            BlockId::new(2),
            [],
            [boolean(3, false)],
            Terminator::Return(ValueId::new(3)),
        ),
    ]);
    let verified = verify(
        raw,
        SsaLimits::new(10, 10, 10, 10, 10, 10, 10, 100, 10, 10).unwrap(),
    )
    .unwrap();
    let fuel = || AdmissionBudget::new(AdmissionLimits::new(100, 100, 10).unwrap());
    assert_eq!(
        verified.admit_internal_types(&context, TargetPointerWidth::W64, &mut fuel()),
        Err(AdmissionError::TypeMismatch)
    );
    assert_eq!(
        compiled.program.functions()[0].admit_internal_types(
            &context,
            TargetPointerWidth::W64,
            &mut fuel()
        ),
        Ok(())
    );
}

#[test]
fn signature_admitting_link_shares_fuel_across_functions() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    let compiled = compile_source(b"module main; fn other(flag: bool) -> bool !{} { flag } fn main(flag: bool) -> bool !{} { other(flag) }", TargetPointerWidth::W64).unwrap();
    assert_eq!(compiled.program.functions().len(), 2);
    let link = |nodes| {
        anvl_ssa::link_program_with_admission(
            compiled.program.entry().clone(),
            TargetPointerWidth::W64,
            None,
            compiled.program.functions().iter().cloned(),
            compiled.program.nominal_context().unwrap(),
            &mut AdmissionBudget::new(AdmissionLimits::new(nodes, 1, 2).unwrap()),
        )
    };
    // Twenty-four signature/internal-type visits (including Copy classification), plus operation indexing (two
    // blocks, two parameters, one instruction/result) and traversal (two blocks,
    // one instruction), plus seven call signature/type/mode visits. Finalization
    // adds two admitted-map entries, two function/block visits, one instruction
    // and two ordered output entries: nine more visits, with no type recompare.
    assert!(link(49).is_ok());
    assert!(matches!(
        link(48),
        Err(anvl_ssa::LoweringError::Admission(AdmissionError::Limit(
            AdmissionLimit::Nodes
        )))
    ));
    let attempt = |functions: Vec<anvl_ssa::VerifiedFunction>| {
        anvl_ssa::link_program_with_admission(
            compiled.program.entry().clone(),
            TargetPointerWidth::W64,
            None,
            functions,
            compiled.program.nominal_context().unwrap(),
            &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap()),
        )
    };
    let functions = compiled.program.functions();
    for subset in [
        functions
            .iter()
            .filter(|f| f.function().subject() == compiled.program.entry())
            .cloned()
            .collect(),
        functions
            .iter()
            .filter(|f| f.function().subject() != compiled.program.entry())
            .cloned()
            .collect(),
        functions.iter().chain(functions.iter()).cloned().collect(),
    ] {
        assert!(matches!(
            attempt(subset),
            Err(anvl_ssa::LoweringError::Signature)
        ));
    }
    let forward = attempt(functions.to_vec()).unwrap();
    let reverse = attempt(functions.iter().rev().cloned().collect()).unwrap();
    assert_eq!(
        forward
            .functions()
            .iter()
            .map(|f| f.function().subject())
            .collect::<Vec<_>>(),
        reverse
            .functions()
            .iter()
            .map(|f| f.function().subject())
            .collect::<Vec<_>>()
    );
}

#[test]
fn checked_ssa_signatures_require_exact_types_and_explicit_shared_fuel() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    let compiled = compile_source(
        b"module main; fn main(flag: bool) -> bool !{} { flag }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let context = compiled.program.nominal_context().unwrap();
    let function = &compiled.program.functions()[0];
    let fuel = |nodes, depth| AdmissionBudget::new(AdmissionLimits::new(nodes, 1, depth).unwrap());
    assert_eq!(
        function.admit_signature(&context, TargetPointerWidth::W64, &mut fuel(7, 2)),
        Ok(())
    );
    assert_eq!(
        function.admit_signature(&context, TargetPointerWidth::W64, &mut fuel(6, 2)),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    assert_eq!(
        function.admit_signature(&context, TargetPointerWidth::W64, &mut fuel(7, 1)),
        Err(AdmissionError::Limit(AdmissionLimit::Depth))
    );
    assert_eq!(
        function.admit_signature(&context, TargetPointerWidth::W32, &mut fuel(1, 1)),
        Err(AdmissionError::ContextMismatch)
    );
    use anvl_runtime::ParameterMode;
    use anvl_ssa::{
        Block, BlockId, Constant, Function, FunctionSignature, Instruction, Operation, Ownership,
        ResultDef, SsaLimits, SsaType, Terminator, ValueId, verify,
    };
    use anvl_type::{Effect, PrimitiveType};
    let bool_type = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
    let byte_type = SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8));
    for (parameter, result, mode, effects) in [
        (byte_type, Constant::Bool(true), ParameterMode::Read, vec![]),
        (
            bool_type.clone(),
            Constant::Unsigned { width: 8, value: 7 },
            ParameterMode::Read,
            vec![],
        ),
        (
            bool_type.clone(),
            Constant::Bool(true),
            ParameterMode::Take,
            vec![],
        ),
        (
            bool_type,
            Constant::Bool(true),
            ParameterMode::Read,
            vec![Effect::Io],
        ),
    ] {
        let raw = Function::new(
            compiled.program.entry().clone(),
            FunctionSignature::new([parameter.clone()], result.ssa_type())
                .with_parameter_metadata([mode], [Ownership::Copy]),
            effects,
        )
        .blocks([Block::new(
            BlockId::new(0),
            [ResultDef::new(ValueId::new(0), parameter, Ownership::Copy)],
            [Instruction::new(
                [ResultDef::new(
                    ValueId::new(1),
                    result.ssa_type(),
                    Ownership::Copy,
                )],
                Operation::Constant(result),
                None,
                None,
            )],
            Terminator::Return(ValueId::new(1)),
        )]);
        let raw = verify(
            raw,
            SsaLimits::new(10, 10, 10, 10, 10, 10, 10, 100, 10, 10).unwrap(),
        )
        .unwrap();
        assert_eq!(
            raw.admit_signature(&context, TargetPointerWidth::W64, &mut fuel(20, 3)),
            Err(AdmissionError::TypeMismatch)
        );
    }
}

#[test]
fn raw_ssa_cannot_claim_a_checked_function_identity_by_attaching_its_context() {
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Ownership, ResultDef, SsaLimits, SsaType,
        Terminator, ValueId, verify,
    };
    use anvl_type::PrimitiveType;
    let compiled = compile_source(
        b"module main; fn main(flag: bool) -> bool !{} { flag }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let ty = SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8));
    let forged = Function::new(
        compiled.program.entry().clone(),
        FunctionSignature::new([ty.clone()], ty.clone()),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [ResultDef::new(ValueId::new(0), ty, Ownership::Copy)],
        [],
        Terminator::Return(ValueId::new(0)),
    )]);
    let verified = verify(
        forged,
        SsaLimits::new(10, 10, 10, 10, 10, 10, 10, 100, 10, 10).unwrap(),
    )
    .unwrap();
    assert!(
        matches!(
            anvl_ssa::link_program_with_context(
                compiled.program.entry().clone(),
                TargetPointerWidth::W64,
                None,
                [verified.clone()],
                compiled.program.nominal_context()
            ),
            Err(anvl_ssa::LoweringError::Admission(
                anvl_semantic::AdmissionError::ContextMismatch
            ))
        ),
        "raw signature was accepted under another checked source identity"
    );
    // Structurally valid raw primitive functions remain usable without claiming
    // the checked source context or a source identity verification guarantee.
    assert!(
        anvl_ssa::link_program(
            compiled.program.entry().clone(),
            TargetPointerWidth::W64,
            None,
            [verified]
        )
        .is_ok()
    );
}

#[test]
fn function_argument_admission_uses_the_checked_signature() {
    use anvl_runtime::{RuntimeValue, ValidatedValue, admit_function_arguments};
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_type::PrimitiveType;
    let compiled = compile_source(
        b"module main; fn main(flag: bool) -> bool !{} { flag }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let context = compiled.semantic.nominal_context().unwrap();
    let fuel = || AdmissionBudget::new(AdmissionLimits::new(10, 1, 2).unwrap());
    let value = ValidatedValue::from_untyped(
        RuntimeValue::Bool(true),
        CanonicalType::Primitive(PrimitiveType::Bool),
        context.clone(),
        TargetPointerWidth::W64,
        &mut fuel(),
    )
    .unwrap();
    assert_eq!(
        admit_function_arguments(
            std::slice::from_ref(&value),
            compiled.program.entry(),
            &context,
            TargetPointerWidth::W64,
            &mut fuel()
        ),
        Ok(())
    );
    assert_eq!(
        admit_function_arguments(
            &[],
            compiled.program.entry(),
            &context,
            TargetPointerWidth::W64,
            &mut fuel()
        ),
        Err(AdmissionError::TypeMismatch)
    );
    let other = compile_source(
        b"module main; fn main(flag: bool) -> bool !{} { false }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    assert_eq!(
        admit_function_arguments(
            std::slice::from_ref(&value),
            other.program.entry(),
            &context,
            TargetPointerWidth::W64,
            &mut fuel()
        ),
        Err(AdmissionError::ContextMismatch)
    );
}

#[test]
fn typed_argument_admission_shares_fuel_and_checks_the_complete_vector() {
    use anvl_runtime::{RuntimeValue, ValidatedValue, admit_typed_arguments};
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_type::PrimitiveType;
    let compiled = compile_source(
        b"module main; fn main() -> u32 !{} { 0_u32 }",
        TargetPointerWidth::W64,
    )
    .unwrap();
    let context = compiled.semantic.nominal_context().unwrap();
    let ty = CanonicalType::Primitive(PrimitiveType::Bool);
    let fuel = |nodes| AdmissionBudget::new(AdmissionLimits::new(nodes, 1, 1).unwrap());
    let values = [
        ValidatedValue::from_untyped(
            RuntimeValue::Bool(true),
            ty.clone(),
            context.clone(),
            TargetPointerWidth::W64,
            &mut fuel(2),
        )
        .unwrap(),
        ValidatedValue::from_untyped(
            RuntimeValue::Bool(false),
            ty.clone(),
            context.clone(),
            TargetPointerWidth::W64,
            &mut fuel(2),
        )
        .unwrap(),
    ];
    let types = [ty.clone(), ty];
    assert_eq!(
        admit_typed_arguments(
            &values,
            &types,
            &context,
            TargetPointerWidth::W64,
            &mut fuel(4)
        ),
        Ok(())
    );
    assert_eq!(
        admit_typed_arguments(
            &values,
            &types,
            &context,
            TargetPointerWidth::W64,
            &mut fuel(3)
        ),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    let wrong_last = [
        types[0].clone(),
        CanonicalType::Primitive(PrimitiveType::U8),
    ];
    assert_eq!(
        admit_typed_arguments(
            &values,
            &wrong_last,
            &context,
            TargetPointerWidth::W64,
            &mut fuel(4)
        ),
        Err(AdmissionError::TypeMismatch)
    );
    assert_eq!(
        admit_typed_arguments(
            &values,
            &types[..1],
            &context,
            TargetPointerWidth::W64,
            &mut fuel(4)
        ),
        Err(AdmissionError::TypeMismatch)
    );
    assert_eq!(
        admit_typed_arguments(
            &values,
            &types[..1],
            &context,
            TargetPointerWidth::W32,
            &mut fuel(1)
        ),
        Err(AdmissionError::ContextMismatch)
    );
    let mut shared = fuel(4);
    assert_eq!(
        admit_typed_arguments(
            &values,
            &types,
            &context,
            TargetPointerWidth::W64,
            &mut shared
        ),
        Ok(())
    );
    assert_eq!(
        admit_typed_arguments(
            &values,
            &types,
            &context,
            TargetPointerWidth::W64,
            &mut shared
        ),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    assert_eq!(values[0].payload(), &RuntimeValue::Bool(true));
    assert_eq!(values[1].payload(), &RuntimeValue::Bool(false));
}

#[test]
fn recursive_nominal_admission_visits_every_finite_payload() {
    use anvl_runtime::{IntegerWidth, RuntimeValue, ValidatedValue};
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_type::CheckedDeclarationShape;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; struct Node { next: Option<Box<Node>>, value: u8, } fn main() -> u32 !{} { 0_u32 }", target).unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let symbol_for = |record| {
            compiled
                .semantic
                .nodes()
                .iter()
                .find_map(|node| match node.ty() {
                    CanonicalType::Nominal { symbol, .. }
                        if context.declaration(symbol).is_some_and(|declaration| {
                            if record {
                                matches!(declaration.shape(), CheckedDeclarationShape::Record(_))
                            } else {
                                matches!(declaration.shape(), CheckedDeclarationShape::Enum(_))
                            }
                        }) =>
                    {
                        Some(symbol.clone())
                    }
                    _ => None,
                })
                .unwrap()
        };
        let node_symbol = symbol_for(true);
        let option_symbol = symbol_for(false);
        let node_subject = compiled.semantic.subject(&node_symbol).unwrap();
        let option_subject = compiled.semantic.subject(&option_symbol).unwrap();
        let ty = CanonicalType::Nominal {
            symbol: node_symbol,
            arguments: Box::new([]),
        };
        let byte = || RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7,
        };
        let make = |count, fault| {
            let mut value = RuntimeValue::Record {
                definition: if fault == 2 {
                    option_subject.clone()
                } else {
                    node_subject.clone()
                },
                fields: Box::new([
                    RuntimeValue::Variant {
                        definition: option_subject.clone(),
                        variant_ordinal: if fault == 3 { 99 } else { 1 },
                        payload: None,
                    },
                    if fault == 1 {
                        RuntimeValue::Bool(true)
                    } else {
                        byte()
                    },
                ]),
            };
            for ordinal in 1..count {
                value = RuntimeValue::Record {
                    definition: node_subject.clone(),
                    fields: Box::new([
                        RuntimeValue::Variant {
                            definition: option_subject.clone(),
                            variant_ordinal: 0,
                            payload: Some(Box::new(RuntimeValue::LogicalBox {
                                allocation_ordinal: ordinal,
                                value: anvl_runtime::Boxed::new(value),
                            })),
                        },
                        byte(),
                    ]),
                };
            }
            value
        };
        let fuel =
            |nodes, depth| AdmissionBudget::new(AdmissionLimits::new(nodes, 2000, depth).unwrap());
        for count in [1, 2, 8, 32] {
            // Root type costs one visit; leaf costs seven, and each enclosing
            // Node/Some/Box layer plus its scalar field costs twelve.
            let exact_nodes = usize::try_from(8 + 12 * (count - 1)).unwrap();
            assert!(
                ValidatedValue::from_untyped(
                    make(count, 0),
                    ty.clone(),
                    context.clone(),
                    target,
                    &mut fuel(exact_nodes, 128)
                )
                .is_ok()
            );
            assert!(matches!(
                ValidatedValue::from_untyped(
                    make(count, 0),
                    ty.clone(),
                    context.clone(),
                    target,
                    &mut fuel(exact_nodes - 1, 128)
                ),
                Err(AdmissionError::Limit(AdmissionLimit::Nodes))
            ));
            for fault in [1, 2, 3] {
                assert!(
                    matches!(
                        ValidatedValue::from_untyped(
                            make(count, fault),
                            ty.clone(),
                            context.clone(),
                            target,
                            &mut fuel(2000, 128)
                        ),
                        Err(AdmissionError::TypeMismatch)
                    ),
                    "{target:?}, depth {count}, fault {fault}"
                );
            }
        }
        assert!(matches!(
            ValidatedValue::from_untyped(
                make(32, 1),
                ty.clone(),
                context.clone(),
                target,
                &mut fuel(5, 128)
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Nodes))
        ));
        assert!(matches!(
            ValidatedValue::from_untyped(
                make(32, 0),
                ty,
                context.clone(),
                target,
                &mut fuel(2000, 12)
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Depth))
        ));
    }
}

#[test]
fn validated_variants_check_identity_ordinal_payload_and_generic_type() {
    use anvl_runtime::{IntegerWidth, RuntimeValue, ValidatedValue};
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_type::{CheckedDeclarationShape, PrimitiveType};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; struct Item { value: Option<u8>, } fn main() -> u32 !{} { 0_u32 }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let symbol = compiled
            .semantic
            .nodes()
            .iter()
            .find_map(|node| match node.ty() {
                CanonicalType::Nominal { symbol, .. }
                    if matches!(
                        context
                            .declaration(symbol)
                            .map(|declaration| declaration.shape()),
                        Some(CheckedDeclarationShape::Enum(_))
                    ) =>
                {
                    Some(symbol.clone())
                }
                _ => None,
            })
            .unwrap();
        let ty = |arg| CanonicalType::Nominal {
            symbol: symbol.clone(),
            arguments: Box::new([CanonicalType::Primitive(arg)]),
        };
        let variant = |variant_ordinal, payload| RuntimeValue::Variant {
            definition: compiled.semantic.subject(&symbol).unwrap().clone(),
            variant_ordinal,
            payload,
        };
        let byte = || RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7,
        };
        let fuel = || AdmissionBudget::new(AdmissionLimits::new(30, 10, 5).unwrap());
        for good in [variant(1, None), variant(0, Some(Box::new(byte())))] {
            let checked = ValidatedValue::from_untyped(
                good,
                ty(PrimitiveType::U8),
                context.clone(),
                target,
                &mut fuel(),
            )
            .unwrap();
            assert_eq!(
                checked.check_reuse(&context, &ty(PrimitiveType::Bool), target, &mut fuel()),
                Err(AdmissionError::TypeMismatch)
            );
        }
        for bad in [
            variant(2, None),
            variant(0, None),
            variant(1, Some(Box::new(RuntimeValue::Unit))),
            variant(0, Some(Box::new(RuntimeValue::Bool(true)))),
            variant(0, Some(Box::new(RuntimeValue::Tuple(Box::new([byte()]))))),
        ] {
            assert!(matches!(
                ValidatedValue::from_untyped(
                    bad,
                    ty(PrimitiveType::U8),
                    context.clone(),
                    target,
                    &mut fuel()
                ),
                Err(AdmissionError::TypeMismatch)
            ));
        }
    }
}

#[test]
fn validated_boxes_use_checked_builtin_identity_and_validate_the_contents() {
    use anvl_runtime::{IntegerWidth, RuntimeValue, ValidatedValue};
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_type::{CheckedDeclarationShape, PrimitiveType};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; struct Item { value: Box<u8>, } fn main() -> u32 !{} { 0_u32 }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let symbol = compiled
            .semantic
            .nodes()
            .iter()
            .find_map(|node| match node.ty() {
                CanonicalType::Nominal { symbol, .. }
                    if matches!(
                        context
                            .declaration(symbol)
                            .map(|declaration| declaration.shape()),
                        Some(CheckedDeclarationShape::Opaque)
                    ) =>
                {
                    Some(symbol.clone())
                }
                _ => None,
            })
            .unwrap();
        let box_type = |element| CanonicalType::Nominal {
            symbol: symbol.clone(),
            arguments: Box::new([element]),
        };
        let byte_type = CanonicalType::Primitive(PrimitiveType::U8);
        let byte = || RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7,
        };
        let boxed = |value, ordinal| RuntimeValue::LogicalBox {
            allocation_ordinal: ordinal,
            value: anvl_runtime::Boxed::new(value),
        };
        let fuel =
            |nodes, depth| AdmissionBudget::new(AdmissionLimits::new(nodes, 10, depth).unwrap());
        for ordinal in [0, u64::MAX] {
            let checked = ValidatedValue::from_untyped(
                boxed(byte(), ordinal),
                box_type(byte_type.clone()),
                context.clone(),
                target,
                &mut fuel(5, 2),
            )
            .unwrap();
            assert_eq!(
                checked.check_reuse(
                    &context,
                    &box_type(CanonicalType::Primitive(PrimitiveType::Bool)),
                    target,
                    &mut fuel(4, 2)
                ),
                Err(AdmissionError::TypeMismatch)
            );
        }
        assert!(matches!(
            ValidatedValue::from_untyped(
                boxed(RuntimeValue::Bool(true), 0),
                box_type(byte_type.clone()),
                context.clone(),
                target,
                &mut fuel(5, 2)
            ),
            Err(AdmissionError::TypeMismatch)
        ));
        assert!(matches!(
            ValidatedValue::from_untyped(
                boxed(byte(), 0),
                box_type(byte_type.clone()),
                context.clone(),
                target,
                &mut fuel(4, 2)
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Nodes))
        ));
        let nested = box_type(box_type(byte_type.clone()));
        assert!(
            ValidatedValue::from_untyped(
                boxed(boxed(byte(), 0), 1),
                nested.clone(),
                context.clone(),
                target,
                &mut fuel(9, 3)
            )
            .is_ok()
        );
        assert!(matches!(
            ValidatedValue::from_untyped(
                boxed(boxed(RuntimeValue::Bool(true), 0), 1),
                nested,
                context.clone(),
                target,
                &mut fuel(9, 3)
            ),
            Err(AdmissionError::TypeMismatch)
        ));
        let record_type = compiled
            .semantic
            .nodes()
            .iter()
            .find_map(|node| match node.ty() {
                CanonicalType::Nominal { symbol, arguments }
                    if matches!(
                        context
                            .declaration(symbol)
                            .map(|declaration| declaration.shape()),
                        Some(CheckedDeclarationShape::Record(_))
                    ) =>
                {
                    Some(CanonicalType::Nominal {
                        symbol: symbol.clone(),
                        arguments: arguments.clone(),
                    })
                }
                _ => None,
            })
            .unwrap();
        assert!(matches!(
            ValidatedValue::from_untyped(
                boxed(byte(), 0),
                record_type,
                context.clone(),
                target,
                &mut fuel(10, 3)
            ),
            Err(AdmissionError::TypeMismatch)
        ));
        assert!(matches!(
            ValidatedValue::from_untyped(
                boxed(byte(), 0),
                CanonicalType::Nominal {
                    symbol: symbol.clone(),
                    arguments: Box::new([])
                },
                context.clone(),
                target,
                &mut fuel(10, 3)
            ),
            Err(AdmissionError::TypeMismatch)
        ));
    }
}

#[test]
fn validated_nested_generic_fields_use_one_budget_and_exact_context() {
    use anvl_runtime::{IntegerWidth, RuntimeValue, ValidatedValue};
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_type::PrimitiveType;
    let source = b"module main; struct Holder<T> { field: [T; 2], } fn main() -> u32 !{} { 0_u32 }";
    let compiled = compile_source(source, TargetPointerWidth::W64).unwrap();
    let context = compiled.semantic.nominal_context().unwrap();
    let symbol = compiled
        .semantic
        .nodes()
        .iter()
        .find_map(|node| match node.ty() {
            CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
            _ => None,
        })
        .unwrap();
    let ty = CanonicalType::Nominal {
        symbol: symbol.clone(),
        arguments: Box::new([CanonicalType::Primitive(PrimitiveType::U8)]),
    };
    let byte = RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: 7,
    };
    let value = |second| RuntimeValue::Record {
        definition: compiled.semantic.subject(&symbol).unwrap().clone(),
        fields: Box::new([RuntimeValue::Array(Box::new([byte.clone(), second]))]),
    };
    let fuel = |nodes, depth| AdmissionBudget::new(AdmissionLimits::new(nodes, 20, depth).unwrap());
    let checked = ValidatedValue::from_untyped(
        value(byte.clone()),
        ty.clone(),
        context.clone(),
        TargetPointerWidth::W64,
        &mut fuel(11, 3),
    )
    .unwrap();
    assert!(matches!(
        ValidatedValue::from_untyped(
            value(byte.clone()),
            ty.clone(),
            context.clone(),
            TargetPointerWidth::W64,
            &mut fuel(10, 3)
        ),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    ));
    assert!(matches!(
        ValidatedValue::from_untyped(
            value(RuntimeValue::Bool(true)),
            ty.clone(),
            context.clone(),
            TargetPointerWidth::W64,
            &mut fuel(100, 10)
        ),
        Err(AdmissionError::TypeMismatch)
    ));
    assert!(matches!(
        ValidatedValue::from_untyped(
            value(byte.clone()),
            ty.clone(),
            context.clone(),
            TargetPointerWidth::W64,
            &mut fuel(100, 2)
        ),
        Err(AdmissionError::Limit(AdmissionLimit::Depth))
    ));
    assert!(matches!(
        ValidatedValue::from_untyped(
            value(RuntimeValue::Bool(true)),
            ty.clone(),
            context.clone(),
            TargetPointerWidth::W64,
            &mut fuel(1, 1)
        ),
        Err(AdmissionError::Limit(_))
    ));
    let other = compile_source(source, TargetPointerWidth::W64)
        .unwrap()
        .semantic
        .nominal_context()
        .unwrap();
    assert_eq!(
        checked.check_reuse(&context, &ty, TargetPointerWidth::W64, &mut fuel(4, 2)),
        Ok(())
    );
    assert_eq!(
        checked.check_reuse(&context, &ty, TargetPointerWidth::W64, &mut fuel(3, 2)),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
    assert_eq!(
        checked.check_reuse(&other, &ty, TargetPointerWidth::W64, &mut fuel(1, 1)),
        Err(AdmissionError::ContextMismatch)
    );
    assert_eq!(
        checked.check_reuse(&context, &ty, TargetPointerWidth::W32, &mut fuel(1, 1)),
        Err(AdmissionError::ContextMismatch)
    );
}

#[test]
fn validated_records_preserve_generic_identity_and_reject_malformed_fields() {
    use anvl_runtime::{IntegerWidth, RuntimeValue, ValidatedValue};
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    use anvl_type::PrimitiveType;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(
            b"module main; struct Marker<T> { field: u32, } fn main() -> u32 !{} { 0_u32 }",
            target,
        )
        .unwrap();
        let context = compiled.semantic.nominal_context().unwrap();
        let symbol = compiled
            .semantic
            .nodes()
            .iter()
            .find_map(|node| match node.ty() {
                CanonicalType::Nominal { symbol, .. } => Some(symbol.clone()),
                _ => None,
            })
            .unwrap();
        let ty = |argument| CanonicalType::Nominal {
            symbol: symbol.clone(),
            arguments: Box::new([CanonicalType::Primitive(argument)]),
        };
        let value = |fields| RuntimeValue::Record {
            definition: compiled.semantic.subject(&symbol).unwrap().clone(),
            fields,
        };
        let fuel = || AdmissionBudget::new(AdmissionLimits::new(100, 20, 10).unwrap());
        let good = value(Box::new([RuntimeValue::Unsigned {
            width: IntegerWidth::W32,
            value: 7,
        }]));
        let checked = ValidatedValue::from_untyped(
            good,
            ty(PrimitiveType::U8),
            context.clone(),
            target,
            &mut fuel(),
        )
        .unwrap();
        assert_eq!(
            checked.check_reuse(&context, &ty(PrimitiveType::U8), target, &mut fuel()),
            Ok(())
        );
        assert_eq!(
            checked.check_reuse(&context, &ty(PrimitiveType::Bool), target, &mut fuel()),
            Err(AdmissionError::TypeMismatch)
        );
        for fields in [
            Box::new([]) as Box<[RuntimeValue]>,
            Box::new([RuntimeValue::Bool(true)]),
            Box::new([RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: u128::from(u32::MAX) + 1,
            }]),
        ] {
            assert!(matches!(
                ValidatedValue::from_untyped(
                    value(fields),
                    ty(PrimitiveType::U8),
                    context.clone(),
                    target,
                    &mut fuel()
                ),
                Err(AdmissionError::TypeMismatch)
            ));
        }
    }
}

#[test]
fn relinking_checked_functions_cannot_strip_or_replace_their_context() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = b"module main; struct Item { field: u32, } fn main() -> u32 !{} { let item = Item { field: 7_u32 }; item.field }";
        let compiled = compile_source(source, target).unwrap();
        assert!(
            anvl_ssa::link_program(
                compiled.program.entry().clone(),
                target,
                None,
                compiled.program.functions().iter().cloned(),
            )
            .is_err(),
            "checked source context was stripped"
        );
        let other = compile_source(source, target).unwrap();
        assert!(
            anvl_ssa::link_program_with_context(
                compiled.program.entry().clone(),
                target,
                None,
                compiled.program.functions().iter().cloned(),
                other.program.nominal_context(),
            )
            .is_err(),
            "a distinct checked context was substituted"
        );
        assert!(
            anvl_ssa::link_program_with_context(
                compiled.program.entry().clone(),
                target,
                None,
                compiled.program.functions().iter().cloned(),
                compiled.program.nominal_context(),
            )
            .is_ok()
        );
    }
}

#[test]
fn checked_context_handle_survives_executable_and_ssa_lowering() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; struct Item { field: u32, } fn main() -> u32 !{} { let item = Item { field: 7_u32 }; item.field }", target).unwrap();
        let semantic = compiled.semantic.nominal_context().unwrap();
        let executable = compiled.graph.nominal_context().unwrap();
        let ssa = compiled.program.nominal_context().unwrap();
        assert!(std::sync::Arc::ptr_eq(&semantic, &executable));
        assert!(std::sync::Arc::ptr_eq(&semantic, &ssa));
        let other_target = if target == TargetPointerWidth::W32 {
            TargetPointerWidth::W64
        } else {
            TargetPointerWidth::W32
        };
        assert!(
            anvl_ssa::link_program_with_context(
                compiled.program.entry().clone(),
                other_target,
                None,
                compiled.program.functions().iter().cloned(),
                Some(semantic.clone())
            )
            .is_err()
        );
        let mut raw =
            anvl_runtime::ExecutableGraphBuilder::new(anvl_runtime::EXECUTABLE_GRAPH_SCHEMA)
                .target_pointer_width(other_target)
                .nominal_context(semantic);
        let owner = compiled.program.entry().clone();
        let root = raw
            .add_node(
                owner.clone(),
                anvl_runtime::SemanticOp::Literal(anvl_runtime::RuntimeValue::Unit),
            )
            .unwrap();
        let entry = raw
            .add_definition(anvl_runtime::ExecutableDefinition::new(owner, [], root))
            .unwrap();
        assert!(raw.finish(entry).is_err());
    }
}

#[test]
fn nominal_identity_propagates_leaf_shape_changes_transitively() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let before = nominal_identities(
            "struct Leaf { value: u32, } struct Middle { value: [Leaf; 2], } struct Outer { value: Middle, }",
            target,
        );
        let after = nominal_identities(
            "struct Leaf { value: bool, } struct Middle { value: [Leaf; 2], } struct Outer { value: Middle, }",
            target,
        );
        assert_eq!(before.len(), 3);
        assert_eq!(after.len(), 3);
        assert_eq!(
            before.intersection(&after).count(),
            0,
            "{target:?}: unchanged dependent identities"
        );
    }
}

#[test]
fn nominal_identity_ignores_declaration_order() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        assert_eq!(
            nominal_identities(
                "struct Leaf { value: u32, } struct Outer { value: Leaf, }",
                target
            ),
            nominal_identities(
                "struct Outer { value: Leaf, } struct Leaf { value: u32, }",
                target
            ),
        );
    }
}

fn identity(declaration: &str, target: TargetPointerWidth) -> String {
    let source = format!("module main; {declaration} fn main() -> u32 !{{}} {{ 0_u32 }}");
    let compiled = compile_source(source.as_bytes(), target).unwrap();
    let symbol = compiled
        .semantic
        .nodes()
        .iter()
        .find_map(|node| match node.ty() {
            CanonicalType::Nominal { symbol, .. } => Some(symbol.as_ref()),
            _ => None,
        })
        .unwrap();
    format!("{:?}", compiled.semantic.subject(symbol).unwrap())
}

#[test]
fn nominal_identity_changes_with_declared_shape() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let baseline = identity("struct Item { value: u32, extra: bool, }", target);
        for declaration in [
            "struct Item { value: bool, extra: bool, }",
            "struct Item { other: u32, extra: bool, }",
            "struct Item { value: u32, }",
            "struct Item { extra: bool, value: u32, }",
        ] {
            assert_ne!(
                baseline,
                identity(declaration, target),
                "{target:?}: {declaration}"
            );
        }
    }
}

#[test]
fn nominal_identity_ignores_comments_and_whitespace() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        assert_eq!(
            identity("struct Item { value: u32, }", target),
            identity(
                "struct Item { /* unchanged field */ value : u32 , }",
                target
            ),
        );
    }
}
