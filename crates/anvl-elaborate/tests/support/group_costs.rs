//! Isolated matched grouping measurements; run one ignored test per child.
use super::*;
use std::{hint::black_box, time::Instant};

#[path = "../../examples/support/admission_alloc.rs"]
#[allow(dead_code)]
mod allocation;
// A global allocator also instruments every ordinary, parallel test in this binary.
#[cfg(feature = "log003-costs")]
#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

struct Fixture {
    compiled: Compilation,
    arguments: Vec<RuntimeValue>,
    original_rows: Vec<RuntimeValue>,
    expected_rows: Vec<RuntimeValue>,
    expected_order: RuntimeValue,
    result: (u8, usize),
}

fn frozen_source(indexed: bool) -> String {
    if !indexed {
        return grouping_source();
    }
    let original =
        include_str!("../../../../experiments/log-cli-001/decoder-evidence/group-linear.anvl");
    let start = original.find("fn fold_record(").unwrap();
    let end = original.find("fn prepare_record(").unwrap();
    let candidate =
        include_str!("../../../../experiments/log-cli-001/decoder-evidence/index-helper.anvl");
    let whole = format!("{}{}\n{}", &original[..start], candidate, &original[end..]);
    format!(
        "{}\nfn main(inout groups:[Group;4096],inout order:[usize;4096],used:usize,bytes:[u8;256],length:usize,selected:bool,status:u8,duration:u64,maximum_groups:usize,counter_max:u64)->FoldResult !{{panic}} {{ fold_record(inout groups,inout order,used,SelectedRecord{{status:status,selected:selected,length:length,bytes:bytes,level:1_u8,duration_ms:duration}},maximum_groups,counter_max) }}",
        whole.replace("fn main(", "fn decimal_entry(")
    )
}

fn fixture(
    target: TargetPointerWidth,
    indexed: bool,
    size: usize,
    long: bool,
    scenario: &str,
) -> Fixture {
    // This historical comparison stays frozen as the live application grows.
    let source = frozen_source(indexed);
    let compiled = compile_source_with_admission_and_compilation_limits(
        source.as_bytes(),
        target,
        &mut budget(),
        CompilationLimits {
            elaboration: ElaborationLimits::new(64, 4096, 128),
            ..compilation_limits()
        },
    )
    .unwrap();
    let prefix = if long { "x".repeat(251) } else { String::new() };
    let used = if scenario == "insert" { size - 1 } else { size };
    let mut rows = initial_groups(&compiled, target);
    for (index, row) in rows.iter_mut().enumerate().take(used) {
        *row = group_value(
            &compiled,
            target,
            format!("{prefix}g{index:04}").as_bytes(),
            165,
            [1, 7, 7],
        );
    }
    let mut expected_rows = rows.clone();
    let mut expected_prefix: Vec<_> = (0..used).collect();
    let (key, result) = match scenario {
        "hit" => {
            let key = format!("{prefix}g{:04}", size - 1);
            expected_rows[size - 1] =
                group_value(&compiled, target, key.as_bytes(), 165, [2, 10, 7]);
            (key, (0, used))
        }
        "miss" => (format!("{prefix}z0000"), (7, used)),
        "insert" => {
            let key = format!("{prefix}a0000");
            expected_rows[used] = group_value(&compiled, target, key.as_bytes(), 90, [1, 3, 3]);
            expected_prefix.insert(0, used);
            (key, (0, used + 1))
        }
        _ => panic!("unknown scenario"),
    };
    let original_rows = rows.clone();
    let mut arguments = group_arguments(
        target,
        rows,
        (used, size, u64::MAX, key.as_bytes(), true, 0, 3),
    );
    if indexed {
        arguments.insert(1, order_value(target, &(0..used).collect::<Vec<_>>()));
    }
    let expected_order = order_value(target, &expected_prefix);
    Fixture {
        compiled,
        arguments,
        original_rows,
        expected_rows,
        expected_order,
        result,
    }
}

