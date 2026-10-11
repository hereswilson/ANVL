//! Bounded opt-in JSON scaling evidence, not a production performance gate.
use anvl_elaborate::{
    Compilation, CompilationLimits, ElaborationLimits,
    compile_source_with_admission_and_compilation_limits,
};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    StructurallyValidatedOutput, TargetPointerWidth, ValidatedValue,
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

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}
fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

#[test]
#[ignore = "bounded instrumented scaling survey, not production qualification"]
fn json_cost_w32_wide() {
    measure(TargetPointerWidth::W32, true);
}
#[test]
#[ignore = "bounded instrumented scaling survey, not production qualification"]
fn json_cost_w64_wide() {
    measure(TargetPointerWidth::W64, true);
}
#[test]
#[ignore = "bounded instrumented scaling survey, not production qualification"]
fn json_cost_w32_deep() {
    measure(TargetPointerWidth::W32, false);
}
#[test]
#[ignore = "bounded instrumented scaling survey, not production qualification"]
fn json_cost_w64_deep() {
    measure(TargetPointerWidth::W64, false);
}

#[test]
#[ignore = "isolated call-copy diagnosis, not application qualification"]
fn call_copy_cost_w64() {
    measure_call_copy(TargetPointerWidth::W64, false);
}

#[test]
#[ignore = "deterministic allocation gate; run serially in release mode"]
fn call_copy_gate_w64() {
    measure_call_copy(TargetPointerWidth::W64, true);
}

#[test]
#[ignore = "deterministic allocation gate; run serially in release mode"]
fn call_copy_gate_w32() {
    measure_call_copy(TargetPointerWidth::W32, true);
}

fn measure_call_copy(target: TargetPointerWidth, gate: bool) {
    if cfg!(debug_assertions) {
        panic!("measure in release mode");
    }
    admission_alloc::self_check();
    println!(
        "engine,capacity,called,sample,input_ns,run_ns,output_ns,requested_bytes,peak_extra_bytes,transitions,elements,logical_bytes"
    );
    for capacity in [64, 65536] {
        let mut inline_ssa_requests = 0;
        for called in [false, true] {
            let expression = if called {
                "peek(input)"
            } else {
                "input[0_usize]"
            };
            // Same16 reads and expected sum; only the call and backing capacity vary.
            // Keep peek in both modules so declaration presence is not a variable.
            let source = format!(
                "module main; fn peek(input:[u8;{capacity}])->u8 !{{panic}} {{ input[0_usize] }} fn main(input:[u8;{capacity}])->u8 !{{panic}} {{ var sum=0_u8; var i=0_usize; while i<16_usize {{ sum=sum+{expression}; i=i+1_usize; }}; sum }}"
            );
            let compiled = compile_source_with_admission_and_compilation_limits(
                source.as_bytes(),
                target,
                &mut budget(),
                CompilationLimits::default(),
            )
            .unwrap();
            let context = compiled.program.nominal_context().unwrap();
            let CanonicalType::Function { parameters, .. } =
                context.function_type(compiled.program.entry()).unwrap()
            else {
                panic!("function")
            };
            let mut previous = [None, None];
            for sample in 0..4 {
                for offset in 0..2 {
                    let ssa = (sample + offset) % 2 == 1;
                    let engine = if ssa { "ssa" } else { "reference" };
                    let start = Instant::now();
                    let mut bytes = vec![unsigned(IntegerWidth::W8, 0); capacity];
                    bytes[0] = unsigned(IntegerWidth::W8, 1);
                    let mut admission = budget();
                    let argument = ValidatedValue::from_untyped(
                        RuntimeValue::Array(bytes.into()),
                        parameters[0].ty.clone(),
                        context.clone(),
                        target,
                        &mut admission,
                    )
                    .unwrap();
                    let input = MachineInput::from_typed(
                        vec![argument],
                        [],
                        [],
                        MachineLimits::generous()
                            .with_value_elements(if ssa { 16_000_000 } else { 128_000_000 })
                            .with_value_bytes(1_073_741_824),
                        context.clone(),
                        compiled.program.entry(),
                        target,
                        &mut admission,
                    )
                    .unwrap();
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
                        let result =
                            Interpreter::new_with_admitted_input(black_box(&compiled.graph), input)
                                .unwrap()
                                .run();
                        let audit = result.audit();
                        let counts = (
                            audit.transitions(),
                            audit.value_elements(),
                            audit.value_bytes(),
                        );
                        (result.into_semantic_observation(), Some(counts))
                    };
                    black_box(&observation);
                    let run_ns = start.elapsed().as_nanos();
                    let [requests, peak] = admission_alloc::requests_and_peak(base);
                    if ssa {
                        if called && gate {
                            assert!(
                                requests < inline_ssa_requests + 1_000_000,
                                "call-copy gate: capacity{capacity}, inline{inline_ssa_requests}, called{requests}"
                            );
                        } else if !called {
                            inline_ssa_requests = requests;
                        }
                    }
                    let start = Instant::now();
                    let StructurallyValidatedOutput::Complete(output) = observation
                        .validate_structure(
                            context.clone(),
                            compiled.program.entry(),
                            target,
                            &mut budget(),
                        )
                        .unwrap()
                    else {
                        panic!("call-copy probe must complete")
                    };
                    assert_eq!(
                        output.into_observation().outcome(),
                        Some(&Outcome::Return(unsigned(IntegerWidth::W8, 16)))
                    );
                    let output_ns = start.elapsed().as_nanos();
                    if let Some(old) = previous[usize::from(ssa)] {
                        assert_eq!(old, counters, "nondeterministic logical counters");
                    }
                    previous[usize::from(ssa)] = Some(counters);
                    if sample > 0 {
                        let counts = counters
                            .map_or("NA,NA,NA".to_owned(), |(t, e, b)| format!("{t},{e},{b}"));
                        println!(
                            "{engine},{capacity},{called},{sample},{input_ns},{run_ns},{output_ns},{requests},{peak},{counts}"
                        );
                    }
                }
            }
        }
    }
}

