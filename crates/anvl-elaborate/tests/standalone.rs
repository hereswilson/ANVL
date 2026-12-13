#![cfg(all(
    feature = "cli",
    anvl_native_sdk,
    target_os = "linux",
    target_arch = "x86_64"
))]

use std::{fs, os::unix::fs::DirBuilderExt, path::Path, process::Command};

fn packaged(app: &Path) -> Command {
    let mut command = Command::new(app);
    command.env_clear().env("PATH", "/no-toolchain");
    command
}

#[test]
fn text_examples_match_both_native_modes_and_run_standalone() {
    let work = std::env::temp_dir().join(format!("anvl-text-apps-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&work).unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let app = work.join("program");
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
        #[cfg(anvl_release_launcher)]
        let release = {
            let path = work.join("release");
            let built = build_release(&examples.join(source), &path);
            assert!(built.status.success(), "{source}: {built:?}");
            path
        };
        for (args, expected) in inputs {
            let mut compare = Command::new(cli);
            compare.args(["run", source, "--compare-native"]);
            for (mut command, diagnostic) in [
                (compare, "native: matched\n"),
                (packaged(&app), ""),
                #[cfg(anvl_release_launcher)]
                (packaged(&release), ""),
            ] {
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
        #[cfg(anvl_release_launcher)]
        fs::remove_file(release).unwrap();
    }
    fs::remove_file(nul).unwrap();
    fs::remove_dir(work).unwrap();
}

#[cfg(anvl_release_launcher)]
fn build_release(source: &Path, app: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("build")
        .arg(source)
        .args(["--native", "--release", "-o"])
        .arg(app)
        .output()
        .unwrap()
}

#[cfg(anvl_release_launcher)]
#[test]
fn release_word_count_admits_utf8_and_enforces_the_file_limit() {
    let work = std::env::temp_dir().join(format!("anvl-release-wc-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&work).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/word_count.anvl");
    let app = work.join("count");
    let built = build_release(&source, &app);
    assert!(built.status.success(), "{built:?}");
    let input = work.join("words.txt");
    for (bytes, expected) in [
        (vec![], Ok("Counts { bytes: 0, scalars: 0, words: 0 }")),
        (
            "a\0é\t水 🦀\r\n".as_bytes().to_vec(),
            Ok("Counts { bytes: 15, scalars: 9, words: 3 }"),
        ),
        (
            b"one two\n".repeat(8192),
            Ok("Counts { bytes: 65536, scalars: 65536, words: 16384 }"),
        ),
        (vec![0xff], Err("input file must be valid UTF-8")),
        (
            vec![b'a'; 65537],
            Err("input must be a regular file of at most 65536 bytes"),
        ),
    ] {
        fs::write(&input, bytes).unwrap();
        let out = packaged(&app)
            .current_dir(&work)
            .args(["--input", "words.txt"])
            .output()
            .unwrap();
        let (status, stdout, stderr) = match expected {
            Ok(value) => (0, format!("{value}\n"), String::new()),
            Err(reason) => (1, String::new(), format!("anvl: {reason}\n")),
        };
        assert_eq!(out.status.code(), Some(status), "{out:?}");
        assert_eq!(out.stdout, stdout.as_bytes(), "{out:?}");
        assert_eq!(out.stderr, stderr.as_bytes(), "{out:?}");
    }
    fs::remove_file(input).unwrap();
    fs::remove_file(app).unwrap();
    fs::remove_dir(work).unwrap();
}

#[test]
fn packaged_program_accepts_new_inputs_and_rejects_overwrite_and_corruption() {
    check_division_package(false);
}

#[cfg(anvl_release_launcher)]
#[test]
fn release_omits_source_and_compiler_and_checks_inputs_panics_and_integrity() {
    check_division_package(true);
}

fn check_division_package(release: bool) {
    let work =
        std::env::temp_dir().join(format!("anvl-standalone-{release}-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&work).unwrap();
    let empty = work.join("empty");
    fs::create_dir(&empty).unwrap();
    let source = work.join("divide.anvl");
    let app = work.join("integer quotient");
    let marker = "standalone-source-only-bd097ec52c";
    let code = "module main; fn main(n: i64, d: i64) -> i64 !{panic} { n / d }";
    fs::write(
        &source,
        format!("// {marker}\n{code}\nstruct UnusedDisplayName {{ private_field: u32, }}"),
    )
    .unwrap();
    let build = || {
        #[cfg(anvl_release_launcher)]
        if release {
            return build_release(&source, &app);
        }
        Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("build")
            .arg(&source)
            .args(["--native", "-o"])
            .arg(&app)
            .output()
            .unwrap()
    };
    let mut invalid = Command::new(env!("CARGO_BIN_EXE_anvl"));
    invalid.arg("build").arg(&source);
    if release {
        invalid.args(["--native", "--release", "--transitions", "1"]);
    } else {
        invalid.args(["--transitions", "1", "--native"]);
    }
    let ignored_flag = invalid.arg("-o").arg(&app).output().unwrap();
    assert_eq!(ignored_flag.status.code(), Some(1));
    assert!(ignored_flag.stderr.starts_with(b"anvl: usage:"));
    let first = build();
    assert!(first.status.success(), "{first:?}");
    if release {
        let image = fs::read(&app).unwrap();
        for forbidden in [
            marker,
            code,
            "UnusedDisplayName",
            "private_field",
            "usage: anvl check FILE.anvl",
        ] {
            assert!(
                !image
                    .windows(forbidden.len())
                    .any(|s| s == forbidden.as_bytes()),
                "release retained {forbidden}"
            );
        }
    }
    fs::write(&source, "module main; fn main() -> u8 { 42_u8 }").unwrap();
    let second = build();
    assert_eq!(second.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&second.stderr).contains("output already exists"),
        "{second:?}"
    );
    fs::remove_file(&source).unwrap();

    let run = |args: &[&str]| {
        packaged(&app)
            .current_dir(&empty)
            .args(args)
            .output()
            .unwrap()
    };
    for (args, answer) in [(["17", "3"], "5\n"), (["-11", "4"], "-2\n")] {
        let out = run(&args);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(out.stdout, answer.as_bytes());
        assert!(out.stderr.is_empty(), "{out:?}");
    }
    let small_stack = packaged(&app)
        .env("RUST_MIN_STACK", "32768")
        .current_dir(&empty)
        .args(["47", "5"])
        .output()
        .unwrap();
    assert!(small_stack.status.success(), "{small_stack:?}");
    assert_eq!(small_stack.stdout, b"9\n");
    assert!(small_stack.stderr.is_empty());
    let rejected = |args: &[&str], reason: &str| {
        let out = run(args);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        assert!(out.stderr.starts_with(b"anvl: "), "{out:?}");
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
    if release {
        // A length check alone cannot catch this same-size change.
        let mut image = fs::read(&app).unwrap();
        let marker = b"ANVL.release.v3!\x01";
        let digest = image
            .windows(marker.len())
            .position(|bytes| bytes == marker)
            .expect("armed release marker")
            + marker.len();
        let location = digest + 32;
        assert_eq!(
            &image[location..location + 4],
            &(digest as u32).to_le_bytes()
        );
        // A changed offset must not fall back to searching for another slot.
        image[location] ^= 1;
        fs::write(&app, &image).unwrap();
        rejected(&["17", "3"], "corrupt standalone executable");
        image[location] ^= 1;
        *image.last_mut().unwrap() ^= 1;
        fs::write(&app, image).unwrap();
        rejected(&["17", "3"], "corrupt standalone executable");
    } else {
        let file = fs::OpenOptions::new().write(true).open(&app).unwrap();
        file.set_len(file.metadata().unwrap().len() - 1).unwrap();
        drop(file);
        rejected(&["17", "3"], "standalone admission failed");
    }
    fs::remove_file(&app).unwrap();
    fs::remove_dir(&empty).unwrap();
    fs::remove_dir(&work).unwrap();
}
