use super::*;
use crate::shared::native::conformance::lowered;
use std::os::windows::process::CommandExt;

fn waiting_launcher(dir: &Directory, listener: &TcpListener, token: &str) -> Running {
    Running(
        Command::new(dir.0.join("launcher.exe"))
            .arg(dir.0.join("absent.exe"))
            .arg(listener.local_addr().unwrap().port().to_string())
            .arg(token)
            .arg("--await-link")
            .env_clear()
            .env("SystemRoot", std::env::var_os("SystemRoot").unwrap())
            .current_dir(&dir.0)
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    )
}

thread_local! {
    // None means no fallback attempted, including when launcher.exe is absent.
    pub(super) static CLEANUP: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

#[test]
fn launch_cleanup_skips_failed_spawn() {
    let dir = Directory::empty().unwrap();
    CLEANUP.set(None);
    let error = Worker::launch(&dir, &dir.0.join("absent.exe"), [0; 32], false).err();
    // ERROR_FILE_NOT_FOUND, with Windows' localized description.
    let missing = std::io::Error::from_raw_os_error(2);
    assert_eq!(error, Some(NativeError::Process(missing.to_string())));
    assert_eq!(CLEANUP.take(), None);
}

#[test]
fn launch_cleanup_runs_after_bad_handshake() {
    let program = lowered("module main; fn main(x:bool)->bool {!x}");
    let linked = compile(&program, &Options::default())
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap();
    // Change only the parent's expected contract. The worker never gets START.
    let mut wrong = linked.contract;
    wrong[0] ^= 1;
    CLEANUP.set(None);
    let error = Worker::launch(&linked.directory, &linked.executable, wrong, false).err();
    assert_eq!(
        error,
        Some(NativeError::Protocol("artifact/runtime handshake"))
    );
    assert_eq!(CLEANUP.take(), Some(true));
}

#[test]
fn launch_late_permission_cannot_reset_the_deadline() {
    let dir = Directory::create().unwrap();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let token = hex(&nonce());
    let mut launcher = waiting_launcher(&dir, &listener, &token);
    let mut cleanup = ProfileCleanup {
        launcher: dir.0.join("launcher.exe"),
        nonce: token,
        completed: true,
    };
    let (send, gate) = std::sync::mpsc::channel();
    send.send(()).unwrap();
    assert_eq!(
        launch::release(gate, Instant::now(), &mut launcher, &mut cleanup),
        Err(NativeError::Protocol("native time limit"))
    );
    assert!(cleanup.completed);
}

#[test]
fn launch_gate_rejects_eof_wrong_byte_and_extra_data_before_connect() {
    let dir = Directory::create().unwrap();
    for bytes in [b"".as_slice(), b"?", b"GG"] {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let mut launcher = waiting_launcher(&dir, &listener, &hex(&nonce()));
        launcher.0.stdin.take().unwrap().write_all(bytes).unwrap();
        let deadline = Instant::now() + TIMEOUT;
        loop {
            if let Some(status) = launcher.0.try_wait().unwrap() {
                assert_eq!(status.code(), Some(127));
                break;
            }
            launcher.wait_for_exit(deadline).unwrap();
        }
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}

#[test]
fn launch_session_sdk_fault_cancels_pending_and_precedes_launcher_error() {
    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let mut sdk = crate::dev_sdk::Sdk::admit(
        "x86_64-pc-windows-msvc",
        Path::new(env!("ANVL_NATIVE_RUST_SYSROOT")),
    )
    .unwrap();
    let mut fixture = Directory::empty().unwrap();
    let library = fixture.write("fixture.lib", b"abc").unwrap();
    let modified = fs::metadata(&library).unwrap().modified().unwrap();
    sdk.pins
        .insert(library.to_str().unwrap().into(), ABC.into());
    let workers = NonZeroUsize::new(2).unwrap();
    let fault = NativeError::Protocol("injected launcher error");

    // With good pins the deferred launch error reaches the caller.
    let hit = prepare_link_hit(&sdk, workers, true, |_, _| {
        Err::<launch::Pending, _>(fault.clone())
    })
    .unwrap();
    assert_eq!(hit.pending.err(), Some(fault.clone()));
    let good_dir = hit.directory.0.clone();
    drop(hit.directory);
    assert!(!good_dir.try_exists().unwrap());

    fs::write(&library, b"abd").unwrap();
    OpenOptions::new()
        .write(true)
        .open(&library)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(modified))
        .unwrap();
    assert_eq!(
        fs::metadata(&library).unwrap().modified().unwrap(),
        modified
    );
    let mismatch = NativeError::Sdk(format!(
        "native SDK SHA-256 mismatch: {}",
        library.display()
    ));
    for start in [true, false] {
        let mut staged = None;
        let result = prepare_link_hit(&sdk, workers, true, |dir, exe| {
            assert!(!exe.try_exists().unwrap());
            let pending = if start {
                // Start the actual gated task, but never send release permission.
                Ok(launch::Pending::start(dir, exe, [0; 32]).unwrap())
            } else {
                Err(fault.clone())
            };
            staged = Some(dir.0.clone());
            pending
        });
        assert_eq!(result.err(), Some(mismatch.clone()));
        let dir = staged.expect("SDK fault did not exercise pending cancellation");
        assert!(!dir.try_exists().unwrap(), "staging left behind: {dir:?}");
    }
}

#[test]
fn launch_link_error_precedes_bad_input_and_never_releases() {
    let program = lowered("module main; fn main(x:bool)->bool {x}");
    let mut artifact = compile(&program, &Options::default()).unwrap();
    artifact.object.clear();
    let invalid = MachineInput::new([], [], [], anvl_runtime::MachineLimits::generous()).unwrap();
    let result = artifact.link_and_execute_ordinary(NonZeroUsize::MIN, &invalid, |_| {
        panic!("failed link reported success")
    });
    assert!(matches!(result, Err(NativeError::Link(_))));
    let result = artifact.link_and_execute_verified(NonZeroUsize::MIN, &invalid, |_| {
        panic!("failed link reported success")
    });
    assert!(matches!(result, Err(NativeError::Link(_))));
}

#[test]
fn launch_verified_rejects_bad_input_before_releasing_a_mismatched_worker() {
    use anvl_runtime::{MachineLimits, RuntimeValue};
    let program = lowered("module main; fn main(x:bool)->bool {!x}");
    let mut artifact = compile(&program, &Options::default()).unwrap();
    // The linked object retains the original contract. Only the parent disagrees.
    artifact.contract[0] ^= 1;
    for (valid, reason) in [
        (false, "entry argument count"),
        (true, "artifact/runtime handshake"),
    ] {
        let args = valid.then_some(RuntimeValue::Bool(false));
        let input = MachineInput::new(args, [], [], MachineLimits::generous())
            .unwrap()
            .with_sufficient_resources();
        let mut dir = None;
        let result = artifact.link_and_execute_verified(NonZeroUsize::MIN, &input, |linked| {
            dir = Some(linked.directory.0.clone());
        });
        assert_eq!(result.err(), Some(NativeError::Protocol(reason)));
        assert!(!dir.unwrap().try_exists().unwrap());
    }
}

#[test]
fn launch_validates_input_and_reaps_before_staging_cleanup() {
    use anvl_runtime::{MachineLimits, RuntimeValue};
    let program = lowered("module main; fn main(x:bool)->bool {!x}");
    let artifact = compile(&program, &Options::default()).unwrap();
    for valid in [false, true] {
        let args = valid.then_some(RuntimeValue::Bool(false));
        let input = MachineInput::new(args, [], [], MachineLimits::generous())
            .unwrap()
            .with_sufficient_resources();
        let mut dir = None;
        let result = artifact.link_and_execute_ordinary(NonZeroUsize::MIN, &input, |linked| {
            dir = Some(linked.directory.0.clone());
        });
        assert!(!dir.unwrap().try_exists().unwrap());
        if valid {
            let (execution, overlap) = result.unwrap();
            assert_eq!(
                execution.observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Bool(true)))
            );
            assert!(overlap <= execution.wall_time);
        } else {
            assert_eq!(
                result.err(),
                Some(NativeError::Protocol("entry argument count"))
            );
        }
    }
}

