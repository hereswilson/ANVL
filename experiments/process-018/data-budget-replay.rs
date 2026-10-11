//! Frozen diagnostic only; actual parsing remains in the unchanged ANVL kernel.
use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome,
    RuntimeValue, SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth,
    ValidatedValue, EvaluationLimit};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;

const SOURCE: &str = include_str!("../../examples/log-analysis/kernel.anvl");
fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}
fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}
fn observation(output: StructurallyValidatedOutput) -> SemanticObservation {
    match output {
        StructurallyValidatedOutput::Complete(value) => value.into_observation(),
        StructurallyValidatedOutput::Stopped(value) => value,
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(args.is_empty() || args == ["--wrong-oracle"] || args == ["--diagnostic-only"]);
    let wrong_oracle = args == ["--wrong-oracle"];
    let diagnostic_only = args == ["--diagnostic-only"];
    assert_eq!(SOURCE.matches("65536").count(), 3, "variant binding");
    println!("target,buffer,profile,case,complete,limit,transitions,elements,bytes");
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for size in [32_usize, 65536] {
            let source = SOURCE.replace("65536", &size.to_string());
            let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
            let context = compiled.program.nominal_context().unwrap();
            let CanonicalType::Function { parameters, .. } = context.function_type(compiled.program.entry()).unwrap()
                else { panic!("function") };
            let pointer = match target {
                TargetPointerWidth::W32 => IntegerWidth::Pointer32,
                TargetPointerWidth::W64 => IntegerWidth::Pointer64,
            };
            let cases: [(&str, &[u8], usize, usize, u64, Option<u64>); 8] = [
                ("seven", b"7", 1, 2, 7, Some(if wrong_oracle {8} else {7})),
                ("u32max", b"4294967295", 1, 11, u32::MAX.into(), Some(u32::MAX.into())),
                ("u32over", b"4294967296", 1, 11, u32::MAX.into(), None),
                ("u64max", b"18446744073709551615", 1, 21, u64::MAX, Some(u64::MAX)),
                ("u64over", b"18446744073709551616", 1, 21, u64::MAX, None),
                ("reversed", b"", 2, 1, u64::MAX, None),
                ("empty-end", b"", size, size, u64::MAX, None),
                ("beyond-end", b"", size, size + 1, u64::MAX, None),
            ];
            for (profile, limits) in [
                ("default", MachineLimits::generous()),
                ("diagnostic", MachineLimits::generous().with_value_elements(16_000_000).with_value_bytes(1_073_741_824)),
            ] {
                if diagnostic_only && profile == "default" { continue; }
                for (name, bytes, start, end, maximum, expected) in cases {
                    let mut padded = vec![unsigned(IntegerWidth::W8, 255); size];
                    for (i, byte) in bytes.iter().enumerate() {
                        padded[i + 1] = unsigned(IntegerWidth::W8, (*byte).into());
                    }
                    let arguments = [RuntimeValue::Array(padded.into()),
                        unsigned(pointer, start as u128), unsigned(pointer, end as u128),
                        unsigned(IntegerWidth::W64, maximum.into())];
                    let mut admission = budget();
                    let typed: Vec<_> = arguments.into_iter().zip(parameters).map(|(value, parameter)|
                        ValidatedValue::from_untyped(value, parameter.ty.clone(), context.clone(), target, &mut admission).unwrap()).collect();
                    let input = MachineInput::from_typed(typed, [], [], limits, context.clone(),
                        compiled.program.entry(), target, &mut admission).unwrap();
                    let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone()).unwrap().run();
                    let audit = direct.audit();
                    let ssa = observation(SsaInterpreter::new(&compiled.program, input)
                        .run_with_typed_output(&mut budget()).unwrap().into_output());
                    let direct_typed = observation(direct.semantic_observation().validate_structure(
                        context.clone(), compiled.program.entry(), target, &mut budget()).unwrap());
                    assert_eq!(direct_typed, ssa, "engine agreement {target:?}/{size}/{profile}/{name}");
                    if direct.complete() {
                        let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = direct.outcome()
                            else { panic!("not a record") };
                        assert_eq!(fields.as_ref(), &[RuntimeValue::Bool(expected.is_some()),
                            unsigned(IntegerWidth::W64, expected.unwrap_or(0).into())], "literal oracle {name}");
                    } else {
                        assert_eq!(profile, "default", "diagnostic completion {name}");
                        assert_eq!(direct.limit(), Some(EvaluationLimit::ValueElements));
                        assert!(direct.outcome().is_none() && direct.invalid().is_none());
                    }
                    println!("{target:?},{size},{profile},{name},{},{:?},{},{},{}", direct.complete(),
                        direct.limit(), audit.transitions(), audit.value_elements(), audit.value_bytes());
                }
            }
        }
    }
    let cells = if diagnostic_only { 32 } else { 64 };
    println!("PASS: {cells} cells; {} engine executions; exact typed agreement and literal completion checks", cells * 2);
}
