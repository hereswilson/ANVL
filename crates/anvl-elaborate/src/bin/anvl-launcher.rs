//! Packaged applications use only the native runtime and presentation metadata.
#![forbid(unsafe_code)]

#[cfg(anvl_native_sdk)]
#[path = "anvl/display.rs"]
mod display;
#[cfg(anvl_native_sdk)]
#[path = "anvl/runtime.rs"]
mod runtime;

#[cfg(anvl_native_sdk)]
fn main() -> std::process::ExitCode {
    runtime::finish(launcher::run())
}

#[cfg(not(anvl_native_sdk))]
fn main() -> std::process::ExitCode {
    eprintln!("anvl: build the standalone launcher with the pinned Linux or Windows x86-64 SDK");
    std::process::ExitCode::FAILURE
}

#[cfg(anvl_native_sdk)]
mod launcher {
    use super::runtime;
    use anvl_elaborate::NominalDisplay;
    use anvl_native::shared::native::Release;
    use anvl_runtime::{MachineInput, RuntimeValue};
    use anvl_semantic::DigestDescriptor;
    use anvl_type::PrimitiveType;
    use std::{collections::BTreeMap, env, path::Path};

    #[cfg(target_os = "linux")]
    use std::{
        io::{self, BufRead, Read, Write},
        os::fd::AsFd,
    };

    type Rows<'a, T> = Vec<(&'a str, &'a str, T)>;
    const INVALID_NAMES: &str = "standalone admission failed: invalid display names";
    const USAGE: &str = "standalone options are --input, --unwrap and -- before literal arguments";

