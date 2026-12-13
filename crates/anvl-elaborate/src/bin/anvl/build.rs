//! Explicit standalone dev build. The ordinary CLI never accepts a worker path.
use super::{MachineInput, Path, shared};
use anvl_runtime::SemanticObservation;
use shared::native;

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
    output: &Path,
    options: native::Options,
) -> Result<(), String> {
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    return native::compile(program, &options)
        .and_then(|artifact| artifact.link(options.workers))
        .and_then(|linked| linked.save(source, output))
        .map_err(|e| format!("native build failed: {e:?}"));
    #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
    {
        let _ = (program, source, output, options);
        Err("standalone native build requires Linux or Windows x86-64".into())
    }
}
