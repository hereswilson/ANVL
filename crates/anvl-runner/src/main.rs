#![forbid(unsafe_code)]

use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    io::{self, Read},
    path::PathBuf,
    process::{self, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const RESULT_SCHEMA_VERSION: &str = "0.4.1";
const RESULT_SCHEMA: &str = "anvl-command-result/0.4.1";
const DEFAULT_TIMEOUT_MS: u64 = 60_000;
const DEFAULT_MAX_OUTPUT_BYTES: usize = 1_048_576;

#[derive(Debug)]
struct Config {
    argv: Vec<String>,
    cwd: PathBuf,
    cwd_text: String,
    environment: BTreeMap<String, String>,
    timeout_ms: u64,
    max_output_bytes: usize,
}

impl Config {
    fn parse(arguments: Vec<OsString>) -> Result<Self, String> {
        let mut cwd = env::current_dir()
            .map_err(|error| format!("cannot read current directory: {error}"))?;
        let mut environment = BTreeMap::new();
        let mut timeout_ms = DEFAULT_TIMEOUT_MS;
        let mut max_output_bytes = DEFAULT_MAX_OUTPUT_BYTES;
        let mut schema_version = RESULT_SCHEMA_VERSION.to_owned();
        let mut index = 0;

        while index < arguments.len() {
            let argument = utf8(&arguments[index], "runner option")?;
            if argument == "--" {
                index += 1;
                break;
            }
            let value = |offset: usize, name: &str| -> Result<String, String> {
                arguments
                    .get(index + offset)
                    .ok_or_else(|| format!("missing value for {name}"))
                    .and_then(|value| utf8(value, name))
            };
            match argument.as_str() {
                "--cwd" => {
                    cwd = PathBuf::from(value(1, "--cwd")?);
                    index += 2;
                }
                "--env" => {
                    let assignment = value(1, "--env")?;
                    let (name, value) = assignment
                        .split_once('=')
                        .ok_or_else(|| "--env requires NAME=VALUE".to_owned())?;
                    if name.is_empty() || name.contains('=') {
                        return Err("environment variable name is invalid".to_owned());
                    }
                    if environment
                        .insert(name.to_owned(), value.to_owned())
                        .is_some()
                    {
                        return Err(format!("duplicate environment variable: {name}"));
                    }
                    index += 2;
                }
                "--timeout-ms" => {
                    timeout_ms = positive_u64(&value(1, "--timeout-ms")?, "--timeout-ms")?;
                    index += 2;
                }
                "--max-output-bytes" => {
                    max_output_bytes = value(1, "--max-output-bytes")?
                        .parse::<usize>()
                        .map_err(|_| "--max-output-bytes requires a positive integer".to_owned())?;
                    if max_output_bytes == 0 {
                        return Err("--max-output-bytes requires a positive integer".to_owned());
                    }
                    index += 2;
                }
                "--schema-version" => {
                    schema_version = value(1, "--schema-version")?;
                    index += 2;
                }
                _ => return Err(format!("unknown runner option: {argument}")),
            }
        }

        if schema_version != RESULT_SCHEMA_VERSION {
            return Err(format!(
                "unsupported result schema version {schema_version}; supported: {RESULT_SCHEMA_VERSION}"
            ));
        }
        if index >= arguments.len() {
            return Err("missing command after --".to_owned());
        }

        let mut argv = arguments[index..]
            .iter()
            .map(|argument| utf8(argument, "command argument"))
            .collect::<Result<Vec<_>, _>>()?;
        let program = PathBuf::from(&argv[0]);
        if !program.is_absolute() {
            return Err("command executable must be an absolute path".to_owned());
        }
        let program = program
            .canonicalize()
            .map_err(|error| format!("cannot resolve command executable: {error}"))?;
        if !program.is_file() {
            return Err("command executable is not a file".to_owned());
        }
        argv[0] = path_text(&program, "command executable")?;

        cwd = cwd
            .canonicalize()
            .map_err(|error| format!("cannot resolve working directory: {error}"))?;
        if !cwd.is_dir() {
            return Err("working directory is not a directory".to_owned());
        }
        let cwd_text = path_text(&cwd, "working directory")?;

        Ok(Self {
            argv,
            cwd,
            cwd_text,
            environment,
            timeout_ms,
            max_output_bytes,
        })
    }
}

#[derive(Default)]
struct Capture {
    data: Vec<u8>,
    truncated: bool,
}

struct RunResult<'a> {
    config: &'a Config,
    status: &'static str,
    exit_code: Option<i32>,
    error: Option<String>,
    stdout: Capture,
    stderr: Capture,
}

