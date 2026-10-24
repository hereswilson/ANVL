//! Explicit local SDK closure, shared by the runtime build and native linker.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Deserialize)]
pub(crate) struct Pin {
    pub path: String,
    sha256: String,
}
#[derive(Clone, Deserialize)]
pub(crate) struct Sdk {
    pub target: String,
    cpu: String,
    pub runtime: String,
    pub compiler: Pin,
    pub linker: Pin,
    includes: Vec<String>,
    compile_args: Vec<String>,
    pins: BTreeMap<String, String>,
    pub link_before: Vec<String>,
    pub link_after: Vec<String>,
}
#[derive(Deserialize)]
struct Bundle {
    schema: String,
    windows: Sdk,
    linux: Sdk,
}
impl Sdk {
    pub fn admit(target: &str, sysroot: &Path) -> Result<Self, String> {
        let bundle: Bundle = serde_json::from_str(include_str!("shared/native-sdk.json"))
            .map_err(|e| format!("invalid embedded native SDK: {e}"))?;
        if bundle.schema != "anvl-native-sdk/1" {
            return Err("incompatible native SDK schema".into());
        }
        let mut sdk = match target {
            "x86_64-pc-windows-msvc" => bundle.windows,
            "x86_64-unknown-linux-gnu" => bundle.linux,
            _ => return Err("native SDK supports only the two admitted x86-64 targets".into()),
        };
        if sdk.target != target || sdk.cpu != "x86-64-v2" {
            return Err("native SDK target/CPU mismatch".into());
        }
        let sysroot = sysroot
            .to_str()
            .filter(|s| !s.contains(['\r', '\n']))
            .ok_or("invalid Rust sysroot")?;
        let local = if target.ends_with("windows-msvc") {
            std::env::var("LOCALAPPDATA")
                .map_err(|_| "LOCALAPPDATA is required by the pinned SDK")?
        } else {
            String::new()
        };
        let expand = |s: &str| {
            s.replace("{rust_sysroot}", sysroot)
                .replace("{local_app_data}", &local)
        };
        sdk.compiler.path = expand(&sdk.compiler.path);
        sdk.linker.path = expand(&sdk.linker.path);
        sdk.includes = sdk.includes.iter().map(|s| expand(s)).collect();
        sdk.link_before = sdk.link_before.iter().map(|s| expand(s)).collect();
        sdk.link_after = sdk.link_after.iter().map(|s| expand(s)).collect();
        sdk.pins = sdk.pins.into_iter().map(|(p, h)| (expand(&p), h)).collect();
        Ok(sdk)
    }
    pub fn check_compiler(&self) -> Result<(), String> {
        self.compiler.check()
    }
    pub fn check_link_inputs(&self) -> Result<(), String> {
        self.linker.check()?;
        for (path, expected) in &self.pins {
            check(Path::new(path), expected)?;
        }
        Ok(())
    }
    pub fn compile_runtime(&self, source: &Path, output: &Path) -> Result<(), String> {
        self.check_compiler()?;
        let mut command = Command::new(&self.compiler.path);
        command.args(&self.compile_args);
        for include in &self.includes {
            command.arg("-isystem").arg(include);
        }
        let result = command
            .arg("-c")
            .arg(source)
            .arg("-o")
            .arg(output)
            .output()
            .map_err(|e| format!("cannot start pinned native C compiler: {e}"))?;
        if !result.status.success() {
            return Err(format!(
                "native runtime C build failed: {}",
                String::from_utf8_lossy(&result.stderr)
            ));
        }
        Ok(())
    }
}
impl Pin {
    pub fn check(&self) -> Result<(), String> {
        check(Path::new(&self.path), &self.sha256)
    }
    pub fn path(&self) -> PathBuf {
        PathBuf::from(&self.path)
    }
}
fn check(path: &Path, expected: &str) -> Result<(), String> {
    if !path.is_absolute() || expected.len() != 64 {
        return Err("invalid embedded native SDK pin".into());
    }
    let mut file =
        File::open(path).map_err(|e| format!("native SDK file {}: {e}", path.display()))?;
    let metadata = file.metadata().map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.len() > 512 * 1024 * 1024 {
        return Err(format!("invalid native SDK file: {}", path.display()));
    }
    let mut hasher = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    let actual = hasher.finalize();
    let expected = expected.as_bytes();
    const HEX: &[u8] = b"0123456789abcdef";
    if actual.iter().enumerate().any(|(i, b)| {
        expected[2 * i] != HEX[(b >> 4) as usize] || expected[2 * i + 1] != HEX[(b & 15) as usize]
    }) {
        return Err(format!("native SDK SHA-256 mismatch: {}", path.display()));
    }
    Ok(())
}
