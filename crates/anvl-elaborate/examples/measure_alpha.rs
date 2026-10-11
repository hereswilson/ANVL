//! Uninstrumented timing only. No host parser, allocator counter or runtime fix.
use anvl_elaborate::{Compilation, compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;
use std::{hint::black_box, time::Instant};

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}

fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

fn utf8_source() -> String {
    let source = include_str!("../../../examples/log-analysis/kernel.anvl");
    assert_eq!(source.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input: [u8; 65536], start: usize, end: usize) -> bool !{{panic}} {{ valid_utf8(input, start, end) }}",
        source.replace("fn main(", "fn decimal_entry(")
    )
}

fn utf8_input(compiled: &Compilation, target: TargetPointerWidth, span: usize) -> MachineInput {
    let context = compiled.program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(compiled.program.entry()).unwrap()
    else {
        panic!("function")
    };
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let args = [
        RuntimeValue::Array(vec![unsigned(IntegerWidth::W8, 97); 65536].into()),
        unsigned(pointer, 0),
        unsigned(pointer, span as u128),
    ];
    let mut admission = budget();
    let values = args
        .into_iter()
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
    let limits = MachineLimits::generous()
        .with_value_elements(usize::try_from(4_400_000_000_u64).unwrap())
        .with_value_bytes(usize::try_from(4_400_000_000_u64).unwrap())
        .with_transitions(6_000_000);
    MachineInput::from_typed(
        values,
        [],
        [],
        limits,
        context.clone(),
        compiled.program.entry(),
        target,
        &mut admission,
    )
    .unwrap()
}

fn utf8(target: TargetPointerWidth, span: usize, only_engine: Option<&str>) {
    let source = utf8_source();
    let start = Instant::now();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let compile_ns = start.elapsed().as_nanos();
    // Full-line samples are intentionally cold and separate-process, not medians.
    let samples = if span == 65536 { 1..2 } else { 0..6 };
    for sample in samples {
        for offset in 0..2 {
            let ssa = (sample + offset) % 2 == 1;
            let engine = if ssa { "ssa" } else { "reference" };
            if only_engine.is_some_and(|selected| selected != engine) {
                continue;
            }
            let start = Instant::now();
            let input = utf8_input(&compiled, target, span);
            let input_ns = start.elapsed().as_nanos();
            let start = Instant::now();
            let (observation, counters) = if ssa {
                (
                    SsaInterpreter::new_with_admitted_input(black_box(&compiled.program), input)
                        .unwrap()
                        .run(),
                    None,
                )
            } else {
                let output =
                    Interpreter::new_with_admitted_input(black_box(&compiled.graph), input)
                        .unwrap()
                        .run();
                let audit = output.audit();
                let counters = (
                    audit.transitions(),
                    audit.value_elements(),
                    audit.value_bytes(),
                );
                (output.into_semantic_observation(), Some(counters))
            };
            let run_ns = start.elapsed().as_nanos();
            let start = Instant::now();
            let output = observation
                .validate_structure(
                    compiled.program.nominal_context().unwrap().clone(),
                    compiled.program.entry(),
                    target,
                    &mut budget(),
                )
                .unwrap();
            let output_ns = start.elapsed().as_nanos();
            let anvl_runtime::StructurallyValidatedOutput::Complete(output) = output else {
                panic!("incomplete: {output:?}")
            };
            let observation = output.into_observation();
            assert_eq!(
                observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Bool(true)))
            );
            assert!(
                observation.host_events().is_empty()
                    && observation.allocation_events().is_empty()
                    && observation.inout_outputs().is_empty()
            );
            let (transitions, elements, bytes) = counters
                .map_or(("NA".into(), "NA".into(), "NA".into()), |(a, b, c)| {
                    (a.to_string(), b.to_string(), c.to_string())
                });
            if sample > 0 {
                println!(
                    "utf8,{engine},{},65536,{span},{sample},{compile_ns},{input_ns},{run_ns},{output_ns},{transitions},{elements},{bytes}",
                    target.bits()
                );
            }
        }
    }
}

fn reads() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for length in [16, 256, 4096, 65536] {
            for reads in [1, 32] {
                let source = format!(
                    "module main; fn main(bytes: [u8; {length}]) -> u8 !{{panic}} {{ var pos = 0_usize; var result = 0_u8; while pos < {reads}_usize {{ let index = pos % {length}_usize; result = bytes[index]; pos = pos + 1_usize; }}; result }}"
                );
                let start = Instant::now();
                let compiled = compile_source(source.as_bytes(), target).unwrap();
                let compile_ns = start.elapsed().as_nanos();
                let input = MachineInput::new(
                    [RuntimeValue::Array(
                        vec![unsigned(IntegerWidth::W8, 7); length].into(),
                    )],
                    [],
                    [],
                    MachineLimits::generous()
                        .with_value_elements(16_000_000)
                        .with_value_bytes(1_073_741_824),
                )
                .unwrap();
                for sample in 0..6 {
                    for offset in 0..2 {
                        let ssa = (sample + offset) % 2 == 1;
                        let start = Instant::now();
                        let (observation, counters) = if ssa {
                            (
                                SsaInterpreter::new(
                                    black_box(&compiled.program),
                                    black_box(input.clone()),
                                )
                                .run(),
                                None,
                            )
                        } else {
                            let output = Interpreter::new(
                                black_box(&compiled.graph),
                                black_box(input.clone()),
                            )
                            .run();
                            let audit = output.audit();
                            let counters = (
                                audit.transitions(),
                                audit.value_elements(),
                                audit.value_bytes(),
                            );
                            (output.semantic_observation(), Some(counters))
                        };
                        black_box(&observation);
                        let run_ns = start.elapsed().as_nanos();
                        assert!(observation.complete(), "{observation:?}");
                        assert_eq!(
                            observation.outcome(),
                            Some(&Outcome::Return(unsigned(IntegerWidth::W8, 7)))
                        );
                        assert!(
                            observation.host_events().is_empty()
                                && observation.allocation_events().is_empty()
                                && observation.inout_outputs().is_empty()
                        );
                        let (transitions, elements, bytes) = counters
                            .map_or(("NA".into(), "NA".into(), "NA".into()), |(a, b, c)| {
                                (a.to_string(), b.to_string(), c.to_string())
                            });
                        if sample > 0 {
                            println!(
                                "reads,{},{},{length},{reads},{sample},{compile_ns},0,{run_ns},0,{transitions},{elements},{bytes}",
                                if ssa { "ssa" } else { "reference" },
                                target.bits()
                            );
                        }
                    }
                }
            }
        }
    }
}

fn main() {
    if cfg!(debug_assertions) {
        panic!("use --release");
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    println!(
        "workload,engine,width,length,work,sample,compile_ns,input_ns,run_ns,output_ns,transitions,value_elements,value_bytes"
    );
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["reads"] => reads(),
        ["utf8"] => {
            for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
                for span in [0, 8, 32, 256] {
                    utf8(target, span, None);
                }
            }
        }
        [
            "full",
            width @ ("32" | "64"),
            engine @ ("reference" | "ssa"),
        ] => utf8(
            if *width == "32" {
                TargetPointerWidth::W32
            } else {
                TargetPointerWidth::W64
            },
            65536,
            Some(engine),
        ),
        _ => panic!("usage: measure_alpha reads | utf8 | full <32|64> <reference|ssa>"),
    }
}
