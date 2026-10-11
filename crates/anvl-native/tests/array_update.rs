use anvl_elaborate::compile_source_with_admission;
use anvl_native::{admit, emit::lower_scalar_with_layouts};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};

const PLAN: &str = include_str!("../../../experiments/log-cli-001/native-update-part31-plan.json");
const KERNEL: &str = include_str!("../../../examples/log-analysis/kernel.anvl");

#[test]
fn frozen_array_update_sources_are_eligible_for_native_qualification() {
    // This eligibility regression is not the behavioral oracle. The bounded
    // producer/controller must separately compare actual O0/O2 native outputs.
    let plan: serde_json::Value = serde_json::from_str(PLAN).unwrap();
    for row in plan["fixtures"].as_array().unwrap() {
        let source = if row["kernel_declarations"].as_bool() == Some(true) {
            format!(
                "{}\n{}",
                KERNEL.split("fn frame_chunk(").next().unwrap(),
                row["source"].as_str().unwrap()
            )
        } else {
            row["source"].as_str().unwrap().to_owned()
        };
        let mut fuel = AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
        let program =
            compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
                .unwrap_or_else(|error| panic!("{}: {error:?}", row["name"]))
                .program;
        let input = admit(program, &mut fuel).unwrap();
        assert!(
            lower_scalar_with_layouts(&input, &mut fuel).is_ok(),
            "{}",
            row["name"]
        );
    }
    for row in plan["unsupported_source_fixtures"].as_array().unwrap() {
        let mut fuel = AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
        let Err(error) = compile_source_with_admission(
            row["source"].as_str().unwrap().as_bytes(),
            TargetPointerWidth::W64,
            &mut fuel,
        ) else {
            panic!("pre-existing Unit-write rejection changed without source authority");
        };
        assert!(
            format!("{error:?}").contains("Verification(Invalid(Operation))"),
            "{error:?}"
        );
    }
}
