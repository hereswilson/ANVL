//! Regression tests for the two fixed worker controllers. No native execution.
use super::lower_and_verify;
use super::*;
use anvl_elaborate::{CompilationLimits, ElaborationLimits, compile_log_stream_source_with_shared};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};

#[path = "../../../../examples/csv-to-jsonl/controller_source.rs"]
mod csv;
#[allow(dead_code)]
#[path = "../../../../crates/anvl-host/examples/support/log_cli_program.rs"]
mod log;

fn limits() -> CompilationLimits {
    CompilationLimits {
        max_source_bytes: 131_072,
        max_declarations: 128,
        max_resolution_input_bytes: 131_072,
        type_check: anvl_type::TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 262_144)
            .unwrap(),
        semantic: SemanticLimits::new(
            128, 8192, 8192, 131_072, 8192, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512,
            524_288,
        )
        .unwrap(),
        elaboration: ElaborationLimits::new(64, 8192, 128),
        ..CompilationLimits::default()
    }
}

fn admitted(source: &str) -> VerifiedProgram {
    let limits = limits();
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(16_000_000, 10_000, 128).unwrap());
    let c =
        compile_log_stream_source_with_shared(source.as_bytes(), TargetPointerWidth::W64, limits)
            .unwrap();
    // The ordinary dependency has no CLI feature. Use its checked signature
    // and executable graph as inputs to the private trace-producing SSA path.
    let signatures = c.graph.definitions().iter().enumerate().map(|(index, d)| {
        let f = c
            .program
            .functions()
            .iter()
            .find(|v| v.function().subject() == d.subject())
            .unwrap()
            .function();
        let sig = f.signature();
        let parameters = d.parameters().iter().enumerate().map(|(i, p)| {
            anvl_ssa::LoweringParameter::new(
                p.binder().clone(),
                sig.parameters()[i].clone(),
                sig.parameter_ownerships()[i],
            )
            .with_mode(p.mode())
        });
        (
            anvl_runtime::DefinitionIndex::new(index as u32),
            anvl_ssa::LoweringSignature::new(
                parameters,
                sig.result().clone(),
                f.declared_effects().iter().copied(),
            ),
        )
    });
    let traced = anvl_ssa::lower_stream_program(&c.graph, signatures, limits.ssa).unwrap();
    assert_eq!(
        lower_and_verify(&traced, GRANT, WIN, Limits::default(), ONE),
        Err(Error::Invalid("stream charges"))
    );
    traced.admit(&mut budget).unwrap()
}
const WIN: Target = Target::WindowsX64V2;
const ONE: NonZeroUsize = NonZeroUsize::MIN;

/// Names for the functions of the CSV or LOG controller. Functions are ordered
/// by identity, so every rule change moves them.
#[cfg(feature = "native-dev")]
pub(in crate::shared) fn function_names(
    log: bool,
) -> std::collections::BTreeMap<DigestDescriptor, Box<str>> {
    let source = if log {
        log::application_source().unwrap().to_string()
    } else {
        csv::controller_source().unwrap().to_string()
    };
    let compiled =
        compile_log_stream_source_with_shared(source.as_bytes(), TargetPointerWidth::W64, limits());
    let places = compiled.unwrap().function_places.into_iter();
    places
        .map(|(subject, place)| (subject, place.name))
        .collect()
}

#[cfg(feature = "native-dev")]
pub(in crate::shared) fn admitted_log() -> VerifiedProgram {
    admitted(&log::application_source().unwrap())
}

#[cfg(feature = "native-dev")]
pub(in crate::shared) fn admitted_csv() -> VerifiedProgram {
    admitted(&csv::controller_source().unwrap())
}

#[test]
fn only_fixed_stream_lowering_accepts_current_controllers() {
    let limits = Limits::default();
    for (source, sites) in [
        (
            csv::controller_source().unwrap(),
            vec![
                (3, 4, 2),
                (11, 31, 3),
                (14, 15, 1),
                (14, 234, 3),
                (15, 9, 2),
            ],
        ),
        (
            log::application_source().unwrap(),
            vec![(13, 4, 1), (13, 175, 3), (34, 45, 3), (45, 9, 2)],
        ),
    ] {
        let p = admitted(&source);
        assert_eq!(
            crate::shared::lower_and_verify(&p, WIN, limits, ONE),
            Err(Error::Unsupported("representation family"))
        );
        assert_eq!(
            lower_and_verify(&p, "ungranted", WIN, limits, ONE),
            Err(Error::Invalid("stream grant"))
        );
        assert_eq!(
            lower_and_verify(&p, GRANT, Target::LinuxX64V2, limits, ONE),
            Err(Error::Unsupported("stream target"))
        );
        assert_eq!(
            lower_and_verify(&p, GRANT, WIN, Limits { work: 0, ..limits }, ONE),
            Err(Error::Limit("work"))
        );
        let verified = super::lower_and_verify(&p, GRANT, WIN, limits, ONE).unwrap();
        assert!(verified.program.stream);
        let mut observed = Vec::new();
        for f in &verified.program.functions {
            for o in &f.operations {
                if let Op::Stream { site, op, .. } = o {
                    observed.push((*site >> 32, *site & 0xffff_ffff, *op));
                }
            }
        }
        observed.sort_unstable();
        assert_eq!(observed, sites);
        assert_eq!(
            verify::verify(&p, verified.program.clone(), limits, ONE),
            Err(Error::Unsupported("private stream route"))
        );
        assert_eq!(
            interpret(&verified, &[], ExecutionLimits::default()).unwrap_err(),
            InterpretError::Invalid("private stream route")
        );
        for (mutation, reason) in [
            (0, "stream site"),
            (1, "stream operation"),
            (2, "stream point"),
        ] {
            let mut bad = verified.program.clone();
            let f = bad
                .functions
                .iter_mut()
                .find(|f| f.operations.iter().any(|o| matches!(o, Op::Stream { .. })))
                .unwrap();
            let i = f
                .operations
                .iter()
                .position(|o| matches!(o, Op::Stream { .. }))
                .unwrap();
            match mutation {
                0 => {
                    if let Op::Stream { site, .. } = &mut f.operations[i] {
                        *site ^= 1;
                    }
                }
                1 => {
                    if let Op::Stream { op, .. } = &mut f.operations[i] {
                        *op = 99;
                    }
                }
                _ => f.operations[i - 1] = Op::Point { block: 0, pos: 0 },
            }
            assert_eq!(
                verify::verify_stream(&p, bad, limits, ONE),
                Err(Error::Invalid(reason))
            );
        }
    }
}
