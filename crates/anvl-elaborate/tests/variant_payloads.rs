//! Checked catalog/value tests, not evidence of source enum execution support.
use anvl_runtime::{IntegerWidth, RuntimeValue, TargetPointerWidth, ValidatedValue};
use anvl_semantic::{
    AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits, BuildGraph, DigestDescriptor,
    HashContext, SemanticLimits, materialize_checked_modules,
};
use anvl_type::{CanonicalType, PrimitiveType};

#[test]
fn copy_classification_walks_all_variant_payload_forms_under_fuel() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, symbol) = catalog(target);
        let context = graph.nominal_context().unwrap();
        let ty = |argument| CanonicalType::Nominal {
            symbol: symbol.clone().into(),
            arguments: Box::new([argument]),
        };
        let boolean = ty(CanonicalType::Primitive(PrimitiveType::Bool));
        let classify = |value: &CanonicalType, nodes, instances| {
            context.is_copy_type_at_depth(
                value,
                u16::from(target.bits()),
                &mut AdmissionBudget::new(AdmissionLimits::new(nodes, instances, 10).unwrap()),
                1,
            )
        };
        // Root clone + classification, seven variants, six generic field
        // substitutions/primitive fields across every tuple and record form.
        assert_eq!(classify(&boolean, 26, 2), Ok(true));
        assert_eq!(
            classify(&boolean, 25, 2),
            Err(AdmissionError::Limit(AdmissionLimit::Nodes))
        );
        assert_eq!(
            classify(&boolean, 100, 1),
            Err(AdmissionError::Limit(AdmissionLimit::Instantiations))
        );
        assert_eq!(
            classify(&ty(CanonicalType::Primitive(PrimitiveType::Text)), 100, 100),
            Ok(false)
        );
        let mut shared = AdmissionBudget::new(AdmissionLimits::new(3, 10, 10).unwrap());
        let scalar = CanonicalType::Primitive(PrimitiveType::Bool);
        assert_eq!(
            context.is_copy_type_at_depth(&scalar, u16::from(target.bits()), &mut shared, 1),
            Ok(true)
        );
        assert_eq!(
            context.is_copy_type_at_depth(&scalar, u16::from(target.bits()), &mut shared, 1),
            Err(AdmissionError::Limit(AdmissionLimit::Nodes))
        );
    }
}

