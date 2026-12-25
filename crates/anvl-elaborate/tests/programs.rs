#![cfg(feature = "cli")]

use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_anvl"));
    cmd.current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples"));
    cmd
}

fn expect(args: &[&str], expected: Result<&str, &str>) {
    let output = cli().args(args).output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(i32::from(expected.is_err())),
        "{args:?} {output:?}"
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    let diagnostic = if args.contains(&"--compare-lowered") {
        "lowered: matched\n"
    } else {
        ""
    };
    match expected {
        Ok(value) => {
            assert_eq!(stdout, format!("{value}\n"), "{args:?}");
            assert_eq!(stderr, diagnostic, "{args:?}");
        }
        Err(message) => {
            assert!(stdout.is_empty(), "{stdout}");
            assert_eq!(stderr, format!("{diagnostic}anvl: {message}\n"), "{args:?}");
        }
    }
}

fn compare(before: &str, after: &str, args: &[&str], success: bool) -> String {
    // Two threads can read the same time, so number the directories too.
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "anvl-impact-{}-{stamp}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let base = dir.join("before.anvl");
    let candidate = dir.join("after.anvl");
    fs::write(&base, before).unwrap();
    fs::write(&candidate, after).unwrap();
    let output = cli()
        .arg("impact")
        .arg(&base)
        .arg(&candidate)
        .args(args)
        .output()
        .unwrap();
    fs::remove_file(base).unwrap();
    fs::remove_file(candidate).unwrap();
    fs::remove_dir(dir).unwrap();
    assert_eq!(
        output.status.code(),
        Some(if success { 0 } else { 1 }),
        "{output:?}"
    );
    if success {
        assert!(output.stderr.is_empty(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    } else {
        assert!(output.stdout.is_empty(), "{output:?}");
        String::from_utf8(output.stderr).unwrap()
    }
}

#[test]
fn impact_reports_unused_public_generic_parameter_even_when_value_types_match() {
    let base = "module main; pub fn pick(x:u8)->u8 !{} { x } fn main()->u8 !{} { 7_u8 }";
    let generic = base.replace("pick(", "pick<T>(");
    let call = |src: &str| src.replace("7_u8", "pick(7_u8)");
    let error = compare(&call(base), &call(&generic), &[], false);
    assert!(
        error.contains("candidate") && error.contains("T3004"),
        "{error}"
    );
    let report = compare(base, &generic, &["--case"], true);
    assert!(report.contains("generic arity: 0 -> 1"), "{report}");
    assert!(report.contains("public API risk: pick"), "{report}");
    assert!(report.contains("7 -> 7 [unchanged]"), "{report}");
}

#[test]
fn impact_separates_public_access_risk_from_possible_callers() {
    let base = "module main; pub fn pick(x:u8, read y:u8)->u8 !{panic} { x+y }
                fn main()->u8 !{panic} { pick(3_u8,4_u8) }";
    let changed = base.replace("read y", "take y");
    let report = compare(base, &changed, &["--case"], true);
    let (edits, callers) = report
        .split_once("Possible callers via checked direct calls:")
        .unwrap();
    assert!(edits.contains("parameter 2: read -> take"), "{report}");
    assert!(!edits.contains("parameter 1:"), "{report}");
    assert!(edits.contains("public API risk: pick"), "{report}");
    assert!(
        callers.contains("main -> pick [both]") && callers.contains("7 -> 7 [unchanged]"),
        "{report}"
    );

    let private = base.replace("pub ", "");
    for other in [base.replace("read ", ""), base.replace("x+y", "y+x")] {
        assert!(!compare(base, &other, &[], true).contains("public API risk"));
    }
    assert!(
        !compare(&private, &private.replace("read y", "take y"), &[], true)
            .contains("public API risk")
    );
    for other in [
        private,
        base.replace("{ x+y }", "requires(x>0_u8); { x+y }"),
        base.replace("!{panic}", "!{alloc,panic}"),
        "module main; fn main()->u8 !{} { 7_u8 }".into(),
    ] {
        let report = compare(base, &other, &[], true);
        assert!(report.contains("public API risk: pick"), "{report}");
    }
    let write = compare(
        base,
        &base
            .replace("read y", "inout y")
            .replace("pick(3_u8,4_u8)", "var n=4_u8; pick(3_u8,inout n)"),
        &[],
        true,
    );
    assert!(write.contains("parameter 2: read -> inout"), "{write}");
}

#[test]
fn impact_reports_checked_callers_and_only_the_observed_changes() {
    let source = include_str!("../../../examples/telemetry-validation/validator.anvl");
    let strict = source.replace("reading >= low", "reading > low");
    let cases = [
        "--case", "10", "10", "20", "true", "true", "--case", "10", "10", "20", "false", "true",
        "--case", "11", "10", "20", "true", "true",
    ];
    let report = compare(source, &strict, &cases, true);
    for line in [
        "changed: in_range",
        "main -> in_range [both]",
        "main(10, 10, 20, true, true): 0 -> 4 [changed]",
        "main(10, 10, 20, false, true): 1 -> 1 [unchanged]",
        "main(11, 10, 20, true, true): 0 -> 0 [unchanged]",
    ] {
        assert!(report.contains(line), "{report}");
    }
    assert!(!report.contains("changed: main"), "{report}");
    assert!(report.contains("public interface: unchanged"), "{report}");
    let rejected = compare(source, &source.replace("0_u8", "false"), &cases, false);
    assert!(
        rejected.contains("candidate") && rejected.contains("T3001"),
        "{rejected}"
    );
    assert!(!rejected.contains("removed"), "{rejected}");
    let stopped = compare(
        source,
        &strict,
        &[
            "--transitions",
            "1",
            "--case",
            "10",
            "10",
            "20",
            "true",
            "true",
        ],
        false,
    );
    assert!(
        stopped.contains("reference engine hit Transitions")
            && stopped.contains("checked SSA engine hit Transitions"),
        "{stopped}"
    );
    let mut invalid_case = cases;
    invalid_case[7] = "300";
    let invalid = compare(source, &strict, &invalid_case, false);
    assert!(
        invalid.contains("case 2 (base): argument admission failed"),
        "{invalid}"
    );
}

#[test]
fn impact_follows_direct_calls_across_versions_and_cycles() {
    let chain = "module main; fn leaf() -> u8 !{} { 1_u8 } fn caller() -> u8 !{} { leaf() }
                 fn other() -> u8 !{} { 9_u8 } fn main() -> u8 !{} { caller() }";
    let changed = chain.replace("1_u8", "2_u8");
    let report = compare(chain, &changed, &["--case"], true);
    assert!(report.contains("caller -> leaf [both]"), "{report}");
    assert!(report.contains("main -> caller [both]"), "{report}");
    assert!(report.contains("main(): 1 -> 2 [changed]"), "{report}");
    assert!(
        !report.contains("other") && !report.contains("changed: caller"),
        "{report}"
    );
    let formatted = chain.replace("1_u8", " // leaf()\n 1_u8");
    let unchanged = compare(chain, &formatted, &[], true);
    assert!(
        unchanged.contains("No function edits") && !unchanged.contains(" -> "),
        "{unchanged}"
    );
    let renamed = chain.replace("leaf", "new_leaf");
    let report = compare(chain, &renamed, &[], true);
    assert!(report.contains("caller -> leaf [base]"), "{report}");
    assert!(
        report.contains("caller -> new_leaf [candidate]"),
        "{report}"
    );
    let different = compare(
        chain,
        "module main; fn main() -> u16 !{} { 2_u16 }",
        &["--case"],
        false,
    );
    assert!(different.contains("signature"), "{different}");

    let indirect = include_str!("../../../examples/basics/fn_values/01_apply_two_functions.anvl");
    let report = compare(
        indirect,
        &indirect.replace("2_u32", "3_u32"),
        &["--case"],
        true,
    );
    assert!(
        report.contains("Indirect targets unresolved in apply [candidate]"),
        "{report}"
    );
    assert!(
        !report.contains("apply -> double") && !report.contains("main -> double"),
        "{report}"
    );
    assert!(
        report.contains("main(): 140007 -> 175008 [changed]"),
        "{report}"
    );

    let recursive = "module main; fn count(n: u8) -> u8 !{panic} {
        if n == 0_u8 { 4_u8 } else { count(n - 1_u8) }
    } fn main() -> u8 !{panic} { count(1_u8) }";
    let report = compare(recursive, &recursive.replace("4_u8", "5_u8"), &[], true);
    assert_eq!(
        report.matches("count -> count [both]").count(),
        1,
        "{report}"
    );
    assert!(
        report.contains("main -> count [both]") && report.contains("Behavior untested"),
        "{report}"
    );
}

#[test]
fn impact_distinguishes_source_edits_from_inferred_changes() {
    let base_fn = "module main; fn main(n: u8) -> u8 !{} { n }";
    let guarded = base_fn.replace("!{}", "!{panic} requires n > 0_u8;");
    let report = compare(base_fn, &guarded, &["--case", "0", "--case", "1"], true);
    assert!(
        report.contains("checked effects: !{} -> !{panic}"),
        "{report}"
    );
    assert!(report.contains("contracts changed"), "{report}");
    assert!(
        report.contains("main(0): 0 -> panic") && report.contains("main(1): 1 -> 1 [unchanged]"),
        "{report}"
    );
    let inferred = "module main; fn leaf(x:u8) -> u8 { x } fn main(x:u8) -> u8 { leaf(x) }";
    let report = compare(
        inferred,
        &inferred.replace("{ x }", "{ x + 1_u8 }"),
        &["--case", "5"],
        true,
    );
    assert!(
        report.contains("changed: leaf") && report.contains("checked facts only: main"),
        "{report}"
    );
    assert!(!report.contains("changed: main"), "{report}");
    assert_eq!(
        report.matches("checked effects: !{} -> !{panic}").count(),
        2,
        "{report}"
    );
    let report = compare(
        include_str!("../../../examples/basics/generics/01_identity_u32.anvl"),
        include_str!("../../../examples/basics/generics/02_two_instantiations.anvl"),
        &[],
        true,
    );
    assert!(report.contains("generic copies: id: 1 -> 2"), "{report}");

    let constant = include_str!("../../../examples/basics/29_const_decl.anvl");
    let report = compare(
        constant,
        &constant.replace("10_u32", "11_u32"),
        &["--case"],
        true,
    );
    assert!(
        report.contains("excludes dependencies through constants")
            && report.contains("No function edits"),
        "{report}"
    );
    assert!(report.contains("main(): 20 -> 22 [changed]"), "{report}");
}

#[test]
fn impact_compares_values_independently_of_allocations_and_escapes_returned_text() {
    let boxed = "module main; fn main() -> Box<u32> { box(5_u32) }";
    let extra = boxed.replace(
        "box(5_u32)",
        "let b = box(0_u32); let x = unbox(take b); box(5_u32)",
    );
    let report = compare(boxed, &extra, &["--case"], true);
    assert!(report.contains("main(): 5 -> 5 [unchanged]"), "{report}");
    let text = r#"module main; fn main() -> text { "a\nb" }"#;
    let report = compare(text, text, &["--case"], true);
    assert!(
        report.contains(r#"main(): "a\nb" -> "a\nb" [unchanged]"#),
        "{report}"
    );
}

#[test]
fn library_programs_preserve_ownership_order_and_utf8() {
    let frequency = "word_frequency.anvl";
    let missing = cli().args(["check", frequency]).output().unwrap();
    assert_eq!(missing.status.code(), Some(1));
    assert!(
        String::from_utf8(missing.stderr)
            .unwrap()
            .contains("N2001:")
    );

    for (source, args, expected) in [
        ("../library/tests/vec.anvl", &[][..], "é水cat"),
        // Eight pushes use 19 boxes. Popping needs only five right-path boxes.
        (
            "basics/bench/collections/vec.anvl",
            &["--allocator-requests", "24", "--", "xxxxxxxx"],
            "120",
        ),
        // 9 boxes to build, 2 to replace leaves, 2 to look up leaves, 3
        // text copies, and 6 boxes + 3 clones + 5 concatenations to render.
        (
            "../library/tests/edits.anvl",
            &["--allocator-requests", "30"],
            "a|水|🦀|",
        ),
        ("../library/tests/map.anvl", &[], "256"),
        // Three ascending inserts use 14 boxes including the AVL rotation.
        // Looking up both leaves costs one box each, and the root costs none.
        (
            "basics/bench/collections/map.anvl",
            &["--allocator-requests", "16", "--", "xxx"],
            "14", // 3² + 2² + 1²
        ),
        (
            "../library/tests/builder.anvl",
            &[],
            "λ🦀-9223372036854775808/9223372036854775807:4050709=truefalse0/18446744073709551615",
        ),
        (frequency, &["\t \r\n"], ""),
        (
            frequency,
            &["  ba\ta\nA ba a ba éé 🐈 水 a! a! ba"],
            "ba 4\na 2\nA 1\néé 1\n🐈 1\n水 1\na! 2",
        ),
        (frequency, &["--", "--std --std"], "--std 2"),
        (frequency, &["--", "--std"], "--std 1"),
    ] {
        let out = cli()
            .args(["run", source, "--std", "--compare-lowered"])
            .args(args)
            .output()
            .unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.success(), "{source} {args:?}: {stderr}");
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("{expected}\n"),
            "{source} {args:?}"
        );
        assert_eq!(stderr.lines().last(), Some("lowered: matched"));
    }
}

