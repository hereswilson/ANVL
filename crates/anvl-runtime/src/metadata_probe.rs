//! Literal metadata regressions and a measurement-only alternate flat validator.
use super::{
    IntegerWidth, RuntimeValue, TargetPointerWidth, ValueShape, runtime_value_matches_target,
};

fn bytes(length: usize) -> RuntimeValue {
    RuntimeValue::Array(
        vec![
            RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 97
            };
            length
        ]
        .into(),
    )
}

// Deliberately restricted candidate: not a general runtime validator.
fn fused_flat_bytes(value: &RuntimeValue) -> Option<ValueShape> {
    let RuntimeValue::Array(values) = value else {
        return None;
    };
    for value in values {
        if !matches!(value, RuntimeValue::Unsigned { width: IntegerWidth::W8, value } if *value <= 255)
        {
            return None;
        }
    }
    Some(ValueShape {
        bytes: values.len(),
        elements: values.len().checked_add(1)?,
        maximum_depth: if values.is_empty() { 1 } else { 2 },
    })
}

#[test]
fn flat_metadata_candidate_has_literal_shape_and_rejects_other_domains() {
    for length in [0, 1, 16, 65536] {
        let value = bytes(length);
        let expected = Some(ValueShape {
            bytes: length,
            elements: length + 1,
            maximum_depth: if length == 0 { 1 } else { 2 },
        });
        assert_eq!(value.checked_shape(), expected);
        assert_eq!(fused_flat_bytes(&value), expected);
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            assert!(runtime_value_matches_target(&value, target));
        }
    }
    for other in [
        RuntimeValue::Bool(true),
        RuntimeValue::Array(vec![RuntimeValue::Bool(false)].into()),
        RuntimeValue::Array(vec![bytes(1)].into()),
        RuntimeValue::Array(
            vec![RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 256,
            }]
            .into(),
        ),
    ] {
        assert!(fused_flat_bytes(&other).is_none());
    }
    let pointer = RuntimeValue::Array(
        vec![RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer64,
            value: 0,
        }]
        .into(),
    );
    assert!(!runtime_value_matches_target(
        &pointer,
        TargetPointerWidth::W32
    ));
    assert!(runtime_value_matches_target(
        &pointer,
        TargetPointerWidth::W64
    ));
    assert!(fused_flat_bytes(&pointer).is_none());
}

#[test]
fn mixed_nested_metadata_has_literal_shape_and_checks_every_child() {
    use super::runtime_value_is_affine;
    use anvl_semantic::DigestDescriptor;
    let definition =
        DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
            .unwrap();
    let value = RuntimeValue::Record {
        definition: definition.clone(),
        fields: vec![
            RuntimeValue::Array(
                vec![
                    RuntimeValue::Unit,
                    RuntimeValue::Bool(false),
                    RuntimeValue::Character('é'),
                    RuntimeValue::Float32(0),
                    RuntimeValue::Float64(0),
                ]
                .into(),
            ),
            RuntimeValue::Tuple(vec![].into()),
            RuntimeValue::Variant {
                definition: definition.clone(),
                variant_ordinal: 0,
                payload: Some(Box::new(RuntimeValue::Unsigned {
                    width: IntegerWidth::Pointer64,
                    value: 0,
                })),
            },
            RuntimeValue::LogicalBox {
                allocation_ordinal: 1,
                value: crate::Boxed::new(RuntimeValue::Signed {
                    width: IntegerWidth::W16,
                    value: -1,
                }),
            },
            RuntimeValue::Variant {
                definition,
                variant_ordinal: 1,
                payload: None,
            },
        ]
        .into(),
    };
    // Root + five fields + five array children + two single-child payloads.
    assert_eq!(
        value.checked_shape(),
        Some(ValueShape {
            bytes: 27,
            elements: 13,
            maximum_depth: 3,
        })
    );
    assert!(runtime_value_matches_target(
        &value,
        TargetPointerWidth::W64
    ));
    assert!(!runtime_value_matches_target(
        &value,
        TargetPointerWidth::W32
    ));
    assert!(runtime_value_is_affine(&value));
    for position in 0..3 {
        let mut children = vec![RuntimeValue::Unit; 3];
        children[position] = RuntimeValue::Array(vec![RuntimeValue::Text("é".into())].into());
        let nested = RuntimeValue::Tuple(children.into());
        assert_eq!(
            nested.checked_shape(),
            Some(ValueShape {
                bytes: 2,
                elements: 5,
                maximum_depth: 3,
            })
        );
        assert!(runtime_value_is_affine(&nested), "child {position}");
    }
    for (width, target, other) in [
        (
            IntegerWidth::Pointer32,
            TargetPointerWidth::W32,
            TargetPointerWidth::W64,
        ),
        (
            IntegerWidth::Pointer64,
            TargetPointerWidth::W64,
            TargetPointerWidth::W32,
        ),
    ] {
        for position in 0..3 {
            let mut children = vec![RuntimeValue::Unit; 3];
            children[position] =
                RuntimeValue::Tuple(vec![RuntimeValue::Unsigned { width, value: 0 }].into());
            let value = RuntimeValue::Array(children.into());
            assert!(runtime_value_matches_target(&value, target));
            assert!(
                !runtime_value_matches_target(&value, other),
                "child {position}"
            );
            assert!(!runtime_value_is_affine(&value));
        }
    }
}

#[test]
#[ignore = "explicit release microexperiment; not an optimized interpreter"]
fn metadata_traversal_probe() {
    use std::{hint::black_box, time::Instant};
    if cfg!(debug_assertions) {
        panic!("use --release");
    }
    println!("candidate,width,length,reads,sample,iterations,ns,derived_nodes");
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for length in [16, 256, 4096, 65536] {
            let value = bytes(length);
            let expected = ValueShape {
                bytes: length,
                elements: length + 1,
                maximum_depth: 2,
            };
            for reads in [1, 32] {
                let iterations = if length == 65536 { 8 } else { 64 };
                for sample in 0..6 {
                    for offset in 0..4 {
                        let candidate = (sample + offset) % 4;
                        // Hot reuse excludes construction; cold reuse below includes it.
                        let hot = (
                            runtime_value_matches_target(&value, target),
                            value.checked_shape(),
                        );
                        let start = Instant::now();
                        for _ in 0..iterations {
                            let cold = (candidate == 2).then(|| {
                                (
                                    runtime_value_matches_target(black_box(&value), target),
                                    black_box(&value).checked_shape(),
                                )
                            });
                            for _ in 0..reads {
                                let result = match candidate {
                                    0 => (
                                        runtime_value_matches_target(black_box(&value), target),
                                        black_box(&value).checked_shape(),
                                    ),
                                    1 => (true, fused_flat_bytes(black_box(&value))),
                                    2 => black_box(cold.unwrap()),
                                    3 => black_box(hot),
                                    _ => unreachable!(),
                                };
                                assert_eq!(black_box(result), (true, Some(expected)));
                            }
                        }
                        let ns = start.elapsed().as_nanos();
                        let nodes = iterations
                            * (length + 1)
                            * match candidate {
                                0 => 2 * reads,
                                1 => reads,
                                2 => 2,
                                3 => 0,
                                _ => unreachable!(),
                            };
                        if sample > 0 {
                            println!(
                                "{},{},{length},{reads},{sample},{iterations},{ns},{nodes}",
                                ["separate", "fused-flat", "cold-reuse", "hot-reuse"][candidate],
                                target.bits()
                            );
                        }
                    }
                }
            }
        }
    }
}
