//! Make a program from LLVM text and run it, as the Rust compiler does with its own programs:
//! with the same pinned compiler, linker and runtime, in the same sandbox and with the same
//! limits. In anvl-native, the part that starts a program and takes its answer is private. So
//! that is here once more, for programs whose types and places are numbered by someone else.
#![allow(dead_code)] // The tests and the example each need a part of this.
#[path = "../../../anvl-native/src/dev_sdk.rs"]
mod dev_sdk;

use crate::{bootstrap_program::Copy, bootstrap_steps::Declared};
use anvl_runtime::{
    ContractPhase, MachineInput, MachineLimits, NodeSubject, Outcome, PanicInfo, PanicPayload,
    ResourceAbort, RuntimeValue,
};
use sha2::{Digest, Sha256};
use std::{
    collections::hash_map::RandomState,
    fs,
    hash::{BuildHasher, Hasher},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[cfg(windows)]
use std::net::{TcpListener, TcpStream as Stream};
#[cfg(not(windows))]
use std::os::unix::net::UnixStream as Stream;

type Error = String;

/// The join report is one complete line. A diagnostic after success invalidates the build.
pub(crate) fn require_checked(report: &str) -> Result<(), Error> {
    if report != "checked\n" {
        return Err(format!("expected exactly checked and LF, got {report:?}"));
    }
    Ok(())
}

/// BOOT-002 compares every byte. The digests identify the artifacts in the report.
pub(crate) fn compare_stages(kind: &str, second: &[u8], third: &[u8]) -> Result<(), Error> {
    let describe = |bytes: &[u8]| {
        let digest: [u8; 32] = Sha256::digest(bytes).into();
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        format!("{} bytes, sha256={hex}", bytes.len())
    };
    if second != third {
        let offset = second
            .iter()
            .zip(third)
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| second.len().min(third.len()));
        return Err(format!(
            "{kind} differs at byte {offset}: Stage 2 {}, Stage 3 {}",
            describe(second),
            describe(third)
        ));
    }
    if second.is_empty() {
        return Err(format!("Stage 2 and Stage 3 produced empty {kind}"));
    }
    println!("Stage 2 = Stage 3 {kind}: {}", describe(second));
    Ok(())
}

pub const TARGET: &str = if cfg!(windows) {
    "x86_64-pc-windows-msvc"
} else {
    "x86_64-unknown-linux-gnu"
};
/// As in anvl-native: the longest message, and the longest run.
const LONGEST: usize = 4 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(120);

static NEXT: AtomicU64 = AtomicU64::new(0);
static TOOLS: LazyLock<Result<Tools, Error>> = LazyLock::new(Tools::new);

/// The pinned compiler and linker, and what they make of the runtime.
struct Tools {
    sdk: dev_sdk::Sdk,
    runtime: Vec<u8>,
    /// Starts a program in its sandbox. On Linux, the program itself does that.
    launcher: Option<Vec<u8>>,
}

