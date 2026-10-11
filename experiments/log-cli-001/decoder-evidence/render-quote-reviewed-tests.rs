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
    assert_render(
        source,
        compiled,
        target,
        vec![
            unsigned(pointer, start.into()),
            unsigned(IntegerWidth::W64, value.into()),
        ],
        start,
        status,
        bytes,
    );
}

fn assert_render(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    mut arguments: Vec<RuntimeValue>,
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
    arguments.insert(0, RuntimeValue::Array(original.into()));
    let output = observe(source.as_bytes(), compiled, target, arguments);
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

fn quote_source() -> String {
    source_entry(
        "fn main(inout out:[u8;4096],start:usize,bytes:[u8;256],length:usize,status:u8,human:bool)->RenderResult !{panic} { append_service(inout out,start,ServiceKey{status:status,length:length,bytes:bytes},human) }",
    )
}

type QuoteInput<'a> = (&'a [u8], usize, u8, bool, u64);

fn assert_quote(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    input: QuoteInput<'_>,
    status: u8,
    expected: &[u8],
) {
    let (raw, length, key_status, human, start) = input;
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    assert_render(
        source,
        compiled,
        target,
        vec![
            unsigned(pointer, start.into()),
            byte_storage(raw, 128),
            unsigned(pointer, length as u128),
            unsigned(IntegerWidth::W8, key_status.into()),
            RuntimeValue::Bool(human),
        ],
        start,
        status,
        expected,
    );
}

