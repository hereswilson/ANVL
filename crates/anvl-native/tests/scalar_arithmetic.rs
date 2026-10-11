use anvl_elaborate::compile_source_with_admission;
use anvl_native::{
    NativeInput, admit,
    emit::{ArtifactObservation, lower_scalar},
    scalar::ScalarError,
};
use anvl_runtime::{PanicInfo, PanicPayload, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::{CheckedOperation, Operation};

fn input(source: &str) -> NativeInput {
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
    let program =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut budget)
            .unwrap()
            .program;
    admit(program, &mut budget).unwrap()
}

#[test]
fn actual_source_all_unsigned_checked_operations_bind_exact_panic_subjects() {
    for ty in ["u8", "u32", "u64", "usize"] {
        for (symbol, payload) in [
            ("+", PanicPayload::Overflow),
            ("-", PanicPayload::Overflow),
            ("*", PanicPayload::Overflow),
            ("/", PanicPayload::DivideByZero),
            ("%", PanicPayload::DivideByZero),
            ("<<", PanicPayload::InvalidShift),
            (">>", PanicPayload::InvalidShift),
        ] {
            let native = input(&format!(
                "module main; fn main(a: {ty}, b: {ty}) -> {ty} !{{panic}} {{ a {symbol} b }}"
            ));
            let artifact = lower_scalar(&native).unwrap();
            let function = native
                .program()
                .functions()
                .iter()
                .find(|f| f.function().subject() == native.program().entry())
                .unwrap()
                .function();
            let instruction = function
                .blocks_ref()
                .iter()
                .flat_map(|b| b.instructions())
                .find(|i| {
                    matches!(
                        i.operation(),
                        Operation::Checked {
                            operation: CheckedOperation::Binary(_),
                            ..
                        }
                    )
                })
                .unwrap();
            // Full independently constructed source identity, not emitter text.
            let expected = PanicInfo::new(
                function.subject().clone(),
                instruction.semantic_subject().unwrap().clone(),
                payload,
            );
            assert_eq!(artifact.panics(), &[expected]);
            assert!(artifact.ir().contains("extractvalue { i1, i64, i64 }"));
        }
    }
}

#[test]
fn real_source_typed_pure_operations_and_checked_loop_are_supported() {
    for ty in ["u8", "u32", "u64", "usize"] {
        for body in [
            "if a == b { a } else { b }",
            "if a != b { a } else { b }",
            "if a < b { a } else { b }",
            "if a <= b { a } else { b }",
            "if a > b { a } else { b }",
            "if a >= b { a } else { b }",
        ] {
            let native = input(&format!(
                "module main; fn main(a: {ty}, b: {ty}) -> {ty} {{ {body} }}"
            ));
            assert!(lower_scalar(&native).is_ok(), "{ty}: {body}");
        }
    }
    let native = input(
        "module main; fn main(a: u64, b: u64) -> u64 !{panic} { var value = a; var n = 0_u64; while n < 4_u64 { value = value + b; n = n + 1_u64; }; value }",
    );
    let artifact = lower_scalar(&native).unwrap();
    assert_eq!(artifact.panics().len(), 2);
    assert_eq!(artifact.panics()[0].payload(), &PanicPayload::Overflow);
    assert_eq!(artifact.panics()[1].payload(), &PanicPayload::Overflow);
    assert_ne!(artifact.panics()[0].node(), artifact.panics()[1].node());
}

#[test]
fn artifact_decoder_uses_own_exact_table_and_rejects_invalid_words() {
    let native = input(
        "module main; fn main(a: u64, b: u64) -> u64 !{panic} { if a == 0_u64 { a + b } else { a - b } }",
    );
    let artifact = lower_scalar(&native).unwrap();
    assert_eq!(artifact.panics().len(), 2);
    for index in 0..2 {
        assert_eq!(
            artifact.decode_output([1, index, 0]),
            Ok(ArtifactObservation::Panic(
                artifact.panics()[index as usize].clone()
            ))
        );
    }
    assert_ne!(
        artifact.decode_output([1, 0, 0]),
        artifact.decode_output([1, 1, 0])
    );
    for words in [[1, 2, 0], [1, u64::MAX, 0], [1, 0, 1], [2, 1, 0], [3, 0, 0]] {
        assert_eq!(
            artifact.decode_output(words),
            Err(ScalarError::InvalidResult)
        );
    }
    assert_eq!(
        artifact.decode_output([2, 0, 0]),
        Ok(ArtifactObservation::InvalidInvocation)
    );
    let other_native = input("module main; fn main(a: u64) -> u64 !{panic} { a + 1_u64 }");
    let other = lower_scalar(&other_native).unwrap();
    assert_ne!(
        artifact.decode_output([1, 0, 0]),
        other.decode_output([1, 0, 0])
    );
}

#[test]
fn complete_frozen_native_fixture_stays_in_the_actual_source_subset() {
    let plan: serde_json::Value = serde_json::from_str(include_str!(
        "../../../experiments/log-cli-001/native-arithmetic-part26-plan.json"
    ))
    .unwrap();
    for ty in ["u8", "u32", "u64", "usize"] {
        let source = plan["source_template"].as_str().unwrap().replace("TY", ty);
        let native = input(&source);
        assert_eq!(lower_scalar(&native).unwrap().panics().len(), 9);
    }
}
