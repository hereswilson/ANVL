use anvl_runtime::{
    BinaryOperator, BinderId, CallArgument, CheckedPattern, DefinitionIndex,
    EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder, ExecutableNodeFacts,
    MatchArm, Parameter, ParameterMode, RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_semantic::{AccessTransition, DigestDescriptor, ValueCategory};
use anvl_ssa::{
    AccessMode, Block, BlockId, CheckedOperation, Constant, Edge, EdgeArgument, EdgeId, Function,
    FunctionSignature, Instruction, LoweringError, LoweringParameter, LoweringSignature, Operation,
    Ownership, PureOperation, ResultDef, SsaLimit, SsaLimits, SsaType, Terminator, ValueId,
    VerificationError, link_program, lower_definition, recompute_dominator_sets, verify,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};

fn ty(primitive: PrimitiveType) -> SsaType {
    SsaType::Language(CanonicalType::Primitive(primitive))
}

fn subject() -> DigestDescriptor {
    DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"11".repeat(32)).unwrap()
}

fn other_subject() -> DigestDescriptor {
    DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"22".repeat(32)).unwrap()
}

fn value(id: u32, ty: SsaType) -> ResultDef {
    ResultDef::new(ValueId::new(id), ty, Ownership::Copy)
}

fn constant(id: u32, constant: Constant) -> Instruction {
    Instruction::new(
        vec![value(id, constant.ssa_type())],
        Operation::Constant(constant),
        None,
        None,
    )
}

fn limits() -> SsaLimits {
    SsaLimits::new(32, 32, 64, 128, 64, 128, 256, 512, 128, 32).unwrap()
}

fn verify_error(function: Function) -> VerificationError {
    verify(function, limits()).unwrap_err()
}

#[test]
fn direct_verification_rejects_historical_definition_subjects() {
    for domain in [
        "definition-v1",
        "recursive-component-v1",
        "node-v1",
        "definition-v2",
    ] {
        let owner =
            DigestDescriptor::parse("anvl-digest/1", domain, "sha256", &"11".repeat(32)).unwrap();
        let function = Function::new(
            owner,
            FunctionSignature::new([], ty(PrimitiveType::Bool)),
            [],
        )
        .blocks([Block::new(
            BlockId::new(0),
            [],
            [constant(0, Constant::Bool(true))],
            Terminator::Return(ValueId::new(0)),
        )]);
        let result = verify(function, limits());
        if domain == "definition-v2" {
            assert!(result.is_ok());
        } else {
            assert_eq!(result.unwrap_err().code(), "SSA-SUBJECT", "{domain}");
        }
    }
}

#[test]
fn accepts_typed_block_arguments_and_distinct_same_target_edges() {
    let bool_ty = ty(PrimitiveType::Bool);
    let i32_ty = ty(PrimitiveType::I32);
    let function = Function::new(
        subject(),
        FunctionSignature::new(vec![bool_ty.clone()], i32_ty.clone()),
        [],
    )
    .blocks(vec![
        Block::new(
            BlockId::new(0),
            vec![value(0, bool_ty)],
            vec![
                constant(
                    1,
                    Constant::Signed {
                        width: 32,
                        value: 10,
                    },
                ),
                constant(
                    2,
                    Constant::Signed {
                        width: 32,
                        value: 20,
                    },
                ),
            ],
            Terminator::Branch {
                condition: ValueId::new(0),
                then_edge: Edge::new(
                    EdgeId::new(0),
                    BlockId::new(1),
                    vec![EdgeArgument::Value(ValueId::new(1))],
                ),
                else_edge: Edge::new(
                    EdgeId::new(1),
                    BlockId::new(1),
                    vec![EdgeArgument::Value(ValueId::new(2))],
                ),
            },
        ),
        Block::new(
            BlockId::new(1),
            vec![value(3, i32_ty)],
            [],
            Terminator::Return(ValueId::new(3)),
        ),
    ]);

    let verified = verify(function, limits()).unwrap();
    assert_eq!(verified.block_count(), 2);
    assert_eq!(verified.edge_count(), 2);
    assert_eq!(
        verified.immediate_dominator(BlockId::new(1)),
        Some(BlockId::new(0))
    );
}

#[test]
fn rejects_unknown_schema_before_graph_work() {
    let mut function = Function::new(
        subject(),
        FunctionSignature::new([], ty(PrimitiveType::I32)),
        [],
    );
    function.set_schema_unverified("anvl-core-ssa/999");
    assert_eq!(verify_error(function).code(), "SSA-VERSION");
}

#[test]
fn rejects_successor_arity_and_type_mismatches() {
    let i32_ty = ty(PrimitiveType::I32);
    let mut wrong_arity = Function::new(subject(), FunctionSignature::new([], i32_ty.clone()), [])
        .blocks(vec![
            Block::new(
                BlockId::new(0),
                [],
                vec![constant(0, Constant::Bool(true))],
                Terminator::Jump(Edge::new(EdgeId::new(0), BlockId::new(1), [])),
            ),
            Block::new(
                BlockId::new(1),
                vec![value(1, i32_ty.clone())],
                [],
                Terminator::Return(ValueId::new(1)),
            ),
        ]);
    assert_eq!(verify_error(wrong_arity.clone()).code(), "SSA-EDGE-ARITY");

    wrong_arity.blocks_mut()[0].set_terminator(Terminator::Jump(Edge::new(
        EdgeId::new(0),
        BlockId::new(1),
        [EdgeArgument::Value(ValueId::new(0))],
    )));
    assert_eq!(verify_error(wrong_arity).code(), "SSA-EDGE-TYPE");
}

#[test]
fn rejects_unreachable_blocks_and_non_dominating_uses() {
    let i32_ty = ty(PrimitiveType::I32);
    let unreachable = Function::new(subject(), FunctionSignature::new([], i32_ty.clone()), [])
        .blocks(vec![
            Block::new(
                BlockId::new(0),
                [],
                vec![constant(
                    0,
                    Constant::Signed {
                        width: 32,
                        value: 1,
                    },
                )],
                Terminator::Return(ValueId::new(0)),
            ),
            Block::new(
                BlockId::new(1),
                [],
                vec![constant(
                    1,
                    Constant::Signed {
                        width: 32,
                        value: 2,
                    },
                )],
                Terminator::Return(ValueId::new(1)),
            ),
        ]);
    assert_eq!(verify_error(unreachable).code(), "SSA-UNREACHABLE");

    let non_dominating = Function::new(
        subject(),
        FunctionSignature::new([ty(PrimitiveType::Bool)], i32_ty),
        [],
    )
    .blocks(vec![
        Block::new(
            BlockId::new(0),
            vec![value(0, ty(PrimitiveType::Bool))],
            [],
            Terminator::Branch {
                condition: ValueId::new(0),
                then_edge: Edge::new(EdgeId::new(0), BlockId::new(1), []),
                else_edge: Edge::new(EdgeId::new(1), BlockId::new(2), []),
            },
        ),
        Block::new(
            BlockId::new(1),
            [],
            vec![constant(
                1,
                Constant::Signed {
                    width: 32,
                    value: 1,
                },
            )],
            Terminator::Jump(Edge::new(EdgeId::new(2), BlockId::new(3), [])),
        ),
        Block::new(
            BlockId::new(2),
            [],
            [],
            Terminator::Jump(Edge::new(EdgeId::new(3), BlockId::new(3), [])),
        ),
        Block::new(BlockId::new(3), [], [], Terminator::Return(ValueId::new(1))),
    ]);
    assert_eq!(verify_error(non_dominating).code(), "SSA-DOMINANCE");
}

