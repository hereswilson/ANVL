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
pub(crate) struct Llvm {
    pub driver: Pin,
    pub libraries: BTreeMap<String, String>,
}
#[derive(Clone, Deserialize)]
pub(crate) struct Sdk {
    pub target: String,
    cpu: String,
    pub runtime: String,
    pub compiler: Pin,
    pub llvm: Option<Llvm>,
    pub linker: Pin,
    includes: Vec<String>,
    compile_args: Vec<String>,
    pub pins: BTreeMap<String, String>,
    pub link_before: Vec<String>,
    pub link_after: Vec<String>,
}
#[derive(Deserialize)]
struct Bundle {
    schema: String,
    windows: Sdk,
    linux: Sdk,
}

// Select one installation with the requested header versions. Never retry
// a different installation after a pin mismatch.
fn windows_roots(sdk: &Sdk, local: &str, installed: impl Fn(&str) -> bool) -> (String, String) {
    const COMMUNITY: &str = "C:/Program Files/Microsoft Visual Studio/2022/Community";
    const BUILD_TOOLS: &str = "C:/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools";
    const KITS: &str = "C:/Program Files (x86)/Windows Kits/10";
    let user = format!("{local}/Programs/ANVL/BuildTools");
    let user_kits = format!("{user}/Windows Kits/10");
    for (vs, kits) in [(COMMUNITY, KITS), (BUILD_TOOLS, KITS), (&user, &user_kits)] {
        if sdk
            .includes
            .iter()
            .filter(|path| !path.starts_with("{local_app_data}"))
            .all(|path| {
                installed(
                    &path
                        .replace("{visual_studio}", vs)
                        .replace("{windows_kits}", kits),
                )
            })
        {
            return (vs.into(), kits.into());
        }
    }
    (COMMUNITY.into(), KITS.into())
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
        let (local, vs, kits) = if target.ends_with("windows-msvc") {
            let local = std::env::var("LOCALAPPDATA")
                .map_err(|_| "LOCALAPPDATA is required by the pinned SDK")?;
            let (vs, kits) = windows_roots(&sdk, &local, |path| Path::new(path).is_dir());
            (local, vs, kits)
        } else {
            Default::default()
        };
        let expand = |s: &str| {
            s.replace("{rust_sysroot}", sysroot)
                .replace("{local_app_data}", &local)
                .replace("{visual_studio}", &vs)
                .replace("{windows_kits}", &kits)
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
    // The Windows SDK already uses Clang. Ubuntu uses GCC for the runtime
    // and a separately pinned Clang driver and shared libraries for IR.
    pub fn llvm_compiler(&self) -> Result<PathBuf, String> {
        if self.target == "x86_64-pc-windows-msvc" {
            self.check_compiler()?;
            return Ok(self.compiler.path());
        }
        let llvm = self.llvm.as_ref().ok_or("missing LLVM SDK")?;
        llvm.driver.check()?;
        for (path, hash) in &llvm.libraries {
            check(Path::new(path), hash)?;
        }
        Ok(llvm.driver.path())
    }
    /// Keep the pinned linker, libraries, stack and unwind settings. Only
    /// development workers need source-level debugging information.
    pub fn link_args(&self, debug: bool) -> impl Iterator<Item = &str> {
        self.link_before
            .iter()
            .map(String::as_str)
            .filter(move |arg| debug || *arg != "/debug:dwarf")
            .chain((!debug && self.target == "x86_64-unknown-linux-gnu").then_some("--strip-all"))
    }
    pub fn check_link_inputs(&self) -> Result<(), String> {
        self.linker.check()?;
        for (path, expected) in &self.pins {
            check(Path::new(path), expected)?;
        }
        Ok(())
    }
    pub fn check_link_inputs_with_workers(&self, workers: usize) -> Result<(), String> {
        self.check_inputs::<true>(workers)
    }
    fn check_inputs<const READ_AHEAD: bool>(&self, workers: usize) -> Result<(), String> {
        if workers <= 1 {
            return self.check_link_inputs();
        }
        let inputs = std::iter::once((Path::new(&self.linker.path), self.linker.sha256.as_str()))
            .chain(self.pins.iter().map(|(p, h)| (Path::new(p), h.as_str())))
            .collect::<Vec<_>>();
        let width = workers.min(inputs.len());
        #[cfg(windows)]
        let ahead = READ_AHEAD && workers > width && self.target == "x86_64-pc-windows-msvc";
        let mut ordered = std::iter::repeat_with(|| None)
            .take(inputs.len())
            .collect::<Vec<_>>();
        std::thread::scope(|scope| {
            let handles = (0..width)
                .map(|worker| {
                    let inputs = &inputs;
                    scope.spawn(move || {
                        (worker..inputs.len())
                            .step_by(width)
                            .map(|i| {
                                let (path, pin) = inputs[i];
                                #[cfg(windows)]
                                if ahead && i == 0 {
                                    return (i, check_with(path, pin, hash_ahead));
                                }
                                (i, check(path, pin))
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect::<Vec<_>>();
            for handle in handles {
                for (index, result) in handle.join().expect("SDK verification worker panicked") {
                    ordered[index] = Some(result);
                }
            }
        });
        // Authenticate every byte; select failures in the original linker/library order.
        for result in ordered {
            result.expect("missing SDK verification result")?;
        }
        Ok(())
    }
    pub fn compile_runtime(&self, source: &Path, output: &Path) -> Result<(), String> {
        self.compile_with_flags(source, output, &[])
    }
    pub fn compile_with_flags(
        &self,
        source: &Path,
        output: &Path,
        flags: &[&str],
    ) -> Result<(), String> {
        self.check_compiler()?;
        let mut command = Command::new(&self.compiler.path);
        command.args(&self.compile_args).args(flags);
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
// Keep one SHA-256 state in file order. Each read hands off one buffer and
// takes the other back, so the final return always fits, even on a read error.
#[cfg(windows)]
fn hash_ahead(reader: &mut impl Read, hasher: &mut Sha256) -> std::io::Result<()> {
    use std::sync::mpsc::sync_channel;
    std::thread::scope(|scope| {
        let (ready, pending) = sync_channel::<(Vec<u8>, usize)>(1);
        let (recycle, spare) = sync_channel(1);
        recycle.send(vec![0; 65536]).unwrap();
        let hashing = scope.spawn(move || {
            for (buffer, count) in pending {
                hasher.update(&buffer[..count]);
                recycle.send(buffer).unwrap();
            }
        });
        let mut buffer = vec![0; 65536];
        let result = loop {
            match reader.read(&mut buffer) {
                Ok(0) => break Ok(()),
                Err(error) => break Err(error),
                Ok(count) => {
                    ready.send((buffer, count)).unwrap();
                    buffer = spare.recv().unwrap();
                }
            }
        };
        drop(ready);
        hashing.join().expect("SDK hashing worker panicked");
        result
    })
}

fn check(path: &Path, expected: &str) -> Result<(), String> {
    check_with(path, expected, |file, hasher| {
        let mut buffer = [0; 65536];
        loop {
            let count = file.read(&mut buffer)?;
            if count == 0 {
                return Ok(());
            }
            hasher.update(&buffer[..count]);
        }
    })
}

fn check_with(
    path: &Path,
    expected: &str,
    hash: impl FnOnce(&mut File, &mut Sha256) -> std::io::Result<()>,
) -> Result<(), String> {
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
    hash(&mut file, &mut hasher).map_err(|e| e.to_string())?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn windows_selects_one_layout_for_headers_and_link_inputs() {
        let user = "C:/Users/test/AppData/Local/Programs/ANVL/BuildTools";
        let kits = "C:/Program Files (x86)/Windows Kits/10";
        let community = "C:/Program Files/Microsoft Visual Studio/2022/Community";
        let build = "C:/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools";
        let sdk = serde_json::from_str::<Bundle>(include_str!("shared/native-sdk.json"))
            .unwrap()
            .windows;
        let select = |present: &[&str]| {
            windows_roots(&sdk, "C:/Users/test/AppData/Local", |path| {
                present
                    .iter()
                    .any(|root| path.starts_with(root) || root.starts_with(path))
            })
        };
        assert_eq!(
            select(&[community, build, kits, user]),
            (community.into(), kits.into())
        );
        assert_eq!(select(&[build, kits]), (build.into(), kits.into()));
        let old = format!("{community}/VC/Tools/MSVC/14.30.30705/include");
        assert_eq!(select(&[&old, build, kits]), (build.into(), kits.into()));
        assert_eq!(
            select(&[community, user]),
            (user.into(), format!("{user}/Windows Kits/10"))
        );
    }

    #[cfg(windows)]
    #[test]
    fn linker_reads_hash_short_chunks_through_eof_and_propagate_errors() {
        // Independent SHA-256 answers from System.Security.Cryptography.SHA256.
        let mut bytes = vec![0; 131073];
        bytes[0] = 1;
        bytes[65536] = 2;
        bytes[131072] = 3;
        let mut digest = Sha256::new();
        hash_ahead(&mut &bytes[..], &mut digest).unwrap();
        assert_eq!(
            digest
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>(),
            "5e5060e02534bc26ba1733387b2afd62ee40b6c62e08ed1435bfd76d66ccc765"
        );
        bytes[65535] = 3;
        let mut digest = Sha256::new();
        hash_ahead(&mut (&bytes[..7]).chain(&bytes[7..65536]), &mut digest).unwrap();
        assert_eq!(
            digest
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>(),
            "02b84798348881f872c87395de50630d6dd85d8c6c144f8ca8ceb810b0ec9947"
        );

        struct Fault;
        impl Read for Fault {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("late linker read failure"))
            }
        }
        let mut failing = (&bytes[..]).chain(Fault);
        assert_eq!(
            hash_ahead(&mut failing, &mut Sha256::new())
                .unwrap_err()
                .to_string(),
            "late linker read failure"
        );
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "interleaved Windows full SDK verification diagnostic"]
    fn compare_windows_sdk_reads() {
        let workers = std::thread::available_parallelism().unwrap().get();
        for pair in 0..=16 {
            for ahead in [pair % 2 == 0, pair % 2 != 0] {
                let start = std::time::Instant::now();
                let sdk = Sdk::admit(
                    "x86_64-pc-windows-msvc",
                    Path::new(env!("ANVL_NATIVE_RUST_SYSROOT")),
                )
                .unwrap();
                assert!(workers > sdk.pins.len() + 1, "no spare SDK worker");
                if ahead {
                    sdk.check_link_inputs_with_workers(workers).unwrap();
                } else {
                    sdk.check_inputs::<false>(workers).unwrap();
                }
                let ns = start.elapsed().as_nanos();
                eprintln!("pair={pair} workers={workers} ahead={ahead} ns={ns}");
            }
        }
    }

    #[test]
    fn parallel_checks_rehash_bytes_and_preserve_pin_error_order() {
        const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let directory = std::env::temp_dir().join(format!("anvl-sdk-order-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let paths = ["linker", "a", "z"].map(|name| directory.join(name));
        for path in &paths {
            fs::write(path, b"abc").unwrap();
        }
        let target = if cfg!(windows) {
            "x86_64-pc-windows-msvc"
        } else {
            "x86_64-unknown-linux-gnu"
        };
        let mut sdk = Sdk::admit(target, Path::new(env!("ANVL_NATIVE_RUST_SYSROOT"))).unwrap();
        sdk.linker = Pin {
            path: paths[0].to_str().unwrap().into(),
            sha256: ABC.into(),
        };
        sdk.pins = paths[1..]
            .iter()
            .map(|p| (p.to_str().unwrap().into(), ABC.into()))
            .collect();
        for workers in [1, 2, 3, 7, 22] {
            sdk.check_link_inputs_with_workers(workers).unwrap();
        }
        // A same-size rewrite with restored mtime must still be authenticated.
        let modified = fs::metadata(&paths[1]).unwrap().modified().unwrap();
        fs::write(&paths[1], b"abd").unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&paths[1])
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(modified))
            .unwrap();
        assert_eq!(
            fs::metadata(&paths[1]).unwrap().modified().unwrap(),
            modified
        );
        for first in [1, 0, 2] {
            if first == 0 {
                let modified = fs::metadata(&paths[0]).unwrap().modified().unwrap();
                fs::write(&paths[0], b"abd").unwrap();
                fs::OpenOptions::new()
                    .write(true)
                    .open(&paths[0])
                    .unwrap()
                    .set_times(fs::FileTimes::new().set_modified(modified))
                    .unwrap();
                assert_eq!(
                    fs::metadata(&paths[0]).unwrap().modified().unwrap(),
                    modified
                );
            } else if first == 2 {
                for path in &paths[..2] {
                    fs::write(path, b"abc").unwrap();
                }
                fs::write(&paths[2], b"abd").unwrap();
            }
            for workers in [1, 2, 3, 7, 22] {
                assert_eq!(
                    sdk.check_link_inputs_with_workers(workers),
                    Err(format!(
                        "native SDK SHA-256 mismatch: {}",
                        paths[first].display()
                    ))
                );
            }
        }
        for path in paths {
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(directory).unwrap();
    }
}
