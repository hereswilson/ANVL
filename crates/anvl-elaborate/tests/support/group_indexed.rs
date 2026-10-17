//! Finite source-level grouping comparison; shared harness, independent literals.
use super::*;

#[path = "group_costs.rs"]
mod costs;

fn source() -> String {
    source_entry(
        "fn main(inout groups:[Group;4096],inout order:[usize;4096],used:usize,bytes:[u8;256],length:usize,selected:bool,status:u8,duration:u64,maximum_groups:usize,counter_max:u64)->FoldResult !{panic} { fold_record(inout groups,inout order,used,SelectedRecord{status:status,selected:selected,length:length,bytes:bytes,level:1_u8,duration_ms:duration},maximum_groups,counter_max) }",
    )
}

#[test]
#[ignore = "compile-only native prerequisite inventory; no execution or qualification"]
fn native_prerequisite_inventory() {
    use anvl_ssa::{CheckedOperation, Operation, PureOperation};
    use std::collections::{BTreeMap, BTreeSet};

    // Reuse the real grouping entry and diagnostic profile, not a smaller toy.
    let compiled =
        compile_source_with_admission(source().as_bytes(), TargetPointerWidth::W64, &mut budget())
            .unwrap();
    let program = &compiled.program;
    let mut pending = vec![program.entry().clone()];
    let mut seen = BTreeSet::new();
    let mut kinds = BTreeMap::<&str, usize>::new();
    let mut blocks = 0;
    let mut instructions = 0;
    while let Some(subject) = pending.pop() {
        if !seen.insert(subject.clone()) {
            continue;
        }
        let function = program
            .functions()
            .iter()
            .find(|item| item.function().subject() == &subject)
            .expect("verified reachable function")
            .function();
        println!(
            "reachable={} modes={:?} blocks={}",
            subject.digest(),
            function.signature().parameter_modes(),
            function.blocks_ref().len()
        );
        blocks += function.blocks_ref().len();
        for block in function.blocks_ref() {
            for instruction in block.instructions() {
                instructions += 1;
                let kind = match instruction.operation() {
                    Operation::Call { callee, .. }
                    | Operation::Checked {
                        operation: CheckedOperation::Call { callee, .. },
                        ..
                    } => {
                        pending.push(callee.clone());
                        "call"
                    }
                    Operation::Checked {
                        operation: CheckedOperation::ArrayUpdate,
                        ..
                    } => "array_update",
                    Operation::Checked {
                        operation: CheckedOperation::Bounds,
                        ..
                    } => "bounds",
                    Operation::Checked { .. } => "other_checked",
                    Operation::IndirectCall { .. } => "indirect_call",
                    Operation::Pure {
                        operation: PureOperation::ConstructRecord { .. },
                        ..
                    } => "record",
                    Operation::Pure {
                        operation: PureOperation::ProjectField { .. },
                        ..
                    } => "field",
                    Operation::Pure { .. } => "other_pure",
                    Operation::BeginAccess { .. } => "begin_access",
                    Operation::EndAccess { .. } => "end_access",
                    Operation::CommitEntryInout { .. } => "commit_inout",
                    Operation::HostCall { .. } => "host_call",
                    Operation::Constant(_) => "constant",
                    Operation::Copy { .. } => "copy",
                    Operation::Move { .. } => "move",
                    Operation::Drop { .. } => "drop",
                    Operation::UnpackPattern { .. } => "unpack_pattern",
                    Operation::Allocate { .. } => "allocate",
                    Operation::MakePanic { .. } => "make_panic",
                };
                *kinds.entry(kind).or_default() += 1;
            }
        }
    }
    println!(
        "native preflight: admitted_functions={} reachable_functions={} blocks={blocks} instructions={instructions} operations={kinds:?}",
        program.functions().len(),
        seen.len()
    );
}

fn pointer(target: TargetPointerWidth) -> IntegerWidth {
    if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    }
}

