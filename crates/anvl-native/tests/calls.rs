use anvl_elaborate::compile_source_with_admission;
use anvl_native::{
    admit,
    emit::{EmitError, lower_scalar_with_layouts},
};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
const PLAN: &str = include_str!("../../../experiments/log-cli-001/native-calls-part33-plan.json");

#[test]
fn frozen_private_call_sources_are_eligible_not_behaviorally_qualified() {
    let plan: serde_json::Value = serde_json::from_str(PLAN).unwrap();
    for fixture in plan["fixtures"].as_array().unwrap() {
        let mut fuel = AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
        let program = compile_source_with_admission(
            fixture["source"].as_str().unwrap().as_bytes(),
            TargetPointerWidth::W64,
            &mut fuel,
        )
        .unwrap_or_else(|error| panic!("{}: {error:?}", fixture["name"]))
        .program;
        let input = admit(program, &mut fuel).unwrap();
        assert!(
            lower_scalar_with_layouts(&input, &mut fuel).is_ok(),
            "{}",
            fixture["name"]
        );
    }
}

#[test]
fn recursive_private_calls_are_refused_not_an_unbounded_stack_permit() {
    let source = "module main; fn recur(a:u8)->u8 {recur(a)} fn main(a:u8)->u8 {recur(a)}";
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
    let program =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
            .unwrap()
            .program;
    let input = admit(program, &mut fuel).unwrap();
    assert_eq!(
        lower_scalar_with_layouts(&input, &mut fuel).unwrap_err(),
        EmitError::UnsupportedControlFlow
    );
}

#[test]
fn unreachable_unsupported_body_is_not_a_native_dependency() {
    let source = "module main; fn unused()->text {\"not emitted\"} fn main()->u8 {7_u8}";
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
    let program =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
            .unwrap()
            .program;
    let input = admit(program, &mut fuel).unwrap();
    let artifact = lower_scalar_with_layouts(&input, &mut fuel).unwrap();
    assert!(!artifact.ir().contains("define internal"));
    assert_eq!(artifact.scratch_bytes(), 0);
}
