//! Resource-policy tests use real source through the production pipeline.
use anvl_elaborate::{
    CheckedCompilationError, CompilationLimits, ElaborationLimits, SourceExecutionError,
    compile_source, compile_source_with_admission,
    compile_source_with_admission_and_compilation_limits, compile_source_with_admission_and_limits,
    compile_source_with_compilation_limits, compile_source_with_limits, execute_source_reference,
    execute_source_reference_with_compilation_limits, execute_source_reference_with_limits,
};
use anvl_runtime::{
    IntegerWidth, MachineLimits, Outcome, RuntimeValue, StructurallyValidatedOutput,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use anvl_ssa::SsaLimits;

const SMALL: &[u8] = b"module main; fn main() -> u8 !{} { 42_u8 }";
const KERNEL: &[u8] = include_bytes!("../../../examples/log-analysis/kernel.anvl");

fn budget(nodes: usize) -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(nodes, 10_000, 128).unwrap())
}

fn limits(nodes: usize, provenance: usize) -> SemanticLimits {
    SemanticLimits::new(
        64, nodes, 2048, 65_536, provenance, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512,
        524_288,
    )
    .unwrap()
}

fn diagnostic_compilation_limits() -> CompilationLimits {
    CompilationLimits {
        semantic: limits(1024, 2048),
        elaboration: ElaborationLimits::new(64, 2048, 128),
        ..CompilationLimits::default()
    }
}

#[test]
fn explicit_stage_boundaries_reject_before_admission_and_execution() {
    // Two literals and one checked add; successful result independently fixed.
    let source = b"module main; fn main() -> u8 !{panic} { 40_u8 + 2_u8 }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let baseline = compile_source(source, target).unwrap();
        let nodes = baseline.graph.nodes().len();
        let instructions: usize = baseline.program.functions()[0]
            .function()
            .blocks_ref()
            .iter()
            .map(|block| block.instructions().len())
            .sum();
        println!("stage boundary {target:?}: executable={nodes}, SSA instructions={instructions}");
        assert!(nodes > 1 && instructions > 1);
        let exact = CompilationLimits {
            elaboration: ElaborationLimits::new(64, nodes, 128),
            ssa: SsaLimits::new(
                512,
                512,
                instructions,
                4096,
                4096,
                4096,
                8192,
                65_536,
                4096,
                128,
            )
            .unwrap(),
            ..CompilationLimits::default()
        };
        let output = execute_source_reference_with_compilation_limits(
            source,
            target,
            vec![],
            MachineLimits::generous(),
            &mut budget(100_000),
            &mut budget(100_000),
            exact,
        )
        .unwrap();
        let StructurallyValidatedOutput::Complete(value) = output.into_output() else {
            panic!("complete")
        };
        assert_eq!(
            value.into_observation().outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 42
            }))
        );
        for (limits, expected) in [
            (
                CompilationLimits {
                    elaboration: ElaborationLimits::new(64, nodes - 1, 128),
                    ..exact
                },
                "LimitExceeded(\"nodes\")",
            ),
            (
                CompilationLimits {
                    ssa: SsaLimits::new(
                        512,
                        512,
                        instructions - 1,
                        4096,
                        4096,
                        4096,
                        8192,
                        65_536,
                        4096,
                        128,
                    )
                    .unwrap(),
                    ..exact
                },
                "Verification(Incomplete(Instructions))",
            ),
        ] {
            assert_eq!(
                compile_source_with_compilation_limits(source, target, limits)
                    .err()
                    .as_deref(),
                Some(expected)
            );
            assert!(
                matches!(compile_source_with_admission_and_compilation_limits(source, target, &mut budget(1), limits),
                Err(CheckedCompilationError::Source(error)) if error == expected)
            );
            assert!(
                matches!(execute_source_reference_with_compilation_limits(source, target, vec![], MachineLimits::generous(), &mut budget(1), &mut budget(1), limits),
                Err(SourceExecutionError::Compilation(CheckedCompilationError::Source(error))) if error == expected)
            );
        }
    }
}

#[test]
fn explicit_semantic_limits_are_enforced_before_admission_or_execution() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        // Positive control: the same source succeeds without the narrow budget.
        assert!(compile_source(SMALL, target).is_ok());
        let expected = "LimitExceeded(ProvenanceRecords)";
        assert_eq!(
            compile_source_with_limits(SMALL, target, limits(512, 1))
                .err()
                .as_deref(),
            Some(expected)
        );
        assert!(matches!(
            compile_source_with_admission_and_limits(SMALL, target, &mut budget(1), limits(512, 1)),
            Err(CheckedCompilationError::Source(error)) if error == expected
        ));
        assert!(matches!(
            execute_source_reference_with_limits(SMALL, target, vec![], MachineLimits::generous(),
                &mut budget(1), &mut budget(1), limits(512, 1)),
            Err(SourceExecutionError::Compilation(CheckedCompilationError::Source(error))) if error == expected
        ));
    }
}