#[test]
fn rejects_same_block_use_before_definition() {
    let i32_ty = ty(PrimitiveType::I32);
    let function =
        Function::new(subject(), FunctionSignature::new([], i32_ty.clone()), []).blocks(vec![
            Block::new(
                BlockId::new(0),
                [],
                vec![
                    Instruction::new(
                        vec![value(0, i32_ty)],
                        Operation::Copy {
                            value: ValueId::new(1),
                        },
                        None,
                        None,
                    ),
                    constant(
                        1,
                        Constant::Signed {
                            width: 32,
                            value: 1,
                        },
                    ),
                ],
                Terminator::Return(ValueId::new(0)),
            ),
        ]);
    assert_eq!(verify_error(function).code(), "SSA-ORDER");
}

#[test]
fn recomputes_effects_and_rejects_underdeclaration() {
    let function = Function::new(
        subject(),
        FunctionSignature::new([], ty(PrimitiveType::Unit)),
        [],
    )
    .blocks(vec![Block::new(
        BlockId::new(0),
        [],
        vec![Instruction::new(
            vec![value(0, ty(PrimitiveType::Unit))],
            Operation::HostCall {
                capability: "console".into(),
                operation: "write".into(),
                arguments: Box::new([]),
                result_type: ty(PrimitiveType::Unit),
                effect: Effect::Io,
            },
            Some(anvl_runtime::NodeSubject::new(subject(), 0)),
            Some(7),
        )],
        Terminator::Return(ValueId::new(0)),
    )]);
    assert_eq!(verify_error(function).code(), "SSA-EFFECT");
}

#[test]
fn reports_limit_exhaustion_as_incomplete_not_invalid() {
    let function = Function::new(
        subject(),
        FunctionSignature::new([], ty(PrimitiveType::I32)),
        [],
    )
    .blocks(vec![Block::new(
        BlockId::new(0),
        [],
        vec![constant(
            0,
            Constant::Signed {
                width: 32,
                value: 1,
            },
        )],
        Terminator::Return(ValueId::new(0)),
    )]);
    let tiny = SsaLimits::new(1, 1, 1, 1, 1, 1, 1, 1, 1, 1).unwrap();
    assert_eq!(
        verify(function, tiny).unwrap_err(),
        VerificationError::Incomplete(SsaLimit::PathWork)
    );
}

#[test]
fn checked_arithmetic_has_immediate_success_and_panic_edges() {
    let i32_ty = ty(PrimitiveType::I32);
    let function = Function::new(
        subject(),
        FunctionSignature::new([], i32_ty.clone()),
        [Effect::Panic],
    )
    .blocks(vec![
        Block::new(
            BlockId::new(0),
            [],
            vec![
                constant(
                    0,
                    Constant::Signed {
                        width: 32,
                        value: 1,
                    },
                ),
                constant(
                    1,
                    Constant::Signed {
                        width: 32,
                        value: 2,
                    },
                ),
                Instruction::new(
                    [value(2, SsaType::Checked(Box::new(i32_ty.clone())))],
                    Operation::Checked {
                        operation: CheckedOperation::Binary(BinaryOperator::Add),
                        arguments: Box::new([ValueId::new(0), ValueId::new(1)]),
                        argument_modes: Box::new([]),
                        access_tokens: Box::new([]),
                        result_type: i32_ty.clone(),
                        result_ownership: Ownership::Copy,
                    },
                    Some(anvl_runtime::NodeSubject::new(subject(), 2)),
                    Some(2),
                ),
            ],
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
            [value(3, i32_ty.clone())],
            [],
            Terminator::Return(ValueId::new(3)),
        ),
        Block::new(
            BlockId::new(2),
            [value(4, SsaType::PanicInfo)],
            [],
            Terminator::Panic(ValueId::new(4)),
        ),
    ]);

    assert!(verify(function.clone(), limits()).is_ok());
    let mut malformed = function;
    malformed.blocks_mut()[0].set_terminator(Terminator::Jump(Edge::new(
        EdgeId::new(0),
        BlockId::new(1),
        [EdgeArgument::CheckedSuccess(ValueId::new(2))],
    )));
    assert_eq!(verify_error(malformed).code(), "SSA-CHECKED-CONTROL");
}

#[test]
fn enforces_affine_move_drop_and_copy_rules() {
    let text = ty(PrimitiveType::Text);
    let affine = ResultDef::new(ValueId::new(0), text.clone(), Ownership::Affine);
    let copied = Function::new(
        subject(),
        FunctionSignature::new([text.clone()], text.clone()),
        [],
    )
    .blocks(vec![Block::new(
        BlockId::new(0),
        [affine.clone()],
        [Instruction::new(
            [ResultDef::new(
                ValueId::new(1),
                text.clone(),
                Ownership::Affine,
            )],
            Operation::Copy {
                value: ValueId::new(0),
            },
            None,
            None,
        )],
        Terminator::Return(ValueId::new(1)),
    )]);
    assert_eq!(verify_error(copied).code(), "SSA-OWNERSHIP");

    let moved_twice = Function::new(
        subject(),
        FunctionSignature::new([text.clone()], text.clone()),
        [],
    )
    .blocks(vec![Block::new(
        BlockId::new(0),
        [affine],
        [
            Instruction::new(
                [ResultDef::new(
                    ValueId::new(1),
                    text.clone(),
                    Ownership::Affine,
                )],
                Operation::Move {
                    value: ValueId::new(0),
                },
                None,
                None,
            ),
            Instruction::new(
                [ResultDef::new(
                    ValueId::new(2),
                    text.clone(),
                    Ownership::Affine,
                )],
                Operation::Move {
                    value: ValueId::new(0),
                },
                None,
                None,
            ),
        ],
        Terminator::Return(ValueId::new(2)),
    )]);
    assert_eq!(verify_error(moved_twice).code(), "SSA-OWNERSHIP");

    let moved_once = Function::new(
        subject(),
        FunctionSignature::new([text.clone()], text.clone()),
        [],
    )
    .blocks(vec![Block::new(
        BlockId::new(0),
        [ResultDef::new(
            ValueId::new(0),
            text.clone(),
            Ownership::Affine,
        )],
        [Instruction::new(
            [ResultDef::new(ValueId::new(1), text, Ownership::Affine)],
            Operation::Move {
                value: ValueId::new(0),
            },
            None,
            None,
        )],
        Terminator::Return(ValueId::new(1)),
    )]);
    assert!(verify(moved_once, limits()).is_ok());
}

#[test]
fn access_tokens_must_end_before_control_leaves_the_block() {
    let i32_ty = ty(PrimitiveType::I32);
    let open_access = Function::new(
        subject(),
        FunctionSignature::new([i32_ty.clone()], i32_ty.clone()),
        [],
    )
    .blocks(vec![Block::new(
        BlockId::new(0),
        [value(0, i32_ty)],
        [Instruction::new(
            [ResultDef::new(
                ValueId::new(1),
                SsaType::AccessToken,
                Ownership::Affine,
            )],
            Operation::BeginAccess {
                root: ValueId::new(0),
                mode: AccessMode::Inout,
            },
            Some(anvl_runtime::NodeSubject::new(subject(), 0)),
            Some(0),
        )],
        Terminator::Return(ValueId::new(0)),
    )]);
    assert_eq!(verify_error(open_access).code(), "SSA-ACCESS");
}

