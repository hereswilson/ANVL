//! Exact repeats of one verified, hosted LLVM run. The only retained object
//! bytes belong to SavedLink. Hits never load cached bytes from disk.
use super::*;
use sha2::{Digest, Sha256};
use std::ffi::OsString;

#[derive(PartialEq)]
struct Inputs {
    ir: String,
    target: Target,
    optimization: Optimization,
    compiler: OsString,
    args: Vec<OsString>,
    environment: Vec<(OsString, Option<OsString>)>,
    cwd: OsString,
    stage_root: OsString,
}

impl Inputs {
    fn capture(
        build: &LlvmBuild<'_>,
        ir: String,
        target: Target,
        optimization: Optimization,
    ) -> Option<Self> {
        // Only the fresh private directory suffix varies. Match its parent,
        // both file roles and all the compiler options before the fixed -o.
        let command = &build.command;
        let dir = command.get_current_dir()?;
        if ir.len() > package::MAX_IMAGE
            || dir != build.directory.0.as_path()
            || build.source != dir.join("module.ll")
            || build.object != dir.join("module.o")
        {
            return None;
        }
        Self::key(command, dir.parent()?, ir, target, optimization)
    }

    fn key(
        command: &Command,
        root: &Path,
        ir: String,
        target: Target,
        optimization: Optimization,
    ) -> Option<Self> {
        Some(Self {
            ir,
            target,
            optimization,
            compiler: command.get_program().to_owned(),
            args: command.get_args().map(Into::into).collect(),
            environment: command
                .get_envs()
                .map(|(k, v)| (k.to_owned(), v.map(Into::into)))
                .collect(),
            cwd: std::env::current_dir().ok()?.into_os_string(),
            stage_root: root.as_os_str().to_owned(),
        })
    }
}

pub(in crate::shared::native) struct Entry {
    inputs: Inputs,
    pin: [u8; 32],
    pub(in crate::shared::native) reused: bool,
    pub(in crate::shared::native) compared: bool,
}

fn select(
    prior: &mut Option<Box<SavedLink>>,
    inputs: Option<Inputs>,
    verify: bool,
    compile: impl FnOnce() -> Result<Vec<u8>, NativeError>,
) -> Result<(Vec<u8>, Option<Entry>), NativeError> {
    const MISMATCH: NativeError = NativeError::Invalid("session LLVM object mismatch");
    let Some(inputs) = inputs else {
        *prior = None;
        return Ok((compile()?, None));
    };
    let hit = prior
        .as_ref()
        .and_then(|s| s.llvm.as_ref())
        .is_some_and(|e| e.inputs == inputs);
    if !hit {
        *prior = None;
    }
    let object = match prior {
        Some(saved) if !verify => saved.object.clone(),
        _ => compile()?,
    };
    let pin: [u8; 32] = Sha256::digest(&object).into();
    if let Some(saved) = prior
        && (saved.llvm.as_ref().is_none_or(|e| e.pin != pin) || saved.object != object)
    {
        return Err(MISMATCH);
    }
    let entry = (object.len() <= package::MAX_IMAGE).then_some(Entry {
        inputs,
        pin,
        reused: hit && !verify,
        compared: hit && verify,
    });
    Ok((object, entry))
}

// Construct only the prospective command key. This path cannot execute
// the compiler. Any missing property goes through normal authenticated setup.
fn provisional(
    sdk: &crate::dev_sdk::Sdk,
    prior: Option<&SavedLink>,
    ir: &str,
    target: Target,
    optimization: Optimization,
) -> Option<Inputs> {
    let old = &prior?.llvm.as_ref()?.inputs;
    if old.ir != ir {
        return None;
    }
    let compiler = if target == Target::WindowsX64V2 {
        sdk.compiler.path()
    } else {
        sdk.llvm.as_ref()?.driver.path()
    };
    let command = llvm_command(target, compiler, optimization, false).ok()?;
    let root = std::env::temp_dir().canonicalize().ok()?;
    let key = Inputs::key(&command, &root, ir.to_owned(), target, optimization)?;
    (*old == key).then_some(key)
}