#[test]
fn launch_session_rejects_corrupt_retained_worker_before_image_release() {
    use anvl_runtime::{MachineLimits, RuntimeValue};
    let program = lowered("module main; fn main(x:bool)->bool {!x}");
    let options = Options {
        optimization: Optimization::None,
        verifier: true,
        ..Options::default()
    };
    let run = |arg, prior| {
        let input = MachineInput::new([RuntimeValue::Bool(arg)], [], [], MachineLimits::generous())
            .unwrap()
            .with_sufficient_resources();
        let stages = std::cell::RefCell::new(Vec::new());
        let result = compile(&program, &options).unwrap().run_session(
            options.workers,
            &input,
            prior,
            false,
            |stage, _| stages.borrow_mut().push(stage.to_owned()),
        );
        let stages = stages.into_inner();
        let reported = |name: &str| stages.iter().any(|stage| stage == name);
        assert!(reported("native link"), "{stages:?}");
        for stage in ["native worker image", "native child", "native kernel"] {
            assert_eq!(reported(stage), result.is_ok(), "{stage}: {stages:?}");
        }
        result
    };
    let returned = |execution: Execution, expected| {
        assert_eq!(
            execution.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(expected)))
        );
    };
    let (first, saved) = run(false, None).unwrap();
    returned(first, true);
    // A valid link hit must use the new input, not the previous answer.
    let (hit, mut saved) = run(true, Some(saved)).unwrap();
    assert!(saved.reused);
    returned(hit, false);

    // Keep the original pin and all link inputs intact.
    saved.worker.as_mut().unwrap()[0] ^= 1;
    assert_eq!(
        run(false, Some(saved)).err(),
        Some(NativeError::Invalid("session link mismatch"))
    );
    let (recovered, saved) = run(false, None).unwrap();
    assert!(!saved.reused);
    returned(recovered, true);
}