fn check_linear(output: &SemanticObservation, target: TargetPointerWidth, fixture: &Fixture) {
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("FoldResult");
    };
    assert_eq!(
        fields.as_ref(),
        [
            unsigned(IntegerWidth::W8, fixture.result.0.into()),
            unsigned(pointer(target), fixture.result.1 as u128)
        ]
    );
    let [RuntimeValue::Array(rows)] = output.inout_outputs() else {
        panic!("group copyback");
    };
    assert_eq!(rows.len(), 4096);
    for (index, (actual, expected)) in rows.iter().zip(&fixture.expected_rows).enumerate() {
        assert_eq!(actual, expected, "row{index}");
    }
}

fn measure(target: TargetPointerWidth, size: usize, long: bool, scenario: &str) {
    if cfg!(debug_assertions) || !cfg!(feature = "log003-costs") {
        panic!("run one measurement at a time with --release --features log003-costs");
    }
    allocation::self_check();
    let fixtures = [
        fixture(target, false, size, long, scenario),
        fixture(target, true, size, long, scenario),
    ];
    let mut previous = [None; 4];
    println!(
        "implementation,engine,width,size,key_bytes,scenario,sample,ordinal,input_ns,input_base,input_requested,input_peak,run_ns,run_base,run_requested,run_peak,output_ns,output_base,output_requested,output_peak,reference_transitions,reference_elements,reference_logical_bytes,complete,limit,status"
    );
    // Round0 is retained warmup; rounds1..3 are the measured repetitions.
    // Rotate all four implementation/engine orders instead of always running baseline first.
    for sample in 0..4 {
        for offset in 0..4 {
            let cell = (sample + offset) % 4;
            let indexed = cell / 2 == 1;
            let ssa = cell % 2 == 1;
            let fixture = &fixtures[cell / 2];
            let context = fixture.compiled.program.nominal_context().unwrap();
            let CanonicalType::Function { parameters, .. } = context
                .function_type(fixture.compiled.program.entry())
                .unwrap()
            else {
                panic!("function")
            };
            let mut admission =
                AdmissionBudget::new(AdmissionLimits::new(8_000_000, 32_000, 128).unwrap());
            let base = allocation::reset();
            let input_base = base;
            let start = Instant::now();
            let typed = fixture
                .arguments
                .iter()
                .cloned()
                .zip(parameters)
                .map(|(value, parameter)| {
                    ValidatedValue::from_untyped(
                        value,
                        parameter.ty.clone(),
                        context.clone(),
                        target,
                        &mut admission,
                    )
                    .unwrap()
                })
                .collect();
            let input = MachineInput::from_typed(
                typed,
                [],
                [],
                if ssa {
                    diagnostic_limits()
                } else {
                    json_reference_limits()
                },
                context.clone(),
                fixture.compiled.program.entry(),
                target,
                &mut admission,
            )
            .unwrap();
            let input_ns = start.elapsed().as_nanos();
            let [input_requested, input_peak] = allocation::requests_and_peak(base);

            let base = allocation::reset();
            let run_base = base;
            let start = Instant::now();
            let (observation, counters) = if ssa {
                (
                    SsaInterpreter::new_with_admitted_input(
                        black_box(&fixture.compiled.program),
                        input,
                    )
                    .unwrap()
                    .run(),
                    None,
                )
            } else {
                let run =
                    Interpreter::new_with_admitted_input(black_box(&fixture.compiled.graph), input)
                        .unwrap()
                        .run();
                let audit = run.audit();
                let counts = (
                    audit.transitions(),
                    audit.value_elements(),
                    audit.value_bytes(),
                );
                (run.into_semantic_observation(), Some(counts))
            };
            black_box(&observation);
            let run_ns = start.elapsed().as_nanos();
            let [run_requested, run_peak] = allocation::requests_and_peak(base);
            let limit = observation.limit();
            // Input and output validation intentionally share the same per-invocation budget.
            let base = allocation::reset();
            let output_base = base;
            let start = Instant::now();
            let output = observation
                .validate_structure(
                    context.clone(),
                    fixture.compiled.program.entry(),
                    target,
                    &mut admission,
                )
                .unwrap();
            let output_ns = start.elapsed().as_nanos();
            let [output_requested, output_peak] = allocation::requests_and_peak(base);
            let complete = match output {
                StructurallyValidatedOutput::Complete(value) => {
                    let output = value.into_observation();
                    if indexed {
                        assert_output(
                            &output,
                            target,
                            &fixture.expected_rows,
                            fixture.result,
                            &fixture.expected_order,
                        );
                    } else {
                        check_linear(&output, target, fixture);
                    }
                    true
                }
                StructurallyValidatedOutput::Stopped(value) => {
                    assert!(!indexed, "candidate must complete every measured cell");
                    assert!(matches!(
                        value.limit(),
                        Some(EvaluationLimit::ValueElements | EvaluationLimit::Transitions)
                    ));
                    assert!(value.outcome().is_none() && value.invalid().is_none());
                    let [RuntimeValue::Array(rows)] = value.inout_outputs() else {
                        panic!("stopped groups");
                    };
                    assert_eq!(rows.len(), 4096);
                    for (index, (actual, expected)) in
                        rows.iter().zip(&fixture.original_rows).enumerate()
                    {
                        assert_eq!(actual, expected, "stopped row{index}");
                    }
                    false
                }
            };
            let stable = (complete, limit, counters);
            if let Some(old) = previous[cell] {
                assert_eq!(old, stable, "nondeterministic result/counters");
            }
            previous[cell] = Some(stable);
            let implementation = if indexed { "indexed" } else { "linear" };
            let engine = if ssa { "ssa" } else { "reference" };
            let key_bytes = if long { 256 } else { 5 };
            let counts = counters.map_or("NA,NA,NA".to_owned(), |(t, e, b)| format!("{t},{e},{b}"));
            let ordinal = sample * 4 + offset;
            let status = if complete {
                fixture.result.0.to_string()
            } else {
                "NA".to_owned()
            };
            println!(
                "{implementation},{engine},{},{size},{key_bytes},{scenario},{sample},{ordinal},{input_ns},{input_base},{input_requested},{input_peak},{run_ns},{run_base},{run_requested},{run_peak},{output_ns},{output_base},{output_requested},{output_peak},{counts},{complete},{limit:?},{status}",
                target.bits()
            );
        }
    }
}

