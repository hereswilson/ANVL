use super::*;
#[cfg(windows)]
mod launch;
#[cfg(all(test, windows, anvl_native_sdk))]
#[path = "conformance/launch.rs"]
mod launch_tests;
mod native_release;
pub use native_release::save_native_release;
#[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
mod package;
use anvl_runtime::{
    MachineInput, Outcome, PanicInfo, PanicPayload, ResourceAbort, SemanticObservation,
};
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub use package::PreparedWorker;
#[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
pub use package::{Release, Standalone};
#[cfg(not(target_os = "linux"))]
use std::net::{TcpListener, TcpStream as WorkerStream};
#[cfg(target_os = "linux")]
use std::os::unix::net::UnixStream as WorkerStream;
#[cfg(any(test, not(target_os = "linux")))]
use std::process::Stdio;
use std::{
    fs::{self, OpenOptions},
    hash::{BuildHasher, Hasher},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

const FRAME_MAX: usize = 4 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(120);
/// How many objects a worker can make in one run, as in `native_owned_runtime.h`.
const HEAP_MAX: usize = 65_536;
static SEQUENCE: AtomicU64 = AtomicU64::new(0);
// Record only staged files. An installed worker needs an empty working
// directory and should not pay for unlinking compiler intermediates.
struct Directory(PathBuf, smallvec::SmallVec<[&'static str; 4]>);
impl Directory {
    fn create() -> Result<Self, NativeError> {
        let base = std::env::temp_dir().canonicalize().map_err(io_error)?;
        let directory = Self::reserve(&base, &SEQUENCE)?;
        // Freshly linked and packaged workers use the same AppContainer launcher.
        #[cfg(all(windows, anvl_native_sdk))]
        let directory = {
            let mut directory = directory;
            directory.write(
                "launcher.exe",
                include_bytes!(concat!(env!("OUT_DIR"), "/anvl-native-launcher.exe")),
            )?;
            directory
        };
        Ok(directory)
    }
    // An interrupted launch can leave a directory behind after PID reuse.
    // Only a successful exclusive create grants ownership to the drop guard.
    fn reserve(base: &Path, sequence: &AtomicU64) -> Result<Self, NativeError> {
        for _ in 0..16 {
            let dir = base.join(format!(
                "anvl-native-{}-{}",
                std::process::id(),
                sequence.fetch_add(1, Ordering::Relaxed)
            ));
            #[cfg(unix)]
            let created = {
                use std::os::unix::fs::DirBuilderExt;
                fs::DirBuilder::new().mode(0o700).create(&dir)
            };
            #[cfg(not(unix))]
            let created = fs::create_dir(&dir);
            match created {
                Ok(()) => return Ok(Self(dir, smallvec::SmallVec::new())),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(io_error(e)),
            }
        }
        Err(NativeError::Process(
            "native staging names exhausted".into(),
        ))
    }
    fn stage(&mut self, name: &'static str) -> PathBuf {
        self.1.push(name);
        self.0.join(name)
    }
    fn write(&mut self, name: &'static str, bytes: &[u8]) -> Result<PathBuf, NativeError> {
        let path = self.stage(name);
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(io_error)?;
        f.write_all(bytes).map_err(io_error)?;
        Ok(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        for name in &self.1 {
            let _ = fs::remove_file(self.0.join(name));
        }
        let _ = fs::remove_dir(&self.0);
    }
}
fn io_error(e: std::io::Error) -> NativeError {
    NativeError::Process(e.to_string())
}

/// Whether a worker that has exited wrote nothing to its nonblocking pipe. What
/// it wrote is there by now. The pipe can still be open, because a process that
/// another thread is just starting holds a copy of the writing end until it runs
/// its own program.
#[cfg(target_os = "linux")]
fn is_silent(output: &mut fs::File) -> Result<bool, NativeError> {
    match output.read(&mut [0]) {
        Ok(length) => Ok(length == 0),
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => Ok(true),
        Err(error) => Err(io_error(error)),
    }
}
pub(super) fn host_target() -> Result<Target, NativeError> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Ok(Target::WindowsX64V2)
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Ok(Target::LinuxX64V2)
    } else {
        Err(NativeError::Unsupported("native execution host"))
    }
}
/// Accept only IR constructed in the hosted adapter. There is no input path,
/// tool selection, clang configuration or flag passthrough from the source.
pub(super) fn llvm_object(
    target: Target,
    ir: &str,
    opt: Optimization,
) -> Result<Vec<u8>, NativeError> {
    llvm_object_checked(target, ir, opt, None)
}

pub(super) fn llvm_object_checked(
    target: Target,
    ir: &str,
    opt: Optimization,
    stream: Option<&LoweredProgram>,
) -> Result<Vec<u8>, NativeError> {
    RUNTIME.map_err(|reason| NativeError::Sdk(reason.into()))?;
    let sdk =
        crate::dev_sdk::Sdk::admit(target.triple(), Path::new(env!("ANVL_NATIVE_RUST_SYSROOT")))
            .map_err(NativeError::Sdk)?;
    let compiler = sdk
        .llvm_compiler()
        .map_err(|e| NativeError::Sdk(format!("LLVM SDK unavailable: {e}")))?;
    let mut directory = Directory::create()?;
    let source = directory.write("module.ll", ir.as_bytes())?;
    let object = directory.stage("module.o");
    let mut command = Command::new(compiler);
    command.env_clear().current_dir(&directory.0);
    if target == Target::WindowsX64V2 {
        command
            .env(
                "SystemRoot",
                std::env::var_os("SystemRoot").ok_or(NativeError::Invalid("SystemRoot"))?,
            )
            .arg("-mno-incremental-linker-compatible");
    }
    if stream.is_some() {
        directory.stage("module.su");
        command.args(["-fstack-usage", "-mno-red-zone"]);
    }
    let result = command
        .args([
            "--no-default-config",
            "-x",
            "ir",
            "-c",
            "-fno-stack-protector",
        ])
        .arg(format!("--target={}", target.triple()))
        .arg(format!("-march={}", target.cpu()))
        .arg(match opt {
            Optimization::None => "-O0",
            Optimization::Speed => "-O2",
        })
        .arg(source)
        .arg("-o")
        .arg(&object)
        .output()
        .map_err(io_error)?;
    if !result.status.success() {
        return Err(NativeError::Codegen(
            String::from_utf8_lossy(&result.stderr)
                .chars()
                .take(2048)
                .collect(),
        ));
    }
    let bytes = fs::read(object).map_err(io_error)?;
    if let Some(program) = stream {
        let usage = fs::read_to_string(directory.0.join("module.su")).map_err(io_error)?;
        llvm::streaming::check_stack(program, &usage, &bytes)?;
    }
    Ok(bytes)
}

#[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
#[derive(PartialEq)]
struct LinkInputs {
    target: Target,
    workers: NonZeroUsize,
    contract: [u8; 32],
    linker: PathBuf,
    pins: std::collections::BTreeMap<String, String>,
    before: Vec<String>,
    after: Vec<String>,
    env: Vec<(std::ffi::OsString, Option<std::ffi::OsString>)>,
    cwd: PathBuf,
}

#[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
#[derive(Default)]
pub(super) struct SavedLink {
    inputs: Option<LinkInputs>,
    object: Vec<u8>,
    worker: Option<Vec<u8>>,
    pub(super) reused: bool,
}

pub struct LinkedProgram<'a> {
    program: &'a VerifiedLoweredProgram,
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    minimal: bool,
    contract: [u8; 32],
    site_starts: Vec<u32>,
    directory: Directory,
    executable: PathBuf,
    pub sdk_time: Duration,
    pub staging_time: Duration,
    pub link_time: Duration,
}
pub struct Execution {
    pub observation: SemanticObservation,
    pub wall_time: Duration,
    pub kernel_time: Duration,
}
impl<'a> Artifact<'a> {
    pub fn link(&self, workers: NonZeroUsize) -> Result<LinkedProgram<'a>, NativeError> {
        self.link_runtime(workers, self.dev_runtime()?, false)
    }

    fn dev_runtime(&self) -> Result<&'static [u8], NativeError> {
        if self.minimal.is_some() {
            return Err(NativeError::Unsupported(
                "minimal worker requires release linking",
            ));
        }
        RUNTIME.map_err(|reason| NativeError::Sdk(reason.into()))
    }
    /// Omit unreferenced sections and symbol tables only in the deployed
    /// worker. Both runtime choices use the same admitted static linker.
    pub fn link_release(&self, workers: NonZeroUsize) -> Result<LinkedProgram<'a>, NativeError> {
        let runtime = match self.minimal {
            Some(worker) => worker.runtime,
            None => RUNTIME.map_err(|reason| NativeError::Sdk(reason.into()))?,
        };
        self.link_runtime(workers, runtime, true)
    }
    #[cfg(all(test, anvl_native_sdk))]
    pub(super) fn link_test_runtime(
        &self,
        runtime: &[u8],
    ) -> Result<LinkedProgram<'a>, NativeError> {
        self.link_runtime(NonZeroUsize::MIN, runtime, false)
    }
    fn link_runtime(
        &self,
        workers: NonZeroUsize,
        runtime: &[u8],
        release: bool,
    ) -> Result<LinkedProgram<'a>, NativeError> {
        self.link_prepared(workers, runtime, release, |_, _| ())
            .map(|(linked, (), _)| linked)
    }

    #[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
    pub(super) fn save_session(
        self,
        workers: NonZeroUsize,
        source: &[u8],
        output: &Path,
        prior: Option<Box<SavedLink>>,
        verify: bool,
        report: impl Fn(&str, Duration),
    ) -> Result<Box<SavedLink>, NativeError> {
        let mut saved = prior.unwrap_or_default();
        // Only the full embedded dev runtime is reachable here. Its bytes and
        // the linker pin are fixed for this process. Recheck every pin first.
        let (linked, (), _) = self.link_using(
            workers,
            self.dev_runtime()?,
            false,
            |_, _| (),
            |sdk, command| {
                let inputs = std::env::current_dir().ok().map(|cwd| LinkInputs {
                    target: self.program.target(),
                    workers,
                    contract: self.contract,
                    linker: sdk.linker.path(),
                    pins: sdk.pins.clone(),
                    before: sdk.link_before.clone(),
                    after: sdk.link_after.clone(),
                    env: command
                        .get_envs()
                        .map(|(k, v)| (k.to_owned(), v.map(Into::into)))
                        .collect(),
                    cwd,
                });
                if inputs.is_none() || saved.inputs != inputs || saved.object != self.object {
                    saved.worker = None;
                }
                saved.inputs = inputs;
                saved.reused = !verify && saved.worker.is_some();
                saved.reused
            },
        )?;
        report("native SDK verification", linked.sdk_time);
        report("native staging", linked.staging_time);
        report("native link", linked.link_time);
        let start = Instant::now();
        linked.save_dev(source, output, Some(&mut saved))?;
        report("native packaging", start.elapsed());
        saved.object = self.object;
        Ok(saved)
    }

    fn link_prepared<T>(
        &self,
        workers: NonZeroUsize,
        runtime: &[u8],
        release: bool,
        prepare: impl FnOnce(&Directory, &Path) -> T,
    ) -> Result<(LinkedProgram<'a>, T, Instant), NativeError> {
        self.link_using(workers, runtime, release, prepare, |_, _| false)
    }

    fn link_using<T>(
        &self,
        workers: NonZeroUsize,
        runtime: &[u8],
        release: bool,
        prepare: impl FnOnce(&Directory, &Path) -> T,
        reuse: impl FnOnce(&crate::dev_sdk::Sdk, &Command) -> bool,
    ) -> Result<(LinkedProgram<'a>, T, Instant), NativeError> {
        let target = self.program.target();
        if target != host_target()? {
            return Err(NativeError::Unsupported("cross-target execution"));
        }
        let sdk_started = Instant::now();
        let sdk = crate::dev_sdk::Sdk::admit(
            target.triple(),
            Path::new(env!("ANVL_NATIVE_RUST_SYSROOT")),
        )
        .map_err(NativeError::Sdk)?;
        sdk.check_link_inputs_with_workers(workers.get())
            .map_err(NativeError::Sdk)?;
        let sdk_time = sdk_started.elapsed();
        let staging_started = Instant::now();
        let mut directory = Directory::create()?;
        let object = directory.write("module.o", &self.object)?;
        let runtime = directory.write("runtime.o", runtime)?;
        let executable = directory.stage("program.exe");
        let start = self
            .minimal
            .map(|worker| directory.write("start.o", worker.start))
            .transpose()?;
        let staging_time = staging_started.elapsed();
        let mut command = Command::new(sdk.linker.path());
        command.env_clear();
        if let Some(start) = start {
            // Retain the pinned ELF flags, replacing only CRT objects and
            // archives. Undefined references must still fail the link.
            command.args(sdk.link_before.iter().filter(|arg| !arg.ends_with(".o")));
            command.arg("--entry=_start").arg(start);
        } else {
            command.args(sdk.link_args(!release));
        }
        if target == Target::WindowsX64V2 {
            command.env(
                "SystemRoot",
                std::env::var_os("SystemRoot").ok_or(NativeError::Invalid("SystemRoot"))?,
            );
            command
                .arg(format!("/threads:{}", workers.get()))
                .arg(format!("/out:{}", executable.display()));
        } else {
            if release {
                command.arg("--gc-sections");
                if self.minimal.is_some() {
                    command.arg("--strip-all");
                }
            }
            command
                .arg(format!("--threads={}", workers.get()))
                .arg("-o")
                .arg(&executable);
        }
        command.arg(object).arg(runtime);
        if self.minimal.is_none() {
            command.args(&sdk.link_after);
        }
        // Dropped before the directory on every linker error.
        let pending = prepare(&directory, &executable);
        let started = Instant::now();
        // Only session packaging can consume a memory-only worker. Execution
        // and release callers always invoke the linker and require its file.
        let finished = if reuse(&sdk, &command) {
            started
        } else {
            let result = command.output().map_err(io_error)?;
            let finished = Instant::now();
            if !result.status.success() {
                return Err(NativeError::Link(
                    String::from_utf8_lossy(&result.stderr)
                        .chars()
                        .take(4096)
                        .collect(),
                ));
            }
            if !executable.is_file() {
                return Err(NativeError::Protocol("linker produced no executable"));
            }
            finished
        };
        let link_time = finished - started;
        let linked = LinkedProgram {
            program: self.program,
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            minimal: self.minimal.is_some(),
            contract: self.contract,
            site_starts: self.site_starts.clone(),
            directory,
            executable,
            sdk_time,
            staging_time,
            link_time,
        };
        Ok((linked, pending, finished))
    }
}
struct Running(Child);
impl Running {
    // A wakeup is only a hint. The caller still checks try_wait and
    // the same absolute deadline, even on systems without pidfd support.
    fn wait_for_exit(&self, deadline: Instant) -> Result<(), NativeError> {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(NativeError::Protocol("child exit timeout"));
        }
        let slice = remaining.min(Duration::from_millis(1));
        #[cfg(target_os = "linux")]
        let slice = match self.poll_exit(slice) {
            Ok(_) | Err(rustix::io::Errno::INTR) => return Ok(()),
            Err(_) => slice.min(deadline.saturating_duration_since(Instant::now())),
        };
        thread::sleep(slice);
        Ok(())
    }

    #[cfg(target_os = "linux")]
    fn poll_exit(&self, slice: Duration) -> rustix::io::Result<usize> {
        use rustix::{
            event::{PollFd, PollFlags, Timespec, poll},
            process::{Pid, PidfdFlags, pidfd_open},
        };
        let pidfd = pidfd_open(Pid::from_child(&self.0), PidfdFlags::empty())?;
        let mut fds = [PollFd::new(&pidfd, PollFlags::IN)];
        let timeout = Timespec::try_from(slice).map_err(|_| rustix::io::Errno::INVAL)?;
        poll(&mut fds, Some(&timeout))
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
#[cfg(windows)]
struct ProfileCleanup {
    launcher: PathBuf,
    nonce: String,
    completed: bool,
}
#[cfg(windows)]
impl Drop for ProfileCleanup {
    fn drop(&mut self) {
        use std::os::windows::process::CommandExt;
        if self.completed {
            return;
        }
        let _ = Command::new(&self.launcher)
            .arg("--cleanup")
            .arg(&self.nonce)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x08000000)
            .status();
    }
}
fn nonce() -> [u8; 16] {
    let a = std::collections::hash_map::RandomState::new();
    let b = std::collections::hash_map::RandomState::new();
    let mut a = a.build_hasher();
    let mut b = b.build_hasher();
    a.write_u64(SEQUENCE.fetch_add(1, Ordering::Relaxed));
    b.write_u32(std::process::id());
    let mut out = [0; 16];
    out[..8].copy_from_slice(&a.finish().to_le_bytes());
    out[8..].copy_from_slice(&b.finish().to_le_bytes());
    out
}
fn hex(bytes: &[u8]) -> String {
    const H: &[u8] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|b| [H[(b >> 4) as usize] as char, H[(b & 15) as usize] as char])
        .collect()
}
fn put32(out: &mut impl Extend<u8>, n: u32) {
    out.extend(n.to_le_bytes());
}
fn put64(out: &mut impl Extend<u8>, n: u64) {
    out.extend(n.to_le_bytes());
}
fn get32(bytes: &[u8], offset: usize) -> Result<u32, NativeError> {
    Ok(u32::from_le_bytes(
        bytes
            .get(offset..offset + 4)
            .ok_or(NativeError::Protocol("truncated u32"))?
            .try_into()
            .map_err(|_| NativeError::Protocol("u32"))?,
    ))
}
fn get64(bytes: &[u8], offset: usize) -> Result<u64, NativeError> {
    Ok(u64::from_le_bytes(
        bytes
            .get(offset..offset + 8)
            .ok_or(NativeError::Protocol("truncated u64"))?
            .try_into()
            .map_err(|_| NativeError::Protocol("u64"))?,
    ))
}
// The largest fixed report is the 52-byte handshake. Only larger
// variable-sized chunks need an allocation.
type FrameBody = smallvec::SmallVec<[u8; 64]>;