fn pattern_admit(
    graph: &BuildGraph,
    symbol: &str,
    target: TargetPointerWidth,
    argument: CanonicalType,
    pattern: anvl_ssa::PatternShape,
    limits: AdmissionLimits,
) -> Result<(), AdmissionError> {
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Instruction, Operation, Ownership,
        PureOperation, ResultDef, SsaLimits, SsaType, Terminator, ValueId, verify,
    };
    let ty = SsaType::Language(CanonicalType::Nominal {
        symbol: symbol.into(),
        arguments: Box::new([argument]),
    });
    let boolean = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
    // Raw SSA isolates operation admission; this is not signature admission or
    // proof that the source enum can execute through the compiler pipeline.
    let raw = Function::new(
        graph.subject(symbol).unwrap().clone(),
        FunctionSignature::new([ty.clone()], boolean.clone()),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [ResultDef::new(ValueId::new(0), ty, Ownership::Copy)],
        [Instruction::new(
            [ResultDef::new(
                ValueId::new(1),
                boolean.clone(),
                Ownership::Copy,
            )],
            Operation::Pure {
                operation: PureOperation::PatternTest { pattern },
                arguments: Box::new([ValueId::new(0)]),
                result_type: boolean,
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
    .admit_operations(
        &graph.nominal_context().unwrap(),
        target,
        &mut AdmissionBudget::new(limits),
    )
}

#[test]
fn projection_paths_follow_record_tuple_and_each_nested_variant_guard() {
    use anvl_ssa::{
        Block, BlockId, Edge, EdgeId, Function, FunctionSignature, Instruction, Operation,
        Ownership, PatternShape, PatternStep, PatternValue, PureOperation, ResultDef, SsaLimits,
        SsaType, Terminator, ValueId, verify,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, symbol) = catalog(target);
        let context = graph.nominal_context().unwrap();
        let definition = graph.subject(&symbol).unwrap().clone();
        let cell_symbol = graph
            .nodes()
            .iter()
            .find_map(|node| match node.ty() {
                CanonicalType::Nominal { symbol, .. }
                    if context.declaration(symbol).is_some_and(|decl| {
                        matches!(decl.shape(), anvl_type::CheckedDeclarationShape::Record(_))
                    }) =>
                {
                    Some(symbol.clone())
                }
                _ => None,
            })
            .unwrap();
        let cell_definition = graph.subject(&cell_symbol).unwrap().clone();
        let boolean = CanonicalType::Primitive(PrimitiveType::Bool);
        let inner_ty = CanonicalType::Nominal {
            symbol: symbol.clone().into(),
            arguments: Box::new([boolean.clone()]),
        };
        let outer_ty = CanonicalType::Nominal {
            symbol: symbol.clone().into(),
            arguments: Box::new([inner_ty]),
        };
        let root = CanonicalType::Nominal {
            symbol: cell_symbol,
            arguments: Box::new([CanonicalType::Tuple(Box::new([outer_ty, boolean.clone()]))]),
        };
        for literal in [false, true] {
            for fault in [0, 1, 2, 3, 4, 5] {
                let inner = PatternShape::Variant {
                    definition: definition.clone(),
                    variant_ordinal: 2,
                    payload: Some(Box::new(PatternShape::Wildcard)),
                };
                let outer = PatternShape::Variant {
                    definition: definition.clone(),
                    variant_ordinal: 6,
                    payload: Some(Box::new(PatternShape::Tuple(Box::new([
                        if fault == 1 {
                            PatternShape::Wildcard
                        } else {
                            inner
                        },
                        PatternShape::Wildcard,
                    ])))),
                };
                let shape = PatternShape::Record {
                    definition: cell_definition.clone(),
                    fields: Box::new([(
                        0,
                        PatternShape::Tuple(Box::new([outer, PatternShape::Wildcard])),
                    )]),
                };
                let literal_pattern = PatternShape::Literal(PatternValue::Record {
                    definition: cell_definition.clone(),
                    fields: Box::new([PatternValue::Tuple(Box::new([
                        PatternValue::Variant {
                            definition: definition.clone(),
                            variant_ordinal: 6,
                            payload: Some(Box::new(PatternValue::Tuple(Box::new([
                                PatternValue::Variant {
                                    definition: definition.clone(),
                                    variant_ordinal: 2,
                                    payload: Some(Box::new(PatternValue::Bool(true))),
                                },
                                PatternValue::Bool(true),
                            ])))),
                        },
                        PatternValue::Bool(true),
                    ]))]),
                });
                // Wildcards are a shape-only control; literal paths still test
                // both nested variant constraints through the borrowed view.
                if literal && fault == 1 {
                    continue;
                }
                let pattern = if literal { literal_pattern } else { shape };
                let path: Box<[PatternStep]> = if fault == 5 {
                    Box::new([])
                } else {
                    Box::new([
                        PatternStep::Field(if fault == 2 { u32::MAX } else { 0 }),
                        PatternStep::Tuple(0),
                        PatternStep::VariantPayload,
                        PatternStep::Tuple(0),
                        PatternStep::VariantPayload,
                    ])
                };
                let output = SsaType::Language(if fault == 3 {
                    CanonicalType::Primitive(PrimitiveType::U8)
                } else if fault == 5 {
                    root.clone()
                } else {
                    boolean.clone()
                });
                let result = SsaType::Language(boolean.clone());
                let parameter = SsaType::Language(root.clone());
                let raw = Function::new(
                    definition.clone(),
                    FunctionSignature::new([parameter.clone()], result.clone()),
                    [],
                )
                .blocks([
                    Block::new(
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
                        Terminator::Branch {
                            condition: ValueId::new(1),
                            then_edge: Edge::new(
                                EdgeId::new(0),
                                BlockId::new(if fault == 4 { 2 } else { 1 }),
                                [],
                            ),
                            else_edge: Edge::new(
                                EdgeId::new(1),
                                BlockId::new(if fault == 4 { 1 } else { 2 }),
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
                                output.clone(),
                                Ownership::Copy,
                            )],
                            Operation::Pure {
                                operation: PureOperation::PatternProject { path },
                                arguments: Box::new([ValueId::new(0)]),
                                result_type: output,
                            },
                            None,
                            None,
                        )],
                        Terminator::Return(ValueId::new(1)),
                    ),
                    Block::new(BlockId::new(2), [], [], Terminator::Return(ValueId::new(1))),
                ]);
                let verified = verify(
                    raw,
                    SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 100).unwrap(),
                )
                .unwrap();
                assert_eq!(
                    verified.admit_operations(
                        &context,
                        target,
                        &mut AdmissionBudget::new(AdmissionLimits::new(10000, 1000, 20).unwrap())
                    ),
                    if fault == 0 || fault == 5 {
                        Ok(())
                    } else {
                        Err(AdmissionError::TypeMismatch)
                    },
                    "{target:?} literal {literal} fault {fault}"
                );
                if fault == 0 {
                    assert_eq!(
                        verified.admit_operations(
                            &context,
                            target,
                            &mut AdmissionBudget::new(
                                AdmissionLimits::new(10000, 1000, 6).unwrap()
                            )
                        ),
                        Ok(())
                    );
                    assert_eq!(
                        verified.admit_operations(
                            &context,
                            target,
                            &mut AdmissionBudget::new(
                                AdmissionLimits::new(10000, 1000, 5).unwrap()
                            )
                        ),
                        Err(AdmissionError::Limit(AdmissionLimit::Depth))
                    );
                }
            }
        }
    }
}

