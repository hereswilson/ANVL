use anvl_elaborate::compile_source_with_admission;
use anvl_native::{admit, emit::lower_scalar_with_layouts};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use serde_json::json;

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
}

/// The plan recorded this program as refused, together with the answers it
/// should give. The compiler has accepted it since December 25, 2026.
#[test]
fn replacing_a_unit_element_gives_the_recorded_answers() {
    let plan: serde_json::Value = serde_json::from_str(PLAN).unwrap();
    let mut answers = 0;
    for fixture in plan["unsupported_source_fixtures"].as_array().unwrap() {
        let source = fixture["source"].as_str().unwrap().as_bytes();
        for row in fixture["original_intended_rows"].as_array().unwrap() {
            let mut fuel =
                AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
            let compiled =
                compile_source_with_admission(source, TargetPointerWidth::W64, &mut fuel).unwrap();
            let position = RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value: row["input"][0].as_u64().unwrap().into(),
            };
            let input = MachineInput::new([position], [], [], MachineLimits::generous()).unwrap();
            let interpreter = Interpreter::new(&compiled.graph, input.clone());
            let reference = interpreter.run().semantic_observation();
            let ssa = SsaInterpreter::new(&compiled.program, input).run();
            assert_eq!(reference, ssa);
            let actual = match reference.outcome() {
                Some(Outcome::Return(RuntimeValue::Unsigned { value, .. })) => {
                    json!({"input": row["input"], "return": u64::try_from(*value).unwrap()})
                }
                Some(Outcome::Panic(info)) => {
                    json!({"input": row["input"], "panic": format!("{:?}", info.payload())})
                }
                other => panic!("{other:?}"),
            };
            assert_eq!(&actual, row);
            answers += 1;
            let admitted = admit(compiled.program, &mut fuel).unwrap();
            assert!(lower_scalar_with_layouts(&admitted, &mut fuel).is_ok());
        }
    }
    assert_eq!(answers, 4);
}
