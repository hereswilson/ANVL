//! Opt-in, bounded whole-source experiment, not a production performance gate.
use anvl_elaborate::{
    Compilation, CompilationLimits, ElaborationLimits,
    compile_source_with_admission_and_compilation_limits,
};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;
use std::{hint::black_box, time::Instant};
#[path = "../examples/support/admission_alloc.rs"]
#[allow(dead_code)]
mod admission_alloc;
#[global_allocator]
static ALLOCATOR: admission_alloc::CountedSystem = admission_alloc::CountedSystem;

const UNROLLED: &str = r#"fn widen_byte(byte: u8) -> u32 !{panic} {
    var value = 0_u32;
    if byte % 2_u8 >= 1_u8 { value = value + 1_u32; };
    if byte % 4_u8 >= 2_u8 { value = value + 2_u32; };
    if byte % 8_u8 >= 4_u8 { value = value + 4_u32; };
    if byte % 16_u8 >= 8_u8 { value = value + 8_u32; };
    if byte % 32_u8 >= 16_u8 { value = value + 16_u32; };
    if byte % 64_u8 >= 32_u8 { value = value + 32_u32; };
    if byte % 128_u8 >= 64_u8 { value = value + 64_u32; };
    if byte >= 128_u8 { value = value + 128_u32; };
    value
}

"#;

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}

fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

fn source(unrolled: bool, entry: &str) -> String {
    // Frozen entire kernel measured before key-comparison development. Keep this
    // historical candidate comparison reproducible as the live application grows;
    // log003_kernel tests always exercise the current complete application source.
    let mut source = include_str!(
        "../../../experiments/log-cli-001/decoder-evidence/kernel-costs-20260930.anvl"
    )
    .to_owned();
    assert_eq!(source.matches("fn widen_byte(").count(), 1);
    assert_eq!(source.matches("fn main(").count(), 1);
    if unrolled {
        let start = source.find("fn widen_byte(").unwrap();
        let end = source.find("fn hex_quad(").unwrap();
        source.replace_range(start..end, UNROLLED);
    }
    format!(
        "{}\n{entry}",
        source.replace("fn main(", "fn decimal_entry(")
    )
}

fn compile(source: &str, target: TargetPointerWidth) -> Compilation {
    compile_source_with_admission_and_compilation_limits(
        source.as_bytes(),
        target,
        &mut budget(),
        CompilationLimits {
            semantic: SemanticLimits::new(
                64, 1024, 2048, 65_536, 2048, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512,
                524_288,
            )
            .unwrap(),
            elaboration: ElaborationLimits::new(64, 2048, 128),
            ..CompilationLimits::default()
        },
    )
    .unwrap()
}

fn input(
    compiled: &Compilation,
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
) -> MachineInput {
    let context = compiled.program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(compiled.program.entry()).unwrap()
    else {
        panic!("function")
    };
    assert_eq!(arguments.len(), parameters.len());
    let mut admission = budget();
    let values = arguments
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
    MachineInput::from_typed(
        values,
        [],
        [],
        MachineLimits::generous()
            .with_value_elements(16_000_000)
            .with_value_bytes(1_073_741_824),
        context,
        compiled.program.entry(),
        target,
        &mut admission,
    )
    .unwrap()
}

fn validate(
    compiled: &Compilation,
    target: TargetPointerWidth,
    observation: SemanticObservation,
    expected: u128,
) -> bool {
    let output = observation
        .validate_structure(
            compiled.program.nominal_context().unwrap(),
            compiled.program.entry(),
            target,
            &mut budget(),
        )
        .unwrap();
    match output {
        StructurallyValidatedOutput::Complete(value) => {
            assert_eq!(
                value.into_observation().outcome(),
                Some(&Outcome::Return(unsigned(IntegerWidth::W32, expected)))
            );
            true
        }
        StructurallyValidatedOutput::Stopped(value) => {
            assert!(
                value.limit().is_some() && value.invalid().is_none() && value.outcome().is_none(),
                "{value:?}"
            );
            false
        }
    }
}

#[test]
fn widening_candidates_cover_all_byte_values() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for unrolled in [false, true] {
            let source = source(
                unrolled,
                "fn main(byte: u8) -> u32 !{panic} { widen_byte(byte) }",
            );
            let compiled = compile(&source, target);
            for value in 0..=255_u128 {
                let input = input(&compiled, target, vec![unsigned(IntegerWidth::W8, value)]);
                // The expected integer is numeric identity on the entire byte
                // domain, independent of both ANVL widening algorithms.
                let reference =
                    Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
                        .unwrap()
                        .run()
                        .into_semantic_observation();
                let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
                    .unwrap()
                    .run();
                assert!(validate(&compiled, target, reference, value));
                assert!(validate(&compiled, target, ssa, value));
            }
        }
    }
}

