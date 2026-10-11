use anvl_elaborate::compile_source_with_admission;
use anvl_native::{NativeAdmissionError, admit};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
use anvl_ssa::{LoweringError, SsaLimits, VerifiedProgram, link_program, verify};

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}

fn source_program(width: TargetPointerWidth) -> VerifiedProgram {
    compile_source_with_admission(
        b"module main; fn main() -> u64 { 18446744073709551615_u64 }",
        width,
        &mut budget(),
    )
    .unwrap()
    .program
}

#[test]
fn checked_source_is_admitted_without_changing_entry_or_program() {
    let program = source_program(TargetPointerWidth::W64);
    let entry = program.entry().clone();
    let functions = program.functions().len();
    let context = program.nominal_context().unwrap();
    let input = admit(program, &mut budget()).unwrap();
    assert_eq!(input.program().entry(), &entry);
    assert_eq!(input.program().functions().len(), functions);
    assert_eq!(
        input.program().target_pointer_width(),
        TargetPointerWidth::W64
    );
    assert!(std::sync::Arc::ptr_eq(
        &context,
        &input.program().nominal_context().unwrap()
    ));
}

#[test]
fn verified_legacy_link_does_not_acquire_checked_source_authority() {
    let checked = source_program(TargetPointerWidth::W64);
    let raw = link_program(
        checked.entry().clone(),
        TargetPointerWidth::W64,
        checked.runtime_nominals().cloned(),
        checked.functions().iter().map(|function| {
            verify(
                function.function().clone(),
                SsaLimits::new(128, 128, 128, 128, 128, 128, 128, 10_000, 128, 128).unwrap(),
            )
            .unwrap()
        }),
    )
    .unwrap();
    assert!(raw.nominal_context().is_none());
    assert_eq!(
        admit(raw, &mut budget()).unwrap_err(),
        NativeAdmissionError::CheckedSsa(LoweringError::Admission(AdmissionError::ContextMismatch))
    );
}

#[test]
fn native_admission_cannot_reset_an_exhausted_caller_budget() {
    let program = source_program(TargetPointerWidth::W64);
    let mut spent = AdmissionBudget::new(AdmissionLimits::new(1, 1, 128).unwrap());
    spent.charge(1, false).unwrap();
    assert_eq!(
        admit(program, &mut spent).unwrap_err(),
        NativeAdmissionError::CheckedSsa(LoweringError::Admission(AdmissionError::Limit(
            AdmissionLimit::Nodes
        )))
    );
    assert_eq!(
        spent.charge(1, false),
        Err(AdmissionError::Limit(AdmissionLimit::Nodes))
    );
}

#[test]
fn source_pointer_width_must_match_the_selected_native_target() {
    assert_eq!(
        admit(source_program(TargetPointerWidth::W32), &mut budget()).unwrap_err(),
        NativeAdmissionError::TargetPointerWidthMismatch
    );
}
