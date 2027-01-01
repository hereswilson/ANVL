//! Decision 0054's compiler-private shared native form and opt-in AOT adapter.
//! Constructors stay private; consumers can only execute verified programs.

mod interpret;
mod keys;
pub mod llvm;
#[cfg(any(feature = "native-dev", test))]
mod loop_bounds;
mod lower;
mod memory;
#[cfg(feature = "native-dev")]
pub mod native;
mod replay;
mod representation;
mod scalar;
mod source;
#[cfg(any(feature = "native-dev", test))]
mod storage;
#[doc(hidden)]
pub mod stream;
#[cfg(feature = "native-dev")]
pub(super) mod stream_meter;
#[cfg(test)]
mod tests;
mod verify;

use anvl_runtime::{BinaryOperator, NodeSubject, PanicPayload, ParameterMode, UnaryOperator};
use anvl_semantic::DigestDescriptor;
use anvl_type::ConversionPolicy;
use representation::{Layout, Repr, Representations, Shape};
use smallvec::SmallVec;

pub use interpret::{ExecutionLimits, InterpretError, interpret, interpret_with_input};
pub use lower::lower;
pub use memory::MemoryFault;
pub use scalar::ScalarType;
pub use verify::{lower_and_verify, lower_and_verify_dev, verify};

type Reg = u32;
type BlockId = u32;
type FunctionId = u32;
type CheckId = u32;
type Regs = SmallVec<[Reg; 2]>;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Operands {
    start: u32,
    count: u32,
}
impl Operands {
    fn len(self) -> usize {
        self.count as usize
    }
}

/// Closed admitted descriptor: never derives ISA features from the host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    WindowsX64V2,
    LinuxX64V2,
    /// Experimental ELF and hosted IR export. No matching execution SDK.
    #[cfg(feature = "native-arm64")]
    LinuxArm64,
    /// Hosted IR export only. No local Apple SDK or execution authority.
    DarwinX64V2,
    DarwinArm64,
    /// Scalar-only LLVM export. Never admits a host SDK or runtime.
    Freestanding(llvm::Platform),
}

/// Physical register convention selected by private shared-call ABI version 1.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegisterConvention {
    SysV64,
    Aapcs64,
    PlatformC,
}

impl Target {
    pub const fn pointer_width(self) -> anvl_runtime::TargetPointerWidth {
        match self {
            Self::Freestanding(platform) => platform.width(),
            _ => anvl_runtime::TargetPointerWidth::W64,
        }
    }
    pub const fn triple(self) -> &'static str {
        match self {
            Self::WindowsX64V2 => "x86_64-pc-windows-msvc",
            Self::LinuxX64V2 => "x86_64-unknown-linux-gnu",
            #[cfg(feature = "native-arm64")]
            Self::LinuxArm64 => "aarch64-unknown-linux-gnu",
            Self::DarwinX64V2 => "x86_64-apple-darwin",
            Self::DarwinArm64 => "aarch64-apple-darwin",
            Self::Freestanding(platform) => platform.triple(),
        }
    }
    pub const fn cpu(self) -> &'static str {
        match self {
            Self::WindowsX64V2 | Self::LinuxX64V2 | Self::DarwinX64V2 => "x86-64-v2",
            Self::DarwinArm64 => "armv8-a",
            #[cfg(feature = "native-arm64")]
            Self::LinuxArm64 => "armv8-a",
            Self::Freestanding(_) => "llvm-target-default",
        }
    }
    pub const fn abi_version(self) -> &'static str {
        match self {
            Self::Freestanding(_) => "anvl-experimental-scalar/1",
            _ => "anvl-private-shared-call/1",
        }
    }
    pub const fn runtime_abi_version(self) -> &'static str {
        match self {
            Self::Freestanding(_) => "none",
            _ => "anvl-native-runtime/1",
        }
    }
    pub const fn register_convention(self) -> RegisterConvention {
        match self {
            Self::WindowsX64V2 | Self::LinuxX64V2 | Self::DarwinX64V2 => RegisterConvention::SysV64,
            Self::DarwinArm64 => RegisterConvention::Aapcs64,
            #[cfg(feature = "native-arm64")]
            Self::LinuxArm64 => RegisterConvention::Aapcs64,
            Self::Freestanding(_) => RegisterConvention::PlatformC,
        }
    }
}

