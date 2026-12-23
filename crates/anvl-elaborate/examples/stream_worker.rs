//! Build only. The private Windows supervisor owns containment and execution.
#![forbid(unsafe_code)]

#[cfg(not(all(
    feature = "cli",
    target_os = "windows",
    target_arch = "x86_64",
    target_env = "msvc"
)))]
fn main() -> Result<(), String> {
    Err("stream_worker requires --features cli on Windows x86_64 MSVC".into())
}

#[cfg(all(
    feature = "cli",
    target_os = "windows",
    target_arch = "x86_64",
    target_env = "msvc"
))]
#[path = "../../../examples/csv-to-jsonl/controller_source.rs"]
mod csv;
#[cfg(all(
    feature = "cli",
    target_os = "windows",
    target_arch = "x86_64",
    target_env = "msvc"
))]
#[allow(dead_code)]
#[path = "../../../crates/anvl-host/examples/support/log_cli_program.rs"]
mod log;

#[cfg(all(
    feature = "cli",
    target_os = "windows",
    target_arch = "x86_64",
    target_env = "msvc"
))]
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [app, dir] = args.as_slice()
        && let Some(app @ ("csv" | "log")) = app.to_str()
        && !dir.is_empty()
    {
        return builder::build(app, std::path::Path::new(dir));
    }
    Err("usage: stream_worker csv|log DEST_DIRECTORY".into())
}

#[cfg(all(
    feature = "cli",
    target_os = "windows",
    target_arch = "x86_64",
    target_env = "msvc"
))]
mod builder {
    use super::{csv, log};
    use anvl_elaborate::compile_native_stream_source_with_shared;
    use anvl_native::shared::{self, native};
    use anvl_runtime::{
        Interpreter, MachineInput, MachineLimits, SemanticOp, TargetPointerWidth, ValidatedValue,
    };
    use anvl_semantic::{AdmissionBudget, AdmissionLimits, BootstrapSha256};
    use anvl_type::CanonicalType;
    use std::{fs, io::Write, num::NonZeroUsize, path::Path};

    const TARGET: shared::Target = shared::Target::WindowsX64V2;
    const WIDTH: TargetPointerWidth = TargetPointerWidth::W64;
    const ONE: NonZeroUsize = NonZeroUsize::MIN;
    const GRANT: &str = "log-stream-0.1";

    fn debug(error: impl std::fmt::Debug) -> String {
        format!("{error:?}")
    }
    fn hex(bytes: &[u8; 32]) -> String {
        use std::fmt::Write;
        let mut out = String::with_capacity(64);
        for byte in bytes {
            write!(out, "{byte:02x}").unwrap();
        }
        out
    }
    fn digest(bytes: &[u8]) -> String {
        let mut hash = BootstrapSha256::default();
        hash.update(bytes);
        hex(&hash.finish())
    }

    struct Prepared {
        program: anvl_ssa::VerifiedProgram,
        source: String,
        nodes: usize,
        instances: usize,
    }

