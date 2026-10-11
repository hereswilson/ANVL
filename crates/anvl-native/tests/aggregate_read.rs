use anvl_elaborate::compile_source_with_admission;
use anvl_native::{
    NativeInput, admit,
    emit::{EmitError, lower_scalar_with_layouts},
    layout::LayoutError,
};
use anvl_runtime::{PanicPayload, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};

const PLAN: &str =
    include_str!("../../../experiments/log-cli-001/native-aggregate-part28-plan.json");
const KERNEL: &str = include_str!("../../../examples/log-analysis/kernel.anvl");
fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}
fn source(row: &serde_json::Value) -> String {
    if row["kernel_declarations"].as_bool() == Some(true) {
        format!(
            "{}\n{}",
            KERNEL.split("fn frame_chunk(").next().unwrap(),
            row["source"].as_str().unwrap()
        )
    } else {
        row["source"].as_str().unwrap().into()
    }
}
fn input(source: &str) -> NativeInput {
    let mut fuel = budget();
    let compiled =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
            .unwrap();
    admit(compiled.program, &mut fuel).unwrap()
}

fn fixture(name: &str) {
    let plan: serde_json::Value = serde_json::from_str(PLAN).unwrap();
    let row = plan["fixtures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == name)
        .unwrap();
    let native = input(&source(row));
    let artifact = lower_scalar_with_layouts(&native, &mut budget()).unwrap();
    let expected = if row["name"] == "record" {
        0
    } else if row["name"] == "groups" {
        4
    } else if row["name"] == "loop" {
        2
    } else {
        1
    };
    assert_eq!(artifact.panics().len(), expected, "{}", row["name"]);
    for panic in artifact.panics() {
        assert!(
            panic.payload() == &PanicPayload::Bounds
                || (row["name"] == "loop" && panic.payload() == &PanicPayload::Overflow)
        );
        assert_eq!(panic.definition(), native.program().entry());
    }
}

#[test]
fn nested_record() {
    fixture("record");
}
#[test]
fn dynamic_array() {
    fixture("array");
}
#[test]
fn branch_carried_array() {
    fixture("branch");
}
#[test]
fn full_group_array() {
    fixture("groups");
}
#[test]
fn zero_length_array() {
    fixture("empty");
}
#[test]
fn repeated_constructor_loop_keeps_value_snapshots() {
    fixture("loop");
}

#[test]
fn caller_layout_fuel_is_not_reset_or_hidden() {
    let native =
        input("module main; fn main(a:u8)->u8 !{panic} { let bytes=[a;256]; bytes[0_usize] }");
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(1, 1, 1).unwrap());
    fuel.charge(1, false).unwrap();
    assert!(matches!(
        lower_scalar_with_layouts(&native, &mut fuel),
        Err(EmitError::Layout(LayoutError::Admission(_)))
    ));
}

#[test]
fn aggregate_entry_stays_explicitly_unsupported() {
    let native = input("module main; fn main(values:[u8;256])->u8 !{panic} { values[0_usize] }");
    assert!(lower_scalar_with_layouts(&native, &mut budget()).is_err());
}

#[test]
fn aggregate_equality_rejects_instead_of_emitting_scalar_ir_for_an_aggregate() {
    for source in [
        "module main; fn main(a:u8)->bool { let left=[a;2]; let right=[7_u8;2]; left == right }",
        "module main; struct Item {value:u8,} fn main(a:u8)->bool { let left=Item{value:a}; let right=Item{value:7_u8}; left != right }",
    ] {
        let native = input(source);
        assert!(matches!(
            lower_scalar_with_layouts(&native, &mut budget()),
            Err(EmitError::UnsupportedOperation)
        ));
    }
}
