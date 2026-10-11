//! Closed local LLVM tool boundary; generated code is never loaded or run here.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
};

use serde_json::Value;
use sha2::{Digest, Sha256};

mod protocol;

const MAX_IR_BYTES: usize = 1_048_576;
const MAX_ARTIFACT_BYTES: usize = 4_194_304;
const RUNTIME_MANIFEST: &str = "experiments/native-backend-001/toolchain-runtime.json";
const RUNTIME_HASH: &str = "b7a7e760aa8de4626321ba3dada1e97f37c83f67e69bd905debf6eb6b9151f05";
const LOCAL_MANIFEST: &str = "experiments/native-backend-001/local-sdk.json";
const LOCAL_HASH: &str = "2a2b75e2a2cec4cd200515c24e3b9d28960cd2dc864318b1bead67de265cebdb";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OptimizationLevel {
    O0,
    O2,
}

#[derive(Debug, Eq, PartialEq)]
pub enum ToolchainError {
    UnsupportedHost,
    InvalidPath,
    MissingInput,
    StaleInput,
    ExistingOutput,
    Manifest,
    RuntimeResolution,
    Runner,
    ToolFailure,
    InvalidArtifact,
    Limit,
}

#[derive(Debug)]
struct FilePin {
    path: PathBuf,
    sha256: String,
}

impl FilePin {
    fn check(&self) -> Result<(), ToolchainError> {
        no_links(&self.path)?;
        if hash_file(&self.path)? != self.sha256 {
            return Err(ToolchainError::StaleInput);
        }
        Ok(())
    }
}

/// Local compiler-tool authority only. This does not permit guest execution.
#[derive(Debug)]
pub struct Toolchain {
    llvm_root: PathBuf,
    tools: [PathBuf; 3],
    loader: PathBuf,
    limiter: PathBuf,
    runner: PathBuf,
    pins: Vec<FilePin>,
    libraries: BTreeMap<String, PathBuf>,
    sequence: u64,
}

