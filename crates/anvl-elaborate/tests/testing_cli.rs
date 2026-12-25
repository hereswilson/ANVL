#![cfg(feature = "cli")]

use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

struct Suite(PathBuf);

impl Suite {
    fn new() -> Self {
        // Two threads can read the same time, so number the directories too.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let tag = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "anvl test {} {tag} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn put(&self, path: &str, main: &str) {
        fs::write(self.0.join(path), format!("module main;\nfn main{main}\n")).unwrap();
    }

    fn call(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_anvl"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn report(&self, args: &[&str], mode: &str, status: &str) -> Value {
        let out = self.call(&[args, &["--json"]].concat());
        assert_eq!(
            out.status.code(),
            Some(i32::from(status != "pass")),
            "{args:?} {out:?}"
        );
        if status == "pass" {
            assert!(out.stderr.is_empty(), "{args:?} {out:?}");
        }
        let record: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(record["version"], 1, "{record}");
        assert_eq!(record["mode"], mode, "{record}");
        assert_eq!(record["status"], status, "{record}");
        if args[1].ends_with(".anvl") {
            assert_eq!(record["results"].as_array().unwrap().len(), 1);
            let row = &record["results"][0];
            assert_eq!(row["file"], args[1], "{record}");
            assert_eq!(row["status"], status);
            assert_eq!(row["passed"], record["passed"]);
            assert_eq!(row["failed"], record["failed"]);
        }
        if status != "incomplete" {
            assert_eq!(record["incomplete_files"], 0);
            assert_eq!(
                record["passed"].as_u64().unwrap() + record["failed"].as_u64().unwrap(),
                record["planned"]
            );
        }
        record
    }

    fn rejects(&self, args: &[&str], hint: &str) {
        let out = self.call(args);
        assert_eq!(out.status.code(), Some(1), "{args:?} {out:?}");
        assert!(out.stdout.is_empty(), "{args:?} {out:?}");
        let diagnostic = String::from_utf8(out.stderr).unwrap();
        assert!(diagnostic.contains(hint), "{args:?} {diagnostic}");
        assert!(!diagnostic.contains("executed sentinel"), "{diagnostic}");
    }
}

