//! Resource-policy tests use real source through the production pipeline.
use anvl_elaborate::{
    CheckedCompilationError, CompilationLimits, ElaborationLimits, SourceExecutionError,
    compile_log_stream_source, compile_source, compile_source_with_admission,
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
use anvl_type::TypeLimits;

const SMALL: &[u8] = b"module main; fn main() -> u8 !{} { 42_u8 }";
// Preserve prior-stage witnesses even when newer source fails an earlier stage.
const KERNEL: &[u8] =
    include_bytes!("../../../experiments/log-cli-001/decoder-evidence/json-green.anvl");
const RECORD_KERNEL: &[u8] = include_bytes!("../../../examples/log-analysis/kernel.anvl");

#[test]
fn explicit_frontend_capacity_keeps_defaults_and_exact_boundaries() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut padded = SMALL.to_vec();
        padded.resize(65_537, b' ');
        assert_eq!(
            compile_source(&padded, target).err().as_deref(),
            Some("source exceeds 65536 bytes")
        );
        let explicit = CompilationLimits {
            max_source_bytes: padded.len(),
            max_declarations: 1,
            // Resolver also charges the literal pkg:cli and main identities.
            max_resolution_input_bytes: padded.len() + 11,
            ..CompilationLimits::default()
        };
        compile_source_with_compilation_limits(&padded, target, explicit)
            .expect("exact explicit byte and declaration capacity");
        assert_eq!(
            compile_source_with_compilation_limits(
                &padded,
                target,
                CompilationLimits {
                    max_source_bytes: padded.len() - 1,
                    ..explicit
                }
            )
            .err()
            .as_deref(),
            Some("source exceeds 65536 bytes")
        );
        assert_eq!(
            compile_source_with_compilation_limits(
                SMALL,
                target,
                CompilationLimits {
                    max_declarations: 0,
                    ..explicit
                }
            )
            .err()
            .as_deref(),
            Some("LimitExceeded(Declarations)")
        );
        assert_eq!(
            compile_source_with_compilation_limits(
                &padded,
                target,
                CompilationLimits {
                    max_resolution_input_bytes: padded.len() + 10,
                    ..explicit
                }
            )
            .err()
            .as_deref(),
            Some("LimitExceeded(InputBytes)")
        );
        let invalid = b"module main; fn main()->u8 !{} { true }";
        assert!(
            compile_source_with_compilation_limits(invalid, target, explicit)
                .err()
                .unwrap()
                .contains("T3001")
        );
    }
}

#[test]
fn trusted_frontend_capacity_charges_library_catalog_identities_and_host_declarations() {
    const TYPES: &[u8] = include_bytes!("../../../examples/log-analysis/log-stream-0.1/types.anvl");
    const CATALOG: &[u8] =
        include_bytes!("../../../examples/log-analysis/log-stream-0.1/bindings.json");
    let mut padded = SMALL.to_vec();
    padded.resize(65_537, b' ');
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        assert_eq!(
            compile_log_stream_source(&padded, target, CompilationLimits::default())
                .err()
                .as_deref(),
            Some("source exceeds 65536 bytes")
        );
        for source in [SMALL, padded.as_slice()] {
            // Independent accounting from the published assets and literal
            // identities: one main, four enum types and three injected functions.
            // Do not derive expected bounds from resolver-reported metrics.
            let total_bytes = source.len()
                + TYPES.len()
                + CATALOG.len()
                + "pkg:cli".len()
                + "main".len()
                + "pkg:anvl-log-stream-0.1".len()
                + "log_stream".len();
            let exact = CompilationLimits {
                max_source_bytes: source.len().max(TYPES.len()),
                max_resolution_input_bytes: total_bytes,
                max_declarations: 8,
                ..CompilationLimits::default()
            };
            compile_log_stream_source(source, target, exact)
                .expect("exact trusted input capacity includes all eight declarations");
            for (limits, expected) in [
                (
                    CompilationLimits {
                        max_declarations: 7,
                        ..exact
                    },
                    "LimitExceeded(Declarations)".to_owned(),
                ),
                (
                    CompilationLimits {
                        max_resolution_input_bytes: total_bytes - 1,
                        ..exact
                    },
                    "LimitExceeded(InputBytes)".to_owned(),
                ),
                (
                    CompilationLimits {
                        max_source_bytes: exact.max_source_bytes - 1,
                        ..exact
                    },
                    format!("source exceeds {} bytes", exact.max_source_bytes - 1),
                ),
            ] {
                assert_eq!(
                    compile_log_stream_source(source, target, limits).err(),
                    Some(expected)
                );
            }
        }
        let invalid = b"module main; fn main()->u8 !{} { true }";
        assert!(
            compile_log_stream_source(invalid, target, CompilationLimits::default())
                .err()
                .unwrap()
                .contains("T3001")
        );
    }
}