#[test]
fn packed_variant_projection_requires_the_matching_guard_and_exact_result() {
    use anvl_ssa::{
        Block, BlockId, Edge, EdgeId, Function, FunctionSignature, Instruction, Operation,
        Ownership, PatternShape, PatternStep, PureOperation, ResultDef, SsaLimits, SsaType,
        Terminator, ValueId, verify,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, symbol) = catalog(target);
        let context = graph.nominal_context().unwrap();
        let definition = graph.subject(&symbol).unwrap().clone();
        let boolean = CanonicalType::Primitive(PrimitiveType::Bool);
        for nested in [false, true] {
            let argument = if nested {
                CanonicalType::Array {
                    element: Box::new(boolean.clone()),
                    length: 2,
                }
            } else {
                boolean.clone()
            };
            for ordinal in 1..7 {
                for fault in [4, 0, 1, 2, 3] {
                    let nominal = SsaType::Language(CanonicalType::Nominal {
                        symbol: symbol.clone().into(),
                        arguments: Box::new([argument.clone()]),
                    });
                    let output = SsaType::Language(if fault == 2 {
                        CanonicalType::Primitive(PrimitiveType::U8)
                    } else if ordinal == 2 {
                        argument.clone()
                    } else {
                        CanonicalType::Tuple(
                            (0..[0, 0, 1, 2, 0, 1, 2][ordinal])
                                .map(|index| {
                                    if index == 0 {
                                        argument.clone()
                                    } else {
                                        boolean.clone()
                                    }
                                })
                                .collect::<Vec<_>>()
                                .into_boxed_slice(),
                        )
                    });
                    let result = SsaType::Language(boolean.clone());
                    let raw = Function::new(
                        definition.clone(),
                        FunctionSignature::new([nominal.clone()], result.clone()),
                        [],
                    )
                    .blocks([
                        Block::new(
                            BlockId::new(0),
                            [ResultDef::new(ValueId::new(0), nominal, Ownership::Copy)],
                            [Instruction::new(
                                [ResultDef::new(
                                    ValueId::new(1),
                                    result.clone(),
                                    Ownership::Copy,
                                )],
                                Operation::Pure {
                                    operation: PureOperation::PatternTest {
                                        pattern: PatternShape::Variant {
                                            definition: definition.clone(),
                                            variant_ordinal: ordinal as u32,
                                            payload: Some(Box::new(PatternShape::Wildcard)),
                                        },
                                    },
                                    arguments: Box::new([ValueId::new(0)]),
                                    result_type: result,
                                },
                                None,
                                None,
                            )],
                            Terminator::Branch {
                                condition: ValueId::new(1),
                                then_edge: Edge::new(
                                    EdgeId::new(0),
                                    BlockId::new(if fault == 1 { 2 } else { 1 }),
                                    [],
                                ),
                                else_edge: Edge::new(
                                    EdgeId::new(1),
                                    BlockId::new(if fault == 1 { 1 } else { 2 }),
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
                                    output.clone(),
                                    Ownership::Copy,
                                )],
                                Operation::Pure {
                                    operation: PureOperation::PatternProject {
                                        path: if fault == 4 {
                                            Box::new([
                                                PatternStep::VariantPayload,
                                                PatternStep::Tuple(u32::MAX),
                                            ])
                                        } else {
                                            Box::new([PatternStep::VariantPayload])
                                        },
                                    },
                                    arguments: Box::new([ValueId::new(0)]),
                                    result_type: output,
                                },
                                None,
                                None,
                            )],
                            Terminator::Return(ValueId::new(1)),
                        ),
                        Block::new(
                            BlockId::new(2),
                            [],
                            [],
                            if fault == 3 {
                                Terminator::Jump(Edge::new(EdgeId::new(2), BlockId::new(1), []))
                            } else {
                                Terminator::Return(ValueId::new(1))
                            },
                        ),
                    ]);
                    let verified = verify(
                        raw,
                        SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 100).unwrap(),
                    )
                    .unwrap();
                    assert_eq!(
                        verified.admit_operations(
                            &context,
                            target,
                            &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap())
                        ),
                        if fault == 0 {
                            Ok(())
                        } else {
                            Err(AdmissionError::TypeMismatch)
                        },
                        "{target:?} ordinal {ordinal} fault {fault}"
                    );
                    if fault == 0 {
                        // The search for the guard visits the projecting block,
                        // then the block before it and its test.
                        let nodes = [0, 31, 34, 38, 31, 35, 38][ordinal]
                            + if nested {
                                if matches!(ordinal, 1 | 4) {
                                    2
                                } else if ordinal == 2 {
                                    6
                                } else {
                                    5
                                }
                            } else {
                                0
                            };
                        let depth =
                            if matches!(ordinal, 1 | 2 | 4) { 2 } else { 3 } + usize::from(nested);
                        for (limits, expected) in [
                            (AdmissionLimits::new(nodes, 100, depth).unwrap(), Ok(())),
                            (
                                AdmissionLimits::new(nodes - 1, 100, depth).unwrap(),
                                Err(AdmissionError::Limit(AdmissionLimit::Nodes)),
                            ),
                            (
                                AdmissionLimits::new(1000, 100, depth - 1).unwrap(),
                                Err(AdmissionError::Limit(AdmissionLimit::Depth)),
                            ),
                        ] {
                            assert_eq!(
                                verified.admit_operations(
                                    &context,
                                    target,
                                    &mut AdmissionBudget::new(limits)
                                ),
                                expected,
                                "{target:?} ordinal {ordinal} nested {nested}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn ssa_variant_construction_requires_checked_identity_and_payload_types() {
    use anvl_ssa::{
        Block, BlockId, Function, FunctionSignature, Instruction, Operation, Ownership,
        PureOperation, ResultDef, SsaLimits, SsaType, Terminator, ValueId, verify,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, symbol) = catalog(target);
        let context = graph.nominal_context().unwrap();
        let definition = graph.subject(&symbol).unwrap().clone();
        let boolean = CanonicalType::Primitive(PrimitiveType::Bool);
        for ordinal in 0..7 {
            for fault in [1, 2, 3, 4, 5, 6, 0] {
                let result = SsaType::Language(CanonicalType::Nominal {
                    symbol: symbol.clone().into(),
                    arguments: Box::new([boolean.clone()]),
                });
                let field = if fault == 3 {
                    CanonicalType::Primitive(PrimitiveType::U8)
                } else {
                    boolean.clone()
                };
                let payload = match ordinal {
                    0 => None,
                    2 => Some(field),
                    _ => Some(CanonicalType::Tuple(
                        vec![field; [0, 0, 1, 2, 0, 1, 2][ordinal]].into_boxed_slice(),
                    )),
                };
                let payload = match fault {
                    4 => {
                        if ordinal == 0 {
                            Some(boolean.clone())
                        } else {
                            None
                        }
                    }
                    5 => Some(if ordinal == 2 {
                        CanonicalType::Tuple(Box::new([boolean.clone()]))
                    } else {
                        boolean.clone()
                    }),
                    6 => Some(CanonicalType::Tuple(
                        vec![boolean.clone(); 3].into_boxed_slice(),
                    )),
                    _ => payload,
                };
                let parameters = payload
                    .clone()
                    .into_iter()
                    .map(SsaType::Language)
                    .collect::<Vec<_>>();
                let output = ValueId::new(parameters.len() as u32);
                let raw = Function::new(
                    definition.clone(),
                    FunctionSignature::new(parameters.clone(), result.clone()),
                    [],
                )
                .blocks([Block::new(
                    BlockId::new(0),
                    parameters.into_iter().enumerate().map(|(id, ty)| {
                        ResultDef::new(ValueId::new(id as u32), ty, Ownership::Copy)
                    }),
                    [Instruction::new(
                        [ResultDef::new(output, result.clone(), Ownership::Copy)],
                        Operation::Pure {
                            operation: PureOperation::ConstructVariant {
                                definition: if fault == 1 {
                                    DigestDescriptor::parse(
                                        "anvl-digest/1",
                                        "definition-v2",
                                        "sha256",
                                        &"0".repeat(64),
                                    )
                                    .unwrap()
                                } else {
                                    definition.clone()
                                },
                                variant_ordinal: if fault == 2 { u32::MAX } else { ordinal as u32 },
                            },
                            arguments: payload
                                .iter()
                                .map(|_| ValueId::new(0))
                                .collect::<Vec<_>>()
                                .into_boxed_slice(),
                            result_type: result,
                        },
                        None,
                        None,
                    )],
                    Terminator::Return(output),
                )]);
                let verified = verify(
                    raw,
                    SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 100).unwrap(),
                )
                .unwrap();
                let valid = fault == 0 || (fault == 3 && matches!(ordinal, 0 | 1 | 4));
                assert_eq!(
                    verified.admit_operations(
                        &context,
                        target,
                        &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap())
                    ),
                    if valid {
                        Ok(())
                    } else {
                        Err(AdmissionError::TypeMismatch)
                    },
                    "{target:?} ordinal {ordinal} fault {fault}"
                );
                if fault == 0 {
                    let nodes = [8, 10, 13, 17, 10, 14, 17][ordinal];
                    let depth = if matches!(ordinal, 3 | 5 | 6) { 3 } else { 2 };
                    for (limits, expected) in [
                        (AdmissionLimits::new(nodes, 100, depth).unwrap(), Ok(())),
                        (
                            AdmissionLimits::new(nodes - 1, 100, depth).unwrap(),
                            Err(AdmissionError::Limit(AdmissionLimit::Nodes)),
                        ),
                        (
                            AdmissionLimits::new(1000, 100, depth - 1).unwrap(),
                            Err(AdmissionError::Limit(AdmissionLimit::Depth)),
                        ),
                        (
                            AdmissionLimits::new(1000, 1, 20).unwrap(),
                            Err(AdmissionError::Limit(AdmissionLimit::Instantiations)),
                        ),
                    ] {
                        assert_eq!(
                            verified.admit_operations(
                                &context,
                                target,
                                &mut AdmissionBudget::new(limits)
                            ),
                            expected,
                            "{target:?} ordinal {ordinal} budget"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn ssa_patterns_admit_every_approved_variant_payload_form() {
    use anvl_ssa::{PatternShape, PatternValue};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, symbol) = catalog(target);
        let definition = graph.subject(&symbol).unwrap().clone();
        for literal in [false, true] {
            for ordinal in 0..7 {
                let arity = [0, 0, 1, 2, 0, 1, 2][ordinal];
                let pattern = if literal {
                    let payload = match ordinal {
                        0 => None,
                        2 => Some(Box::new(PatternValue::Bool(true))),
                        _ => Some(Box::new(PatternValue::Tuple(
                            vec![PatternValue::Bool(true); arity].into_boxed_slice(),
                        ))),
                    };
                    PatternShape::Literal(PatternValue::Variant {
                        definition: definition.clone(),
                        variant_ordinal: ordinal as u32,
                        payload,
                    })
                } else {
                    let payload = match ordinal {
                        0 => None,
                        2 => Some(Box::new(PatternShape::Wildcard)),
                        _ => Some(Box::new(PatternShape::Tuple(
                            vec![PatternShape::Wildcard; arity].into_boxed_slice(),
                        ))),
                    };
                    PatternShape::Variant {
                        definition: definition.clone(),
                        variant_ordinal: ordinal as u32,
                        payload,
                    }
                };
                assert_eq!(
                    pattern_admit(
                        &graph,
                        &symbol,
                        target,
                        CanonicalType::Primitive(PrimitiveType::Bool),
                        pattern.clone(),
                        AdmissionLimits::new(1000, 100, 20).unwrap()
                    ),
                    Ok(()),
                    "{target:?} literal {literal} ordinal {ordinal}"
                );
                let nodes = [9, 10, 12, 15, 10, 13, 15][ordinal];
                for (fuel, expected) in [
                    (nodes, Ok(())),
                    (nodes - 1, Err(AdmissionError::Limit(AdmissionLimit::Nodes))),
                ] {
                    assert_eq!(
                        pattern_admit(
                            &graph,
                            &symbol,
                            target,
                            CanonicalType::Primitive(PrimitiveType::Bool),
                            pattern.clone(),
                            AdmissionLimits::new(fuel, 100, 20).unwrap()
                        ),
                        expected,
                        "{target:?} literal {literal} ordinal {ordinal} fuel {fuel}"
                    );
                }
            }
        }
    }
}

#[test]
fn packed_ssa_patterns_reject_malformed_fields_and_preserve_wildcards() {
    use anvl_ssa::{PatternShape, PatternValue};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, symbol) = catalog(target);
        let definition = graph.subject(&symbol).unwrap().clone();
        let wrap = |ordinal, payload| PatternShape::Variant {
            definition: definition.clone(),
            variant_ordinal: ordinal,
            payload,
        };
        let tuple = |fields: Vec<PatternShape>| {
            Some(Box::new(PatternShape::Tuple(fields.into_boxed_slice())))
        };
        let boolean = CanonicalType::Primitive(PrimitiveType::Bool);
        let bad = [
            wrap(0, tuple(vec![])),
            wrap(1, None),
            wrap(1, tuple(vec![PatternShape::Wildcard])),
            wrap(2, tuple(vec![PatternShape::Wildcard])),
            wrap(3, tuple(vec![PatternShape::Wildcard])),
            wrap(
                3,
                tuple(vec![
                    PatternShape::Wildcard,
                    PatternShape::Literal(PatternValue::Unit),
                ]),
            ),
            wrap(4, None),
            wrap(5, tuple(vec![])),
            wrap(
                5,
                Some(Box::new(PatternShape::Literal(PatternValue::Bool(true)))),
            ),
            wrap(
                5,
                Some(Box::new(PatternShape::Record {
                    definition: definition.clone(),
                    fields: Box::new([(0, PatternShape::Wildcard)]),
                })),
            ),
            wrap(6, tuple(vec![PatternShape::Wildcard; 3])),
            wrap(u32::MAX, tuple(vec![])),
            PatternShape::Variant {
                definition: DigestDescriptor::parse(
                    "anvl-digest/1",
                    "definition-v1",
                    "sha256",
                    &"0".repeat(64),
                )
                .unwrap(),
                variant_ordinal: 4,
                payload: tuple(vec![]),
            },
        ];
        for (index, pattern) in bad.into_iter().enumerate() {
            assert_eq!(
                pattern_admit(
                    &graph,
                    &symbol,
                    target,
                    boolean.clone(),
                    pattern,
                    AdmissionLimits::new(1000, 100, 20).unwrap()
                ),
                Err(AdmissionError::TypeMismatch),
                "{target:?} malformed {index}"
            );
        }
        for ordinal in 1..7 {
            let fuel = if ordinal == 2 { 12 } else { 10 };
            let pattern = wrap(ordinal, Some(Box::new(PatternShape::Wildcard)));
            assert_eq!(
                pattern_admit(
                    &graph,
                    &symbol,
                    target,
                    boolean.clone(),
                    pattern.clone(),
                    AdmissionLimits::new(fuel, 100, 2).unwrap()
                ),
                Ok(())
            );
            assert_eq!(
                pattern_admit(
                    &graph,
                    &symbol,
                    target,
                    boolean.clone(),
                    pattern,
                    AdmissionLimits::new(fuel - 1, 100, 2).unwrap()
                ),
                Err(AdmissionError::Limit(AdmissionLimit::Nodes))
            );
        }
        let nested = wrap(
            5,
            tuple(vec![PatternShape::Literal(PatternValue::Array(Box::new(
                [PatternValue::Bool(true), PatternValue::Bool(false)],
            )))]),
        );
        let argument = CanonicalType::Array {
            element: Box::new(boolean.clone()),
            length: 2,
        };
        assert_eq!(
            pattern_admit(
                &graph,
                &symbol,
                target,
                argument.clone(),
                nested.clone(),
                AdmissionLimits::new(19, 100, 4).unwrap()
            ),
            Ok(())
        );
        assert_eq!(
            pattern_admit(
                &graph,
                &symbol,
                target,
                argument.clone(),
                nested.clone(),
                AdmissionLimits::new(18, 100, 4).unwrap()
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Nodes))
        );
        assert_eq!(
            pattern_admit(
                &graph,
                &symbol,
                target,
                argument,
                nested,
                AdmissionLimits::new(1000, 100, 3).unwrap()
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Depth))
        );
        for (fuel, expected) in [
            (9, Err(AdmissionError::Limit(AdmissionLimit::Nodes))),
            (10, Err(AdmissionError::TypeMismatch)),
        ] {
            assert_eq!(
                pattern_admit(
                    &graph,
                    &symbol,
                    target,
                    boolean.clone(),
                    wrap(4, Some(Box::new(PatternShape::Literal(PatternValue::Unit)))),
                    AdmissionLimits::new(fuel, 100, 20).unwrap()
                ),
                expected
            );
        }
        let byte = PatternShape::Literal(PatternValue::Unsigned { width: 8, value: 7 });
        let flag = PatternShape::Literal(PatternValue::Bool(true));
        assert_eq!(
            pattern_admit(
                &graph,
                &symbol,
                target,
                CanonicalType::Primitive(PrimitiveType::U8),
                wrap(6, tuple(vec![byte.clone(), flag.clone()])),
                AdmissionLimits::new(1000, 100, 20).unwrap()
            ),
            Ok(())
        );
        assert_eq!(
            pattern_admit(
                &graph,
                &symbol,
                target,
                CanonicalType::Primitive(PrimitiveType::U8),
                wrap(6, tuple(vec![flag, byte])),
                AdmissionLimits::new(1000, 100, 20).unwrap()
            ),
            Err(AdmissionError::TypeMismatch)
        );
    }
}