#[test]
fn exact_semantic_boundaries_and_one_below_are_distinct() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let baseline = compile_source(SMALL, target).unwrap();
        let nodes = baseline.semantic.nodes().len();
        let provenance = baseline.semantic.provenance().len();
        // Two stored nodes: literal and function root. The existing dependency
        // walk separately charges function type, return type and literal type,
        // requiring THREE units of max_nodes even though only two are stored.
        println!("small {target:?}: nodes={nodes}, provenance={provenance}");
        assert_eq!((nodes, provenance), (2, 2));
        compile_source_with_limits(SMALL, target, limits(3, 2))
            .unwrap_or_else(|error| panic!("exact boundary: {error}"));
        assert_eq!(
            compile_source_with_limits(SMALL, target, limits(2, 2))
                .err()
                .as_deref(),
            Some("LimitExceeded(Nodes)")
        );
        assert_eq!(
            compile_source_with_limits(SMALL, target, limits(3, 1))
                .err()
                .as_deref(),
            Some("LimitExceeded(ProvenanceRecords)")
        );
    }
}

#[test]
fn default_wrappers_still_reject_whole_kernel_and_explicit_profile_compiles_it() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        assert_eq!(
            compile_source(KERNEL, target).err().as_deref(),
            Some("LimitExceeded(ProvenanceRecords)")
        );
        assert!(
            matches!(compile_source_with_admission(KERNEL, target, &mut budget(2_000_000)),
            Err(CheckedCompilationError::Source(error)) if error == "LimitExceeded(ProvenanceRecords)")
        );
        assert!(matches!(
            execute_source_reference(
                KERNEL,
                target,
                vec![],
                MachineLimits::generous(),
                &mut budget(2_000_000),
                &mut budget(2_000_000)
            ),
            Err(SourceExecutionError::Compilation(_))
        ));
        // The older semantic-only API retains the original executable cap.
        assert_eq!(
            compile_source_with_limits(KERNEL, target, limits(1024, 2048))
                .err()
                .as_deref(),
            Some("LimitExceeded(\"nodes\")")
        );
        let compiled = compile_source_with_admission_and_compilation_limits(
            KERNEL,
            target,
            &mut budget(2_000_000),
            diagnostic_compilation_limits(),
        )
        .unwrap();
        println!(
            "kernel {target:?}: nodes={}, provenance={}, executable={}, functions={}, SSA instructions={}",
            compiled.semantic.nodes().len(),
            compiled.semantic.provenance().len(),
            compiled.graph.nodes().len(),
            compiled.program.functions().len(),
            compiled
                .program
                .functions()
                .iter()
                .flat_map(|f| f.function().blocks_ref())
                .map(|b| b.instructions().len())
                .sum::<usize>()
        );
        assert!(compiled.program.nominal_context().is_some());
    }
}

#[test]
fn explicit_defaults_preserve_identity_output_and_failure_phases() {
    assert_eq!(
        CompilationLimits::default(),
        CompilationLimits {
            semantic: limits(512, 512),
            elaboration: ElaborationLimits::new(64, 1024, 128),
            ssa: SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65_536, 4096, 128).unwrap(),
        }
    );
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let original = compile_source_with_admission(SMALL, target, &mut budget(100_000)).unwrap();
        let explicit = compile_source_with_admission_and_compilation_limits(
            SMALL,
            target,
            &mut budget(100_000),
            CompilationLimits::default(),
        )
        .unwrap();
        assert_eq!(original.program.entry(), explicit.program.entry());
        assert_eq!(original.semantic.nodes(), explicit.semantic.nodes());
        let old_output = execute_source_reference(
            SMALL,
            target,
            vec![],
            MachineLimits::generous(),
            &mut budget(100_000),
            &mut budget(100_000),
        )
        .unwrap();
        let new_output = execute_source_reference_with_compilation_limits(
            SMALL,
            target,
            vec![],
            MachineLimits::generous(),
            &mut budget(100_000),
            &mut budget(100_000),
            CompilationLimits::default(),
        )
        .unwrap();
        assert_eq!(new_output.target(), target);
        assert_eq!(
            new_output.context().target_pointer_width(),
            u16::from(target.bits())
        );
        assert_eq!(new_output.entry(), old_output.entry());
        let StructurallyValidatedOutput::Complete(value) = new_output.into_output() else {
            panic!("complete")
        };
        let StructurallyValidatedOutput::Complete(old_value) = old_output.into_output() else {
            panic!("complete")
        };
        let observation = value.into_observation();
        assert_eq!(observation, old_value.into_observation());
        assert_eq!(
            observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 42
            }))
        );
        for (source, arguments, input_nodes, output_nodes, phase) in [
            (&b"not source"[..], vec![], 100_000, 100_000, "compile"),
            (SMALL, vec![], 1, 100_000, "compile"),
            (
                SMALL,
                vec![RuntimeValue::Bool(true)],
                100_000,
                100_000,
                "input",
            ),
            (SMALL, vec![], 100_000, 1, "output"),
        ] {
            let error = execute_source_reference_with_compilation_limits(
                source,
                target,
                arguments,
                MachineLimits::generous(),
                &mut budget(input_nodes),
                &mut budget(output_nodes),
                CompilationLimits::default(),
            )
            .unwrap_err();
            assert!(matches!(
                (phase, error),
                ("compile", SourceExecutionError::Compilation(_))
                    | ("input", SourceExecutionError::Input(_))
                    | ("output", SourceExecutionError::Output(_))
            ));
        }
    }
}