// Ordinary workspace tests check readiness, not instrumented scaling costs.
#[test]
fn json_probe_compilation_ready() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (_, compiled) = compile_json_probe(target);
        assert!(compiled.program.nominal_context().is_some());
    }
}

#[test]
#[ignore = "bounded checker diagnosis; not a production profile or performance gate"]
fn json_probe_type_budget() {
    use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
    use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
    use anvl_type::{CheckMode, ConstConfig, PatternConfig, TypeLimits, check_modules};

    let source = SourceText::new(json_probe_source().into_bytes());
    let lexed = lex(&source, LexLimits::new(65_536)).unwrap();
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(100_000, 100_000, 256, TreeLimits::new(65_536, 100_000, 256)),
    )
    .unwrap();
    assert!(parsed.is_build_accepted());
    let inputs = [ModuleInput::new("pkg:cli", "main", &parsed)];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(1, 64, 0, 100_000, 64, 65_536)).unwrap();
    for width in [32, 64] {
        let check = |response| {
            check_modules(
                &inputs,
                &resolved,
                TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, response).unwrap(),
                CheckMode::Build,
                ConstConfig::core0(width).unwrap(),
                PatternConfig::core0(),
            )
            .unwrap()
        };
        let old = check(65_536);
        assert!(!old.is_build_accepted());
        assert_eq!(old.diagnostic_codes(), ["T3007"]);
        let approved = check(262_144);
        assert!(approved.is_build_accepted());
        let needed = approved.metrics().response_bytes;
        assert!(needed > 65_536);
        assert!(check(needed).is_build_accepted());
        let below = check(needed - 1);
        assert!(!below.is_build_accepted());
        assert_eq!(below.diagnostic_codes(), ["T3007"]);
        println!(
            "JSON checker W{width}: default={:?}, accepted={:?}, exact={needed}, one_below_rejected=true",
            old.metrics(),
            approved.metrics()
        );
    }
}

fn json_probe_source() -> String {
    let original = include_str!("../../../examples/log-analysis/kernel.anvl");
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input:[u8;65536],start:usize,end:usize)->JsonScan !{{panic}} {{ parse_json(input,start,end) }}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