#[test]
fn launch_session_stages_link_inputs_only_on_miss_or_verification() {
    use anvl_runtime::{MachineLimits, RuntimeValue};
    let program = lowered("module main; fn main(x:bool)->bool {!x}");
    let options = Options {
        optimization: Optimization::None,
        verifier: true,
        ..Options::default()
    };
    let compile_dev = || compile(&program, &options).unwrap();
    let input = |arg| {
        MachineInput::new([RuntimeValue::Bool(arg)], [], [], MachineLimits::generous())
            .unwrap()
            .with_sufficient_resources()
    };
    let mut prior = None;
    let mut dirs = std::collections::HashSet::new();
    for (verify, hit, arg, answer) in [
        (false, false, false, true),
        (false, true, true, false),
        (true, false, true, false),
    ] {
        let check_objects = |dir: &Path| {
            for name in ["module.o", "runtime.o"] {
                let path = dir.join(name);
                if hit {
                    assert!(!path.try_exists().unwrap(), "hit staged {name}");
                } else {
                    assert!(fs::metadata(path).unwrap().len() > 0, "empty {name}");
                }
            }
        };
        let (mut linked, mut saved, dir, _) = compile_dev()
            .link_session(
                options.workers,
                prior,
                verify,
                |_, _| {},
                |dir, exe, _, reused| {
                    assert_eq!(reused, hit);
                    assert!(!exe.try_exists().unwrap());
                    if hit {
                        check_objects(&dir.0);
                    }
                    dir.0.clone()
                },
            )
            .unwrap();
        assert!(dirs.insert(dir.clone()), "reused staging directory");
        assert_eq!(saved.reused, hit);
        check_objects(&dir);
        // On a hit only prepare_run may publish the pinned image. A verified
        // repeat must already have a fresh linker output to compare against it.
        assert_eq!(linked.executable.try_exists().unwrap(), !hit);
        if verify {
            assert!(saved.run_pin.is_some() && saved.worker.is_some());
        }
        saved.prepare_run(&mut linked).unwrap();
        let execution = linked.execute_ordinary(&input(arg)).unwrap();
        assert_eq!(
            execution.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(answer)))
        );
        check_objects(&dir);
        drop(linked);
        assert!(!dir.try_exists().unwrap());
        prior = Some(saved);
    }
    // The verified generation remains usable by the full session entry point.
    let (execution, saved) = compile_dev()
        .run_session(options.workers, &input(false), prior, false, |_, _| {})
        .unwrap();
    assert!(saved.reused);
    assert_eq!(
        execution.observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}