fn order_value(target: TargetPointerWidth, prefix: &[usize]) -> RuntimeValue {
    let mut order = vec![unsigned(pointer(target), 9999); 4096];
    for (slot, value) in order.iter_mut().zip(prefix) {
        *slot = unsigned(pointer(target), *value as u128);
    }
    RuntimeValue::Array(order.into())
}

fn assert_fold(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    state: (Vec<RuntimeValue>, RuntimeValue),
    input: FoldInput<'_>,
    expected: FoldExpected,
    expected_order: RuntimeValue,
) -> SemanticObservation {
    let (rows, order) = state;
    let mut expected_rows = rows.clone();
    if let Some((index, value)) = expected.2 {
        expected_rows[index] = value;
    }
    let mut arguments = group_arguments(target, rows, input);
    arguments.insert(1, order);
    let output = observe_with_admission_limits(
        source.as_bytes(),
        compiled,
        target,
        arguments,
        json_reference_limits(),
        AdmissionLimits::new(8_000_000, 32_000, 128).unwrap(),
    );
    assert_output(
        &output,
        target,
        &expected_rows,
        (expected.0, expected.1),
        &expected_order,
    );
    output
}

fn assert_output(
    output: &SemanticObservation,
    target: TargetPointerWidth,
    expected_rows: &[RuntimeValue],
    expected: (u8, usize),
    expected_order: &RuntimeValue,
) {
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("FoldResult");
    };
    assert_eq!(
        fields.as_ref(),
        [
            unsigned(IntegerWidth::W8, expected.0.into()),
            unsigned(pointer(target), expected.1 as u128)
        ]
    );
    let [RuntimeValue::Array(actual), actual_order] = output.inout_outputs() else {
        panic!("both copybacks");
    };
    for (index, (actual, expected)) in actual.iter().zip(expected_rows).enumerate() {
        assert_eq!(actual, expected, "row{index}");
    }
    assert_eq!(actual.len(), 4096);
    assert_eq!(actual_order, expected_order);
}

#[test]
fn indexed_middle_insertion_w32() {
    middle(TargetPointerWidth::W32);
}
#[test]
fn indexed_middle_insertion_w64() {
    middle(TargetPointerWidth::W64);
}

fn middle(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let mut rows = initial_groups(&compiled, target);
    rows[0] = group_value(&compiled, target, b"z", 165, [1, 7, 7]);
    rows[1] = group_value(&compiled, target, b"a", 165, [1, 2, 2]);
    assert_fold(
        &source,
        &compiled,
        target,
        (rows, order_value(target, &[1, 0])),
        (2, 3, u64::MAX, b"m", true, 0, 3),
        (
            0,
            3,
            Some((2, group_value(&compiled, target, b"m", 90, [1, 3, 3]))),
        ),
        order_value(target, &[1, 2, 0]),
    );
}
#[test]
fn indexed_sequence_and_identity_w32() {
    sequence(TargetPointerWidth::W32);
}
#[test]
fn indexed_sequence_and_identity_w64() {
    sequence(TargetPointerWidth::W64);
}

fn sequence(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let mut rows = initial_groups(&compiled, target);
    let mut order = order_value(target, &[]);
    // Append, first, middle, existing row != sorted rank, prefix/NUL, case.
    for (used, key, amount, next, index, counters, prefix) in [
        (0, b"z".as_slice(), 7, 1, 0, [1, 7, 7], vec![0]),
        (1, b"a", 2, 2, 1, [1, 2, 2], vec![1, 0]),
        (2, b"m", 3, 3, 2, [1, 3, 3], vec![1, 2, 0]),
        (3, b"a", 5, 3, 1, [2, 7, 5], vec![1, 2, 0]),
        (3, b"a\0", 1, 4, 3, [1, 1, 1], vec![1, 3, 2, 0]),
        (4, b"A", 4, 5, 4, [1, 4, 4], vec![4, 1, 3, 2, 0]),
        (5, b"\xc3\xa9", 2, 6, 5, [1, 2, 2], vec![4, 1, 3, 2, 0, 5]),
        (
            6,
            b"e\xcc\x81",
            6,
            7,
            6,
            [1, 6, 6],
            vec![4, 1, 3, 6, 2, 0, 5],
        ),
    ] {
        let output = assert_fold(
            &source,
            &compiled,
            target,
            (rows, order),
            (used, 4096, u64::MAX, key, true, 0, amount),
            (
                0,
                next,
                Some((index, group_value(&compiled, target, key, 90, counters))),
            ),
            order_value(target, &prefix),
        );
        let [RuntimeValue::Array(next_rows), next_order] = output.inout_outputs() else {
            panic!("copyback")
        };
        rows = next_rows.to_vec();
        order = next_order.clone();
    }
}