#[test]
fn calculator_checks_precedence_signs_errors_and_exit_status() {
    expect(
        &["run", "calculator.anvl", "12+3*(4-1)"],
        Ok("Result::Ok(21)"),
    );
    for (expr, value) in [
        ("2+3*4-6/2", Ok("11")),
        (" 20 / -3 / 2 ", Ok("-3")),
        ("-9223372036854775808", Ok("-9223372036854775808")),
        ("7/(2-2)", Err("CalcError::DivideByZero")),
        ("4*(2+", Err("CalcError::ExpectedNumber(5)")),
        ("1 2", Err("CalcError::Unexpected(2)")),
        ("--workers", Err("CalcError::ExpectedNumber(1)")),
        ("9223372036854775807+1", Err("program panicked: Overflow")),
        (
            "-9223372036854775808 / -1",
            Err("program panicked: Overflow"),
        ),
    ] {
        expect(
            &[
                "run",
                "calculator.anvl",
                "--compare-lowered",
                "--unwrap",
                "--",
                expr,
            ],
            value,
        );
    }
}

#[test]
fn stats_parses_both_formats_and_distinguishes_bad_input_from_io_errors() {
    let stats = |path: &str, result| {
        expect(
            &["run", "stats/main.anvl", "--unwrap", "--input", path],
            result,
        );
    };
    for path in ["stats/sample.csv", "stats/sample.json"] {
        expect(
            &[
                "run",
                "stats/main.anvl",
                "--compare-lowered",
                "--unwrap",
                "--input",
                path,
            ],
            Ok("Stats { count: 5, min: -7, max: 42, sum: 76 }"),
        );
    }
    let path = std::env::temp_dir().join(format!("anvl-input-{}", std::process::id()));
    let name = path.to_str().unwrap();
    let invalid = Err("input must be a regular file of at most 65536 bytes");
    stats("stats", invalid);
    let mut file = fs::File::create_new(&path).unwrap();
    file.write_all(b"[-2147483648,2147483647]").unwrap();
    drop(file);
    stats(
        name,
        Ok("Stats { count: 2, min: -2147483648, max: 2147483647, sum: -1 }"),
    );
    fs::write(&path, "[2147483648]").unwrap();
    stats(name, Err("DataError::OutOfRange(1)"));
    fs::write(&path, "[-2147483649]").unwrap();
    stats(name, Err("DataError::OutOfRange(2)"));
    fs::write(&path, "1\r\n").unwrap();
    stats(name, Ok("Stats { count: 1, min: 1, max: 1, sum: 1 }"));
    fs::write(&path, "0\r\n1\r\n").unwrap();
    stats(name, Ok("Stats { count: 2, min: 0, max: 1, sum: 1 }"));
    fs::write(&path, "[1,2,]").unwrap();
    stats(name, Err("DataError::ExpectedInteger(5)"));
    fs::write(&path, [0xff]).unwrap();
    stats(name, Err("input file must be valid UTF-8"));
    fs::write(&path, vec![b' '; 65536]).unwrap();
    stats(name, Err("DataError::TooLarge"));
    fs::write(&path, vec![b' '; 65537]).unwrap();
    stats(name, invalid);
    fs::remove_file(path).unwrap();
}