#[test]
fn explicit_type_limits_enforce_response_and_operation_boundaries() {
    use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
    use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
    use anvl_type::{CheckMode, ConstConfig, PatternConfig, check_modules};

    let source = SourceText::new(SMALL.to_vec());
    let lexed = lex(&source, LexLimits::new(65_536)).unwrap();
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(100_000, 100_000, 256, TreeLimits::new(65_536, 100_000, 256)),
    )
    .unwrap();
    let inputs = [ModuleInput::new("pkg:cli", "main", &parsed)];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(1, 64, 0, 100_000, 64, 65_536)).unwrap();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        // Direct checker metrics locate the forwarding boundary, not a semantic
        // oracle or proof of accounting. Executed output is independently 42.
        let checked = check_modules(
            &inputs,
            &resolved,
            TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 65_536).unwrap(),
            CheckMode::Build,
            ConstConfig::core0(u16::from(target.bits())).unwrap(),
            PatternConfig::core0(),
        )
        .unwrap();
        assert!(checked.is_build_accepted());
        let metrics = checked.metrics();
        println!("type boundary {target:?}: {metrics:?}");
        assert!(metrics.operations > 1 && metrics.response_bytes > 1);
        let make_limits = |operations, response| CompilationLimits {
            type_check: TypeLimits::new(128, operations, 1024, 4096, 128, 4096, response).unwrap(),
            ..CompilationLimits::default()
        };
        let exact = make_limits(metrics.operations, metrics.response_bytes);
        let baseline = compile_source(SMALL, target).unwrap();
        let compiled = compile_source_with_admission_and_compilation_limits(
            SMALL,
            target,
            &mut budget(100_000),
            exact,
        )
        .unwrap();
        assert_eq!(compiled.semantic.nodes(), baseline.semantic.nodes());
        assert_eq!(compiled.program.entry(), baseline.program.entry());
        let output = execute_source_reference_with_compilation_limits(
            SMALL,
            target,
            vec![],
            MachineLimits::generous(),
            &mut budget(100_000),
            &mut budget(100_000),
            exact,
        )
        .unwrap();
        assert_eq!(output.target(), target);
        assert_eq!(output.entry(), baseline.program.entry());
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
        for limits in [
            make_limits(metrics.operations - 1, metrics.response_bytes),
            make_limits(metrics.operations, metrics.response_bytes - 1),
        ] {
            assert!(
                compile_source_with_compilation_limits(SMALL, target, limits)
                    .is_err_and(|error| error.contains("T3007")),
                "explicit type-checking budget must reject before later stages"
            );
            assert!(matches!(
                compile_source_with_admission_and_compilation_limits(
                    SMALL, target, &mut budget(1), limits
                ),
                Err(CheckedCompilationError::Source(error)) if error.contains("T3007")
            ));
            assert!(matches!(
                execute_source_reference_with_compilation_limits(
                    SMALL, target, vec![RuntimeValue::Bool(true)], MachineLimits::generous(),
                    &mut budget(1), &mut budget(1), limits
                ),
                Err(SourceExecutionError::Compilation(CheckedCompilationError::Source(error)))
                    if error.contains("T3007")
            ));
        }
    }
}

#[test]
fn type_limit_configuration_preserves_default_and_invalid_source_rejections() {
    let larger = CompilationLimits {
        type_check: TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 131_072).unwrap(),
        ..CompilationLimits::default()
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let invalid = b"module main; fn main() -> u8 !{} { true }";
        let old = compile_source(invalid, target).err().unwrap();
        assert!(old.contains("T3001"));
        assert_eq!(
            compile_source_with_compilation_limits(invalid, target, larger).err(),
            Some(old)
        );
        let old = compile_source(RECORD_KERNEL, target).err().unwrap();
        assert!(old.contains("T3007"));
        assert_eq!(
            compile_source_with_limits(RECORD_KERNEL, target, limits(2048, 2048)).err(),
            Some(old.clone())
        );
        assert_eq!(
            compile_source_with_compilation_limits(
                RECORD_KERNEL,
                target,
                CompilationLimits::default()
            )
            .err(),
            Some(old)
        );
        assert!(matches!(
            execute_source_reference(RECORD_KERNEL, target, vec![], MachineLimits::generous(),
                &mut budget(1), &mut budget(1)),
            Err(SourceExecutionError::Compilation(CheckedCompilationError::Source(error)))
                if error.contains("T3007")
        ));
    }
}

