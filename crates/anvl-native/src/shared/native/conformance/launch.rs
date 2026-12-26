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
fn launch_link_error_precedes_bad_input_and_never_releases() {
    let program = lowered("module main; fn main(x:bool)->bool {x}");
    let mut artifact = compile(&program, &Options::default()).unwrap();
    artifact.object.clear();
    let invalid = MachineInput::new([], [], [], anvl_runtime::MachineLimits::generous()).unwrap();
    let result = artifact.link_and_execute_ordinary(NonZeroUsize::MIN, &invalid, |_| {
        panic!("failed link reported success")
    });
    assert!(matches!(result, Err(NativeError::Link(_))));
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
