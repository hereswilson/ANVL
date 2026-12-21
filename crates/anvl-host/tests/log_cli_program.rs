//! Literal invocation expectations from Decision 0046 and the CLI acceptance plan.
#![forbid(unsafe_code)]

#[path = "../examples/support/log_cli_program.rs"]
mod program;

use anvl_runtime::{IntegerWidth, RuntimeValue, TargetPointerWidth};
use program::{InvocationError, application_source, parse_args};
use std::ffi::OsString;
use std::path::Path;

fn args(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}

fn number(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

fn filter(bytes: &[u8]) -> RuntimeValue {
    let mut values = vec![number(IntegerWidth::W8, 0); 256];
    for (slot, byte) in values.iter_mut().zip(bytes) {
        *slot = number(IntegerWidth::W8, u128::from(*byte));
    }
    RuntimeValue::Array(values.into())
}

#[test]
fn only_the_literal_dash_selects_stdin() {
    for (path, stdin) in [("-", true), ("-/", false), ("-/.", false), ("./-", false)] {
        let invocation = parse_args(&args(&["--", path])).unwrap();
        assert_eq!(invocation.input().as_os_str(), path);
        assert_eq!(invocation.is_stdin(), stdin, "{path}");
    }
}

#[test]
fn default_options_select_literal_paths_without_opening_them() {
    for path in [
        "-",
        "--odd-path",
        "space name",
        "é.jsonl",
        "missing/invocation-only.jsonl",
    ] {
        let invocation = parse_args(&args(&["--", path])).unwrap();
        assert_eq!(invocation.input(), Path::new(path));
        for (target, width) in [
            (TargetPointerWidth::W32, IntegerWidth::Pointer32),
            (TargetPointerWidth::W64, IntegerWidth::Pointer64),
        ] {
            assert_eq!(
                invocation.arguments(target),
                vec![
                    RuntimeValue::Bool(false),
                    number(width, 65536),
                    number(width, 32),
                    number(width, 256),
                    number(width, 4096),
                    number(IntegerWidth::W8, 0),
                    filter(b""),
                    number(width, 0),
                    RuntimeValue::Bool(false),
                ]
            );
        }
    }
}

#[test]
fn all_options_become_typed_arguments_in_the_run_log_parameter_order() {
    let invocation = parse_args(&args(&[
        "--format",
        "table",
        "--service",
        "é😀",
        "--min-level",
        "warn",
        "--max-line-bytes",
        "12",
        "--max-depth",
        "000001",
        "--max-groups",
        "3",
        "--max-service-bytes",
        "7",
        "--",
        "-",
    ]))
    .unwrap();
    for (target, width) in [
        (TargetPointerWidth::W32, IntegerWidth::Pointer32),
        (TargetPointerWidth::W64, IntegerWidth::Pointer64),
    ] {
        assert_eq!(
            invocation.arguments(target),
            vec![
                RuntimeValue::Bool(true),
                number(width, 12),
                number(width, 1),
                number(width, 7),
                number(width, 3),
                number(IntegerWidth::W8, 2),
                filter(b"\xc3\xa9\xf0\x9f\x98\x80"),
                number(width, 6),
                RuntimeValue::Bool(true),
            ]
        );
    }
}

#[test]
fn option_values_can_be_the_separator_and_all_levels_have_literal_ordinals() {
    for (level, ordinal) in [("debug", 0), ("info", 1), ("warn", 2), ("error", 3)] {
        let invocation =
            parse_args(&args(&["--service", "--", "--min-level", level, "--", "-"])).unwrap();
        let values = invocation.arguments(TargetPointerWidth::W64);
        assert_eq!(values[5], number(IntegerWidth::W8, ordinal));
        assert_eq!(values[6], filter(b"--"));
        assert_eq!(values[7], number(IntegerWidth::Pointer64, 2));
        assert_eq!(values[8], RuntimeValue::Bool(true));
    }
}

#[test]
fn numeric_boundaries_and_arbitrarily_many_leading_zeroes_are_accepted() {
    for (option, ceiling) in [
        ("--max-line-bytes", "65536"),
        ("--max-depth", "32"),
        ("--max-groups", "4096"),
        ("--max-service-bytes", "256"),
    ] {
        for value in [
            "1".to_owned(),
            ceiling.to_owned(),
            format!("{}1", "0".repeat(5000)),
        ] {
            assert!(parse_args(&args(&[option, &value, "--", "-"])).is_ok());
        }
    }
}

#[test]
fn malformed_invocations_reject_before_input_selection() {
    let cases: &[&[&str]] = &[
        &[],
        &["-"],
        &["--"],
        &["--", "a", "b"],
        &["--", ""],
        &["--unknown", "x", "--", "-"],
        &["--format"],
        &["--format", "xml", "--", "-"],
        &["--service", "", "--", "-"],
        &["--min-level", "INFO", "--", "-"],
        &["--format", "json", "--format", "table", "--", "-"],
        &["--", "nul\0path"],
        &["--service", "nul\0name", "--", "-"],
        &["--format\0", "json", "--", "-"],
    ];
    for case in cases {
        assert_eq!(
            parse_args(&args(case)).unwrap_err(),
            InvocationError,
            "{case:?}"
        );
    }
    for (option, one_past) in [
        ("--max-line-bytes", "65537"),
        ("--max-depth", "33"),
        ("--max-groups", "4097"),
        ("--max-service-bytes", "257"),
    ] {
        for value in [
            "0",
            "0000",
            "-1",
            "+1",
            "1.0",
            " 1",
            "1 ",
            "١",
            "１",
            "",
            "--",
            one_past,
            &"9".repeat(5000),
        ] {
            assert_eq!(
                parse_args(&args(&[option, value, "--", "-"])).unwrap_err(),
                InvocationError
            );
        }
    }
    for option in [
        "--format",
        "--service",
        "--min-level",
        "--max-line-bytes",
        "--max-depth",
        "--max-groups",
        "--max-service-bytes",
    ] {
        assert_eq!(parse_args(&args(&[option])).unwrap_err(), InvocationError);
    }
    for (option, value) in [
        ("--format", "json"),
        ("--service", "api"),
        ("--min-level", "info"),
        ("--max-line-bytes", "1"),
        ("--max-depth", "1"),
        ("--max-groups", "1"),
        ("--max-service-bytes", "1"),
    ] {
        assert_eq!(
            parse_args(&args(&[option, value, option, value, "--", "-"])).unwrap_err(),
            InvocationError
        );
    }
}

#[cfg(unix)]
#[test]
fn invalid_utf8_in_option_value_and_input_is_an_invocation_error() {
    use std::os::unix::ffi::OsStringExt;
    let invalid = OsString::from_vec(vec![0xff]);
    for values in [
        vec!["--".into(), invalid.clone()],
        vec!["--service".into(), invalid.clone(), "--".into(), "-".into()],
        vec![invalid, "x".into(), "--".into(), "-".into()],
    ] {
        assert_eq!(parse_args(&values).unwrap_err(), InvocationError);
    }
}

#[cfg(windows)]
#[test]
fn unpaired_utf16_surrogates_are_an_invocation_error() {
    use std::os::windows::ffi::OsStringExt;
    let invalid = OsString::from_wide(&[0xd800]);
    assert_eq!(
        parse_args(&["--".into(), invalid]).unwrap_err(),
        InvocationError
    );
}

#[test]
fn service_filters_have_no_new_length_limit_or_normalization() {
    for (name, length) in [
        ("x".repeat(256), 256),
        ("x".repeat(257), 257),
        ("é".repeat(129), 257),
        ("x".repeat(5000), 257),
    ] {
        let invocation = parse_args(&args(&["--service", &name, "--", "-"])).unwrap();
        let values = invocation.arguments(TargetPointerWidth::W32);
        assert_eq!(values[6], filter(name.as_bytes()));
        assert_eq!(values[7], number(IntegerWidth::Pointer32, length));
        assert_eq!(values[8], RuntimeValue::Bool(true));
    }
    for name in ["é", "e\u{301}", "\n\t\"\\fn main()", "-"] {
        let invocation = parse_args(&args(&["--service", name, "--", "-"])).unwrap();
        assert_eq!(
            invocation.arguments(TargetPointerWidth::W64)[6],
            filter(name.as_bytes())
        );
    }
}

#[test]
fn source_assembly_reuses_the_application_with_a_fixed_parameterized_entry() {
    let source = application_source().unwrap();
    assert_eq!(source.matches("module main;").count(), 1);
    assert_eq!(source.matches("fn main(").count(), 1);
    let imports: Vec<_> = source
        .lines()
        .filter(|line| line.starts_with("use "))
        .collect();
    assert_eq!(
        imports,
        [
            "use shared::{decimal_begin, decimal_push, quote_json_bytes, utf8_step, put_decimal};",
            "use log_stream::{read_chunk, ReadResult, flush, FlushResult};",
            "use log_stream::write_chunk;",
            "use log_stream::WriteResult;",
        ]
    );
    assert!(source.contains("var state = decimal_begin();"));
    assert!(source.contains("state = decimal_push(state, input[cursor], maximum);"));
    assert!(source.contains("let quoted = quote_json_bytes(group.bytes, length);"));
    assert!(source.contains("var state = utf8_step(0_u8, byte);"));
    assert!(source.contains("state = utf8_step(state, input[cursor]);"));
    assert!(source.contains("let end = put_decimal(inout out, cursor, line);"));
    assert!(source.contains("put_decimal(inout out, start, value)"));
    for name in [
        "decimal_begin",
        "decimal_push",
        "quote_json_bytes",
        "utf8_step",
        "put_decimal",
        "append_u64",
        "decimal_digits",
        "decimal_entry",
    ] {
        assert!(!source.contains(&format!("fn {name}(")));
    }
    assert!(source.contains(include_str!("../../../examples/log-analysis/startup.anvl")));
    assert!(source.contains(include_str!(
        "../../../examples/log-analysis/application.anvl"
    )));
    assert!(source.ends_with("fn main(human: bool, maximum_line: usize, maximum_depth: usize, maximum_service: usize, maximum_groups: usize, minimum: u8, filter: [u8; 256], filter_length: usize, enabled: bool) -> u8 !{io, panic} { run_log(human, maximum_line, maximum_depth, maximum_service, maximum_groups, minimum, filter, filter_length, enabled) }"));
    let injection = "INJECTION_MARKER\"; fn main() {";
    let invocation = parse_args(&args(&["--service", injection, "--", injection])).unwrap();
    assert_eq!(invocation.input(), Path::new(injection));
    assert!(!application_source().unwrap().contains("INJECTION_MARKER"));
}
