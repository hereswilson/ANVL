//! Explicit standalone dev build. The ordinary CLI never accepts a worker path.
use super::{MachineInput, Path, shared};
use anvl_runtime::SemanticObservation;
use shared::native;

pub(super) fn compile<'a>(
    llvm: bool,
    program: &'a shared::VerifiedLoweredProgram,
    options: &native::Options,
) -> Result<native::Artifact<'a>, native::NativeError> {
    if llvm {
        native::compile_llvm(program, options)
    } else {
        native::compile(program, options)
    }
}

pub(super) fn emit_llvm(
    program: &shared::VerifiedLoweredProgram,
    output: &Path,
) -> Result<(), String> {
    use std::io::Write;
    let module = if matches!(program.target(), shared::Target::Freestanding(_)) {
        shared::llvm::emit(program).map_err(|e| format!("LLVM export failed: {e:?}"))?
    } else {
        native::emit_hosted_llvm(program)
            .map_err(|e| format!("hosted LLVM export failed: {e:?}"))?
    };
    std::fs::File::create_new(output)
        .and_then(|mut file| file.write_all(module.as_bytes()))
        .map_err(|e| format!("cannot write LLVM IR {}: {e}", output.display()))
}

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
    output: &Path,
    options: native::Options,
    llvm: bool,
) -> Result<(), String> {
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    return compile(llvm, program, &options)
        .and_then(|artifact| artifact.link(options.workers))
        .and_then(|linked| linked.save(source, output))
        .map_err(|e| format!("native build failed: {e:?}"));
    #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
    {
        let _ = (program, source, output, options, llvm);
        Err("standalone native build requires Linux or Windows x86-64".into())
    }
}