#[test]
fn reject_flags_that_would_be_ignored() {
    for flags in [
        ["--native", "--value-bytes", "12"],
        ["--value-bytes", "12", "--compare-native"],
    ] {
        expect(
            &[
                "run",
                "calculator.anvl",
                flags[0],
                flags[1],
                flags[2],
                "1+2",
            ],
            Err("--value-bytes requires interpreted execution for text input"),
        );
    }
    for args in [
        &["check", "stats/main.anvl", "--input", "stats/sample.json"][..],
        &[
            "run",
            "stats/main.anvl",
            "--input",
            "stats/sample.json",
            "1",
        ],
    ] {
        let output = cli().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stderr.starts_with(b"anvl: usage:"));
    }
}

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn concurrent_posts_get_independent_unicode_counts() {
    let mut server = Server(
        cli()
            .args([
                "serve",
                "word_count.anvl",
                "--listen",
                "127.0.0.1:0",
                "--workers",
                "2",
            ])
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stderr = server.0.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(BufReader::new(stderr).lines().next());
    });
    let line = rx
        .recv_timeout(Duration::from_secs(20))
        .unwrap()
        .unwrap()
        .unwrap();
    let addr = line
        .strip_prefix("listening on http://127.0.0.1:")
        .and_then(|s| s.strip_suffix('/'))
        .unwrap();
    let host = format!("127.0.0.1:{addr}");
    let begin = |len: usize| {
        let mut socket = TcpStream::connect(&host).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(8)))
            .unwrap();
        write!(
            socket,
            "POST / HTTP/1.1\r\nHost: {host}\r\nContent-Length: {len}\r\n"
        )
        .unwrap();
        socket
    };
    let finish = |mut socket: TcpStream, input: &str, expected: &str| {
        write!(socket, "\r\n{input}").unwrap();
        let mut response = String::new();
        socket.read_to_string(&mut response).unwrap();
        let (headers, body) = response.split_once("\r\n\r\n").unwrap();
        assert!(headers.starts_with("HTTP/1.1 200 OK\r\n"), "{headers}");
        assert!(
            headers
                .lines()
                .any(|line| line == format!("Content-Length: {}", expected.len()))
        );
        assert_eq!(body, expected);
    };
    // A serial server times out the first request before it can serve the second.
    let first = begin(0);
    finish(
        begin(13),
        "héllo  world",
        "Counts { bytes: 13, scalars: 12, words: 2 }",
    );
    finish(first, "", "Counts { bytes: 0, scalars: 0, words: 0 }");
}
