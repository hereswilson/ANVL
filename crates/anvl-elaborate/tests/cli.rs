use std::{path::PathBuf, process::Command};

const BUDGET: [&str; 2] = ["--admission-budget", "100000,10000,128"];

#[cfg(not(anvl_native_sdk))]
#[test]
fn native_requests_report_the_unavailable_build_sdk_without_falling_back() {
    for (flag, failure) in [
        ("--native", "native execution failed: Sdk"),
        ("--compare-native", "native comparison failed: link: Sdk"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(example())
            .args(BUDGET)
            .arg(flag)
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert!(output.stdout.is_empty());
        assert!(stderr.contains(failure), "{stderr}");
        assert!(stderr.contains("native SDK unavailable for "), "{stderr}");
        #[cfg(all(windows, target_env = "gnu"))]
        assert!(stderr.contains("windows-gnu"), "{stderr}");
    }
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so the native CLI path cannot run"
)]
fn native_cli_is_opt_in_and_comparison_runs_both_modes() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/quickstart.anvl");
    for mode in ["none", "speed"] {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .env("ANVL_PROFILE_COMPILE", "1")
            .arg("run")
            .arg(&source)
            .args(BUDGET)
            .args(["--native", "--native-opt", mode])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, b"42\n");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains("compile stage: clean native build:"));
        assert!(stderr.contains("compile stage: native child:"));
    }
    let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("run")
        .arg(&source)
        .args(BUDGET)
        .args(["--compare-native", "--compare-lowered"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"42\n");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("native: matched"));
    assert!(stderr.contains("lowered: matched"));
}

#[test]
fn compile_stage_profile_preserves_check_output() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/basics/08_nested_struct.anvl");
    let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .env("ANVL_PROFILE_COMPILE", "1")
        .arg("check")
        .arg(source)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"checked: main\n");
    let stderr = String::from_utf8(output.stderr).unwrap();
    for stage in [
        "parse",
        "resolve",
        "type check",
        "semantic graph",
        "elaboration",
        "SSA",
        "metadata",
        "admission",
    ] {
        assert!(
            stderr.contains(&format!("compile stage: {stage}: ")),
            "{stderr}"
        );
    }
}

#[test]
fn cli_nested_records_fit_the_default_process_stack() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/basics/08_nested_struct.anvl");
    for (command, expected) in [("check", "checked: main\n"), ("run", "5\n")] {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg(command)
            .arg(&source)
            .args(BUDGET)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{command}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    }
}

#[test]
fn cli_reports_readable_source_errors_with_locations() {
    use std::io::Write;
    for (name, source, code, position, message) in [
        (
            "type",
            "module main;\nfn main() -> u32 !{panic} {\n    true + 1_u32\n}\n",
            "T3001",
            ":3:5:",
            "Actual type does not equal expected type.",
        ),
        (
            "parse",
            "module main;\nfn main() -> u32 !{} {\n    let = 1_u32;\n    0_u32\n}\n",
            "P1101",
            ":3:9:",
            "Expected",
        ),
        (
            "missing-pattern",
            "module main;\nenum Maybe<T> { Some(T), None, }\nfn f(take value: Maybe<bool>) -> bool {\n    match value { Maybe::Some(true) => true, Maybe::None => false, }\n}\n",
            "T3020",
            ":4:5:",
            "Missing case: Maybe::Some(false)",
        ),
    ] {
        let path = std::env::temp_dir().join(format!(
            "anvl-cli-readable-{name}-{}.anvl",
            std::process::id()
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(source.as_bytes()).unwrap();
        drop(file);
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("check")
            .arg(&path)
            .args(BUDGET)
            .output()
            .unwrap();
        std::fs::remove_file(&path).unwrap();
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "{name}");
        assert!(output.stdout.is_empty(), "{name}");
        assert!(error.contains(path.to_str().unwrap()), "{error}");
        assert!(error.contains(position), "{error}");
        assert!(error.contains(code), "{error}");
        assert!(error.contains(message), "{error}");
        for internal in [
            "TypeDiagnostic {",
            "ParseDiagnostic {",
            "sha256:",
            "Unsupported(",
        ] {
            assert!(!error.contains(internal), "{error}");
        }
    }
}

#[test]
fn cli_compilation_input_and_output_share_one_budget() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/telemetry-validation/validator.anvl");
    let invoke = |command: &str, nodes: usize| {
        let mut process = Command::new(env!("CARGO_BIN_EXE_anvl"));
        process
            .arg(command)
            .arg(&source)
            .args(["--admission-budget", &format!("{nodes},10000,128")]);
        if command == "run" {
            process.args(["42", "10", "100", "true", "true"]);
        }
        process.output().unwrap()
    };
    let (mut low, mut high) = (1, 100_000);
    assert!(invoke("run", high).status.success());
    while low < high {
        let mid = low + (high - low) / 2;
        let result = invoke("run", mid);
        if result.status.success() {
            high = mid;
        } else {
            assert!(result.stdout.is_empty());
            assert!(String::from_utf8_lossy(&result.stderr).contains("Limit(Nodes)"));
            low = mid + 1;
        }
    }
    assert!(low > 1);
    assert_eq!(invoke("run", low).stdout, b"0\n");
    let failure = invoke("run", low - 1);
    assert!(!failure.status.success());
    assert!(failure.stdout.is_empty());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("Limit(Nodes)"));
    assert!(String::from_utf8_lossy(&failure.stderr).contains("post-execution output"));
    assert!(String::from_utf8_lossy(&failure.stderr).contains("reference post-execution"));
    let mut saw_ssa_output_limit = false;
    for nodes in (1..low).rev() {
        let output = invoke("run", nodes);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        if error.contains("SSA post-execution") {
            saw_ssa_output_limit = true;
            break;
        }
        if !error.contains("post-execution") {
            break;
        }
    }
    assert!(
        saw_ssa_output_limit,
        "both engine output checks must consume shared fuel"
    );
    // Compilation alone fits; completed execution is not relabeled as an input failure.
    assert!(invoke("check", low - 1).status.success());
    eprintln!(
        "CLI validator combined node minimum: {low}; one less rejects post-execution typing without printed result"
    );
}