fn catalog(target: TargetPointerWidth) -> (BuildGraph, String) {
    use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
    use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
    use anvl_type::{CheckMode, ConstConfig, PatternConfig, TypeLimits, check_modules};
    let source = SourceText::new(b"module main; struct Cell<T> { value: T, } enum Sample<T> { Unit, Empty(), One(T), Many(T, bool), EmptyRecord {}, OneRecord { field: T, }, ManyRecord { first: T, second: bool, }, }".to_vec());
    let lexical = lex(&source, LexLimits::new(65536)).unwrap();
    let parsed = parse(
        &source,
        &lexical,
        ParseLimits::new(100000, 100000, 256, TreeLimits::new(65536, 100000, 256)),
    )
    .unwrap();
    assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
    let inputs = [ModuleInput::new("pkg:test", "main", &parsed)];
    let resolved = resolve_graph(&inputs, ResolveLimits::new(1, 64, 0, 100000, 64, 65536)).unwrap();
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(128, 100000, 1024, 4096, 128, 4096, 65536).unwrap(),
        CheckMode::Build,
        ConstConfig::core0(u16::from(target.bits())).unwrap(),
        PatternConfig::core0(),
    )
    .unwrap();
    assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
    let digest = |domain, hash: &str| {
        DigestDescriptor::parse(
            "anvl-digest/1",
            domain,
            "sha256",
            hash.strip_prefix("sha256:").unwrap(),
        )
        .unwrap()
    };
    let authority = HashContext::new(
        anvl_spec::EDITION,
        "anvl-semantic/1",
        digest("anvl-rule-set-v1", anvl_spec::RULE_SET_HASH),
        digest(
            "anvl-semantic-configuration-v1",
            anvl_spec::SEMANTIC_CONFIGURATION_HASH,
        ),
    )
    .unwrap();
    let graph = materialize_checked_modules(
        &inputs,
        &resolved,
        &checked,
        authority,
        SemanticLimits::new(
            64, 512, 2048, 65536, 512, 2048, 64, 2048, 262144, 262144, 128, 128, 512, 524288,
        )
        .unwrap(),
        u16::from(target.bits()),
        1,
    )
    .unwrap();
    (
        graph,
        resolved.modules()[0].symbol("Sample").unwrap().id().into(),
    )
}