impl Toolchain {
    /// Runner path/hash are trusted local build configuration, not client data.
    pub fn admit(
        repository: &Path,
        runner: &Path,
        runner_sha256: &str,
        scratch: &Path,
    ) -> Result<Self, ToolchainError> {
        let repository = directory(repository)?;
        let scratch = fresh_directory(scratch)?;
        if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            return Err(ToolchainError::UnsupportedHost);
        }
        let runtime_path = repository.join(RUNTIME_MANIFEST);
        let local_path = repository.join(LOCAL_MANIFEST);
        let runtime = manifest(&runtime_path, RUNTIME_HASH)?;
        let local = manifest(&local_path, LOCAL_HASH)?;
        let llvm_root = relative(&repository, text(&runtime, "tool_directory")?)?;
        directory(&llvm_root)?;
        let system_root = Path::new("/usr/lib/x86_64-linux-gnu");
        let mut pins = vec![
            pin(&runtime_path, RUNTIME_HASH)?,
            pin(&local_path, LOCAL_HASH)?,
            pin(runner, runner_sha256)?,
        ];
        if !pins[2].path.starts_with(repository.join("target")) {
            return Err(ToolchainError::InvalidPath);
        }
        let mut tools = Vec::new();
        for name in ["opt", "llc", "llvm-readobj"] {
            let entry = runtime["tools"]
                .as_array()
                .ok_or(ToolchainError::Manifest)?
                .iter()
                .find(|entry| entry["name"] == name)
                .ok_or(ToolchainError::Manifest)?;
            if entry["execution_allowed"] != true {
                return Err(ToolchainError::Manifest);
            }
            let path = llvm_root.join("bin").join(name);
            let bound = pin(&path, text(entry, "sha256")?)?;
            tools.push(bound.path.clone());
            pins.push(bound);
        }
        let mut libraries = BTreeMap::new();
        let mut loader = None;
        for entry in runtime["runtime_libraries"]
            .as_array()
            .ok_or(ToolchainError::Manifest)?
        {
            let path = Path::new(text(entry, "path")?);
            let bound = system_pin(path, text(entry, "sha256")?, system_root)?;
            if entry["name"] == "ld-linux-x86-64.so.2" {
                loader = Some(bound.path.clone());
            }
            libraries.insert(text(entry, "name")?.to_owned(), bound.path.clone());
            pins.push(bound);
        }
        let smartcols = system_pin(
            &system_root.join("libsmartcols.so.1"),
            local["extra_runtime"]["libsmartcols.so.1"]
                .as_str()
                .ok_or(ToolchainError::Manifest)?,
            system_root,
        )?;
        if smartcols.path != system_root.join("libsmartcols.so.1.1.0") {
            return Err(ToolchainError::RuntimeResolution);
        }
        libraries.insert("libsmartcols.so.1".into(), smartcols.path.clone());
        pins.push(smartcols);
        let limit_entry = &local["tools"]["prlimit"];
        if text(limit_entry, "path")? != "/usr/bin/prlimit" {
            return Err(ToolchainError::Manifest);
        }
        let limiter = pin(Path::new("/usr/bin/prlimit"), text(limit_entry, "sha256")?)?;
        let limiter_path = limiter.path.clone();
        pins.push(limiter);
        reject_runtime_shadows(&llvm_root)?;
        let mut result = Self {
            llvm_root,
            tools: tools.try_into().map_err(|_| ToolchainError::Manifest)?,
            loader: loader.ok_or(ToolchainError::Manifest)?,
            limiter: limiter_path,
            runner: pins[2].path.clone(),
            pins,
            libraries,
            sequence: 0,
        };
        result.refresh_runtime(&scratch)?;
        Ok(result)
    }

    fn refresh_runtime(&mut self, scratch: &Path) -> Result<(), ToolchainError> {
        reject_runtime_shadows(&self.llvm_root)?;
        // Check known aliases before starting even the trusted supervisor.
        for (name, expected) in &self.libraries {
            let alias = if name == "ld-linux-x86-64.so.2" {
                PathBuf::from("/lib64/ld-linux-x86-64.so.2")
            } else {
                Path::new("/lib/x86_64-linux-gnu").join(name)
            };
            if alias.canonicalize().ok().as_ref() != Some(expected) {
                return Err(ToolchainError::RuntimeResolution);
            }
        }
        // Reusable handles recheck actual resolution at each compilation.
        for path in self
            .tools
            .clone()
            .into_iter()
            .chain([self.limiter.clone(), self.runner.clone()])
        {
            let output = self.run(
                scratch,
                &self.loader.clone(),
                &["--list".into(), path_text(&path)?],
            )?;
            let expected = self
                .libraries
                .iter()
                .filter(|(name, _)| {
                    if path == self.limiter {
                        matches!(
                            name.as_str(),
                            "libc.so.6" | "ld-linux-x86-64.so.2" | "libsmartcols.so.1"
                        )
                    } else if path == self.runner {
                        matches!(
                            name.as_str(),
                            "libc.so.6" | "ld-linux-x86-64.so.2" | "libgcc_s.so.1"
                        )
                    } else {
                        name.as_str() != "libsmartcols.so.1"
                    }
                })
                .map(|(name, path)| (name.clone(), path.clone()))
                .collect();
            validate_resolution(&output, &expected)?;
        }
        Ok(())
    }

    pub fn compile(
        &mut self,
        scratch: &Path,
        ir: &str,
        level: OptimizationLevel,
    ) -> Result<PathBuf, ToolchainError> {
        let scratch = fresh_directory(scratch)?;
        if ir.is_empty() || ir.len() > MAX_IR_BYTES {
            return Err(ToolchainError::Limit);
        }
        self.refresh_runtime(&scratch)?;
        write_new(&scratch.join("input.ll"), ir.as_bytes())?;
        let level = match level {
            OptimizationLevel::O0 => "0",
            OptimizationLevel::O2 => "2",
        };
        self.run(
            &scratch,
            &self.tools[0].clone(),
            &[
                format!("-passes=default<O{level}>"),
                "-S".into(),
                "input.ll".into(),
                "-o".into(),
                "optimized.ll".into(),
            ],
        )?;
        regular_artifact(&scratch.join("optimized.ll"))?;
        self.run(
            &scratch,
            &self.tools[1].clone(),
            &[
                format!("-mtriple={}", crate::TARGET_TRIPLE),
                "-mcpu=x86-64".into(),
                "-relocation-model=static".into(),
                "-filetype=obj".into(),
                format!("-O={level}"),
                "optimized.ll".into(),
                "-o".into(),
                "module.o".into(),
            ],
        )?;
        let object = scratch.join("module.o");
        regular_artifact(&object)?;
        let headers = self.run(
            &scratch,
            &self.tools[2].clone(),
            &["--file-headers".into(), "module.o".into()],
        )?;
        let bytes = fs::read(&object).map_err(|_| ToolchainError::InvalidArtifact)?;
        if bytes.len() < 64
            || &bytes[..6] != b"\x7fELF\x02\x01"
            || bytes[16..20] != [1, 0, 62, 0]
            || !String::from_utf8_lossy(&headers).contains("Format: elf64-x86-64")
        {
            return Err(ToolchainError::InvalidArtifact);
        }
        Ok(object)
    }

    fn run(
        &mut self,
        scratch: &Path,
        tool: &Path,
        arguments: &[String],
    ) -> Result<Vec<u8>, ToolchainError> {
        // The SDK is local/trusted configuration, but stale bytes fail closed.
        for bound in &self.pins {
            // Only this command's compiler binary can affect this invocation.
            // Shared manifests/runtime/supervisor pins remain checked each time.
            let compiler = self.tools.contains(&bound.path);
            let queried = tool == self.loader
                && arguments
                    .get(1)
                    .is_some_and(|argument| Path::new(argument) == bound.path);
            if !compiler || bound.path == tool || queried {
                bound.check()?;
            }
        }
        let cwd = path_text(scratch)?;
        let mut argv = vec![
            path_text(&self.limiter)?,
            "--as=2147483648".into(),
            "--cpu=60".into(),
            "--fsize=4194304".into(),
            "--core=0".into(),
            "--".into(),
            path_text(tool)?,
        ];
        argv.extend_from_slice(arguments);
        let output = Command::new(&self.runner)
            .args([
                "--cwd",
                &cwd,
                "--env",
                "LANG=C",
                "--env",
                "LC_ALL=C",
                "--env",
                &format!("TMPDIR={cwd}"),
                "--timeout-ms",
                "60000",
                "--max-output-bytes",
                "4194304",
                "--schema-version",
                "0.4.1",
                "--",
            ])
            .args(&argv)
            .env_clear()
            .stdin(Stdio::null())
            .output()
            .map_err(|_| ToolchainError::Runner)?;
        self.sequence = self.sequence.checked_add(1).ok_or(ToolchainError::Limit)?;
        write_new(
            &scratch.join(format!("tool-command-{}.json", self.sequence)),
            &output.stdout,
        )?;
        let result = protocol::decode(&output.stdout, &argv, &cwd)?;
        if !output.status.success() || !output.stderr.is_empty() {
            return Err(ToolchainError::Runner);
        }
        Ok(result)
    }
}

