//! Opt-in AOT adapters. Generated code runs only in a child process.
mod codegen;
#[cfg(test)]
mod conformance;
mod layout;
mod llvm;
mod object;
mod process;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod scan_plan;
mod stream_worker;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use scan_plan::{ScanField, ScanPlan};
mod value;

use super::*;
use cranelift_codegen::{FinalizedRelocTarget, binemit::Reloc, ir, isa};
use std::{num::NonZeroUsize, time::Duration};

#[cfg(anvl_native_sdk)]
const RUNTIME: Result<&[u8], &str> = Ok(include_bytes!(concat!(
    env!("OUT_DIR"),
    "/anvl-native-runtime.obj"
)));
#[cfg(not(anvl_native_sdk))]
const RUNTIME: Result<&[u8], &str> = Err(env!("ANVL_NATIVE_SDK_ERROR"));

struct MinimalWorker {
    runtime: &'static [u8],
    start: &'static [u8],
}
#[cfg(all(anvl_native_sdk, target_os = "linux", target_arch = "x86_64"))]
const MINIMAL: Option<&MinimalWorker> = Some(&MinimalWorker {
    runtime: include_bytes!(concat!(env!("OUT_DIR"), "/anvl-native-minimal.obj")),
    start: include_bytes!(concat!(env!("OUT_DIR"), "/anvl-native-start.obj")),
});
#[cfg(not(all(anvl_native_sdk, target_os = "linux", target_arch = "x86_64")))]
const MINIMAL: Option<&MinimalWorker> = None;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Optimization {
    None,
    #[default]
    Speed,
}
#[derive(Clone, Debug)]
pub struct Options {
    pub optimization: Optimization,
    pub workers: NonZeroUsize,
    pub verifier: bool,
    pub debug: DebugLines,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            optimization: Optimization::Speed,
            workers: NonZeroUsize::MIN,
            verifier: cfg!(debug_assertions) || std::env::var_os("CI").is_some(),
            debug: DebugLines::default(),
        }
    }
}
/// Reporting metadata only; it never supplies an instruction, type or check.
#[derive(Clone, Debug, Default)]
pub struct DebugLines {
    pub file: String,
    pub by_function: Vec<Vec<u32>>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NativeError {
    Unsupported(&'static str),
    LlvmFrame(Box<LlvmFrame>),
    Invalid(&'static str),
    Codegen(String),
    Object(String),
    Sdk(String),
    Link(String),
    Process(String),
    Protocol(&'static str),
    InvalidInput(anvl_runtime::InvalidInput),
    Incomplete(anvl_runtime::EvaluationLimit),
}
/// Logical, individually aligned LLVM storage before machine code generation.
/// Resolve the function through VerifiedLoweredProgram::subjects in this build.
#[derive(Clone, Eq, PartialEq)]
pub struct LlvmFrame {
    pub function: usize,
    pub source_index: u32,
    pub entry_bridge: bool,
    pub alloca_bytes: usize,
    pub virtual_bytes: usize,
    pub total_bytes: usize,
    pub limit_bytes: usize,
    pub largest_bytes: usize,
    pub largest: String,
}

impl std::fmt::Display for LlvmFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let scope = if self.entry_bridge {
            "entry bridge for "
        } else {
            ""
        };
        write!(
            f,
            "native stack storage budget exceeded in LLVM {scope}f{} (SSA {}). \
            {} bytes charged ({} aligned alloca bytes + {} virtual bytes), limit {} bytes. \
            Largest slot {} ({} bytes). Reduce array sizes or keep fewer snapshots live.",
            self.function,
            self.source_index,
            self.total_bytes,
            self.alloca_bytes,
            self.virtual_bytes,
            self.limit_bytes,
            self.largest,
            self.largest_bytes
        )
    }
}

impl std::fmt::Debug for LlvmFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CompileTimes {
    pub cranelift: Duration,
    pub llvm: Duration,
    /// Peak aligned IR alloca bytes along a direct call chain, including
    /// the entry bridge. None when unknown or unavailable. Excludes machine overhead.
    pub llvm_stack: Option<usize>,
    pub object: Duration,
}
/// Private constructor binds code, subjects, sites, descriptor and runtime.
pub struct Artifact<'a> {
    program: &'a VerifiedLoweredProgram,
    minimal: Option<&'static MinimalWorker>,
    object: Vec<u8>,
    contract: [u8; 32],
    site_starts: Vec<u32>,
    pub times: CompileTimes,
}
impl Artifact<'_> {
    pub fn object_bytes(&self) -> &[u8] {
        &self.object
    }
}
#[derive(Clone, PartialEq)]
struct Compiled {
    code: Vec<u8>,
    relocations: Vec<(u32, Reloc, u32, u32, i64)>,
    unwind: isa::unwind::UnwindInfo,
    locations: Vec<(u32, u32, u32)>,
}
/// anvl-native-runtime/1 operation word; remaining words are the primitive's arguments.
#[repr(u64)]
enum OwnedPrimitive {
    Request = 0,
    NewBox = 1,
    NewText = 2,
    Free = 3,
    Drop = 4,
    TextEqual = 5,
    TextScalarCount = 6,
    TextScalarAt = 7,
    BoxAddress = 8,
    CopyBytes = 9,
    ZeroBytes = 10,
    EncodeChar = 11,
    TextOffset = 12,
}
#[derive(Clone, Copy)]
enum Helper {
    ArgumentLow,
    ArgumentHigh,
    ReturnScalar,
    Panic,
    OutOfMemory,
    Numeric,
    ReturnValue,
    Owned,
    ArgumentText,
}
impl Helper {
    const ALL: [Self; 9] = [
        Self::ArgumentLow,
        Self::ArgumentHigh,
        Self::ReturnScalar,
        Self::Panic,
        Self::OutOfMemory,
        Self::Numeric,
        Self::ReturnValue,
        Self::Owned,
        Self::ArgumentText,
    ];
    fn name(self) -> &'static str {
        match self {
            Self::ArgumentLow => "anvl_argument_low",
            Self::ArgumentHigh => "anvl_argument_high",
            Self::ReturnScalar => "anvl_return_scalar",
            Self::Panic => "anvl_panic",
            Self::OutOfMemory => "anvl_out_of_memory",
            Self::Numeric => "anvl_numeric",
            Self::ReturnValue => "anvl_return_value",
            Self::Owned => "anvl_owned",
            Self::ArgumentText => "anvl_argument_text",
        }
    }
    fn signature(self, cc: isa::CallConv) -> ir::Signature {
        let (parameters, results) = match self {
            Self::ArgumentLow | Self::ArgumentHigh => (1, 1),
            Self::ReturnScalar => (3, 0),
            Self::Panic => (5, 0),
            Self::OutOfMemory => (0, 0),
            Self::Numeric => (9, 0),
            Self::ReturnValue => (2, 0),
            Self::Owned => (6, 1),
            Self::ArgumentText => (0, 1),
        };
        let mut s = ir::Signature::new(cc);
        s.params
            .extend((0..parameters).map(|_| ir::AbiParam::new(ir::types::I64)));
        s.returns
            .extend((0..results).map(|_| ir::AbiParam::new(ir::types::I64)));
        s
    }
}
// START carries either the existing scalar slots or one UTF-8 byte string.
// Only the worker constructs the address of the borrowed text descriptor.
fn text_entry(p: &LoweredProgram) -> bool {
    matches!(
        p.functions[p.entry as usize].signature.parameters.as_slice(),
        [(repr, ParameterMode::Read, wire)]
            if wire.class == WireClass::Address && repr.aggregate_id().is_some_and(|id| p.layouts[id as usize].is_text)
    )
}
fn scalar_code(k: ScalarType) -> u32 {
    match k {
        ScalarType::Unit | ScalarType::Never => 0,
        ScalarType::Unsigned(n) => u32::from(n),
        ScalarType::Signed(n) => 0x100 | u32::from(n),
        ScalarType::Usize => 0x240,
        ScalarType::Bool => 0x308,
        ScalarType::Char => 0x420,
        ScalarType::F32 => 0x520,
        ScalarType::F64 => 0x540,
    }
}
fn panic_code(payload: &anvl_runtime::PanicPayload) -> (u64, u64) {
    use anvl_runtime::{ContractPhase, PanicPayload::*};
    match payload {
        Explicit(_) => (0, 0),
        Overflow => (1, 0),
        DivideByZero => (2, 0),
        InvalidShift => (3, 0),
        Bounds => (4, 0),
        AssertionFailed => (5, 0),
        ContractViolation { phase, ordinal } => (
            6,
            u64::from(*ordinal)
                | if *phase == ContractPhase::Ensures {
                    1 << 32
                } else {
                    0
                },
        ),
    }
}