#[test]
fn every_approved_variant_form_admits_exact_packing() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, symbol) = catalog(target);
        let context = graph.nominal_context().unwrap();
        let definition = graph.subject(&symbol).unwrap().clone();
        let ty = CanonicalType::Nominal {
            symbol: symbol.into(),
            arguments: Box::new([CanonicalType::Primitive(PrimitiveType::Bool)]),
        };
        let tuple = |values: Vec<RuntimeValue>| {
            Some(Box::new(RuntimeValue::Tuple(values.into_boxed_slice())))
        };
        let cases = [
            (0, None),
            (1, tuple(vec![])),
            (2, Some(Box::new(RuntimeValue::Bool(true)))),
            (
                3,
                tuple(vec![RuntimeValue::Bool(true), RuntimeValue::Bool(false)]),
            ),
            (4, tuple(vec![])),
            (5, tuple(vec![RuntimeValue::Bool(true)])),
            (
                6,
                tuple(vec![RuntimeValue::Bool(true), RuntimeValue::Bool(false)]),
            ),
        ];
        for (ordinal, payload) in cases {
            let value = RuntimeValue::Variant {
                definition: definition.clone(),
                variant_ordinal: ordinal,
                payload,
            };
            let result = ValidatedValue::from_untyped(
                value.clone(),
                ty.clone(),
                context.clone(),
                target,
                &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap()),
            );
            assert!(result.is_ok(), "{target:?} ordinal {ordinal}: {result:?}");
            assert_eq!(result.unwrap().payload(), &value);
            // Closed Sample<bool> takes two type visits and one enclosing value.
            // Packed tuples add one container; T adds two substitution visits
            // plus its value, while the concrete bool adds one plus its value.
            let nodes = [3, 4, 6, 9, 4, 7, 9][ordinal as usize];
            for (fuel, expected) in [
                (nodes, Ok(())),
                (nodes - 1, Err(AdmissionError::Limit(AdmissionLimit::Nodes))),
            ] {
                assert_eq!(
                    ValidatedValue::from_untyped(
                        value.clone(),
                        ty.clone(),
                        context.clone(),
                        target,
                        &mut AdmissionBudget::new(AdmissionLimits::new(fuel, 100, 20).unwrap())
                    )
                    .map(|_| ()),
                    expected,
                    "{target:?} ordinal {ordinal} fuel {fuel}"
                );
            }
            let depth = if matches!(ordinal, 3 | 5 | 6) { 3 } else { 2 };
            assert!(
                ValidatedValue::from_untyped(
                    value.clone(),
                    ty.clone(),
                    context.clone(),
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, depth).unwrap())
                )
                .is_ok()
            );
            assert_eq!(
                ValidatedValue::from_untyped(
                    value,
                    ty.clone(),
                    context.clone(),
                    target,
                    &mut AdmissionBudget::new(AdmissionLimits::new(1000, 100, depth - 1).unwrap())
                )
                .map(|_| ()),
                Err(AdmissionError::Limit(AdmissionLimit::Depth))
            );
        }
    }
}

