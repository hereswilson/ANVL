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
    let [actual_status, used] = fields.as_ref() else {
        panic!("expected render status and end offset");
    };
    assert_eq!(actual_status, &unsigned(IntegerWidth::W8, status.into()));
    assert_eq!(
        used,
        &unsigned(pointer, u128::from(start) + bytes.len() as u128),
        "wrong rendered end offset"
    );
    let [RuntimeValue::Array(actual)] = output.inout_outputs() else {
        panic!("output buffer")
    };
    assert!(
        actual.as_ref() == expected.as_slice(),
        "complete buffer incl prefix/tail; first difference {:?}",
        actual.iter().zip(&expected).position(|(a, b)| a != b)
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
    for (before, after, reason) in [
        (
            "out[cursor] = 48_u8 + u8(remainder % 10_u64);",
            "out[cursor] = 49_u8 + u8(remainder % 10_u64);",
            "complete buffer incl prefix/tail",
        ),
        (
            "next = start + digits;",
            "next = start + digits - 1_usize;",
            "wrong rendered end offset",
        ),
    ] {
        assert_eq!(original.matches(before).count(), 1);
        let mutant = original.replace(before, after);
        for (source, fault) in [(&original, false), (&mutant, true), (&original, false)] {
            let compiled =
                compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
            let check = || assert_decimal(source, &compiled, target, 1203, 7, 0, b"1203");
            if fault {
                assert_render_fault(check, reason);
            } else {
                check();
            }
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
    for (before, after, replacements, input, correct, reason) in [
        (
            "digit + 87_u32",
            "digit + 55_u32",
            1,
            "é".as_bytes(),
            br#""\u00e9""#.as_slice(),
            "complete buffer incl prefix/tail",
        ),
        (
            "human && unit.value >= 127_u32",
            "human && unit.value > 1114111_u32",
            2,
            "é".as_bytes(),
            br#""\u00e9""#,
            "wrong rendered end offset",
        ),
        (
            "if value == 34_u32 { escaped = 34_u8; };",
            "if value == 34_u32 { escaped = 0_u8; };",
            1,
            b"\"",
            br#""\"""#,
            "wrong rendered end offset",
        ),
    ] {
        assert_eq!(original.matches(before).count(), replacements);
        let mutant = original.replace(before, after);
        for (source, fault) in [(&original, false), (&mutant, true), (&original, false)] {
            let compiled =
                compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
            let check = || {
                assert_quote(
                    source,
                    &compiled,
                    target,
                    (input, input.len(), 0, true, 7),
                    0,
                    correct,
                );
            };
            if fault {
                assert_render_fault(check, reason);
            } else {
                check();
            }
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

fn row_source() -> String {
    source_entry(
        "fn main(inout out:[u8;4096],start:usize,bytes:[u8;256],length:usize,count:u64,sum:u64,maximum:u64,human:bool,comma:bool)->RenderResult !{panic} { append_group(inout out,start,Group{length:length,bytes:bytes,count:count,sum:sum,maximum:maximum},human,comma) }",
    )
}

type RowInput<'a> = (&'a [u8], usize, u64, u64, u64, bool, bool, u64);

fn assert_row(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    input: RowInput<'_>,
    status: u8,
    expected: &[u8],
) {
    let (raw, length, count, sum, maximum, human, comma, start) = input;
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
            unsigned(IntegerWidth::W64, count.into()),
            unsigned(IntegerWidth::W64, sum.into()),
            unsigned(IntegerWidth::W64, maximum.into()),
            RuntimeValue::Bool(human),
            RuntimeValue::Bool(comma),
        ],
        start,
        status,
        expected,
    );
}

fn rows(target: TargetPointerWidth) {
    let source = row_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (raw, count, sum, maximum, json, human) in [
        (b"api".as_slice(), 2, 12, 7,
         br#"{"service":"api","count":2,"duration_sum_ms":12,"duration_max_ms":7}"#.as_slice(),
         b"\"api\"\t2\t12\t7\n".as_slice()),
        (b"a", 1, 0, 0,
         br#"{"service":"a","count":1,"duration_sum_ms":0,"duration_max_ms":0}"#,
         b"\"a\"\t1\t0\t0\n"),
        ("é\n\"".as_bytes(), 3, 10, 9,
         "{\"service\":\"é\\n\\\"\",\"count\":3,\"duration_sum_ms\":10,\"duration_max_ms\":9}".as_bytes(),
         b"\"\\u00e9\\n\\\"\"\t3\t10\t9\n"),
        (b"api", u64::MAX, u64::MAX, u32::MAX.into(),
         br#"{"service":"api","count":18446744073709551615,"duration_sum_ms":18446744073709551615,"duration_max_ms":4294967295}"#,
         b"\"api\"\t18446744073709551615\t18446744073709551615\t4294967295\n"),
    ] {
        for (ascii, expected) in [(false, json), (true, human)] {
            for comma in [false, true] {
                let expected = if comma && !ascii { [b",".as_slice(), expected].concat() } else { expected.to_vec() };
                assert_row(&source, &compiled, target,
                    (raw, raw.len(), count, sum, maximum, ascii, comma, 7), 0, &expected);
            }
        }
    }
}

fn row_boundaries(target: TargetPointerWidth) {
    let source = row_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let raw = [0; 256];
    let escapes = br"\u0000".repeat(256);
    let json = [br#"{"service":""#.as_slice(), escapes.as_slice(),
        br#"","count":18446744073709551615,"duration_sum_ms":18446744073709551615,"duration_max_ms":4294967295}"#].concat();
    let comma_json = [b",".as_slice(), json.as_slice()].concat();
    let human = [
        b"\"".as_slice(),
        escapes.as_slice(),
        b"\"\t18446744073709551615\t18446744073709551615\t4294967295\n",
    ]
    .concat();
    for (ascii, comma, expected, length) in [
        (false, false, json.as_slice(), 1647),
        (false, true, comma_json.as_slice(), 1648),
        (true, true, human.as_slice(), 1592),
    ] {
        assert_eq!(expected.len(), length);
        let start = (4096 - length) as u64;
        assert_row(
            &source,
            &compiled,
            target,
            (
                &raw,
                256,
                u64::MAX,
                u64::MAX,
                u32::MAX.into(),
                ascii,
                comma,
                start,
            ),
            0,
            expected,
        );
        assert_row(
            &source,
            &compiled,
            target,
            (
                &raw,
                256,
                u64::MAX,
                u64::MAX,
                u32::MAX.into(),
                ascii,
                comma,
                start + 1,
            ),
            1,
            b"",
        );
    }
    let pointer_max = if target == TargetPointerWidth::W32 {
        u32::MAX.into()
    } else {
        u64::MAX
    };
    for (human, expected) in [
        (
            false,
            br#"{"service":"api","count":2,"duration_sum_ms":12,"duration_max_ms":7}"#.as_slice(),
        ),
        (true, b"\"api\"\t2\t12\t7\n"),
    ] {
        let exact = 4096 - expected.len() as u64;
        for (start, status, bytes) in [
            (exact, 0, expected),
            (exact + 1, 1, b"".as_slice()),
            (4096, 1, b""),
            (4097, 9, b""),
            (pointer_max, 9, b""),
        ] {
            assert_row(
                &source,
                &compiled,
                target,
                (b"api", 3, 2, 12, 7, human, false, start),
                status,
                bytes,
            );
        }
    }
}

fn row_rejections(target: TargetPointerWidth) {
    let source = row_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (raw, length, count, sum, maximum) in [
        (b"a".as_slice(), 0, 1, 0, 0),
        (b"a", 257, 1, 0, 0),
        (b"a\xff", 2, 1, 0, 0),
        (b"a", 1, 0, 0, 0),
        (b"a", 1, 1, 6, 7),
        (b"a", 1, 2, 4294967296, 4294967296),
    ] {
        for human in [false, true] {
            for start in [7, 4096] {
                assert_row(
                    &source,
                    &compiled,
                    target,
                    (raw, length, count, sum, maximum, human, true, start),
                    9,
                    b"",
                );
            }
        }
    }
}

fn edge_source() -> String {
    source_entry(
        "fn main(inout out:[u8;4096],start:usize,human:bool,ending:bool)->RenderResult !{panic} { append_report_edge(inout out,start,human,ending) }",
    )
}

fn edges(target: TargetPointerWidth) {
    let source = edge_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let pointer_max = if target == TargetPointerWidth::W32 {
        u32::MAX.into()
    } else {
        u64::MAX
    };
    for (human, ending, expected) in [
        (false, false, br#"{"groups":["#.as_slice()),
        (false, true, b"]}\n"),
        (
            true,
            false,
            b"service\tcount\tduration_sum_ms\tduration_max_ms\n",
        ),
        (true, true, b""),
    ] {
        let exact = 4096 - expected.len() as u64;
        for (start, status, bytes) in [
            (7, 0, expected),
            (exact, 0, expected),
            (
                exact + 1,
                if expected.is_empty() { 9 } else { 1 },
                b"".as_slice(),
            ),
            (4097, 9, b""),
            (pointer_max, 9, b""),
        ] {
            assert_render(
                &source,
                &compiled,
                target,
                vec![
                    unsigned(pointer, start.into()),
                    RuntimeValue::Bool(human),
                    RuntimeValue::Bool(ending),
                ],
                start,
                status,
                bytes,
            );
        }
    }
}

fn composed_reports(target: TargetPointerWidth) {
    let source = source_entry(
        "fn main(inout out:[u8;4096],start:usize,first:[u8;256],second:[u8;256],human:bool,empty:bool)->RenderResult !{panic} {
            let prefix = append_report_edge(inout out,start,human,false);
            var next = prefix.used;
            if empty == false {
                let a = append_group(inout out,next,Group{length:3_usize,bytes:first,count:2_u64,sum:12_u64,maximum:7_u64},human,false);
                let b = append_group(inout out,a.used,Group{length:2_usize,bytes:second,count:1_u64,sum:0_u64,maximum:0_u64},human,true);
                next = b.used;
            };
            append_report_edge(inout out,next,human,true)
        }");
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    for (human, empty, expected) in [
        (false, true, b"{\"groups\":[]}\n".as_slice()),
        (true, true, b"service\tcount\tduration_sum_ms\tduration_max_ms\n"),
        (false, false, "{\"groups\":[{\"service\":\"api\",\"count\":2,\"duration_sum_ms\":12,\"duration_max_ms\":7},{\"service\":\"é\",\"count\":1,\"duration_sum_ms\":0,\"duration_max_ms\":0}]}\n".as_bytes()),
        (true, false, b"service\tcount\tduration_sum_ms\tduration_max_ms\n\"api\"\t2\t12\t7\n\"\\u00e9\"\t1\t0\t0\n"),
    ] {
        assert_render(&source, &compiled, target, vec![
            unsigned(pointer, 7), byte_storage(b"api", 128), byte_storage("é".as_bytes(), 128),
            RuntimeValue::Bool(human), RuntimeValue::Bool(empty),
        ], 7, 0, expected);
    }
}

#[test]
fn row_literals_w32() {
    rows(TargetPointerWidth::W32);
}
#[test]
fn row_literals_w64() {
    rows(TargetPointerWidth::W64);
}
#[test]
fn row_boundaries_w32() {
    row_boundaries(TargetPointerWidth::W32);
}
#[test]
fn row_boundaries_w64() {
    row_boundaries(TargetPointerWidth::W64);
}
#[test]
fn row_rejections_w32() {
    row_rejections(TargetPointerWidth::W32);
}
#[test]
fn row_rejections_w64() {
    row_rejections(TargetPointerWidth::W64);
}
#[test]
fn report_edges_w32() {
    edges(TargetPointerWidth::W32);
}
#[test]
fn report_edges_w64() {
    edges(TargetPointerWidth::W64);
}
#[test]
fn composed_reports_w32() {
    composed_reports(TargetPointerWidth::W32);
}
#[test]
fn composed_reports_w64() {
    composed_reports(TargetPointerWidth::W64);
}

fn assert_render_fault(check: impl FnOnce(), reason: &str) {
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(check))
        .expect_err("deliberate wrong output must fail the unchanged oracle");
    let message = failure
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| failure.downcast_ref::<&str>().copied())
        .unwrap_or("");
    assert!(
        message.contains(reason),
        "unrelated failure is not an output-oracle kill: {message}"
    );
}

fn report_faults(target: TargetPointerWidth) {
    let original = row_source();
    let before = "let sum = append_u64(inout out, next, group.sum);";
    assert_eq!(original.matches(before).count(), 1);
    let mutant = original.replace(
        before,
        "let sum = append_u64(inout out, next, group.maximum);",
    );
    let expected = br#"{"service":"api","count":2,"duration_sum_ms":12,"duration_max_ms":11}"#;
    for (source, fault) in [(&original, false), (&mutant, true), (&original, false)] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let check = || {
            assert_row(
                source,
                &compiled,
                target,
                (b"api", 3, 2, 12, 11, false, false, 7),
                0,
                expected,
            )
        };
        if fault {
            assert_render_fault(check, "complete buffer incl prefix/tail");
        } else {
            check();
        }
    }
    let original = edge_source();
    let before = "125_u8, 10_u8, 115_u8";
    assert_eq!(original.matches(before).count(), 1);
    let mutant = original.replace(before, "125_u8, 13_u8, 115_u8");
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    for (source, fault) in [(&original, false), (&mutant, true), (&original, false)] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let check = || {
            assert_render(
                source,
                &compiled,
                target,
                vec![
                    unsigned(pointer, 7),
                    RuntimeValue::Bool(false),
                    RuntimeValue::Bool(true),
                ],
                7,
                0,
                b"]}\n",
            )
        };
        if fault {
            assert_render_fault(check, "complete buffer incl prefix/tail");
        } else {
            check();
        }
    }
}

#[test]
fn report_fault_controls_w32() {
    report_faults(TargetPointerWidth::W32);
}
#[test]
fn report_fault_controls_w64() {
    report_faults(TargetPointerWidth::W64);
}
