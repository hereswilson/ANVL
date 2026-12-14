//! Standalone builds and object emission. The ordinary CLI never accepts a worker or launcher path.
use super::{MachineInput, Path, shared};
use anvl_runtime::SemanticObservation;
use shared::native;

pub(super) fn object_target(triple: &std::ffi::OsStr) -> Result<shared::Target, String> {
    if triple != "aarch64-unknown-linux-gnu" {
        return Err("unsupported object target (expected aarch64-unknown-linux-gnu)".into());
    }
    #[cfg(feature = "native-arm64")]
    return Ok(shared::Target::LinuxArm64);
    #[cfg(not(feature = "native-arm64"))]
    Err("Arm64 object emission requires rebuilding anvl with --features native-arm64".into())
}

/// Cross-compilation stops at a relocatable object. No host SDK, linker or
/// execution authority is selected by the requested target.
pub(super) fn emit_object(
    program: &shared::VerifiedLoweredProgram,
    output: &Path,
    options: native::Options,
) -> Result<(), String> {
    use std::io::Write;
    let artifact = native::compile(program, &options)
        .map_err(|e| format!("native object build failed: {e:?}"))?;
    std::fs::File::create_new(output)
        .and_then(|mut file| file.write_all(artifact.object_bytes()))
        .map_err(|e| format!("cannot write native object {}: {e}", output.display()))
}

pub(super) struct Embedded {
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    bundle: native::Standalone,
}

pub(super) fn embedded() -> Result<Option<Embedded>, String> {
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    return native::Standalone::current()
        .map(|result| result.map(|bundle| Embedded { bundle }))
        .map_err(|e| format!("standalone admission failed: {e:?}"));
    #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
    Ok(None)
}

impl Embedded {
    pub(super) fn take_source(&mut self) -> Vec<u8> {
        #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
        return self.bundle.take_source();
        #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
        unreachable!("embedded() always returns None on this platform")
    }

    pub(super) fn execute(
        self,
        program: &shared::VerifiedLoweredProgram,
        input: &MachineInput,
    ) -> Result<SemanticObservation, String> {
        #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
        return self
            .bundle
            .execute(program, input)
            .map(|execution| execution.observation)
            .map_err(|e| format!("native execution failed: {e:?}"));
        #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
        {
            let _ = (program, input);
            Err("standalone execution requires Linux or Windows x86-64".into())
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
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    {
        #[cfg(windows)]
        if release.is_some() || single_process {
            return Err("standalone --release requires Linux x86-64".into());
        }
        #[cfg(all(target_os = "linux", not(anvl_release_launcher)))]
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
                #[cfg(anvl_release_launcher)]
                if release.is_some() {
                    return artifact.link_release(options.workers);
                }
                artifact.link(options.workers)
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
    #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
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
        Err("standalone native build requires Linux or Windows x86-64".into())
    }
}
