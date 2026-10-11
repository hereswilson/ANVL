use anvl_elaborate::compile_source_with_admission;
use anvl_native::{
    NativeInput, admit,
    emit::{EmitError, lower_scalar},
};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};

fn input(source: &str) -> NativeInput {
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
    let program =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut budget)
            .unwrap()
            .program;
    admit(program, &mut budget).unwrap()
}

#[test]
fn source_constant_emits_full_u64_word_and_binds_exact_admitted_input() {
    let input = input("module main; fn main() -> u64 { 18446744073709551615_u64 }");
    let artifact = lower_scalar(&input).unwrap();
    assert!(std::ptr::eq(artifact.contract().input(), &input));
    assert!(artifact.ir().contains("18446744073709551615"));
    assert!(
        artifact.ir().contains(
            "define void @anvl_entry_v1(ptr %out, i64 %a0, i64 %a1, i64 %a2) {\nentry:\n"
        )
    );
    assert!(artifact.ir().contains(input.program().entry().digest()));
    assert_eq!(lower_scalar(&input).unwrap().ir(), artifact.ir());
}

#[test]
fn source_boolean_loop_and_branch_emit_real_phi_and_edge_transport() {
    let input = input(
        "module main; fn main(a: u64, choose: bool, byte: u8) -> u64 { var go = choose; var selected = 42_u64; while go { selected = a; go = false; }; if choose { selected } else { 42_u64 } }",
    );
    let artifact = lower_scalar(&input).unwrap();
    assert!(artifact.ir().contains("phi i64"));
    assert!(artifact.ir().contains("br i1 %condition"));
    assert!(artifact.ir().contains("icmp ugt i64 %a1, 1"));
    assert!(artifact.ir().contains("icmp ugt i64 %a2, 255"));
    assert!(artifact.ir().contains("store i64 2, ptr %out"));
    // Structural regression checks only; real native execution is separate.
}

#[test]
fn source_body_and_signature_outside_subset_fail_explicitly() {
    for source in [
        "module main; fn main() -> u8 { let a = \"unsupported\"; 7_u8 }",
        "module main; fn main() -> u8 !{panic} { let values = [7_u8,8_u8]; values[0_usize] }",
    ] {
        assert!(
            matches!(
                lower_scalar(&input(source)),
                Err(EmitError::UnsupportedOperation | EmitError::UnsupportedType)
            ),
            "{source}"
        );
    }
    assert!(matches!(
        lower_scalar(&input("module main; fn main() -> text { \"no\" }")),
        Err(EmitError::UnsupportedSignature | EmitError::UnsupportedOperation)
    ));
}
