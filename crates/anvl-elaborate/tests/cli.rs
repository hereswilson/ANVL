use std::{path::PathBuf, process::Command};

fn example() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("examples/quickstart.anvl")
}

#[test]
fn check_and_run_cross_the_complete_pre_backend_pipeline() {
    let checked = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .args(["check", example().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    assert_eq!(
        String::from_utf8(checked.stdout).unwrap(),
        "checked: main\n"
    );

    let run = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .args(["run", example().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8(run.stdout).unwrap(), "42\n");
}