    fn prepare(app: &str) -> Result<Prepared, String> {
        let (source, args) = match app {
            "csv" => (csv::controller_source().map_err(debug)?, vec![]),
            "log" => (
                log::application_source().map_err(debug)?,
                log::parse_args(&["--".into(), "-".into()])
                    .map_err(debug)?
                    .arguments(WIDTH),
            ),
            _ => return Err("unknown stream application".into()),
        };
        let compiled = compile_native_stream_source_with_shared(app, source.as_bytes())?;
        for node in compiled.graph.nodes() {
            if let SemanticOp::HostCall {
                capability,
                operation,
                ..
            } = node.operation()
                && (capability.as_ref() != GRANT
                    || !matches!(operation.as_ref(), "read_chunk" | "write_chunk" | "flush"))
            {
                return Err("unrecognized stream binding".into());
            }
        }
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(16_000_000, 10_000, 128).unwrap());
        let program = compiled.program.admit(&mut budget).map_err(debug)?;
        if program.target_pointer_width() != WIDTH || program.stream_charges().is_none() {
            return Err("missing W64 stream trace after admission".into());
        }
        // Match the live worker through typed input and entry binding, without running it.
        let context = program.nominal_context().ok_or("missing nominal context")?;
        let Some(CanonicalType::Function { parameters, .. }) =
            context.function_type(program.entry())
        else {
            return Err("missing stream entry".into());
        };
        if args.len() != parameters.len() {
            return Err("stream argument count".into());
        }
        let mut values = Vec::new();
        for (value, parameter) in args.into_iter().zip(parameters) {
            context
                .validate_closed_type(&parameter.ty, u16::from(WIDTH.bits()), &mut budget)
                .map_err(debug)?;
            let value = ValidatedValue::from_untyped(
                value,
                parameter.ty.clone(),
                context.clone(),
                WIDTH,
                &mut budget,
            )
            .map_err(debug)?;
            budget.charge(1, false).map_err(debug)?;
            values.push(value);
        }
        let limits = MachineLimits::generous()
            .with_transitions(16_000_000)
            .with_value_elements(768_000_000)
            .with_value_bytes(1_073_741_824);
        let input = MachineInput::from_typed(
            values,
            [],
            [],
            limits,
            context,
            program.entry(),
            WIDTH,
            &mut budget,
        )
        .map_err(debug)?;
        Interpreter::new_with_admitted_input(&compiled.graph, input).map_err(debug)?;
        let nodes = budget.nodes_used();
        let instances = budget.instantiations_used();
        Ok(Prepared {
            program,
            source: digest(source.as_bytes()),
            nodes,
            instances,
        })
    }

    // Independently inventoried (function index, source block, operation).
    fn valid_sites(app: &str, sites: &[(u64, u32)]) -> bool {
        let expected: &[(u64, u64, u32)] = match app {
            "csv" => &[(0, 15, 1), (0, 234, 3), (1, 9, 2), (3, 31, 3), (8, 4, 2)],
            "log" => &[(4, 45, 3), (6, 9, 2), (30, 4, 1), (30, 175, 3)],
            _ => return false,
        };
        let mut actual: Vec<_> = sites
            .iter()
            .map(|&(site, op)| (site >> 32, site & 0xffff_ffff, op))
            .collect();
        actual.sort_unstable();
        actual == expected
    }

    pub(super) fn build(app: &str, dir: &Path) -> Result<(), String> {
        let exe = dir.join(format!("{app}.exe"));
        let manifest = dir.join(format!("{app}.json"));
        if exe.try_exists().map_err(debug)? || manifest.try_exists().map_err(debug)? {
            return Err("stream output already exists".into());
        }
        let Prepared {
            program,
            source,
            nodes,
            instances,
        } = prepare(app)?;
        let lowered = shared::stream::lower_and_verify(
            &program,
            GRANT,
            TARGET,
            shared::Limits::default(),
            ONE,
        )
        .map_err(debug)?;
        let options = native::Options {
            workers: ONE,
            verifier: true,
            optimization: native::Optimization::Speed,
            debug: Default::default(),
        };
        let obj = native::compile_stream_llvm(&lowered, &program, &options).map_err(debug)?;
        if !valid_sites(app, &obj.sites)
            || obj.object.is_empty()
            || obj.meter.is_empty()
            || obj.ir.is_empty()
        {
            return Err("invalid stream artifact or host sites".into());
        }
        fs::create_dir_all(dir).map_err(debug)?;
        native::save_stream_worker(&obj, &exe, ONE).map_err(debug)?;
        let image = fs::read(&exe).map_err(debug)?;
        if image.is_empty() {
            return Err("empty worker image".into());
        }
        let json = serde_json::json!({
            "schema":"ANVL-private-stream-1","app":app,"target":"WindowsX64V2",
            "contract":hex(&obj.contract),"image":digest(&image),"source":source,
            "meter":digest(obj.meter.as_bytes()),"object":digest(&obj.object),"ir":digest(obj.ir.as_bytes()),
            "sites":obj.sites,"nodes":nodes,"instances":instances,
        });
        let mut out = fs::File::create_new(manifest).map_err(debug)?;
        out.write_all(&serde_json::to_vec(&json).map_err(debug)?)
            .map_err(debug)?;
        out.sync_all().map_err(debug)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn rejects_mislabeled_or_modified_source() {
            let mut source = csv::controller_source().unwrap();
            for app in ["log", "other", "csv"] {
                if app == "csv" {
                    source.replace_range(..1, "M");
                }
                assert_eq!(
                    compile_native_stream_source_with_shared(app, source.as_bytes())
                        .err()
                        .as_deref(),
                    Some("unknown native stream source")
                );
            }
        }

        #[test]
        fn grant_is_required_even_for_the_fixed_controller() {
            let program = prepare("csv").unwrap().program;
            let lower = |grant| {
                shared::stream::lower_and_verify(
                    &program,
                    grant,
                    TARGET,
                    shared::Limits::default(),
                    ONE,
                )
            };
            assert!(matches!(
                lower("wrong"),
                Err(shared::Error::Invalid("stream grant"))
            ));
            lower(GRANT).unwrap();
        }

        #[test]
        fn rejects_duplicate_sites_and_changed_operations() {
            let mut sites = vec![
                (15, 1),
                (234, 3),
                ((1 << 32) | 9, 2),
                ((3 << 32) | 31, 3),
                ((8 << 32) | 4, 2),
            ];
            sites.reverse();
            assert!(valid_sites("csv", &sites));
            sites[0].1 = 1;
            assert!(!valid_sites("csv", &sites));
            sites[0] = sites[1];
            assert!(!valid_sites("csv", &sites));
        }

        #[test]
        fn setup_includes_the_log_arguments() {
            let prepared = prepare("log").unwrap();
            // The independently inventoried program alone consumed 67,540 nodes.
            // A 256-element filter must also have been admitted before recording setup.
            assert!(prepared.nodes >= 67_540 + 256);
            assert!(prepared.instances > 0 && prepared.instances < prepared.nodes);
        }
    }
}
