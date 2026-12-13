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
    use std::{collections::BTreeMap, env, path::Path};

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

    fn arguments(parameters: &[PrimitiveType]) -> Result<(MachineInput, bool), String> {
        let mut args = env::args_os().skip(1);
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
        let input = MachineInput::new(parsed, [], [], runtime::limits())
            .map_err(|e| format!("invalid execution input: {e:?}"))?
            .with_sufficient_resources();
        Ok((input, unwrap))
    }

    pub(super) fn run() -> Result<(), String> {
        // This is a compile-time selection. A portable binary always checks
        // its complete v3 image, regardless of the environment at launch.
        let bundle = if option_env!("ANVL_SESSION_TEMPLATE").is_some() {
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
        let (input, unwrap) = arguments(&parameters)?;
        let result = bundle
            .execute(&input)
            .map_err(|e| format!("native execution failed: {e:?}"))?;
        let output = runtime::render_outcome(&result.observation, &display, &instances, unwrap)?;
        println!("{output}");
        Ok(())
    }
}
