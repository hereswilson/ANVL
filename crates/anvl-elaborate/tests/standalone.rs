#![cfg(all(
    feature = "cli",
    anvl_native_sdk,
    any(target_os = "linux", target_os = "windows"),
    target_arch = "x86_64"
))]

use std::{
    env::consts::EXE_SUFFIX,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn work_dir(name: &str) -> PathBuf {
    let work = std::env::temp_dir().join(format!("anvl {name} {}", std::process::id()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&work).unwrap();
    }
    #[cfg(windows)]
    fs::create_dir(&work).unwrap();
    work
}

fn standalone(app: &Path) -> Command {
    let mut command = Command::new(app);
    command
        .env_clear()
        .env("PATH", app.with_file_name("no-toolchain"));
    #[cfg(windows)]
    {
        // Keep just the Windows profile and temporary storage needed by the launcher.
        for name in ["SystemRoot", "USERPROFILE", "LOCALAPPDATA", "APPDATA"] {
            command.env(name, std::env::var_os(name).unwrap());
        }
        let temp = app.parent().unwrap();
        command.env("TEMP", temp).env("TMP", temp);
    }
    command
}

fn build(source: &Path, app: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("build")
        .arg(source)
        .args(["--native", "-o"])
        .arg(app)
        .output()
        .unwrap()
}

#[test]
fn text_examples_match_both_native_modes_and_run_standalone() {
    let work = work_dir("text apps");
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let app = work.join(format!("program{EXE_SUFFIX}"));
    let nul = work.join("embedded nul.json");
    // A C string crossing the worker boundary would silently accept just [7].
    fs::write(&nul, b"[7]\0extra").unwrap();
    let stats = Ok("Stats { count: 5, min: -7, max: 42, sum: 76 }");
    for (source, inputs) in [
        (
            "calculator.anvl",
            [
                (["--", "12+3*(4-1)"], Ok("21")),
                (["--", "17/-3"], Ok("-5")),
                (["--", "7/(2-2)"], Err("CalcError::DivideByZero")),
                (
                    ["--", "9223372036854775807+1"],
                    Err("program panicked: Overflow"),
                ),
            ],
        ),
        (
            "stats/main.anvl",
            [
                (["--input", "stats/sample.csv"], stats),
                (["--input", "stats/sample.json"], stats),
                (["--", "[1,2,]"], Err("DataError::ExpectedInteger(5)")),
                (
                    ["--input", nul.to_str().unwrap()],
                    Err("DataError::TrailingData(3)"),
                ),
            ],
        ),
    ] {
        let cli = env!("CARGO_BIN_EXE_anvl");
        let built = Command::new(cli)
            .current_dir(&examples)
            .args(["build", source, "--native", "-o"])
            .arg(&app)
            .output()
            .unwrap();
        assert!(built.status.success(), "{source}: {built:?}");
        for (args, expected) in inputs {
            let mut compare = Command::new(cli);
            compare.args(["run", source, "--compare-native"]);
            let packaged = standalone(&app);
            for (mut command, diagnostic) in [(compare, "native: matched\n"), (packaged, "")] {
                let out = command
                    .current_dir(&examples)
                    .arg("--unwrap")
                    .args(args)
                    .output()
                    .unwrap();
                let (status, stdout, stderr) = match expected {
                    Ok(value) => (0, format!("{value}\n"), diagnostic.to_string()),
                    Err(reason) => (1, String::new(), format!("{diagnostic}anvl: {reason}\n")),
                };
                assert_eq!(out.status.code(), Some(status), "{command:?} {out:?}");
                assert_eq!(out.stdout, stdout.as_bytes(), "{command:?} {out:?}");
                assert_eq!(out.stderr, stderr.as_bytes(), "{command:?} {out:?}");
            }
        }
        fs::remove_file(&app).unwrap();
    }
    fs::remove_file(nul).unwrap();
    fs::remove_dir(work).unwrap();
}

#[test]
fn packaged_text_input_enforces_the_utf8_byte_limit() {
    let work = work_dir("text limit");
    let source = work.join("length.anvl");
    let app = work.join(format!("byte length{EXE_SUFFIX}"));
    let input = work.join("données λ.txt");
    fs::write(
        &source,
        "module main; fn main(t: text) -> usize !{} { text::byte_len(t) }",
    )
    .unwrap();
    let built = build(&source, &app);
    assert!(built.status.success(), "{built:?}");
    fs::remove_file(source).unwrap();

    // File input avoids the Windows command-line limit. Each é takes two UTF-8 bytes.
    let run = || {
        standalone(&app)
            .arg("--input")
            .arg(&input)
            .output()
            .unwrap()
    };
    let mut text = "é".repeat(32_768);
    fs::write(&input, &text).unwrap();
    let out = run();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(out.stdout, b"65536\n");
    assert!(out.stderr.is_empty(), "{out:?}");
    text.push('x');
    fs::write(&input, text).unwrap();
    let out = run();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(
        out.stderr,
        b"anvl: input must be a regular file of at most 65536 bytes\n"
    );
    fs::remove_file(input).unwrap();
    fs::remove_file(app).unwrap();
    fs::remove_dir(work).unwrap();
}

#[test]
fn packaged_program_accepts_new_inputs_and_rejects_overwrite_and_corruption() {
    let work = work_dir("standalone");
    let source = work.join("divide.anvl");
    let app = work.join(format!("integer quotient{EXE_SUFFIX}"));
    fs::write(
        &source,
        "module main; fn main(n: i64, d: i64) -> i64 !{panic} { n / d }",
    )
    .unwrap();
    let ignored_flag = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("build")
        .arg(&source)
        .args(["--transitions", "1", "--native", "-o"])
        .arg(&app)
        .output()
        .unwrap();
    assert_eq!(ignored_flag.status.code(), Some(1));
    assert!(ignored_flag.stderr.starts_with(b"anvl: usage:"));
    let first = build(&source, &app);
    assert!(first.status.success(), "{first:?}");
    fs::write(&source, "module main; fn main() -> u8 { 42_u8 }").unwrap();
    let second = build(&source, &app);
    assert_eq!(second.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&second.stderr).contains("output already exists"),
        "{second:?}"
    );
    fs::remove_file(&source).unwrap();

    let run = |args: &[&str]| {
        standalone(&app)
            .current_dir(&work)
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
    rejected(&["--native", "17", "3"], "standalone options are");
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