#[test]
fn pattern_loans_require_a_matching_live_read_token_and_cannot_escape() {
    for fault in 0..5 {
        let text = ty(PrimitiveType::Text);
        let mut instructions = vec![
            Instruction::new(
                [ResultDef::new(
                    ValueId::new(1),
                    SsaType::AccessToken,
                    Ownership::Affine,
                )],
                Operation::BeginAccess {
                    root: ValueId::new(0),
                    mode: if fault == 1 {
                        AccessMode::Inout
                    } else {
                        AccessMode::Read
                    },
                },
                Some(anvl_runtime::NodeSubject::new(subject(), 0)),
                None,
            ),
            Instruction::new(
                [ResultDef::new(
                    ValueId::new(2),
                    text.clone(),
                    Ownership::Affine,
                )],
                Operation::Pure {
                    operation: PureOperation::PatternBorrow { path: Box::new([]) },
                    arguments: Box::new([ValueId::new(0), ValueId::new(1)]),
                    result_type: text.clone(),
                },
                None,
                None,
            ),
        ];
        if fault == 2 {
            instructions.push(Instruction::new(
                [],
                Operation::EndAccess {
                    token: ValueId::new(1),
                },
                None,
                None,
            ));
            instructions.push(Instruction::new(
                [],
                Operation::Drop {
                    value: ValueId::new(0),
                },
                None,
                None,
            ));
            let function = Function::new(
                subject(),
                FunctionSignature::new([text.clone()], text.clone()),
                [],
            )
            .blocks([Block::new(
                BlockId::new(0),
                [ResultDef::new(ValueId::new(0), text, Ownership::Affine)],
                instructions,
                Terminator::Return(ValueId::new(2)),
            )]);
            assert_eq!(verify_error(function).code(), "SSA-ACCESS");
            continue;
        }
        if fault == 3 {
            instructions.push(Instruction::new(
                [ResultDef::new(
                    ValueId::new(3),
                    text.clone(),
                    Ownership::Affine,
                )],
                Operation::Move {
                    value: ValueId::new(2),
                },
                None,
                None,
            ));
        } else if fault == 4 {
            instructions.push(Instruction::new(
                [],
                Operation::Drop {
                    value: ValueId::new(0),
                },
                None,
                None,
            ));
        }
        instructions.push(Instruction::new(
            [],
            Operation::Drop {
                value: ValueId::new(2),
            },
            None,
            None,
        ));
        instructions.push(Instruction::new(
            [],
            Operation::EndAccess {
                token: ValueId::new(1),
            },
            None,
            None,
        ));
        let function = Function::new(
            subject(),
            FunctionSignature::new([text.clone()], text.clone()),
            [],
        )
        .blocks([Block::new(
            BlockId::new(0),
            [ResultDef::new(ValueId::new(0), text, Ownership::Affine)],
            instructions,
            Terminator::Return(ValueId::new(0)),
        )]);
        let result = verify(function, limits());
        if fault == 0 {
            result.unwrap();
        } else {
            assert_eq!(result.unwrap_err().code(), "SSA-ACCESS");
        }
    }
}

#[test]
fn transferred_access_tokens_keep_their_root_and_mode() {
    for first in [AccessMode::Read, AccessMode::Inout] {
        for second in [AccessMode::Read, AccessMode::Inout] {
            for next_root in [0, 1] {
                let boolean = ty(PrimitiveType::Bool);
                let function = Function::new(
                    subject(),
                    FunctionSignature::new([boolean.clone(), boolean.clone()], boolean.clone()),
                    [],
                )
                .blocks([
                    Block::new(
                        BlockId::new(0),
                        [value(0, boolean.clone()), value(1, boolean)],
                        [Instruction::new(
                            [ResultDef::new(
                                ValueId::new(2),
                                SsaType::AccessToken,
                                Ownership::Affine,
                            )],
                            Operation::BeginAccess {
                                root: ValueId::new(0),
                                mode: first,
                            },
                            Some(anvl_runtime::NodeSubject::new(subject(), 0)),
                            None,
                        )],
                        Terminator::Jump(Edge::new(
                            EdgeId::new(0),
                            BlockId::new(1),
                            [EdgeArgument::Value(ValueId::new(2))],
                        )),
                    ),
                    Block::new(
                        BlockId::new(1),
                        [ResultDef::new(
                            ValueId::new(3),
                            SsaType::AccessToken,
                            Ownership::Affine,
                        )],
                        [
                            Instruction::new(
                                [ResultDef::new(
                                    ValueId::new(4),
                                    SsaType::AccessToken,
                                    Ownership::Affine,
                                )],
                                Operation::BeginAccess {
                                    root: ValueId::new(next_root),
                                    mode: second,
                                },
                                Some(anvl_runtime::NodeSubject::new(subject(), 1)),
                                None,
                            ),
                            Instruction::new(
                                [],
                                Operation::EndAccess {
                                    token: ValueId::new(4),
                                },
                                None,
                                None,
                            ),
                            Instruction::new(
                                [],
                                Operation::EndAccess {
                                    token: ValueId::new(3),
                                },
                                None,
                                None,
                            ),
                        ],
                        Terminator::Return(ValueId::new(0)),
                    ),
                ]);
                let result = verify(function, limits());
                if next_root == 0 && (first == AccessMode::Inout || second == AccessMode::Inout) {
                    assert_eq!(result.unwrap_err().code(), "SSA-ACCESS");
                } else {
                    result.expect("shared reads and distinct roots remain valid after transfer");
                }
            }
        }
    }
}

#[test]
fn access_origin_loops_terminate_and_end_access_releases_transferred_facts() {
    for overlap in [false, true] {
        let boolean = ty(PrimitiveType::Bool);
        let begin = Instruction::new(
            [ResultDef::new(
                ValueId::new(5),
                SsaType::AccessToken,
                Ownership::Affine,
            )],
            Operation::BeginAccess {
                root: ValueId::new(1),
                mode: AccessMode::Inout,
            },
            Some(anvl_runtime::NodeSubject::new(subject(), 1)),
            None,
        );
        let end = Instruction::new(
            [],
            Operation::EndAccess {
                token: ValueId::new(4),
            },
            None,
            None,
        );
        let function = Function::new(
            subject(),
            FunctionSignature::new([boolean.clone(), boolean.clone()], boolean.clone()),
            [],
        )
        .blocks([
            Block::new(
                BlockId::new(0),
                [value(0, boolean.clone()), value(1, boolean)],
                [Instruction::new(
                    [ResultDef::new(
                        ValueId::new(2),
                        SsaType::AccessToken,
                        Ownership::Affine,
                    )],
                    Operation::BeginAccess {
                        root: ValueId::new(1),
                        mode: AccessMode::Inout,
                    },
                    Some(anvl_runtime::NodeSubject::new(subject(), 0)),
                    None,
                )],
                Terminator::Jump(Edge::new(
                    EdgeId::new(0),
                    BlockId::new(1),
                    [EdgeArgument::Value(ValueId::new(2))],
                )),
            ),
            Block::new(
                BlockId::new(1),
                [ResultDef::new(
                    ValueId::new(3),
                    SsaType::AccessToken,
                    Ownership::Affine,
                )],
                [],
                Terminator::Branch {
                    condition: ValueId::new(0),
                    then_edge: Edge::new(
                        EdgeId::new(1),
                        BlockId::new(1),
                        [EdgeArgument::Value(ValueId::new(3))],
                    ),
                    else_edge: Edge::new(
                        EdgeId::new(2),
                        BlockId::new(2),
                        [EdgeArgument::Value(ValueId::new(3))],
                    ),
                },
            ),
            Block::new(
                BlockId::new(2),
                [ResultDef::new(
                    ValueId::new(4),
                    SsaType::AccessToken,
                    Ownership::Affine,
                )],
                if overlap {
                    vec![begin, end]
                } else {
                    vec![end, begin]
                }
                .into_iter()
                .chain([Instruction::new(
                    [],
                    Operation::EndAccess {
                        token: ValueId::new(5),
                    },
                    None,
                    None,
                )]),
                Terminator::Return(ValueId::new(1)),
            ),
        ]);
        let result = verify(function, limits());
        if overlap {
            assert_eq!(result.unwrap_err().code(), "SSA-ACCESS");
        } else {
            result.expect("cyclic token forwarding remains valid when the old access ends first");
        }
    }
}

