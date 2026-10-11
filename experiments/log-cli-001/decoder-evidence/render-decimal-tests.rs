//! Literal output bytes, not a second implementation of application formatting.
use super::*;

fn source() -> String {
    source_entry(
        "fn main(inout out:[u8;4096],start:usize,value:u64)->RenderResult !{panic} { append_u64(inout out,start,value) }",
    )
}

fn assert_decimal(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    value: u64,
    start: u64,
    status: u8,
    bytes: &[u8],
) {
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let original = vec![unsigned(IntegerWidth::W8, 165); 4096];
    let mut expected = original.clone();
    if status == 0 {
        for (index, byte) in bytes.iter().enumerate() {
            expected[start as usize + index] = unsigned(IntegerWidth::W8, (*byte).into());
        }
    } else {
        assert!(bytes.is_empty(), "ordinary rejection writes nothing");
    }
    let output = observe(
        source.as_bytes(),
        compiled,
        target,
        vec![
            RuntimeValue::Array(original.into()),
            unsigned(pointer, start.into()),
            unsigned(IntegerWidth::W64, value.into()),
        ],
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("RenderResult")
    };
    assert_eq!(
        fields.as_ref(),
        [
            unsigned(IntegerWidth::W8, status.into()),
            unsigned(pointer, u128::from(start) + bytes.len() as u128),
        ]
    );
    let [RuntimeValue::Array(actual)] = output.inout_outputs() else {
        panic!("output buffer")
    };
    assert_eq!(
        actual.as_ref(),
        expected.as_slice(),
        "complete buffer incl prefix/tail"
    );
}

fn decimals(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (value, bytes) in [
        (0, b"0".as_slice()),
        (9, b"9"),
        (10, b"10"),
        (100, b"100"),
        (1203, b"1203"),
        (4294967295, b"4294967295"),
        (10000000000000000000, b"10000000000000000000"),
        (18446744073709551615, b"18446744073709551615"),
    ] {
        assert_decimal(&source, &compiled, target, value, 7, 0, bytes);
    }
}

fn boundaries(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let pointer_max = if target == TargetPointerWidth::W32 {
        u64::from(u32::MAX)
    } else {
        u64::MAX
    };
    for (value, start, status, bytes) in [
        (0, 4095, 0, b"0".as_slice()),
        (u64::MAX, 4076, 0, b"18446744073709551615"),
        (9999999999999999999, 4077, 0, b"9999999999999999999"),
        (0, 4096, 1, b""),
        (u64::MAX, 4077, 1, b""),
        (1, 4097, 9, b""),
        (1, pointer_max, 9, b""),
    ] {
        assert_decimal(&source, &compiled, target, value, start, status, bytes);
    }
}

fn faults(target: TargetPointerWidth) {
    let original = source();
    for (before, after, wrong) in [
        (
            "var octet = 48_u8;",
            "var octet = 49_u8;",
            b"2314".as_slice(),
        ),
        ("while divisor > 0_u64", "while divisor > 1_u64", b"120"),
    ] {
        assert_eq!(original.matches(before).count(), 1);
        let mutant = original.replace(before, after);
        for (source, expected) in [
            (&original, b"1203".as_slice()),
            (&mutant, wrong),
            (&original, b"1203".as_slice()),
        ] {
            let compiled =
                compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
            assert_decimal(source, &compiled, target, 1203, 7, 0, expected);
        }
    }
}

#[test]
fn decimal_literals_w32() {
    decimals(TargetPointerWidth::W32);
}
#[test]
fn decimal_literals_w64() {
    decimals(TargetPointerWidth::W64);
}
#[test]
fn decimal_boundaries_w32() {
    boundaries(TargetPointerWidth::W32);
}
#[test]
fn decimal_boundaries_w64() {
    boundaries(TargetPointerWidth::W64);
}
#[test]
fn decimal_fault_controls_w32() {
    faults(TargetPointerWidth::W32);
}
#[test]
fn decimal_fault_controls_w64() {
    faults(TargetPointerWidth::W64);
}