fn compile_json_probe(target: TargetPointerWidth) -> (String, Compilation) {
    let source = json_probe_source();
    let compiled = compile_source_with_admission_and_compilation_limits(
        source.as_bytes(),
        target,
        &mut budget(),
        CompilationLimits {
            // Match the current private worker's type/semantic/executable
            // ceilings for the grown kernel, not raised shared defaults.
            type_check: anvl_type::TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 262_144)
                .unwrap(),
            semantic: SemanticLimits::new(
                128, 8192, 8192, 131_072, 8192, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512,
                524_288,
            )
            .unwrap(),
            elaboration: ElaborationLimits::new(64, 8192, 128),
            ..CompilationLimits::default()
        },
    )
    .unwrap();
    (source, compiled)
}

fn measure(target: TargetPointerWidth, wide: bool) {
    if cfg!(debug_assertions) {
        panic!("measure in release mode");
    }
    admission_alloc::self_check();
    let (source, compiled) = compile_json_probe(target);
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
    let shape = if wide { "wide" } else { "deep" };
    println!(
        "structure,{},{},{},{}",
        target.bits(),
        source.len(),
        compiled.semantic.nodes().len(),
        compiled.graph.nodes().len()
    );
    println!(
        "engine,width,shape,size,sample,input_ns,run_ns,output_ns,requested_bytes,peak_extra_bytes,transitions,elements,logical_bytes,complete,limit"
    );
    for size in if wide { [1, 4, 16] } else { [1, 8, 32] } {
        let bytes = if wide {
            format!(
                "{{{}}}",
                (0..size)
                    .map(|index| format!("\"k{index:02}\":0"))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        } else {
            format!("{}0{}", "[".repeat(size), "]".repeat(size))
        };
        let mut previous = [None, None];
        for sample in 0..4 {
            for offset in 0..2 {
                let ssa = (sample + offset) % 2 == 1;
                let engine = if ssa { "ssa" } else { "reference" };
                let start = Instant::now();
                let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
                for (index, byte) in bytes.bytes().enumerate() {
                    padded[index] = unsigned(IntegerWidth::W8, byte.into());
                }
                let arguments = vec![
                    RuntimeValue::Array(padded.into()),
                    unsigned(pointer, 0),
                    unsigned(pointer, bytes.len() as u128),
                ];
                let mut admission = budget();
                let typed = arguments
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
                let input = MachineInput::from_typed(
                    typed,
                    [],
                    [],
                    MachineLimits::generous()
                        .with_value_elements(if ssa { 16_000_000 } else { 128_000_000 })
                        .with_value_bytes(1_073_741_824),
                    context.clone(),
                    compiled.program.entry(),
                    target,
                    &mut admission,
                )
                .unwrap();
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
                    let result =
                        Interpreter::new_with_admitted_input(black_box(&compiled.graph), input)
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
                let output = observation
                    .validate_structure(
                        context.clone(),
                        compiled.program.entry(),
                        target,
                        &mut budget(),
                    )
                    .unwrap();
                let complete = match output {
                    StructurallyValidatedOutput::Complete(value) => {
                        let o = value.into_observation();
                        let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) =
                            o.outcome()
                        else {
                            panic!("JSON result")
                        };
                        assert_eq!(
                            fields.as_ref(),
                            &[
                                unsigned(IntegerWidth::W8, 0),
                                unsigned(pointer, bytes.len() as u128),
                                RuntimeValue::Bool(true),
                                unsigned(IntegerWidth::W8, if wide { 0 } else { 1 })
                            ]
                        );
                        true
                    }
                    StructurallyValidatedOutput::Stopped(value) => {
                        assert!(
                            value.limit().is_some()
                                && value.outcome().is_none()
                                && value.invalid().is_none(),
                            "{value:?}"
                        );
                        false
                    }
                };
                let output_ns = start.elapsed().as_nanos();
                if size == 1 {
                    assert!(complete, "single-container positive control");
                }
                let stable = (complete, limit, counters);
                if let Some(old) = previous[usize::from(ssa)] {
                    assert_eq!(old, stable, "nondeterministic logical result");
                }
                previous[usize::from(ssa)] = Some(stable);
                if sample > 0 {
                    let counts =
                        counters.map_or("NA,NA,NA".to_owned(), |(t, e, b)| format!("{t},{e},{b}"));
                    println!(
                        "{engine},{},{shape},{size},{sample},{input_ns},{run_ns},{output_ns},{requests},{peak},{counts},{complete},{limit:?}",
                        target.bits()
                    );
                }
            }
        }
    }
}
