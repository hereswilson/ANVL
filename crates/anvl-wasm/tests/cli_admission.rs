use std::{fs, process::Command};

#[test]
fn accepted_repeat_source_cannot_escape_through_a_cli_backend_route() {
    let source = std::env::temp_dir().join(format!("anvl-wasm-repeat-{}.anvl", std::process::id()));
    let output_dir = source.with_extension("output");
    assert!(!output_dir.exists());
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&source)
        .unwrap();
    file.write_all(b"module main; fn main() -> u8 !{} { let bytes = [7_u8; 3]; 0_u8 }")
        .unwrap();
    drop(file);
    for command in ["build", "component", "observe"] {
        let mut process = Command::new(env!("CARGO_BIN_EXE_anvl-wasm"));
        process.arg(command).arg(&source);
        if command == "observe" {
            process.arg("0");
        } else {
            process.arg(&output_dir);
        }
        let result = process
            .args(["--admission-budget", "100000,10000,128"])
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(!output_dir.exists());
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(error.contains("unsupported"), "{command}: {error}");
        assert!(
            !error.contains("source rejected"),
            "must reach backend: {error}"
        );
    }
    fs::remove_file(source).unwrap();
}

#[test]
fn source_commands_require_admission_before_output_or_execution() {
    let source =
        std::env::temp_dir().join(format!("anvl-wasm-admission-{}.anvl", std::process::id()));
    let output_dir = source.with_extension("output");
    assert!(!output_dir.exists());
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&source)
        .unwrap();
    file.write_all(b"module main; fn main() -> u8 !{} { 42_u8 }")
        .unwrap();
    drop(file);
    for command in ["build", "component", "observe"] {
        for budget in [None, Some("0,1,1"), Some("1,1,1")] {
            let mut process = Command::new(env!("CARGO_BIN_EXE_anvl-wasm"));
            process.arg(command).arg(&source);
            if command == "observe" {
                process.arg("42");
            } else {
                process.arg(&output_dir);
            }
            if let Some(value) = budget {
                process.args(["--admission-budget", value]);
            }
            let result = process.output().unwrap();
            assert!(!result.status.success());
            assert!(result.stdout.is_empty());
            assert!(!output_dir.exists());
            let error = String::from_utf8_lossy(&result.stderr);
            assert!(
                error.contains(if budget == Some("1,1,1") {
                    "Limit"
                } else {
                    "admission-budget"
                }),
                "{error}"
            );
        }
    }
    let result = Command::new(env!("CARGO_BIN_EXE_anvl-wasm"))
        .arg("observe")
        .arg(&source)
        .args(["42", "--admission-budget", "100000,10000,128"])
        .output()
        .unwrap();
    let mut low = 1usize;
    let mut high = 100000usize;
    while low < high {
        let middle = low + (high - low) / 2;
        let probe = Command::new(env!("CARGO_BIN_EXE_anvl-wasm"))
            .arg("observe")
            .arg(&source)
            .args(["42", "--admission-budget", &format!("{middle},10000,128")])
            .output()
            .unwrap();
        if probe.status.success() {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    let late = Command::new(env!("CARGO_BIN_EXE_anvl-wasm"))
        .arg("observe")
        .arg(&source)
        .args([
            "42",
            "--admission-budget",
            &format!("{},10000,128", low - 1),
        ])
        .output()
        .unwrap();
    fs::remove_file(source).unwrap();
    assert!(!late.status.success() && late.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&late.stderr).contains("post-execution"),
        "{}",
        String::from_utf8_lossy(&late.stderr)
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"complete observation agrees\n");
}