pub(in crate::shared::native) fn compile<'a>(
    program: &'a VerifiedLoweredProgram,
    optimization: Optimization,
    request: &mut SessionLink,
    verify: bool,
) -> Result<(Artifact<'a>, Option<Entry>), NativeError> {
    let mut next = None;
    let artifact = llvm::compile_using(program, |target, ir, proof| {
        let sdk = llvm_sdk(target)?;
        let prior = &mut request.prior;
        // A proof depends on this exact object and its fresh stack report.
        // Neither reuse nor retain a generation in either session mode.
        let (object, entry) = if !proof
            && !verify
            && let Some(inputs) = provisional(&sdk, prior.as_deref(), &ir, target, optimization)
        {
            let selected = select(prior, Some(inputs), false, || {
                Err(NativeError::Invalid("session LLVM object mismatch"))
            });
            // A bad compiler pin still wins over a corrupt retained object.
            if selected.is_err() {
                checked_compiler(&sdk)?;
            }
            let hit = selected?;
            request.llvm = Some(LinkSdk {
                sdk,
                compiler_pending: true,
            });
            hit
        } else {
            if proof || !verify {
                *prior = None;
            }
            let evidence = proof.then_some(&program.program);
            let build = prepare_llvm(&sdk, target, &ir, optimization, evidence)?;
            let inputs = if proof {
                None
            } else {
                Inputs::capture(&build, ir, target, optimization)
            };
            let fresh = select(prior, inputs, verify, || build.finish())?;
            request.llvm = Some(LinkSdk {
                sdk,
                compiler_pending: false,
            });
            fresh
        };
        next = entry;
        Ok(object)
    })?;
    Ok((artifact, next))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> Inputs {
        Inputs {
            ir: "module one".into(),
            target: Target::WindowsX64V2,
            optimization: Optimization::Speed,
            compiler: "clang".into(),
            args: vec!["-O2".into()],
            environment: vec![("SystemRoot".into(), Some("windows".into()))],
            cwd: "project".into(),
            stage_root: "temp".into(),
        }
    }

    // Only exercise the selection logic. These sentinel bytes are never linked.
    fn saved() -> Option<Box<SavedLink>> {
        let mut prior = None;
        let (object, llvm) =
            select(&mut prior, Some(inputs()), false, || Ok(vec![41, 42])).unwrap();
        assert!(llvm.as_ref().is_some_and(|e| !e.reused && !e.compared));
        Some(Box::new(SavedLink {
            object,
            llvm,
            ..SavedLink::default()
        }))
    }

    #[test]
    fn llvm_session_deferred_compiler_error_precedes_link_and_launcher_errors() {
        // Pin local data only. Neither file is executed.
        const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let target = host_target().unwrap();
        let mut sdk = admit_sdk(target).unwrap();
        let mut dir = Directory::empty().unwrap();
        let driver = dir.write("driver", b"abd").unwrap();
        let linker = dir.write("linker", b"abd").unwrap();
        let pin = |file: &Path| {
            serde_json::from_value::<crate::dev_sdk::Pin>(
                serde_json::json!({"path":file,"sha256":ABC}),
            )
            .unwrap()
        };
        if target == Target::WindowsX64V2 {
            sdk.compiler = pin(&driver);
        } else {
            let llvm = sdk.llvm.as_mut().unwrap();
            llvm.driver = pin(&driver);
            llvm.libraries =
                std::collections::BTreeMap::from([(driver.display().to_string(), ABC.to_owned())]);
        }
        sdk.linker = pin(&linker);
        sdk.pins.clear();
        let auth = LinkSdk {
            sdk,
            compiler_pending: true,
        };
        let workers = NonZeroUsize::MIN;
        for compiler_bad in [true, false] {
            let reason = if compiler_bad {
                format!(
                    "LLVM SDK unavailable: native SDK SHA-256 mismatch: {}",
                    driver.display()
                )
            } else {
                fs::write(&driver, b"abc").unwrap();
                format!("native SDK SHA-256 mismatch: {}", linker.display())
            };
            // Unexpected link misses authenticate the same snapshot before staging.
            assert_eq!(
                auth.authenticate(workers),
                Err(NativeError::Sdk(reason.clone()))
            );
            for gate in [true, false] {
                let mut staged = None;
                let result = prepare_link_hit(auth.clone(), workers, gate, |dir, _| {
                    staged = Some(dir.0.clone());
                    Err::<(), _>(NativeError::Protocol("provisional launch failure"))
                });
                assert_eq!(result.err(), Some(NativeError::Sdk(reason.clone())));
                assert_eq!(staged.is_some(), gate);
                if let Some(path) = staged {
                    assert!(!path.try_exists().unwrap());
                }
            }
        }
        fs::write(&linker, b"abc").unwrap();
        auth.authenticate(workers).unwrap();
    }

    #[cfg(anvl_native_sdk)]
    #[cfg_attr(
        target_os = "linux",
        ignore = "requires the separate pinned Linux LLVM SDK"
    )]
    #[test]
    fn llvm_session_worker_change_reauthenticates_compiler_on_object_hit() {
        use crate::shared::native::conformance::lowered;
        use anvl_runtime::{MachineLimits, RuntimeValue};

        let program = lowered("module main; fn main(x:bool)->bool {!x}");
        let mut prior = None;
        for (count, link_hit, fault) in [
            (1, false, false),
            (1, true, false),
            (2, false, false),
            (1, false, true),
        ] {
            let workers = NonZeroUsize::new(count).unwrap();
            let object_hit = prior.is_some();
            let mut request = SessionLink::from(prior.take());
            let (artifact, entry) =
                compile(&program, Optimization::Speed, &mut request, false).unwrap();
            assert_eq!(entry.as_ref().unwrap().reused, object_hit);
            if fault {
                // Keep the authenticated compiler path. Only this request's expected digest changes.
                let auth = request.llvm.as_mut().unwrap();
                let path = checked_compiler(&auth.sdk).unwrap();
                let pin = if cfg!(windows) {
                    &mut auth.sdk.compiler
                } else {
                    &mut auth.sdk.llvm.as_mut().unwrap().driver
                };
                assert_eq!(pin.path(), path);
                *pin = serde_json::from_value(
                    serde_json::json!({"path":path,"sha256":"0".repeat(64)}),
                )
                .unwrap();
                let result = artifact.link_session::<()>(
                    workers,
                    request,
                    false,
                    |_, _| {},
                    |_, _, _, _| panic!("prepared launch before compiler authentication"),
                );
                assert_eq!(
                    result.err(),
                    Some(NativeError::Sdk(format!(
                        "LLVM SDK unavailable: native SDK SHA-256 mismatch: {}",
                        path.display()
                    )))
                );
                continue;
            }
            let input = MachineInput::new(
                [RuntimeValue::Bool(link_hit)],
                [],
                [],
                MachineLimits::generous(),
            )
            .unwrap()
            .with_sufficient_resources();
            let (execution, saved) = artifact
                .run_session(workers, &input, request, false, |_, _| {})
                .unwrap();
            assert_eq!(saved.reused, link_hit);
            assert_eq!(
                execution.observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Bool(!link_hit)))
            );
            prior = saved.retain_llvm(entry);
            assert!(prior.is_some());
        }
    }

    #[test]
    fn llvm_session_hit_and_independent_comparison() {
        let (bytes, entry) =
            select(&mut saved(), Some(inputs()), false, || panic!("recompiled")).unwrap();
        assert_eq!(bytes, [41, 42]);
        assert!(entry.as_ref().is_some_and(|e| e.reused && !e.compared));
        // A byte hit without a linked image cannot seed the next request.
        assert!(saved().unwrap().retain_llvm(entry).is_none());
        let mut compiled = false;
        let (_, entry) = select(&mut saved(), Some(inputs()), true, || {
            compiled = true;
            Ok(vec![41, 42])
        })
        .unwrap();
        assert!(compiled && entry.is_some_and(|e| !e.reused && e.compared));
        assert!(matches!(
            select(&mut saved(), Some(inputs()), true, || Ok(vec![42, 41])),
            Err(NativeError::Invalid("session LLVM object mismatch"))
        ));
        for verify in [true, false] {
            let mut prior = saved();
            prior.as_mut().unwrap().object[0] ^= 1;
            assert!(matches!(
                select(&mut prior, Some(inputs()), verify, || Ok(vec![41, 42])),
                Err(NativeError::Invalid("session LLVM object mismatch"))
            ));
        }
    }

    #[test]
    fn llvm_session_changed_inputs_drop_the_link_too() {
        let edits: &[fn(&mut Inputs)] = &[
            |k| k.ir.push('!'),
            |k| k.compiler.push("2"),
            |k| k.args.push("-g".into()),
            |k| k.target = Target::LinuxX64V2,
            |k| k.optimization = Optimization::None,
            |k| k.environment[0].1 = None,
            |k| k.cwd.push("2"),
            |k| k.stage_root.push("2"),
        ];
        for edit in edits {
            let mut key = inputs();
            edit(&mut key);
            let mut prior = saved();
            let (object, entry) = select(&mut prior, Some(key), false, || Ok(vec![9])).unwrap();
            assert_eq!(object, [9]);
            assert!(prior.is_none() && entry.is_some_and(|e| !e.reused && !e.compared));
        }
        let mut prior = saved();
        let (bytes, entry) = select(&mut prior, None, false, || Ok(vec![8])).unwrap();
        assert_eq!(bytes, [8]);
        assert!(prior.is_none() && entry.is_none());
    }

    #[cfg(anvl_native_sdk)]
    #[cfg_attr(
        target_os = "linux",
        ignore = "requires the separate pinned Linux LLVM SDK"
    )]
    #[test]
    fn llvm_session_stack_proof_never_reuses() {
        use crate::shared::native::conformance::lowered;

        // At 349513 elements the independent argument snapshots and old
        // cumulative slot charge cross 16 MiB. The object needs fresh evidence.
        let program = lowered(
            "module main;
        type Table=[u64;349513];
        fn peek(a:Table,b:Table,i:usize)->u64 !{panic} { a[i]+b[i] }
        fn main(rounds:usize,index:usize,seed:u64)->u64 !{panic} {
            var a=[7_u64;349513];
            let b=[19_u64;349513];
            a[index]=seed;
            let saved=a;
            var total=0_u64;
            var j=0_usize;
            while j<rounds {
                let i=(index+j*37_usize)%349513_usize;
                let value=peek(a,b,i);
                total=total+value;
                a[i]=seed+u64(j)+1_u64;
                j=j+1_usize;
            };
            total+saved[index]*1000003_u64+a[index]*11_u64
        }",
        );
        for verify in [false, true] {
            let mut request = SessionLink::from(saved());
            let (artifact, entry) =
                compile(&program, Optimization::Speed, &mut request, verify).unwrap();
            assert!(!artifact.object.is_empty());
            assert!(entry.is_none() && request.prior.is_none());
            assert!(!request.llvm.unwrap().compiler_pending);
        }
    }
}