// Rendezvous after selecting both paths, before either launcher edits the ACLs.
// A timeout or disconnect fails the test instead of stranding the other run.
type Ready = std::sync::mpsc::Sender<(PathBuf, std::sync::mpsc::Sender<()>)>;
thread_local! {
    static READY: std::cell::Cell<Option<Ready>> = const { std::cell::Cell::new(None) };
}

pub(super) fn before_launch(directory: &Directory) {
    if let Some(ready) = READY.take() {
        let (start, wait) = std::sync::mpsc::channel();
        ready.send((directory.0.clone(), start)).unwrap();
        wait.recv_timeout(TIMEOUT).unwrap();
    }
}

#[test]
fn launch_concurrent_linked_runs_isolate_acl_targets_and_recover() {
    use anvl_runtime::{
        AllocationOperation, AllocationResponse, AllocationTranscriptEntry, InvalidInput,
        MachineLimits, RuntimeValue,
    };

    let program = lowered("module main; fn main(x:bool)->bool {!x}");
    let linked = compile(&program, &Options::default())
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap();
    let original = linked.directory.0.clone();
    for extra in [false, true, false] {
        let run = |arg, ready| {
            // An unused script fails after worker execution, exercising rollback.
            let event = extra.then(|| {
                AllocationTranscriptEntry::new(
                    0,
                    AllocationOperation::TextClone,
                    1,
                    AllocationResponse::Failure,
                )
            });
            let input = MachineInput::new(
                [RuntimeValue::Bool(arg)],
                event,
                [],
                MachineLimits::generous(),
            )
            .unwrap();
            READY.set(Some(ready));
            let result = if arg {
                linked.execute_ordinary(&input)
            } else {
                linked.execute(&input)
            };
            if extra {
                assert_eq!(
                    result.err(),
                    Some(NativeError::InvalidInput(
                        InvalidInput::ExtraAllocatorResponse
                    ))
                );
            } else {
                assert_eq!(
                    result.unwrap().observation.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Bool(!arg)))
                );
            }
        };
        let paths = thread::scope(|scope| {
            let (first, ready) = std::sync::mpsc::channel();
            let second = first.clone();
            let run = &run;
            scope.spawn(move || run(false, first));
            scope.spawn(move || run(true, second));
            let (a, start_a) = ready.recv_timeout(TIMEOUT).unwrap();
            let (b, start_b) = ready.recv_timeout(TIMEOUT).unwrap();
            start_a.send(()).unwrap();
            start_b.send(()).unwrap();
            [a, b]
        });
        assert_ne!(
            paths[0], paths[1],
            "concurrent launchers shared an ACL target"
        );
        assert!(paths.contains(&original));
        for path in paths {
            assert_eq!(path.try_exists().unwrap(), path == original, "{path:?}");
        }
    }
    drop(linked);
    assert!(!original.try_exists().unwrap());
}