fn quote_literals(target: TargetPointerWidth) {
    let source = quote_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let cases: &[(&[u8], &[u8], &[u8])] = &[
        (b"api", br#""api""#, br#""api""#),
        (b"\"\\/", br#""\"\\/""#, br#""\"\\/""#),
        (
            b"\x08\x0c\n\r\t\0\x0b\x1f",
            br#""\b\f\n\r\t\u0000\u000b\u001f""#,
            br#""\b\f\n\r\t\u0000\u000b\u001f""#,
        ),
        (b"~\x7f", b"\"~\x7f\"", br#""~\u007f""#),
        ("é".as_bytes(), "\"é\"".as_bytes(), br#""\u00e9""#),
        (
            "\u{2028}".as_bytes(),
            "\"\u{2028}\"".as_bytes(),
            br#""\u2028""#,
        ),
        ("😀".as_bytes(), "\"😀\"".as_bytes(), br#""\ud83d\ude00""#),
        (br"\u0061", br#""\\u0061""#, br#""\\u0061""#),
        (b"a", br#""a""#, br#""a""#),
        (
            "e\u{301}".as_bytes(),
            "\"e\u{301}\"".as_bytes(),
            br#""e\u0301""#,
        ),
        (
            "\u{feff}".as_bytes(),
            "\"\u{feff}\"".as_bytes(),
            br#""\ufeff""#,
        ),
        (
            "\u{80}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}".as_bytes(),
            "\"\u{80}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}\"".as_bytes(),
            br#""\u0080\u07ff\u0800\ud7ff\ue000\uffff\ud800\udc00\udbff\udfff""#,
        ),
    ];
    for &(raw, json, human) in cases {
        for (ascii, expected) in [(false, json), (true, human)] {
            assert_quote(
                &source,
                &compiled,
                target,
                (raw, raw.len(), 0, ascii, 7),
                0,
                expected,
            );
        }
    }
}

fn quote_boundaries(target: TargetPointerWidth) {
    let source = quote_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let raw = [0; 256];
    let expected = [b"\"".as_slice(), br"\u0000".repeat(256).as_slice(), b"\""].concat();
    assert_eq!(expected.len(), 1538);
    for human in [false, true] {
        assert_quote(
            &source,
            &compiled,
            target,
            (&raw, 256, 0, human, 2558),
            0,
            &expected,
        );
        assert_quote(
            &source,
            &compiled,
            target,
            (&raw, 256, 0, human, 2559),
            1,
            b"",
        );
        assert_quote(
            &source,
            &compiled,
            target,
            (b"a", 1, 0, human, 4093),
            0,
            br#""a""#,
        );
        assert_quote(
            &source,
            &compiled,
            target,
            (b"a", 1, 0, human, 4094),
            1,
            b"",
        );
    }
}

fn quote_invalid_utf8(target: TargetPointerWidth) {
    let source = quote_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for raw in [
        b"\x80".as_slice(),
        b"\xc0\xaf",
        b"\xe0\x9f\xbf",
        b"\xf0\x8f\xbf\xbf",
        b"a\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xf5\x80\x80\x80",
        b"\xc2a",
        b"\xc2",
        b"\xe0\xa0",
        b"\xf0\x90\x80",
        b"a\xff",
    ] {
        for human in [false, true] {
            // No room AND malformed: complete validation must win, with no writes.
            assert_quote(
                &source,
                &compiled,
                target,
                (raw, raw.len(), 0, human, 4096),
                9,
                b"",
            );
        }
    }
    // Space is available: a valid prefix must not be written before a later
    // malformed scalar is rejected. assert_quote checks all4096 buffer bytes.
    for human in [false, true] {
        assert_quote(
            &source,
            &compiled,
            target,
            (b"a\xff", 2, 0, human, 7),
            9,
            b"",
        );
    }
}

fn quote_invalid_metadata(target: TargetPointerWidth) {
    let source = quote_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let maximum = if target == TargetPointerWidth::W32 {
        u64::from(u32::MAX)
    } else {
        u64::MAX
    };
    for (length, status, start) in [
        (0, 0, 7),
        (257, 0, 7),
        (1, 7, 7),
        (1, 0, 4097),
        (1, 0, maximum),
    ] {
        for human in [false, true] {
            assert_quote(
                &source,
                &compiled,
                target,
                (b"a", length, status, human, start),
                9,
                b"",
            );
        }
    }
}

fn quote_faults(target: TargetPointerWidth) {
    let original = quote_source();
    for (before, after, replacements, input, correct, wrong) in [
        (
            "digit + 87_u32",
            "digit + 55_u32",
            1,
            "é".as_bytes(),
            br#""\u00e9""#.as_slice(),
            br#""\u00E9""#.as_slice(),
        ),
        (
            "human && unit.value >= 127_u32",
            "human && unit.value > 1114111_u32",
            2,
            "é".as_bytes(),
            br#""\u00e9""#,
            "\"é\"".as_bytes(),
        ),
        (
            "if value == 34_u32 { escaped = 34_u8; };",
            "if value == 34_u32 { escaped = 0_u8; };",
            1,
            b"\"",
            br#""\"""#,
            b"\"\"\"",
        ),
    ] {
        assert_eq!(original.matches(before).count(), replacements);
        assert_ne!(
            correct, wrong,
            "fault witness must differ from the contract"
        );
        let mutant = original.replace(before, after);
        for (source, expected) in [(&original, correct), (&mutant, wrong), (&original, correct)] {
            let compiled =
                compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
            assert_quote(
                source,
                &compiled,
                target,
                (input, input.len(), 0, true, 7),
                0,
                expected,
            );
        }
    }
}

#[test]
fn quote_literals_w32() {
    quote_literals(TargetPointerWidth::W32);
}
#[test]
fn quote_literals_w64() {
    quote_literals(TargetPointerWidth::W64);
}
#[test]
fn quote_boundaries_w32() {
    quote_boundaries(TargetPointerWidth::W32);
}
#[test]
fn quote_boundaries_w64() {
    quote_boundaries(TargetPointerWidth::W64);
}
#[test]
fn quote_invalid_utf8_w32() {
    quote_invalid_utf8(TargetPointerWidth::W32);
}
#[test]
fn quote_invalid_utf8_w64() {
    quote_invalid_utf8(TargetPointerWidth::W64);
}
#[test]
fn quote_invalid_metadata_w32() {
    quote_invalid_metadata(TargetPointerWidth::W32);
}
#[test]
fn quote_invalid_metadata_w64() {
    quote_invalid_metadata(TargetPointerWidth::W64);
}
#[test]
fn quote_fault_controls_w32() {
    quote_faults(TargetPointerWidth::W32);
}
#[test]
fn quote_fault_controls_w64() {
    quote_faults(TargetPointerWidth::W64);
}
