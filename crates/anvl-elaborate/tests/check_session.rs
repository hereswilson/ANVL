#![cfg(feature = "cli")]

use serde_json::Value;
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdout, Command, Stdio},
};

fn session(path: &Path, verify: bool) -> (Child, BufReader<ChildStdout>) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_anvl"));
    cmd.arg("check").arg(path).arg("--session");
    if verify {
        cmd.arg("--verify-reuse");
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let out = BufReader::new(child.stdout.take().unwrap());
    (child, out)
}

fn request(child: &mut Child, out: &mut BufReader<ChildStdout>, action: &str) -> Value {
    writeln!(child.stdin.as_mut().unwrap(), "{action}").unwrap();
    let mut line = String::new();
    assert_ne!(
        out.read_line(&mut line).unwrap(),
        0,
        "missing {action} response"
    );
    let row: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(row["mode"], "check");
    row
}

fn pass(row: Value, unchanged: bool, counts: [usize; 6]) {
    assert_eq!(row["status"], "pass", "{row}");
    assert_eq!(row["unchanged"], unchanged);
    assert_eq!(row.get("error"), Some(&Value::Null));
    for (key, n) in [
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
        assert_eq!(row[key], n, "{key}: {row}");
    }
}

#[test]
fn header_edit_rechecks_calls_and_values_but_keeps_the_independent_body() {
    let path = std::env::temp_dir().join(format!("anvl-header-{}.anvl", std::process::id()));
    let base = "module main; pub fn f(read x:u8)->u8 !{     } { x }
        fn independent()->u8 !{} { 7_u8 }
        fn direct()->u8 !{panic} { f(independent()) }
        fn main()->u8 !{panic} { let g=f; g(direct()) }";
    fs::File::create_new(&path).unwrap();
    for verify in [false, true] {
        let (mut child, mut out) = session(&path, verify);
        for (src, hits) in [
            (base.to_owned(), 0),
            (base.replace("read", "take"), 1),
            (base.to_owned(), 1),
            (base.replace("!{     }", "!{panic}"), 1),
            (
                base.replace("!{     }", "!{panic,alloc}")
                    .replace("!{panic}", "!{panic,alloc}"),
                0,
            ),
        ] {
            fs::write(&path, src).unwrap();
            let row = request(&mut child, &mut out, "run");
            assert_eq!(row["status"], "pass", "{row}");
            assert_eq!(row["checked"], 4 - hits, "{row}");
            assert_eq!(row["reused"], hits, "{row}");
            assert_eq!(row["compared"], if verify { hits } else { 0 });
        }
        pass(
            request(&mut child, &mut out, "fresh"),
            false,
            [4, 0, 0, 4, 0, 0],
        );
        assert!(child.wait().unwrap().success());
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn edit_rechecks_call_targets_and_forgets_the_snapshot_after_failure() {
    let path = std::env::temp_dir().join(format!("anvl-session-{}.anvl", std::process::id()));
    let text = "module main; fn leaf()->u8 { 3_u8 } fn sibling()->u8 { 2_u8 } fn main()->u8 !{panic} { leaf()+sibling() }";
    let edited = text.replace("3_u8", "6_u8");
    let cold = [3, 0, 0, 3, 0, 0];
    fs::File::create_new(&path).unwrap();
    for verify in [false, true] {
        fs::write(&path, text).unwrap();
        let (mut child, mut out) = session(&path, verify);
        let mut run = |action: &str| request(&mut child, &mut out, action);
        pass(run("run"), false, cold);
        pass(
            run("run"),
            true,
            if verify { [0, 3, 3, 0, 3, 3] } else { [0; 6] },
        );
        // Same offsets: two untouched bodies' source facts survive, but main's SSA
        // names a changed callee. Only sibling's verification can hit.
        fs::write(&path, &edited).unwrap();
        let v = usize::from(verify);
        pass(run("run"), false, [1, 2, 2 * v, 2, 1, v]);
        pass(run("fresh"), false, cold);

        fs::write(
            &path,
            "module main;\nfn main() -> u32 !{panic} {\n    true + 1_u32\n}\n",
        )
        .unwrap();
        let error = run("run");
        assert_eq!(error["status"], "incomplete");
        assert_eq!(error["unchanged"], false);
        assert!(
            error["error"]
                .as_str()
                .unwrap()
                .contains(":3:5: T3001: Actual type does not equal expected type."),
            "{error}"
        );
        fs::write(&path, &edited).unwrap();
        pass(run("run"), false, cold);
        assert!(
            !child.wait().unwrap().success(),
            "repair must not hide the earlier error"
        );
    }
    fs::remove_file(&path).unwrap();
}

#[test]
fn a_session_covers_functions_that_main_does_not_reach() {
    let path = std::env::temp_dir().join(format!("anvl-unreached-{}.anvl", std::process::id()));
    // The compiler cannot build `pick` yet.
    let broken = "module main;
fn identity<T>(take value: T) -> T { take value }
fn full() -> text !{alloc} { text::clone(\"a\") }
fn pick(first: bool) -> bool !{alloc} {
    let a = full();
    let b = full();
    (if first { a } else { b }) == \"a\"
}
fn main() -> u8 { identity(3_u8) }
";
    fs::write(&path, broken).unwrap();
    let (mut child, mut out) = session(&path, false);
    let row = request(&mut child, &mut out, "run");
    assert_eq!(row["status"], "incomplete", "{row}");
    let error = row["error"].as_str().unwrap();
    assert!(error.contains(":4:4: CLI0001: "), "{error}");
    assert!(error.contains("`pick`"), "{error}");
    fs::write(&path, broken.replace("(if first { a } else { b })", "a")).unwrap();
    assert_eq!(request(&mut child, &mut out, "run")["status"], "pass");
    drop(child.stdin.take());
    child.wait().unwrap();
    fs::remove_file(&path).unwrap();
}

#[test]
fn repeats_preserve_generic_diagnostics_and_only_exact_forms_opt_in() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/basics/generics/01_identity_u32.anvl");
    let (mut child, mut out) = session(&file, false);
    for unchanged in [false, true] {
        let row = request(&mut child, &mut out, "run");
        assert_eq!(row["status"], "pass", "{row}");
        assert_eq!(row["unchanged"], unchanged);
    }
    let done = child.wait_with_output().unwrap();
    assert!(done.status.success());
    assert_eq!(
        String::from_utf8(done.stderr)
            .unwrap()
            .lines()
            .filter(|line| *line == "generic copies: id: 1")
            .count(),
        2
    );
    for extra in [
        ["--session", "--json"],
        ["--verify-reuse", "--session"],
        ["--session", "--session"],
    ] {
        let bad = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("check")
            .arg(&file)
            .args(extra)
            .output()
            .unwrap();
        assert!(!bad.status.success());
        assert!(bad.stdout.is_empty());
    }
}

#[test]
fn invalid_lines_are_one_failure_each_and_empty_input_is_not_a_pass() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/basics/generics/01_identity_u32.anvl");
    let (mut empty, _) = session(&path, false);
    assert!(!empty.wait().unwrap().success());
    let (mut child, mut out) = session(&path, false);
    for action in ["", "run ", "rún", &"x".repeat(4096)] {
        let row = request(&mut child, &mut out, action);
        assert_eq!(row["status"], "incomplete");
        assert!(
            row["error"]
                .as_str()
                .unwrap()
                .contains("expected run or fresh")
        );
    }
    assert_eq!(request(&mut child, &mut out, "run")["status"], "pass");
    assert!(!child.wait().unwrap().success());
}

// Large enough to exercise the ordered worker merge on multicore hosts.
#[test]
fn resident_worker_merge_keeps_unedited_siblings_and_the_serial_diagnostic() {
    let path = std::env::temp_dir().join(format!("anvl-merge-{}.anvl", std::process::id()));
    use std::fmt::Write as _;
    let mut source = String::from("module main;\n");
    for i in 0..32 {
        writeln!(source, "fn f{i}()->u8 !{{panic}} {{\n    1_u8 + 1_u8\n}}").unwrap();
    }
    let calls = (0..32)
        .map(|i| format!("f{i}()"))
        .collect::<Vec<_>>()
        .join("+");
    writeln!(source, "fn main()->u8 !{{panic}} {{ {calls} }}").unwrap();
    fs::File::create_new(&path)
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let (mut child, mut out) = session(&path, true);
    pass(
        request(&mut child, &mut out, "run"),
        false,
        [33, 0, 0, 33, 0, 0],
    );

    // Same-width changes invalidate one body and its caller's SSA.
    let edited = source.replacen("1_u8", "2_u8", 1);
    fs::write(&path, &edited).unwrap();
    pass(
        request(&mut child, &mut out, "run"),
        false,
        [1, 32, 32, 2, 31, 31],
    );

    fs::write(&path, edited.replace("2_u8", "true")).unwrap();
    let row = request(&mut child, &mut out, "run");
    assert_eq!(row["status"], "incomplete");
    let error = row["error"].as_str().unwrap();
    assert!(
        error.contains(":3:5: T3001: Actual type does not equal expected type."),
        "{error}"
    );
    assert!(!child.wait().unwrap().success());
    let serial = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("check")
        .arg(&path)
        .args(["--workers", "1"])
        .output()
        .unwrap();
    assert!(!serial.status.success());
    let expected = format!("anvl: {error}");
    assert!(
        String::from_utf8(serial.stderr)
            .unwrap()
            .lines()
            .any(|line| line == expected)
    );
    fs::remove_file(path).unwrap();
}