#[test]
fn indexed_failure_preservation_w32() {
    failures(TargetPointerWidth::W32);
}
#[test]
fn indexed_failure_preservation_w64() {
    failures(TargetPointerWidth::W64);
}

fn failures(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (key, selected, record_status, amount, cap, counter, expected, change) in [
        (b"a".as_slice(), true, 0, 3, 2, 10, 0, Some([2, 10, 7])), // exact sum, tail preserved
        (b"a", true, 0, 4, 2, 10, 8, None),                        // sum overflow
        (b"a", true, 0, 0, 2, 1, 8, None),                         // count overflow
        (b"m", true, 0, 9, 2, 1, 7, None),                         // capacity before overflow
        (b"m", false, 0, 9, 2, 1, 0, None),
        (b"m", false, 4, 9, 2, 1, 4, None),
        (b"a", true, 0, 3, 1, 10, 9, None), // used>cap isolated by valid keys
        (b"a", true, 0, 3, 2, 0, 9, None),
    ] {
        let mut rows = initial_groups(&compiled, target);
        rows[0] = group_value(&compiled, target, b"z", 165, [1, 2, 2]);
        rows[1] = group_value(&compiled, target, b"a", 165, [1, 7, 7]);
        let changed = change.map(|c| (1, group_value(&compiled, target, b"a", 165, c)));
        assert_fold(
            &source,
            &compiled,
            target,
            (rows, order_value(target, &[1, 0])),
            (2, cap, counter, key, selected, record_status, amount),
            (expected, 2, changed),
            order_value(target, &[1, 0]),
        );
    }
    let mut rows = initial_groups(&compiled, target);
    rows[0] = group_value(&compiled, target, b"a", 165, [1, 7, 7]);
    assert_fold(
        &source,
        &compiled,
        target,
        (rows, order_value(target, &[1])),
        (1, 2, u64::MAX, b"a", true, 0, 3),
        (9, 1, None),
        order_value(target, &[1]),
    );
}

#[test]
fn indexed_full_short_w32() {
    scaled(TargetPointerWidth::W32, false);
}
#[test]
fn indexed_full_short_w64() {
    scaled(TargetPointerWidth::W64, false);
}
#[test]
fn indexed_full_long_w32() {
    scaled(TargetPointerWidth::W32, true);
}
#[test]
fn indexed_full_long_w64() {
    scaled(TargetPointerWidth::W64, true);
}