    fn names<T>(rows: Rows<'_, T>) -> Result<BTreeMap<DigestDescriptor, T>, &'static str> {
        let mut names = BTreeMap::new();
        for (domain, digest, value) in rows {
            let key = DigestDescriptor::parse("anvl-digest/1", domain, "sha256", digest)
                .map_err(|_| INVALID_NAMES)?;
            if names.insert(key, value).is_some() {
                return Err(INVALID_NAMES);
            }
        }
        Ok(names)
    }

    fn arguments(
        parameters: &[PrimitiveType],
        mut args: impl Iterator<Item = std::ffi::OsString>,
    ) -> Result<(MachineInput, bool), String> {
        let mut positional = false;
        let mut unwrap = false;
        let mut path = None;
        let mut values = Vec::new();
        while let Some(arg) = args.next() {
            let text = arg.to_str().ok_or(USAGE)?;
            if positional || !text.starts_with("--") {
                if values.len() == 128 {
                    return Err(USAGE.into());
                }
                values.push(arg.into_string().map_err(|_| USAGE)?);
            } else {
                match text {
                    "--" => positional = true,
                    "--unwrap" => unwrap = true,
                    "--input" if path.is_none() => path = Some(args.next().ok_or(USAGE)?),
                    _ => return Err(USAGE.into()),
                }
            }
        }
        if let Some(path) = path {
            if !values.is_empty() {
                return Err(USAGE.into());
            }
            if parameters != [PrimitiveType::Text] {
                return Err("file and HTTP input require a single read-only text parameter".into());
            }
            values.push(runtime::read_input(Path::new(&path))?);
        }
        if values.len() != parameters.len() {
            return Err(
                "argument admission failed: arguments must match read-only scalar entry parameters"
                    .into(),
            );
        }
        let parsed = values.into_iter().zip(parameters).map(|(text, &ty)| {
            if ty == PrimitiveType::Text {
                if parameters.len() != 1 || text.len() > 65_536 {
                    return Err("argument admission failed: native text entry requires one text argument of at most 65536 bytes");
                }
                return Ok(RuntimeValue::Text(text.into_boxed_str()));
            }
            runtime::parse_argument(&text, ty)
        }).collect::<Result<Vec<_>, _>>()?;
        // Parsing keeps all 128 bits. Check the precise entry widths before
        // creating an input, including the 64-bit target's usize.
        for value in &parsed {
            let fits = match *value {
                RuntimeValue::Signed { width, value } if width.bits() < 128 => {
                    let limit = 1_i128 << (width.bits() - 1);
                    (-limit..limit).contains(&value)
                }
                RuntimeValue::Unsigned { width, value } if width.bits() < 128 => {
                    value < 1_u128 << width.bits()
                }
                _ => true,
            };
            if !fits {
                return Err("argument admission failed: TypeMismatch".into());
            }
        }
        Ok((machine_input(parsed)?, unwrap))
    }

    fn machine_input(
        values: impl IntoIterator<Item = RuntimeValue>,
    ) -> Result<MachineInput, String> {
        MachineInput::new(values, [], [], runtime::limits())
            .map_err(|e| format!("invalid execution input: {e:?}"))
            .map(MachineInput::with_sufficient_resources)
    }

    #[cfg(target_os = "linux")]
    fn batch_error(e: io::Error) -> String {
        match e.kind() {
            io::ErrorKind::UnexpectedEof => "truncated batch frame".into(),
            io::ErrorKind::TimedOut => "prewarmed worker timed out".into(),
            _ => format!("batch I/O failed: {e}"),
        }
    }

    #[cfg(target_os = "linux")]
    fn request(mut read: impl FnMut(&mut [u8]) -> io::Result<()>) -> Result<MachineInput, String> {
        let mut header = [0; 4];
        read(&mut header).map_err(batch_error)?;
        let length = u32::from_le_bytes(header) as usize;
        if length > 65_536 {
            return Err("batch input exceeds 65536 bytes".into());
        }
        let mut bytes = vec![0; length];
        read(&mut bytes).map_err(batch_error)?;
        let text = String::from_utf8(bytes).map_err(|_| "batch input must be valid UTF-8")?;
        machine_input([RuntimeValue::Text(text.into_boxed_str())])
    }

    #[cfg(target_os = "linux")]
    fn reply(mut output: impl Write, result: &str) -> Result<(), String> {
        let size = u32::try_from(result.len())
            .ok()
            .and_then(|n| n.checked_add(1))
            .ok_or("batch output exceeds frame size")?;
        output.write_all(&size.to_le_bytes()).map_err(batch_error)?;
        writeln!(output, "{result}").map_err(batch_error)?;
        output.flush().map_err(batch_error)
    }

    // A reservation is separate from the length, so the caller need not
    // know the input yet. No spare child is left waiting between requests.
    #[cfg(target_os = "linux")]
    fn prewarmed(
        bundle: &mut Release,
        render: impl Fn(anvl_native::shared::native::Execution) -> Result<String, String>,
    ) -> Result<(), String> {
        // Avoid stdin read-ahead: each partial read after READY is polled
        // against the absolute deadline, including the header.
        let mut input = std::fs::File::from(
            io::stdin()
                .as_fd()
                .try_clone_to_owned()
                .map_err(batch_error)?,
        );
        let mut output = std::fs::File::from(
            io::stdout()
                .as_fd()
                .try_clone_to_owned()
                .map_err(batch_error)?,
        );
        let mut marker = [0; 4];
        let mut first = true;
        let failed = |e| format!("native execution failed: {e:?}");
        while input.read(&mut marker[..1]).map_err(batch_error)? != 0 {
            input.read_exact(&mut marker[1..]).map_err(batch_error)?;
            if marker != [0xff; 4] {
                return Err("expected a worker reservation".into());
            }
            if first {
                bundle.prepare_batch().map_err(failed)?;
                first = false;
            }
            let worker = bundle.prewarm().map_err(failed)?;
            worker.announce(&mut output).map_err(batch_error)?;
            let values = request(|buf| worker.read_exact(&mut input, buf))?;
            let execution = worker.execute(&values).map_err(failed)?;
            reply(&mut output, &render(execution)?)?;
        }
        Ok(())
    }

    pub(super) fn run() -> Result<(), String> {
        // This is a compile-time selection. A portable binary always checks
        // its complete v3 image, regardless of the environment at launch.
        #[cfg(target_os = "linux")]
        let bundle = if option_env!("ANVL_SESSION_TEMPLATE").is_some() {
            Release::session()
        } else {
            Release::current()
        }
        .map_err(|e| format!("standalone admission failed: {e:?}"))?;
        #[cfg(windows)]
        let bundle =
            Release::current().map_err(|e| format!("standalone admission failed: {e:?}"))?;
        let (display, instances): (Rows<'_, NominalDisplay>, Rows<'_, Box<str>>) =
            serde_json::from_slice(bundle.metadata()).map_err(|_| INVALID_NAMES)?;
        let display = names(display)?;
        let instances = names(instances)?;
        let parameters = bundle
            .parameters()
            .map_err(|e| format!("standalone admission failed: {e:?}"))?;
        #[cfg(target_os = "linux")]
        let execute = |bundle: &Release, input: MachineInput, unwrap| {
            let result = bundle
                .execute(&input)
                .map_err(|e| format!("native execution failed: {e:?}"))?;
            runtime::render_outcome(&result.observation, &display, &instances, unwrap)
        };
        let args = env::args_os().skip(1);
        #[cfg(target_os = "linux")]
        let mut args = args.peekable();
        #[cfg(target_os = "linux")]
        if args.peek().is_some_and(|arg| arg == "--batch") {
            let mut bundle = bundle;
            args.next();
            let prewarm = args.next_if(|arg| arg == "--prewarm").is_some();
            let unwrap = match args.next() {
                None => false,
                Some(arg) if arg == "--unwrap" && args.next().is_none() => true,
                _ => {
                    return Err(
                        "standalone options for batch are --batch [--prewarm] [--unwrap]".into(),
                    );
                }
            };
            if parameters != [PrimitiveType::Text] {
                return Err("batch requires one read-only text parameter".into());
            }
            if prewarm {
                return prewarmed(&mut bundle, |execution| {
                    runtime::render_outcome(&execution.observation, &display, &instances, unwrap)
                });
            }
            let mut first = true;
            let mut stream = io::stdin().lock();
            let mut output = io::stdout().lock();
            while !stream.fill_buf().map_err(batch_error)?.is_empty() {
                let input = request(|buf| stream.read_exact(buf))?;
                if first {
                    bundle
                        .prepare_batch()
                        .map_err(|e| format!("batch staging failed: {e:?}"))?;
                    first = false;
                }
                reply(&mut output, &execute(&bundle, input, unwrap)?)?;
            }
            return Ok(());
        }
        let (input, unwrap) = arguments(&parameters, args)?;
        #[cfg(target_os = "linux")]
        let result = bundle.execute_once(&input);
        #[cfg(windows)]
        let result = bundle.execute(&input);
        let result = result.map_err(|e| format!("native execution failed: {e:?}"))?;
        let output = runtime::render_outcome(&result.observation, &display, &instances, unwrap)?;
        println!("{output}");
        Ok(())
    }
}
