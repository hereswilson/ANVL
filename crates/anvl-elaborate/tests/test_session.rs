#![cfg(feature = "cli")]

use serde_json::Value;
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, ChildStdout, Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

struct Session {
    dir: PathBuf,
    child: Child,
    output: BufReader<ChildStdout>,
}

impl Session {
    fn start(path: &str, verify: bool) -> Self {
        // Two threads can read the same time, so number the directories too.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let tag = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "anvl session {} {tag} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_anvl"));
        command.current_dir(&dir).args(["test", path, "--session"]);
        if verify {
            command.arg("--verify-reuse");
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Self { dir, child, output }
    }

    fn request(&mut self, command: &str, status: &str, counts: [usize; 3]) -> Value {
        writeln!(self.child.stdin.as_mut().unwrap(), "{command}").unwrap();
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        let report: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(report["mode"], "test", "{report}");
        assert_eq!(report["status"], status, "{report}");
        for (field, n) in ["executed", "reused", "compared"].into_iter().zip(counts) {
            assert_eq!(report[field], n, "{report}");
        }
        report
    }

    fn finish(&mut self, success: bool) {
        drop(self.child.stdin.take());
        assert_eq!(self.child.wait().unwrap().code(), Some(i32::from(!success)));
        assert!(self.output.fill_buf().unwrap().is_empty());
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

const PASS: &str = "module main;\nfn main() -> bool !{} { true }\n";

#[test]
fn helper_edit_invalidates_the_unchanged_caller_and_preserves_the_unrelated_pass() {
    let mut s = Session::start(".", false);
    let a = s.dir.join("a_test.anvl");
    let b = s.dir.join("b_test.anvl");
    let good = "module main;\nfn helper() -> u8 !{} { 1_u8 }\nfn main() -> bool !{panic} { assert(helper() == 1_u8); true }\n";
    fs::write(&a, good).unwrap();
    fs::write(&b, PASS).unwrap();
    s.request("run", "pass", [2, 0, 0]);
    let warm = s.request("run", "pass", [0, 2, 0]);
    assert_eq!(warm["passed"], 2);
    fs::write(&a, good.replacen("1_u8", "2_u8", 1)).unwrap();
    for _ in 0..2 {
        let bad = s.request("run", "fail", [1, 1, 0]);
        assert_eq!(bad["planned"], 2);
        assert_eq!(bad["passed"], 1);
        assert_eq!(bad["failed"], 1);
        let rows = &bad["results"];
        assert_eq!(rows[0]["file"], "a_test.anvl");
        assert_eq!(rows[0]["status"], "fail");
        assert_eq!(rows[0]["reused"], false);
        assert_eq!(rows[0]["witness"]["payload"], "AssertionFailed");
        assert_eq!(rows[1]["file"], "b_test.anvl");
        assert_eq!(rows[1]["status"], "pass");
        assert_eq!(rows[1]["reused"], true);
    }
    fs::write(&a, good).unwrap();
    s.request("run", "pass", [1, 1, 0]);
    fs::rename(&b, s.dir.join("c_test.anvl")).unwrap();
    let moved = s.request("run", "pass", [1, 1, 0]);
    assert_eq!(moved["results"][1]["file"], "c_test.anvl");
    assert_eq!(moved["results"][1]["reused"], false);
    fs::remove_file(&a).unwrap();
    let one = s.request("run", "pass", [0, 1, 0]);
    assert_eq!(one["planned"], 1);
    fs::write(&a, good).unwrap();
    s.request("run", "pass", [1, 1, 0]);
    s.finish(false);
}

#[test]
fn explicit_file_compares_every_hit_and_fresh_resets_history() {
    let mut s = Session::start("plain.anvl", true);
    let path = s.dir.join("plain.anvl");
    fs::write(&path, PASS).unwrap();
    s.request("run", "pass", [1, 0, 0]);
    let hit = s.request("run", "pass", [1, 1, 1]);
    assert_eq!(hit["results"][0]["reused"], true);
    s.request("fresh", "pass", [1, 0, 0]);
    s.request("run", "pass", [1, 1, 1]);
    fs::write(&path, format!("{PASS}// same answer\n")).unwrap();
    s.request("run", "pass", [1, 0, 0]);
    s.finish(true);
}

#[test]
fn bad_signature_is_incomplete_and_repair_requires_execution() {
    let mut s = Session::start("plain.anvl", false);
    let path = s.dir.join("plain.anvl");
    fs::write(&path, PASS).unwrap();
    s.request("run", "pass", [1, 0, 0]);
    fs::write(&path, "module main;\nfn main() -> u8 !{} { 1_u8 }\n").unwrap();
    let bad = s.request("run", "incomplete", [0, 0, 0]);
    assert_eq!(bad["incomplete_files"], 1);
    assert!(
        bad["results"][0]["error"]
            .as_str()
            .unwrap()
            .contains("main() -> bool")
    );
    fs::write(&path, PASS).unwrap();
    s.request("run", "pass", [1, 0, 0]);
    s.finish(false);
}

#[test]
fn external_import_is_incomplete_and_invalidates_the_suite() {
    let mut s = Session::start(".", false);
    fs::write(s.dir.join("a_test.anvl"), PASS).unwrap();
    s.request("run", "pass", [1, 0, 0]);
    let other = s.dir.join("b_test.anvl");
    fs::write(
        &other,
        "module main;\nuse digits::is_digit;\nfn main() -> bool !{} { true }\n",
    )
    .unwrap();
    let bad = s.request("run", "incomplete", [0, 1, 0]);
    let error = bad["results"][1]["error"].as_str().unwrap();
    assert!(
        error.contains("CLI0001") && error.contains("Module `digits` was not supplied."),
        "{error}"
    );
    fs::write(&other, PASS).unwrap();
    s.request("run", "pass", [2, 0, 0]);
    s.finish(false);
}