fn read_frame(
    socket: &mut WorkerStream,
    ordinal: u64,
    deadline: Instant,
) -> Result<(u16, FrameBody), NativeError> {
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .ok_or(NativeError::Protocol("native time limit"))?;
    socket.set_read_timeout(Some(remaining)).map_err(io_error)?;
    let mut header = [0; 16];
    socket.read_exact(&mut header).map_err(io_error)?;
    if header[4..6] != [1, 0] || get64(&header, 8)? != ordinal {
        return Err(NativeError::Protocol("frame version/order"));
    }
    let length = get32(&header, 0)? as usize;
    if length > FRAME_MAX {
        return Err(NativeError::Protocol("frame length"));
    }
    let mut bytes = FrameBody::from_elem(0, length);
    socket.read_exact(&mut bytes).map_err(io_error)?;
    Ok((u16::from_le_bytes([header[6], header[7]]), bytes))
}
fn write_frame(
    socket: &mut WorkerStream,
    kind: u16,
    ordinal: u64,
    bytes: &[u8],
    suffix: &[u8],
) -> Result<(), NativeError> {
    let length = u32::try_from(bytes.len().saturating_add(suffix.len()))
        .map_err(|_| NativeError::Protocol("response length"))?;
    let mut header = [0; 16];
    header[..4].copy_from_slice(&length.to_le_bytes());
    header[4..6].copy_from_slice(&1u16.to_le_bytes());
    header[6..8].copy_from_slice(&kind.to_le_bytes());
    header[8..].copy_from_slice(&ordinal.to_le_bytes());
    socket
        .write_all(&header)
        .and_then(|_| socket.write_all(bytes))
        .and_then(|_| socket.write_all(suffix))
        .map_err(io_error)
}
impl LinkedProgram<'_> {
    pub(super) fn lowered(&self) -> &LoweredProgram {
        &self.program.program
    }

    /// Ordinary CLI only. An eligible run omits allocation events; use execute
    /// for comparisons, replay and any consumer requiring a complete transcript.
    pub fn execute_ordinary(&self, input: &MachineInput) -> Result<Execution, NativeError> {
        self.run_ordinary(input, || {
            Worker::launch(&self.directory, &self.executable, self.contract, false)
        })
    }

    fn run_ordinary(
        &self,
        input: &MachineInput,
        launch: impl FnOnce() -> Result<Worker, NativeError>,
    ) -> Result<Execution, NativeError> {
        let program = self.lowered();
        // Composite results can contain boxes whose ordinals need the transcript.
        let result = self.result();
        let plain = result.scalar_kind().is_some()
            || result
                .aggregate_id()
                .and_then(|id| program.layouts.get(id as usize))
                .is_some_and(|layout| layout.is_text);
        let local = plain
            && input.sufficient_resources()
            && input.allocator().is_empty()
            && input.host().is_empty()
            && input.limits().allocator_requests() != 0
            && input.limits().trace_events() != 0
            && !program.stream
            && self.only_infallible_requests();
        self.run_worker(input, local, launch)
    }

    fn only_infallible_requests(&self) -> bool {
        // Never split a transcript, even across an untaken fallible branch.
        let mut found = false;
        for op in self.lowered().functions.iter().flat_map(|f| &f.operations) {
            if let Op::Request { operation, .. } = op {
                if operation.is_fallible() {
                    return false;
                }
                found = true;
            }
        }
        found
    }

    pub fn execute(&self, input: &MachineInput) -> Result<Execution, NativeError> {
        self.execute_worker(input, || {
            Worker::launch(&self.directory, &self.executable, self.contract, false)
        })
    }
}
impl WorkerContract for LinkedProgram<'_> {
    fn arguments(&self) -> Result<Vec<Option<ScalarType>>, NativeError> {
        let p = self.lowered();
        if text_entry(p) {
            return Ok(vec![None]);
        }
        p.functions[p.entry as usize]
            .signature
            .parameters
            .iter()
            .map(|(repr, mode, _)| {
                if *mode != ParameterMode::Read {
                    return Err(NativeError::Unsupported(
                        "native entry requires read-only scalars",
                    ));
                }
                repr.scalar_kind()
                    .map(Some)
                    .ok_or(NativeError::Unsupported("native entry scalar"))
            })
            .collect()
    }
    fn result(&self) -> Repr {
        let p = self.lowered();
        p.functions[p.entry as usize].signature.result
    }
    fn panic_site(&self, index: u32) -> Result<(DigestDescriptor, u32, PanicPayload), NativeError> {
        let owner = self
            .site_starts
            .partition_point(|start| *start <= index)
            .checked_sub(1)
            .ok_or(NativeError::Protocol("panic site"))?;
        let f = &self.lowered().functions[owner];
        let site = f
            .sites
            .get((index - self.site_starts[owner]) as usize)
            .ok_or(NativeError::Protocol("panic site"))?;
        let payload = site
            .payload
            .clone()
            .ok_or(NativeError::Protocol("call site cannot report a panic"))?;
        Ok((f.subject.clone(), site.node, payload))
    }
}

