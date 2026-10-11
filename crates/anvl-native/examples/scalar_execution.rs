//! Fixed local qualification fixture, not a general CLI or native launcher.
use std::{fs, path::PathBuf};

use anvl_elaborate::{compile_source_with_admission, execute_source_reference};
use anvl_native::{
    admit,
    emit::lower_scalar,
    scalar::ABI_VERSION,
    toolchain::{OptimizationLevel, Toolchain},
};
use anvl_runtime::{
    IntegerWidth, MachineInput, MachineLimits, Outcome, RuntimeValue, SemanticObservation,
    StructurallyValidatedOutput, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;
use serde_json::json;
use sha2::{Digest, Sha256};

const SOURCE: &str = "module main; fn main(a: u64, choose: bool, byte: u8) -> u64 { var go = choose; var selected = 42_u64; while go { selected = a; go = false; }; if choose { selected } else { 42_u64 } }";
const ROWS: [[u64; 3]; 4] = [
    [u64::MAX, 1, 255],
    [u64::MAX, 0, 0],
    [0, 1, 1],
    [4294967296, 1, 127],
];
const EXPECTED: [u64; 4] = [u64::MAX, 42, 0, 4294967296];

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn main() {
    let directory = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .expect("fresh absolute test directory"),
    )
    .canonicalize()
    .unwrap();
    assert!(fs::read_dir(&directory).unwrap().next().is_none());
    let compiled =
        compile_source_with_admission(SOURCE.as_bytes(), TargetPointerWidth::W64, &mut budget())
            .unwrap();
    let native = admit(compiled.program, &mut budget()).unwrap();
    let artifact = lower_scalar(&native).unwrap();
    let context = native.program().nominal_context().unwrap();
    let Some(CanonicalType::Function { parameters, .. }) =
        context.function_type(native.program().entry())
    else {
        panic!("admitted entry");
    };
    let mut observations = vec![];
    for (words, expected) in ROWS.into_iter().zip(EXPECTED) {
        let values = artifact.contract().decode_arguments(words).unwrap();
        assert_eq!(
            artifact.contract().encode_arguments(&values).unwrap(),
            words
        );
        let reference = execute_source_reference(
            SOURCE.as_bytes(),
            TargetPointerWidth::W64,
            values.clone(),
            MachineLimits::generous(),
            &mut budget(),
            &mut budget(),
        )
        .unwrap()
        .into_output();
        let StructurallyValidatedOutput::Complete(reference) = reference else {
            panic!("source must complete");
        };
        let reference = reference.into_observation();
        let mut ssa_budget = budget();
        let typed = values
            .into_iter()
            .zip(parameters)
            .map(|(value, parameter)| {
                ValidatedValue::from_untyped(
                    value,
                    parameter.ty.clone(),
                    context.clone(),
                    TargetPointerWidth::W64,
                    &mut ssa_budget,
                )
                .unwrap()
            })
            .collect();
        let input = MachineInput::from_typed(
            typed,
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            native.program().entry(),
            TargetPointerWidth::W64,
            &mut ssa_budget,
        )
        .unwrap();
        let ssa = SsaInterpreter::new_with_admitted_input(native.program(), input)
            .unwrap()
            .run();
        let literal = SemanticObservation::new(
            true,
            Some(Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W64,
                value: expected.into(),
            })),
            None,
            None,
            [],
            [],
            [],
        );
        assert_eq!(reference, literal);
        assert_eq!(ssa, literal);
        observations.push(json!({"input_words":words,"literal_output":[0,expected,0],"source_reference_ssa_complete_fields_match":true,"complete":true,"invalid":null,"limit":null,"host_events":[],"allocation_events":[],"inout_outputs":[]}));
    }
    let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let runner =
        PathBuf::from(std::env::var_os("ANVL_NATIVE_RUNNER").expect("trusted built runner"));
    let runner_sha = std::env::var("ANVL_NATIVE_RUNNER_SHA256").expect("trusted runner hash");
    let admission = directory.join("admission");
    fs::create_dir(&admission).unwrap();
    let mut tools = Toolchain::admit(&repository, &runner, &runner_sha, &admission).unwrap();
    let mut artifacts = vec![];
    for (name, level, ir) in [
        ("o0", OptimizationLevel::O0, artifact.ir().to_owned()),
        ("o2", OptimizationLevel::O2, artifact.ir().to_owned()),
        (
            "branch-fault",
            OptimizationLevel::O2,
            artifact
                .ir()
                .lines()
                .map(|line| {
                    if line.contains("br i1 %condition") {
                        let (_, labels) = line.split_once(", label").unwrap();
                        format!("  br i1 false, label{labels}")
                    } else {
                        line.to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n"),
        ),
        (
            "bool-fault",
            OptimizationLevel::O2,
            artifact
                .ir()
                .replace("icmp ugt i64 %a1, 1", "icmp ugt i64 %a1, 255"),
        ),
    ] {
        if name.ends_with("fault") {
            assert_ne!(ir, artifact.ir(), "fault must alter candidate");
        }
        let work = directory.join(name);
        fs::create_dir(&work).unwrap();
        let object = tools.compile(&work, &ir, level).unwrap();
        artifacts.push(json!({"name":name,"level":if level==OptimizationLevel::O0 {0}else{2},"object":object,"ir_sha256":hash(ir.as_bytes()),"object_sha256":hash(&fs::read(&object).unwrap())}));
    }
    let ssa_debug = format!("{:?}", native.program().functions());
    fs::write(directory.join("ssa-debug.txt"), ssa_debug.as_bytes()).unwrap();
    let manifest = json!({"schema":"anvl-native-scalar-execution-experiment/1","source":SOURCE,"source_sha256":hash(SOURCE.as_bytes()),"entry":native.program().entry().qualified(),"ssa_debug_sha256":hash(ssa_debug.as_bytes()),"ssa_debug_limit":"Private exact debug snapshot only, not portable canonical SSA serialization or independent producer proof.","abi":ABI_VERSION,"target":anvl_native::TARGET_TRIPLE,"observations":observations,"invalid_rows":[[7,2,0],[7,1,256]],"invalid_output":[2,0,0],"artifacts":artifacts});
    fs::write(
        directory.join("fixture.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
    println!(
        "Source/reference/SSA/literal complete-field agreement and four native objects ready: {}",
        directory.display()
    );
}
