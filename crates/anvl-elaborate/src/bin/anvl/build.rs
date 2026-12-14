//! Linux standalone builds. The ordinary CLI never accepts a worker or launcher path.
use super::{MachineInput, Path, shared};
use anvl_runtime::SemanticObservation;
use shared::native;

pub(super) struct Embedded {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    bundle: native::Standalone,
}

pub(super) fn embedded() -> Result<Option<Embedded>, String> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    return native::Standalone::current()
        .map(|result| result.map(|bundle| Embedded { bundle }))
        .map_err(|e| format!("standalone admission failed: {e:?}"));
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    Ok(None)
}

impl Embedded {
    pub(super) fn take_source(&mut self) -> Vec<u8> {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        return self.bundle.take_source();
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        unreachable!("embedded() always returns None on this platform")
    }

    pub(super) fn execute(
        self,
        program: &shared::VerifiedLoweredProgram,
        input: &MachineInput,
    ) -> Result<SemanticObservation, String> {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        return self
            .bundle
            .execute(program, input)
            .map(|execution| execution.observation)
            .map_err(|e| format!("native execution failed: {e:?}"));
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        {
            let _ = (program, input);
            Err("standalone execution requires Linux x86-64".into())
        }
    }
}

pub(super) fn emit(
    program: &shared::VerifiedLoweredProgram,
    source: &[u8],
    release: Option<&anvl_elaborate::Compilation<()>>,
    minimal: bool,
    single_process: bool,
    output: &Path,
    options: native::Options,
) -> Result<(), String> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        #[cfg(not(anvl_release_launcher))]
        if release.is_some() || single_process {
            return Err(
                "release launcher unavailable. Build the CLI with examples/native-tools/build.sh"
                    .into(),
            );
        }
        let compile = if minimal {
            native::compile_minimal
        } else {
            native::compile
        };
        let linked = compile(program, &options)
            .and_then(|artifact| {
                if release.is_some() {
                    artifact.link_release(options.workers)
                } else {
                    artifact.link(options.workers)
                }
            })
            .map_err(|e| format!("native build failed: {e:?}"))?;
        #[cfg(anvl_release_launcher)]
        if let Some(compiled) = release {
            fn rows<'a, T>(
                names: &'a std::collections::BTreeMap<anvl_semantic::DigestDescriptor, T>,
                visible: &std::collections::BTreeSet<&anvl_semantic::DigestDescriptor>,
            ) -> Vec<(&'a str, &'a str, &'a T)> {
                names
                    .iter()
                    .filter(|(k, _)| visible.contains(k))
                    .map(|(k, value)| (k.domain(), k.digest(), value))
                    .collect()
            }
            let template = include_bytes!(env!("ANVL_RELEASE_LAUNCHER"));
            return linked
                .save_release_with_scan(template, output, single_process, |visible, writer| {
                    serde_json::to_writer(
                        writer,
                        &(
                            rows(&compiled.display_names, visible),
                            rows(&compiled.instance_names, visible),
                        ),
                    )
                    .map_err(|_| native::NativeError::Unsupported("release display metadata size"))
                })
                .map_err(|e| format!("native build failed: {e:?}"));
        }
        linked
            .save(source, output)
            .map_err(|e| format!("native build failed: {e:?}"))
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    {
        let _ = (
            program,
            source,
            release,
            minimal,
            single_process,
            output,
            options,
        );
        Err("standalone native build requires Linux x86-64".into())
    }
}