fn scaled(target: TargetPointerWidth, long: bool) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for size in [32, 4096] {
        let prefix = if long { "x".repeat(251) } else { String::new() };
        let keys: Vec<_> = (0..size).map(|i| format!("{prefix}g{i:04}")).collect();
        for scenario in ["hit", "miss", "insert"] {
            let used = if scenario == "insert" { size - 1 } else { size };
            let mut rows = initial_groups(&compiled, target);
            for i in 0..used {
                rows[i] = group_value(&compiled, target, keys[i].as_bytes(), 165, [1, 7, 7]);
            }
            let (key, status, next, change, expected_prefix) = match scenario {
                "hit" => (
                    keys[size - 1].clone(),
                    0,
                    used,
                    Some((
                        size - 1,
                        group_value(
                            &compiled,
                            target,
                            keys[size - 1].as_bytes(),
                            165,
                            [2, 10, 7],
                        ),
                    )),
                    (0..used).collect::<Vec<_>>(),
                ),
                "miss" => (format!("{prefix}z0000"), 7, used, None, (0..used).collect()),
                "insert" => {
                    let key = format!("{prefix}a0000");
                    let mut sorted = vec![used];
                    sorted.extend(0..used);
                    (
                        key.clone(),
                        0,
                        used + 1,
                        Some((
                            used,
                            group_value(&compiled, target, key.as_bytes(), 90, [1, 3, 3]),
                        )),
                        sorted,
                    )
                }
                _ => unreachable!(),
            };
            eprintln!(
                "indexed width={} long={long} size={size} scenario={scenario}",
                target.bits()
            );
            assert_fold(
                &source,
                &compiled,
                target,
                (rows, order_value(target, &(0..used).collect::<Vec<_>>())),
                (used, size, u64::MAX, key.as_bytes(), true, 0, 3),
                (status, next, change),
                order_value(target, &expected_prefix),
            );
        }
    }
}

#[test]
fn indexed_wrong_result_controls_w32() {
    faults(TargetPointerWidth::W32);
}
#[test]
fn indexed_wrong_result_controls_w64() {
    faults(TargetPointerWidth::W64);
}

fn faults(target: TargetPointerWidth) {
    let original = source();
    let backwards = "var cursor = used;\n    while cursor > position {\n        let previous = cursor - 1_usize;\n        order[cursor] = order[previous];\n        cursor = previous;\n    };";
    let forwards = "var cursor = position;\n    while cursor < used {\n        let next = cursor + 1_usize;\n        order[next] = order[cursor];\n        cursor = next;\n    };";
    for (case, before, after) in [
        (
            0,
            "if comparison == 0_u8 { low = mid + 1_usize; }",
            "if comparison == 2_u8 { low = mid + 1_usize; }",
        ),
        (
            1,
            "if comparison == 1_u8 { slot = row; }",
            "if comparison == 1_u8 { slot = mid; }",
        ),
        (2, backwards, forwards),
    ] {
        assert_eq!(original.matches(before).count(), 1);
        let mutant = original.replace(before, after);
        for (source, broken) in [(&original, false), (&mutant, true), (&original, false)] {
            let compiled =
                compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
            let mut rows = initial_groups(&compiled, target);
            rows[0] = group_value(&compiled, target, b"z", 165, [1, 7, 7]);
            rows[1] = group_value(&compiled, target, b"a", 165, [1, 2, 2]);
            let (used, key, next, changed, prefix, expected_prefix) = match case {
                0 => (
                    2,
                    b"m".as_slice(),
                    3,
                    (2, group_value(&compiled, target, b"m", 90, [1, 3, 3])),
                    vec![1, 0],
                    if broken { vec![1, 0, 2] } else { vec![1, 2, 0] },
                ),
                1 => (
                    2,
                    b"z".as_slice(),
                    2,
                    if broken {
                        (1, group_value(&compiled, target, b"a", 165, [2, 5, 3]))
                    } else {
                        (0, group_value(&compiled, target, b"z", 165, [2, 10, 7]))
                    },
                    vec![1, 0],
                    vec![1, 0],
                ),
                2 => {
                    rows[2] = group_value(&compiled, target, b"m", 165, [1, 4, 4]);
                    (
                        3,
                        b"A".as_slice(),
                        4,
                        (3, group_value(&compiled, target, b"A", 90, [1, 3, 3])),
                        vec![1, 2, 0],
                        if broken {
                            vec![3, 1, 1, 1]
                        } else {
                            vec![3, 1, 2, 0]
                        },
                    )
                }
                _ => unreachable!(),
            };
            assert_fold(
                source,
                &compiled,
                target,
                (rows, order_value(target, &prefix)),
                (used, 4, u64::MAX, key, true, 0, 3),
                (0, next, Some(changed)),
                order_value(target, &expected_prefix),
            );
        }
    }
}