/// Per-definition limits plus a program-wide deterministic work allowance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    pub functions: usize,
    pub blocks: usize,
    pub values: usize,
    pub instructions: usize,
    pub work: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            functions: 250_000,
            blocks: 65_536,
            values: 1_000_000,
            instructions: 1_000_000,
            work: 100_000_000,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    Unsupported(&'static str),
    Limit(&'static str),
    Invalid(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WireClass {
    Erased,
    Integer,
    Float32,
    Float64,
    IntegerPair,
    ScalarPair,
    Address,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Extension {
    None,
    Zero,
    Sign,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Signature {
    parameters: Vec<(Repr, ParameterMode, WireValue)>,
    result: Repr,
    result_wire: WireValue,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallTarget {
    effects: u8,
    subject: DigestDescriptor,
    signature: std::sync::Arc<Signature>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct WireValue {
    class: WireClass,
    lanes: [Option<(ScalarType, Extension)>; 2],
}
type Ty = Repr;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Argument {
    value: Reg,
    extension: Extension,
}

/// Scalar primitives have at most two operands and two guards.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Ids {
    values: [u32; 2],
}
impl Default for Ids {
    fn default() -> Self {
        Self {
            values: [u32::MAX; 2],
        }
    }
}
impl Ids {
    fn new(values: impl IntoIterator<Item = u32>) -> Result<Self, Error> {
        let mut ids = Self::default();
        for value in values {
            ids.push(value)?;
        }
        Ok(ids)
    }
    fn one(value: u32) -> Self {
        Self {
            values: [value, u32::MAX],
        }
    }
    fn two(a: u32, b: u32) -> Self {
        Self { values: [a, b] }
    }
    fn push(&mut self, value: u32) -> Result<(), Error> {
        if value == u32::MAX {
            return Err(Error::Invalid("scalar operand bound"));
        }
        let len = self.len();
        *self
            .values
            .get_mut(len)
            .ok_or(Error::Invalid("scalar operand bound"))? = value;
        Ok(())
    }
    fn len(&self) -> usize {
        if self.values[0] == u32::MAX {
            0
        } else if self.values[1] == u32::MAX {
            1
        } else {
            2
        }
    }
}
impl std::ops::Deref for Ids {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        &self.values[..self.len()]
    }
}
impl<'a> IntoIterator for &'a Ids {
    type Item = &'a u32;
    type IntoIter = std::slice::Iter<'a, u32>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Primitive {
    Binary(BinaryOperator),
    Unary(UnaryOperator),
    /// The integer after this one, wrapping at the top.
    Next,
    Convert {
        source: ScalarType,
        target: ScalarType,
        policy: ConversionPolicy,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Predicate {
    InBounds {
        index: Reg,
        length: u64,
    },
    BinaryFits {
        operation: BinaryOperator,
        left: Reg,
        right: Reg,
    },
    Nonzero(Reg),
    DivisionFits {
        left: Reg,
        right: Reg,
    },
    ShiftFits {
        value: Reg,
        count: Reg,
    },
    NegationFits(Reg),
    ConversionFits {
        source: Reg,
        target: ScalarType,
        policy: ConversionPolicy,
    },
    True(Reg),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Check {
    predicate: Predicate,
    site: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Callee {
    Direct(FunctionId),
    Indirect(Reg),
}
#[derive(Clone, Debug, Eq, PartialEq)]
enum Op {
    Stream {
        site: u64,
        op: u32,
        args: Operands,
        result: Reg,
    },
    Point {
        block: u32,
        pos: u32,
    },
    Function {
        result: Reg,
        function: FunctionId,
    },
    FunctionView {
        result: Reg,
        source: Reg,
    },
    Repeat {
        result: Reg,
        seed: Reg,
    },
    Index {
        result: Reg,
        base: Reg,
        index: Reg,
        guard: CheckId,
    },
    ArraySet {
        result: Reg,
        base: Reg,
        index: Reg,
        value: Reg,
        guard: CheckId,
    },
    TextLiteral {
        result: Reg,
        literal: u32,
    },
    TextEqual {
        result: Reg,
        left: Reg,
        right: Reg,
    },
    TextLength {
        result: Reg,
        source: Reg,
        scalars: bool,
    },
    TextScalar {
        result: Reg,
        source: Reg,
        index: Reg,
    },
    TextExtent {
        result: Reg,
        left: Reg,
        right: Option<Reg>,
    },
    /// How many bytes the scalars from `start` up to `end` take. A text without
    /// such a range gives the largest number, which is no extent.
    SliceExtent {
        result: Reg,
        source: Reg,
        start: Reg,
        end: Reg,
    },
    // Receipt encodes ordinal << 1 | success; it is never a source value.
    Request {
        result: Reg,
        operation: anvl_runtime::AllocationOperation,
        extent: Reg,
    },
    Succeeded {
        result: Reg,
        receipt: Reg,
    },
    NewBox {
        result: Reg,
        initial: Reg,
        receipt: Reg,
        guard: Reg,
    },
    NewText {
        result: Reg,
        left: Reg,
        right: Option<Reg>,
        receipt: Reg,
        guard: Reg,
    },
    /// Copy `extent` bytes of `source`, beginning at the scalar `start`.
    NewSlice {
        result: Reg,
        source: Reg,
        start: Reg,
        extent: Reg,
        receipt: Reg,
        guard: Reg,
    },
    Unbox {
        result: Reg,
        boxed: Reg,
    },
    /// Read what a box holds. The box keeps it, so nothing here is dropped.
    Contents {
        result: Reg,
        boxed: Reg,
    },
    Drop {
        value: Reg,
        keep: u32,
    },

    Constant {
        result: Reg,
        bits: [u32; 4],
    },
    Copy {
        result: Reg,
        source: Reg,
    },
    /// Publish a component bundle only after every element has completed.
    /// No partially initialized aggregate is exposed to source operations.
    Compose {
        result: Reg,
        fields: Operands,
    },
    Variant {
        result: Reg,
        ordinal: u32,
        payload: Option<Reg>,
    },
    ReadTag {
        result: Reg,
        base: Reg,
    },
    Payload {
        result: Reg,
        base: Reg,
        ordinal: u32,
        guard: Reg,
    },
    Impossible {
        result: Reg,
    },
    FitsConversion {
        result: Reg,
        source: Reg,
        target: ScalarType,
    },
    CheckedCast {
        result: Reg,
        source: Reg,
        target: ScalarType,
        guard: Reg,
    },
    Project {
        result: Reg,
        base: Reg,
        field: u32,
    },
    Primitive {
        result: Reg,
        primitive: Primitive,
        arguments: Ids,
        guards: Ids,
    },
    CanonicalNaN {
        result: Reg,
        source: Reg,
    },
    Call {
        result: Reg,
        function: Callee,
        arguments: Operands,
        site: u32,
        return_slot: Option<std::num::NonZeroU32>,
    },
    /// An exclusive element of the original parameter storage, after the
    /// matching source bounds check. Never a pointer into an SSA snapshot.
    IndexAddress {
        result: Reg,
        base: Reg,
        index: Reg,
        guard: CheckId,
    },
    LocalAddress {
        result: Reg,
        slot: u32,
        initial: Reg,
    },
    ParameterAddress {
        result: Reg,
        ordinal: u32,
    },
    Load {
        result: Reg,
        address: Reg,
    },
    Store {
        address: Reg,
        value: Reg,
    },
    Release {
        slot: u32,
    },
}

impl Op {
    fn constant(result: Reg, bits: u128) -> Self {
        Self::Constant {
            result,
            bits: [
                bits as u32,
                (bits >> 32) as u32,
                (bits >> 64) as u32,
                (bits >> 96) as u32,
            ],
        }
    }
}
fn constant_bits(words: &[u32; 4]) -> u128 {
    u128::from(words[0])
        | u128::from(words[1]) << 32
        | u128::from(words[2]) << 64
        | u128::from(words[3]) << 96
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Edge {
    target: BlockId,
    arguments: Operands,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum End {
    Unreachable,
    Abort,
    Return(Reg),
    Jump(Edge),
    Branch { condition: Reg, yes: Edge, no: Edge },
    Guard { check: CheckId, yes: Edge, no: Edge },
    Panic { site: u32, text: Option<Reg> },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Block {
    parameters: Operands,
    operations: std::ops::Range<usize>,
    end: End,
}

/// The owner is the enclosing function's SHA-256 subject. None denotes a
/// compiler-owned entry/epilogue operation or an unlabelled SSA instruction.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
struct Origin {
    node: u32,
    provenance: u32,
    present: u32,
}

impl Origin {
    fn new(node: Option<u32>, provenance: Option<u32>) -> Self {
        Self {
            node: node.unwrap_or_default(),
            provenance: provenance.unwrap_or_default(),
            present: u32::from(node.is_some()) | (u32::from(provenance.is_some()) << 1),
        }
    }
    fn instruction(ins: &anvl_ssa::Instruction) -> Self {
        Self::new(
            ins.semantic_subject().map(NodeSubject::structural_ordinal),
            ins.report_provenance(),
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Site {
    origin: u32,
    node: u32,
    payload: Option<PanicPayload>,
    provenance: Option<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Function {
    instance_key: Option<Box<keys::InstanceKey>>,
    effects: u8,
    source_index: u32,
    subject: DigestDescriptor,
    signature: std::sync::Arc<Signature>,
    types: Vec<Option<Ty>>,
    blocks: Vec<Block>,
    operations: Vec<Op>,
    origins: Vec<u32>,
    source_origins: Vec<Origin>,
    checks: Vec<Check>,
    sites: Vec<Site>,
    locals: Vec<Repr>,
    operand_data: Vec<Reg>,
    call_argument_data: Vec<Argument>,
    literals: Vec<Box<str>>,
    drop_masks: Vec<Box<[Box<[anvl_ssa::PatternStep]>]>>,
}

impl Function {
    fn operands(&self, list: Operands) -> Result<&[Reg], Error> {
        let end = list
            .start
            .checked_add(list.count)
            .ok_or(Error::Invalid("operand range"))?;
        self.operand_data
            .get(list.start as usize..end as usize)
            .ok_or(Error::Invalid("operand range"))
    }
    fn call_arguments(&self, list: Operands) -> Result<&[Argument], Error> {
        let end = list
            .start
            .checked_add(list.count)
            .ok_or(Error::Invalid("call argument range"))?;
        self.call_argument_data
            .get(list.start as usize..end as usize)
            .ok_or(Error::Invalid("call argument range"))
    }
}

/// Opaque unverified output. No public IR or deserialization constructor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoweredProgram {
    pub(super) stream: bool,
    target: Target,
    entry: FunctionId,
    functions: Vec<Function>,
    layouts: Vec<Layout>,
}

/// Only the shared verifier can construct this admission witness.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedLoweredProgram {
    program: LoweredProgram,
}

impl VerifiedLoweredProgram {
    pub const fn target(&self) -> Target {
        self.program.target
    }
    pub fn function_count(&self) -> usize {
        self.program.functions.len()
    }
    pub fn instruction_count(&self) -> usize {
        self.program
            .functions
            .iter()
            .flat_map(|f| &f.blocks)
            .map(|b| b.operations.len() + 1)
            .sum()
    }
    pub fn subjects(&self) -> impl Iterator<Item = &DigestDescriptor> {
        self.program.functions.iter().map(|f| &f.subject)
    }
}

struct Fuel(usize);
impl Fuel {
    fn charge(&mut self, work: usize) -> Result<(), Error> {
        self.0 = self.0.checked_sub(work).ok_or(Error::Limit("work"))?;
        Ok(())
    }
}

fn effect_mask(effects: &[anvl_type::Effect]) -> u8 {
    effects.iter().fold(0, |mask, effect| {
        mask | match effect {
            anvl_type::Effect::Alloc => 1,
            anvl_type::Effect::Io => 2,
            anvl_type::Effect::Panic => 4,
        }
    })
}
fn callable_signature(repr: Repr, layouts: &[Layout]) -> Result<&Signature, Error> {
    repr.aggregate_id()
        .and_then(|id| layouts.get(id as usize))
        .and_then(|l| l.callable.as_deref())
        .ok_or(Error::Invalid("callable type"))
}
fn callable_effects(repr: Repr, layouts: &[Layout]) -> Result<u8, Error> {
    let layout = repr
        .aggregate_id()
        .and_then(|id| layouts.get(id as usize))
        .ok_or(Error::Invalid("callable type"))?;
    let anvl_type::CanonicalType::Function { effects, .. } = &layout.source else {
        return Err(Error::Invalid("callable type"));
    };
    Ok(effect_mask(effects))
}