impl Drop for Suite {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

const UNIT: &str = "() -> bool !{panic} { assert(2_u8 == 2_u8); true }";
const BYTE: &str = "(x: u8) -> bool !{} { x != 253_u8 }";

#[test]
fn sorted_immediate_discovery_runs_after_failure_and_filters_before_compilation() {
    let suite = Suite::new();
    suite.put("z_test.anvl", UNIT);
    suite.put("b_test.anvl", "() -> bool !{panic} { assert(false); true }");
    suite.put("a_test.anvl", "() -> bool !{} { false }");
    suite.put("c_test.anvl", r#"() -> bool !{panic} { panic("witness") }"#);
    suite.put("plain.anvl", UNIT);
    fs::create_dir(suite.0.join("nested_test.anvl")).unwrap();
    suite.put("nested_test.anvl/bad_test.anvl", "() -> u8 !{} { 1_u8 }");

    let report = suite.report(&["test", "."], "test", "fail");
    assert_eq!(report["planned"], 4);
    let files = report["results"].as_array().unwrap();
    assert_eq!(files.len(), 4);
    for (row, (file, status)) in files.iter().zip([
        ("a_test.anvl", "fail"),
        ("b_test.anvl", "fail"),
        ("c_test.anvl", "fail"),
        ("z_test.anvl", "pass"),
    ]) {
        assert_eq!(row["file"], file);
        assert_eq!(row["status"], status);
    }
    assert_eq!(files[0]["witness"]["kind"], "false");
    assert_eq!(files[1]["witness"]["kind"], "panic");
    assert_eq!(files[1]["witness"]["payload"], "AssertionFailed");
    assert_eq!(files[2]["witness"]["kind"], "panic");
    assert_eq!(files[2]["witness"]["payload"], r#"Explicit("witness")"#);
    fs::write(suite.0.join("broken_test.anvl"), "module main; fn").unwrap();
    let broken = suite.report(&["test", "."], "test", "incomplete");
    assert_eq!(broken["incomplete_files"], 1);
    assert_eq!(broken["failed"], 3);
    assert_eq!(broken["passed"], 1);
    assert_eq!(broken["results"][2]["file"], "broken_test.anvl");
    assert!(broken["results"][2]["error"].is_string());
    let filtered = suite.report(&["test", ".", "--filter", "z_t"], "test", "pass");
    assert_eq!(filtered["planned"], 1);
    assert_eq!(filtered["results"][0]["file"], "z_test.anvl");
    assert_eq!(
        suite.report(&["test", "plain.anvl"], "test", "pass")["planned"],
        1
    );
    suite.rejects(&["test", ".", "--filter", "absent"], "no matching");
}

#[test]
fn page_example_asserts_that_a_partial_page_counts() {
    let suite = Suite::new();
    let source = include_str!("../../../examples/testing/pages_test.anvl");
    let path = suite.0.join("pages_test.anvl");
    fs::write(&path, source).unwrap();
    let args = ["test", "."];
    assert_eq!(suite.report(&args, "test", "pass")["passed"], 1);
    let rounded_down = source.replace("bytes / 16_u8 + partial", "bytes / 16_u8");
    assert_ne!(rounded_down, source);
    fs::write(path, rounded_down).unwrap();
    let failed = suite.report(&args, "test", "fail");
    assert_eq!(failed["failed"], 1);
    assert_eq!(
        failed["results"][0]["witness"]["payload"],
        "AssertionFailed"
    );
}

#[test]
fn seeded_byte_example_shrinks_and_replays_a_missing_bit() {
    let suite = Suite::new();
    let source = include_str!("../../../examples/testing/byte_property.anvl");
    let path = suite.0.join("p.anvl");
    fs::write(&path, source).unwrap();
    let args = ["test", "p.anvl", "--property", "--seed", "17"];
    let first = suite.report(&args, "property", "pass");
    assert_eq!(first["seed"], 17);
    assert_eq!(first["planned"], 32);
    let again = suite.report(&args, "property", "pass");
    assert_eq!(again, first);
    let changed = suite.report(
        &["test", "p.anvl", "--property", "--seed", "18"],
        "property",
        "pass",
    );
    assert_eq!(changed["seed"], 18);
    let verify = ["verify", "p.anvl"];
    assert_eq!(suite.report(&verify, "verify", "pass")["passed"], 256);
    let missing_bit = source.replace("byte & 15_u8", "byte & 7_u8");
    assert_ne!(missing_bit, source);
    fs::write(path, missing_bit).unwrap();
    let failed = suite.report(&args, "property", "fail");
    let witness = &failed["results"][0]["witness"];
    assert_eq!(witness["kind"], "false");
    assert_eq!(witness["original"], "127");
    assert_eq!(witness["minimal"], "8");
    let replay = ["test", "p.anvl", "--property", "--replay", "8"];
    assert_eq!(witness["replay_args"], json!(&replay[2..]));
    assert_eq!(suite.report(&replay, "property", "fail")["failed"], 1);
    // Exactly half of all bytes have bit 3 set.
    let exhaustive = suite.report(&verify, "verify", "fail");
    assert_eq!(exhaustive["passed"], 128);
    assert_eq!(exhaustive["failed"], 128);
    assert_eq!(exhaustive["results"][0]["witness"]["minimal"], "8");
}

#[test]
fn shrink_preserves_the_panic_payload_and_replay_runs_only_one_argument() {
    let suite = Suite::new();
    // Byte 2 fails by returning false. Byte 3 panics with a different payload.
    // Byte 43 is the first matching panic, even though 44..126 pass.
    suite.put("p.anvl", r#"(x: u8) -> bool !{panic} { if x == 3_u8 { panic("other") } else { if x == 43_u8 || x >= 127_u8 { panic("target") } else { x != 2_u8 } } }"#);
    let args = ["test", "p.anvl", "--property", "--seed", "17"];
    let failed = suite.report(&args, "property", "fail");
    let f = &failed["results"][0]["witness"];
    assert_eq!(f["kind"], "panic");
    assert_eq!(f["payload"], r#"Explicit("target")"#);
    assert_eq!(f["original"], "127");
    assert_eq!(f["minimal"], "43");
    let replay = ["test", "p.anvl", "--property", "--replay", "43"];
    assert_eq!(f["replay_args"], json!(&replay[2..]));
    let retried = suite.report(&replay, "property", "fail");
    assert_eq!(retried["planned"], 1);
    assert_eq!(retried["replay"], true);
    assert_eq!(retried["results"][0]["witness"]["payload"], f["payload"]);
    let good = suite.report(
        &["test", "p.anvl", "--property", "--replay", "44"],
        "property",
        "pass",
    );
    assert_eq!(good["replay"], true);
    assert_eq!(good["planned"], 1);
    let human = suite.call(&args);
    assert_eq!(human.status.code(), Some(1));
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&human.stdout),
        String::from_utf8_lossy(&human.stderr)
    );
    assert!(
        text.contains("target")
            && text.contains("127")
            && text.contains(&replay[2..].join(" "))
            && text.contains("minimal=\"43\""),
        "{text}"
    );
}

#[test]
fn finite_verification_includes_253_and_is_not_a_sample() {
    let suite = Suite::new();
    suite.put("p.anvl", "(x: u8) -> bool !{} { x <= 255_u8 }");
    let args = ["verify", "p.anvl"];
    let complete = suite.report(&args, "verify", "pass");
    assert_eq!(complete["domain"], "all u8 values 0..255");
    assert_eq!(complete["planned"], 256);
    suite.put("p.anvl", BYTE);
    let missed = suite.report(&args, "verify", "fail");
    assert_eq!(missed["planned"], 256);
    assert_eq!(missed["failed"], 1);
    assert_eq!(missed["results"][0]["witness"]["kind"], "false");
    assert_eq!(missed["results"][0]["witness"]["original"], "253");
    assert_eq!(missed["results"][0]["witness"]["minimal"], "253");
    suite.put("p.anvl", "(x: u8) -> bool !{} { x != 0_u8 }");
    let zero = suite.report(&["test", "p.anvl", "--property"], "property", "fail");
    assert_eq!(zero["results"][0]["witness"]["minimal"], "0");
}

#[test]
fn breadth_first_checks_empty_and_shortest_in_supplied_alphabet_order() {
    let suite = Suite::new();
    // A DFS could reach DDD first. Lexicographic sorting could report FD before WF.
    suite.put(
        "trace.anvl",
        r#"(trace: text) -> bool !{} { trace != "DDD" && trace != "WF" && trace != "FD" }"#,
    );
    let args = ["test", "trace.anvl", "--model", "DWFU", "--depth", "3"];
    let failed = suite.report(&args, "model", "fail");
    assert_eq!(failed["depth"], 3);
    assert_eq!(failed["alphabet"], "DWFU");
    assert_eq!(failed["planned"], 85);
    assert_eq!(failed["failed"], 3);
    assert_eq!(failed["results"][0]["witness"]["minimal"], "WF");
    let replay = [args.as_slice(), &["--replay", "WF"]].concat();
    assert_eq!(
        failed["results"][0]["witness"]["replay_args"],
        json!(&replay[2..])
    );
    let retry = suite.report(&replay, "model", "fail");
    assert_eq!(retry["planned"], 1);
    assert_eq!(retry["replay"], true);
    assert_eq!(retry["results"][0]["witness"]["original"], "WF");
    suite.put("trace.anvl", r#"(trace: text) -> bool !{} { trace != "" }"#);
    let empty = suite.report(&args, "model", "fail");
    assert_eq!(empty["planned"], 85);
    assert_eq!(empty["failed"], 1);
    assert_eq!(empty["results"][0]["witness"]["minimal"], "");
    let empty_retry = suite.report(
        &[args.as_slice(), &["--replay", ""]].concat(),
        "model",
        "fail",
    );
    assert_eq!(empty_retry["planned"], 1);
    assert_eq!(empty_retry["replay"], true);
    suite.put(
        "trace.anvl",
        r#"(trace: text) -> bool !{} { trace != "DDDD" }"#,
    );
    assert_eq!(suite.report(&args, "model", "pass")["planned"], 85);
}

#[test]
fn empty_discovery_and_wrong_signatures_cannot_pass() {
    let suite = Suite::new();
    suite.put("plain.anvl", UNIT);
    suite.rejects(&["test", "."], "no matching");
    suite.put("wrong.anvl", "() -> u8 !{} { 1_u8 }");
    for (args, mode, signature) in [
        (vec!["test", "wrong.anvl"], "test", "main() -> bool"),
        (
            vec!["verify", "wrong.anvl"],
            "verify",
            "main(x: u8) -> bool",
        ),
        (
            vec!["test", "wrong.anvl", "--property"],
            "property",
            "main(x: u8) -> bool",
        ),
        (
            vec!["test", "wrong.anvl", "--model", "AB", "--depth", "1"],
            "model",
            "main(trace: text) -> bool",
        ),
    ] {
        if mode != "test" {
            suite.put("wrong.anvl", "(x: u16) -> bool !{} { x != 256_u16 }");
        }
        let r = suite.report(&args, mode, "incomplete");
        assert_eq!(r["incomplete_files"], 1);
        assert!(
            r["results"][0]["error"]
                .as_str()
                .unwrap()
                .contains(signature),
            "{r}"
        );
    }
}

#[test]
fn frame_stop_does_not_erase_the_first_failure_or_claim_a_minimum() {
    let suite = Suite::new();
    // A finite call tree exceeds the frame limit well before the transition budget.
    fs::write(
        suite.0.join("stop.anvl"),
        r#"module main;
fn descend(n: u32) -> bool !{panic} {
    if n == 0_u32 { true } else { !descend(n - 1_u32) }
}
fn main(x: u8) -> bool !{panic} {
    if x == 1_u8 { descend(20000_u32) } else { x != 0_u8 }
}
"#,
    )
    .unwrap();
    let control = suite.report(
        &["test", "stop.anvl", "--property", "--replay", "2"],
        "property",
        "pass",
    );
    assert_eq!(control["planned"], 1);
    let stopped = suite.report(&["verify", "stop.anvl"], "verify", "incomplete");
    assert_eq!(stopped["planned"], 256);
    assert_eq!(stopped["passed"], 0);
    assert_eq!(stopped["failed"], 1);
    assert_eq!(stopped["incomplete_files"], 1);
    let row = &stopped["results"][0];
    assert_eq!(row["witness"]["original"], "0");
    assert_eq!(row["witness"]["kind"], "false");
    assert_eq!(row["witness"].get("minimal"), Some(&Value::Null));
    assert_eq!(row["shrink_checks"], 0);
    let diagnostic = row["error"].as_str().unwrap();
    assert!(
        diagnostic.contains("input \"1\"")
            && diagnostic.contains("anvl run")
            && diagnostic.contains("--frames"),
        "{stopped}"
    );
    assert!(
        diagnostic.contains("reference engine hit Frames"),
        "{stopped}"
    );
    assert!(
        diagnostic.contains("checked SSA engine hit Frames"),
        "{stopped}"
    );
}

#[test]
fn flags_and_search_size_are_checked_before_evaluation() {
    let suite = Suite::new();
    suite.put(
        "b.anvl",
        r#"(x: u8) -> bool !{panic} { panic("executed sentinel") }"#,
    );
    suite.put(
        "m.anvl",
        r#"(trace: text) -> bool !{panic} { panic("executed sentinel") }"#,
    );
    suite.rejects(&["test", "b.anvl", "--unknown"], "--unknown");
    suite.rejects(&["test", "b.anvl", "--property", "--seed", "-1"], "--seed");
    suite.rejects(
        &["test", "b.anvl", "--property", "--replay", "256"],
        "--replay",
    );
    suite.rejects(
        &[
            "test",
            "b.anvl",
            "--property",
            "--model",
            "AB",
            "--depth",
            "2",
        ],
        "--model",
    );
    suite.rejects(&["verify", "b.anvl", "--seed", "1"], "verify accepts only");
    suite.rejects(&["test", "b.anvl", "--frames", "1"], "--frames");
    suite.rejects(&["test", ".", "--property"], "regular .anvl file");
    suite.rejects(
        &[
            "test", "m.anvl", "--model", "AB", "--depth", "8", "--replay", "A",
        ],
        "256",
    );
    suite.rejects(&["test", "m.anvl", "--model", "AB", "--depth", "8"], "256"); // 511
    suite.rejects(
        &["test", "m.anvl", "--model", "A", "--depth", "9"],
        "--depth",
    );
    suite.rejects(
        &["test", "m.anvl", "--model", "A", "--depth", "0"],
        "--depth",
    );
    for alphabet in ["", "AA", "A1", "Å"] {
        suite.rejects(
            &["test", "m.anvl", "--model", alphabet, "--depth", "2"],
            "distinct ASCII letters",
        );
    }
    for witness in ["AAA", "C"] {
        suite.rejects(
            &[
                "test", "m.anvl", "--model", "AB", "--depth", "2", "--replay", witness,
            ],
            "--replay",
        );
    }
    suite.put("m.anvl", r#"(trace: text) -> bool !{} { trace != "C" }"#);
    assert_eq!(
        suite.report(
            &["test", "m.anvl", "--model", "AB", "--depth", "7"],
            "model",
            "pass"
        )["planned"],
        255
    );
}

#[test]
fn bank_matches_the_program_and_detects_withdrawal_before_freeze_check() {
    let suite = Suite::new();
    let program = include_str!("../../../examples/basics/programs/08_bank_state_machine.anvl")
        .replace("\r\n", "\n");
    let model = include_str!("../../../examples/testing/bank_model.anvl").replace("\r\n", "\n");
    assert_eq!(
        program.split_once("fn main(").unwrap().0,
        model.split_once("fn main(").unwrap().0
    );
    let path = suite.0.join("bank.anvl");
    let args = ["test", "bank.anvl", "--model", "DWFU", "--depth", "3"];
    fs::write(&path, &model).unwrap();
    assert_eq!(suite.report(&args, "model", "pass")["passed"], 85);

    let frozen = "if account.frozen { return Result::Err(Rejection::Frozen); };";
    let insufficient = "if amount > account.balance {\n                return Result::Err(Rejection::Insufficient(amount - account.balance));\n            };";
    let wrong = model.replace(
        &format!("{frozen}\n            {insufficient}"),
        &format!("{insufficient}\n            {frozen}"),
    );
    assert_ne!(wrong, model);
    fs::write(path, wrong).unwrap();
    let bad = suite.report(&args, "model", "fail");
    // FW, FW*, WFW, FFW, FDW and UFW fail once per trace.
    assert_eq!(bad["passed"], 76);
    assert_eq!(bad["failed"], 9);
    assert_eq!(bad["results"][0]["witness"]["minimal"], "FW");
    let replay = suite.report(
        &[args.as_slice(), &["--replay", "FW"]].concat(),
        "model",
        "fail",
    );
    assert_eq!(replay["failed"], 1);
    assert_eq!(replay["replay_input"], "FW");
}
