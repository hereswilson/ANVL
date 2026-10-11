//! Actual ANVL-owned startup; no host-provided buffers or groups.
use anvl_elaborate::{
    Compilation, CompilationLimits, ElaborationLimits,
    compile_source_with_admission_and_compilation_limits,
};
use anvl_runtime::{
    EvaluationLimit, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use anvl_ssa::SsaInterpreter;
use std::time::Instant;

#[path = "../examples/support/admission_alloc.rs"]
mod allocation;

#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

const KERNEL: &str = include_str!("../../../examples/log-analysis/kernel.anvl");
const STARTUP: &str = include_str!("../../../examples/log-analysis/startup.anvl");

fn source() -> String {
    assert_eq!(KERNEL.matches("fn main(").count(), 1);
    format!(
        "{}\n{STARTUP}\nfn main() -> Workspace !{{}} {{ start_workspace() }}",
        KERNEL.replace("fn main(", "fn decimal_entry(")
    )
}

fn budget() -> AdmissionBudget {
    // Explicit test allowance for validating the entire >1M-element result.
    AdmissionBudget::new(AdmissionLimits::new(16_000_000, 10_000, 128).unwrap())
}

fn compile(source: &str, target: TargetPointerWidth) -> Compilation {
    // Existing whole-kernel composition profile, not new compiler defaults.
    let limits = CompilationLimits {
        type_check: anvl_type::TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 262_144)
            .unwrap(),
        semantic: SemanticLimits::new(
            64, 8192, 8192, 131_072, 8192, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512, 524_288,
        )
        .unwrap(),
        elaboration: ElaborationLimits::new(64, 8192, 128),
        ..CompilationLimits::default()
    };
    compile_source_with_admission_and_compilation_limits(
        source.as_bytes(),
        target,
        &mut budget(),
        limits,
    )
    .expect("the real source-owned workspace must compile")
}

fn execute(
    compiled: &Compilation,
    target: TargetPointerWidth,
    limits: MachineLimits,
    ssa: bool,
) -> SemanticObservation {
    let mut admission = budget();
    let program = &compiled.program;
    let context = program.nominal_context().unwrap();
    let input = MachineInput::from_typed(
        vec![], // All startup values must be produced by the ANVL source.
        [],
        [],
        limits,
        context.clone(),
        program.entry(),
        target,
        &mut admission,
    )
    .unwrap();
    let observation = if ssa {
        SsaInterpreter::new_with_admitted_input(program, input)
            .unwrap()
            .run()
    } else {
        Interpreter::new_with_admitted_input(&compiled.graph, input)
            .unwrap()
            .run()
            .into_semantic_observation()
    };
    let output = observation
        .validate_structure(context, program.entry(), target, &mut admission)
        .unwrap_or_else(|error| panic!("startup output validation: {:?}", error.reason));
    match output {
        StructurallyValidatedOutput::Complete(value) => value.into_observation(),
        StructurallyValidatedOutput::Stopped(value) => value,
    }
}

fn zeros(value: &RuntimeValue, length: usize, width: IntegerWidth) {
    let RuntimeValue::Array(values) = value else {
        panic!("expected array")
    };
    assert_eq!(values.len(), length);
    // Inspect every element; a first/last-only checksum could miss an interior bug.
    for item in values {
        assert_eq!(*item, RuntimeValue::Unsigned { width, value: 0 });
    }
}

fn assert_workspace(observation: &SemanticObservation, target: TargetPointerWidth) {
    assert!(observation.complete());
    assert_eq!(observation.limit(), None);
    assert_eq!(observation.invalid(), None);
    assert!(observation.inout_outputs().is_empty());
    assert!(observation.host_events().is_empty());
    assert!(observation.allocation_events().is_empty());
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = observation.outcome() else {
        panic!("startup must return a checked Workspace record")
    };
    assert_eq!(fields.len(), 6);
    zeros(&fields[0], 65536, IntegerWidth::W8);
    zeros(&fields[1], 4096, IntegerWidth::W8);
    zeros(&fields[2], 256, IntegerWidth::W8);
    zeros(&fields[3], 256, IntegerWidth::W8);
    let RuntimeValue::Array(groups) = &fields[4] else {
        panic!("expected group table")
    };
    assert_eq!(groups.len(), 4096);
    let pointer = match target {
        TargetPointerWidth::W32 => IntegerWidth::Pointer32,
        TargetPointerWidth::W64 => IntegerWidth::Pointer64,
    };
    for group in groups {
        let RuntimeValue::Record { fields, .. } = group else {
            panic!("expected Group")
        };
        assert_eq!(fields.len(), 5);
        assert_eq!(
            fields[0],
            RuntimeValue::Unsigned {
                width: pointer,
                value: 0
            }
        );
        zeros(&fields[1], 256, IntegerWidth::W8);
        for value in &fields[2..] {
            assert_eq!(
                *value,
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W64,
                    value: 0
                }
            );
        }
    }
    zeros(&fields[5], 4096, pointer);
}