impl<'a> RunResult<'a> {
    fn failure(config: &'a Config, status: &'static str, error: String) -> Self {
        Self {
            config,
            status,
            exit_code: None,
            error: Some(error),
            stdout: Capture::default(),
            stderr: Capture::default(),
        }
    }

    fn runner_exit_code(&self) -> i32 {
        match self.status {
            "exited" => self.exit_code.unwrap_or(1),
            "timed_out" => 124,
            "output_limit_exceeded" => 125,
            "spawn_failed" | "runner_error" => 126,
            _ => 126,
        }
    }

    fn to_json(&self) -> String {
        let argv = json_array(&self.config.argv);
        let environment = json_object(&self.config.environment);
        let exit_code = self
            .exit_code
            .map_or_else(|| "null".to_owned(), |value| value.to_string());
        let error = self
            .error
            .as_deref()
            .map_or_else(|| "null".to_owned(), json_string);
        format!(
            "{{\"schema\":{},\"runner_version\":{},\"argv\":{argv},\"cwd\":{},\"environment\":{environment},\"timeout_ms\":{},\"max_output_bytes\":{},\"status\":{},\"exit_code\":{exit_code},\"error\":{error},\"stdout\":{},\"stderr\":{}}}",
            json_string(RESULT_SCHEMA),
            json_string(env!("CARGO_PKG_VERSION")),
            json_string(&self.config.cwd_text),
            self.config.timeout_ms,
            self.config.max_output_bytes,
            json_string(self.status),
            capture_json(&self.stdout),
            capture_json(&self.stderr),
        )
    }
}

fn run_command(config: &Config) -> RunResult<'_> {
    let mut command = Command::new(&config.argv[0]);
    command
        .args(&config.argv[1..])
        .current_dir(&config.cwd)
        .env_clear()
        .envs(&config.environment)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => return RunResult::failure(config, "spawn_failed", error.to_string()),
    };
    let stdout = child.stdout.take().expect("piped stdout is available");
    let stderr = child.stderr.take().expect("piped stderr is available");
    let output_limit_reached = Arc::new(AtomicBool::new(false));
    let stdout_handle = capture_thread(
        stdout,
        config.max_output_bytes,
        Arc::clone(&output_limit_reached),
    );
    let stderr_handle = capture_thread(
        stderr,
        config.max_output_bytes,
        Arc::clone(&output_limit_reached),
    );

    let started = Instant::now();
    let timeout = Duration::from_millis(config.timeout_ms);
    let (mut status, mut exit_code) = loop {
        if output_limit_reached.load(Ordering::Acquire) {
            if let Err(error) = terminate(&mut child) {
                return RunResult::failure(config, "runner_error", error);
            }
            break ("output_limit_exceeded", None);
        }
        match child.try_wait() {
            Ok(Some(exit_status)) => break ("exited", exit_status.code()),
            Ok(None) => {}
            Err(error) => {
                let message = format!("cannot query child status: {error}");
                if let Err(terminate_error) = terminate(&mut child) {
                    return RunResult::failure(
                        config,
                        "runner_error",
                        format!("{message}; {terminate_error}"),
                    );
                }
                return RunResult::failure(config, "runner_error", message);
            }
        }
        if started.elapsed() >= timeout {
            if let Err(error) = terminate(&mut child) {
                return RunResult::failure(config, "runner_error", error);
            }
            break ("timed_out", None);
        }
        thread::sleep(Duration::from_millis(5));
    };

    let stdout = join_capture(stdout_handle);
    let stderr = join_capture(stderr_handle);
    let (stdout, stderr) = match (stdout, stderr) {
        (Ok(stdout), Ok(stderr)) => (stdout, stderr),
        (stdout, stderr) => {
            let errors = [stdout.err(), stderr.err()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("; ");
            return RunResult::failure(config, "runner_error", errors);
        }
    };
    if stdout.truncated || stderr.truncated {
        status = "output_limit_exceeded";
        exit_code = None;
    }

    RunResult {
        config,
        status,
        exit_code,
        error: None,
        stdout,
        stderr,
    }
}

fn capture_thread<R: Read + Send + 'static>(
    reader: R,
    limit: usize,
    output_limit_reached: Arc<AtomicBool>,
) -> thread::JoinHandle<io::Result<Capture>> {
    thread::spawn(move || read_limited(reader, limit, output_limit_reached))
}

fn read_limited<R: Read>(
    mut reader: R,
    limit: usize,
    output_limit_reached: Arc<AtomicBool>,
) -> io::Result<Capture> {
    let mut capture = Capture {
        data: Vec::with_capacity(limit.min(8_192)),
        truncated: false,
    };
    let mut buffer = [0_u8; 8_192];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            return Ok(capture);
        }
        let remaining = limit - capture.data.len();
        let retained = read.min(remaining);
        capture.data.extend_from_slice(&buffer[..retained]);
        if retained < read {
            capture.truncated = true;
            output_limit_reached.store(true, Ordering::Release);
            return Ok(capture);
        }
    }
}