#[test]
#[ignore = "bounded instrumented measurements, not normal correctness or production qualification"]
fn decoder_cost_probe_w32() {
    measure(TargetPointerWidth::W32);
}

#[test]
#[ignore = "bounded instrumented measurements, not normal correctness or production qualification"]
fn decoder_cost_probe_w64() {
    measure(TargetPointerWidth::W64);
}

fn measure(target: TargetPointerWidth) {
    if cfg!(debug_assertions) {
        panic!("measure in release mode");
    }
    admission_alloc::self_check();
    let entry = "fn main(input: [u8; 65536], end: usize) -> u32 !{panic} { var cursor = 0_usize; var total = 0_u32; while cursor < end { let unit = decoded_unit(input, cursor, end); if unit.status != 0_u8 || unit.next <= cursor || unit.next > end { total = 0_u32; cursor = end; } else { total = total + unit.value; cursor = unit.next; }; }; total }";
    println!(
        "variant,engine,width,kind,units,sample,input_ns,run_ns,output_ns,requested_bytes,peak_extra_bytes,transitions,elements,logical_bytes,complete,limit"
    );
    for unrolled in [false, true] {
        let source = source(unrolled, entry);
        let compiled = compile(&source, target);
        let variant = if unrolled { "unrolled" } else { "loop" };
        println!(
            "structure,{variant},{},{},{},{}",
            target.bits(),
            source.len(),
            compiled.semantic.nodes().len(),
            compiled.graph.nodes().len()
        );
        for (kind, bytes, value) in [
            ("ascii", &b"A"[..], 65_u128),
            ("utf8", &b"\xf0\x9f\x98\x80"[..], 128512),
            ("escaped", &br"\ud83d\ude00"[..], 128512),
        ] {
            for units in [1_usize, 8, 32] {
                for sample in 0..4 {
                    for offset in 0..2 {
                        let ssa = (sample + offset) % 2 == 1;
                        let engine = if ssa { "ssa" } else { "reference" };
                        let start = Instant::now();
                        let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
                        for (offset, byte) in
                            bytes.iter().cycle().take(bytes.len() * units).enumerate()
                        {
                            padded[offset] = unsigned(IntegerWidth::W8, u128::from(*byte));
                        }
                        let pointer = if target == TargetPointerWidth::W32 {
                            IntegerWidth::Pointer32
                        } else {
                            IntegerWidth::Pointer64
                        };
                        let input = input(
                            &compiled,
                            target,
                            vec![
                                RuntimeValue::Array(padded.into()),
                                unsigned(pointer, (bytes.len() * units) as u128),
                            ],
                        );
                        let input_ns = start.elapsed().as_nanos();
                        let base = admission_alloc::reset();
                        let start = Instant::now();
                        let (observation, counters) = if ssa {
                            (
                                SsaInterpreter::new_with_admitted_input(
                                    black_box(&compiled.program),
                                    input,
                                )
                                .unwrap()
                                .run(),
                                None,
                            )
                        } else {
                            let result = Interpreter::new_with_admitted_input(
                                black_box(&compiled.graph),
                                input,
                            )
                            .unwrap()
                            .run();
                            let a = result.audit();
                            let counters = (a.transitions(), a.value_elements(), a.value_bytes());
                            (result.into_semantic_observation(), Some(counters))
                        };
                        black_box(&observation);
                        let run_ns = start.elapsed().as_nanos();
                        let [requests, peak] = admission_alloc::requests_and_peak(base);
                        let limit = observation.limit();
                        let start = Instant::now();
                        let complete =
                            validate(&compiled, target, observation, value * units as u128);
                        let output_ns = start.elapsed().as_nanos();
                        if units == 1 {
                            assert!(complete, "single-unit positive control");
                        }
                        let counters = counters
                            .map_or("NA,NA,NA".to_owned(), |(t, e, b)| format!("{t},{e},{b}"));
                        if sample > 0 {
                            println!(
                                "{variant},{engine},{},{kind},{units},{sample},{input_ns},{run_ns},{output_ns},{requests},{peak},{counters},{complete},{limit:?}",
                                target.bits()
                            );
                        }
                    }
                }
            }
        }
    }
}