fn path_text(path: &Path) -> Result<String, ToolchainError> {
    path.to_str()
        .map(str::to_owned)
        .ok_or(ToolchainError::InvalidPath)
}

fn text<'a>(value: &'a Value, field: &str) -> Result<&'a str, ToolchainError> {
    value[field].as_str().ok_or(ToolchainError::Manifest)
}

fn relative(root: &Path, name: &str) -> Result<PathBuf, ToolchainError> {
    let path = Path::new(name);
    if path.is_absolute()
        || path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(ToolchainError::InvalidPath);
    }
    Ok(root.join(path))
}

fn no_links(path: &Path) -> Result<(), ToolchainError> {
    if !path.is_absolute()
        || path
            .components()
            .any(|part| matches!(part, Component::ParentDir | Component::CurDir))
    {
        return Err(ToolchainError::InvalidPath);
    }
    let mut current = PathBuf::new();
    for component in path.components() {
        current.push(component);
        if matches!(component, Component::Prefix(_)) {
            continue;
        }
        let metadata = fs::symlink_metadata(&current).map_err(|_| ToolchainError::MissingInput)?;
        if metadata.file_type().is_symlink() {
            return Err(ToolchainError::InvalidPath);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Err(ToolchainError::InvalidPath);
            }
        }
    }
    Ok(())
}

fn directory(path: &Path) -> Result<PathBuf, ToolchainError> {
    no_links(path).map_err(|_| ToolchainError::InvalidPath)?;
    let path = path
        .canonicalize()
        .map_err(|_| ToolchainError::InvalidPath)?;
    if !path.is_dir() {
        return Err(ToolchainError::InvalidPath);
    }
    Ok(path)
}

fn fresh_directory(path: &Path) -> Result<PathBuf, ToolchainError> {
    let path = directory(path)?;
    if fs::read_dir(&path)
        .map_err(|_| ToolchainError::InvalidPath)?
        .next()
        .is_some()
    {
        return Err(ToolchainError::ExistingOutput);
    }
    Ok(path)
}

