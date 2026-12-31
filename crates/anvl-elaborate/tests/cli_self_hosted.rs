//! `anvl run --native --self-hosted`. The compiler written in ANVL builds the program, and the
//! result has to be the one that was worked out by hand here. Making that compiler takes a while,
//! so there are only a few programs, each with several things to go wrong. run.py does the same
//! for all examples.
use std::{fs, path::PathBuf, process::Command};

#[path = "../examples/support/bootstrap_program.rs"]
mod driver;

#[test]
fn first_page_continues_mid_line_and_never_retries_a_stop() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    // Script the worker protocol only. The first page breaks inside the name.
    let files = [("main", "source")];
    let inputs = [String::from("part main\nsource\u{1}\n")];
    let calls = AtomicUsize::new(0);
    let compiler = driver::ScopedCompiler::of(driver::ScopedNative::from_copies(vec![Box::new(
        |request| match calls.fetch_add(1, Ordering::SeqCst) {
            0 => {
                assert_eq!(request, "steps 7\npart main\nsource\u{1}\n");
                "in\nwant main::id<u8>\ntype T shape\n".into()
            }
            1 => {
                assert_eq!(
                    request,
                    "steps 0\nwant main::id<u8>\npart main\nsource\u{1}\n"
                );
                "fn main::id<u8>\ntype T shape\n".into()
            }
            2 => {
                assert_eq!(request, "steps 8\npart main\nsource\u{1}\n");
                "stopped at the limit for Transitions".into()
            }
            _ => panic!("unexpected request: {request}"),
        },
    )]));
    let resume = |page: &str| compiler.apart_from_first(&files, &inputs, page.to_owned());
    assert_eq!(
        resume("fn main::ma\nnext 7\n"),
        "fn main::main\nfn main::id<u8>\ntype T shape\n"
    );
    assert_eq!(
        resume("fn main::bad\nnext 8\n"),
        "stopped at the limit for Transitions\n"
    );
    let refusal = "refused main 9 12 elements\n";
    assert_eq!(resume(refusal), refusal);
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}

const BUILT: &str = "self-hosted: built by the compiler written in ANVL";

/// A folder with these files, which goes away afterwards.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let folder = std::env::temp_dir().join(format!("anvl-own-{}-{name}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        for (name, text) in files {
            fs::write(folder.join(name), text).unwrap();
        }
        Self(folder)
    }

    /// The exit code, the output, and the lines about the program on stderr.
    fn anvl(&self, arguments: &[&str]) -> (Option<i32>, String, Vec<String>) {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .args(arguments)
            .current_dir(&self.0)
            .output()
            .unwrap();
        let said = String::from_utf8(output.stderr).unwrap();
        let said = said
            .lines()
            .filter(|line| !line.starts_with("generic copies: "));
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
            said.map(String::from).collect(),
        )
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const NATIVE: [&str; 2] = ["--native", "--self-hosted"];

#[test]
#[cfg_attr(not(anvl_native_sdk), ignore = "requires the pinned native SDK")]
fn single_file_checks_the_whole_program_before_lowering() {
    // Two UTF-8 bytes for π and one for '!'. No trailing newline in the source.
    let source = r#"fn main(show: bool) -> usize !{} {
    if show { text::byte_len("π!") } else { 0_usize }
}"#;
    let folder = Folder::new("single-check", &[("main.anvl", source)]);
    let run = |arg: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .current_dir(&folder.0)
            .env("ANVL_PROFILE_COMPILE", "1")
            .args(["run", "main.anvl"])
            .args(NATIVE)
            .args(["--native-opt", "none", "--", arg])
            .output()
            .unwrap();
        let log = String::from_utf8(output.stderr).unwrap();
        (output.status.code(), output.stdout, log)
    };

    let (code, out, log) = run("3");
    assert_eq!(code, Some(1), "{log}");
    assert!(out.is_empty());
    let reason = "argument admission failed: expected true or false";
    assert!(log.contains(reason), "{log}");
    assert!(!log.contains("compile stage: worker "), "{log}");
    assert!(!log.contains("self-hosted:"), "{log}");

    let check = |expected: &[&str]| {
        let (code, out, log) = run("true");
        assert_eq!(code, Some(0), "{log}");
        assert_eq!(out, b"3\n", "{log}");
        let workers: Vec<_> = log
            .lines()
            .filter_map(|line| line.strip_prefix("compile stage: worker "))
            .map(|line| line.split_once(':').unwrap().0)
            .collect();
        assert_eq!(workers, expected, "{log}");
        let verified = "compile stage: self-hosted: ANVL steps verified:";
        assert!(log.contains(verified), "{log}");
        assert_eq!(
            log.lines().filter(|line| *line == BUILT).count(),
            1,
            "{log}"
        );
        assert!(!log.contains("The Rust compiler builds it"), "{log}");
        #[cfg(anvl_built_frontend)]
        assert_embedded_profile(&log, 1);
    };
    check(&["fused"]);
    // Same program, one byte beyond the small-input route. Keep both old workers.
    let padded = format!("{source}{}", " ".repeat(513 - source.len()));
    fs::write(folder.0.join("main.anvl"), padded).unwrap();
    check(&["check", "steps"]);
}