// A worker can be held only before START. Its absolute deadline and
// private channel travel with the child. Drop always kills and reaps it.
struct Worker {
    child: Running,
    socket: WorkerStream,
    started: Instant,
    #[cfg(target_os = "linux")]
    output: fs::File,
    #[cfg(not(target_os = "linux"))]
    stdout: thread::JoinHandle<std::io::Result<Vec<u8>>>,
    #[cfg(not(target_os = "linux"))]
    stderr: thread::JoinHandle<std::io::Result<Vec<u8>>>,
    #[cfg(windows)]
    profile_cleanup: ProfileCleanup,
}

impl Worker {
    fn launch(
        directory: &Directory,
        executable: &Path,
        contract: [u8; 32],
        prewarm: bool,
    ) -> Result<Self, NativeError> {
        Self::launch_inner(
            &directory.0,
            executable,
            contract,
            prewarm,
            #[cfg(windows)]
            None,
        )
    }

    fn launch_inner(
        directory: &Path,
        executable: &Path,
        contract: [u8; 32],
        prewarm: bool,
        #[cfg(windows)] gate: Option<std::sync::mpsc::Receiver<()>>,
    ) -> Result<Self, NativeError> {
        if prewarm && !cfg!(target_os = "linux") {
            return Err(NativeError::Unsupported("prewarming requires Linux"));
        }
        let nonce = nonce();
        #[cfg(windows)]
        let mut profile_cleanup = ProfileCleanup {
            launcher: directory.join("launcher.exe"),
            nonce: hex(&nonce),
            // No profile can exist before the one-shot release.
            completed: gate.is_some(),
        };
        #[cfg(windows)]
        let mut command = {
            let mut c = Command::new(directory.join("launcher.exe"));
            c.arg(executable);
            c
        };
        #[cfg(not(windows))]
        let mut command = Command::new(executable);
        command.env_clear().current_dir(directory);
        #[cfg(target_os = "linux")]
        let (mut socket, output) = {
            use rustix::pipe::{PipeFlags, pipe_with};
            use std::os::fd::OwnedFd;
            let (parent, worker) = WorkerStream::pair().map_err(io_error)?;
            // Any byte on either stream invalidates the outcome. A shared
            // nonblocking pipe needs no drain threads, even for large writes.
            let (reader, writer) = pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK)
                .map_err(|error| io_error(error.into()))?;
            command
                .arg(if prewarm {
                    "--prewarm-channel"
                } else {
                    "--channel"
                })
                .stdin(OwnedFd::from(worker))
                .stdout(writer.try_clone().map_err(io_error)?)
                .stderr(writer);
            (parent, fs::File::from(reader))
        };
        #[cfg(not(target_os = "linux"))]
        let listener = {
            let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(io_error)?;
            listener.set_nonblocking(true).map_err(io_error)?;
            command
                .arg(listener.local_addr().map_err(io_error)?.port().to_string())
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            listener
        };
        command.arg(hex(&nonce));
        if cfg!(windows) {
            for name in ["SystemRoot", "USERPROFILE", "LOCALAPPDATA", "APPDATA"] {
                command.env(
                    name,
                    std::env::var_os(name)
                        .ok_or(NativeError::Invalid("Windows profile environment"))?,
                );
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
            if gate.is_some() {
                command.arg("--await-link").stdin(Stdio::piped());
            }
        }
        let started = Instant::now();
        let deadline = started + TIMEOUT;
        let child = Running(command.spawn().map_err(io_error)?);
        #[cfg(not(target_os = "linux"))]
        let mut child = child;
        drop(command); // Close the parent's copies of the child endpoints.
        #[cfg(windows)]
        if let Some(gate) = gate {
            launch::release(gate, deadline, &mut child, &mut profile_cleanup)?;
        }
        #[cfg(not(target_os = "linux"))]
        let (stdout, stderr, mut socket) = {
            let stdout = child
                .0
                .stdout
                .take()
                .ok_or(NativeError::Protocol("stdout capture"))?;
            let stderr = child
                .0
                .stderr
                .take()
                .ok_or(NativeError::Protocol("stderr capture"))?;
            let capture = |stream: Box<dyn Read + Send>| {
                thread::spawn(move || {
                    let mut bytes = Vec::new();
                    stream
                        .take((FRAME_MAX + 1) as u64)
                        .read_to_end(&mut bytes)
                        .map(|_| bytes)
                })
            };
            let stdout = capture(Box::new(stdout));
            let stderr = capture(Box::new(stderr));
            let socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(e) => return Err(io_error(e)),
                }
                if child.0.try_wait().map_err(io_error)?.is_some() {
                    return Err(NativeError::Protocol("child exited before handshake"));
                }
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(NativeError::Protocol("child handshake timeout"));
                }
                thread::sleep(remaining.min(Duration::from_millis(1)));
            };
            socket.set_nonblocking(false).map_err(io_error)?;
            socket.set_nodelay(true).map_err(io_error)?;
            (stdout, stderr, socket)
        };
        let (kind, hello) = read_frame(&mut socket, 0, deadline)?;
        if kind == 10 && hello.len() == 8 {
            return Err(NativeError::Process(format!(
                "native launcher stage {}: Windows error {}",
                get32(&hello, 0)?,
                get32(&hello, 4)?
            )));
        }
        let expected_hello = if prewarm { 16 } else { 1 };
        if kind != expected_hello
            || hello.len() != 52
            || get32(&hello, 0)? != 1
            || hello[4..36] != contract
            || hello[36..] != nonce
        {
            return Err(NativeError::Protocol("artifact/runtime handshake"));
        }
        Ok(Self {
            child,
            socket,
            started,
            #[cfg(target_os = "linux")]
            output,
            #[cfg(not(target_os = "linux"))]
            stdout,
            #[cfg(not(target_os = "linux"))]
            stderr,
            #[cfg(windows)]
            profile_cleanup,
        })
    }
}