fn example() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("examples/quickstart.anvl")
}

#[test]
fn check_and_run_cross_the_complete_pre_backend_pipeline() {
    let checked = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .args(["check", example().to_str().unwrap()])
        .args(BUDGET)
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
        .args(BUDGET)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8(run.stdout).unwrap(), "42\n");
}

#[test]
fn run_accepts_explicit_scalar_entry_arguments_without_a_custom_demo_runner() {
    let validator = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/telemetry-validation/validator.anvl");
    for (arguments, expected) in [
        (["42", "10", "100", "true", "true"], "0\n"),
        (["42", "10", "100", "false", "true"], "1\n"),
        (["42", "100", "10", "false", "false"], "2\n"),
        (["0", "10", "100", "true", "true"], "3\n"),
        (["255", "10", "100", "true", "true"], "4\n"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(&validator)
            .args(BUDGET)
            .args(arguments)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    }
    let arity = "argument admission failed: arguments must match read-only scalar entry parameters";
    let boolean = "argument admission failed: expected true or false";
    for (command, arguments, reason) in [
        ("run", vec![], arity),
        ("run", vec!["42"], arity),
        (
            "run",
            vec!["256", "10", "100", "true", "true"],
            "argument admission failed: TypeMismatch",
        ),
        (
            "run",
            vec!["-1", "10", "100", "true", "true"],
            "argument admission failed: expected a decimal integer",
        ),
        ("run", vec!["42", "10", "100", "1", "true"], boolean),
        ("run", vec!["42", "10", "100", "True", "true"], boolean),
        (
            "run",
            vec!["42", "10", "100", "true", "true", "extra"],
            arity,
        ),
        ("run", vec!["42"; 129], "usage: anvl check"),
        ("check", vec!["42"], "usage: anvl check"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg(command)
            .arg(&validator)
            .args(BUDGET)
            .args(&arguments)
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(
            output.status.code(),
            Some(1),
            "{command} {arguments:?}: {stderr}"
        );
        assert!(
            stderr
                .lines()
                .any(|line| line.starts_with(&format!("anvl: {reason}"))),
            "{command} {arguments:?}: {stderr}"
        );
        assert!(
            output.stdout.is_empty(),
            "invalid arguments must not produce a result"
        );
    }
}

#[test]
fn scalar_cli_does_not_hide_inout_updates() {
    use std::io::Write;
    let path = std::env::temp_dir().join(format!("anvl-cli-inout-{}.anvl", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    file.write_all(b"module main; fn main(inout x: u8) -> u8 !{} { x = 5_u8; x }")
        .unwrap();
    drop(file);
    let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("run")
        .arg(&path)
        .args(BUDGET)
        .arg("42")
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("read-only"));
}

#[test]
fn cli_requires_positive_admission_overrides_and_preserves_limit_errors() {
    for command in ["check", "run"] {
        for invalid in [
            Some("0,1,1"),
            Some("1,0,1"),
            Some("1,1,0"),
            Some("1,2"),
            Some("1,2,3,4"),
            Some("-1,2,3"),
            Some("no,2,3"),
        ] {
            let mut process = Command::new(env!("CARGO_BIN_EXE_anvl"));
            process.arg(command).arg(example());
            if let Some(value) = invalid {
                process.args(["--admission-budget", value]);
            }
            let output = process.output().unwrap();
            assert!(!output.status.success(), "{command}: {invalid:?}");
            assert!(output.stdout.is_empty());
            assert!(String::from_utf8_lossy(&output.stderr).contains("admission-budget"));
        }
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg(command)
            .arg(example())
            .args(["--admission-budget", "1,1,1"])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("Limit"), "{error}");
        assert!(!error.contains("TypeMismatch"), "{error}");
    }
}

#[test]
fn cli_defaults_run_without_flags_and_machine_limits_are_configurable() {
    for command in ["check", "run"] {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg(command)
            .arg(example())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            output.stdout,
            if command == "check" {
                &b"checked: main\n"[..]
            } else {
                &b"42\n"[..]
            }
        );
    }
    for flag in [
        "--transitions",
        "--frames",
        "--continuations",
        "--locals",
        "--heap-objects",
        "--value-bytes",
        "--value-elements",
        "--value-depth",
        "--trace-events",
        "--allocator-requests",
        "--host-requests",
        "--report-frames",
    ] {
        for value in ["0", "-1", "no", "18446744073709551616"] {
            let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
                .arg("run")
                .arg(example())
                .args([flag, value])
                .output()
                .unwrap();
            assert!(!output.status.success(), "{flag} {value}");
            assert!(output.stdout.is_empty());
            assert!(String::from_utf8_lossy(&output.stderr).contains(flag));
        }
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(example())
            .args([flag, "1000000"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{flag}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, b"42\n");
    }
    let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("run")
        .arg(example())
        .args(["--transitions", "1"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("hit Transitions"));
}

#[test]
fn cli_limit_stops_identify_engines_limits_and_raise_flags() {
    let array =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/basics/03_array_max.anvl");
    for (flag, limit) in [
        ("--transitions", "Transitions"),
        ("--value-elements", "ValueElements"),
        ("--value-bytes", "ValueBytes"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(&array)
            .args([flag, "1"])
            .output()
            .unwrap();
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(
            error.contains(&format!("reference engine hit {limit}")),
            "{error}"
        );
        assert!(
            error.contains(&format!("checked SSA engine hit {limit}")),
            "{error}"
        );
        assert!(error.contains(&format!("raise {flag}")), "{error}");
        assert!(!error.contains("execution disagree"), "{error}");
        let raised = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(&array)
            .args([flag, "1000000"])
            .output()
            .unwrap();
        assert!(
            raised.status.success(),
            "{}",
            String::from_utf8_lossy(&raised.stderr)
        );
        assert_eq!(raised.stdout, b"9\n");
    }
    let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("run")
        .arg(&array)
        .args(["--admission-budget", "1,1,1"])
        .output()
        .unwrap();
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success() && output.stdout.is_empty());
    assert!(error.contains("admission"), "{error}");
    assert!(error.contains("Limit("), "{error}");
    assert!(error.contains("raise --admission-budget"), "{error}");
}

#[test]
fn checking_a_panicking_program_does_not_execute_it() {
    use std::io::Write;
    let path =
        std::env::temp_dir().join(format!("anvl-cli-output-panic-{}.anvl", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    file.write_all(b"module main; fn main() -> u8 !{panic} { 1_u8 / 0_u8 }")
        .unwrap();
    drop(file);
    for command in ["check", "run"] {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg(command)
            .arg(&path)
            .args(BUDGET)
            .output()
            .unwrap();
        if command == "check" {
            assert!(output.status.success());
            assert_eq!(output.stdout, b"checked: main\n");
        } else {
            assert!(!output.status.success());
            assert!(output.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("program panicked: DivideByZero")
            );
        }
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn float_bodies_run_through_the_cli() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/basics/conversions/25_float_width.anvl");
    let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("run")
        .arg(source)
        .args(BUDGET)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "1023\n");
}