#[test]
fn packed_variants_reject_wrong_shapes_and_validate_nested_generic_fields() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (graph, symbol) = catalog(target);
        let context = graph.nominal_context().unwrap();
        let definition = graph.subject(&symbol).unwrap().clone();
        let root = |argument| CanonicalType::Nominal {
            symbol: symbol.clone().into(),
            arguments: Box::new([argument]),
        };
        let bool_ty = CanonicalType::Primitive(PrimitiveType::Bool);
        let wrap = |ordinal, payload| RuntimeValue::Variant {
            definition: definition.clone(),
            variant_ordinal: ordinal,
            payload,
        };
        let tuple = |values: Vec<RuntimeValue>| {
            Some(Box::new(RuntimeValue::Tuple(values.into_boxed_slice())))
        };
        let check = |value, ty, limits| {
            ValidatedValue::from_untyped(
                value,
                ty,
                context.clone(),
                target,
                &mut AdmissionBudget::new(limits),
            )
            .map(|_| ())
        };
        let generous = || AdmissionLimits::new(1000, 100, 20).unwrap();
        // The container visit is charged before inspecting its runtime kind.
        for (nodes, expected) in [
            (3, Err(AdmissionError::Limit(AdmissionLimit::Nodes))),
            (4, Err(AdmissionError::TypeMismatch)),
        ] {
            assert_eq!(
                check(
                    wrap(4, Some(Box::new(RuntimeValue::Unit))),
                    root(bool_ty.clone()),
                    AdmissionLimits::new(nodes, 100, 20).unwrap()
                ),
                expected
            );
        }
        let malformed = vec![
            wrap(0, tuple(vec![])),
            wrap(1, None),
            wrap(1, Some(Box::new(RuntimeValue::Unit))),
            wrap(1, tuple(vec![RuntimeValue::Bool(true)])),
            wrap(2, tuple(vec![RuntimeValue::Bool(true)])),
            wrap(3, None),
            wrap(3, tuple(vec![RuntimeValue::Bool(true)])),
            wrap(3, tuple(vec![RuntimeValue::Bool(true), RuntimeValue::Unit])),
            wrap(4, None),
            wrap(4, Some(Box::new(RuntimeValue::Unit))),
            wrap(5, Some(Box::new(RuntimeValue::Bool(true)))),
            wrap(5, tuple(vec![])),
            wrap(5, tuple(vec![RuntimeValue::Unit])),
            wrap(
                6,
                tuple(vec![
                    RuntimeValue::Bool(true),
                    RuntimeValue::Bool(false),
                    RuntimeValue::Bool(true),
                ]),
            ),
            wrap(
                5,
                Some(Box::new(RuntimeValue::Record {
                    definition: definition.clone(),
                    fields: Box::new([RuntimeValue::Bool(true)]),
                })),
            ),
            wrap(u32::MAX, None),
            RuntimeValue::Variant {
                definition: DigestDescriptor::parse(
                    "anvl-digest/1",
                    "definition-v2",
                    "sha256",
                    &"0".repeat(64),
                )
                .unwrap(),
                variant_ordinal: 4,
                payload: tuple(vec![]),
            },
            RuntimeValue::Variant {
                definition: DigestDescriptor::parse(
                    "anvl-digest/1",
                    "definition-v1",
                    "sha256",
                    &"0".repeat(64),
                )
                .unwrap(),
                variant_ordinal: 4,
                payload: tuple(vec![]),
            },
        ];
        for (index, value) in malformed.into_iter().enumerate() {
            assert_eq!(
                check(value, root(bool_ty.clone()), generous()),
                Err(AdmissionError::TypeMismatch),
                "{target:?} malformed {index}"
            );
        }
        let byte = || RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7,
        };
        let byte_ty = CanonicalType::Primitive(PrimitiveType::U8);
        assert_eq!(
            check(
                wrap(6, tuple(vec![byte(), RuntimeValue::Bool(true)])),
                root(byte_ty.clone()),
                generous()
            ),
            Ok(())
        );
        assert_eq!(
            check(
                wrap(6, tuple(vec![RuntimeValue::Bool(true), byte()])),
                root(byte_ty),
                generous()
            ),
            Err(AdmissionError::TypeMismatch)
        );
        let nested_ty = root(CanonicalType::Array {
            element: Box::new(bool_ty),
            length: 2,
        });
        let nested = wrap(
            5,
            tuple(vec![RuntimeValue::Array(Box::new([
                RuntimeValue::Bool(true),
                RuntimeValue::Bool(false),
            ]))]),
        );
        assert_eq!(
            check(
                nested.clone(),
                nested_ty.clone(),
                AdmissionLimits::new(13, 100, 4).unwrap()
            ),
            Ok(())
        );
        assert_eq!(
            check(
                nested.clone(),
                nested_ty.clone(),
                AdmissionLimits::new(12, 100, 4).unwrap()
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Nodes))
        );
        assert_eq!(
            check(
                nested.clone(),
                nested_ty.clone(),
                AdmissionLimits::new(1000, 100, 3).unwrap()
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Depth))
        );
        assert_eq!(
            check(
                nested.clone(),
                nested_ty.clone(),
                AdmissionLimits::new(1000, 1, 20).unwrap()
            ),
            Err(AdmissionError::Limit(AdmissionLimit::Instantiations))
        );
        let other = if target == TargetPointerWidth::W32 {
            TargetPointerWidth::W64
        } else {
            TargetPointerWidth::W32
        };
        assert_eq!(
            ValidatedValue::from_untyped(
                nested,
                nested_ty,
                context.clone(),
                other,
                &mut AdmissionBudget::new(AdmissionLimits::new(1, 1, 1).unwrap())
            )
            .map(|_| ()),
            Err(AdmissionError::ContextMismatch)
        );
    }
}