// All paths share one launcher, transcript validator and outcome decoder.
// Only the source of entry and panic information differs.
trait WorkerContract: super::value::Outputs + Sized {
    fn arguments(&self) -> Result<Vec<Option<ScalarType>>, NativeError>;
    fn result(&self) -> Repr;
    fn panic_site(&self, index: u32) -> Result<(DigestDescriptor, u32, PanicPayload), NativeError>;

    fn execute_worker(
        &self,
        input: &MachineInput,
        launch: impl FnOnce() -> Result<Worker, NativeError>,
    ) -> Result<Execution, NativeError> {
        self.run_worker(input, false, launch)
    }

    fn run_worker(
        &self,
        input: &MachineInput,
        local: bool,
        launch: impl FnOnce() -> Result<Worker, NativeError>,
    ) -> Result<Execution, NativeError> {
        let parameters = self.arguments()?;
        if input.arguments().len() != parameters.len() {
            return Err(NativeError::Protocol("entry argument count"));
        }
        let result = self.result();
        // START carries 72 bytes of limits and flags, then either one
        // bounded UTF-8 input or 16 bytes per scalar.
        // Borrow text directly from MachineInput. Only calls with more
        // than three scalar arguments need to spill this buffer.
        let mut start = smallvec::SmallVec::<[u8; 128]>::with_capacity(72 + 16 * parameters.len());
        let mut text_bytes: &[u8] = &[];
        put32(&mut start, 0);
        put32(&mut start, input.arguments().len() as u32);
        // START +8: retain the sufficient-resources bit for full replay.
        // Only 3 opts in to local receipts. Older runtimes reject bit 1.
        let flags = u32::from(input.sufficient_resources()) | (u32::from(local) << 1);
        put32(&mut start, flags);
        let text = matches!(parameters.as_slice(), [None]);
        put32(&mut start, u32::from(text));
        for limit in [
            input.limits().allocator_requests(),
            input.limits().trace_events(),
            input.limits().host_requests(),
            input.limits().value_bytes(),
            input.limits().heap_objects(),
            input.limits().value_elements(),
        ] {
            put64(&mut start, limit as u64);
        }
        put32(
            &mut start,
            u32::try_from(input.limits().value_depth())
                .map_err(|_| NativeError::Protocol("value depth"))?,
        );
        put32(&mut start, 0);
        for (kind, value) in parameters.into_iter().zip(input.arguments()) {
            let Some(k) = kind else {
                let anvl_runtime::RuntimeValue::Text(bytes) = value else {
                    return Err(NativeError::Protocol("entry text validity"));
                };
                if bytes.len() > 65_536 {
                    return Err(NativeError::Unsupported(
                        "native text input exceeds 65536 bytes",
                    ));
                }
                text_bytes = bytes.as_bytes();
                continue;
            };
            let bits = k
                .encode(value)
                .ok_or(NativeError::Protocol("entry scalar validity"))?;
            put64(&mut start, bits as u64);
            put64(&mut start, (bits >> 64) as u64);
        }
        let mut allocator = super::super::replay::Allocator::new(input).at_most(HEAP_MAX);
        let Worker {
            // Locals drop in reverse binding order. On protocol failure
            // reap the launcher before removing its Windows profile.
            #[cfg(windows)]
            mut profile_cleanup,
            mut child,
            mut socket,
            started,
            #[cfg(target_os = "linux")]
            mut output,
            #[cfg(not(target_os = "linux"))]
            stdout,
            #[cfg(not(target_os = "linux"))]
            stderr,
        } = launch()?;
        let deadline = started + TIMEOUT;
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or(NativeError::Protocol("native time limit"))?;
        socket
            .set_write_timeout(Some(remaining))
            .map_err(io_error)?;
        write_frame(&mut socket, 2, 0, &start, text_bytes)?;
        let (kind, ready) = read_frame(&mut socket, 1, deadline)?;
        let expected_boundary = if cfg!(windows) { 1 } else { 2 };
        if kind != 11
            || ready.len() != 12
            || get32(&ready, 0)? != 1
            || get32(&ready, 4)? != expected_boundary
            || get32(&ready, 8)? != 31
        {
            return Err(NativeError::Protocol("OS boundary admission"));
        }
        let mut ordinal = 2;
        let (outcome, kernel_ns, expected_status) = loop {
            let (kind, bytes) = read_frame(&mut socket, ordinal, deadline)?;
            ordinal = ordinal
                .checked_add(1)
                .ok_or(NativeError::Protocol("frame ordinal overflow"))?;
            if kind == 3 {
                if bytes.len() != 24 {
                    return Err(NativeError::Protocol("allocator request length"));
                }
                let operation = match get32(&bytes, 8)? {
                    0 => anvl_runtime::AllocationOperation::Box,
                    1 => anvl_runtime::AllocationOperation::TryBox,
                    2 => anvl_runtime::AllocationOperation::TextClone,
                    3 => anvl_runtime::AllocationOperation::TryTextClone,
                    4 => anvl_runtime::AllocationOperation::TextConcat,
                    5 => anvl_runtime::AllocationOperation::TryTextConcat,
                    6 => anvl_runtime::AllocationOperation::TextFromChar,
                    // Only an operation that can fail has an odd number.
                    8 => anvl_runtime::AllocationOperation::TextSlice,
                    _ => return Err(NativeError::Protocol("allocation operation")),
                };
                if local {
                    // Only the first unfunded request crosses the channel.
                    // Match replay::Allocator's request-before-trace precedence.
                    let requests = input.limits().allocator_requests().min(HEAP_MAX);
                    let trace = input.limits().trace_events();
                    if get64(&bytes, 0)? != requests.min(trace) as u64
                        || operation.is_fallible()
                        || get32(&bytes, 12)? != 0
                    {
                        return Err(NativeError::Protocol("allocator request binding"));
                    }
                    return Err(NativeError::Incomplete(if requests <= trace {
                        anvl_runtime::EvaluationLimit::AllocatorRequests
                    } else {
                        anvl_runtime::EvaluationLimit::TraceEvents
                    }));
                }
                if get64(&bytes, 0)? != allocator.events.len() as u64
                    || get32(&bytes, 12)? != u32::from(operation.is_fallible())
                {
                    return Err(NativeError::Protocol("allocator request binding"));
                }
                let (index, response) = allocator
                    .request(operation, get64(&bytes, 16)?, 0)
                    .map_err(replay_error)?;
                let mut body = [0; 16];
                body[..8].copy_from_slice(&index.to_le_bytes());
                let success = u32::from(response == anvl_runtime::AllocationResponse::Success);
                body[8..12].copy_from_slice(&success.to_le_bytes());
                write_frame(&mut socket, 4, ordinal - 1, &body, &[])?;
                continue;
            }
            if kind == 10 {
                return Err(NativeError::Protocol("runtime infrastructure failure"));
            }
            let elapsed = get64(&bytes, 0)?;
            if elapsed > TIMEOUT.as_nanos() as u64 {
                return Err(NativeError::Protocol("runtime timing bound"));
            }
            match kind {
                13 => {
                    if bytes.len() != 16 || get64(&bytes, 8)? != layout::type_id(result) {
                        return Err(NativeError::Protocol("aggregate outcome type"));
                    }
                    let mut encoded = FrameBody::new();
                    loop {
                        let (kind, chunk) = read_frame(&mut socket, ordinal, deadline)?;
                        ordinal = ordinal
                            .checked_add(1)
                            .ok_or(NativeError::Protocol("frame ordinal overflow"))?;
                        if kind == 15 && chunk.is_empty() {
                            break;
                        }
                        if kind != 14
                            || chunk.is_empty()
                            || chunk.len()
                                > input.limits().value_bytes().saturating_sub(encoded.len())
                        {
                            return Err(NativeError::Protocol("aggregate value chunk"));
                        }
                        if encoded.is_empty() {
                            encoded = chunk;
                        } else {
                            encoded.extend_from_slice(&chunk);
                        }
                    }
                    let value = super::value::decode(
                        self,
                        result,
                        &encoded,
                        input.limits(),
                        &allocator.events,
                    )?;
                    break (Outcome::Return(value), elapsed, 0);
                }
                7 => {
                    if bytes.len() != 28 {
                        return Err(NativeError::Protocol("scalar outcome length"));
                    }
                    let k = result
                        .scalar_kind()
                        .ok_or(NativeError::Unsupported("native aggregate outcome"))?;
                    if get32(&bytes, 8)? != scalar_code(k) {
                        return Err(NativeError::Protocol("outcome type"));
                    }
                    let bits =
                        u128::from(get64(&bytes, 12)?) | (u128::from(get64(&bytes, 20)?) << 64);
                    let value = k
                        .decode(bits)
                        .ok_or(NativeError::Protocol("outcome scalar validity"))?;
                    break (Outcome::Return(value), elapsed, 0);
                }
                8 => {
                    if bytes.len() < 32 {
                        return Err(NativeError::Protocol("panic outcome length"));
                    }
                    let index = u32::try_from(get64(&bytes, 8)?)
                        .map_err(|_| NativeError::Protocol("panic site"))?;
                    let (subject, node, payload) = self.panic_site(index)?;
                    let (tag, data) = panic_code(&payload);
                    if u64::from(get32(&bytes, 16)?) != tag || get64(&bytes, 20)? != data {
                        return Err(NativeError::Protocol("panic payload binding"));
                    }
                    let length = get32(&bytes, 28)? as usize;
                    if bytes.len() != 32
                        || (tag != 0 && length != 0)
                        || length > input.limits().value_bytes()
                    {
                        return Err(NativeError::Protocol("panic text length"));
                    }
                    let mut text = Vec::with_capacity(length);
                    while text.len() < length {
                        let (kind, chunk) = read_frame(&mut socket, ordinal, deadline)?;
                        ordinal = ordinal
                            .checked_add(1)
                            .ok_or(NativeError::Protocol("frame ordinal overflow"))?;
                        if kind != 12 || chunk.is_empty() || chunk.len() > length - text.len() {
                            return Err(NativeError::Protocol("panic text chunk"));
                        }
                        text.extend_from_slice(&chunk);
                    }
                    let payload = if tag == 0 {
                        PanicPayload::Explicit(
                            String::from_utf8(text)
                                .map_err(|_| NativeError::Protocol("panic UTF-8"))?
                                .into(),
                        )
                    } else {
                        payload
                    };
                    let info =
                        PanicInfo::new(subject.clone(), NodeSubject::new(subject, node), payload);
                    break (Outcome::Panic(info), elapsed, 101);
                }
                9 => {
                    if bytes.len() != 12 || get32(&bytes, 8)? != 1 {
                        return Err(NativeError::Protocol("resource outcome"));
                    }
                    break (
                        Outcome::ResourceAbort(ResourceAbort::OutOfMemory),
                        elapsed,
                        102,
                    );
                }
                _ => return Err(NativeError::Protocol("unexpected frame kind")),
            }
        };
        allocator.finish().map_err(replay_error)?;
        if !input.host().is_empty() {
            return Err(NativeError::InvalidInput(
                anvl_runtime::InvalidInput::ExtraHostResponse,
            ));
        }
        socket
            .set_read_timeout(Some(
                deadline
                    .checked_duration_since(Instant::now())
                    .ok_or(NativeError::Protocol("native time limit"))?,
            ))
            .map_err(io_error)?;
        let mut tail = [0];
        if socket.read(&mut tail).map_err(io_error)? != 0 {
            return Err(NativeError::Protocol("extra terminal frame"));
        }
        let status = loop {
            if let Some(status) = child.0.try_wait().map_err(io_error)? {
                break status;
            }
            child.wait_for_exit(deadline)?;
        };
        #[cfg(target_os = "linux")]
        let silent = is_silent(&mut output)?;
        #[cfg(not(target_os = "linux"))]
        let silent = {
            let out = stdout
                .join()
                .map_err(|_| NativeError::Protocol("stdout capture panic"))?
                .map_err(io_error)?;
            let err = stderr
                .join()
                .map_err(|_| NativeError::Protocol("stderr capture panic"))?
                .map_err(io_error)?;
            out.is_empty() && err.is_empty()
        };
        if status.code() != Some(expected_status) || !silent {
            return Err(NativeError::Process(format!(
                "inconsistent child exit/output: {status}"
            )));
        }
        // The Windows launcher returns a worker status only after it has
        // removed the profile. A cleanup failure returns 127. Keep the
        // fallback armed on every error, including early exits and timeouts.
        #[cfg(windows)]
        {
            profile_cleanup.completed = true;
        }
        let observation =
            SemanticObservation::new(true, Some(outcome), None, None, [], allocator.events, []);
        Ok(Execution {
            observation,
            wall_time: started.elapsed(),
            kernel_time: Duration::from_nanos(kernel_ns),
        })
    }
}
fn replay_error(e: super::super::replay::ReplayError) -> NativeError {
    match e {
        super::super::replay::ReplayError::Invalid(e) => NativeError::InvalidInput(e),
        super::super::replay::ReplayError::Limit(e) => NativeError::Incomplete(e),
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn frame_storage_keeps_small_messages_inline_and_limits_large_bodies() {
        let (mut sender, mut receiver) = WorkerStream::pair().unwrap();
        for (length, spilled) in [(0_u32, false), (52, false), (64, false), (65, true)] {
            let mut header = [0_u8; 16];
            header[..4].copy_from_slice(&length.to_le_bytes());
            header[4] = 1;
            header[6] = 14;
            header[8] = 3;
            sender.write_all(&header).unwrap();
            sender.write_all(&[0xa5; 65][..length as usize]).unwrap();
            let (kind, bytes) = read_frame(&mut receiver, 3, Instant::now() + TIMEOUT).unwrap();
            assert_eq!(kind, 14);
            assert_eq!(bytes.as_slice(), &[0xa5; 65][..length as usize]);
            assert_eq!(bytes.spilled(), spilled);
        }
        let mut oversized = [0_u8; 16];
        oversized[..4].copy_from_slice(&4_194_305_u32.to_le_bytes());
        oversized[4] = 1;
        sender.write_all(&oversized).unwrap();
        drop(sender);
        assert!(matches!(
            read_frame(&mut receiver, 0, Instant::now() + TIMEOUT),
            Err(NativeError::Protocol("frame length"))
        ));
    }

    #[test]
    fn a_worker_is_silent_while_another_process_still_holds_its_pipe() {
        use rustix::pipe::{PipeFlags, pipe_with};
        let pipe = || {
            let (reader, writer) = pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK).unwrap();
            (fs::File::from(reader), fs::File::from(writer))
        };
        let (mut reader, writer) = pipe();
        assert_eq!(is_silent(&mut reader), Ok(true));
        drop(writer);
        assert_eq!(is_silent(&mut reader), Ok(true));
        for held in [false, true] {
            let (mut reader, mut writer) = pipe();
            writer.write_all(b"x").unwrap();
            let copy = held.then(|| writer.try_clone().unwrap());
            drop(writer);
            assert_eq!(is_silent(&mut reader), Ok(false));
            drop(copy);
        }
    }

    #[test]
    fn a_ready_handshake_never_replaces_the_deadline_or_consumes_the_frame() {
        let (mut sender, mut receiver) = WorkerStream::pair().unwrap();
        write_frame(&mut sender, 1, 0, b"he", b"llo").unwrap();
        let mut child = Running(
            Command::new(std::env::current_exe().unwrap())
                .arg("--list")
                .stdout(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let expired = Instant::now();
        assert_eq!(
            read_frame(&mut receiver, 0, expired),
            Err(NativeError::Protocol("native time limit"))
        );
        assert_eq!(
            child.wait_for_exit(expired),
            Err(NativeError::Protocol("child exit timeout"))
        );
        let (kind, body) = read_frame(&mut receiver, 0, Instant::now() + TIMEOUT).unwrap();
        assert_eq!(kind, 1);
        assert_eq!(body.as_slice(), b"hello");
        // pidfd readiness leaves the exit status for try_wait. A kernel
        // without pidfd support must still complete via the bounded fallback.
        let deadline = Instant::now() + TIMEOUT;
        loop {
            child.wait_for_exit(deadline).unwrap();
            if let Some(status) = child.0.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
        }
    }
}