#[test]
fn actual_anvl_workspace_initializes_without_host_arguments() {
    let source = source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile(&source, target);
        for ssa in [false, true] {
            // Diagnostic startup allowance only, not whole-CLI qualification.
            let observation = execute(
                &compiled,
                target,
                MachineLimits::generous().with_value_elements(8_000_000),
                ssa,
            );
            assert_workspace(&observation, target);
        }
    }
}

#[test]
fn default_element_budget_still_rejects_the_full_workspace() {
    let source = source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile(&source, target);
        for ssa in [false, true] {
            let observation = execute(&compiled, target, MachineLimits::generous(), ssa);
            assert!(!observation.complete());
            assert_eq!(observation.limit(), Some(EvaluationLimit::ValueElements));
            assert_eq!(observation.invalid(), None);
            assert!(observation.host_events().is_empty());
        }
    }
}

#[test]
#[ignore = "bounded isolated allocation/timing observation; run with one test thread"]
fn measure_source_owned_startup() {
    allocation::self_check();
    let workspace = source();
    let repeated = "module main; fn main() -> [u8; 256] !{} { [7_u8; 256] }";
    let explicit = format!(
        "module main; fn main() -> [u8; 256] !{{}} {{ [{}] }}",
        ["7_u8"; 256].join(",")
    );
    // The manageable explicit list is an observed comparator, not a claim that
    // materializing a million source nodes would be a sensible full-workspace baseline.
    println!(
        "case,target,sample,phase,engine,ns,requested_bytes,peak_delta_bytes,live_delta_bytes,source_bytes,semantic_nodes,executable_nodes,ssa_instructions"
    );
    for sample in 0..4 {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let cases = if sample % 2 == 0 {
                [
                    ("workspace", workspace.as_str()),
                    ("repeat256", repeated),
                    ("list256", explicit.as_str()),
                ]
            } else {
                [
                    ("list256", explicit.as_str()),
                    ("repeat256", repeated),
                    ("workspace", workspace.as_str()),
                ]
            };
            for (name, source) in cases {
                let base = allocation::reset();
                let started = Instant::now();
                let compiled = compile(source, target);
                let elapsed = started.elapsed().as_nanos();
                let memory = allocation::snapshot(base);
                let dimensions = (
                    source.len(),
                    compiled.semantic.nodes().len(),
                    compiled.graph.nodes().len(),
                    compiled
                        .program
                        .functions()
                        .iter()
                        .flat_map(|f| f.function().blocks_ref())
                        .map(|block| block.instructions().len())
                        .sum::<usize>(),
                );
                println!(
                    "{name},{target:?},{sample},compile_admit,shared,{elapsed},{},{},{},{},{},{},{}",
                    memory[0],
                    memory[1],
                    memory[2],
                    dimensions.0,
                    dimensions.1,
                    dimensions.2,
                    dimensions.3
                );
                for ssa in if sample % 2 == 0 {
                    [false, true]
                } else {
                    [true, false]
                } {
                    let base = allocation::reset();
                    let live_before = allocation::live();
                    let started = Instant::now();
                    let observation = execute(
                        &compiled,
                        target,
                        MachineLimits::generous().with_value_elements(8_000_000),
                        ssa,
                    );
                    let elapsed = started.elapsed().as_nanos();
                    let memory = allocation::requests_and_peak(base);
                    let live_delta = allocation::live() as i128 - live_before as i128;
                    if name == "workspace" {
                        assert_workspace(&observation, target);
                    } else {
                        assert!(observation.complete());
                        assert_eq!(observation.limit(), None);
                        assert_eq!(observation.invalid(), None);
                        let Some(Outcome::Return(RuntimeValue::Array(values))) =
                            observation.outcome()
                        else {
                            panic!("buffer comparison must return an array")
                        };
                        assert_eq!(values.len(), 256);
                        for value in values {
                            assert_eq!(
                                *value,
                                RuntimeValue::Unsigned {
                                    width: IntegerWidth::W8,
                                    value: 7
                                }
                            );
                        }
                    }
                    let engine = if ssa { "ssa" } else { "reference" };
                    println!(
                        "{name},{target:?},{sample},execute_validate,{engine},{elapsed},{},{},{live_delta},{},{},{},{}",
                        memory[0],
                        memory[1],
                        dimensions.0,
                        dimensions.1,
                        dimensions.2,
                        dimensions.3
                    );
                }
            }
        }
    }
}
