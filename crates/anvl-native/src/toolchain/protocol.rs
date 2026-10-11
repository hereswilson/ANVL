use super::ToolchainError;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;

const MAX_ENVELOPE_BYTES: usize = 12 * 1024 * 1024;
const MAX_CAPTURE_BYTES: u64 = 4_194_304;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultEnvelope {
    schema: String,
    runner_version: String,
    argv: Vec<String>,
    cwd: String,
    environment: Environment,
    timeout_ms: u64,
    max_output_bytes: u64,
    status: String,
    exit_code: Nullable<i32>,
    error: Nullable<String>,
    stdout: Capture,
    stderr: Capture,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Environment {
    #[serde(rename = "LANG")]
    lang: String,
    #[serde(rename = "LC_ALL")]
    lc_all: String,
    #[serde(rename = "TMPDIR")]
    tmpdir: String,
}

// Unlike Option fields, these must be present even when their value is null.
#[derive(Deserialize)]
#[serde(untagged)]
enum Nullable<T> {
    Value(T),
    Null(()),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    encoding: String,
    data: String,
    captured_byte_count: u64,
    truncated: bool,
}

impl Capture {
    fn bytes(&self) -> Result<Vec<u8>, ToolchainError> {
        // Check the envelope and encoded lengths before allocating decoded output.
        if self.encoding != "base64"
            || self.captured_byte_count > MAX_CAPTURE_BYTES
            || self.data.len() as u64 != self.captured_byte_count.div_ceil(3) * 4
        {
            return Err(ToolchainError::Runner);
        }
        // STANDARD requires canonical padding and rejects nonzero trailing bits.
        let decoded = STANDARD
            .decode(&self.data)
            .map_err(|_| ToolchainError::Runner)?;
        if decoded.len() as u64 != self.captured_byte_count {
            return Err(ToolchainError::Runner);
        }
        Ok(decoded)
    }
}

pub(super) fn decode(
    bytes: &[u8],
    expected_argv: &[String],
    expected_cwd: &str,
) -> Result<Vec<u8>, ToolchainError> {
    if bytes.len() > MAX_ENVELOPE_BYTES {
        return Err(ToolchainError::Runner);
    }
    let result: ResultEnvelope =
        serde_json::from_slice(bytes).map_err(|_| ToolchainError::Runner)?;
    if result.schema != "anvl-command-result/0.4.1"
        || result.runner_version != "0.0.0"
        || result.argv != expected_argv
        || result.cwd != expected_cwd
        || result.environment.lang != "C"
        || result.environment.lc_all != "C"
        || result.environment.tmpdir != expected_cwd
        || result.timeout_ms != 60_000
        || result.max_output_bytes != MAX_CAPTURE_BYTES
    {
        return Err(ToolchainError::Runner);
    }
    let stdout = result.stdout.bytes()?;
    result.stderr.bytes()?;
    let succeeded = match (&*result.status, &result.exit_code, &result.error) {
        ("exited", Nullable::Value(0), Nullable::Null(())) => true,
        ("exited", _, Nullable::Null(())) => false,
        ("timed_out" | "output_limit_exceeded", Nullable::Null(()), Nullable::Null(())) => false,
        ("spawn_failed" | "runner_error", Nullable::Null(()), Nullable::Value(_)) => false,
        _ => return Err(ToolchainError::Runner),
    };
    if !succeeded || result.stdout.truncated || result.stderr.truncated {
        return Err(ToolchainError::ToolFailure);
    }
    Ok(stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    // Literal runner wire format, independently specified rather than emitted by the parser.
    const GOLDEN: &str = r#"{"schema":"anvl-command-result/0.4.1","runner_version":"0.0.0","argv":["/tools/clang","--version"],"cwd":"/scratch","environment":{"LANG":"C","LC_ALL":"C","TMPDIR":"/scratch"},"timeout_ms":60000,"max_output_bytes":4194304,"status":"exited","exit_code":0,"error":null,"stdout":{"encoding":"base64","data":"Y2xhbmcK","captured_byte_count":6,"truncated":false},"stderr":{"encoding":"base64","data":"","captured_byte_count":0,"truncated":false}}"#;

    fn parse(bytes: &[u8]) -> Result<Vec<u8>, ToolchainError> {
        decode(
            bytes,
            &["/tools/clang".into(), "--version".into()],
            "/scratch",
        )
    }

    fn changed(path: &[&str], value: Value) -> Vec<u8> {
        let mut envelope: Value = serde_json::from_str(GOLDEN).unwrap();
        let mut target = &mut envelope;
        for key in path {
            target = &mut target[*key];
        }
        *target = value;
        serde_json::to_vec(&envelope).unwrap()
    }

    #[test]
    fn literal_complete_result_returns_stdout_bytes() {
        assert_eq!(parse(GOLDEN.as_bytes()), Ok(b"clang\n".to_vec()));
        assert_eq!(
            parse(format!(" \n{GOLDEN}\n").as_bytes()),
            Ok(b"clang\n".to_vec())
        );
        let binary = GOLDEN
            .replace("Y2xhbmcK", "AP8=")
            .replace("\"captured_byte_count\":6", "\"captured_byte_count\":2");
        assert_eq!(parse(binary.as_bytes()), Ok(vec![0, 255]));
        assert_eq!(
            parse(binary.replace("AP8=", "AP9=").as_bytes()),
            Err(ToolchainError::Runner)
        );
    }

    #[test]
    fn malformed_schema_identity_and_capture_are_runner_errors() {
        for bytes in [
            b"".to_vec(),
            b"null".to_vec(),
            b"[]".to_vec(),
            b"{}".to_vec(),
            format!("{GOLDEN}{GOLDEN}").into_bytes(),
            format!("{GOLDEN} noise").into_bytes(),
            vec![b' '; 12 * 1024 * 1024 + 1],
        ] {
            assert_eq!(parse(&bytes), Err(ToolchainError::Runner));
        }
        for (path, value) in [
            (vec!["schema"], json!("anvl-command-result/0.4.2")),
            (vec!["runner_version"], json!("1.0.0")),
            (vec!["argv"], json!(["/tools/clang", "--help"])),
            (vec!["cwd"], json!("/elsewhere")),
            (vec!["environment", "LANG"], json!("en_US.UTF-8")),
            (vec!["environment", "LC_ALL"], json!("en_US.UTF-8")),
            (vec!["environment", "TMPDIR"], json!("/elsewhere")),
            (vec!["environment", "PATH"], json!("/tools")),
            (vec!["timeout_ms"], json!(60001)),
            (vec!["max_output_bytes"], json!(4194305)),
            (vec!["status"], json!("future_status")),
            (vec!["exit_code"], json!(false)),
            (
                vec!["exit_code"],
                json!({"$serde_json::private::Number":"0"}),
            ),
            (vec!["exit_code"], json!(2147483648_i64)),
            (vec!["error"], json!(false)),
            (vec!["error"], json!("unexpected error")),
            (vec!["stdout", "encoding"], json!("utf8")),
            (vec!["stdout", "data"], json!("Y2xhbmcK\n")),
            (vec!["stdout", "data"], json!("Zh==")),
            (vec!["stdout", "data"], json!("Zg")),
            (vec!["stdout", "captured_byte_count"], json!(true)),
            (vec!["stdout", "captured_byte_count"], json!(6.0)),
            (
                vec!["stdout", "captured_byte_count"],
                json!({"$serde_json::private::Number":"6"}),
            ),
            (vec!["stdout", "captured_byte_count"], json!(5)),
            (vec!["stdout", "captured_byte_count"], json!(4194305)),
            (vec!["stderr", "data"], json!("?")),
            (vec!["stderr", "captured_byte_count"], json!(-1)),
            (vec!["stderr", "truncated"], json!(0)),
            (vec!["stdout", "data"], json!("A".repeat(5_592_409))),
        ] {
            assert_eq!(
                parse(&changed(&path, value)),
                Err(ToolchainError::Runner),
                "{path:?}"
            );
        }
    }

    #[test]
    fn omitted_unknown_and_duplicate_keys_are_rejected() {
        let mut envelope: Value = serde_json::from_str(GOLDEN).unwrap();
        for key in envelope
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>()
        {
            let removed = envelope.as_object_mut().unwrap().remove(&key).unwrap();
            assert_eq!(
                parse(&serde_json::to_vec(&envelope).unwrap()),
                Err(ToolchainError::Runner),
                "missing {key}"
            );
            envelope.as_object_mut().unwrap().insert(key, removed);
        }
        for (needle, replacement) in [
            (
                "\"schema\":",
                "\"schema\":\"anvl-command-result/0.4.1\",\"schema\":",
            ),
            ("\"error\":null", "\"error\":null,\"error\":null"),
            ("\"LANG\":\"C\"", "\"LANG\":\"C\",\"LANG\":\"C\""),
            (
                "\"captured_byte_count\":6",
                "\"captured_byte_count\":6,\"captured_byte_count\":6",
            ),
            ("\"schema\":", "\"extra\":null,\"schema\":"),
            (
                "\"encoding\":\"base64\"",
                "\"extra\":null,\"encoding\":\"base64\"",
            ),
        ] {
            assert_eq!(
                parse(GOLDEN.replace(needle, replacement).as_bytes()),
                Err(ToolchainError::Runner)
            );
        }
        for object in ["stdout", "stderr", "environment"] {
            let mut envelope: Value = serde_json::from_str(GOLDEN).unwrap();
            for key in envelope[object]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<Vec<_>>()
            {
                let removed = envelope[object]
                    .as_object_mut()
                    .unwrap()
                    .remove(&key)
                    .unwrap();
                assert_eq!(
                    parse(&serde_json::to_vec(&envelope).unwrap()),
                    Err(ToolchainError::Runner),
                    "missing {object}.{key}"
                );
                envelope[object]
                    .as_object_mut()
                    .unwrap()
                    .insert(key, removed);
            }
        }
    }

    #[test]
    fn valid_tool_failures_never_return_partial_output() {
        assert_eq!(
            parse(&changed(&["exit_code"], json!(1))),
            Err(ToolchainError::ToolFailure)
        );
        assert_eq!(
            parse(&changed(&["exit_code"], Value::Null)),
            Err(ToolchainError::ToolFailure)
        );
        for channel in ["stdout", "stderr"] {
            assert_eq!(
                parse(&changed(&[channel, "truncated"], json!(true))),
                Err(ToolchainError::ToolFailure)
            );
        }
        for status in [
            "timed_out",
            "output_limit_exceeded",
            "spawn_failed",
            "runner_error",
        ] {
            let mut envelope: Value = serde_json::from_str(GOLDEN).unwrap();
            envelope["status"] = json!(status);
            envelope["exit_code"] = Value::Null;
            if matches!(status, "spawn_failed" | "runner_error") {
                envelope["error"] = json!("tool unavailable");
            }
            assert_eq!(
                parse(&serde_json::to_vec(&envelope).unwrap()),
                Err(ToolchainError::ToolFailure),
                "{status}"
            );
        }
        for status in [
            "timed_out",
            "output_limit_exceeded",
            "spawn_failed",
            "runner_error",
        ] {
            // These still carry the success envelope's exit_code=0/error=null, an invalid shape.
            assert_eq!(
                parse(&changed(&["status"], json!(status))),
                Err(ToolchainError::Runner)
            );
        }
    }
}
