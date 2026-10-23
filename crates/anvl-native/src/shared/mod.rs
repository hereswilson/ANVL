//! Decision 0054's compiler-private shared native form. No native execution.
//! Constructors stay private; consumers can only execute verified programs.

mod interpret;
mod lower;
mod memory;
mod scalar;
mod source;
#[cfg(test)]
mod tests;
mod verify;

use anvl_runtime::{BinaryOperator, NodeSubject, PanicPayload, ParameterMode, UnaryOperator};
use anvl_semantic::DigestDescriptor;
use anvl_type::ConversionPolicy;

pub use interpret::{ExecutionLimits, InterpretError, interpret};
pub use lower::lower;
pub use memory::MemoryFault;
pub use scalar::ScalarType;
pub use verify::verify;

type Reg = u32;
type BlockId = u32;
type FunctionId = u32;
type CheckId = u32;

/// Closed admitted descriptor: never derives ISA features from the host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    WindowsX64V2,
    LinuxX64V2,
}

impl Target {
    pub const fn triple(self) -> &'static str {
        match self {
            Self::WindowsX64V2 => "x86_64-pc-windows-msvc",
            Self::LinuxX64V2 => "x86_64-unknown-linux-gnu",
        }
    }
    pub const fn cpu(self) -> &'static str {
        "x86-64-v2"
    }
    pub const fn abi_version(self) -> &'static str {
        "anvl-private-shared-call/1"
    }
    pub const fn runtime_abi_version(self) -> &'static str {
        "anvl-native-runtime/1"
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
    parameters: Vec<(ScalarType, ParameterMode)>,
    result: ScalarType,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Ty {
    Scalar(ScalarType),
    Address(ScalarType),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Argument {
    value: Reg,
    extension: Extension,
}

/// Scalar primitives have at most two operands and two guards.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Ids {
    values: [u32; 2],
    len: u8,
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
            values: [value, 0],
            len: 1,
        }
    }
    fn two(a: u32, b: u32) -> Self {
        Self {
            values: [a, b],
            len: 2,
        }
    }
    fn push(&mut self, value: u32) -> Result<(), Error> {
        *self
            .values
            .get_mut(self.len as usize)
            .ok_or(Error::Invalid("scalar operand bound"))? = value;
        self.len += 1;
        Ok(())
    }
}
impl std::ops::Deref for Ids {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        &self.values[..self.len as usize]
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
    Convert {
        source: ScalarType,
        target: ScalarType,
        policy: ConversionPolicy,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Predicate {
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

#[derive(Clone, Debug, Eq, PartialEq)]
enum Op {
    Constant {
        result: Reg,
        bits: u128,
    },
    Copy {
        result: Reg,
        source: Reg,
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
        function: FunctionId,
        arguments: Vec<Argument>,
        site: u32,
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

#[derive(Clone, Debug, Eq, PartialEq)]
struct Edge {
    target: BlockId,
    arguments: Vec<Reg>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum End {
    Return(Reg),
    Jump(Edge),
    Branch { condition: Reg, yes: Edge, no: Edge },
    Guard { check: CheckId, yes: Edge, no: Edge },
    Panic { site: u32 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Block {
    parameters: Vec<Reg>,
    operations: std::ops::Range<usize>,
    end: End,
}

/// The owner is the enclosing function's SHA-256 subject. None denotes a
/// compiler-owned entry/epilogue operation or an unlabelled SSA instruction.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
struct Origin {
    node: Option<u32>,
    provenance: Option<u32>,
}

impl Origin {
    fn instruction(ins: &anvl_ssa::Instruction) -> Self {
        Self {
            node: ins.semantic_subject().map(NodeSubject::structural_ordinal),
            provenance: ins.report_provenance(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Site {
    node: u32,
    payload: Option<PanicPayload>,
    provenance: Option<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Function {
    subject: DigestDescriptor,
    signature: Signature,
    types: Vec<Option<Ty>>,
    blocks: Vec<Block>,
    operations: Vec<Op>,
    origins: Vec<Origin>,
    checks: Vec<Check>,
    sites: Vec<Site>,
    locals: Vec<ScalarType>,
}

/// Opaque unverified output. No public IR or deserialization constructor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoweredProgram {
    target: Target,
    entry: FunctionId,
    functions: Vec<Function>,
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
