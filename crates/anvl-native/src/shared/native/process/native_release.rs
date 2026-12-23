//! One-shot host executable for the verified freestanding scalar ABI only.
use super::*;
use crate::shared::llvm as freestanding;
use ::object::{Architecture, BinaryFormat, Object, ObjectKind, ObjectSymbol, SymbolKind};

fn width(repr: Repr) -> Result<i16, NativeError> {
    match repr.scalar_kind() {
        Some(ScalarType::Bool) => Ok(0),
        Some(ScalarType::Signed(n @ (8 | 16 | 32))) => Ok(-i16::from(n)),
        Some(ScalarType::Unsigned(n @ (8 | 16 | 32))) => Ok(i16::from(n)),
        _ => Err(NativeError::Unsupported("native-release scalar type")),
    }
}

fn driver(sig: &Signature) -> Result<String, NativeError> {
    let count = sig.parameters.len();
    if count > 128
        || sig
            .parameters
            .iter()
            .any(|(_, mode, _)| *mode != ParameterMode::Read)
    {
        return Err(NativeError::Unsupported(
            "native-release requires at most 128 read-only scalar arguments",
        ));
    }
    let mut kinds = Vec::new();
    for &(repr, _, _) in &sig.parameters {
        kinds.push(width(repr)?.to_string());
    }
    kinds.push(width(sig.result)?.to_string());
    let params = if count == 0 {
        "void".to_owned()
    } else {
        vec!["unsigned"; count].join(",")
    };
    let args = (0..count)
        .map(|i| format!("a[{i}]"))
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        "extern unsigned anvl_entry({params});\n#define CALL(a) anvl_entry({args})\n\
         enum {{ count = {count} }};\nstatic const int kinds[] = {{ {} }};\n{}",
        kinds.join(","),
        include_str!("native_release.c")
    ))
}

fn command(path: &Path, directory: &Directory) -> Result<Command, NativeError> {
    let mut cmd = Command::new(path);
    cmd.env_clear().current_dir(&directory.0);
    if cfg!(windows) {
        cmd.env(
            "SystemRoot",
            std::env::var_os("SystemRoot").ok_or(NativeError::Invalid("SystemRoot"))?,
        );
    }
    Ok(cmd)
}

fn checked(cmd: &mut Command, error: fn(String) -> NativeError) -> Result<(), NativeError> {
    let result = cmd.output().map_err(io_error)?;
    if !result.status.success() {
        return Err(error(
            String::from_utf8_lossy(&result.stderr)
                .chars()
                .take(2048)
                .collect(),
        ));
    }
    Ok(())
}

// Like freestanding/boards.py, sum static frames of both acyclic translation
// units. Include return addresses and alignment. Never infer usage from IR size.
fn frames(path: &Path, expected: &str, object: &::object::File<'_>) -> Result<usize, NativeError> {
    let invalid = NativeError::Unsupported("native-release requires static stack evidence");
    let mut total = 0usize;
    let report = fs::read_to_string(path).map_err(io_error)?;
    let mut names = std::collections::BTreeSet::new();
    for row in report.lines() {
        let mut fields = row.rsplitn(3, '\t');
        if fields.next() != Some("static") {
            return Err(invalid);
        }
        let bytes = fields
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or_else(|| invalid.clone())?;
        let name = fields
            .next()
            .and_then(|s| s.rsplit(':').next())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid.clone())?;
        names.insert(name);
        total = total.saturating_add(bytes).saturating_add(16);
    }
    if !names.contains(expected)
        || object.symbols().any(|s| {
            s.is_definition()
                && s.kind() == SymbolKind::Text
                && s.name().map_or(true, |name| !names.contains(name))
        })
    {
        return Err(invalid);
    }
    Ok(total)
}

fn inspect(bytes: &[u8], linked: bool) -> Result<::object::File<'_>, NativeError> {
    let file = ::object::File::parse(bytes).map_err(|e| NativeError::Object(e.to_string()))?;
    let format = if !cfg!(windows) {
        BinaryFormat::Elf
    } else if linked {
        BinaryFormat::Pe
    } else {
        BinaryFormat::Coff
    };
    let kind = if linked {
        ObjectKind::Executable
    } else {
        ObjectKind::Relocatable
    };
    if file.format() != format
        || file.kind() != kind
        || (format != BinaryFormat::Coff && !file.is_64())
        || file.architecture() != Architecture::X86_64
    {
        return Err(NativeError::Invalid("native-release image format"));
    }
    Ok(file)
}

