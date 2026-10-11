//! Frozen source aggregate-read qualifier; not a production native launcher.
use anvl_elaborate::{compile_source_with_admission, execute_source_reference};
use anvl_native::{
    NativeInput, admit,
    emit::{ArtifactObservation, lower_scalar_with_layouts},
    scalar::ABI_VERSION,
    toolchain::{OptimizationLevel, Toolchain},
};
use anvl_runtime::{
    IntegerWidth, MachineInput, MachineLimits, Outcome, PanicInfo, RuntimeValue,
    SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::{CheckedOperation, Operation, PureOperation, SsaInterpreter};
use anvl_type::CanonicalType;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};
const PLAN: &str =
    include_str!("../../../experiments/log-cli-001/native-aggregate-part28-plan.json");
const STORAGE_PLAN: &str =
    include_str!("../../../experiments/log-cli-001/native-memory-part29-plan.json");
const UPDATE_PLAN: &str =
    include_str!("../../../experiments/log-cli-001/native-update-part31-plan.json");
const CALLS_PLAN: &str =
    include_str!("../../../experiments/log-cli-001/native-calls-part33-plan.json");
const KERNEL: &str = include_str!("../../../examples/log-analysis/kernel.anvl");
fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn panic_json(info: &PanicInfo) -> Value {
    json!({"definition":info.definition().qualified(),"node_owner":info.node().owner().qualified(),"node_ordinal":info.node().structural_ordinal(),"payload":format!("{:?}",info.payload())})
}
fn update_site(input: &NativeInput) -> (u32, u32) {
    input
        .program()
        .functions()
        .iter()
        .find(|function| function.function().subject() == input.program().entry())
        .unwrap()
        .function()
        .blocks_ref()
        .iter()
        .flat_map(|block| block.instructions())
        .find_map(|instruction| {
            if let Operation::Checked {
                operation: CheckedOperation::ArrayUpdate,
                arguments,
                ..
            } = instruction.operation()
            {
                Some((instruction.results()[0].id().get(), arguments[0].get()))
            } else {
                None
            }
        })
        .expect("frozen source contains an array replacement")
}
fn main() {
    let (memory_storage, array_update, private_calls) = match std::env::args().nth(2).as_deref() {
        None => (false, false, false),
        Some("--memory-storage") => (true, false, false),
        Some("--array-update") => (true, true, false),
        Some("--private-calls") => (true, false, true),
        _ => panic!("only the frozen memory-storage extension is supported"),
    };
    let directory = PathBuf::from(std::env::args_os().nth(1).expect("fresh test directory"))
        .canonicalize()
        .unwrap();
    assert!(fs::read_dir(&directory).unwrap().next().is_none());
    let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let plan: Value = serde_json::from_str(if private_calls {
        CALLS_PLAN
    } else if array_update {
        UPDATE_PLAN
    } else {
        PLAN
    })
    .unwrap();
    let storage_plan: Value = serde_json::from_str(STORAGE_PLAN).unwrap();
    let additional = if memory_storage && !array_update && !private_calls {
        storage_plan["additional_fixtures"]
            .as_array()
            .unwrap()
            .as_slice()
    } else {
        &[]
    };
    let mut fixtures = vec![];
    let mut storage_entries = vec![];
    let mut pending_artifacts = vec![];
    for specification in plan["fixtures"]
        .as_array()
        .unwrap()
        .iter()
        .chain(additional)
    {
        let name = specification["name"].as_str().unwrap();
        let bits = specification["bits"].as_u64().unwrap();
        let maximum = specification["max"].as_u64().unwrap();
        let source = if specification["kernel_declarations"].as_bool() == Some(true) {
            format!(
                "{}\n{}",
                KERNEL.split("fn frame_chunk(").next().unwrap(),
                specification["source"].as_str().unwrap()
            )
        } else {
            specification["source"].as_str().unwrap().to_owned()
        };
        let mut fuel = budget();
        let compiled =
            compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
                .unwrap();
        let native = admit(compiled.program, &mut fuel).unwrap();
        let artifact = lower_scalar_with_layouts(&native, &mut fuel).unwrap();
        if memory_storage {
            if !private_calls || !matches!(name, "nested_scalar" | "scalar_inout") {
                assert_eq!(
                    artifact.storage_version(),
                    Some("anvl-private-native-storage/1")
                );
            }
            assert!(artifact.scratch_bytes() <= 4_194_304);
            storage_entries.push(json!({"name":name,"scratch_bytes":artifact.scratch_bytes()}));
        }
        let context = native.program().nominal_context().unwrap();
        let Some(CanonicalType::Function { parameters, .. }) =
            context.function_type(native.program().entry())
        else {
            panic!("source entry");
        };
        let limits = MachineLimits::generous().with_value_elements(64_000_000);
        let mut observations = vec![];
        for row in specification["rows"].as_array().unwrap() {
            let words: [u64; 3] = std::array::from_fn(|i| row["input"][i].as_u64().unwrap());
            let values = artifact.contract().decode_arguments(words).unwrap();
            assert_eq!(
                artifact.contract().encode_arguments(&values).unwrap(),
                words
            );
            let reference = execute_source_reference(
                source.as_bytes(),
                TargetPointerWidth::W64,
                values.clone(),
                limits,
                &mut budget(),
                &mut budget(),
            )
            .unwrap()
            .into_output();
            let StructurallyValidatedOutput::Complete(reference) = reference else {
                panic!("source must complete: {name}/{row}");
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
                limits,
                context.clone(),
                native.program().entry(),
                TargetPointerWidth::W64,
                &mut ssa_budget,
            )
            .unwrap();
            let ssa = SsaInterpreter::new_with_admitted_input(native.program(), input)
                .unwrap()
                .run();
            let (outcome, output, description) = if let Some(expected) = row["return"].as_u64() {
                let width = if bits == 8 {
                    IntegerWidth::W8
                } else {
                    IntegerWidth::W64
                };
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
                    panic!("literal requires panic: {name}/{row}");
                };
                assert_eq!(
                    format!("{:?}", info.payload()),
                    row["panic"].as_str().unwrap()
                );
                let slot = artifact
                    .panics()
                    .iter()
                    .position(|value| value == info)
                    .expect("exact original PanicInfo");
                let mut description = panic_json(info);
                description["kind"] = json!("panic");
                (
                    Outcome::Panic(info.clone()),
                    [1, slot as u64, 0],
                    description,
                )
            };
            let literal =
                SemanticObservation::new(true, Some(outcome.clone()), None, None, [], [], []);
            assert_eq!(reference, literal, "source {name}/{row}");
            assert_eq!(ssa, literal, "SSA {name}/{row}");
            let decoded = match outcome {
                Outcome::Return(value) => ArtifactObservation::Return(value),
                Outcome::Panic(info) => ArtifactObservation::Panic(info),
                _ => unreachable!(),
            };
            assert_eq!(artifact.decode_output(output).unwrap(), decoded);
            observations.push(json!({"input_words":words,"expected_output_words":output,"expected_outcome":description,"source_reference_ssa_complete_fields_match":true}));
        }
        let invalid: Vec<[u64; 3]> = specification["invalid"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| std::array::from_fn(|i| row[i].as_u64().unwrap()))
            .collect();
        for words in &invalid {
            assert!(artifact.contract().decode_arguments(*words).is_err());
        }
        let root = directory.join(name);
        fs::create_dir(&root).unwrap();
        let debug = format!("{:?}", native.program().functions());
        fs::write(root.join("ssa-debug.txt"), debug.as_bytes()).unwrap();
        let mut candidates = vec![
            ("o0", OptimizationLevel::O0, artifact.ir().to_owned()),
            ("o2", OptimizationLevel::O2, artifact.ir().to_owned()),
        ];
        for fault in specification["faults"].as_array().unwrap() {
            let fault = fault.as_str().unwrap();
            let mutant = match fault {
                "normal-copyback-fault" => artifact
                    .ir()
                    .lines()
                    .map(|line| {
                        if line.contains("store i64 %v") && line.contains("ptr %out_field1,") {
                            "  store i64 0, ptr %out_field1, align 8".to_owned()
                        } else {
                            line.to_owned()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
                "aggregate-copyback-fault" => artifact
                    .ir()
                    .lines()
                    .map(|line| {
                        if line.contains("call void @llvm.memcpy.inline")
                            && line.contains("%out_data1,")
                        {
                            let start = line.rfind("ptr align ").unwrap();
                            let end = line[start..].find(", i64 ").unwrap() + start;
                            format!("{}ptr align 1 %a0{}", &line[..start], &line[end..])
                        } else {
                            line.to_owned()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
                "panic-owner-fault" => {
                    let slot = artifact
                        .panics()
                        .iter()
                        .position(|p| {
                            p.definition() != native.program().entry()
                                && p.payload() == &anvl_runtime::PanicPayload::DivideByZero
                        })
                        .unwrap();
                    let wrong = artifact
                        .panics()
                        .iter()
                        .position(|p| {
                            p.definition() == native.program().entry()
                                && p.payload() == &anvl_runtime::PanicPayload::DivideByZero
                        })
                        .unwrap();
                    let seam = format!("i64 {slot}, 2");
                    assert_eq!(artifact.ir().matches(&seam).count(), 1);
                    artifact.ir().replacen(&seam, &format!("i64 {wrong}, 2"), 1)
                }
                "update-store-fault" if array_update => {
                    let (id, _) = update_site(&native);
                    let line = artifact
                        .ir()
                        .lines()
                        .find(|line| {
                            line.contains("store i8 ")
                                && line.contains(&format!("ptr %update_ptr{id},"))
                        })
                        .unwrap();
                    artifact.ir().replacen(
                        line,
                        &format!("  store i8 0, ptr %update_ptr{id}, align 1"),
                        1,
                    )
                }
                "update-snapshot-fault" if array_update => {
                    let (id, base) = update_site(&native);
                    let seam = format!("ptr %checked{id}, i64 0");
                    assert_eq!(artifact.ir().matches(&seam).count(), 2);
                    artifact
                        .ir()
                        .replace(&seam, &format!("ptr %v{base}, i64 0"))
                }
                "update-tag-fault" if array_update => {
                    let (id, _) = update_site(&native);
                    let seam = format!("i1 %ok{id}, 0");
                    assert_eq!(artifact.ir().matches(&seam).count(), 1);
                    artifact.ir().replacen(&seam, "i1 true, 0", 1)
                }
                "bounds-fault" => {
                    let line = artifact
                        .ir()
                        .lines()
                        .find(|line| {
                            line.contains("%tag")
                                && line.contains("insertvalue")
                                && line.contains("i1 %ok")
                        })
                        .unwrap();
                    let start = line.find("i1 %ok").unwrap();
                    let end = line[start..].find(", 0").unwrap() + start;
                    artifact.ir().replacen(
                        line,
                        &format!("{}i1 true{}", &line[..start], &line[end..]),
                        1,
                    )
                }
                "element-fault" => {
                    let entry = native
                        .program()
                        .functions()
                        .iter()
                        .find(|f| f.function().subject() == native.program().entry())
                        .unwrap()
                        .function();
                    let first = entry.blocks_ref()[0].parameters()[0].id().get();
                    let second = entry.blocks_ref()[0].parameters()[1].id().get();
                    let line = artifact
                        .ir()
                        .lines()
                        .find(|line| line.contains(&format!("store i64 %v{first}, ptr %construct")))
                        .unwrap();
                    artifact.ir().replacen(
                        line,
                        &line.replace(&format!("i64 %v{first},"), &format!("i64 %v{second},")),
                        1,
                    )
                }
                "narrow-fault" => {
                    let line = artifact
                        .ir()
                        .lines()
                        .find(|line| line.contains("%word") && line.contains(" = zext i8 %loaded"))
                        .unwrap();
                    let (word, _) = line.trim().split_once(" = ").unwrap();
                    let temporary = word.replace("%word", "%unmasked_word");
                    artifact.ir().replacen(
                        line,
                        &format!(
                            "{}\n  {word} = and i64 {temporary}, 127",
                            line.replacen(word, &temporary, 1)
                        ),
                        1,
                    )
                }
                "snapshot-fault" if memory_storage => {
                    let entry = native
                        .program()
                        .functions()
                        .iter()
                        .find(|function| function.function().subject() == native.program().entry())
                        .unwrap()
                        .function();
                    let (result, source, alternate) = entry
                        .blocks_ref()
                        .iter()
                        .flat_map(|block| block.instructions())
                        .find_map(|instruction| {
                            let Operation::Pure {
                                operation: PureOperation::Array,
                                arguments,
                                ..
                            } = instruction.operation()
                            else {
                                return None;
                            };
                            let [left, right] = arguments.as_ref() else {
                                return None;
                            };
                            Some((instruction.results()[0].id().get(), left.get(), right.get()))
                        })
                        .expect("frozen pair constructor holds both same-sized loop snapshots");
                    let original = format!("ptr align 1 %v{source}, i64 256");
                    let line = artifact
                        .ir()
                        .lines()
                        .find(|line| {
                            line.contains("call void @llvm.memcpy.inline.")
                                && line.contains(&format!("ptr align 1 %construct{result}_0,"))
                                && line.contains(&original)
                        })
                        .unwrap();
                    artifact.ir().replacen(
                        line,
                        &line.replace(&original, &format!("ptr align 1 %v{alternate}, i64 256")),
                        1,
                    )
                }
                _ => panic!("frozen artifact fault"),
            };
            assert_ne!(mutant, artifact.ir());
            candidates.push((fault, OptimizationLevel::O2, mutant));
        }
        if specification.get("panic_copyback_probe").is_some() {
            let entry = native
                .program()
                .functions()
                .iter()
                .find(|f| f.function().subject() == native.program().entry())
                .unwrap()
                .function();
            let instruction = entry
                .blocks_ref()
                .iter()
                .flat_map(|b| b.instructions())
                .find(|i| {
                    matches!(
                        i.operation(),
                        Operation::Checked {
                            operation: CheckedOperation::Call { .. },
                            ..
                        }
                    )
                })
                .unwrap();
            let call_id = instruction.results()[0].id().get();
            let Operation::Checked {
                operation: CheckedOperation::Call { callee, .. },
                ..
            } = instruction.operation()
            else {
                unreachable!()
            };
            let callee_id = native
                .program()
                .functions()
                .iter()
                .position(|f| f.function().subject() == callee)
                .unwrap();
            let mut probe = artifact.ir().to_owned();
            let begin = probe.find("define void @anvl_entry_v1").unwrap();
            let condition = probe[begin..].find("  %checked_condition").unwrap() + begin;
            let end = probe[condition..].find("\ne").unwrap() + condition;
            // This test-only observer reads BOTH call output fields before branching.
            // It is not emitted by the compiler and does not change ANVL semantics.
            let observer = format!(
                "  %probe_array_ptr = getelementptr {{ i64, i64, i64, ptr, i64 }}, ptr %call{call_id}, i64 0, i32 3\n  %probe_array = load ptr, ptr %probe_array_ptr, align 8\n  %probe_byte = load i8, ptr %probe_array, align 1\n  %probe_word = zext i8 %probe_byte to i64\n  %probe_scalar_ptr = getelementptr {{ i64, i64, i64, ptr, i64 }}, ptr %call{call_id}, i64 0, i32 4\n  %probe_scalar = load i64, ptr %probe_scalar_ptr, align 8\n  %probe_sum = add i64 %probe_word, %probe_scalar\n  store i64 0, ptr %out, align 8\n  store i64 %probe_sum, ptr %out_value, align 8\n  ret void\n"
            );
            // Keep all later original blocks: only replace this checked terminator.
            let tail_end = probe[condition..].find('\n').unwrap() + condition + 1;
            let branch_end = probe[tail_end..].find('\n').unwrap() + tail_end + 1;
            assert!(probe[tail_end..branch_end].contains("br i1 %checked_condition"));
            assert!(branch_end <= end);
            probe.replace_range(condition..branch_end, &observer);
            candidates.push((
                "panic-copyback-probe-o0",
                OptimizationLevel::O0,
                probe.clone(),
            ));
            candidates.push((
                "panic-copyback-probe-o2",
                OptimizationLevel::O2,
                probe.clone(),
            ));
            let function_start = probe
                .find(&format!("define internal void @anvl_f{callee_id}("))
                .unwrap();
            let function_end = probe[function_start..].find("\n}\n").unwrap() + function_start;
            let body = &probe[function_start..function_end];
            for fault in specification["panic_copyback_probe"]["faults"]
                .as_array()
                .unwrap()
            {
                let fault = fault.as_str().unwrap();
                let lines: Vec<_> = body.lines().collect();
                let line = lines
                    .iter()
                    .rev()
                    .find(|line| {
                        if fault == "panic-scalar-copyback-fault" {
                            line.contains("store i64 %v") && line.contains("ptr %out_field2,")
                        } else {
                            line.contains("call void @llvm.memcpy.inline")
                                && line.contains("%out_data1,")
                        }
                    })
                    .unwrap();
                let replacement = if fault == "panic-scalar-copyback-fault" {
                    "  store i64 0, ptr %out_field2, align 8".to_owned()
                } else {
                    let start = line.rfind("ptr align ").unwrap();
                    let end = line[start..].find(", i64 ").unwrap() + start;
                    format!("{}ptr align 1 %a0{}", &line[..start], &line[end..])
                };
                let offset = body.rfind(*line).unwrap() + function_start;
                let mut mutant = probe.clone();
                mutant.replace_range(offset..offset + line.len(), &replacement);
                candidates.push((fault, OptimizationLevel::O2, mutant));
            }
        }
        let mut artifacts = vec![];
        for (candidate, level, ir) in candidates {
            let work = root.join(candidate);
            artifacts.push(json!({"name":candidate,"level":if level==OptimizationLevel::O0 {0}else{2},"object":work.join("module.o"),"ir_sha256":hash(ir.as_bytes()),"object_sha256":null}));
            pending_artifacts.push((fixtures.len(), artifacts.len() - 1, work, level, ir));
        }
        fixtures.push(json!({"name":name,"bits":bits,"max":maximum,"source":source,"source_sha256":hash(source.as_bytes()),"entry":native.program().entry().qualified(),"ssa_debug_sha256":hash(debug.as_bytes()),"panics":artifact.panics().iter().map(panic_json).collect::<Vec<_>>(),"observations":observations,"invalid_rows":invalid,"artifacts":artifacts}));
    }
    // Prepare every source/oracle/control before paying repeated SDK admission.
    println!(
        "All {} source/reference/SSA fixture sets prepared; compiling {} artifacts",
        fixtures.len(),
        pending_artifacts.len()
    );
    let runner = PathBuf::from(std::env::var_os("ANVL_NATIVE_RUNNER").expect("pinned runner"));
    let runner_sha = std::env::var("ANVL_NATIVE_RUNNER_SHA256").unwrap();
    let admission = directory.join("admission");
    fs::create_dir(&admission).unwrap();
    let mut tools = Toolchain::admit(&repository, &runner, &runner_sha, &admission).unwrap();
    for (fixture, artifact, work, level, ir) in pending_artifacts {
        fs::create_dir(&work).unwrap();
        println!(
            "{}/{}: compiling native object",
            fixtures[fixture]["name"], fixtures[fixture]["artifacts"][artifact]["name"]
        );
        let object = tools.compile(&work, &ir, level).unwrap();
        fixtures[fixture]["artifacts"][artifact]["object_sha256"] =
            json!(hash(&fs::read(object).unwrap()));
    }
    let fixture_bytes = serde_json::to_vec_pretty(&json!({"schema":"anvl-native-aggregate-experiment/1","abi":ABI_VERSION,"target":anvl_native::TARGET_TRIPLE,"kernel_sha256":hash(KERNEL.as_bytes()),"fixtures":fixtures})).unwrap();
    fs::write(directory.join("fixture.json"), &fixture_bytes).unwrap();
    if memory_storage {
        fs::write(directory.join("storage.json"), serde_json::to_vec_pretty(&json!({"schema":"anvl-native-storage-experiment/1","version":"anvl-private-native-storage/1","fixture_sha256":hash(&fixture_bytes),"fixtures":storage_entries})).unwrap()).unwrap();
    }
}
