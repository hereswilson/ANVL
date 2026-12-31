//! Standalone builds and object emission. The ordinary CLI never accepts a worker or launcher path.
use super::{MachineInput, Path, shared};
use anvl_runtime::SemanticObservation;
use shared::native;

pub(super) struct LlvmReport<'a> {
    pub(super) name: &'a dyn Fn(usize) -> Option<String>,
    pub(super) stack: Option<usize>,
}

impl LlvmReport<'_> {
    pub(super) fn reason(&self, error: &native::NativeError) -> String {
        let native::NativeError::LlvmFrame(frame) = error else {
            return format!("{error:?}");
        };
        match (self.name)(frame.function) {
            Some(name) if frame.entry_bridge => format!("entry bridge for `{name}`: {frame}"),
            Some(name) => format!("in `{name}`: {frame}"),
            None => frame.to_string(),
        }
    }

    pub(super) fn profile(&self) {
        if std::env::var("ANVL_PROFILE_STACK").as_deref() == Ok("1") {
            use std::io::Write;
            let size = self
                .stack
                .map_or_else(|| "unknown".into(), |n| format!("{n} bytes"));
            let _ = writeln!(
                std::io::stderr(),
                "LLVM planned explicit stack slots (entry bridge + longest reachable call chain): {size}"
            );
        }
    }
}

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
    report: &LlvmReport<'_>,
) -> Result<(), String> {
    use std::io::Write;
    let module = if matches!(program.target(), shared::Target::Freestanding(_)) {
        shared::llvm::emit(program).map_err(|e| format!("LLVM export failed: {e:?}"))?
    } else {
        native::emit_hosted_llvm(program)
            .map_err(|e| format!("hosted LLVM export failed: {}", report.reason(&e)))?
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

#[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
fn profiling() -> bool {
    std::env::var_os("ANVL_PROFILE_COMPILE").is_some()
}

#[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
fn stage(name: &str, time: std::time::Duration) {
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr(),
        "compile stage: {name}: {:.3} ms",
        time.as_secs_f64() * 1000.
    );
}

pub(super) struct Embedded {
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    bundle: native::Standalone,
}

pub(super) fn embedded() -> Result<Option<Embedded>, String> {
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    {
        let started = profiling().then(std::time::Instant::now);
        let bundle = native::Standalone::current()
            .map_err(|e| format!("standalone admission failed: {e:?}"))?;
        Ok(bundle.map(|bundle| {
            if let Some(started) = started {
                stage("embedded admission", started.elapsed());
            }
            Embedded { bundle }
        }))
    }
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

    pub(super) fn prepare(
        self,
        _eligible: bool,
    ) -> impl FnOnce(&shared::VerifiedLoweredProgram, &MachineInput) -> Result<SemanticObservation, String>
    {
        #[cfg(all(windows, target_arch = "x86_64"))]
        let run = self.bundle.prepare_recheck(_eligible);
        move |program, input| {
            #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
            {
                let started = profiling().then(std::time::Instant::now);
                #[cfg(windows)]
                let (execution, overlap) =
                    run(program, input).map_err(|e| format!("native execution failed: {e:?}"))?;
                #[cfg(target_os = "linux")]
                let execution = self
                    .bundle
                    .execute(program, input)
                    .map_err(|e| format!("native execution failed: {e:?}"))?;
                if let Some(started) = started {
                    // Child wall includes the kernel and may start before this stage.
                    stage("bundle execution", started.elapsed());
                    #[cfg(windows)]
                    if let Some(overlap) = overlap {
                        stage("native launcher overlap", overlap);
                    }
                    stage("native child", execution.wall_time);
                    stage("native kernel", execution.kernel_time);
                }
                Ok(execution.observation)
            }
            #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
            {
                let _ = (program, input);
                Err("standalone execution requires Linux or Windows x86-64".into())
            }
        }
    }
}

pub(super) struct Backend {
    pub(super) llvm: bool,
    pub(super) minimal: bool,
    pub(super) single_process: bool,
}

pub(super) struct Package<'a> {
    pub(super) release: Option<&'a anvl_elaborate::Compilation<()>>,
    pub(super) report: LlvmReport<'a>,
}

pub(super) fn emit(
    program: &shared::VerifiedLoweredProgram,
    source: &[u8],
    package: Option<Package<'_>>,
    backend: Backend,
    output: &Path,
    options: native::Options,
    session: Option<(&mut native::SessionCodegen, bool)>,
) -> Result<(), String> {
    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    {
        let release = package.as_ref().and_then(|p| p.release);
        #[cfg(not(anvl_release_launcher))]
        let _ = backend.single_process;
        #[cfg(not(anvl_release_launcher))]
        if release.is_some() {
            return Err(
                "release launcher unavailable. Rebuild the CLI with ANVL_RELEASE_LAUNCHER set to the absolute path of the matching anvl-launcher binary".into(),
            );
        }
        let profile = profiling();
        if let Some((cache, exact)) = session {
            if release.is_some()
                || backend.minimal
                || backend.llvm
                || backend.single_process
                || options.optimization != native::Optimization::None
                || !options.verifier
            {
                return Err("codegen reuse requires a verified development build".into());
            }
            return cache
                .build_dev(program, &options, source, output, exact, |name, time| {
                    if profile {
                        stage(name, time);
                    }
                })
                .map_err(|e| format!("native build failed: {e:?}"));
        }
        let mut report = package.ok_or("missing native build context")?.report;
        let linked = if backend.minimal {
            native::compile_minimal(program, &options)
        } else {
            compile(backend.llvm, program, &options)
        }
        .and_then(|artifact| {
            report.stack = artifact.times.llvm_stack;
            if profile {
                if backend.llvm && !backend.minimal {
                    stage("LLVM IR", artifact.times.llvm);
                } else {
                    stage("Cranelift", artifact.times.cranelift);
                }
                stage("native object", artifact.times.object);
            }
            if release.is_some() {
                artifact.link_release(options.workers)
            } else {
                artifact.link(options.workers)
            }
        })
        .map_err(|e| format!("native build failed: {}", report.reason(&e)))?;
        if profile {
            stage("native SDK verification", linked.sdk_time);
            stage("native staging", linked.staging_time);
            stage("native link", linked.link_time);
        }
        let started = profile.then(std::time::Instant::now);
        let packaged = |_: &()| {
            if let Some(started) = started {
                stage("native packaging", started.elapsed());
            }
            if backend.llvm {
                report.profile();
            }
        };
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
                .save_release_with_scan(
                    template,
                    output,
                    backend.single_process,
                    |visible, writer| {
                        serde_json::to_writer(
                            writer,
                            &(
                                rows(&compiled.display_names, visible),
                                rows(&compiled.instance_names, visible),
                            ),
                        )
                        .map_err(|_| {
                            native::NativeError::Unsupported("release display metadata size")
                        })
                    },
                )
                .inspect(packaged)
                .map_err(|e| format!("native build failed: {e:?}"));
        }
        linked
            .save(source, output)
            .inspect(packaged)
            .map_err(|e| format!("native build failed: {e:?}"))
    }
    #[cfg(not(all(any(target_os = "linux", windows), target_arch = "x86_64")))]
    {
        let _ = (program, source, package, backend, output, options, session);
        Err("standalone native build requires Linux or Windows x86-64".into())
    }
}