fn hash_file(path: &Path) -> Result<String, ToolchainError> {
    if !path.is_file() {
        return Err(ToolchainError::MissingInput);
    }
    let mut file = File::open(path).map_err(|_| ToolchainError::MissingInput)?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 65_536];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|_| ToolchainError::MissingInput)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    Ok(hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn pin(path: &Path, digest: &str) -> Result<FilePin, ToolchainError> {
    no_links(path)?;
    let digest = digest.strip_prefix("sha256:").unwrap_or(digest);
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(ToolchainError::Manifest);
    }
    let result = FilePin {
        path: path.to_path_buf(),
        sha256: digest.to_owned(),
    };
    result.check()?;
    Ok(result)
}

fn system_pin(path: &Path, digest: &str, root: &Path) -> Result<FilePin, ToolchainError> {
    let canonical = path
        .canonicalize()
        .map_err(|_| ToolchainError::MissingInput)?;
    if !canonical.starts_with(root) {
        return Err(ToolchainError::RuntimeResolution);
    }
    pin(&canonical, digest)
}

fn manifest(path: &Path, digest: &str) -> Result<Value, ToolchainError> {
    if fs::metadata(path)
        .map_err(|_| ToolchainError::MissingInput)?
        .len()
        > 65_536
    {
        return Err(ToolchainError::Limit);
    }
    pin(path, digest)?;
    serde_json::from_reader(File::open(path).map_err(|_| ToolchainError::MissingInput)?)
        .map_err(|_| ToolchainError::Manifest)
}

fn reject_runtime_shadows(root: &Path) -> Result<(), ToolchainError> {
    for directory in [root.join("lib"), root.join("lib/x86_64-unknown-linux-gnu")] {
        if !directory.exists() {
            continue;
        }
        no_links(&directory)?;
        for entry in fs::read_dir(&directory).map_err(|_| ToolchainError::RuntimeResolution)? {
            let entry = entry.map_err(|_| ToolchainError::RuntimeResolution)?;
            if entry.file_name() == "clang"
                && entry
                    .file_type()
                    .map_err(|_| ToolchainError::RuntimeResolution)?
                    .is_dir()
            {
                continue;
            }
            if entry.file_name() == "x86_64-unknown-linux-gnu"
                && entry
                    .file_type()
                    .map_err(|_| ToolchainError::RuntimeResolution)?
                    .is_dir()
            {
                continue;
            }
            return Err(ToolchainError::RuntimeResolution);
        }
    }
    Ok(())
}

fn validate_resolution(
    output: &[u8],
    allowed: &BTreeMap<String, PathBuf>,
) -> Result<(), ToolchainError> {
    let text = std::str::from_utf8(output).map_err(|_| ToolchainError::RuntimeResolution)?;
    let mut files = BTreeSet::new();
    for line in text.lines() {
        let words = line.split_whitespace().collect::<Vec<_>>();
        if words.first() == Some(&"linux-vdso.so.1") && words.len() == 2 {
            continue;
        }
        let (name, path) = match words.as_slice() {
            [name, "=>", path, _] => (*name, Path::new(path)),
            [path, _] => ("ld-linux-x86-64.so.2", Path::new(path)),
            _ => return Err(ToolchainError::RuntimeResolution),
        };
        if !path.is_absolute() {
            return Err(ToolchainError::RuntimeResolution);
        }
        let name = if Path::new(name).is_absolute() {
            if Path::new(name).canonicalize().ok().as_ref() != allowed.get("ld-linux-x86-64.so.2") {
                return Err(ToolchainError::RuntimeResolution);
            }
            "ld-linux-x86-64.so.2"
        } else {
            name
        };
        let actual = path
            .canonicalize()
            .map_err(|_| ToolchainError::RuntimeResolution)?;
        if allowed.get(name) != Some(&actual) || !files.insert(name.to_owned()) {
            return Err(ToolchainError::RuntimeResolution);
        }
    }
    if files.len() != allowed.len() || files.is_empty() {
        return Err(ToolchainError::RuntimeResolution);
    }
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), ToolchainError> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| ToolchainError::ExistingOutput)?
        .write_all(bytes)
        .map_err(|_| ToolchainError::InvalidArtifact)
}

fn regular_artifact(path: &Path) -> Result<(), ToolchainError> {
    no_links(path)?;
    let metadata = fs::metadata(path).map_err(|_| ToolchainError::InvalidArtifact)?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > MAX_ARTIFACT_BYTES as u64 {
        return Err(ToolchainError::InvalidArtifact);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
