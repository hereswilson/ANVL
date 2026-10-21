use anvl_elaborate::{Compilation, CompilationLimits, compile_source_with_profile_and_workers};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;
#[cfg(feature = "cli")]
use std::process::Command;

fn source() -> String {
    let mut text = String::new();
    for index in 0..64 {
        text.push_str(&format!(
            "fn f_{index}(read x: i32) -> i32 !{{panic}} {{ x + {index} }}\n"
        ));
    }
    text.push_str("fn worker_pair() -> (i32, i32) !{panic} { (3, 4) }\n");
    text.push_str("fn worker_first<T>(take a: T, take b: T) -> T !{panic} { take a }\n");
    text.push_str("fn main() -> i32 !{panic} { let t = worker_pair(); match t { (a, b) => worker_first(f_0(1) + f_63(2), a + b), } }\n");
    text
}

fn compile(text: &str, workers: usize) -> Result<Compilation, String> {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap());
    let mut diagnostic = None;
    compile_source_with_profile_and_workers(
        text.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget,
        CompilationLimits::ordinary_programs(),
        &mut diagnostic,
        NonZeroUsize::new(workers).unwrap(),
    )
    .map_err(|error| format!("{error:?}\n{diagnostic:?}"))
}

fn projection(compiled: &Compilation) -> String {
    format!(
        "{}\n{:?}\n{:?}\n{:?}\n{:?}",
        compiled.semantic.inspection_json().unwrap(),
        compiled.interface,
        compiled.graph.nodes(),
        compiled.graph.definitions(),
        compiled
            .program
            .functions()
            .iter()
            .map(|function| function.function())
            .collect::<Vec<_>>()
    )
}

#[test]
fn execution_only_compilation_matches_retained_inspection_graphs() {
    let text = source();
    let retained = compile(&text, 1).unwrap();
    for workers in [1, 7] {
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap());
        let executable = anvl_elaborate::compile_source_for_process_exit_with_workers(
            text.as_bytes(),
            TargetPointerWidth::W64,
            &mut budget,
            &mut None,
            NonZeroUsize::new(workers).unwrap(),
        )
        .unwrap();
        assert_eq!(retained.interface, executable.interface);
        assert_eq!(retained.graph.nodes(), executable.graph.nodes());
        assert_eq!(retained.graph.definitions(), executable.graph.definitions());
        assert_eq!(retained.generic_copies, executable.generic_copies);
        assert_eq!(retained.instance_names, executable.instance_names);
        assert_eq!(
            retained
                .program
                .functions()
                .iter()
                .map(|f| f.function())
                .collect::<Vec<_>>(),
            executable
                .program
                .functions()
                .iter()
                .map(|f| f.function())
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn complete_graphs_and_diagnostics_are_byte_identical_across_worker_counts() {
    let valid = source();
    let serial = compile(&valid, 1).unwrap();
    for workers in [2, 3, 7] {
        let parallel = compile(&valid, workers).unwrap();
        assert_eq!(
            projection(&serial).as_bytes(),
            projection(&parallel).as_bytes()
        );
    }
    let invalid = valid
        .replace("x + 17", "true + 17")
        .replace("x + 29", "true + 29");
    let serial = compile(&invalid, 1)
        .err()
        .expect("invalid arithmetic must be rejected");
    let parallel = compile(&invalid, 4)
        .err()
        .expect("invalid arithmetic must be rejected");
    assert!(
        serial.contains("T3001") || serial.contains("T3002"),
        "{serial}"
    );
    assert_eq!(serial.as_bytes(), parallel.as_bytes());
}

#[test]
#[cfg(feature = "cli")]
fn cli_workers_preserve_execution_and_require_positive_counts() {
    let path =
        std::env::temp_dir().join(format!("anvl-worker-execution-{}.anvl", std::process::id()));
    std::fs::write(&path, source()).unwrap();
    let run = |workers: &str| {
        Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(&path)
            .args(["--workers", workers])
            .output()
            .unwrap()
    };
    let serial = run("1");
    let parallel = run("4");
    assert!(
        serial.status.success(),
        "{}",
        String::from_utf8_lossy(&serial.stderr)
    );
    // 1 + (2 + 63), independently of either compiler/interpreter's output.
    assert_eq!(serial.stdout, b"66\n");
    assert_eq!(serial.stdout, parallel.stdout);
    assert_eq!(serial.stderr, parallel.stderr);
    assert_eq!(serial.status.code(), parallel.status.code());
    for count in ["0", "-1", "abc"] {
        assert!(!run(count).status.success());
    }
    std::fs::remove_file(path).unwrap();
}
