use std::{
    env::consts::EXE_SUFFIX,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const CHECKED: &str = "fn main(x:u8)->u8 !{panic} { x + 1_u8 }";
const NATIVE: &[&str] = &["--mode", "native-release"];

fn work_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("anvl modes {name} {}", std::process::id()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    }
    #[cfg(windows)]
    fs::create_dir(&dir).unwrap();
    dir
}

fn build(app: &Path, body: &str, flags: &[&str]) -> Output {
    let source = app.with_extension("anvl");
    fs::write(&source, format!("module main; {body}")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .env_remove("ANVL_PROFILE_COMPILE")
        .arg("build")
        .arg(&source)
        .args(flags)
        .arg("-o")
        .arg(app)
        .output()
        .unwrap();
    fs::remove_file(source).unwrap();
    out
}

fn rejected(out: Output, reason: &str) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(reason),
        "{out:?}"
    );
}

#[test]
fn llvm_stack_refusal_names_the_callee_before_writing_output() {
    let dir = work_dir("llvm frame");
    let ir = dir.join("out.ll");
    let flags = ["--native", "--emit-hosted-llvm", "x86_64-apple-darwin"];
    let source = |bytes| {
        format!(
            "fn unused()->u8 {{ 0_u8 }}
             fn lookup(i:usize)->u8 !{{panic}} {{ let table=[7_u8;{bytes}]; table[i] }}
             fn main(i:usize)->u8 !{{panic}} {{ lookup(i) }}"
        )
    };
    // A u8 table alone fills 16 MiB. The index and result still need slots.
    let limit = 16 * 1024 * 1024;
    let fits = build(&ir, &source(limit - 1024), &flags);
    assert!(fits.status.success(), "{fits:?}");
    assert!(
        fs::read_to_string(&ir)
            .unwrap()
            .contains("alloca i8, i64 16776192,")
    );
    fs::remove_file(&ir).unwrap();
    let program = dir.join("run.anvl");
    fs::write(&program, format!("module main; {}", source(limit))).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("run")
        .arg(&program)
        .args(["--native", "--llvm", "--", "0"])
        .output()
        .unwrap();
    for out in [
        run,
        build(&ir, &source(limit), &flags),
        build(&ir, &source(limit), &["--native", "--llvm"]),
    ] {
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.contains("native stack storage budget"), "{error}");
        assert!(error.contains("16777216"), "{error}");
        rejected(out, "in `lookup`");
        assert!(!ir.exists());
    }
    fs::remove_file(program).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(all(anvl_native_sdk, anvl_llvm_sdk))]