#[test]
fn access_origin_joins_check_each_incoming_root_without_merging_distinct_roots() {
    let begin = |id, root, mode| {
        Instruction::new(
            [ResultDef::new(
                ValueId::new(id),
                SsaType::AccessToken,
                Ownership::Affine,
            )],
            Operation::BeginAccess {
                root: ValueId::new(root),
                mode,
            },
            Some(anvl_runtime::NodeSubject::new(subject(), id)),
            None,
        )
    };
    for next_root in [0, 1] {
        let boolean = ty(PrimitiveType::Bool);
        let function = Function::new(
            subject(),
            FunctionSignature::new([boolean.clone(), boolean.clone()], boolean.clone()),
            [],
        )
        .blocks([
            Block::new(
                BlockId::new(0),
                [value(0, boolean.clone()), value(1, boolean)],
                [],
                Terminator::Branch {
                    condition: ValueId::new(0),
                    then_edge: Edge::new(EdgeId::new(0), BlockId::new(1), []),
                    else_edge: Edge::new(EdgeId::new(1), BlockId::new(2), []),
                },
            ),
            Block::new(
                BlockId::new(1),
                [],
                [begin(2, 0, AccessMode::Inout)],
                Terminator::Jump(Edge::new(
                    EdgeId::new(2),
                    BlockId::new(3),
                    [EdgeArgument::Value(ValueId::new(2))],
                )),
            ),
            Block::new(
                BlockId::new(2),
                [],
                [begin(3, 1, AccessMode::Read)],
                Terminator::Jump(Edge::new(
                    EdgeId::new(3),
                    BlockId::new(3),
                    [EdgeArgument::Value(ValueId::new(3))],
                )),
            ),
            Block::new(
                BlockId::new(3),
                [ResultDef::new(
                    ValueId::new(4),
                    SsaType::AccessToken,
                    Ownership::Affine,
                )],
                [
                    begin(5, next_root, AccessMode::Read),
                    Instruction::new(
                        [],
                        Operation::EndAccess {
                            token: ValueId::new(5),
                        },
                        None,
                        None,
                    ),
                    Instruction::new(
                        [],
                        Operation::EndAccess {
                            token: ValueId::new(4),
                        },
                        None,
                        None,
                    ),
                ],
                Terminator::Return(ValueId::new(1)),
            ),
        ]);
        let result = verify(function, limits());
        if next_root == 0 {
            assert_eq!(result.unwrap_err().code(), "SSA-ACCESS");
        } else {
            result.expect("only the read-origin root overlaps; the inout origin is distinct");
        }
    }
}

#[test]
fn independent_dominator_sets_match_production_idoms() {
    let bool_ty = ty(PrimitiveType::Bool);
    let i32_ty = ty(PrimitiveType::I32);
    let function = Function::new(
        subject(),
        FunctionSignature::new([bool_ty.clone()], i32_ty.clone()),
        [],
    )
    .blocks(vec![
        Block::new(
            BlockId::new(0),
            [value(0, bool_ty)],
            [],
            Terminator::Branch {
                condition: ValueId::new(0),
                then_edge: Edge::new(EdgeId::new(0), BlockId::new(1), []),
                else_edge: Edge::new(EdgeId::new(1), BlockId::new(2), []),
            },
        ),
        Block::new(
            BlockId::new(1),
            [],
            [constant(
                1,
                Constant::Signed {
                    width: 32,
                    value: 1,
                },
            )],
            Terminator::Jump(Edge::new(
                EdgeId::new(2),
                BlockId::new(3),
                [EdgeArgument::Value(ValueId::new(1))],
            )),
        ),
        Block::new(
            BlockId::new(2),
            [],
            [constant(
                2,
                Constant::Signed {
                    width: 32,
                    value: 2,
                },
            )],
            Terminator::Jump(Edge::new(
                EdgeId::new(3),
                BlockId::new(3),
                [EdgeArgument::Value(ValueId::new(2))],
            )),
        ),
        Block::new(
            BlockId::new(3),
            [value(3, i32_ty)],
            [],
            Terminator::Return(ValueId::new(3)),
        ),
    ]);
    let verified = verify(function, limits()).unwrap();
    let sets = recompute_dominator_sets(&verified, limits()).unwrap();
    assert_eq!(sets[0].as_ref(), [BlockId::new(0)]);
    assert_eq!(sets[3].as_ref(), [BlockId::new(0), BlockId::new(3)]);
}

#[test]
fn lowers_a_typed_tsg_if_deterministically_with_exact_subjects() {
    let owner = subject();
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = |primitive, provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            [],
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let condition = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, 0),
            SemanticOp::Literal(RuntimeValue::Bool(true)),
        )
        .unwrap();
    let then_node = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 1),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: anvl_runtime::IntegerWidth::W32,
                value: 10,
            }),
        )
        .unwrap();
    let else_node = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 2),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: anvl_runtime::IntegerWidth::W32,
                value: 20,
            }),
        )
        .unwrap();
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 3),
            SemanticOp::If {
                condition,
                then_node,
                else_node,
            },
        )
        .unwrap();
    let definition = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(definition).unwrap();
    let signature = LoweringSignature::new([], ty(PrimitiveType::I32), []);

    let first =
        lower_definition(&graph, DefinitionIndex::new(0), signature.clone(), limits()).unwrap();
    let second = lower_definition(&graph, DefinitionIndex::new(0), signature, limits()).unwrap();
    assert_eq!(first.block_count(), 4);
    assert_eq!(first.edge_count(), 4);
    assert_eq!(first.function(), second.function());
    assert_eq!(first.function().source_subjects().len(), 4);
    assert!(
        first
            .function()
            .blocks_ref()
            .iter()
            .flat_map(Block::instructions)
            .all(|instruction| instruction.semantic_subject().is_some())
    );
}

#[test]
fn nested_control_is_canonically_renumbered_by_final_block_order() {
    let owner = subject();
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = |primitive, provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            [],
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let outer_condition = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, 0),
            SemanticOp::Literal(RuntimeValue::Bool(true)),
        )
        .unwrap();
    let inner_condition = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, 1),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let mut integer = |value, provenance| {
        builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::I32, provenance),
                SemanticOp::Literal(RuntimeValue::Signed {
                    width: anvl_runtime::IntegerWidth::W32,
                    value,
                }),
            )
            .unwrap()
    };
    let one = integer(1, 2);
    let two = integer(2, 3);
    let three = integer(3, 4);
    let inner = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 5),
            SemanticOp::If {
                condition: inner_condition,
                then_node: one,
                else_node: two,
            },
        )
        .unwrap();
    let outer = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 6),
            SemanticOp::If {
                condition: outer_condition,
                then_node: inner,
                else_node: three,
            },
        )
        .unwrap();
    let definition = builder
        .add_definition(ExecutableDefinition::new(owner, [], outer))
        .unwrap();
    let graph = builder.finish(definition).unwrap();

    let verified = lower_definition(
        &graph,
        DefinitionIndex::new(0),
        LoweringSignature::new([], ty(PrimitiveType::I32), []),
        limits(),
    )
    .unwrap();
    let ids = verified
        .function()
        .blocks_ref()
        .iter()
        .flat_map(|block| {
            block
                .parameters()
                .iter()
                .chain(block.instructions().iter().flat_map(Instruction::results))
        })
        .map(ResultDef::id)
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        (0..u32::try_from(ids.len()).unwrap())
            .map(ValueId::new)
            .collect::<Vec<_>>()
    );
}

