//! TYP-010 and Decision 0063. `_` in the type of a variable is what the value has there, and
//! the rest of the type counts.
use anvl_elaborate::{CompilationDiagnostic, ModuleSource, compile_modules_for_check_with_workers};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::{num::NonZeroUsize, process::Command};

#[path = "support/open_types.rs"]
mod programs;
use programs::{RIGHT, WRONG, program};

#[test]
fn the_value_decides_what_is_left_open() {
    let path = std::env::temp_dir().join(format!("anvl-open-{}.anvl", std::process::id()));
    for (body, expected) in RIGHT {
        std::fs::write(&path, program(body)).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .args(["run", path.to_str().unwrap(), "--compare-lowered"])
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{body}: {error}");
        let value = String::from_utf8(output.stdout).unwrap();
        assert_eq!(value.trim(), *expected, "{body}");
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn the_rest_of_the_type_counts() {
    for (body, code, place) in WRONG {
        let source = program(body);
        let mut issue: Option<CompilationDiagnostic> = None;
        let compiled = compile_modules_for_check_with_workers(
            source.as_bytes(),
            &[] as &[ModuleSource],
            TargetPointerWidth::W64,
            &mut AdmissionBudget::new(AdmissionLimits::new(1_000_000, 100_000, 256).unwrap()),
            &mut issue,
            NonZeroUsize::MIN,
        );
        assert!(compiled.is_err(), "{body}");
        let issue = issue.unwrap();
        let found = source[issue.offset..].trim_start();
        assert!(
            issue.code == *code && found.starts_with(place),
            "{body}: {} at {found}",
            issue.code
        );
    }
}
