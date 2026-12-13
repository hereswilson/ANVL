#![cfg(feature = "cli")]

use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
    sync::mpsc,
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
