#![cfg(all(
    feature = "cli",
    target_arch = "x86_64",
    any(
        all(windows, target_env = "msvc"),
        all(target_os = "linux", target_env = "gnu")
    )
))]

use serde_json::Value;
use std::{
    env::consts::EXE_SUFFIX,
    fs,
    io::{BufRead, BufReader, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const CLI: &str = env!("CARGO_BIN_EXE_anvl");
const SOURCE: &str = "module main;
fn helper() -> u8 { 42_u8 }
fn sibling() -> u8 { 2_u8 }
fn main() -> u8 !{panic} { helper() + sibling() }
";

struct Work(PathBuf);

impl Work {
    fn new() -> Self {
        // Two threads can read the same time, so number the directories too.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "anvl build {} {stamp} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        }
        #[cfg(windows)]
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("main.anvl"), SOURCE).unwrap();
        Self(dir)
    }

    fn output(&self) -> PathBuf {
        self.0.join(format!("app{EXE_SUFFIX}"))
    }

    fn build(&self, opt: &str) -> Command {
        let mut cmd = Command::new(CLI);
        cmd.env_remove("ANVL_PROFILE_COMPILE")
            .arg("build")
            .arg(self.0.join("main.anvl"))
            .args(["--native", "--native-opt", opt, "-o"])
            .arg(self.output());
        cmd
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[cfg_attr(not(anvl_native_sdk), ignore = "requires the pinned native SDK")]
fn edit_reuses_unchanged_checked_helpers_and_matches_fresh_package() {
    let work = Work::new();
    let src = work.0.join("main.anvl");
    let mut text = String::from("module main;\n");
    for n in 1..=12 {
        text.push_str(&format!(
            "fn add{n}(x:u8)->u8 !{{panic}} {{ x + {n}_u8 }}\n"
        ));
    }
    text.push_str("fn main()->u8 !{panic} {\n");
    for n in 1..=11 {
        text.push_str(&format!("add{n}(1_u8);\n"));
    }
    text.push_str("add12(244_u8) }");
    let edit = text.replace("+ 6_u8", "+ 7_u8");
    fs::write(&src, &edit).unwrap();
    let fresh = work.build("none").output().unwrap();
    assert!(fresh.status.success(), "{fresh:?}");
    let expected = work.0.join("fresh");
    fs::rename(work.output(), &expected).unwrap();
    for verify in [false, true] {
        let mut cmd = work.build("none");
        cmd.arg("--session");
        if verify {
            cmd.arg("--verify-reuse");
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        for (source, compiled) in [(&text, 13), (&edit, 2)] {
            fs::write(&src, source).unwrap();
            writeln!(child.stdin.as_mut().unwrap(), "run").unwrap();
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let row: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(row["status"], "pass", "{row}");
            assert_eq!(row["codegen_compiled"], compiled, "{row}");
            assert_eq!(row["codegen_reused"], 13 - compiled, "{row}");
            assert_eq!(
                row["codegen_compared"],
                if verify { 13 - compiled } else { 0 },
                "{row}"
            );
            if source == &edit {
                assert!(fs::read(&expected).unwrap() == fs::read(work.output()).unwrap());
                let panic = Command::new(work.output()).output().unwrap();
                assert_eq!(panic.status.code(), Some(1), "{panic:?}");
                assert!(panic.stdout.is_empty());
                assert_eq!(
                    String::from_utf8(panic.stderr).unwrap(),
                    "anvl: program panicked: Overflow\n"
                );
            }
            fs::rename(
                work.output(),
                work.0.join(format!("saved-{verify}-{compiled}")),
            )
            .unwrap();
        }
        assert!(child.wait().unwrap().success());
        assert!(reader.fill_buf().unwrap().is_empty());
    }
}

#[test]
fn only_the_exact_development_form_can_start_a_build_session() {
    let work = Work::new();
    for (opt, flags) in [
        ("none", &["--release", "--session"][..]),
        ("none", &["--llvm", "--session"]),
        ("speed", &["--llvm", "--session"]),
        ("speed", &["--session"]),
        ("none", &["--session", "--session"]),
        ("none", &["--session", "--verify-reuse", "--verify-reuse"]),
    ] {
        let out = work.build(opt).args(flags).output().unwrap();
        let error = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{opt} {flags:?} {out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        assert!(
            error.contains("--session") || error.contains("usage: anvl"),
            "{error}"
        );
        assert!(!work.output().try_exists().unwrap());
    }
}

fn frontend(row: &Value, counts: [usize; 6]) {
    for (key, expected) in [
        "checked",
        "reused",
        "compared",
        "ssa_verified",
        "ssa_reused",
        "ssa_compared",
    ]
    .into_iter()
    .zip(counts)
    {
        assert_eq!(row[key], expected, "{key}: {row}");
    }
}

fn package(row: Value, counts: [usize; 6], app: &Path, source: &str, name: &str) {
    assert_eq!(row["status"], "pass", "{row}");
    assert_eq!(row.get("error"), Some(&Value::Null));
    frontend(&row, counts);
    // A development package appends the exact source and linked worker to
    // the parent image. Read just the source to detect a stale package.
    let saved = app.with_file_name(name);
    assert!(!saved.try_exists().unwrap());
    fs::rename(app, &saved).unwrap();
    let mut file = fs::File::open(saved).unwrap();
    let parent = fs::metadata(CLI).unwrap().len();
    assert!(file.metadata().unwrap().len() > parent + source.len() as u64);
    file.seek(SeekFrom::Start(parent)).unwrap();
    let mut bytes = vec![0; source.len()];
    file.read_exact(&mut bytes).unwrap();
    assert_eq!(bytes, source.as_bytes());
}

#[test]
#[cfg_attr(not(anvl_native_sdk), ignore = "requires the pinned native SDK")]
fn verified_build_repackages_each_request_and_never_overwrites_output() {
    let work = Work::new();
    let src = work.0.join("main.anvl");
    let app = work.output();
    let mut child = work
        .build("none")
        .args(["--session", "--verify-reuse"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut request = |action: &str, exact: bool| {
        writeln!(child.stdin.as_mut().unwrap(), "{action}").unwrap();
        let mut line = String::new();
        assert_ne!(
            out.read_line(&mut line).unwrap(),
            0,
            "missing {action} response"
        );
        let row: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(row["mode"], "build", "{row}");
        assert_eq!(row["unchanged"], false, "{row}");
        assert_eq!(row["frontend_reused"], exact, "{row}");
        assert_eq!(row["link_reused"], false, "{row}");
        let [compiled, reused, compared] =
            ["codegen_compiled", "codegen_reused", "codegen_compared"].map(|key| {
                row[key]
                    .as_u64()
                    .unwrap_or_else(|| panic!("missing {key}: {row}"))
            });
        assert_eq!(compared, reused, "{row}");
        // Type errors precede code generation. Output collisions happen at packaging.
        let expected = if row["error"].as_str().is_some_and(|e| e.contains("T3001:")) {
            0
        } else {
            3
        };
        assert_eq!(compiled.checked_add(reused), Some(expected), "{row}");
        row
    };
    let cold = [3, 0, 0, 3, 0, 0];
    let first = request("fresh", false);
    assert_eq!(first["codegen_compiled"], 3, "{first}");
    package(first, cold, &app, SOURCE, "first");
    let repeat = request("run", true);
    assert_eq!(repeat["codegen_reused"], 3, "{repeat}");
    package(repeat, [0, 3, 3, 0, 3, 3], &app, SOURCE, "repeat");

    // Two untouched bodies, but only sibling's SSA still names the same inputs.
    let edited = SOURCE.replace("42_u8", "43_u8");
    fs::write(&src, &edited).unwrap();
    let changed = request("run", false);
    assert!(
        changed["codegen_compiled"].as_u64().unwrap() > 0,
        "{changed}"
    );
    package(changed, [1, 2, 2, 2, 1, 1], &app, &edited, "edited");

    fs::write(&src, edited.replace("43_u8", "false")).unwrap();
    let bad = request("run", false);
    assert_eq!(bad["status"], "incomplete", "{bad}");
    frontend(&bad, [1, 2, 2, 0, 0, 0]);
    assert!(
        bad["error"]
            .as_str()
            .unwrap()
            .contains("main.anvl:2:21: T3001:"),
        "{bad}"
    );
    assert!(!app.try_exists().unwrap());
    fs::write(&src, &edited).unwrap();
    let repaired = request("run", false);
    assert_eq!(repaired["codegen_compiled"], 3, "{repaired}");
    package(repaired, cold, &app, &edited, "repaired");

    fs::File::create_new(&app)
        .unwrap()
        .write_all(b"keep me")
        .unwrap();
    let collision = request("run", true);
    assert_eq!(collision["status"], "incomplete", "{collision}");
    frontend(&collision, [0, 3, 3, 0, 3, 3]);
    assert_eq!(collision["codegen_reused"], 3, "{collision}");
    assert!(
        collision["error"]
            .as_str()
            .unwrap()
            .contains("output already exists"),
        "{collision}"
    );
    assert_eq!(fs::read(&app).unwrap(), b"keep me");
    assert_eq!(child.wait().unwrap().code(), Some(1));
    assert!(out.fill_buf().unwrap().is_empty());
}

#[test]
#[cfg_attr(not(anvl_native_sdk), ignore = "requires the pinned native SDK")]
fn only_an_unchanged_successful_run_can_skip_the_linker() {
    let work = Work::new();
    let src = work.0.join("main.anvl");
    let app = work.output();
    let mut child = work
        .build("none")
        .arg("--session")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut request = |action: &str, reused: bool, error: Option<&str>| {
        writeln!(child.stdin.as_mut().unwrap(), "{action}").unwrap();
        let mut line = String::new();
        assert_ne!(out.read_line(&mut line).unwrap(), 0);
        let row: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(row["link_reused"], reused, "{row}");
        if let Some(message) = error {
            assert_eq!(row["status"], "incomplete", "{row}");
            assert!(row["error"].as_str().unwrap().contains(message), "{row}");
        } else {
            assert_eq!(row["status"], "pass", "{row}");
            assert!(row["error"].is_null(), "{row}");
        }
    };

    request("run", false, None);
    let cold = fs::read(&app).unwrap();
    // The output is untrusted after publication. Never read it back for reuse.
    fs::write(&app, b"occupied").unwrap();
    fs::rename(&app, work.0.join("tampered")).unwrap();
    request("run", true, None);
    assert!(fs::read(&app).unwrap() == cold);
    let result = Command::new(&app).output().unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"44\n");
    assert!(result.stderr.is_empty());
    fs::write(&app, b"occupied").unwrap();
    request("run", false, Some("output already exists"));
    assert_eq!(fs::read(&app).unwrap(), b"occupied");
    fs::rename(&app, work.0.join("collision")).unwrap();
    request("run", false, None);
    fs::rename(&app, work.0.join("recovered")).unwrap();
    request("fresh", false, None);
    assert!(fs::read(&app).unwrap() == cold);
    fs::rename(&app, work.0.join("fresh")).unwrap();

    // Trailing whitespace can leave identical object bytes.
    fs::write(&src, format!("{SOURCE}\n")).unwrap();
    request("run", false, None);
    fs::rename(&app, work.0.join("space")).unwrap();
    let edit = SOURCE.replace("42_u8", "43_u8");
    fs::write(&src, &edit).unwrap();
    request("run", false, None);
    fs::rename(&app, work.0.join("edited")).unwrap();
    request("run", true, None);
    let result = Command::new(&app).output().unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"45\n");
    assert!(result.stderr.is_empty());
    fs::rename(&app, work.0.join("edited-repeat")).unwrap();
    fs::write(&src, SOURCE.replace("42_u8", "false")).unwrap();
    request("run", false, Some("T3001:"));
    assert!(!app.try_exists().unwrap());
    fs::write(&src, edit).unwrap();
    request("run", false, None);
    assert!(fs::read(&app).unwrap() == fs::read(work.0.join("edited")).unwrap());
    assert_eq!(child.wait().unwrap().code(), Some(1));
    assert!(out.fill_buf().unwrap().is_empty());
}

#[test]
fn run_session_requires_exact_dev_options_and_respects_positional_arguments() {
    let work = Work::new();
    let src = work.0.join("main.anvl");
    for flags in [
        "--session",
        "--native --session",
        "--native --native-opt speed --session",
        "--native --llvm --session",
        "--native --llvm --native-opt none --session",
        "--compare-native --llvm --native-opt speed --session",
        "--native --llvm --native-opt speed --release --session",
        "--native --llvm --native-opt speed --session --verify-reuse --verify-reuse",
        "--native --llvm --session --",
        "--native --llvm --native-opt none --session --",
        "--compare-native --llvm --native-opt speed --session --",
        "--native --llvm --native-opt speed --release --session --",
        "--native --llvm --native-opt speed --session --verify-reuse --verify-reuse --",
        "--native --native-opt none --session --release",
        "--native --native-opt none --session --session",
    ] {
        let out = Command::new(CLI)
            .arg("run")
            .arg(&src)
            .args(flags.split_ascii_whitespace())
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{flags:?}: {out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        assert!(
            error.contains("usage: anvl") || error.contains("--session"),
            "{error}"
        );
    }
    fs::write(
        &src,
        "module main; fn main(s: text) -> usize !{panic} { text::byte_len(s) }",
    )
    .unwrap();
    let out = Command::new(CLI)
        .arg("run")
        .arg(src)
        .args(["--", "--session"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"9\n");
}

#[test]
#[cfg_attr(not(anvl_native_sdk), ignore = "requires the pinned native SDK")]
fn run_session_rechecks_edits_arguments_and_traps_and_verifies_hits() {
    let work = Work::new();
    let src = work.0.join("main.anvl");
    let with_arg = SOURCE
        .replace("main()", "main(x: u8)")
        .replace("sibling() }", "sibling() + x }");
    for verify in [false, true] {
        let mut cmd = Command::new(CLI);
        cmd.env_remove("ANVL_PROFILE_COMPILE")
            .arg("run")
            .arg(&src)
            .args(["--native", "--native-opt", "none", "--session"]);
        let answer = if verify {
            cmd.arg("--verify-reuse");
            fs::write(&src, SOURCE).unwrap();
            "44"
        } else {
            cmd.args(["--", "3"]);
            fs::write(&src, &with_arg).unwrap();
            "47"
        };
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let mut request = |action: &str, exact: bool, expected: Result<&str, &str>| {
            writeln!(child.stdin.as_mut().unwrap(), "{action}").unwrap();
            let mut line = String::new();
            assert_ne!(
                out.read_line(&mut line).unwrap(),
                0,
                "missing {action} response"
            );
            let row: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(row["mode"], "run", "{row}");
            assert_eq!(row["frontend_reused"], exact, "{row}");
            assert_eq!(row["link_reused"], exact && !verify, "{row}");
            match expected {
                Ok(value) => {
                    assert_eq!(row["status"], "pass", "{row}");
                    assert_eq!(row.get("error"), Some(&Value::Null), "{row}");
                    assert_eq!(row["output"], value, "{row}");
                }
                Err(message) => {
                    assert_eq!(row["status"], "incomplete", "{row}");
                    assert_eq!(row.get("output"), Some(&Value::Null), "{row}");
                    assert!(row["error"].as_str().unwrap().contains(message), "{row}");
                }
            }
            row
        };
        let cold = |row: Value| {
            frontend(&row, [3, 0, 0, 3, 0, 0]);
            assert_eq!(row["codegen_compiled"], 3, "{row}");
            assert_eq!(row["codegen_reused"], 0, "{row}");
        };
        cold(request("run", false, Ok(answer)));
        let hit = request("run", true, Ok(answer));
        frontend(&hit, if verify { [0, 3, 3, 0, 3, 3] } else { [0; 6] });
        assert_eq!(hit["codegen_compiled"], 0, "{hit}");
        assert_eq!(hit["codegen_reused"], 3, "{hit}");
        assert_eq!(hit["codegen_compared"], if verify { 3 } else { 0 }, "{hit}");

        if !verify {
            cold(request("fresh", false, Ok("47")));
            let edit = with_arg.replace("42_u8", "43_u8");
            fs::write(&src, &edit).unwrap();
            let changed = request("run", false, Ok("48"));
            assert!(
                changed["codegen_compiled"].as_u64().unwrap() > 0,
                "{changed}"
            );
            fs::write(&src, edit.replace("43_u8", "false")).unwrap();
            let bad = request("run", false, Err("main.anvl:2:21: T3001:"));
            assert_eq!(bad["codegen_compiled"], 0, "{bad}");
            assert_eq!(bad["codegen_reused"], 0, "{bad}");
            fs::write(&src, &edit).unwrap();
            cold(request("run", false, Ok("48")));

            // The fixed argument 3 must be admitted against the new signature.
            fs::write(&src, "module main; fn main(x: bool) -> bool { x }").unwrap();
            for _ in 0..2 {
                request(
                    "run",
                    false,
                    Err("argument admission failed: expected true or false"),
                );
            }
            fs::write(&src, edit.replace("43_u8", "251_u8")).unwrap();
            request("run", false, Err("program panicked: Overflow"));
            fs::write(&src, &edit).unwrap();
            cold(request("run", false, Ok("48")));
        }
        assert_eq!(
            child.wait().unwrap().code(),
            Some(if verify { 0 } else { 1 })
        );
        assert!(out.fill_buf().unwrap().is_empty());
    }
}

#[test]
#[cfg_attr(
    not(all(anvl_native_sdk, anvl_llvm_sdk)),
    ignore = "requires the pinned native and LLVM SDKs"
)]
fn llvm_run_session_reuses_only_the_last_exact_object_and_always_runs() {
    let work = Work::new();
    let src = work.0.join("main.anvl");
    let profile = work.0.join("stages");
    let original = SOURCE
        .replace("main()", "main(x: u8)")
        .replace("sibling() }", "sibling() + x }");
    let edit = original.replace("42_u8", "43_u8");
    for verify in [false, true] {
        fs::write(&src, &original).unwrap();
        let mut cmd = Command::new(CLI);
        cmd.arg("run")
            .arg(&src)
            .args(["--native", "--llvm", "--native-opt", "speed", "--session"]);
        if verify {
            cmd.arg("--verify-reuse");
        }
        let mut child = cmd
            .args(["--", "3"])
            .env("ANVL_PROFILE_COMPILE", "1")
            .stderr(fs::File::create(&profile).unwrap())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let mut request = |action: &str, hit: bool, expected: Result<&str, &str>| {
            writeln!(child.stdin.as_mut().unwrap(), "{action}").unwrap();
            let mut line = String::new();
            assert_ne!(
                reader.read_line(&mut line).unwrap(),
                0,
                "missing {action} response"
            );
            let row: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(row["mode"], "run", "{row}");
            assert_eq!(row["frontend_reused"], hit, "{row}");
            assert_eq!(row["link_reused"], hit && !verify, "{row}");
            for key in ["codegen_compiled", "codegen_reused", "codegen_compared"] {
                assert_eq!(row[key], 0, "{key}: {row}");
            }
            match expected {
                Ok(answer) => {
                    assert_eq!(row["status"], "pass", "{row}");
                    assert_eq!(row.get("error"), Some(&Value::Null), "{row}");
                    assert_eq!(row["output"], answer, "{row}");
                    assert_eq!(row["llvm_object_reused"], hit && !verify, "{row}");
                    assert_eq!(row["llvm_object_compared"], hit && verify, "{row}");
                }
                Err(reason) => {
                    assert_eq!(row["status"], "incomplete", "{row}");
                    assert_eq!(row.get("output"), Some(&Value::Null), "{row}");
                    assert!(row["error"].as_str().unwrap().contains(reason), "{row}");
                }
            }
            row
        };
        frontend(&request("run", false, Ok("47")), [3, 0, 0, 3, 0, 0]);
        let cold_bytes = fs::metadata(&profile).unwrap().len() as usize;
        let hit = request("run", true, Ok("47"));
        frontend(&hit, if verify { [0, 3, 3, 0, 3, 3] } else { [0; 6] });
        if !verify {
            fs::write(&src, &edit).unwrap();
            request("run", false, Ok("48"));
            frontend(&request("fresh", false, Ok("48")), [3, 0, 0, 3, 0, 0]);
            // Equal machine code is insufficient when source bytes changed.
            fs::write(&src, format!("{edit}\n")).unwrap();
            request("run", false, Ok("48"));
            fs::write(&src, edit.replace("43_u8", "false")).unwrap();
            request("run", false, Err("main.anvl:2:21: T3001:"));
            fs::write(&src, format!("{edit}\n")).unwrap();
            frontend(&request("run", false, Ok("48")), [3, 0, 0, 3, 0, 0]);
            // 251 + 2 + 3 is one above u8::MAX.
            fs::write(&src, edit.replace("43_u8", "251_u8")).unwrap();
            request("run", false, Err("program panicked: Overflow"));
            fs::write(&src, format!("{edit}\n")).unwrap();
            frontend(&request("run", false, Ok("48")), [3, 0, 0, 3, 0, 0]);
        }
        assert_eq!(
            child.wait().unwrap().code(),
            Some(if verify { 0 } else { 1 })
        );
        assert!(reader.fill_buf().unwrap().is_empty());
        // A hit must still authenticate and execute a fresh isolated worker.
        let report = fs::read_to_string(&profile).unwrap();
        let compiled = if verify {
            &report[cold_bytes..]
        } else {
            report.as_str()
        };
        assert!(compiled.contains("compile stage: LLVM"), "{report}");
        assert!(!report.contains("compile stage: Cranelift"), "{report}");
        for stage in ["native SDK verification", "native child"] {
            assert_eq!(
                report.matches(&format!("compile stage: {stage}:")).count(),
                if verify { 2 } else { 8 },
                "{report}"
            );
        }
    }
}