#[test]
fn lowers_loop_break_to_header_and_exit_block_arguments() {
    let owner = subject();
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = |primitive, provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            [],
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let answer = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 0),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: anvl_runtime::IntegerWidth::W32,
                value: 42,
            }),
        )
        .unwrap();
    let broken = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 1),
            SemanticOp::Break(Some(answer)),
        )
        .unwrap();
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 2),
            SemanticOp::Loop { body: broken },
        )
        .unwrap();
    let definition = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(definition).unwrap();

    let verified = lower_definition(
        &graph,
        DefinitionIndex::new(0),
        LoweringSignature::new([], ty(PrimitiveType::I32), []),
        limits(),
    )
    .unwrap();
    assert_eq!(verified.block_count(), 3);
    assert_eq!(verified.edge_count(), 2);
    assert!(matches!(
        verified.function().blocks_ref()[0].terminator(),
        Terminator::Jump(_)
    ));
    assert!(matches!(
        verified.function().blocks_ref()[1].terminator(),
        Terminator::Jump(_)
    ));
}

#[test]
fn lowers_while_to_a_reachable_header_body_and_exit() {
    let owner = subject();
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = |primitive, provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            [],
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let condition = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, 0),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, 1),
            SemanticOp::Literal(RuntimeValue::Unit),
        )
        .unwrap();
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, 2),
            SemanticOp::While { condition, body },
        )
        .unwrap();
    let definition = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(definition).unwrap();

    let verified = lower_definition(
        &graph,
        DefinitionIndex::new(0),
        LoweringSignature::new([], ty(PrimitiveType::Unit), []),
        limits(),
    )
    .unwrap();
    assert_eq!(verified.block_count(), 4);
    assert_eq!(verified.edge_count(), 4);
}

#[test]
fn accepts_an_infinite_loop_scc_without_inventing_an_unreachable_exit() {
    let owner = subject();
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = |primitive, provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            [],
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let continued = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Never, 0),
            SemanticOp::Continue,
        )
        .unwrap();
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Never, 1),
            SemanticOp::Loop { body: continued },
        )
        .unwrap();
    let definition = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(definition).unwrap();

    let verified = lower_definition(
        &graph,
        DefinitionIndex::new(0),
        LoweringSignature::new([], ty(PrimitiveType::Never), []),
        limits(),
    )
    .unwrap();
    assert_eq!(verified.block_count(), 2);
    assert_eq!(verified.edge_count(), 2);
}

#[test]
fn sealed_lowering_creates_join_parameters_only_for_changed_locals() {
    let owner = subject();
    let binder = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = |primitive, provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            [],
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let condition = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, 0),
            SemanticOp::Literal(RuntimeValue::Bool(true)),
        )
        .unwrap();
    let mut integer = |value, provenance| {
        builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::I32, provenance),
                SemanticOp::Literal(RuntimeValue::Signed {
                    width: anvl_runtime::IntegerWidth::W32,
                    value,
                }),
            )
            .unwrap()
    };
    let one = integer(1, 1);
    let two = integer(2, 2);
    let write_one = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, 3),
            SemanticOp::LocalWrite {
                binder: binder.clone(),
                value: one,
            },
        )
        .unwrap();
    let write_two = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, 4),
            SemanticOp::LocalWrite {
                binder: binder.clone(),
                value: two,
            },
        )
        .unwrap();
    let choice = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, 5),
            SemanticOp::If {
                condition,
                then_node: write_one,
                else_node: write_two,
            },
        )
        .unwrap();
    let read = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 6),
            SemanticOp::LocalRead {
                binder: binder.clone(),
            },
        )
        .unwrap();
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 7),
            SemanticOp::Block {
                statements: Box::new([choice]),
                tail: Some(read),
            },
        )
        .unwrap();
    let definition = builder
        .add_definition(ExecutableDefinition::new(
            owner,
            [Parameter::new(binder.clone(), ParameterMode::Read)],
            root,
        ))
        .unwrap();
    let graph = builder.finish(definition).unwrap();

    let verified = lower_definition(
        &graph,
        DefinitionIndex::new(0),
        LoweringSignature::new(
            [LoweringParameter::new(
                binder,
                ty(PrimitiveType::I32),
                Ownership::Copy,
            )],
            ty(PrimitiveType::I32),
            [],
        ),
        limits(),
    )
    .unwrap();
    assert!(
        verified
            .function()
            .blocks_ref()
            .iter()
            .any(|block| block.parameters().len() == 2)
    );
}

#[test]
fn lowers_ordered_match_arms_to_explicit_tests_and_join_edges() {
    let owner = subject();
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = |primitive, provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            [],
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let scrutinee = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, 0),
            SemanticOp::Literal(RuntimeValue::Bool(true)),
        )
        .unwrap();
    let mut integer = |value, provenance| {
        builder
            .add_typed_node(
                owner.clone(),
                facts(PrimitiveType::I32, provenance),
                SemanticOp::Literal(RuntimeValue::Signed {
                    width: anvl_runtime::IntegerWidth::W32,
                    value,
                }),
            )
            .unwrap()
    };
    let one = integer(1, 1);
    let two = integer(2, 2);
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::I32, 3),
            SemanticOp::Match {
                scrutinee,
                arms: Box::new([
                    MatchArm::new(CheckedPattern::Literal(RuntimeValue::Bool(true)), None, one),
                    MatchArm::new(CheckedPattern::Wildcard, None, two),
                ]),
            },
        )
        .unwrap();
    let definition = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(definition).unwrap();

    let verified = lower_definition(
        &graph,
        DefinitionIndex::new(0),
        LoweringSignature::new([], ty(PrimitiveType::I32), []),
        limits(),
    )
    .unwrap();
    assert_eq!(verified.block_count(), 5);
    assert_eq!(verified.edge_count(), 5);
}

#[test]
fn inout_call_lowering_has_explicit_balanced_access_operations() {
    let callee_owner =
        DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"22".repeat(32))
            .unwrap();
    let entry_owner = subject();
    let callee_binder = BinderId::new(callee_owner.clone(), 0, 0);
    let entry_binder = BinderId::new(entry_owner.clone(), 0, 0);
    let facts = |primitive, provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            [],
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let callee_read = builder
        .add_typed_node(
            callee_owner.clone(),
            facts(PrimitiveType::I32, 0),
            SemanticOp::LocalRead {
                binder: callee_binder.clone(),
            },
        )
        .unwrap();
    let callee = builder
        .add_definition(ExecutableDefinition::new(
            callee_owner.clone(),
            [Parameter::new(callee_binder, ParameterMode::Inout)],
            callee_read,
        ))
        .unwrap();
    let entry_read = builder
        .add_typed_node(
            entry_owner.clone(),
            facts(PrimitiveType::I32, 1),
            SemanticOp::LocalRead {
                binder: entry_binder.clone(),
            },
        )
        .unwrap();
    let call = builder
        .add_typed_node(
            entry_owner.clone(),
            facts(PrimitiveType::I32, 2),
            SemanticOp::Call {
                definition: callee,
                arguments: Box::new([CallArgument::new(
                    entry_read,
                    ParameterMode::Inout,
                    Some(entry_binder.clone()),
                )]),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(
            entry_owner,
            [Parameter::new(entry_binder.clone(), ParameterMode::Inout)],
            call,
        ))
        .unwrap();
    let graph = builder.finish(entry).unwrap();

    let verified = lower_definition(
        &graph,
        DefinitionIndex::new(1),
        LoweringSignature::new(
            [
                LoweringParameter::new(entry_binder, ty(PrimitiveType::I32), Ownership::Copy)
                    .with_mode(ParameterMode::Inout),
            ],
            ty(PrimitiveType::I32),
            [],
        ),
        limits(),
    )
    .unwrap();
    let operations = verified.function().blocks_ref()[0]
        .instructions()
        .iter()
        .map(Instruction::operation)
        .collect::<Vec<_>>();
    assert!(matches!(operations[0], Operation::BeginAccess { .. }));
    assert!(matches!(
        operations[1],
        Operation::Call { callee, .. } if callee == &callee_owner
    ));
    assert!(matches!(
        operations[2],
        Operation::CommitEntryInout { ordinal: 0, .. }
    ));
    assert!(matches!(operations[3], Operation::EndAccess { .. }));
}

