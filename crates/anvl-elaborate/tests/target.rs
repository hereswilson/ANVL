use anvl_elaborate::compile_source;
use anvl_runtime::{Interpreter, MachineInput, MachineLimits, TargetPointerWidth};
use anvl_ssa::SsaInterpreter;

#[test]
fn target_width_flows_through_the_checked_source_pipeline() {
    let source = b"module main; fn main() -> u8 !{panic} { 40_u8 + 2_u8 }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source, target).unwrap();
        assert_eq!(compiled.graph.target_pointer_width(), target);
        assert_eq!(compiled.program.target_pointer_width(), target);
        assert!(compiled.semantic.is_elaborated());
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        assert_eq!(
            Interpreter::new(&compiled.graph, input.clone())
                .run()
                .semantic_observation(),
            SsaInterpreter::new(&compiled.program, input).run()
        );
    }
}

#[test]
fn source_input_is_bounded_before_parsing() {
    let mut source = b"module main; fn main() -> bool !{} { true }".to_vec();
    // The resolver also charges the 7-byte package ID and 4-byte module path
    // against its separate 65536-byte budget. Its largest accepted source here
    // is therefore 65525 bytes, not the source-only admission cap.
    source.resize(65_525, b' ');
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        compile_source(&source, target)
            .unwrap_or_else(|error| panic!("valid boundary source at {target:?}: {error}"));
        let mut oversized = source.clone();
        oversized.resize(65_536, b' ');
        assert_eq!(
            compile_source(&oversized, target).err().as_deref(),
            Some("LimitExceeded(InputBytes)")
        );
        oversized.push(b' ');
        assert_eq!(
            compile_source(&oversized, target).err().as_deref(),
            Some("source exceeds 65536 bytes")
        );
    }
}

#[test]
fn typed_input_cannot_substitute_for_program_admission() {
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimits};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source(b"module main; fn main() -> bool !{} { true }", target).unwrap();
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(1000, 100, 20).unwrap());
        let input = MachineInput::from_typed(
            vec![],
            [],
            [],
            MachineLimits::generous(),
            compiled.program.nominal_context().unwrap(),
            compiled.program.entry(),
            target,
            &mut budget,
        )
        .unwrap();
        assert!(matches!(
            SsaInterpreter::new_with_admitted_input(&compiled.program, input.clone()),
            Err(AdmissionError::ContextMismatch)
        ));
        let program = compiled.program.admit(&mut budget).unwrap();
        assert!(
            SsaInterpreter::new_with_admitted_input(&program.clone(), input.clone())
                .unwrap()
                .run()
                .complete()
        );
        let relinked = anvl_ssa::link_program_with_context(
            program.entry().clone(),
            target,
            program.runtime_nominals().cloned(),
            program.functions().iter().cloned(),
            program.nominal_context(),
        )
        .unwrap();
        assert!(matches!(
            SsaInterpreter::new_with_admitted_input(&relinked, input.clone()),
            Err(AdmissionError::ContextMismatch)
        ));
        let readmitted = relinked.admit(&mut budget).unwrap();
        assert!(
            SsaInterpreter::new_with_admitted_input(&readmitted, input)
                .unwrap()
                .run()
                .complete()
        );
    }
}

#[test]
fn source_admission_enforces_exact_and_shared_caller_budget() {
    use anvl_elaborate::{CheckedCompilationError, compile_source_with_admission};
    use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
    use anvl_ssa::LoweringError;
    let source = b"module main; fn main() -> bool !{} { true }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut short = AdmissionBudget::new(AdmissionLimits::new(17, 1, 2).unwrap());
        assert!(matches!(
            compile_source_with_admission(source, target, &mut short),
            Err(CheckedCompilationError::Link(LoweringError::Admission(
                AdmissionError::Limit(AdmissionLimit::Nodes)
            )))
        ));
        let mut exact = AdmissionBudget::new(AdmissionLimits::new(18, 1, 2).unwrap());
        let compiled = compile_source_with_admission(source, target, &mut exact).unwrap();
        assert_eq!(compiled.program.target_pointer_width(), target);
        assert!(matches!(
            compile_source_with_admission(source, target, &mut exact),
            Err(CheckedCompilationError::Link(LoweringError::Admission(
                AdmissionError::Limit(AdmissionLimit::Nodes)
            )))
        ));
    }
}
