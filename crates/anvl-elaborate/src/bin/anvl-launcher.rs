//! Packaged applications use only the native runtime and presentation metadata.
#![forbid(unsafe_code)]

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[path = "anvl/display.rs"]
mod display;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[path = "anvl/runtime.rs"]
mod runtime;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() -> std::process::ExitCode {
    runtime::finish(launcher::run())
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() -> std::process::ExitCode {
    eprintln!("anvl: standalone native execution requires Linux x86-64");
    std::process::ExitCode::FAILURE
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod launcher {
    use super::runtime;
    use anvl_elaborate::NominalDisplay;
    use anvl_native::shared::native::Release;
    use anvl_runtime::{MachineInput, RuntimeValue};
    use anvl_semantic::DigestDescriptor;
    use anvl_type::PrimitiveType;
    use std::{
        collections::BTreeMap,
        env,
        io::{self, BufRead, Write},
        path::Path,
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

    // No paths, commands or environment overrides come from the stream.
    // EOF between requests is clean. Never emit a reply until the worker
    // has exited and the complete outcome has passed the usual validation.
    fn batch(
        mut input: impl BufRead,
        mut output: impl Write,
        mut execute: impl FnMut(String) -> Result<String, String>,
    ) -> Result<(), String> {
        let io_error = |e: io::Error| format!("batch I/O failed: {e}");
        while !input.fill_buf().map_err(io_error)?.is_empty() {
            let mut header = [0; 4];
            input
                .read_exact(&mut header)
                .map_err(|_| "truncated batch frame")?;
            let length = u32::from_le_bytes(header) as usize;
            if length > 65_536 {
                return Err("batch input exceeds 65536 bytes".into());
            }
            let mut bytes = vec![0; length];
            input
                .read_exact(&mut bytes)
                .map_err(|_| "truncated batch frame")?;
            let text = String::from_utf8(bytes).map_err(|_| "batch input must be valid UTF-8")?;
            let result = execute(text)?;
            let size = u32::try_from(result.len())
                .ok()
                .and_then(|n| n.checked_add(1))
                .ok_or("batch output exceeds frame size")?;
            output.write_all(&size.to_le_bytes()).map_err(io_error)?;
            writeln!(output, "{result}").map_err(io_error)?;
            output.flush().map_err(io_error)?;
        }
        Ok(())
    }

    pub(super) fn run() -> Result<(), String> {
        // This is a compile-time selection. A portable binary always checks
        // its complete v3 image, regardless of the environment at launch.
        let mut bundle = if option_env!("ANVL_SESSION_TEMPLATE").is_some() {
            Release::session()
        } else {
            Release::current()
        }
        .map_err(|e| format!("standalone admission failed: {e:?}"))?;
        let (display, instances): (Rows<'_, NominalDisplay>, Rows<'_, Box<str>>) =
            serde_json::from_slice(bundle.metadata()).map_err(|_| INVALID_NAMES)?;
        let display = names(display)?;
        let instances = names(instances)?;
        let parameters = bundle
            .parameters()
            .map_err(|e| format!("standalone admission failed: {e:?}"))?;
        let execute = |bundle: &Release, input: MachineInput, unwrap| {
            let result = bundle
                .execute(&input)
                .map_err(|e| format!("native execution failed: {e:?}"))?;
            runtime::render_outcome(&result.observation, &display, &instances, unwrap)
        };
        let mut args = env::args_os().skip(1).peekable();
        if args.peek().is_some_and(|arg| arg == "--batch") {
            args.next();
            let unwrap = match args.next() {
                None => false,
                Some(arg) if arg == "--unwrap" && args.next().is_none() => true,
                _ => return Err("standalone options for batch are --batch [--unwrap]".into()),
            };
            if parameters != [PrimitiveType::Text] {
                return Err("batch requires one read-only text parameter".into());
            }
            let mut first = true;
            return batch(io::stdin().lock(), io::stdout().lock(), |text| {
                let input = machine_input([RuntimeValue::Text(text.into_boxed_str())])?;
                if first {
                    bundle
                        .prepare_batch()
                        .map_err(|e| format!("batch staging failed: {e:?}"))?;
                    first = false;
                }
                execute(&bundle, input, unwrap)
            });
        }
        let (input, unwrap) = arguments(&parameters, args)?;
        let output = execute(&bundle, input, unwrap)?;
        println!("{output}");
        Ok(())
    }
}
