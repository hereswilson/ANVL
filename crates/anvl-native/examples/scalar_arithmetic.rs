//! Frozen part26 correctness producer, not a general native launcher.
use std::{fs, path::PathBuf};

use anvl_elaborate::{compile_source_with_admission, execute_source_reference};
use anvl_native::{
    admit,
    emit::{ArtifactObservation, lower_scalar},
    scalar::ABI_VERSION,
    toolchain::{OptimizationLevel, Toolchain},
};
use anvl_runtime::{
    IntegerWidth, MachineInput, MachineLimits, Outcome, PanicInfo, RuntimeValue,
    SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const PLAN: &str =
    include_str!("../../../experiments/log-cli-001/native-arithmetic-part26-plan.json");

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn word(value: &Value, max: u64, bits: u64) -> u64 {
    if let Some(number) = value.as_u64() {
        return number;
    }
    match value.as_str().unwrap() {
        "max" => max,
        "max_minus_1" => max - 1,
        "max_minus_3" => max - 3,
        "bits" => bits,
        "bits_minus_1" => bits - 1,
        _ => panic!("closed frozen literal"),
    }
}
fn panic_json(info: &PanicInfo) -> Value {
    json!({"definition":info.definition().qualified(),"node_owner":info.node().owner().qualified(),"node_ordinal":info.node().structural_ordinal(),"payload":format!("{:?}",info.payload())})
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
    let plan: Value = serde_json::from_str(PLAN).unwrap();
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
    let mut fixtures = vec![];
    for specification in plan["widths"].as_array().unwrap() {
        let ty = specification["type"].as_str().unwrap();
        let bits = specification["bits"].as_u64().unwrap();
        let max = specification["max"].as_u64().unwrap();
        let width = match ty {
            "u8" => IntegerWidth::W8,
            "u32" => IntegerWidth::W32,
            "u64" => IntegerWidth::W64,
            "usize" => IntegerWidth::Pointer64,
            _ => panic!("frozen width"),
        };
        let source = plan["source_template"].as_str().unwrap().replace("TY", ty);
        let compiled = compile_source_with_admission(
            source.as_bytes(),
            TargetPointerWidth::W64,
            &mut budget(),
        )
        .unwrap();
        let native = admit(compiled.program, &mut budget()).unwrap();
        let artifact = lower_scalar(&native).unwrap();
        let context = native.program().nominal_context().unwrap();
        let Some(CanonicalType::Function { parameters, .. }) =
            context.function_type(native.program().entry())
        else {
            panic!("entry type");
        };
        let mut observations = vec![];
        for row in plan["rows"].as_array().unwrap() {
            let words = [
                word(&row["a"], max, bits),
                word(&row["b"], max, bits),
                row["op"].as_u64().unwrap(),
            ];
            let values = artifact.contract().decode_arguments(words).unwrap();
            assert_eq!(
                artifact.contract().encode_arguments(&values).unwrap(),
                words
            );
            let reference = execute_source_reference(
                source.as_bytes(),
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
            let (outcome, output, expected_json) = if row.get("return").is_some() {
                let expected = word(&row["return"], max, bits);
                (
                    Outcome::Return(RuntimeValue::Unsigned {
                        width,
                        value: expected.into(),
                    }),
                    [0, expected, 0],
                    json!({"kind":"return","width_bits":bits,"value":expected}),
                )
            } else {
                let Some(Outcome::Panic(info)) = reference.outcome() else {
                    panic!("literal expected panic: {row}");
                };
                assert_eq!(
                    format!("{:?}", info.payload()),
                    row["panic"].as_str().unwrap()
                );
                let index = artifact
                    .panics()
                    .iter()
                    .position(|entry| entry == info)
                    .expect("exact source subject in artifact table");
                let mut description = panic_json(info);
                description["kind"] = json!("panic");
                (
                    Outcome::Panic(info.clone()),
                    [1, index as u64, 0],
                    description,
                )
            };
            let literal =
                SemanticObservation::new(true, Some(outcome.clone()), None, None, [], [], []);
            assert_eq!(reference, literal, "{ty}: {row}");
            assert_eq!(ssa, literal, "{ty}: {row}");
            let decoded = match outcome {
                Outcome::Return(value) => ArtifactObservation::Return(value),
                Outcome::Panic(info) => ArtifactObservation::Panic(info),
                _ => unreachable!(),
            };
            assert_eq!(artifact.decode_output(output).unwrap(), decoded);
            observations.push(json!({"input_words":words,"expected_output_words":output,"expected_outcome":expected_json,"source_reference_ssa_complete_fields_match":true}));
        }
        let mut invalid = vec![[0, 0, 256]];
        if bits < 64 {
            invalid.extend([[max + 1, 0, 0], [0, max + 1, 0]]);
        }
        for row in &invalid {
            assert!(artifact.contract().decode_arguments(*row).is_err());
        }
        let root = directory.join(ty);
        fs::create_dir(&root).unwrap();
        let mut candidates = vec![
            ("o0", OptimizationLevel::O0, artifact.ir().to_owned()),
            ("o2", OptimizationLevel::O2, artifact.ir().to_owned()),
        ];
        if ty == "u64" {
            let line = artifact
                .ir()
                .lines()
                .find(|line| line.contains("= xor i1 %bad_arithmetic"))
                .unwrap();
            let (name, _) = line.split_once(" = ").unwrap();
            candidates.push((
                "overflow-fault",
                OptimizationLevel::O2,
                artifact
                    .ir()
                    .replacen(line, &format!("{name} = or i1 true, false"), 1),
            ));
            let line = artifact
                .ir()
                .lines()
                .find(|line| line.contains("%cmp") && line.contains("icmp ult i64"))
                .unwrap();
            candidates.push((
                "signed-fault",
                OptimizationLevel::O2,
                artifact
                    .ir()
                    .replacen(line, &line.replace("icmp ult", "icmp slt"), 1),
            ));
            assert_eq!(
                artifact.panics()[0].payload(),
                artifact.panics()[1].payload()
            );
            assert_ne!(artifact.panics()[0].node(), artifact.panics()[1].node());
            let line = artifact
                .ir()
                .lines()
                .find(|line| line.ends_with(", i64 0, 2"))
                .unwrap();
            candidates.push((
                "panic-site-fault",
                OptimizationLevel::O2,
                artifact
                    .ir()
                    .replacen(line, &line.replace(", i64 0, 2", ", i64 1, 2"), 1),
            ));
        }
        let mut artifacts = vec![];
        for (name, level, ir) in candidates {
            if name.ends_with("fault") {
                assert_ne!(ir, artifact.ir());
            }
            let work = root.join(name);
            fs::create_dir(&work).unwrap();
            let object = tools.compile(&work, &ir, level).unwrap();
            artifacts.push(json!({"name":name,"level":if level==OptimizationLevel::O0 {0}else{2},"object":object,"ir_sha256":hash(ir.as_bytes()),"object_sha256":hash(&fs::read(&object).unwrap())}));
        }
        let debug = format!("{:?}", native.program().functions());
        fs::write(root.join("ssa-debug.txt"), debug.as_bytes()).unwrap();
        fixtures.push(json!({"type":ty,"bits":bits,"max":max,"source":source,"source_sha256":hash(source.as_bytes()),"entry":native.program().entry().qualified(),"ssa_debug_sha256":hash(debug.as_bytes()),"panics":artifact.panics().iter().map(panic_json).collect::<Vec<_>>(),"observations":observations,"invalid_rows":invalid,"artifacts":artifacts}));
        println!(
            "{ty}: {} exact source/reference/SSA rows; native objects ready",
            observations.len()
        );
    }
    fs::write(directory.join("fixture.json"),serde_json::to_vec_pretty(&json!({"schema":"anvl-native-arithmetic-experiment/1","abi":ABI_VERSION,"target":anvl_native::TARGET_TRIPLE,"fixtures":fixtures})).unwrap()).unwrap();
}