#[test]
fn checked_call_transfers_access_tokens_to_both_cleanup_paths() {
    let i32_ty = ty(PrimitiveType::I32);
    let token = ResultDef::new(ValueId::new(1), SsaType::AccessToken, Ownership::Affine);
    let function = Function::new(
        subject(),
        FunctionSignature::new([i32_ty.clone()], i32_ty.clone()),
        [Effect::Panic],
    )
    .blocks(vec![
        Block::new(
            BlockId::new(0),
            [value(0, i32_ty.clone())],
            [
                Instruction::new(
                    [token],
                    Operation::BeginAccess {
                        root: ValueId::new(0),
                        mode: AccessMode::Inout,
                    },
                    Some(anvl_runtime::NodeSubject::new(subject(), 0)),
                    Some(0),
                ),
                Instruction::new(
                    [value(2, SsaType::Checked(Box::new(i32_ty.clone())))],
                    Operation::Checked {
                        operation: CheckedOperation::Call {
                            callee: subject(),
                            effects: Box::new([Effect::Panic]),
                        },
                        arguments: Box::new([ValueId::new(0)]),
                        argument_modes: Box::new([]),
                        access_tokens: Box::new([]),
                        result_type: i32_ty.clone(),
                        result_ownership: Ownership::Copy,
                    },
                    Some(anvl_runtime::NodeSubject::new(subject(), 1)),
                    Some(1),
                ),
            ],
            Terminator::CheckedSwitch {
                outcome: ValueId::new(2),
                success: Edge::new(
                    EdgeId::new(0),
                    BlockId::new(1),
                    [
                        EdgeArgument::CheckedSuccess(ValueId::new(2)),
                        EdgeArgument::Value(ValueId::new(1)),
                    ],
                ),
                panic: Edge::new(
                    EdgeId::new(1),
                    BlockId::new(2),
                    [
                        EdgeArgument::CheckedPanic(ValueId::new(2)),
                        EdgeArgument::Value(ValueId::new(1)),
                    ],
                ),
            },
        ),
        Block::new(
            BlockId::new(1),
            [
                value(3, i32_ty),
                ResultDef::new(ValueId::new(4), SsaType::AccessToken, Ownership::Affine),
            ],
            [Instruction::new(
                [],
                Operation::EndAccess {
                    token: ValueId::new(4),
                },
                Some(anvl_runtime::NodeSubject::new(subject(), 2)),
                Some(2),
            )],
            Terminator::Return(ValueId::new(3)),
        ),
        Block::new(
            BlockId::new(2),
            [
                value(5, SsaType::PanicInfo),
                ResultDef::new(ValueId::new(6), SsaType::AccessToken, Ownership::Affine),
            ],
            [Instruction::new(
                [],
                Operation::EndAccess {
                    token: ValueId::new(6),
                },
                Some(anvl_runtime::NodeSubject::new(subject(), 3)),
                Some(3),
            )],
            Terminator::Panic(ValueId::new(5)),
        ),
    ]);
    assert!(verify(function, limits()).is_ok());
}

#[test]
fn lowers_non_panicking_binary_operations_without_checked_control() {
    let owner = subject();
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = |primitive, effects, provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            effects,
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let left = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::F64, [], 0),
            SemanticOp::Literal(RuntimeValue::Float64(1.0_f64.to_bits())),
        )
        .unwrap();
    let right = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::F64, [], 1),
            SemanticOp::Literal(RuntimeValue::Float64(2.0_f64.to_bits())),
        )
        .unwrap();
    let add = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::F64, [], 2),
            SemanticOp::Binary {
                operator: BinaryOperator::Add,
                left,
                right,
            },
        )
        .unwrap();
    let definition = builder
        .add_definition(ExecutableDefinition::new(owner, [], add))
        .unwrap();
    let graph = builder.finish(definition).unwrap();

    let verified = lower_definition(
        &graph,
        definition,
        LoweringSignature::new([], ty(PrimitiveType::F64), []),
        limits(),
    )
    .unwrap();
    assert_eq!(verified.block_count(), 1);
    assert!(matches!(
        verified.function().blocks_ref()[0].instructions()[2].operation(),
        Operation::Pure {
            operation: PureOperation::Binary(BinaryOperator::Add),
            ..
        }
    ));
}

#[test]
fn only_an_integer_has_a_next_number() {
    for (operand, result, accepted) in [
        (PrimitiveType::U8, PrimitiveType::U8, true),
        (PrimitiveType::I128, PrimitiveType::I128, true),
        (PrimitiveType::Usize, PrimitiveType::Usize, true),
        (PrimitiveType::U8, PrimitiveType::U16, false),
        (PrimitiveType::Bool, PrimitiveType::Bool, false),
        (PrimitiveType::Char, PrimitiveType::Char, false),
        (PrimitiveType::F64, PrimitiveType::F64, false),
    ] {
        let function = Function::new(
            subject(),
            FunctionSignature::new([ty(operand)], ty(result))
                .with_parameter_metadata([ParameterMode::Read], [Ownership::Copy]),
            [],
        )
        .blocks([Block::new(
            BlockId::new(0),
            [value(0, ty(operand))],
            [Instruction::new(
                [value(1, ty(result))],
                Operation::Pure {
                    operation: PureOperation::Next,
                    arguments: Box::new([ValueId::new(0)]),
                    result_type: ty(result),
                },
                None,
                None,
            )],
            Terminator::Return(ValueId::new(1)),
        )]);
        let verified = verify(function, limits());
        assert_eq!(verified.is_ok(), accepted, "{operand:?} {result:?}");
    }
}

#[test]
fn rejects_duplicate_affine_transfer_on_one_edge() {
    let text = ty(PrimitiveType::Text);
    let unit = ty(PrimitiveType::Unit);
    let affine = |id| ResultDef::new(ValueId::new(id), text.clone(), Ownership::Affine);
    let function = Function::new(subject(), FunctionSignature::new([text.clone()], unit), [])
        .blocks([
            Block::new(
                BlockId::new(0),
                [affine(0)],
                [],
                Terminator::Jump(Edge::new(
                    EdgeId::new(0),
                    BlockId::new(1),
                    [
                        EdgeArgument::Value(ValueId::new(0)),
                        EdgeArgument::Value(ValueId::new(0)),
                    ],
                )),
            ),
            Block::new(
                BlockId::new(1),
                [affine(1), affine(2)],
                [
                    Instruction::new(
                        [],
                        Operation::Drop {
                            value: ValueId::new(1),
                        },
                        None,
                        None,
                    ),
                    Instruction::new(
                        [],
                        Operation::Drop {
                            value: ValueId::new(2),
                        },
                        None,
                        None,
                    ),
                    constant(3, Constant::Unit),
                ],
                Terminator::Return(ValueId::new(3)),
            ),
        ]);

    assert_eq!(verify_error(function).code(), "SSA-OWNERSHIP");
}