/// A new folder that goes away with this.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Result<Self, Error> {
        let base = std::env::temp_dir().canonicalize().map_err(wrong)?;
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = base.join(format!("anvl-llvm-{}-{number}", std::process::id()));
        fs::create_dir(&folder).map_err(wrong)?;
        Ok(Self(folder))
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<PathBuf, Error> {
        let path = self.0.join(name);
        fs::write(&path, bytes).map_err(wrong)?;
        Ok(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn wrong(error: impl std::fmt::Display) -> Error {
    error.to_string()
}

fn finished(command: &mut Command) -> Result<(), Error> {
    let result = command.output().map_err(wrong)?;
    if result.status.success() {
        return Ok(());
    }
    let said = [result.stdout, result.stderr].concat();
    let said: String = String::from_utf8_lossy(&said).chars().take(4096).collect();
    Err(format!("{:?} failed: {said}", command.get_program()))
}

/// The pinned tools get nothing from the environment but what Windows needs.
fn tool(path: &Path) -> Command {
    let mut command = Command::new(path);
    command.env_clear();
    if let (true, Some(root)) = (cfg!(windows), std::env::var_os("SystemRoot")) {
        command.env("SystemRoot", root);
    }
    command
}

impl Tools {
    fn new() -> Result<Self, Error> {
        let root = option_env!("ANVL_NATIVE_RUST_SYSROOT");
        let root = root.ok_or("this host does not have the pinned native tools")?;
        let sdk = dev_sdk::Sdk::admit(TARGET, Path::new(root))?;
        sdk.check_link_inputs()?;
        sdk.llvm_compiler()?;
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../anvl-native/src/shared");
        let folder = Folder::new()?;
        let runtime = folder.0.join("runtime.o");
        // Cargo tests and the example start in different directories. Keep the
        // runtime's DWARF line tables, but give both builds the same source paths.
        let directory = if cfg!(windows) {
            "-fdebug-compilation-dir=.".to_owned()
        } else {
            let cwd = std::env::current_dir().map_err(wrong)?;
            let cwd = cwd.to_str().ok_or("non-UTF-8 runtime build directory")?;
            format!("-fdebug-prefix-map={cwd}=.")
        };
        let sources = format!(
            "-fdebug-prefix-map={}=crates/anvl-native/src/shared",
            source.display()
        );
        sdk.compile_with_flags(
            &source.join("native_runtime.c"),
            &runtime,
            &[&directory, &sources],
        )?;
        let launcher = if cfg!(windows) {
            let (object, launcher) = (folder.0.join("start.o"), folder.0.join("start.exe"));
            sdk.compile_runtime(&source.join("native_launcher_windows.c"), &object)?;
            let mut link = tool(&sdk.linker.path());
            link.args(sdk.link_args(false))
                .arg("/entry:wmainCRTStartup")
                .arg(format!("/out:{}", launcher.display()))
                .arg(&object)
                .args(&sdk.link_after);
            finished(&mut link)?;
            Some(fs::read(launcher).map_err(wrong)?)
        } else {
            None
        };
        let runtime = fs::read(runtime).map_err(wrong)?;
        Ok(Self {
            sdk,
            runtime,
            launcher,
        })
    }

    fn compile(&self, folder: &Folder, number: usize, text: &str, fast: bool) -> Result<(), Error> {
        let source = folder.write(&format!("{number}.ll"), text.as_bytes())?;
        let mut compiler = tool(&self.sdk.llvm_compiler()?);
        if cfg!(windows) {
            compiler.arg("-mno-incremental-linker-compatible");
        }
        compiler
            .args(["--no-default-config", "-x", "ir", "-c"])
            .args(["-fno-stack-protector", "-march=x86-64-v2"])
            .arg(format!("--target={TARGET}"))
            .arg(if fast { "-O2" } else { "-O0" })
            .arg(source)
            .arg("-o")
            .arg(folder.0.join(format!("{number}.o")))
            .current_dir(&folder.0);
        finished(&mut compiler)
    }
}

/// A program that can run.
pub struct Program {
    /// One copy for each thread. A start changes who may read the executable, so on Windows two
    /// starts of one copy can get into each other's way.
    copies: Vec<Mutex<Folder>>,
    contract: [u8; 32],
    pub compiling: Duration,
    pub linking: Duration,
}

/// How a program ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Ended {
    /// With a number: the code of its type and its bits.
    Number(u32, u128),
    /// With a value of the type that has this number: its parts, one behind the other.
    Value(u64, Vec<u8>),
    /// At this place, for the reason with this number. The other number belongs to the reason.
    Panic(u64, u32, u64, String),
    OutOfMemory,
}

/// The end, the time that the program itself took, and what it asked memory for.
pub struct Run {
    pub ended: Ended,
    pub time: Duration,
    pub requests: Vec<(u32, u64)>,
}

impl Program {
    /// Compile the parts of a program side by side, and link them in this order. The addresses
    /// of their functions have to be in the order of `anvl_native_functions`.
    pub fn new(parts: &[&str], fast: bool, copies: usize) -> Result<Self, Error> {
        let tools = TOOLS.as_ref().map_err(Clone::clone)?;
        let folder = Folder::new()?;
        let start = Instant::now();
        let contract: [u8; 32] = Sha256::digest(parts.concat()).into();
        let bytes: String = contract
            .iter()
            .map(|byte| format!("\\{byte:02X}"))
            .collect();
        let own = format!(
            "target triple = \"{TARGET}\"\n@anvl_program_contract = constant [32 x i8] c\"{bytes}\"\n"
        );
        let texts: Vec<_> = parts.iter().copied().chain([own.as_str()]).collect();
        let compile = |number: usize| tools.compile(&folder, number, texts[number], fast);
        let compile = &compile;
        let compiled: Result<(), Error> = thread::scope(|scope| {
            let runs = (0..texts.len()).map(|number| scope.spawn(move || compile(number)));
            let runs: Vec<_> = runs.collect();
            runs.into_iter().try_for_each(|run| run.join().unwrap())
        });
        compiled?;
        let compiling = start.elapsed();
        let start = Instant::now();
        let runtime = folder.write("runtime.o", &tools.runtime)?;
        let program = folder.0.join("program.exe");
        let mut link = tool(&tools.sdk.linker.path());
        link.args(tools.sdk.link_args(true));
        if cfg!(windows) {
            link.arg("/threads:1")
                .arg(format!("/out:{}", program.display()));
        } else {
            link.args(["--threads=1", "-o"]).arg(&program);
        }
        link.args((0..texts.len()).map(|number| folder.0.join(format!("{number}.o"))))
            .arg(runtime)
            .args(&tools.sdk.link_after);
        finished(&mut link)?;
        let copies = (0..copies).map(|_| {
            let own = Folder::new()?;
            let copy = own.0.join("program.exe");
            if cfg!(windows) {
                fs::copy(&program, copy).map_err(wrong)?;
            } else {
                // Another name for the same file. On Linux, nobody can run a file that is open for
                // writing, and a process that another thread starts just then keeps it open.
                fs::hard_link(&program, copy).map_err(wrong)?;
            }
            if let Some(launcher) = &tools.launcher {
                own.write("launcher.exe", launcher)?;
            }
            Ok(Mutex::new(own))
        });
        Ok(Self {
            copies: copies.collect::<Result<_, Error>>()?,
            contract,
            compiling,
            linking: start.elapsed(),
        })
    }

    /// The linked program.
    pub fn executable(&self) -> Result<Vec<u8>, Error> {
        fs::read(self.copies[0].lock().unwrap().0.join("program.exe")).map_err(wrong)
    }

    /// Each copy of a program that takes a text and gives one back.
    pub fn each_copy(self) -> Vec<Copy> {
        let count = self.copies.len();
        let program = Arc::new(self);
        let copies = (0..count).map(|copy| {
            let program = program.clone();
            Box::new(move |input: &str| {
                let input = RuntimeValue::Text(input.into());
                let input = MachineInput::new([input], [], [], MachineLimits::development());
                let input = input.unwrap().with_sufficient_resources();
                match program.run(copy, &input, false).map(|run| run.ended) {
                    Ok(Ended::Value(_, value)) => {
                        assert_eq!(number(&value, 0, 8).unwrap(), (value.len() - 8) as u64);
                        String::from_utf8(value[8..].into()).unwrap()
                    }
                    other => panic!("{other:?}"),
                }
            }) as Copy
        });
        copies.collect()
    }

    /// Run one of the copies. With `requests`, each one for memory is answered from here, so
    /// that they can be compared.
    pub fn run(&self, copy: usize, input: &MachineInput, requests: bool) -> Result<Run, Error> {
        let folder = self.copies[copy].lock().unwrap();
        let mut worker = Worker::start(&folder.0, self.contract)?;
        let (run, status) = worker.talk(input, requests)?;
        worker.end(status)?;
        Ok(run)
    }
}

/// A running program, and the way to talk to it.
struct Worker {
    child: Child,
    stream: Stream,
    /// The number of the next message in each direction.
    sent: u64,
    received: u64,
    end: Instant,
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn number(bytes: &[u8], at: usize, size: usize) -> Result<u64, Error> {
    let part = bytes.get(at..at + size).ok_or("a message is too short")?;
    let digits = part.iter().rev();
    Ok(digits.fold(0, |all, byte| all << 8 | u64::from(*byte)))
}

// native_owned_runtime.h sends consecutive receipts from zero. Only odd operations can fail.
fn allocation(bytes: &[u8], next: u64) -> Result<(u32, u64), Error> {
    if bytes.len() != 24 || number(bytes, 0, 8)? != next {
        return Err("invalid allocation sequence".into());
    }
    let operation = number(bytes, 8, 4)?;
    if !matches!(operation, 0..=6 | 8) || number(bytes, 12, 4)? != (operation & 1) {
        return Err("invalid allocation operation".into());
    }
    Ok((operation as u32, number(bytes, 16, 8)?))
}

#[test]
fn bootstrap_receipt_allocation_order_and_kind() {
    let mut body = [0; 24];
    body[8] = 3;
    body[12] = 1;
    body[16] = 17;
    assert_eq!(allocation(&body, 0), Ok((3, 17)));
    assert_eq!(
        allocation(&body, 1).unwrap_err(),
        "invalid allocation sequence"
    );
    body[8] = 7;
    assert_eq!(
        allocation(&body, 0).unwrap_err(),
        "invalid allocation operation"
    );
    body[8] = 8;
    assert_eq!(
        allocation(&body, 0).unwrap_err(),
        "invalid allocation operation"
    );
}

impl Worker {
    fn start(folder: &Path, contract: [u8; 32]) -> Result<Self, Error> {
        let mut nonce = [0; 16];
        for half in nonce.chunks_mut(8) {
            half.copy_from_slice(&RandomState::new().build_hasher().finish().to_le_bytes());
        }
        let name: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
        let end = Instant::now() + TIMEOUT;
        let program = folder.join("program.exe");
        let (child, stream) = launch(folder, &program, &name, end)?;
        let mut worker = Self {
            child,
            stream,
            sent: 0,
            received: 0,
            end,
        };
        let hello = worker.receive(1)?;
        if hello.len() != 52
            || number(&hello, 0, 4)? != 1
            || hello[4..36] != contract
            || hello[36..] != nonce
        {
            return Err("this is another program".into());
        }
        Ok(worker)
    }

    fn message(&mut self) -> Result<(u16, Vec<u8>), Error> {
        let left = self.end.checked_duration_since(Instant::now());
        let left = left.ok_or("the program takes too long")?;
        self.stream.set_read_timeout(Some(left)).map_err(wrong)?;
        let mut head = [0; 16];
        self.stream.read_exact(&mut head).map_err(wrong)?;
        let size = number(&head, 0, 4)? as usize;
        if head[4..6] != [1, 0] || number(&head, 8, 8)? != self.received || size > LONGEST {
            return Err("a message is wrong".into());
        }
        self.received += 1;
        let mut bytes = vec![0; size];
        self.stream.read_exact(&mut bytes).map_err(wrong)?;
        Ok((u16::from_le_bytes([head[6], head[7]]), bytes))
    }

    fn receive(&mut self, wanted: u16) -> Result<Vec<u8>, Error> {
        match self.message()? {
            (kind, bytes) if kind == wanted => Ok(bytes),
            other => Err(format!("expected a message {wanted}, not {other:?}")),
        }
    }

    fn send(&mut self, kind: u16, number: u64, bytes: &[u8]) -> Result<(), Error> {
        let mut all = (bytes.len() as u32).to_le_bytes().to_vec();
        all.extend(1_u16.to_le_bytes());
        all.extend(kind.to_le_bytes());
        all.extend(number.to_le_bytes());
        all.extend(bytes);
        self.stream.write_all(&all).map_err(wrong)
    }

    /// Give the program its input, and take what it says. The exit code goes with that.
    fn talk(&mut self, input: &MachineInput, requests: bool) -> Result<(Run, i32), Error> {
        self.send(2, 0, &first_message(input, requests)?)?;
        let ready = self.receive(11)?;
        let sandbox = if cfg!(windows) { 1 } else { 2 };
        if ready.len() != 12
            || number(&ready, 0, 4)? != 1
            || number(&ready, 4, 4)? != sandbox
            || number(&ready, 8, 4)? != 31
        {
            return Err("the program has no sandbox".into());
        }
        let mut asked = Vec::new();
        loop {
            let (kind, bytes) = self.message()?;
            if kind == 3 {
                let count = asked.len() as u64;
                if !requests || asked.len() >= input.limits().allocator_requests() {
                    return Err("too many requests for memory".into());
                }
                let request = allocation(&bytes, count)?;
                let success = 1_u64;
                #[cfg(test)]
                let success = if input.allocator().is_empty() {
                    success
                } else {
                    use anvl_runtime::{AllocationOperation, AllocationResponse};
                    let entry = input
                        .allocator()
                        .get(asked.len())
                        .ok_or("missing allocation response")?;
                    let expected = entry.request();
                    let operation = match expected.operation() {
                        AllocationOperation::TryBox => 1,
                        AllocationOperation::TryTextClone => 3,
                        AllocationOperation::TryTextConcat => 5,
                        _ => return Err("expected a fallible allocation".into()),
                    };
                    if expected.ordinal() != count
                        || request != (operation, expected.logical_extent())
                    {
                        return Err("allocation transcript mismatch".into());
                    }
                    u64::from(entry.response() == AllocationResponse::Success)
                };
                asked.push(request);
                let answer = [count.to_le_bytes(), success.to_le_bytes()].concat();
                self.send(4, self.received - 1, &answer)?;
                continue;
            }
            if kind == 10 {
                let why = number(&bytes, 0, 4)?;
                return Err(format!("the runtime found a mistake: {why}"));
            }
            let time = Duration::from_nanos(number(&bytes, 0, 8)?);
            let (ended, status) = match kind {
                7 if bytes.len() == 28 => {
                    let high = u128::from(number(&bytes, 20, 8)?) << 64;
                    let bits = high | u128::from(number(&bytes, 12, 8)?);
                    (Ended::Number(number(&bytes, 8, 4)? as u32, bits), 0)
                }
                8 if bytes.len() == 32 => {
                    let size = number(&bytes, 28, 4)? as usize;
                    if size > input.limits().value_bytes()
                        || (size != 0 && number(&bytes, 16, 4)? != 0)
                    {
                        return Err("invalid panic text length".into());
                    }
                    let mut text = Vec::new();
                    while text.len() < size {
                        let part = self.receive(12)?;
                        if part.is_empty() || part.len() > size - text.len() {
                            return Err("invalid panic text chunk".into());
                        }
                        text.extend(part);
                    }
                    let text = String::from_utf8(text).map_err(wrong)?;
                    let (place, why) = (number(&bytes, 8, 8)?, number(&bytes, 16, 4)? as u32);
                    (Ended::Panic(place, why, number(&bytes, 20, 8)?, text), 101)
                }
                9 if bytes.len() == 12 && number(&bytes, 8, 4)? == 1 => (Ended::OutOfMemory, 102),
                13 if bytes.len() == 16 => {
                    // start.anvl marks table references with bit 31. This checks only the tag class.
                    let id = number(&bytes, 8, 8)?;
                    if id >> 31 != 1 {
                        return Err("invalid composite tag".into());
                    }
                    let mut value = Vec::new();
                    loop {
                        match self.message()? {
                            (14, part) => {
                                if part.is_empty()
                                    || part.len() > input.limits().value_bytes() - value.len()
                                {
                                    return Err("invalid value chunk".into());
                                }
                                value.extend(part);
                            }
                            (15, rest) if rest.is_empty() => break,
                            other => return Err(format!("this is no value: {other:?}")),
                        }
                    }
                    (Ended::Value(id, value), 0)
                }
                _ => return Err(format!("invalid terminal message: {kind}")),
            };
            #[cfg(test)]
            if asked.len() < input.allocator().len() {
                return Err("unused allocation response".into());
            }
            let run = Run {
                ended,
                time,
                requests: asked,
            };
            return Ok((run, status));
        }
    }

    /// The program says nothing more, and it ends as it said.
    fn end(mut self, wanted: i32) -> Result<(), Error> {
        let mut rest = Vec::new();
        self.stream.read_to_end(&mut rest).map_err(wrong)?;
        let status = loop {
            if let Some(status) = self.child.try_wait().map_err(wrong)? {
                break status;
            }
            if Instant::now() > self.end {
                return Err("the program does not end".into());
            }
            thread::sleep(Duration::from_millis(1));
        };
        let mut said = Vec::new();
        for stream in [
            self.child
                .stdout
                .take()
                .map(|out| Box::new(out) as Box<dyn Read>),
            self.child
                .stderr
                .take()
                .map(|out| Box::new(out) as Box<dyn Read>),
        ] {
            let mut stream = stream.ok_or("no output")?;
            stream.read_to_end(&mut said).map_err(wrong)?;
        }
        if status.code() != Some(wanted) || !rest.is_empty() || !said.is_empty() {
            let said = String::from_utf8_lossy(&said).into_owned();
            return Err(format!("the program ended with {status}: {said}"));
        }
        Ok(())
    }
}

/// The end of a program as the interpreters say it, with the place of a panic among its steps.
pub fn outcome(ended: &Ended, steps: &str, declared: &Declared) -> Result<Outcome, Error> {
    let main = steps.split("fn main::main\n").nth(1);
    let gives = main.and_then(|main| main.lines().find_map(|line| line.strip_prefix("gives ")));
    let gives = gives.ok_or("no main function")?;
    Ok(match ended {
        Ended::Number(kind, bits) => {
            if *kind != declared.plain_number(gives)? {
                return Err(format!("the result has the type {kind}"));
            }
            // start.anvl zero-extends the scalar register into two words.
            let width = kind & 255;
            if width < 128 && bits >> width != 0 {
                return Err("excess scalar bits".into());
            }
            Outcome::Return(declared.value(gives, &bits.to_le_bytes(), true)?)
        }
        Ended::Value(_, _) if declared.plain_number(gives).is_ok() => {
            return Err("expected a scalar result".into());
        }
        Ended::Value(_, bytes) => Outcome::Return(declared.value(gives, bytes, false)?),
        Ended::OutOfMemory => Outcome::ResourceAbort(ResourceAbort::OutOfMemory),
        Ended::Panic(place, why, clause, text) => {
            if (*why != 0 && !text.is_empty()) || (*why != 6 && *clause != 0) {
                return Err("invalid panic data".into());
            }
            let payload = match why {
                0 => PanicPayload::Explicit(text.as_str().into()),
                1 => PanicPayload::Overflow,
                2 => PanicPayload::DivideByZero,
                3 => PanicPayload::InvalidShift,
                4 => PanicPayload::Bounds,
                5 => PanicPayload::AssertionFailed,
                6 => PanicPayload::ContractViolation {
                    phase: match clause >> 32 {
                        0 => ContractPhase::Requires,
                        1 => ContractPhase::Ensures,
                        _ => return Err("invalid panic data".into()),
                    },
                    ordinal: *clause as u32,
                },
                _ => return Err(format!("no such reason: {why}")),
            };
            let (name, step) = panic_step(steps, *place, *why, *clause)?;
            let function = declared.function(name)?;
            let node = NodeSubject::new(function.clone(), step);
            Outcome::Panic(PanicInfo::new(function, node, payload))
        }
    })
}

// start.anvl counts all steps, including cleanup omitted by code_inputs.
// Only a real instruction in the emitted part may report a panic.
fn panic_step(steps: &str, mut place: u64, why: u32, clause: u64) -> Result<(&str, u32), Error> {
    let mut function = None;
    let mut local = 0_u32;
    for line in steps.lines() {
        if let Some(name) = line.strip_prefix("fn ") {
            function = Some(name);
            local = 0;
        } else if line.starts_with("failures ") {
            function = None;
        } else if line.starts_with("let ") || line.starts_with("do ") {
            if place == 0 {
                let name = function.ok_or("no such panic step")?;
                let mut words = line.split_ascii_whitespace();
                let op = words.nth(if line.starts_with("let ") { 3 } else { 1 });
                let valid = match (op, why) {
                    (Some("panic"), 0)
                    | (Some("try_negate" | "try_convert"), 1)
                    | (Some("try_index" | "try_update" | "try_in" | "try_place"), 4)
                    | (Some("try_assert"), 5) => true,
                    (Some("try_binary"), tag) => matches!(
                        (words.next(), tag),
                        (Some("add" | "subtract" | "multiply"), 1)
                            | (Some("divide" | "remainder"), 1 | 2)
                            | (Some("shift_left" | "shift_right"), 3)
                    ),
                    (Some("try_clause"), 6) => {
                        words.nth(1).and_then(|p| p.parse::<u64>().ok()) == Some(clause >> 32)
                            && words.next().and_then(|n| n.parse::<u32>().ok())
                                == Some(clause as u32)
                    }
                    _ => false,
                };
                if !valid {
                    return Err("wrong panic reason for step".into());
                }
                return Ok((name, local));
            }
            place -= 1;
            local = local.checked_add(1).ok_or("too many steps")?;
        }
    }
    Err("no such panic step".into())
}

#[test]
fn bootstrap_receipt_cleanup_counts_towards_next_function() {
    let steps = "fn a
failures 1
do drop 3
fn b
let 1 copy try_clause 0 1 2 : unit
";
    assert_eq!(panic_step(steps, 1, 6, (1 << 32) | 2), Ok(("b", 0)));
    for (reason, data) in [(6, 2), (6, (1 << 32) | 3), (5, 0)] {
        assert_eq!(
            panic_step(steps, 1, reason, data).unwrap_err(),
            "wrong panic reason for step"
        );
    }
}

/// The limits and the arguments: numbers, or one text.
fn first_message(input: &MachineInput, requests: bool) -> Result<Vec<u8>, Error> {
    let flags = match (
        input.sufficient_resources(),
        input.allocator().is_empty(),
        requests,
    ) {
        (true, true, true) => 1,
        (true, true, false) => 3,
        // Full replay, bounded by the trace limit and the native runtime's HEAP_MAX.
        #[cfg(test)]
        (false, false, true)
            if input.allocator().len() <= input.limits().trace_events().min(65_536) =>
        {
            0
        }
        _ => return Err("this runs only with enough memory".into()),
    };
    if !input.host().is_empty() {
        return Err("this runs only with enough memory".into());
    }
    let arguments = input.arguments();
    let text = match arguments {
        [RuntimeValue::Text(text)] if text.len() <= 65_536 => Some(text.as_bytes()),
        _ => None,
    };
    let mut all = vec![0; 4];
    // 1 says that there is enough memory, and 3 also that nobody wants to hear about it.
    for word in [arguments.len() as u32, flags, u32::from(text.is_some())] {
        all.extend(word.to_le_bytes());
    }
    let limits = input.limits();
    for limit in [
        limits.allocator_requests(),
        limits.trace_events(),
        limits.host_requests(),
        limits.value_bytes(),
        limits.heap_objects(),
        limits.value_elements(),
    ] {
        all.extend((limit as u64).to_le_bytes());
    }
    all.extend((limits.value_depth() as u32).to_le_bytes());
    all.extend([0; 4]);
    if let Some(text) = text {
        all.extend(text);
        return Ok(all);
    }
    for argument in arguments {
        let bits = match argument {
            RuntimeValue::Bool(value) => u128::from(*value),
            RuntimeValue::Unsigned { value, .. } => *value,
            RuntimeValue::Character(value) => u128::from(u32::from(*value)),
            RuntimeValue::Float32(bits) => u128::from(*bits),
            RuntimeValue::Float64(bits) => u128::from(*bits),
            RuntimeValue::Signed { value, width } => {
                let bits = u32::from(width.bits());
                *value as u128 & (u128::MAX >> (128 - bits))
            }
            RuntimeValue::Unit => 0,
            other => return Err(format!("no such argument: {other:?}")),
        };
        all.extend(bits.to_le_bytes());
    }
    Ok(all)
}

#[cfg(windows)]
fn launch(
    folder: &Path,
    program: &Path,
    name: &str,
    end: Instant,
) -> Result<(Child, Stream), Error> {
    use std::os::windows::process::CommandExt;
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(wrong)?;
    listener.set_nonblocking(true).map_err(wrong)?;
    let port = listener.local_addr().map_err(wrong)?.port();
    let mut command = Command::new(folder.join("launcher.exe"));
    command
        .env_clear()
        .current_dir(folder)
        .arg(program)
        .arg(port.to_string())
        .arg(name)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // It gets no window.
        .creation_flags(0x0800_0000);
    for name in ["SystemRoot", "USERPROFILE", "LOCALAPPDATA", "APPDATA"] {
        command.env(name, std::env::var_os(name).ok_or("no such folder")?);
    }
    let mut child = command.spawn().map_err(wrong)?;
    let stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(wrong(error)),
        }
        if child.try_wait().map_err(wrong)?.is_some() || Instant::now() > end {
            let _ = child.kill();
            return Err("the program does not start".into());
        }
        thread::sleep(Duration::from_millis(1));
    };
    stream.set_nonblocking(false).map_err(wrong)?;
    stream.set_nodelay(true).map_err(wrong)?;
    Ok((child, stream))
}

#[cfg(not(windows))]
fn launch(folder: &Path, program: &Path, name: &str, _: Instant) -> Result<(Child, Stream), Error> {
    use std::os::fd::OwnedFd;
    let (own, other) = Stream::pair().map_err(wrong)?;
    let mut command = Command::new(program);
    command
        .env_clear()
        .current_dir(folder)
        .args(["--channel", name])
        .stdin(OwnedFd::from(other))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Ok((command.spawn().map_err(wrong)?, own))
}
