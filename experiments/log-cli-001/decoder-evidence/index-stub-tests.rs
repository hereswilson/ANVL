//! Finite source-level grouping comparison; shared harness, independent literals.
use super::*;

fn source() -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    let start = original.find("fn fold_record(").unwrap();
    let end = original.find("fn prepare_record(").unwrap();
    let candidate = include_str!("../../../../examples/log-analysis/fold-indexed.anvl");
    let whole = format!("{}{}\n{}", &original[..start], candidate, &original[end..]);
    format!(
        "{}\nfn main(inout groups:[Group;4096],inout order:[usize;4096],used:usize,bytes:[u8;256],length:usize,selected:bool,status:u8,duration:u64,maximum_groups:usize,counter_max:u64)->FoldResult !{{panic}} {{ fold_record(inout groups,inout order,used,SelectedRecord{{status:status,selected:selected,length:length,bytes:bytes,level:1_u8,duration_ms:duration}},maximum_groups,counter_max) }}",
        whole.replace("fn main(", "fn decimal_entry(")
    )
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
    rows: Vec<RuntimeValue>,
    order: RuntimeValue,
    input: FoldInput<'_>,
    expected: FoldExpected,
    expected_order: RuntimeValue,
) -> SemanticObservation {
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
    for (index, (actual, expected)) in actual.iter().zip(&expected_rows).enumerate() {
        assert_eq!(actual, expected, "row{index}");
    }
    assert_eq!(actual.len(), 4096);
    assert_eq!(actual_order, &expected_order);
    output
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
        rows,
        order_value(target, &[1, 0]),
        (2, 3, u64::MAX, b"m", true, 0, 3),
        (
            0,
            3,
            Some((2, group_value(&compiled, target, b"m", 90, [1, 3, 3]))),
        ),
        order_value(target, &[1, 2, 0]),
    );
}
