use std::{path::PathBuf, process::Command};

#[cfg(all(
    target_arch = "x86_64",
    target_pointer_width = "64",
    any(
        all(windows, target_env = "msvc"),
        all(target_os = "linux", target_env = "gnu")
    )
))]
#[path = "cli/build_modes.rs"]
mod build_modes;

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
fn very_long_and_very_deep_programs_get_an_answer() {
    let sum = format!(
        "const A: u32 = {};\nfn main() -> u32 !{{}} {{ A }}",
        ["1"; 8_000].join(" + ")
    );
    let both = format!(
        "const A: bool = {};\nfn main() -> bool !{{}} {{ A }}",
        ["true"; 8_000].join(" && ")
    );
    let turned = format!(
        "const A: bool = {}true;\nfn main() -> bool !{{}} {{ A }}",
        "!".repeat(30_001)
    );
    let calls = |count: usize| {
        format!(
            "fn main() -> u8 !{{panic}} {{ {}1{} }}",
            "u8(".repeat(count),
            ")".repeat(count)
        )
    };
    let too_deep = "The code nests too deeply for the compiler here.";
    let mut programs = vec![(sum, "8000"), (both, "true"), (turned, "false")];
    programs.push((calls(12), "1"));
    programs.push((calls(250), too_deep));
    // From 256 on, the parser stops.
    programs.extend(
        (256..264)
            .chain([1_000])
            .map(|n| (calls(n), "Did not expect `u8` here.")),
    );
    let path = std::env::temp_dir().join(format!("anvl-long-{}.anvl", std::process::id()));
    for (source, expected) in programs {
        std::fs::write(&path, &source).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(&path)
            .output()
            .unwrap();
        let answer = String::from_utf8_lossy(if output.status.success() {
            &output.stdout
        } else {
            &output.stderr
        });
        assert!(
            matches!(output.status.code(), Some(0 | 1)) && answer.contains(expected),
            "{:?} for `{}...`: {answer}",
            output.status,
            &source[..60]
        );
    }
    std::fs::remove_file(path).unwrap();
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
            "Expected `u32`, found `bool`.",
        ),
        (
            "parse",
            "module main;\nfn main() -> u32 !{} {\n    let = 1_u32;\n    0_u32\n}\n",
            "P1101",
            ":3:9:",
            "Expected",
        ),
        (
            "import",
            "module main;\n// use a comment, not an import\n  use digits::is_digit;\nfn main(b: u8) -> bool !{} { is_digit(b) }\n",
            "CLI0001",
            ":3:3:",
            "Module `digits` was not supplied. Add --module digits=FILE to check or run.",
        ),
        (
            "pub-use",
            "module main;\npub /* use */ use digits::is_digit;\nfn main() -> bool { true }\n",
            "CLI0001",
            ":2:15:",
            "Module `digits` was not supplied.",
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
            "LimitExceeded(",
        ] {
            assert!(!error.contains(internal), "{error}");
        }
    }
}