pub use codegen::{SessionCodegen, compile, compile_minimal};
pub use llvm::{StreamObject, compile_llvm, compile_stream_llvm, emit_hosted_llvm};
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub use process::PreparedWorker;
pub use process::{Execution, LinkedProgram, save_native_release};
#[cfg(all(any(target_os = "linux", windows), target_arch = "x86_64"))]
pub use process::{Frontend, Release, Standalone};
pub use stream_worker::save_stream_worker;

/// Host code generator for an already verified SSA program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Backend {
    Cranelift,
    Llvm,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RunError {
    Lowering(super::Error),
    Native(NativeError),
}

/// Lower and verify on the current host, then run the pinned native worker.
/// Keep the full observation, including infallible allocation requests.
pub fn run_verified(
    program: &anvl_ssa::VerifiedProgram,
    input: &anvl_runtime::MachineInput,
    backend: Backend,
    limits: Limits,
    options: &Options,
) -> Result<Execution, RunError> {
    let target = process::host_target().map_err(RunError::Native)?;
    let lowered =
        lower_and_verify(program, target, limits, options.workers).map_err(RunError::Lowering)?;
    let artifact = match backend {
        Backend::Cranelift => compile(&lowered, options),
        Backend::Llvm => compile_llvm(&lowered, options),
    }
    .map_err(RunError::Native)?;
    #[cfg(windows)]
    {
        let (execution, overlap) = artifact
            .link_and_execute_verified(options.workers, input, |_| {})
            .map_err(RunError::Native)?;
        if std::env::var_os("ANVL_PROFILE_COMPILE").is_some() {
            eprintln!(
                "compile stage: verified launcher overlap: {:.3} ms",
                overlap.as_secs_f64() * 1000.0
            );
        }
        Ok(execution)
    }
    #[cfg(not(windows))]
    {
        artifact
            .link(options.workers)
            .and_then(|linked| linked.execute(input))
            .map_err(RunError::Native)
    }
}
