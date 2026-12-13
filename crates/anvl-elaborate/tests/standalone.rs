#![cfg(all(
    feature = "cli",
    anvl_native_sdk,
    target_os = "linux",
    target_arch = "x86_64"
))]

use std::{fs, os::unix::fs::DirBuilderExt, process::Command};

#[test]
fn packaged_program_accepts_new_inputs_and_rejects_overwrite_and_corruption() {
    let work = std::env::temp_dir().join(format!("anvl-standalone-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&work).unwrap();
    let source = work.join("divide.anvl");
    let app = work.join("integer quotient");
    fs::write(
        &source,
        "module main; fn main(n: i64, d: i64) -> i64 !{panic} { n / d }",
    )
    .unwrap();
    let build = || {
        Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("build")
            .arg(&source)
            .args(["--native", "-o"])
            .arg(&app)
            .output()
            .unwrap()
    };
    let ignored_flag = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("build")
        .arg(&source)
        .args(["--transitions", "1", "--native", "-o"])
        .arg(&app)
        .output()
        .unwrap();
    assert_eq!(ignored_flag.status.code(), Some(1));
    assert!(ignored_flag.stderr.starts_with(b"anvl: usage:"));
    let first = build();
    assert!(first.status.success(), "{first:?}");
    fs::write(&source, "module main; fn main() -> u8 { 42_u8 }").unwrap();
    let second = build();
    assert_eq!(second.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&second.stderr).contains("output already exists"),
        "{second:?}"
    );
    fs::remove_file(&source).unwrap();

    let run = |args: &[&str]| {
        Command::new(&app)
            .current_dir(&work)
            .env_clear()
            .env("PATH", "/no-toolchain")
            .args(args)
            .output()
            .unwrap()
    };
    for (args, answer) in [(["17", "3"], "5\n"), (["-11", "4"], "-2\n")] {
        let out = run(&args);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(out.stdout, answer.as_bytes());
    }
    let rejected = |args: &[&str], reason: &str| {
        let out = run(args);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(reason),
            "{out:?}"
        );
    };
    rejected(&["9", "0"], "program panicked: DivideByZero");
    rejected(
        &["-9223372036854775808", "-1"],
        "program panicked: Overflow",
    );
    rejected(&["9223372036854775808", "2"], "argument admission failed");
    let file = fs::OpenOptions::new().write(true).open(&app).unwrap();
    file.set_len(file.metadata().unwrap().len() - 1).unwrap();
    drop(file);
    rejected(&["17", "3"], "standalone admission failed");
    fs::remove_file(&app).unwrap();
    fs::remove_dir(&work).unwrap();
}