fn terminate(child: &mut process::Child) -> Result<(), String> {
    // ponytail: only the direct child is killed; add job objects/process groups when command trees are admitted.
    if let Err(kill_error) = child.kill() {
        return match child.try_wait() {
            Ok(Some(_)) => Ok(()),
            Ok(None) | Err(_) => Err(format!("cannot terminate child: {kill_error}")),
        };
    }
    child
        .wait()
        .map(|_| ())
        .map_err(|error| format!("cannot reap child: {error}"))
}

fn join_capture(handle: thread::JoinHandle<io::Result<Capture>>) -> Result<Capture, String> {
    handle
        .join()
        .map_err(|_| "output capture thread panicked".to_owned())?
        .map_err(|error| format!("output capture failed: {error}"))
}

fn utf8(value: &OsString, label: &str) -> Result<String, String> {
    value
        .clone()
        .into_string()
        .map_err(|_| format!("{label} is not valid Unicode"))
}

fn path_text(path: &std::path::Path, label: &str) -> Result<String, String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{label} is not valid Unicode"))
}

fn positive_u64(value: &str, name: &str) -> Result<u64, String> {
    let parsed = value
        .parse::<u64>()
        .map_err(|_| format!("{name} requires a positive integer"))?;
    if parsed == 0 {
        return Err(format!("{name} requires a positive integer"));
    }
    Ok(parsed)
}

fn json_string(value: &str) -> String {
    let mut result = String::with_capacity(value.len() + 2);
    result.push('"');
    for character in value.chars() {
        match character {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\u{08}' => result.push_str("\\b"),
            '\u{0c}' => result.push_str("\\f"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            character if character <= '\u{1f}' => {
                result.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => result.push(character),
        }
    }
    result.push('"');
    result
}

fn json_array(values: &[String]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| json_string(value))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn json_object(values: &BTreeMap<String, String>) -> String {
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(name, value)| format!("{}:{}", json_string(name), json_string(value)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn capture_json(capture: &Capture) -> String {
    format!(
        "{{\"encoding\":\"base64\",\"data\":{},\"captured_byte_count\":{},\"truncated\":{}}}",
        json_string(&base64(&capture.data)),
        capture.data.len(),
        capture.truncated,
    )
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let bits = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        encoded.push(TABLE[((bits >> 18) & 0x3f) as usize] as char);
        encoded.push(TABLE[((bits >> 12) & 0x3f) as usize] as char);
        encoded.push(if chunk.len() > 1 {
            TABLE[((bits >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        encoded.push(if chunk.len() > 2 {
            TABLE[(bits & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    encoded
}

fn usage() -> &'static str {
    "Usage: anvl-runner [--cwd PATH] [--env NAME=VALUE] [--timeout-ms N] \
[--max-output-bytes N] [--schema-version 0.4.1] -- ABSOLUTE_PROGRAM [ARG ...]"
}

fn main() {
    let arguments = env::args_os().skip(1).collect::<Vec<_>>();
    if arguments.len() == 1 && arguments[0] == "--help" {
        println!("{}", usage());
        return;
    }
    if arguments.len() == 1 && arguments[0] == "--version" {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let config = match Config::parse(arguments) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}\n{}", usage());
            process::exit(2);
        }
    };
    let result = run_command(&config);
    println!("{}", result.to_json());
    process::exit(result.runner_exit_code());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding_is_stable() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(json_string("a\n\"b\\"), "\"a\\n\\\"b\\\\\"");
    }

    #[test]
    fn configuration_is_explicit_and_sorted() {
        let cwd = env::current_dir().unwrap();
        let executable = env::current_exe().unwrap();
        let config = Config::parse(vec![
            "--cwd".into(),
            cwd.into_os_string(),
            "--env".into(),
            "Z=last".into(),
            "--env".into(),
            "A=first".into(),
            "--schema-version".into(),
            RESULT_SCHEMA_VERSION.into(),
            "--".into(),
            executable.into_os_string(),
            "argument".into(),
        ])
        .unwrap();
        assert_eq!(config.environment.keys().collect::<Vec<_>>(), [&"A", &"Z"]);
        assert_eq!(config.argv[1], "argument");
    }

    #[test]
    fn duplicate_environment_is_rejected() {
        let executable = env::current_exe().unwrap();
        let error = Config::parse(vec![
            "--env".into(),
            "A=first".into(),
            "--env".into(),
            "A=second".into(),
            "--".into(),
            executable.into_os_string(),
        ])
        .unwrap_err();
        assert_eq!(error, "duplicate environment variable: A");
    }
}