#[cfg(anvl_built_frontend)]
fn assert_embedded_profile(log: &str, requests: usize) {
    for stage in ["embedded frontend", "ANVL compiler", "ANVL steps verified"] {
        let prefix = format!("compile stage: self-hosted: {stage}: ");
        assert_eq!(log.matches(&prefix).count(), requests, "{log}");
    }
    assert!(!log.contains("compile stage: prepared compiler:"), "{log}");
    assert_eq!(log.lines().filter(|line| *line == BUILT).count(), requests);
}

#[cfg(anvl_built_frontend)]
#[test]
fn embedded_frontend_is_prepared_on_every_session_request() {
    use std::io::Write;
    use std::process::Stdio;

    let source = "fn main() -> u8 !{} { 42_u8 }\n";
    let folder = Folder::new("embedded", &[("main.anvl", source)]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .current_dir(&folder.0)
        // Only Cargo can choose the bundle. No runtime path may override it.
        .env("ANVL_BUILD_FRONTEND", folder.0.join("does-not-exist.bin"))
        .env("ANVL_PROFILE_COMPILE", "1")
        .args(["run", "main.anvl", "--native", "--self-hosted"])
        .args(["--native-opt", "none", "--session"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(b"run\nrun\nfresh\n").unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    let log = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{log}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 3, "{stdout}");
    for (line, reused) in stdout.lines().zip([false, true, false]) {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(row["status"], "pass", "{row}");
        assert_eq!(row["output"], "42", "{row}");
        assert_eq!(row["self_hosted"], true, "{row}");
        assert_eq!(row["compiler_reused"], reused, "{row}");
        assert_eq!(row["ssa_verified"], 1, "{row}");
        assert_eq!(row["link_reused"], false, "{row}");
    }
    assert_embedded_profile(&log, 3);
}

/// Two files, arguments, text and a value with parts. 3 * 4 = 12 and 12 + 30 = 42.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn a_program_of_two_files_gives_its_result() {
    let main = "use shapes::{Shape, area};

fn describe(shape: Shape, more: u32) -> (text, u32) !{alloc, panic} {
    let name = match shape { Shape::Square(_) => \"square\", Shape::Box { .. } => \"box\", };
    (text::concat(\"a \", name), area(shape) + more)
}

fn main(wide: u32, high: u32) -> (text, u32) !{alloc, panic} {
    describe(Shape::Box { wide: wide, high: high }, 30)
}
";
    let shapes = "pub enum Shape { Square(u32), Box { wide: u32, high: u32, }, }

pub fn area(shape: Shape) -> u32 !{panic} {
    match shape { Shape::Square(side) => side * side, Shape::Box { wide, high } => wide * high, }
}
";
    let folder = Folder::new("files", &[("main.anvl", main), ("shapes.anvl", shapes)]);
    let run = ["run", "main.anvl", "--module", "shapes=shapes.anvl"];
    let run = [&run[..], &NATIVE, &["--", "3", "4"]].concat();
    let answer = "(\"a box\", 42)\n".to_string();
    assert_eq!(folder.anvl(&run), (Some(0), answer, vec![BUILT.into()]));
}

/// A generic function fails, on the other backend and with an input file. The index is 3.
#[test]
#[cfg_attr(
    not(all(anvl_native_sdk, anvl_llvm_sdk)),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn a_failure_has_the_same_reason_and_name() {
    let main = "fn pick<T>(take first: T, take second: T, at: usize) -> T !{panic} {
    let second_one = [false, true, false];
    if second_one[at] { take second } else { take first }
}

fn main(source: text) -> text !{alloc, panic} {
    pick(\"few\", \"many\", text::byte_len(source))
}
";
    let files = [("main.anvl", main), ("one", "a"), ("three", "abc")];
    let folder = Folder::new("failure", &files);
    let run = |input| {
        let run = ["run", "main.anvl", "--llvm", "--native-opt", "none"];
        folder.anvl(&[&run[..], &NATIVE, &["--input", input]].concat())
    };
    let (few, many) = std::thread::scope(|scope| {
        let few = scope.spawn(|| run("three"));
        (few.join().unwrap(), run("one"))
    });
    let failed = "anvl: program panicked: Bounds in pick<text>";
    let said = vec![BUILT.to_string(), failed.into()];
    assert_eq!(few, (Some(1), String::new(), said));
    assert_eq!(many, (Some(0), "many\n".into(), vec![BUILT.into()]));
}

#[test]
#[cfg_attr(not(anvl_native_sdk), ignore = "requires the pinned native SDK")]
fn llvm_frame_refusal_falls_back_once_before_execution() {
    // A repeat is one step. The non-entry table fills 16 MiB before scalar slots.
    let main = "fn lookup(i: usize) -> u8 !{panic} {
        let table = [7_u8; 16777216];
        table[i]
    }
    fn main(i: usize) -> u8 !{panic} { lookup(i) }";
    let folder = Folder::new("frame", &[("main.anvl", main)]);
    let run = ["run", "main.anvl", "--llvm"];
    let (code, out, log) = folder.anvl(&[&run[..], &NATIVE, &["--", "0"]].concat());
    assert_eq!(code, Some(1), "{log:?}");
    assert!(out.is_empty(), "{log:?}");
    let [note, error] = log.as_slice() else {
        panic!("expected one fallback and the final rejection: {log:?}");
    };
    let refusal = "self-hosted: the compiler written in ANVL cannot build this program yet: the native backend does not take it (native stack storage budget). The Rust compiler builds it.";
    assert_eq!(note, refusal);
    assert!(
        error.starts_with("anvl: native execution failed:")
            && error.contains("lookup")
            && error.contains("native stack storage budget"),
        "{error}"
    );
}

/// One input of that compiler has room for 65,536 bytes. The Rust compiler takes larger files.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn the_rust_compiler_builds_what_the_other_one_cannot() {
    let main = format!(
        "{}fn main() -> u8 !{{}} {{ 7 }}\n",
        "// a line\n".repeat(7_000)
    );
    let folder = Folder::new("large", &[("main.anvl", main.as_str())]);
    let run = folder.anvl(&[&["run", "main.anvl"][..], &NATIVE].concat());
    let note = "self-hosted: the compiler written in ANVL cannot build this program yet: it stopped (a file and what it uses have more than 65,536 bytes). The Rust compiler builds it.";
    assert_eq!(run, (Some(0), "7\n".into(), vec![note.into()]));
}

/// The Rust compiler speaks first, so nothing about a wrong program or call changes.
#[test]
fn a_wrong_program_or_call_gets_the_usual_message() {
    let files = [
        ("wrong.anvl", "fn main() -> u8 !{} { true }\n"),
        ("right.anvl", "fn main(n: u8) -> u8 !{} { n }\n"),
    ];
    let folder = Folder::new("wrong", &files);
    for arguments in [
        &["wrong.anvl"][..],
        &["right.anvl", "--", "300"],
        &["right.anvl"],
    ] {
        let (file, rest) = arguments.split_first().unwrap();
        let plain = folder.anvl(&[&["run", file, "--native"], rest].concat());
        let own = folder.anvl(&[&["run", file][..], &NATIVE, rest].concat());
        assert_eq!(plain.0, Some(1));
        assert_eq!(plain, own, "{arguments:?}");
    }
    for arguments in [
        &["check", "right.anvl", "--self-hosted"][..],
        &["run", "right.anvl", "--self-hosted", "--", "3"],
        &[
            "run",
            "right.anvl",
            "--compare-native",
            "--self-hosted",
            "--",
            "3",
        ],
        &[
            "run",
            "right.anvl",
            "--native",
            "--compare-lowered",
            "--self-hosted",
            "--",
            "3",
        ],
    ] {
        let (code, output, said) = folder.anvl(arguments);
        assert_eq!((code, output.as_str()), (Some(1), ""), "{arguments:?}");
        let rule = "anvl: --self-hosted requires run --native, without a comparison";
        assert_eq!(said, [rule], "{arguments:?}");
    }
}

#[test]
fn self_hosted_session_rejects_other_profiles() {
    let source = "fn main(x: u8) -> u8 !{} { x }\n";
    let folder = Folder::new("session-flags", &[("main.anvl", source)]);
    for flags in [
        "--native-opt none --session --verify-reuse",
        "--native-opt speed --session",
        "--llvm --native-opt speed --session",
    ] {
        let mut args = vec!["run", "main.anvl", "--native", "--self-hosted"];
        args.extend(flags.split_ascii_whitespace());
        args.extend(["--", "3"]);
        let (code, output, said) = folder.anvl(&args);
        assert_eq!((code, output.as_str()), (Some(1), ""), "{flags}");
        assert!(said.join("\n").contains("usage: anvl"), "{flags}: {said:?}");
    }
}

#[test]
#[cfg(all(target_arch = "x86_64", any(windows, target_os = "linux")))]
#[cfg_attr(not(anvl_native_sdk), ignore = "requires the pinned native SDK")]
fn self_hosted_session_reuses_the_compiler_but_rereads_the_program() {
    use serde_json::Value;
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;

    let source = "fn main(x: u8) -> u8 !{panic} { x + 39_u8 }\n";
    let folder = Folder::new("session", &[("main.anvl", source)]);
    let path = folder.0.join("main.anvl");
    let mut child = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .current_dir(&folder.0)
        .args(["run", "main.anvl", "--native", "--self-hosted"])
        .args(["--native-opt", "none", "--session", "--", "3"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut request = |action: &str, reused: bool, expected: Result<(&str, bool), &str>| {
        writeln!(child.stdin.as_mut().unwrap(), "{action}").unwrap();
        let mut line = String::new();
        assert_ne!(out.read_line(&mut line).unwrap(), 0, "missing {action} row");
        let row: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(row["mode"], "run", "{row}");
        assert_eq!(row["compiler_reused"], reused, "{row}");
        match expected {
            Ok((answer, own)) => {
                assert_eq!(row["status"], "pass", "{row}");
                assert_eq!(row["self_hosted"], own, "{row}");
                assert_eq!(row.get("error"), Some(&Value::Null), "{row}");
                assert_eq!(row["output"], answer, "{row}");
            }
            Err(reason) => {
                assert_eq!(row["status"], "incomplete", "{row}");
                assert_eq!(row["self_hosted"], false, "{row}");
                assert_eq!(row.get("output"), Some(&Value::Null), "{row}");
                assert!(row["error"].as_str().unwrap().contains(reason), "{row}");
            }
        }
    };
    request("run", false, Ok(("42", true)));
    request("run", true, Ok(("42", true)));
    fs::write(&path, source.replace("39", "38")).unwrap();
    request("run", true, Ok(("41", true)));
    fs::write(&path, source).unwrap();
    request("run", true, Ok(("42", true)));
    request("fresh", false, Ok(("42", true)));

    // The bad return type comes before admitting 3 as a bool. Repair must start cold.
    fs::write(&path, "fn main(x: bool) -> u8 !{} { x }\n").unwrap();
    request("run", false, Err("T3001:"));
    fs::write(&path, source).unwrap();
    request("run", false, Ok(("42", true)));
    fs::write(&path, "fn main(x: bool) -> bool !{} { x }\n").unwrap();
    request(
        "run",
        false,
        Err("argument admission failed: expected true or false"),
    );

    // The large source still fits Rust. Its result cannot count as an ANVL build.
    let large = "// a line\n".repeat(7_000) + "fn main(x: u8) -> u8 !{} { 7 }\n";
    fs::write(&path, large).unwrap();
    request("run", false, Ok(("7", false)));

    drop(child.stdin.take());
    assert!(out.fill_buf().unwrap().is_empty());
    assert_eq!(child.wait().unwrap().code(), Some(1));
}
