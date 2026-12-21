#[path = "support/checked_modules.rs"]
mod checked_modules;

use anvl_elaborate::{CompilationLimits, elaborate_checked_modules};
use anvl_resolve::ModuleInput;
use anvl_runtime::{ExecutableGraph, IntegerWidth, Outcome, RuntimeValue, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::VerifiedProgram;
use anvl_type::{CanonicalType, PrimitiveType};

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}

fn compile(app: &[u8], target: TargetPointerWidth) -> (ExecutableGraph, VerifiedProgram) {
    let shared = checked_modules::parsed(include_bytes!(
        "../../../examples/log-analysis/shared/shared.anvl"
    ));
    let main = checked_modules::parsed(app);
    let inputs = [
        ModuleInput::new("pkg:r03", "shared", &shared),
        ModuleInput::new("pkg:r03", "main", &main),
    ];
    let (resolved, checked, semantic) =
        checked_modules::frontend(&inputs, None, u16::from(target.bits()));
    assert!(resolved.trusted_log_stream().is_none());
    assert!(checked.trusted_log_stream().is_none());
    let module = resolved.module("pkg:r03", "main").unwrap();
    let graph = elaborate_checked_modules(
        &inputs,
        &resolved,
        &checked,
        &semantic,
        module.symbol("main").unwrap().id(),
        target,
        CompilationLimits::default().elaboration,
    )
    .unwrap();
    let program = checked_modules::lower(&graph, &mut budget());
    (graph, program)
}

fn byte(n: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: n.into(),
    }
}

fn check_utf8(target: TargetPointerWidth) {
    let (graph, program) = compile(
        b"module main;
        use shared::utf8_step;
        fn main(state: u8, byte: u8) -> u8 !{panic} { utf8_step(state, byte) }",
        target,
    );
    // Each byte crosses an execution boundary. The final state of a truncated
    // prefix is pending, distinct from complete (0) and sticky invalid (8).
    const CASES: [(&[u8], &[u8]); 28] = [
        (b"\x00\x7f", &[0, 0]),
        (b"\xc2\x80", &[1, 0]),
        (b"\xdf\xbf", &[1, 0]),
        (b"\xe0\xa0\x80", &[4, 1, 0]),
        (b"\xe2\x82\xac", &[2, 1, 0]),
        (b"\xed\x9f\xbf", &[5, 1, 0]),
        (b"\xee\x80\x80", &[2, 1, 0]),
        (b"\xef\xbf\xbf", &[2, 1, 0]),
        (b"\xf0\x90\x80\x80", &[6, 2, 1, 0]),
        (b"\xf1\x80\x80\x80", &[3, 2, 1, 0]),
        (b"\xf3\xbf\xbf\xbf", &[3, 2, 1, 0]),
        (b"\xf4\x8f\xbf\xbf", &[7, 2, 1, 0]), // U+10FFFF
        (b"\xc2", &[1]),
        (b"\xe2\x82", &[2, 1]),
        (b"\xf0\x90\x80", &[6, 2, 1]),
        (b"\x80A", &[8, 8]),
        (b"\xc0\x80", &[8, 8]),
        (b"\xc1\xbf", &[8, 8]),
        (b"\xc2\x7f", &[1, 8]),
        (b"\xe0\x9f\xbf", &[4, 8, 8]),
        (b"\xed\xa0\x80", &[5, 8, 8]), // surrogate U+D800
        (b"\xe2\x82A\xc2\x80", &[2, 1, 8, 8, 8]),
        (b"\xf0\x8f\xbf\xbf", &[6, 8, 8, 8]),
        (b"\xf4\x90\x80\x80", &[7, 8, 8, 8]),
        (b"\xf5\x80", &[8, 8]),
        (b"\xff", &[8]),
        (b"\xdf\xc0", &[1, 8]),
        (b"\xf1\x80\x80\x7f", &[3, 2, 1, 8]),
    ];
    let ty = CanonicalType::Primitive(PrimitiveType::U8);
    for (input, states) in CASES {
        assert_eq!(input.len(), states.len());
        let mut state = byte(0);
        for (i, &next) in input.iter().enumerate() {
            let observed = checked_modules::observe(
                &graph,
                &program,
                [(state, ty.clone()), (byte(next), ty.clone())],
                &mut budget(),
                format_args!("{target:?} {input:x?} byte {i}"),
            );
            let Some(Outcome::Return(actual)) = observed.outcome() else {
                panic!("expected a state for {target:?} {input:x?} byte {i}: {observed:?}")
            };
            assert_eq!(actual, &byte(states[i]), "{target:?} {input:x?} byte {i}");
            assert!(observed.inout_outputs().is_empty());
            state = actual.clone();
        }
    }
}

fn check_decimal(target: TargetPointerWidth) {
    let (graph, program) = compile(
        b"module main;
        use shared::put_decimal;
        fn main(inout out: [u8; 4096], start: usize, value: u64) -> usize !{panic} {
            put_decimal(inout out, start, value)
        }",
        target,
    );
    // Every caller reserves twenty bytes. The last case must write byte 4095.
    const CASES: [(usize, u64, &[u8], usize); 8] = [
        (0, 0, b"0", 1),
        (7, 9, b"9", 8),
        (7, 10, b"10", 9),
        (13, 100_020_003, b"100020003", 22),
        (4076, 4_294_967_295, b"4294967295", 4086),
        (1, 4_294_967_296, b"4294967296", 11),
        (0, 10_000_000_000_000_000_000, b"10000000000000000000", 20),
        (4076, u64::MAX, b"18446744073709551615", 4096),
    ];
    let pointer = match target {
        TargetPointerWidth::W32 => IntegerWidth::Pointer32,
        TargetPointerWidth::W64 => IntegerWidth::Pointer64,
    };
    let index = |n: usize| RuntimeValue::Unsigned {
        width: pointer,
        value: n as u128,
    };
    let buffer = CanonicalType::Array {
        element: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
        length: 4096,
    };
    for (start, value, digits, end) in CASES {
        let out = RuntimeValue::Array(vec![byte(0xa5); 4096].into());
        let number = RuntimeValue::Unsigned {
            width: IntegerWidth::W64,
            value: value.into(),
        };
        let observed = checked_modules::observe(
            &graph,
            &program,
            [
                (out, buffer.clone()),
                (index(start), CanonicalType::Primitive(PrimitiveType::Usize)),
                (number, CanonicalType::Primitive(PrimitiveType::U64)),
            ],
            &mut budget(),
            format_args!("{target:?} {value} at {start}"),
        );
        assert_eq!(
            observed.outcome(),
            Some(&Outcome::Return(index(end))),
            "{target:?} {value}"
        );
        let [RuntimeValue::Array(cells)] = observed.inout_outputs() else {
            panic!("expected one output buffer for {target:?} {value}")
        };
        let mut expected = [0xa5; 4096];
        expected[start..end].copy_from_slice(digits);
        assert_eq!(cells.len(), expected.len());
        for (i, want) in expected.into_iter().enumerate() {
            assert_eq!(
                cells[i],
                byte(want),
                "{target:?} {value} at {start}, byte {i}"
            );
        }
    }
}

#[test]
fn utf8_step_w32() {
    check_utf8(TargetPointerWidth::W32);
}

#[test]
fn utf8_step_w64() {
    check_utf8(TargetPointerWidth::W64);
}

#[test]
fn put_decimal_w32() {
    check_decimal(TargetPointerWidth::W32);
}

#[test]
fn put_decimal_w64() {
    check_decimal(TargetPointerWidth::W64);
}
