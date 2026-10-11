//! Capability probes only; these are not the JSONL parser or a runtime profile.
use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, raw_nominal_update_must_reject: bool) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget)
            .unwrap_or_else(|error| panic!("{target:?}: {error:?}"));
        if raw_nominal_update_must_reject {
            let limits =
                anvl_ssa::SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65_536, 4096, 128)
                    .unwrap();
            for function in compiled.program.functions() {
                assert_eq!(
                    anvl_ssa::verify(function.function().clone(), limits).err(),
                    Some(anvl_ssa::VerificationError::Invalid(
                        anvl_ssa::VerificationCode::Operation
                    ))
                );
            }
        }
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
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(reference, ssa);
        assert!(reference.complete());
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
    }
}

#[test]
fn bounded_byte_numeric_conversion_and_decimal_digit_storage_need_no_cast() {
    check(
        r#"module main;
fn widen(byte: u8) -> u64 !{panic} {
    var remaining = byte; var value = 0_u64; var bit = 1_u64;
    while remaining > 0_u8 {
        if remaining % 2_u8 == 1_u8 { value = value + bit; };
        remaining = remaining / 2_u8; bit = bit * 2_u64;
    }; value
}
fn main() -> bool !{panic} {
    var value = 42_u64; var digits = [0_u8, 0_u8]; var index = 0_usize;
    while index < 2_usize {
        var remainder = value % 10_u64; var ascii = 48_u8;
        while remainder > 0_u64 { ascii = ascii + 1_u8; remainder = remainder - 1_u64; };
        digits[index] = ascii; value = value / 10_u64; index = index + 1_usize;
    };
    widen(255_u8) == 255_u64 && widen(0_u8) == 0_u64 && digits[0_usize] == 50_u8 && digits[1_usize] == 52_u8
}"#,
        false,
    );
}

#[test]
fn bounded_byte_keys_and_whole_record_replacement_support_group_storage() {
    check(
        r#"module main;
struct Group { bytes: [u8; 2], length: usize, count: u64, }
fn main() -> bool !{panic} {
    let empty = Group { bytes: [0_u8, 0_u8], length: 0_usize, count: 0_u64 };
    var groups = [empty, empty];
    groups[0_usize] = Group { bytes: [195_u8, 169_u8], length: 2_usize, count: 1_u64 };
    let old = groups[0_usize];
    groups[0_usize] = Group { bytes: old.bytes, length: old.length, count: old.count + 1_u64 };
    let updated = groups[0_usize]; let untouched = groups[1_usize];
    updated.count == 2_u64 && untouched.count == 0_u64 && updated.bytes[0_usize] == 195_u8 && updated.bytes[1_usize] == 169_u8
}"#,
        true,
    );
}

#[test]
fn direct_record_field_mutation_remains_explicitly_unsupported() {
    let error = anvl_elaborate::compile_source(b"module main; struct Group { count: u64, } fn main() -> bool !{panic} { var group = Group { count: 1_u64 }; group.count = group.count + 1_u64; group.count == 2_u64 }", TargetPointerWidth::W64).err().expect("field writes require separate scope");
    assert!(
        error.contains("Unsupported(\"assignment_place\")"),
        "{error}"
    );
}