#[test]
fn indexed_new_group_overflow_w32() {
    new_group_overflow(TargetPointerWidth::W32);
}
#[test]
fn indexed_new_group_overflow_w64() {
    new_group_overflow(TargetPointerWidth::W64);
}

fn new_group_overflow(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    // Real u64 boundaries stay on the live indexed path, not only the baseline.
    for (counters, status, next) in [
        ([u64::MAX, 7, 7], 8, None),
        ([1, u64::MAX, 7], 8, None),
        (
            [u64::MAX - 1, u64::MAX - 1, 7],
            0,
            Some([u64::MAX, u64::MAX, 7]),
        ),
    ] {
        let mut rows = initial_groups(&compiled, target);
        rows[0] = group_value(&compiled, target, b"a", 165, counters);
        assert_fold(
            &source,
            &compiled,
            target,
            (rows, order_value(target, &[0])),
            (1, 2, u64::MAX, b"a", true, 0, 1),
            (
                status,
                1,
                next.map(|value| (0, group_value(&compiled, target, b"a", 165, value))),
            ),
            order_value(target, &[0]),
        );
    }
    let mut rows = initial_groups(&compiled, target);
    rows[0] = group_value(&compiled, target, b"z", 165, [1, 7, 7]);
    rows[1] = group_value(&compiled, target, b"a", 165, [1, 2, 2]);
    assert_fold(
        &source,
        &compiled,
        target,
        (rows, order_value(target, &[1, 0])),
        (2, 3, 1, b"m", true, 0, 9),
        (8, 2, None),
        order_value(target, &[1, 0]),
    );
}

#[test]
#[ignore = "SSA live-binding diagnosis; not stable production tuning"]
fn indexed_ssa_capacity_probe() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = source();
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("function")
        };
        let mut rows = initial_groups(&compiled, target);
        rows[0] = group_value(&compiled, target, b"z", 165, [1, 7, 7]);
        rows[1] = group_value(&compiled, target, b"a", 165, [1, 2, 2]);
        let mut expected_rows = rows.clone();
        expected_rows[2] = group_value(&compiled, target, b"m", 90, [1, 3, 3]);
        let mut arguments = group_arguments(target, rows, (2, 3, u64::MAX, b"m", true, 0, 3));
        arguments.insert(1, order_value(target, &[1, 0]));
        for allowance in [16_000_000, 24_000_000, 32_000_000] {
            let mut admission =
                AdmissionBudget::new(AdmissionLimits::new(8_000_000, 32_000, 128).unwrap());
            let typed = arguments
                .iter()
                .cloned()
                .zip(parameters)
                .map(|(value, parameter)| {
                    ValidatedValue::from_untyped(
                        value,
                        parameter.ty.clone(),
                        context.clone(),
                        target,
                        &mut admission,
                    )
                    .unwrap()
                })
                .collect();
            let input = MachineInput::from_typed(
                typed,
                [],
                [],
                diagnostic_limits().with_value_elements(allowance),
                context.clone(),
                compiled.program.entry(),
                target,
                &mut admission,
            )
            .unwrap();
            let output = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
                .unwrap()
                .run_with_typed_output(&mut admission)
                .unwrap()
                .into_output();
            match output {
                StructurallyValidatedOutput::Complete(value) => {
                    let observation = value.into_observation();
                    assert_output(
                        &observation,
                        target,
                        &expected_rows,
                        (0, 3),
                        &order_value(target, &[1, 2, 0]),
                    );
                    println!("SSA {target:?} allowance={allowance} complete=true");
                }
                StructurallyValidatedOutput::Stopped(value) => {
                    assert_eq!(value.limit(), Some(EvaluationLimit::ValueElements));
                    assert!(value.outcome().is_none() && value.invalid().is_none());
                    println!(
                        "SSA {target:?} allowance={allowance} complete=false limit=ValueElements"
                    );
                }
            }
        }
    }
}
