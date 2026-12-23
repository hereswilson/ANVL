//! Link a one-shot, metered, private AppContainer stream worker.
//! The compiler never runs this image. Only the fixed supervisor can do so.

use super::{NativeError, RUNTIME, StreamObject, Target, process};
use ::object::{Architecture, BinaryFormat, Object, ObjectKind};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fmt::Write as _,
    fs::{self, OpenOptions},
    io::Write as _,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

const STAGED: &[&str] = &[
    "module.o",
    "native_runtime.c",
    "native_aggregate_runtime.h",
    "native_owned_runtime.h",
    "native_csv_runtime.h",
    "csv_meter_compact.h",
    "stream_sites.h",
    "runtime.o",
    "program.exe",
];
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

// Bind the public reporting fields to the private construction witness.
// A private unit marker alone does not prevent replacing public Vec/String fields.
pub(super) fn stream_seal(
    object: &[u8],
    contract: &[u8; 32],
    meter: &str,
    sites: &[(u64, u32)],
    ir: &str,
) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"ANVL-private-stream-object/1\0");
    hash.update(contract);
    for bytes in [object, meter.as_bytes(), ir.as_bytes()] {
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    hash.update((sites.len() as u64).to_le_bytes());
    for &(site, op) in sites {
        hash.update(site.to_le_bytes());
        hash.update(op.to_le_bytes());
    }
    hash.finalize().into()
}

fn io_error(error: std::io::Error) -> NativeError {
    NativeError::Process(error.to_string())
}

// An exclusive directory grants ownership of only these fixed staging names.
// No worker, object or header can be loaded from an external path.
struct Stage(PathBuf);

impl Stage {
    fn reserve() -> Result<Self, NativeError> {
        let base = std::env::temp_dir().canonicalize().map_err(io_error)?;
        for _ in 0..16 {
            let path = base.join(format!(
                "anvl-stream-{}-{}",
                std::process::id(),
                SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(io_error(err)),
            }
        }
        Err(NativeError::Process(
            "native stream staging names exhausted".into(),
        ))
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), NativeError> {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.0.join(name))
            .and_then(|mut file| file.write_all(bytes))
            .map_err(io_error)
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        for name in STAGED {
            let _ = fs::remove_file(self.0.join(name));
        }
        let _ = fs::remove_dir(&self.0);
    }
}

fn inspect(bytes: &[u8], linked: bool) -> Result<(), NativeError> {
    let file = ::object::File::parse(bytes).map_err(|e| NativeError::Object(e.to_string()))?;
    let (format, kind) = if linked {
        (BinaryFormat::Pe, ObjectKind::Executable)
    } else {
        (BinaryFormat::Coff, ObjectKind::Relocatable)
    };
    if file.format() != format || file.kind() != kind || file.architecture() != Architecture::X86_64
    {
        return Err(NativeError::Invalid("private stream worker image format"));
    }
    Ok(())
}

fn site_header(sites: &[(u64, u32)]) -> Result<String, NativeError> {
    let mut seen = BTreeSet::new();
    let mut header =
        String::from("static const struct { uint64_t site; uint32_t op; } stream_sites[] = {\n");
    if sites.is_empty() {
        return Err(NativeError::Invalid("missing private stream sites"));
    }
    for &(site, op) in sites {
        if !(1..=3).contains(&op) || !seen.insert(site) {
            return Err(NativeError::Invalid("private stream site table"));
        }
        writeln!(header, "    {{ UINT64_C({site}), UINT32_C({op}) }},").unwrap();
    }
    header.push_str("};\n");
    Ok(header)
}

/// Link only the sealed object from the verified stream compilation route.
/// The output must be fresh. The child requires AppContainer and Job membership.
#[doc(hidden)]
pub fn save_stream_worker(
    object: &StreamObject,
    output: &Path,
    workers: NonZeroUsize,
) -> Result<(), NativeError> {
    if process::host_target()? != Target::WindowsX64V2 {
        return Err(NativeError::Unsupported(
            "private stream worker requires Windows x64",
        ));
    }
    if object.seal
        != stream_seal(
            &object.object,
            &object.contract,
            &object.meter,
            &object.sites,
            &object.ir,
        )
    {
        return Err(NativeError::Invalid("private stream object seal"));
    }
    inspect(&object.object, false)?;
    let sites = site_header(&object.sites)?;
    RUNTIME.map_err(|reason| NativeError::Sdk(reason.into()))?;
    let sdk = crate::dev_sdk::Sdk::admit(
        Target::WindowsX64V2.triple(),
        Path::new(env!("ANVL_NATIVE_RUST_SYSROOT")),
    )
    .map_err(NativeError::Sdk)?;
    sdk.check_link_inputs_with_workers(workers.get())
        .map_err(NativeError::Sdk)?;
    let stage = Stage::reserve()?;
    stage.write("module.o", &object.object)?;
    stage.write("csv_meter_compact.h", object.meter.as_bytes())?;
    stage.write("stream_sites.h", sites.as_bytes())?;
    for (name, bytes) in [
        (
            "native_runtime.c",
            include_bytes!("stream_worker/native_runtime.c").as_slice(),
        ),
        (
            "native_aggregate_runtime.h",
            include_bytes!("stream_worker/native_aggregate_runtime.h").as_slice(),
        ),
        (
            "native_owned_runtime.h",
            include_bytes!("stream_worker/native_owned_runtime.h").as_slice(),
        ),
        (
            "native_csv_runtime.h",
            include_bytes!("stream_worker/native_csv_runtime.h").as_slice(),
        ),
    ] {
        stage.write(name, bytes)?;
    }
    sdk.compile_runtime(
        &stage.0.join("native_runtime.c"),
        &stage.0.join("runtime.o"),
    )
    .map_err(NativeError::Sdk)?;
    inspect(
        &fs::read(stage.0.join("runtime.o")).map_err(io_error)?,
        false,
    )?;

    if sdk
        .link_args(false)
        .filter(|arg| *arg == "/subsystem:console")
        .count()
        != 1
    {
        return Err(NativeError::Invalid("private stream SDK subsystem"));
    }
    let result = Command::new(sdk.linker.path())
        .env_clear()
        .env(
            "SystemRoot",
            std::env::var_os("SystemRoot").ok_or(NativeError::Invalid("SystemRoot"))?,
        )
        .current_dir(&stage.0)
        .args(
            sdk.link_args(false)
                .filter(|arg| *arg != "/subsystem:console"),
        )
        .args(["/subsystem:windows", "/entry:mainCRTStartup"])
        .arg(format!("/threads:{workers}"))
        .args(["/out:program.exe", "module.o", "runtime.o"])
        .args(&sdk.link_after)
        .output()
        .map_err(io_error)?;
    if !result.status.success() {
        return Err(NativeError::Link(
            String::from_utf8_lossy(&result.stderr)
                .chars()
                .take(4096)
                .collect(),
        ));
    }
    let image = fs::read(stage.0.join("program.exe")).map_err(io_error)?;
    inspect(&image, true)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => NativeError::Invalid("output already exists"),
            _ => io_error(e),
        })?;
    if let Err(error) = file.write_all(&image).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(output);
        return Err(io_error(error));
    }
    Ok(())
}