#[test]
fn source_subject_membership_respects_sparse_ordinals_and_order() {
    let owner = subject();
    let function = |ordinals: &[u32], ordinal| {
        Function::new(
            owner.clone(),
            FunctionSignature::new([], ty(PrimitiveType::Bool)),
            [],
        )
        .source_subjects_unverified(
            ordinals
                .iter()
                .map(|ordinal| anvl_runtime::NodeSubject::new(owner.clone(), *ordinal)),
        )
        .blocks([Block::new(
            BlockId::new(0),
            [],
            [Instruction::new(
                [value(0, ty(PrimitiveType::Bool))],
                Operation::Constant(Constant::Bool(true)),
                Some(anvl_runtime::NodeSubject::new(owner.clone(), ordinal)),
                None,
            )],
            Terminator::Return(ValueId::new(0)),
        )])
    };
    for ordinal in [2, 17, 100] {
        assert!(verify(function(&[2, 17, 100], ordinal), limits()).is_ok());
    }
    for ordinal in [0, 3, 18, 101] {
        assert_eq!(
            verify_error(function(&[2, 17, 100], ordinal)).code(),
            "SSA-SUBJECT"
        );
    }
    for ordinals in [&[2, 17, 17][..], &[17, 2, 100][..]] {
        assert_eq!(verify_error(function(ordinals, 17)).code(), "SSA-SUBJECT");
    }
}

#[test]
fn rejects_semantic_subjects_owned_by_another_definition() {
    let other =
        DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"22".repeat(32))
            .unwrap();
    let function = Function::new(
        subject(),
        FunctionSignature::new([], ty(PrimitiveType::Unit)),
        [Effect::Io],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [],
        [Instruction::new(
            [value(0, ty(PrimitiveType::Unit))],
            Operation::HostCall {
                capability: "console".into(),
                operation: "write".into(),
                arguments: Box::new([]),
                result_type: ty(PrimitiveType::Unit),
                effect: Effect::Io,
            },
            Some(anvl_runtime::NodeSubject::new(other, 0)),
            Some(0),
        )],
        Terminator::Return(ValueId::new(0)),
    )]);

    assert_eq!(verify_error(function).code(), "SSA-SUBJECT");
}

#[test]
fn rejects_excessive_recursive_lowering_depth_as_incomplete() {
    let owner = subject();
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let mut node = builder
        .add_typed_node(
            owner.clone(),
            ExecutableNodeFacts::new(
                CanonicalType::Primitive(PrimitiveType::Bool),
                [],
                ValueCategory::Value,
                AccessTransition::None,
                0,
            ),
            SemanticOp::Literal(RuntimeValue::Bool(true)),
        )
        .unwrap();
    for provenance in 1..=256 {
        node = builder
            .add_typed_node(
                owner.clone(),
                ExecutableNodeFacts::new(
                    CanonicalType::Primitive(PrimitiveType::Bool),
                    [],
                    ValueCategory::Value,
                    AccessTransition::None,
                    provenance,
                ),
                SemanticOp::Unary {
                    operator: anvl_runtime::UnaryOperator::LogicalNot,
                    operand: node,
                },
            )
            .unwrap();
    }
    let definition = builder
        .add_definition(ExecutableDefinition::new(owner, [], node))
        .unwrap();
    let graph = builder.finish(definition).unwrap();

    assert!(matches!(
        lower_definition(
            &graph,
            definition,
            LoweringSignature::new([], ty(PrimitiveType::Bool), []),
            limits(),
        ),
        Err(LoweringError::Verification(VerificationError::Incomplete(
            SsaLimit::Depth
        )))
    ));
}

#[test]
fn closed_program_rejects_an_unknown_exact_callee() {
    let owner = subject();
    let result_type = ty(PrimitiveType::Unit);
    let function = Function::new(
        owner.clone(),
        FunctionSignature::new([], result_type.clone()),
        [],
    )
    .source_subjects_unverified([anvl_runtime::NodeSubject::new(owner.clone(), 0)])
    .blocks([Block::new(
        BlockId::new(0),
        [],
        [Instruction::new(
            [value(0, result_type.clone())],
            Operation::Call {
                callee: other_subject(),
                arguments: Box::new([]),
                argument_modes: Box::new([]),
                access_tokens: Box::new([]),
                result_type,
                effects: Box::new([]),
            },
            Some(anvl_runtime::NodeSubject::new(owner.clone(), 0)),
            None,
        )],
        Terminator::Return(ValueId::new(0)),
    )]);
    let verified = verify(function, limits()).unwrap();

    assert!(matches!(
        link_program(owner, TargetPointerWidth::W64, None, [verified]),
        Err(LoweringError::Signature)
    ));
}

#[test]
fn call_modes_must_match_the_exact_callee_signature() {
    let caller_subject = subject();
    let callee_subject = other_subject();
    let integer = ty(PrimitiveType::I32);
    let callee = Function::new(
        callee_subject.clone(),
        FunctionSignature::new([integer.clone()], integer.clone())
            .with_parameter_metadata([ParameterMode::Inout], [Ownership::Copy]),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [value(0, integer.clone())],
        [],
        Terminator::ReturnWithInout {
            result: ValueId::new(0),
            inout: Box::new([ValueId::new(0)]),
        },
    )]);
    let caller = Function::new(
        caller_subject.clone(),
        FunctionSignature::new([integer.clone()], integer.clone())
            .with_parameter_metadata([ParameterMode::Read], [Ownership::Copy]),
        [],
    )
    .source_subjects_unverified([anvl_runtime::NodeSubject::new(caller_subject.clone(), 0)])
    .blocks([Block::new(
        BlockId::new(0),
        [value(0, integer.clone())],
        [Instruction::new(
            [value(1, integer.clone())],
            Operation::Call {
                callee: callee_subject,
                arguments: Box::new([ValueId::new(0)]),
                argument_modes: Box::new([ParameterMode::Read]),
                access_tokens: Box::new([None]),
                result_type: integer,
                effects: Box::new([]),
            },
            Some(anvl_runtime::NodeSubject::new(caller_subject.clone(), 0)),
            None,
        )],
        Terminator::Return(ValueId::new(1)),
    )]);
    let callee = verify(callee, limits()).unwrap();
    let caller = verify(caller, limits()).unwrap();

    assert!(matches!(
        link_program(
            caller_subject,
            TargetPointerWidth::W64,
            None,
            [caller, callee],
        ),
        Err(LoweringError::Signature)
    ));
}

#[test]
fn inout_call_requires_an_access_token_and_terminal_value() {
    let owner = subject();
    let integer = ty(PrimitiveType::I32);
    let missing_token = Function::new(
        owner.clone(),
        FunctionSignature::new([integer.clone()], integer.clone())
            .with_parameter_metadata([ParameterMode::Read], [Ownership::Copy]),
        [],
    )
    .source_subjects_unverified([anvl_runtime::NodeSubject::new(owner.clone(), 0)])
    .blocks([Block::new(
        BlockId::new(0),
        [value(0, integer.clone())],
        [Instruction::new(
            [value(1, integer.clone()), value(2, integer.clone())],
            Operation::Call {
                callee: other_subject(),
                arguments: Box::new([ValueId::new(0)]),
                argument_modes: Box::new([ParameterMode::Inout]),
                access_tokens: Box::new([None]),
                result_type: integer.clone(),
                effects: Box::new([]),
            },
            Some(anvl_runtime::NodeSubject::new(owner.clone(), 0)),
            None,
        )],
        Terminator::Return(ValueId::new(1)),
    )]);
    assert_eq!(verify_error(missing_token).code(), "SSA-OPERATION");

    let missing_terminal = Function::new(
        owner,
        FunctionSignature::new([integer.clone()], integer.clone())
            .with_parameter_metadata([ParameterMode::Inout], [Ownership::Copy]),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [value(0, integer)],
        [],
        Terminator::Return(ValueId::new(0)),
    )]);
    assert_eq!(verify_error(missing_terminal).code(), "SSA-SIGNATURE");
}

