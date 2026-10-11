//! Qualification of Decision 0049's implemented raw-graph defenses.
//! These tests are not evidence of a preimplementation red campaign.

use anvl_runtime::{
    DefinitionIndex, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder,
    ExecutableNodeFacts, GraphError, IntegerWidth, Interpreter, InvalidInput, MachineInput,
    MachineLimits, Outcome, RuntimeValue, SemanticOp, TargetPointerWidth,
    validate_array_repeat_type,
};
use anvl_semantic::{
    AccessTransition, AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits,
    DigestDescriptor, ValueCategory,
};
use anvl_type::{CanonicalType, PrimitiveType};

fn array(element: CanonicalType, length: u64) -> CanonicalType {
    CanonicalType::Array {
        element: Box::new(element),
        length,
    }
}

fn budget(nodes: usize, depth: usize) -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(nodes, 1, depth).unwrap())
}

fn facts(ty: CanonicalType) -> ExecutableNodeFacts {
    ExecutableNodeFacts::new(ty, [], ValueCategory::Value, AccessTransition::None, 0)
}

fn byte() -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: 7,
    }
}

fn raw_repeat(
    value: RuntimeValue,
    seed_type: CanonicalType,
    length: u64,
    target: TargetPointerWidth,
) -> (ExecutableGraphBuilder, DefinitionIndex) {
    let owner =
        DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
            .unwrap();
    let mut builder =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
    let seed = builder
        .add_typed_node(
            owner.clone(),
            facts(seed_type.clone()),
            SemanticOp::Literal(value),
        )
        .unwrap();
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts(array(seed_type, length)),
            SemanticOp::ArrayRepeat { seed, length },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    (builder, entry)
}

#[test]
fn structural_copy_proof_accepts_primitives_and_nested_values_at_every_length() {
    let nested = CanonicalType::Tuple(
        vec![
            array(CanonicalType::Primitive(PrimitiveType::U8), 2),
            CanonicalType::Primitive(PrimitiveType::Bool),
            array(CanonicalType::Primitive(PrimitiveType::Unit), 0),
        ]
        .into_boxed_slice(),
    );
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for seed in [
            CanonicalType::Primitive(PrimitiveType::U8),
            CanonicalType::Primitive(PrimitiveType::Unit),
            nested.clone(),
        ] {
            for length in [0, 1, 3] {
                assert_eq!(
                    validate_array_repeat_type(
                        &array(seed.clone(), length),
                        &seed,
                        length,
                        None,
                        target,
                        &mut budget(32, 8),
                    ),
                    Ok(()),
                    "{target:?}, {seed:?}, N={length}",
                );
            }
        }
    }
}

#[test]
fn zero_or_one_length_does_not_bypass_affine_or_unproved_nominal_types() {
    let text = CanonicalType::Primitive(PrimitiveType::Text);
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for seed in [
            text.clone(),
            array(text.clone(), 0),
            CanonicalType::Nominal {
                symbol: "Unknown".into(),
                arguments: Box::new([]),
            },
        ] {
            for length in [0, 1, 3] {
                assert_eq!(
                    validate_array_repeat_type(
                        &array(seed.clone(), length),
                        &seed,
                        length,
                        None,
                        target,
                        &mut budget(32, 8),
                    ),
                    Err(AdmissionError::TypeMismatch),
                    "{target:?}, {seed:?}, N={length}",
                );
            }
        }
    }
}

#[test]
fn shape_and_target_rejections_distinguish_mismatch_from_valid_large_lengths() {
    let u8_type = CanonicalType::Primitive(PrimitiveType::U8);
    let bool_type = CanonicalType::Primitive(PrimitiveType::Bool);
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (result, seed, length) in [
            (u8_type.clone(), u8_type.clone(), 0),
            (array(u8_type.clone(), 1), u8_type.clone(), 0),
            (array(u8_type.clone(), 0), bool_type.clone(), 0),
        ] {
            assert_eq!(
                validate_array_repeat_type(
                    &result,
                    &seed,
                    length,
                    None,
                    target,
                    &mut budget(32, 8),
                ),
                Err(AdmissionError::TypeMismatch),
            );
        }
    }
    // Type admission checks target usize, not whether allocation would succeed.
    for (target, length, expected) in [
        (TargetPointerWidth::W32, u64::from(u32::MAX), Ok(())),
        (
            TargetPointerWidth::W32,
            u64::from(u32::MAX) + 1,
            Err(AdmissionError::TypeMismatch),
        ),
        (TargetPointerWidth::W64, u64::from(u32::MAX) + 1, Ok(())),
        (TargetPointerWidth::W64, u64::MAX, Ok(())),
    ] {
        assert_eq!(
            validate_array_repeat_type(
                &array(u8_type.clone(), length),
                &u8_type,
                length,
                None,
                target,
                &mut budget(3, 2),
            ),
            expected,
            "{target:?}, N={length}",
        );
    }
}