macro_rules! case {
    ($name:ident,$width:ident,$size:literal,$long:literal,$scenario:literal) => {
        #[test]
        #[ignore = "isolated instrumented grouping comparison; not production qualification"]
        fn $name() {
            measure(TargetPointerWidth::$width, $size, $long, $scenario);
        }
    };
}
case!(w32_32_short_hit, W32, 32, false, "hit");
case!(w32_32_short_miss, W32, 32, false, "miss");
case!(w32_32_short_insert, W32, 32, false, "insert");
case!(w32_32_long_hit, W32, 32, true, "hit");
case!(w32_32_long_miss, W32, 32, true, "miss");
case!(w32_32_long_insert, W32, 32, true, "insert");
case!(w32_4096_short_hit, W32, 4096, false, "hit");
case!(w32_4096_short_miss, W32, 4096, false, "miss");
case!(w32_4096_short_insert, W32, 4096, false, "insert");
case!(w32_4096_long_hit, W32, 4096, true, "hit");
case!(w32_4096_long_miss, W32, 4096, true, "miss");
case!(w32_4096_long_insert, W32, 4096, true, "insert");
case!(w64_32_short_hit, W64, 32, false, "hit");
case!(w64_32_short_miss, W64, 32, false, "miss");
case!(w64_32_short_insert, W64, 32, false, "insert");
case!(w64_32_long_hit, W64, 32, true, "hit");
case!(w64_32_long_miss, W64, 32, true, "miss");
case!(w64_32_long_insert, W64, 32, true, "insert");
case!(w64_4096_short_hit, W64, 4096, false, "hit");
case!(w64_4096_short_miss, W64, 4096, false, "miss");
case!(w64_4096_short_insert, W64, 4096, false, "insert");
case!(w64_4096_long_hit, W64, 4096, true, "hit");
case!(w64_4096_long_miss, W64, 4096, true, "miss");
case!(w64_4096_long_insert, W64, 4096, true, "insert");
