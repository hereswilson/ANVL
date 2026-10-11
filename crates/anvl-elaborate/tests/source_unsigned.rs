use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, width: IntegerWidth, expected: Option<u128>) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget).unwrap();
        let input = MachineInput::from_typed(
            vec![],
            [],
            [],
            MachineLimits::generous(),
            compiled.program.nominal_context().unwrap(),
            compiled.program.entry(),
            target,
            &mut budget,
        )
        .unwrap();
        let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(direct, ssa, "{source}");
        assert!(direct.complete());
        assert_eq!(direct.invalid(), None);
        assert_eq!(direct.limit(), None);
        if let Some(value) = expected {
            assert_eq!(
                direct.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned { width, value }))
            );
        } else {
            assert!(matches!(direct.outcome(), Some(Outcome::Panic(info))
                if info.payload() == &PanicPayload::Overflow));
        }
    }
}

#[test]
fn source_log_counter_widths_keep_all_bits_and_checked_overflow() {
    for (ty, width, max) in [
        ("u16", IntegerWidth::W16, u16::MAX as u128),
        ("u32", IntegerWidth::W32, u32::MAX as u128),
        ("u64", IntegerWidth::W64, u64::MAX as u128),
    ] {
        check(
            &format!("module main; fn main() -> {ty} !{{}} {{ {max}_{ty} }}"),
            width,
            Some(max),
        );
        check(
            &format!("module main; fn main() -> {ty} !{{panic}} {{ {max}_{ty} + 1_{ty} }}"),
            width,
            None,
        );
        check(
            &format!(
                "module main; fn main() -> {ty} !{{panic}} {{ var n = 0_{ty}; while n < 3_{ty} {{ n = n + 1_{ty}; }}; n }}"
            ),
            width,
            Some(3),
        );
    }
}

#[test]
fn source_u64_calls_preserve_inout_updates_and_arithmetic() {
    check(
        "module main; fn add(inout n: u64, step: u64) -> u64 !{panic} { n = n + step; n } fn main() -> u64 !{panic} { var n = 4294967296_u64; let result = add(inout n, 7_u64); n + result }",
        IntegerWidth::W64,
        Some(8589934606),
    );
}

#[test]
fn source_wide_mismatch_and_literal_overflow_remain_frontend_errors() {
    for body in [
        "4294967296_u32",
        "18446744073709551616_u64",
        "1_u32 + 1_u64",
    ] {
        let source = format!("module main; fn main() -> u64 !{{panic}} {{ {body} }}");
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(
            error.starts_with("program rejected:") || error.starts_with("source rejected:"),
            "{error}"
        );
    }
}

#[test]
fn newly_supported_log_parser_declarations_and_text_locals_execute() {
    for source in [
        "module main; fn main() -> u8 !{} { let text = \"abc\"; 0_u8 }",
        "module main; struct Row { count: u64, } fn main() -> u8 !{} { 0_u8 }",
    ] {
        check(source, IntegerWidth::W8, Some(0));
    }
}