#[test]
fn structural_admission_has_literal_node_and_depth_boundaries() {
    let u8_type = CanonicalType::Primitive(PrimitiveType::U8);
    let nested = CanonicalType::Tuple(
        vec![
            array(u8_type.clone(), 2),
            CanonicalType::Primitive(PrimitiveType::Bool),
        ]
        .into_boxed_slice(),
    );
    // One result-root charge plus both sides of each compared seed-type node:
    // u8: 1 + 2*1 = 3. (array<u8>, bool): 1 + 2*4 = 9, deepest leaf at 4.
    // These are literal tree counts, not values read back from the budget/helper.
    for (seed, nodes, depth) in [(u8_type, 3, 2), (nested, 9, 4)] {
        for length in [0, 3] {
            let result = array(seed.clone(), length);
            for (nodes_limit, depth_limit, expected) in [
                (nodes, depth, Ok(())),
                (
                    nodes - 1,
                    depth,
                    Err(AdmissionError::Limit(AdmissionLimit::Nodes)),
                ),
                (
                    nodes,
                    depth - 1,
                    Err(AdmissionError::Limit(AdmissionLimit::Depth)),
                ),
            ] {
                assert_eq!(
                    validate_array_repeat_type(
                        &result,
                        &seed,
                        length,
                        None,
                        TargetPointerWidth::W64,
                        &mut budget(nodes_limit, depth_limit),
                    ),
                    expected,
                );
            }
        }
    }
}

#[test]
fn admission_fuel_is_shared_across_calls_and_graph_repeat_nodes() {
    let u8_type = CanonicalType::Primitive(PrimitiveType::U8);
    for (nodes, expected_second) in [
        (6, Ok(())),
        (5, Err(AdmissionError::Limit(AdmissionLimit::Nodes))),
    ] {
        let mut fuel = budget(nodes, 2);
        assert_eq!(
            validate_array_repeat_type(
                &array(u8_type.clone(), 0),
                &u8_type,
                0,
                None,
                TargetPointerWidth::W64,
                &mut fuel,
            ),
            Ok(()),
        );
        assert_eq!(
            validate_array_repeat_type(
                &array(u8_type.clone(), 3),
                &u8_type,
                3,
                None,
                TargetPointerWidth::W64,
                &mut fuel,
            ),
            expected_second,
        );
    }

    // The outer repeat's seed is [u8;3]: 1 + 2*2 = 5 additional charges.
    // Together with the inner repeat's 3, the builder requires 8, not 7.
    let owner =
        DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"b".repeat(64))
            .unwrap();
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let seed = builder
        .add_typed_node(
            owner.clone(),
            facts(u8_type.clone()),
            SemanticOp::Literal(byte()),
        )
        .unwrap();
    let inner = builder
        .add_typed_node(
            owner.clone(),
            facts(array(u8_type.clone(), 3)),
            SemanticOp::ArrayRepeat { seed, length: 3 },
        )
        .unwrap();
    let root = builder
        .add_typed_node(
            owner.clone(),
            facts(array(array(u8_type, 3), 0)),
            SemanticOp::ArrayRepeat {
                seed: inner,
                length: 0,
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    assert!(
        builder
            .clone()
            .finish_with_admission_budget(entry, &mut budget(8, 3))
            .is_ok()
    );
    assert!(matches!(
        builder.finish_with_admission_budget(entry, &mut budget(7, 3)),
        Err(GraphError::InvalidDefinition),
    ));
}

#[test]
fn legacy_finish_rejects_repeat_while_explicit_budget_admits_it() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (builder, entry) = raw_repeat(
            byte(),
            CanonicalType::Primitive(PrimitiveType::U8),
            0,
            target,
        );
        assert!(matches!(
            builder.clone().finish(entry),
            Err(GraphError::InvalidDefinition)
        ));
        assert!(matches!(
            builder
                .clone()
                .finish_with_admission_budget(entry, &mut budget(2, 2)),
            Err(GraphError::InvalidDefinition),
        ));
        assert!(
            builder
                .finish_with_admission_budget(entry, &mut budget(3, 2))
                .is_ok()
        );
    }
}

#[test]
fn forged_copy_facts_cannot_repeat_an_affine_payload_even_at_zero() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (length, expected) in [
            (0, Vec::new()),
            (1, vec![byte()]),
            (3, vec![byte(), byte(), byte()]),
        ] {
            // The valid control uses exactly the same raw graph/entry path.
            let (builder, entry) = raw_repeat(
                byte(),
                CanonicalType::Primitive(PrimitiveType::U8),
                length,
                target,
            );
            let graph = builder
                .finish_with_admission_budget(entry, &mut budget(3, 2))
                .unwrap();
            let positive = Interpreter::new(
                &graph,
                MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
            )
            .run();
            assert!(positive.complete());
            assert_eq!(
                positive.outcome(),
                Some(&Outcome::Return(RuntimeValue::Array(
                    expected.into_boxed_slice()
                ),))
            );
            assert_eq!(positive.invalid(), None);
            assert_eq!(positive.limit(), None);

            let (builder, entry) = raw_repeat(
                RuntimeValue::Text("x".into()),
                CanonicalType::Primitive(PrimitiveType::U8),
                length,
                target,
            );
            // Facts pass graph type admission; the actual value must fail at execution.
            let graph = builder
                .finish_with_admission_budget(entry, &mut budget(3, 2))
                .unwrap();
            let rejected = Interpreter::new(
                &graph,
                MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
            )
            .run();
            assert!(!rejected.complete());
            assert_eq!(rejected.invalid(), Some(&InvalidInput::TypeMismatch));
            assert_eq!(rejected.outcome(), None);
            assert_eq!(rejected.limit(), None);
            assert!(rejected.host_events().is_empty());
            assert!(rejected.allocation_events().is_empty());
        }
    }
}
