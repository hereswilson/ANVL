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

fn packaged(app: &Path) -> Command {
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

fn build(source: &Path, app: &Path, flags: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_anvl"))
        .env("TMPDIR", app.parent().unwrap())
        .arg("build")
        .arg(source)
        .arg("--native")
        .args(flags)
        .arg("-o")
        .arg(app)
        .output()
        .unwrap()
}

#[cfg(not(anvl_release_launcher))]
#[test]
fn release_without_a_template_cannot_fall_back_to_a_dev_package() {
    let work = work_dir("missing launcher");
    let app = work.join(format!("program{EXE_SUFFIX}"));
    let out = build(
        Path::new("../../examples/quickstart.anvl"),
        &app,
        &["--release"],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("release launcher unavailable"),
        "{out:?}"
    );
    assert!(!app.exists());
    fs::remove_dir(work).unwrap();
}

#[cfg(anvl_release_launcher)]
#[test]
fn compact_package_omits_source_and_checks_arguments_panics_and_integrity() {
    let work = work_dir("compact standalone");
    let source = work.join("divide.anvl");
    let app = work.join(format!("compact quotient{EXE_SUFFIX}"));
    let ordinary = work.join(format!("ordinary quotient{EXE_SUFFIX}"));
    let marker = "standalone-source-only-bd097ec52c";
    let code = "module main; fn main(n: i8, d: i8) -> i8 !{panic} { n / d }";
    fs::write(
        &source,
        format!("// {marker}\n{code}\nstruct UnusedDisplayName {{ private_field: u32, }}"),
    )
    .unwrap();

    // Compare identical workloads and backends. Prefer LLVM when the pinned SDK is present.
    let mut flags = Vec::new();
    if cfg!(anvl_llvm_sdk) {
        flags.push("--llvm");
    }
    let dev = build(&source, &ordinary, &flags);
    assert!(dev.status.success(), "{dev:?}");
    flags.push("--release");
    let release = build(&source, &app, &flags);
    assert!(release.status.success(), "{release:?}");
    let mut image = fs::read(&app).unwrap();
    assert!((image.len() as u64) < fs::metadata(&ordinary).unwrap().len());
    for forbidden in [
        marker,
        code,
        "UnusedDisplayName",
        "private_field",
        "usage: anvl check FILE.anvl",
        ".debug_line\0",
    ] {
        assert!(
            !image
                .windows(forbidden.len())
                .any(|s| s == forbidden.as_bytes()),
            "retained {forbidden}"
        );
    }

    // A stale source file or an attempted rebuild must not change the admitted worker.
    fs::write(&source, "module main; fn main() -> u8 { 42_u8 }").unwrap();
    let overwrite = build(&source, &app, &flags);
    assert_eq!(overwrite.status.code(), Some(1), "{overwrite:?}");
    assert!(
        String::from_utf8_lossy(&overwrite.stderr).contains("output already exists"),
        "{overwrite:?}"
    );
    let run = |args: &[&str]| {
        packaged(&app)
            .current_dir(&work)
            .args(args)
            .output()
            .unwrap()
    };
    let out = run(&["-128", "1"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"-128\n");
    assert!(out.stderr.is_empty(), "{out:?}");
    fs::remove_file(source).unwrap();
    fs::remove_file(ordinary).unwrap();
    let out = run(&["127", "-2"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"-63\n");
    assert!(out.stderr.is_empty(), "{out:?}");
    let rejected = |args: &[&str], reason: &str| {
        let out = run(args);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(reason),
            "{out:?}"
        );
    };
    rejected(&["128", "1"], "argument admission failed: TypeMismatch");
    rejected(&["-129", "1"], "argument admission failed: TypeMismatch");
    rejected(
        &["7"],
        "arguments must match read-only scalar entry parameters",
    );
    rejected(&["--native", "7", "2"], "standalone options are");
    rejected(&["-128", "-1"], "program panicked: Overflow");
    rejected(&["9", "0"], "program panicked: DivideByZero");

    // Flip a contract byte without changing the image size or either footer length.
    let contract = image.len() - 40;
    image[contract] ^= 1;
    fs::write(&app, image).unwrap();
    rejected(&["127", "-2"], "corrupt standalone executable");
    fs::remove_file(app).unwrap();
    fs::remove_dir(work).unwrap();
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
        #[cfg(anvl_release_launcher)]
        let release = {
            let path = work.join(format!("release{EXE_SUFFIX}"));
            let built = build(&examples.join(source), &path, &["--release"]);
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

#[test]
fn single_process_requires_a_native_release_and_cannot_be_repeated() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/word_count.anvl");
    let app = std::env::temp_dir().join(format!("anvl-invalid-single-{}", std::process::id()));
    for flags in [
        &["--native"][..],
        &["--release"],
        &["--native", "--release", "--single-process"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("build")
            .arg(&source)
            .args(flags)
            .args(["--single-process", "-o"])
            .arg(&app)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stderr.starts_with(b"anvl: usage:"), "{out:?}");
        assert!(!app.exists());
    }
}

#[test]
fn minimal_requires_a_native_release_build() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/word_count.anvl");
    let app = std::env::temp_dir().join(format!("anvl-invalid-minimal-{}", std::process::id()));
    for mode in ["--native", "--release"] {
        let out = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("build")
            .arg(&source)
            .args([mode, "--minimal", "-o"])
            .arg(&app)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stderr.starts_with(b"anvl: usage:"), "{out:?}");
        assert!(!app.exists());
    }
}

#[cfg(all(target_os = "linux", anvl_release_launcher))]
#[test]
fn minimal_shrinks_checked_code_and_preserves_full_workers_for_required_helpers() {
    // Compare the ELF workers alone, excluding the launcher and display data.
    fn worker(image: &[u8]) -> &[u8] {
        let end = image.len() - 40; // 32-byte contract and two little-endian lengths
        let len = u32::from_le_bytes(image[end + 36..].try_into().unwrap()) as usize;
        let elf = &image[end - len..end];
        assert!(elf.starts_with(b"\x7fELF"));
        elf
    }

    let work = work_dir("minimal");
    let source = work.join("input.anvl");
    let normal = work.join("normal");
    let preferred = work.join("preferred");
    for (code, expected, smaller) in [
        (
            "module main; fn main(n:u64)->u64 !{panic} {n+1_u64}",
            "257\n",
            true,
        ),
        (
            "module main;
             struct Point { x: u64, y: u64, }
             fn step(inout xs: [Point; 2], i: usize) -> unit !{panic} {
                 xs[i].x = xs[i].x + xs[i].y;
             }
             fn main(n: u64) -> u64 !{panic} {
                 var xs = [Point { x: n, y: 1_u64, }, Point { x: 4_u64, y: 5_u64, }];
                 let original = xs;
                 step(inout xs, 0_usize);
                 original[0_usize].x + xs[0_usize].x
             }",
            "513\n",
            true,
        ),
        (
            "module main; fn pass(n:u64)->u64 !{alloc} {let b=box(n); unbox(take b)}
             fn main(n:u64)->u64 !{alloc} {pass(n)}",
            "256\n",
            false,
        ),
        (
            "module main; fn main(n:u64)->u8 {u8::saturating_from(n)}",
            "255\n",
            false,
        ),
    ] {
        fs::write(&source, code).unwrap();
        for (app, flags) in [
            (&normal, &["--release"][..]),
            (&preferred, &["--release", "--minimal"][..]),
        ] {
            let built = build(&source, app, flags);
            assert!(built.status.success(), "{code}: {built:?}");
            let out = packaged(app).arg("256").output().unwrap();
            assert!(out.status.success(), "{code}: {out:?}");
            assert_eq!(out.stdout, expected.as_bytes(), "{code}");
            assert!(out.stderr.is_empty(), "{code}: {out:?}");
        }
        let full = fs::read(&normal).unwrap();
        let candidate = fs::read(&preferred).unwrap();
        if smaller {
            assert!(worker(&candidate).len() < worker(&full).len());
            let out = packaged(&preferred)
                .arg(u64::MAX.to_string())
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(1), "{out:?}");
            assert!(out.stdout.is_empty());
            assert_eq!(out.stderr, b"anvl: program panicked: Overflow\n");
        } else {
            assert!(worker(&candidate) == worker(&full), "{code}");
        }
        fs::remove_file(&normal).unwrap();
        fs::remove_file(&preferred).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(work).unwrap();
}

#[cfg(anvl_release_launcher)]
#[test]
fn release_word_count_admits_utf8_and_enforces_the_file_limit() {
    let work = work_dir("release wc");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/word_count.anvl");
    let app = work.join(format!("count{EXE_SUFFIX}"));
    let built = build(&source, &app, &["--release"]);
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

#[cfg(windows)]
#[test]
fn packaged_recheck_gates_launcher_until_argument_admission() {
    let work = work_dir("gated dev package");
    let source = work.join("length.anvl");
    let app = work.join("length.exe");
    fs::write(
        &source,
        "module main; fn main(t: text) -> usize !{} { text::byte_len(t) }",
    )
    .unwrap();
    let built = build(&source, &app, &["--native-opt", "none"]);
    assert!(built.status.success(), "{built:?}");
    let input = work.join("input.txt");
    fs::write(&input, "\u{03bb}xy").unwrap();

    let run = |name: &str, args: &[&str], missing_profile: bool, expected: Result<&str, &str>| {
        let temp = work.join(name);
        fs::create_dir(&temp).unwrap();
        let mut cmd = packaged(&app);
        cmd.env("TMP", &temp)
            .env("TEMP", &temp)
            .env("ANVL_PROFILE_COMPILE", "1");
        if missing_profile {
            cmd.env_remove("APPDATA");
        }
        let out = cmd.args(args).output().unwrap();
        // Non-recursive removal also fails if an unreaped launcher holds its directory.
        fs::remove_dir(&temp).unwrap();
        let log = String::from_utf8(out.stderr).unwrap();
        match expected {
            Ok(answer) => {
                assert!(out.status.success(), "{name}: {log}");
                assert_eq!(out.stdout, answer.as_bytes(), "{name}");
            }
            Err(message) => {
                assert_eq!(out.status.code(), Some(1), "{name}: {log}");
                assert!(out.stdout.is_empty(), "{name}");
                assert!(log.ends_with(message), "{name}: {log}");
            }
        }
        log
    };
    let stage = "compile stage: native launcher overlap: ";
    let log = run("literal", &["\u{03bb}x"], false, Ok("3\n"));
    let mut overlaps = log.lines().filter_map(|line| line.strip_prefix(stage));
    let ms: f64 = overlaps
        .next()
        .unwrap_or_else(|| panic!("missing launcher overlap: {log}"))
        .strip_suffix(" ms")
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        ms.is_finite() && ms >= 0.0 && overlaps.next().is_none(),
        "{log}"
    );

    let log = run(
        "file",
        &["--input", input.to_str().unwrap()],
        false,
        Ok("4\n"),
    );
    assert!(
        log.contains("compile stage: native child: ") && !log.contains(stage),
        "{log}"
    );

    let arity =
        "anvl: argument admission failed: arguments must match read-only scalar entry parameters\n";
    run("missing argument", &[], false, Err(arity));
    // The same launcher fault is observable only after successful admission.
    run(
        "missing profile",
        &["ok"],
        true,
        Err("Invalid(\"Windows profile environment\")\n"),
    );
    run("both faults", &[], true, Err(arity));

    // Change one byte of the authenticated footer, keeping the length intact.
    let mut image = fs::read(&app).unwrap();
    *image.last_mut().unwrap() ^= 1;
    fs::write(&app, image).unwrap();
    let log = run(
        "tampered",
        &["ok"],
        false,
        Err("anvl: standalone admission failed: Invalid(\"corrupt standalone executable\")\n"),
    );
    assert!(!log.contains("compile stage:"), "{log}");
    for path in [app, source, input] {
        fs::remove_file(path).unwrap();
    }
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
    let built = build(&source, &app, &[]);
    assert!(built.status.success(), "{built:?}");
    fs::remove_file(source).unwrap();

    // File input avoids the Windows command-line limit. Each é takes two UTF-8 bytes.
    let run = || packaged(&app).arg("--input").arg(&input).output().unwrap();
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

#[cfg(feature = "native-arm64")]
#[test]
fn release_and_object_output_are_mutually_exclusive() {
    let work = work_dir("mixed output");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/quickstart.anvl");
    let app = work.join("program.o");
    let result = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("build")
        .arg(source)
        .args([
            "--native",
            "--release",
            "--emit-object",
            "aarch64-unknown-linux-gnu",
            "-o",
        ])
        .arg(&app)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert!(result.stderr.starts_with(b"anvl: usage:"), "{result:?}");
    assert!(!app.exists());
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
    let work = work_dir(&format!("standalone {release}"));
    let empty = work.join("empty");
    fs::create_dir(&empty).unwrap();
    let source = work.join("divide.anvl");
    let app = work.join(format!("integer quotient{EXE_SUFFIX}"));
    let marker = "standalone-source-only-bd097ec52c";
    let code = "module main; fn main(n: i64, d: i64) -> i64 !{panic} { n / d }";
    fs::write(
        &source,
        format!("// {marker}\n{code}\nstruct UnusedDisplayName {{ private_field: u32, }}"),
    )
    .unwrap();
    let build_package = || {
        #[cfg(anvl_release_launcher)]
        if release {
            return build(&source, &app, &["--release"]);
        }
        build(&source, &app, &[])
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
    let first = build_package();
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
    let second = build_package();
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
    rejected(&["--native", "17", "3"], "standalone options are");
    rejected(&["9", "0"], "program panicked: DivideByZero");
    rejected(
        &["-9223372036854775808", "-1"],
        "program panicked: Overflow",
    );
    rejected(&["9223372036854775808", "2"], "argument admission failed");
    if release {
        // A length check alone cannot catch this same-size change.
        let mut image = fs::read(&app).unwrap();
        let marker = b"ANVL.release.v4!\x01";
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