#[test]
#[ignore = "bounded frontend diagnosis; not a production profile"]
fn record_frontend_capacity_probe() {
    use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
    use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
    use anvl_type::{CheckMode, ConstConfig, PatternConfig, TypeLimits, check_modules};
    // Frozen unsuccessful application candidate; this probe diagnoses checking
    // only, never routes application execution around the production pipeline.
    let source = SourceText::new(
        include_bytes!(
            "../../../experiments/log-cli-001/decoder-evidence/record-candidate-type-stop.anvl"
        )
        .to_vec(),
    );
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
        for (label, operations, variables, response, accepted) in [
            ("current", 100_000, 1024, 65_536, false),
            ("operations", 200_000, 1024, 65_536, false),
            ("variables", 100_000, 2048, 65_536, false),
            ("response", 100_000, 1024, 131_072, true),
            ("exact", 100_000, 1024, 73_328, true),
            ("one-below", 100_000, 1024, 73_327, false),
        ] {
            let checked = check_modules(
                &inputs,
                &resolved,
                TypeLimits::new(128, operations, variables, 4096, 128, 4096, response).unwrap(),
                CheckMode::Build,
                ConstConfig::core0(width).unwrap(),
                PatternConfig::core0(),
            )
            .unwrap();
            println!(
                "frontend W{width} {label}: accepted={} metrics={:?}",
                checked.is_build_accepted(),
                checked.metrics()
            );
            assert_eq!(checked.is_build_accepted(), accepted, "W{width} {label}");
            if accepted {
                assert_eq!(checked.metrics().response_bytes, 73_328);
            } else {
                assert_eq!(checked.diagnostic_codes(), ["T3007"]);
            }
            for diagnostic in checked.diagnostics() {
                let name = resolved.modules()[0]
                    .symbols()
                    .iter()
                    .find(|symbol| Some(symbol.id()) == diagnostic.declaration())
                    .map(|symbol| symbol.name());
                println!("declaration={name:?} diagnostic={diagnostic:?}");
            }
        }
    }
}

#[test]
fn larger_type_response_budget_reaches_the_unchanged_semantic_limit() {
    let source = include_bytes!(
        "../../../experiments/log-cli-001/decoder-evidence/record-candidate-type-stop.anvl"
    );
    let larger = CompilationLimits {
        type_check: TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 131_072).unwrap(),
        ..CompilationLimits::default()
    };
    let expected = "LimitExceeded(ProvenanceRecords)";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        assert!(compile_source(source, target).is_err_and(|error| error.contains("T3007")));
        // Reaching the later, unchanged stage proves the higher explicit value
        // was not silently clamped to the old type-checking default.
        assert_eq!(
            compile_source_with_compilation_limits(source, target, larger)
                .err()
                .as_deref(),
            Some(expected)
        );
        assert!(matches!(
            compile_source_with_admission_and_compilation_limits(source, target, &mut budget(1), larger),
            Err(CheckedCompilationError::Source(error)) if error == expected
        ));
        assert!(matches!(
            execute_source_reference_with_compilation_limits(source, target, vec![],
                MachineLimits::generous(), &mut budget(1), &mut budget(1), larger),
            Err(SourceExecutionError::Compilation(CheckedCompilationError::Source(error)))
                if error == expected
        ));
    }
}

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
        semantic: limits(2048, 2048),
        elaboration: ElaborationLimits::new(64, 4096, 128),
        ..CompilationLimits::default()
    }
}

#[test]
fn explicit_stage_boundaries_reject_before_admission_and_execution() {
    // A local prevents constant folding; the checked sum is independently 42.
    let source = b"module main; fn main() -> u8 !{panic} { let left = 40_u8; left + 2_u8 }";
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
                    elaboration: ElaborationLimits::new(0, nodes, 128),
                    ..exact
                },
                "InvalidInput",
            ),
            (
                CompilationLimits {
                    elaboration: ElaborationLimits::new(64, 0, 128),
                    ..exact
                },
                "InvalidInput",
            ),
            (
                CompilationLimits {
                    elaboration: ElaborationLimits::new(64, nodes, 0),
                    ..exact
                },
                "InvalidInput",
            ),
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
fn historical_json_kernel_preserves_default_and_explicit_stage_boundaries() {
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
        // Whole-source number scanning now exceeds the prior diagnostic node
        // cap too. Preserve that observed stop, not just the enlarged green.
        assert_eq!(
            compile_source_with_limits(KERNEL, target, limits(1024, 2048))
                .err()
                .as_deref(),
            Some("LimitExceeded(Nodes)")
        );
        // The older semantic-only API retains the original executable cap.
        assert_eq!(
            compile_source_with_limits(KERNEL, target, limits(2048, 2048))
                .err()
                .as_deref(),
            Some("LimitExceeded(\"nodes\")")
        );
        assert_eq!(
            compile_source_with_compilation_limits(
                KERNEL,
                target,
                CompilationLimits {
                    elaboration: ElaborationLimits::new(64, 2048, 128),
                    ..diagnostic_compilation_limits()
                },
            )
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
            max_source_bytes: 65_536,
            max_declarations: 64,
            max_resolution_input_bytes: 65_536,
            type_check: TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 65_536).unwrap(),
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