#[test]
fn llvm_stack_profile_is_opt_in_and_reports_recursive_depth_as_unknown() {
    let dir = work_dir("llvm profile");
    let source = dir.join("main.anvl");
    let app = dir.join(format!("out{EXE_SUFFIX}"));
    let command = |verb: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_anvl"));
        cmd.env_remove("ANVL_PROFILE_COMPILE")
            .env_remove("ANVL_PROFILE_STACK")
            .arg(verb)
            .arg(&source)
            .args(["--native", "--llvm"]);
        cmd
    };
    fs::write(&source, "module main; fn main()->u8 { 7_u8 }").unwrap();
    let plain = command("run").output().unwrap();
    assert!(plain.status.success(), "{plain:?}");
    assert_eq!(plain.stdout, b"7\n");
    assert!(plain.stderr.is_empty(), "{plain:?}");
    let known = command("build")
        .env("ANVL_PROFILE_STACK", "1")
        .arg("-o")
        .arg(&app)
        .output()
        .unwrap();
    assert!(known.status.success(), "{known:?}");
    assert!(known.stdout.is_empty() && app.is_file());
    // One eight-byte aligned slot in main and one in the entry bridge.
    assert_eq!(
        known.stderr,
        b"LLVM planned explicit stack slots (entry bridge + longest reachable call chain): 16 bytes\n"
    );
    fs::write(
        &source,
        "module main; fn choose(again:bool)->u8 !{} { if again { choose(false) } else { 7_u8 } }
         fn main()->u8 !{} { choose(true) }",
    )
    .unwrap();
    let unknown = command("run")
        .env("ANVL_PROFILE_STACK", "1")
        .output()
        .unwrap();
    assert!(unknown.status.success(), "{unknown:?}");
    assert_eq!(unknown.stdout, b"7\n");
    assert_eq!(
        unknown.stderr,
        b"LLVM planned explicit stack slots (entry bridge + longest reachable call chain): unknown\n"
    );
    fs::remove_file(app).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn explicit_mode_excludes_legacy_selectors_in_either_order() {
    let dir = work_dir("flags");
    let app = dir.join(format!("out{EXE_SUFFIX}"));
    let check = |flags: &[&str], reason| {
        rejected(build(&app, "fn main()->bool !{} { true }", flags), reason);
        assert!(!app.exists(), "{flags:?}");
    };
    for flags in [
        &["--native"][..],
        &["--llvm"],
        &["--native-opt", "none"],
        &["--release"],
        &["--minimal"],
        &["--single-process"],
        &["--emit-llvm", "thumbv7m-none-eabi"],
        &["--emit-object", "aarch64-unknown-linux-gnu"],
        &["--emit-hosted-llvm", "x86_64-apple-darwin"],
    ] {
        check(&[NATIVE, flags].concat(), "--mode cannot be combined");
        check(&[flags, NATIVE].concat(), "--mode cannot be combined");
    }
    check(&[NATIVE, NATIVE].concat(), "--mode is available only once");
    check(&["--mode", "release"], "--mode requires");
    check(
        &["--workers", "1", "--mode", "development", "--workers", "1"],
        "use --workers only once",
    );
    fs::remove_dir(dir).unwrap();
}

#[test]
fn native_release_never_substitutes_a_worker_for_an_ineligible_entry() {
    let dir = work_dir("subset");
    let app = dir.join(format!("out{EXE_SUFFIX}"));
    for (body, reason) in [
        (CHECKED, "freestanding requires no effects"),
        (
            "fn main(x:u8)->u8 !{alloc} { x }",
            "freestanding requires no effects",
        ),
        // Only the private streaming host can admit an io signature.
        (
            "fn main(x:u8)->u8 !{io} { x }",
            "CLI0001: signature is not yet supported by source execution.",
        ),
        ("fn main(x:i64)->i64 !{} { x }", "fixed 8/16/32-bit"),
        (
            "fn main(inout x:u8)->u8 !{} { x=5_u8; x }",
            "freestanding mutable storage",
        ),
        (
            "fn main(stop:bool)->u8 !{} { loop { if stop { break 7_u8; } else { continue; } } }",
            "freestanding loop",
        ),
        (
            "fn f(x:u8)->u8 !{} { f(x) } fn main(x:u8)->u8 !{} { f(x) }",
            "freestanding recursion",
        ),
    ] {
        rejected(build(&app, body, NATIVE), reason);
        assert!(!app.exists(), "{body}");
    }
    fs::remove_dir(dir).unwrap();
}