fn check_objects(dir: &Path) -> Result<(), NativeError> {
    let code = fs::read(dir.join("module.o")).map_err(io_error)?;
    let glue = fs::read(dir.join("driver.o")).map_err(io_error)?;
    let component = inspect(&code, false)?;
    let wrapper = inspect(&glue, false)?;
    let mut entry = false;
    for sym in component.symbols() {
        if sym.is_undefined() {
            return Err(NativeError::Unsupported("freestanding object import"));
        }
        if sym.is_global() {
            if entry
                || !sym.is_definition()
                || sym.kind() != SymbolKind::Text
                || sym.name().ok() != Some("anvl_entry")
            {
                return Err(NativeError::Invalid("freestanding object export"));
            }
            entry = true;
        }
    }
    if !entry {
        return Err(NativeError::Invalid("missing freestanding entry"));
    }
    for symbol in wrapper.symbols().filter(|sym| sym.is_undefined()) {
        match symbol.name() {
            Ok("anvl_entry") => (),
            Ok("_setmode" | "_write") if cfg!(windows) => (),
            Ok("write") if cfg!(target_os = "linux") => (),
            _ => return Err(NativeError::Unsupported("native-release driver import")),
        }
    }
    let module = frames(&dir.join("module.su"), "anvl_entry", &component)?;
    let driver = frames(
        &dir.join("driver.su"),
        if cfg!(windows) { "wmain" } else { "main" },
        &wrapper,
    )?;
    // Apply the existing native storage bound to the entire static chain.
    if module.saturating_add(driver) > 16 * 1024 * 1024 {
        return Err(NativeError::Unsupported("native stack storage budget"));
    }
    Ok(())
}

/// Build a trusted, pure scalar component with fixed argv and stdout glue.
/// No worker, linker input, driver or tool options can be supplied by the program.
pub fn save_native_release(
    program: &VerifiedLoweredProgram,
    output: &Path,
    workers: NonZeroUsize,
) -> Result<(), NativeError> {
    if !cfg!(any(
        all(windows, target_env = "msvc"),
        all(target_os = "linux", target_env = "gnu")
    )) {
        return Err(NativeError::Unsupported(
            "native-release requires Windows MSVC or Linux GNU",
        ));
    }
    let host = host_target()?;
    if freestanding::target(host.triple()).ok() != Some(program.target()) {
        return Err(NativeError::Unsupported(
            "native-release requires the freestanding host target",
        ));
    }
    let p = &program.program;
    if p.functions.iter().any(|f| !f.checks.is_empty()) {
        return Err(NativeError::Unsupported(
            "native-release requires no runtime checks",
        ));
    }
    let ir = freestanding::emit(program).map_err(|e| NativeError::Codegen(format!("{e:?}")))?;
    let source = driver(&p.functions[p.entry as usize].signature)?;
    RUNTIME.map_err(|reason| NativeError::Sdk(reason.into()))?;
    let sdk =
        crate::dev_sdk::Sdk::admit(host.triple(), Path::new(env!("ANVL_NATIVE_RUST_SYSROOT")))
            .map_err(NativeError::Sdk)?;
    let clang = sdk.llvm_compiler().map_err(NativeError::Sdk)?;
    sdk.check_link_inputs_with_workers(workers.get())
        .map_err(NativeError::Sdk)?;
    let base = std::env::temp_dir().canonicalize().map_err(io_error)?;
    let mut dir = Directory::reserve(&base, &SEQUENCE)?;
    dir.write("module.ll", ir.as_bytes())?;
    dir.write("driver.c", source.as_bytes())?;
    for (input, obj, usage) in [
        ("module.ll", "module.o", "module.su"),
        ("driver.c", "driver.o", "driver.su"),
    ] {
        dir.stage(obj);
        dir.stage(usage);
        let mut cmd = command(&clang, &dir)?;
        cmd.arg("--no-default-config")
            .arg(format!("--target={}", host.triple()))
            .arg(format!("-march={}", host.cpu()))
            .args([
                "-ffreestanding",
                "-O2",
                "-mno-red-zone",
                "-fstack-usage",
                "-c",
            ]);
        if cfg!(windows) {
            cmd.arg("-mno-incremental-linker-compatible");
        }
        if input == "module.ll" {
            cmd.args(["-x", "ir", "-fno-stack-protector"]);
        } else {
            if cfg!(windows) {
                cmd.arg("-fms-runtime-lib=static");
            }
            cmd.args(["-std=c11", "-nostdinc", "-Wall", "-Wextra", "-Werror"]);
        }
        checked(cmd.args([input, "-o", obj]), NativeError::Codegen)?;
    }
    check_objects(&dir.0)?;
    let image = dir.stage("ordinary.exe");
    let mut link = command(&sdk.linker.path(), &dir)?;
    link.args(sdk.link_args(false));
    if cfg!(windows) {
        link.arg(format!("/threads:{workers}"))
            .arg("/out:ordinary.exe");
    } else {
        link.arg(format!("--threads={workers}"))
            .args(["--gc-sections", "-o", "ordinary.exe"]);
    }
    checked(
        link.args(["driver.o", "module.o"]).args(&sdk.link_after),
        NativeError::Link,
    )?;
    let bytes = fs::read(image).map_err(io_error)?;
    inspect(&bytes, true)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(output).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => NativeError::Invalid("output already exists"),
        _ => io_error(e),
    })?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(io_error)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o700))
            .map_err(io_error)?;
    }
    Ok(())
}