/// The compiler cannot build `pick` yet. When it can, use another such function.
const UNREACHED: &str = "module main;
fn pick(second: bool) -> u8 {
    let words = [\"a\", \"b\"];
    if second { 2_u8 } else { 1_u8 }
}
fn spare<T>(take value: T) -> T { take value }
fn main() -> usize !{alloc, panic} {
    var v: Vec<u8> = vec_new();
    vec_push(inout v, 3_u8);
    identity(vec_len(v))
}
fn identity<T>(take value: T) -> T { take value }
";

#[test]
fn check_covers_functions_that_main_does_not_reach() {
    let path = std::env::temp_dir().join(format!("anvl-cli-unreached-{}.anvl", std::process::id()));
    std::fs::write(&path, UNREACHED).unwrap();
    let anvl = |command: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg(command)
            .arg(&path)
            .arg("--std")
            .output()
            .unwrap();
        (
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    };
    let (output, error) = anvl("check");
    assert_eq!(output, "");
    let place = format!("{}:3:17: CLI0001: ", path.display());
    assert!(error.contains(&place), "{error}");
    assert!(error.contains("Keep text and boxes in a Vec"), "{error}");

    // `run` builds what `main` needs. It reports the program's own generic
    // functions, and those of the library that the program uses.
    let (output, error) = anvl("run");
    assert_eq!(output, "1\n", "{error}");
    let copies = error
        .lines()
        .map(|line| line.strip_prefix("generic copies: ").expect(line))
        .collect::<Vec<_>>();
    assert!(copies.contains(&"spare: 0"), "{error}");
    assert!(copies.contains(&"identity: 1"), "{error}");
    assert!(copies.contains(&"vec_push: 1"), "{error}");
    assert!(
        copies.iter().all(|line| !line.starts_with("map_")),
        "{error}"
    );

    std::fs::write(&path, UNREACHED.replace("[\"a\", \"b\"]", "[1_u8, 2_u8]")).unwrap();
    let (output, error) = anvl("check");
    assert_eq!(output, "checked: main\n", "{error}");
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn cli_compilation_input_and_output_share_one_budget() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/telemetry-validation/validator.anvl");
    let invoke = |command: &str, nodes: usize, compare: bool| {
        let mut process = Command::new(env!("CARGO_BIN_EXE_anvl"));
        process
            .arg(command)
            .arg(&source)
            .args(["--admission-budget", &format!("{nodes},10000,128")]);
        if compare {
            process.arg("--compare-ssa");
        }
        if command == "run" {
            process.args(["42", "10", "100", "true", "true"]);
        }
        process.output().unwrap()
    };
    let (mut low, mut high) = (1, 100_000);
    let compared = |nodes| invoke("run", nodes, true);
    assert!(compared(high).status.success());
    while low < high {
        let mid = low + (high - low) / 2;
        let result = compared(mid);
        if result.status.success() {
            high = mid;
        } else {
            assert!(result.stdout.is_empty());
            assert!(String::from_utf8_lossy(&result.stderr).contains("Limit(Nodes)"));
            low = mid + 1;
        }
    }
    assert!(low > 1);
    assert_eq!(compared(low).stdout, b"0\n");
    let failure = compared(low - 1);
    assert!(!failure.status.success());
    assert!(failure.stdout.is_empty());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("Limit(Nodes)"));
    assert!(String::from_utf8_lossy(&failure.stderr).contains("post-execution output"));
    assert!(String::from_utf8_lossy(&failure.stderr).contains("reference post-execution"));
    let mut saw_ssa_output_limit = false;
    for nodes in (1..low).rev() {
        let output = compared(nodes);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        if error.contains("SSA post-execution") {
            // With the same budget, the single reference output also fails validation.
            let plain = invoke("run", nodes, false);
            assert!(!plain.status.success() && plain.stdout.is_empty());
            let error = String::from_utf8_lossy(&plain.stderr);
            assert!(error.contains("reference post-execution"), "{error}");
            assert!(error.contains("Limit(Nodes)"), "{error}");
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
    assert!(invoke("check", low - 1, false).status.success());
    // One output validation fits where two don't. It still consumes fuel.
    let plain = invoke("run", low - 1, false);
    assert!(plain.status.success());
    assert_eq!(plain.stdout, b"0\n");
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
fn comparison_requires_interpreted_run_and_reports_complete_agreement() {
    let invoke = |command: &str, source: PathBuf, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_anvl"))
            .env_remove("ANVL_PROFILE_COMPILE")
            .arg(command)
            .arg(source)
            .args(args)
            .output()
            .unwrap()
    };
    let plain = invoke("run", example(), &[]);
    assert!(plain.status.success() && plain.stderr.is_empty());
    assert_eq!(plain.stdout, b"42\n");
    let checked = invoke("run", example(), &["--compare-ssa"]);
    assert!(checked.status.success());
    assert_eq!(checked.stdout, b"42\n");
    assert_eq!(checked.stderr, b"ssa: matched\n");
    let panic = invoke(
        "run",
        example()
            .with_file_name("basics")
            .join("05_overflow_panics.anvl"),
        &["--compare-ssa"],
    );
    assert_eq!(panic.status.code(), Some(1));
    assert!(panic.stdout.is_empty());
    assert_eq!(
        panic.stderr,
        b"ssa: matched\nanvl: program panicked: Overflow\n"
    );
    for (command, args) in [
        ("run", &["--native", "--compare-ssa"][..]),
        ("run", &["--compare-ssa", "--native"]),
        ("check", &["--compare-ssa"]),
        ("serve", &["--compare-ssa"]),
    ] {
        let bad = invoke(command, example(), args);
        assert_eq!(bad.status.code(), Some(1));
        assert!(bad.stdout.is_empty());
        assert!(String::from_utf8_lossy(&bad.stderr).contains("requires interpreted run"));
    }
    let literal = invoke("run", example(), &["--", "--compare-ssa"]);
    assert_eq!(literal.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&literal.stderr).contains("argument admission failed"));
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
fn run_distinguishes_unsupported_float_parameters_from_malformed_integers() {
    use std::io::Write;
    let run = |ty: &str, argument: &str| {
        let path =
            std::env::temp_dir().join(format!("anvl-cli-scalar-{}.anvl", std::process::id()));
        let source = format!("module main; fn main(x: {ty}) -> {ty} {{ x }}");
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .env_remove("ANVL_PROFILE_COMPILE")
            .arg("run")
            .arg(&path)
            .args(BUDGET)
            .args(["--", argument])
            .output()
            .unwrap();
        std::fs::remove_file(path).unwrap();
        output
    };

    let integer = run("u8", "22");
    assert!(integer.status.success(), "{integer:?}");
    assert_eq!(integer.stdout, b"22\n");

    let reject = |ty: &str, argument: &str, reason: &str| {
        let output = run(ty, argument);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            format!("anvl: argument admission failed: {reason}\n")
        );
    };
    reject("u8", "22.5", "expected a decimal integer");
    for ty in ["f64", "f32"] {
        let reason = format!("command-line input is unsupported for {ty} parameters");
        reject(ty, "22.5", &reason);
        reject(ty, "22", &reason);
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
        let checked = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("check")
            .arg(example())
            .args([flag, "1"])
            .output()
            .unwrap();
        assert_eq!(checked.status.code(), Some(1), "{flag}: {checked:?}");
        assert!(checked.stdout.is_empty());
        assert_eq!(
            String::from_utf8(checked.stderr).unwrap(),
            format!(
                "anvl: {flag} does not apply to check because it executes no code. Use --admission-budget for program admission.\n"
            )
        );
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
fn direct_native_rejects_interpreter_limits_in_either_order() {
    for flag in [
        "--transitions",
        "--frames",
        "--continuations",
        "--locals",
        "--report-frames",
    ] {
        for args in [
            &["--native", flag, "1"][..],
            &[flag, "1", "--native"],
            &["--native", "--llvm", flag, "1"],
            &[flag, "1", "--llvm", "--native"],
        ] {
            let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
                .arg("run")
                .arg(example())
                .args(["--value-depth", "128"])
                .args(args)
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
            assert!(output.stdout.is_empty());
            assert_eq!(
                String::from_utf8(output.stderr).unwrap(),
                format!(
                    "anvl: {flag} is an interpreter limit and does not apply to run --native. Run without --native and --llvm to use the interpreter.\n"
                )
            );
        }
    }
}

#[test]
fn machine_limit_validation_preserves_values_literals_and_comparison() {
    for (command, args, reason) in [
        (
            "check",
            &["--frames", "0"][..],
            "--frames requires a positive finite integer",
        ),
        (
            "run",
            &["--native", "--locals", "0"],
            "--locals requires a positive finite integer",
        ),
        (
            "run",
            &[
                "--native",
                "--heap-objects",
                "10",
                "--value-bytes",
                "1024",
                "--value-elements",
                "100",
                "--value-depth",
                "16",
                "--trace-events",
                "10",
                "--allocator-requests",
                "10",
                "--host-requests",
                "10",
                "--",
                "--frames",
            ],
            "argument admission failed: arguments must match read-only scalar entry parameters",
        ),
        (
            "run",
            &["--compare-native", "--transitions", "1"],
            "reference engine hit Transitions",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .env_remove("ANVL_PROFILE_COMPILE")
            .arg(command)
            .arg(example())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(reason), "{args:?}: {error}");
    }
}

#[test]
fn usage_explains_which_limits_apply_to_each_mode() {
    let output = Command::new(env!("CARGO_BIN_EXE_anvl")).output().unwrap();
    let help = String::from_utf8(output.stderr).unwrap();
    for scope in [
        "check FILE.anvl [--workers N] [--admission-budget",
        "For build, the only limit option is --workers",
        "serve accepts execution and interpreter limits and applies them to each request",
        "All positive values of --report-frames currently have the same effect",
        "run --native rejects interpreter limits",
        "With --compare-native, interpreter limits apply only to the interpreted run",
        "--self-hosted lets the compiler written in ANVL build the program for run --native",
    ] {
        assert!(help.contains(scope), "{help}");
    }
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
        let plain = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .env_remove("ANVL_PROFILE_COMPILE")
            .arg("run")
            .arg(&array)
            .args([flag, "1"])
            .output()
            .unwrap();
        assert_eq!(plain.status.code(), Some(1));
        assert!(plain.stdout.is_empty());
        assert_eq!(
            String::from_utf8(plain.stderr).unwrap(),
            format!("anvl: reference engine hit {limit}; raise {flag}\n")
        );
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(&array)
            .args(["--compare-ssa", flag, "1"])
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
        assert!(!error.contains("ssa: matched"), "{error}");
        let raised = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(&array)
            .args(["--compare-ssa", flag, "1000000"])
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

/// Run a program with the library and return its result or its error.
fn run_with_library(name: &str, source: &str, arguments: &[&str]) -> Result<String, String> {
    let path = std::env::temp_dir().join(format!("anvl-cli-{name}-{}.anvl", std::process::id()));
    std::fs::write(&path, format!("module main;\n{source}\n")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("run")
        .arg(&path)
        .arg("--std")
        .args(arguments)
        .output()
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap().trim_end().to_owned();
    if output.status.success() {
        return Ok(text(output.stdout));
    }
    assert_eq!(
        (output.status.code(), text(output.stdout)),
        (Some(1), "".into())
    );
    let error = text(output.stderr);
    let copies = |line: &&str| !line.starts_with("generic copies: ");
    Err(error.lines().filter(copies).collect::<Vec<_>>().join("\n"))
}

/// These stopped at the default limits, because a read counted the whole value.
#[test]
fn ordinary_lists_and_texts_need_no_flags() {
    let source = "fn same(x: usize) -> usize !{alloc, panic} { x }
        fn main(n: usize) -> usize !{alloc, panic} {
            var list: Vec<usize> = vec_new();
            for i in 0..n { vec_push(inout list, i); };
            var sum = 0_usize;
            for i in 0..n { match vec_get(list, i, same) {
                Option::Some(x) => { sum = sum + x; }, Option::None => { }, }; };
            sum }";
    assert_eq!(
        run_with_library("list", source, &["--", "10000"]),
        Ok("49995000".into())
    );
    let source = "fn main(input: text) -> usize !{panic} {
        var i = 0_usize; var lines = 0_usize;
        loop { match text::scalar_at(input, i) {
            Option::Some(c) => { if c == '\\n' { lines = lines + 1; }; i = i + 1; },
            Option::None => { return lines; }, }; } }";
    let input = std::env::temp_dir().join(format!("anvl-cli-lines-{}.txt", std::process::id()));
    std::fs::write(&input, "é line of text\n".repeat(4096)).unwrap();
    let lines = run_with_library("lines", source, &["--input", input.to_str().unwrap()]);
    std::fs::remove_file(&input).unwrap();
    assert_eq!(lines, Ok("4096".into()));
}

#[test]
fn a_run_ends_before_it_takes_up_the_computers_memory() {
    let source =
        "fn deeper(n: u64) -> u64 !{panic} { let a = [1_u8; 20000]; deeper(n + 1) + u64(a[5]) }
        fn main() -> u64 !{panic} { deeper(0) }";
    assert_eq!(
        run_with_library("memory", source, &["--memory", "1"]),
        Err("anvl: stopped, because this needs more than 1 GiB of memory. --memory GIB allows more.".into())
    );
    // This makes six times as much, one array after the other.
    let source = "fn main() -> u64 !{panic} { var sum = 0_u64;
        for i in 0..10000_u64 { let a = [i; 20000]; sum = sum + a[19999] % 2; }; sum }";
    assert_eq!(
        run_with_library("reuse", source, &["--memory", "1"]),
        Ok("5000".into())
    );
    for wrong in ["0", "x", "99999999999999"] {
        let error = run_with_library("wrong", source, &["--memory", wrong]).unwrap_err();
        assert!(error.contains("--memory"), "{error}");
    }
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