#[cfg(anvl_native_sdk)]
fn run(app: &Path, args: &[&str], answer: &str) {
    let out = Command::new(app).args(args).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, answer.as_bytes(), "{args:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}

#[cfg(all(anvl_native_sdk, anvl_llvm_sdk))]
#[test]
fn native_release_checks_typed_arguments_and_preserves_existing_output() {
    let dir = work_dir("scalar");
    let app = dir.join(format!("out{EXE_SUFFIX}"));
    let signed = "fn main(x:i32)->i32 !{} { x }";
    let unsigned = "fn main(x:u32,keep:bool)->u32 !{} { if keep { x } else { 13_u32 } }";
    let zero = "fn main()->bool !{} { true }";
    let link = |body| {
        let out = build(&app, body, NATIVE);
        assert!(out.status.success(), "{out:?}");
        // The same scalar answers could also come from a silently substituted worker.
        let image = fs::read(&app).unwrap();
        for slot in [b"ANVL.package.v3!\x01", b"ANVL.release.v4!\x01"] {
            assert!(!image.windows(slot.len()).any(|s| s == slot));
        }
    };
    let bad = |args: &[&str], reason| {
        rejected(Command::new(&app).args(args).output().unwrap(), reason);
    };
    link(signed);
    rejected(build(&app, zero, NATIVE), "output already exists");
    run(&app, &["-2147483648"], "-2147483648\n");
    bad(&["-2147483649"], "TypeMismatch");
    bad(
        &["-170141183460469231731687303715884105728"],
        "TypeMismatch",
    );
    bad(
        &["-170141183460469231731687303715884105729"],
        "signed integer out of range",
    );
    fs::remove_file(&app).unwrap();

    link("fn main(x:i8)->i8 !{} { x }");
    run(&app, &["--", "-128"], "-128\n");
    bad(&["-129"], "TypeMismatch");
    fs::remove_file(&app).unwrap();

    link(unsigned);
    run(&app, &["4294967295", "true"], "4294967295\n");
    run(&app, &["42", "false"], "13\n");
    bad(&["4294967296", "false"], "TypeMismatch");
    // Parse every argument before checking the declared widths.
    bad(&["4294967296", "1"], "expected true or false");
    bad(
        &["340282366920938463463374607431768211455", "true"],
        "TypeMismatch",
    );
    bad(
        &["340282366920938463463374607431768211456", "1"],
        "unsigned integer out of range",
    );
    bad(&["12x", "true"], "expected a decimal integer");
    bad(&["1", "1"], "expected true or false");
    bad(&["1"], "arguments must match");
    fs::remove_file(&app).unwrap();

    link(zero);
    run(&app, &[], "true\n");
    bad(&["0"], "arguments must match");
    fs::remove_file(app).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(anvl_native_sdk)]
#[test]
fn worker_modes_and_legacy_builds_keep_checked_arithmetic() {
    let dir = work_dir("workers");
    let app = dir.join(format!("out{EXE_SUFFIX}"));
    for (flags, slot) in [
        (
            &["--mode", "development", "--workers", "1"][..],
            b"ANVL.package.v3!\x01",
        ),
        (
            &["--native", "--native-opt", "none"],
            b"ANVL.package.v3!\x01",
        ),
        #[cfg(anvl_release_launcher)]
        (
            &["--native", "--native-opt", "none", "--release"],
            b"ANVL.release.v4!\x01",
        ),
        #[cfg(all(anvl_release_launcher, anvl_llvm_sdk))]
        (&["--mode", "isolated-release"], b"ANVL.release.v4!\x01"),
        #[cfg(all(anvl_release_launcher, anvl_llvm_sdk))]
        (
            &["--native", "--llvm", "--release", "--native-opt", "speed"],
            b"ANVL.release.v4!\x01",
        ),
    ] {
        let out = build(&app, CHECKED, flags);
        assert!(out.status.success(), "{flags:?} {out:?}");
        let image = fs::read(&app).unwrap();
        assert!(image.windows(slot.len()).any(|s| s == slot), "{flags:?}");
        for fragment in [CHECKED, "usage: anvl check FILE.anvl"] {
            assert_eq!(
                image
                    .windows(fragment.len())
                    .any(|s| s == fragment.as_bytes()),
                slot == b"ANVL.package.v3!\x01",
                "{flags:?}: {fragment}"
            );
        }
        drop(image);
        run(&app, &["254"], "255\n");
        rejected(
            Command::new(&app).arg("255").output().unwrap(),
            "program panicked: Overflow",
        );
        rejected(
            Command::new(&app).arg("256").output().unwrap(),
            "argument admission failed: TypeMismatch",
        );
        fs::remove_file(&app).unwrap();
    }
    #[cfg(not(anvl_release_launcher))]
    {
        rejected(
            build(&app, CHECKED, &["--mode", "isolated-release"]),
            "release launcher unavailable",
        );
        assert!(!app.exists());
    }
    fs::remove_dir(dir).unwrap();
}