#[test]
fn panic_terminal_rejects_the_wrong_inout_values() {
    let owner = subject();
    let integer = ty(PrimitiveType::I32);
    // The wrong type, a copied value that cannot have been taken, and a
    // parameter that does not exist.
    for (inout, empty) in [
        (vec![ValueId::new(1)], vec![]),
        (vec![], vec![0]),
        (vec![], vec![1]),
    ] {
        let function = Function::new(
            owner.clone(),
            FunctionSignature::new([integer.clone()], integer.clone())
                .with_parameter_metadata([ParameterMode::Inout], [Ownership::Copy]),
            [Effect::Panic],
        )
        .source_subjects_unverified([anvl_runtime::NodeSubject::new(owner.clone(), 0)])
        .blocks([Block::new(
            BlockId::new(0),
            [value(0, integer.clone())],
            [
                Instruction::new(
                    [value(1, ty(PrimitiveType::Unit))],
                    Operation::Constant(Constant::Unit),
                    None,
                    None,
                ),
                Instruction::new(
                    [value(2, SsaType::PanicInfo)],
                    Operation::MakePanic {
                        payload: Some(anvl_runtime::PanicPayload::AssertionFailed),
                        message: None,
                    },
                    Some(anvl_runtime::NodeSubject::new(owner.clone(), 0)),
                    None,
                ),
            ],
            Terminator::PanicWithInout {
                info: ValueId::new(2),
                inout: inout.clone().into(),
                empty: empty.clone().into(),
            },
        )]);
        let code = verify_error(function).code();
        assert_eq!(code, "SSA-SIGNATURE", "{inout:?} {empty:?}");
    }
}

#[test]
fn entry_inout_commit_requires_a_valid_ordinal_and_type() {
    let owner = subject();
    let integer = ty(PrimitiveType::I32);
    let source = anvl_runtime::NodeSubject::new(owner.clone(), 0);
    let function = |instructions| {
        Function::new(
            owner.clone(),
            FunctionSignature::new([integer.clone()], integer.clone())
                .with_parameter_metadata([ParameterMode::Inout], [Ownership::Copy]),
            [],
        )
        .source_subjects_unverified([source.clone()])
        .blocks([Block::new(
            BlockId::new(0),
            [value(0, integer.clone())],
            instructions,
            Terminator::ReturnWithInout {
                result: ValueId::new(0),
                inout: Box::new([ValueId::new(0)]),
            },
        )])
    };

    let wrong_ordinal = function(vec![Instruction::new(
        [],
        Operation::CommitEntryInout {
            ordinal: 1,
            value: ValueId::new(0),
        },
        Some(source.clone()),
        None,
    )]);
    assert_eq!(verify_error(wrong_ordinal).code(), "SSA-OPERATION");

    let wrong_type = function(vec![
        constant(1, Constant::Unit),
        Instruction::new(
            [],
            Operation::CommitEntryInout {
                ordinal: 0,
                value: ValueId::new(1),
            },
            Some(source.clone()),
            None,
        ),
    ]);
    assert_eq!(verify_error(wrong_type).code(), "SSA-OPERATION");
}

#[test]
fn lowering_emits_affine_scope_cleanup_on_normal_and_panic_paths() {
    let owner = subject();
    let binder = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let facts = |primitive, effects: &[Effect], provenance| {
        ExecutableNodeFacts::new(
            CanonicalType::Primitive(primitive),
            effects.iter().copied(),
            ValueCategory::Value,
            AccessTransition::None,
            provenance,
        )
    };
    let initializer = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Text, &[], 0),
            SemanticOp::Literal(RuntimeValue::Text("owned".into())),
        )
        .unwrap();
    let condition = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Bool, &[], 1),
            SemanticOp::Literal(RuntimeValue::Bool(false)),
        )
        .unwrap();
    let assertion = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, &[Effect::Panic], 2),
            SemanticOp::Assert { condition },
        )
        .unwrap();
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts(PrimitiveType::Unit, &[Effect::Panic], 3),
            SemanticOp::Let {
                binder,
                initializer,
                body: assertion,
                affine: true,
            },
        )
        .unwrap();
    let definition = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = builder.finish(definition).unwrap();

    let verified = lower_definition(
        &graph,
        definition,
        LoweringSignature::new([], ty(PrimitiveType::Unit), [Effect::Panic]),
        limits(),
    )
    .unwrap();
    let drops = verified
        .function()
        .blocks_ref()
        .iter()
        .flat_map(Block::instructions)
        .filter(|instruction| matches!(instruction.operation(), Operation::Drop { .. }))
        .count();
    assert_eq!(drops, 2);
}

#[test]
fn rejects_affine_to_copy_edge_binding() {
    let text = ty(PrimitiveType::Text);
    let function = Function::new(
        subject(),
        FunctionSignature::new([text.clone()], text.clone()),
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
            [value(1, text)],
            [],
            Terminator::Return(ValueId::new(1)),
        ),
    ]);

    assert_eq!(verify_error(function).code(), "SSA-OWNERSHIP");
}

#[test]
fn validates_closed_sorted_switch_cases() {
    let integer = ty(PrimitiveType::I32);
    let function = Function::new(subject(), FunctionSignature::new([], integer.clone()), [])
        .blocks([
            Block::new(
                BlockId::new(0),
                [],
                [constant(
                    0,
                    Constant::Signed {
                        width: 32,
                        value: 1,
                    },
                )],
                Terminator::Switch {
                    scrutinee: ValueId::new(0),
                    cases: Box::new([
                        anvl_ssa::SwitchCase {
                            value: 1,
                            edge: Edge::new(EdgeId::new(0), BlockId::new(1), []),
                        },
                        anvl_ssa::SwitchCase {
                            value: 1,
                            edge: Edge::new(EdgeId::new(1), BlockId::new(1), []),
                        },
                    ]),
                    default: Edge::new(EdgeId::new(2), BlockId::new(1), []),
                },
            ),
            Block::new(
                BlockId::new(1),
                [],
                [constant(
                    1,
                    Constant::Signed {
                        width: 32,
                        value: 2,
                    },
                )],
                Terminator::Return(ValueId::new(1)),
            ),
        ]);

    assert_eq!(verify_error(function).code(), "SSA-SIGNATURE");
}

#[test]
fn malformed_public_graphs_return_errors_without_panicking() {
    let integer = ty(PrimitiveType::I32);
    let malformed = [
        Function::new(subject(), FunctionSignature::new([], integer.clone()), []),
        Function::new(subject(), FunctionSignature::new([], integer.clone()), []).blocks([
            Block::new(
                BlockId::new(7),
                [],
                [constant(
                    0,
                    Constant::Signed {
                        width: 32,
                        value: 0,
                    },
                )],
                Terminator::Return(ValueId::new(0)),
            ),
        ]),
        Function::new(subject(), FunctionSignature::new([], integer.clone()), []).blocks([
            Block::new(
                BlockId::new(0),
                [],
                [Instruction::new(
                    [],
                    Operation::Copy {
                        value: ValueId::new(0),
                    },
                    None,
                    None,
                )],
                Terminator::Return(ValueId::new(0)),
            ),
        ]),
        Function::new(subject(), FunctionSignature::new([], integer), []).blocks([Block::new(
            BlockId::new(0),
            [],
            [constant(
                0,
                Constant::Signed {
                    width: 32,
                    value: 0,
                },
            )],
            Terminator::Jump(Edge::new(EdgeId::new(0), BlockId::new(99), [])),
        )]),
    ];

    for function in malformed {
        let outcome = std::panic::catch_unwind(|| verify(function, limits()));
        assert!(outcome.is_ok());
        assert!(outcome.unwrap().is_err());
    }
}
