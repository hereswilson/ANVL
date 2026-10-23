use super::memory::{Memory, Pointer};
use super::*;
use anvl_runtime::{EvaluationLimit, Outcome, PanicInfo, RuntimeValue, SemanticObservation};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExecutionLimits {
    pub transitions: u64,
    pub frames: usize,
    pub values: usize,
    pub storage_objects: usize,
    pub storage_bytes: usize,
}
impl Default for ExecutionLimits {
    fn default() -> Self {
        Self {
            transitions: 1_000_000_000,
            frames: 16_384,
            values: 1_000_000,
            storage_objects: 1_000_000,
            storage_bytes: 64 * 1024 * 1024,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InterpretError {
    Input,
    Invalid(&'static str),
    Memory(MemoryFault),
    Limit(EvaluationLimit),
}
impl From<MemoryFault> for InterpretError {
    fn from(e: MemoryFault) -> Self {
        match e {
            MemoryFault::ObjectLimit => Self::Limit(EvaluationLimit::HeapObjects),
            MemoryFault::ByteLimit => Self::Limit(EvaluationLimit::ValueBytes),
            _ => Self::Memory(e),
        }
    }
}

#[derive(Clone, Copy)]
enum Value {
    Bits(u128),
    Address(Pointer),
}
struct Frame {
    function: usize,
    block: usize,
    position: usize,
    values: Vec<Option<Value>>,
    inout: Vec<Pointer>,
    locals: Vec<Pointer>,
    destination: Option<Reg>,
}
struct Machine<'a> {
    program: &'a LoweredProgram,
    memory: Memory,
    frames: Vec<Frame>,
    limits: ExecutionLimits,
    transitions: u64,
    live_values: usize,
    root_inout: Vec<(ScalarType, Pointer)>,
}

/// Execute only the independently verified form, never SSA/reference operations.
/// Inout entries here are virtual storage for differential tests, not native admission.
pub fn interpret(
    program: &VerifiedLoweredProgram,
    arguments: &[RuntimeValue],
    limits: ExecutionLimits,
) -> Result<SemanticObservation, InterpretError> {
    let p = &program.program;
    let mut machine = Machine {
        program: p,
        memory: Memory::new(limits.storage_objects, limits.storage_bytes),
        frames: Vec::new(),
        limits,
        transitions: 0,
        live_values: 0,
        root_inout: Vec::new(),
    };
    let signature = &p.functions[p.entry as usize].signature;
    if arguments.len() != signature.parameters.len() {
        return Err(InterpretError::Input);
    }
    let bits = signature
        .parameters
        .iter()
        .zip(arguments)
        .map(|((kind, _), a)| kind.encode(a).ok_or(InterpretError::Input))
        .collect::<Result<Vec<_>, _>>()?;
    let mut inout = signature
        .parameters
        .iter()
        .zip(arguments)
        .filter(|((_, mode), _)| *mode == ParameterMode::Inout)
        .map(|(_, a)| a.clone())
        .collect::<Vec<_>>();
    let result = (|| {
        let mut inputs = Vec::new();
        for ((kind, mode), bits) in signature.parameters.iter().zip(bits) {
            if *mode == ParameterMode::Inout {
                let pointer = machine.memory.allocate(kind.bytes(), kind.bytes().max(1))?;
                machine.memory.write(
                    pointer,
                    &bits.to_le_bytes()[..kind.bytes()],
                    kind.bytes().max(1),
                )?;
                machine.root_inout.push((*kind, pointer));
                inputs.push(Value::Address(pointer));
            } else {
                inputs.push(Value::Bits(bits));
            }
        }
        machine.push(p.entry as usize, inputs, None)?;
        machine.execute()
    })();
    for (i, (kind, pointer)) in machine.root_inout.iter().copied().enumerate() {
        let bits = load(&machine.memory, pointer, kind)?;
        inout[i] = kind
            .decode(bits)
            .ok_or(InterpretError::Invalid("inout bits"))?;
    }
    match result {
        Ok(outcome) => {
            if matches!(outcome, Outcome::Return(_)) {
                for (_, pointer) in &machine.root_inout {
                    machine.memory.free(*pointer)?;
                }
                machine.memory.normal_exit()?;
            }
            Ok(SemanticObservation::new(
                true,
                Some(outcome),
                None,
                None,
                [],
                [],
                inout,
            ))
        }
        Err(InterpretError::Limit(limit)) => Ok(SemanticObservation::new(
            false,
            None,
            Some(limit),
            None,
            [],
            [],
            inout,
        )),
        Err(e) => Err(e),
    }
}

fn load(memory: &Memory, pointer: Pointer, kind: ScalarType) -> Result<u128, InterpretError> {
    let bytes = memory.read(pointer, kind.bytes(), kind.bytes().max(1))?;
    let mut word = [0u8; 16];
    word[..bytes.len()].copy_from_slice(bytes);
    let bits = u128::from_le_bytes(word);
    if !kind.valid(bits) {
        return Err(InterpretError::Invalid("stored scalar bits"));
    }
    Ok(bits)
}

impl Machine<'_> {
    fn step(&mut self) -> Result<(), InterpretError> {
        if self.transitions >= self.limits.transitions {
            return Err(InterpretError::Limit(EvaluationLimit::Transitions));
        }
        self.transitions += 1;
        Ok(())
    }
    fn push(
        &mut self,
        function: usize,
        arguments: Vec<Value>,
        destination: Option<Reg>,
    ) -> Result<(), InterpretError> {
        if self.frames.len() >= self.limits.frames {
            return Err(InterpretError::Limit(EvaluationLimit::Frames));
        }
        let f = self
            .program
            .functions
            .get(function)
            .ok_or(InterpretError::Invalid("function"))?;
        let live = self
            .live_values
            .checked_add(f.types.len())
            .ok_or(InterpretError::Limit(EvaluationLimit::CounterOverflow))?;
        if live > self.limits.values {
            return Err(InterpretError::Limit(EvaluationLimit::Locals));
        }
        let mut values = vec![None; f.types.len()];
        let mut inout = Vec::new();
        let mut locals = Vec::new();
        if arguments.len() != f.signature.parameters.len() {
            return Err(InterpretError::Invalid("call arity"));
        }
        for ((reg, (kind, mode)), argument) in f.blocks[0]
            .parameters
            .iter()
            .zip(&f.signature.parameters)
            .zip(arguments)
        {
            let bits = if *mode == ParameterMode::Inout {
                let Value::Address(pointer) = argument else {
                    return Err(InterpretError::Invalid("inout reference"));
                };
                inout.push(pointer);
                load(&self.memory, pointer, *kind)?
            } else {
                let Value::Bits(bits) = argument else {
                    return Err(InterpretError::Invalid("scalar argument"));
                };
                bits
            };
            if !kind.valid(bits) {
                return Err(InterpretError::Invalid("call argument bits"));
            }
            values[*reg as usize] = Some(Value::Bits(bits));
        }
        for kind in &f.locals {
            locals.push(self.memory.allocate(kind.bytes(), kind.bytes().max(1))?);
        }
        self.live_values = live;
        self.frames.push(Frame {
            function,
            block: 0,
            position: 0,
            values,
            inout,
            locals,
            destination,
        });
        Ok(())
    }
    fn value(&self, r: Reg) -> Result<Value, InterpretError> {
        self.frames
            .last()
            .and_then(|f| f.values.get(r as usize))
            .copied()
            .flatten()
            .ok_or(InterpretError::Invalid("uninitialized register"))
    }
    fn bits(&self, r: Reg) -> Result<u128, InterpretError> {
        match self.value(r)? {
            Value::Bits(v) => Ok(v),
            _ => Err(InterpretError::Invalid("scalar register")),
        }
    }
    fn pointer(&self, r: Reg) -> Result<Pointer, InterpretError> {
        match self.value(r)? {
            Value::Address(p) => Ok(p),
            _ => Err(InterpretError::Invalid("address register")),
        }
    }
    fn kind(&self, r: Reg) -> Result<ScalarType, InterpretError> {
        let frame = self.frames.last().ok_or(InterpretError::Invalid("frame"))?;
        match self.program.functions[frame.function]
            .types
            .get(r as usize)
            .copied()
            .flatten()
        {
            Some(Ty::Scalar(k) | Ty::Address(k)) => Ok(k),
            _ => Err(InterpretError::Invalid("register type")),
        }
    }
    fn set(&mut self, r: Reg, v: Value) -> Result<(), InterpretError> {
        *self
            .frames
            .last_mut()
            .and_then(|f| f.values.get_mut(r as usize))
            .ok_or(InterpretError::Invalid("register"))? = Some(v);
        Ok(())
    }
    fn jump(&mut self, edge: &Edge) -> Result<(), InterpretError> {
        let arguments = edge
            .arguments
            .iter()
            .map(|r| self.value(*r))
            .collect::<Result<Vec<_>, _>>()?;
        let frame = self
            .frames
            .last_mut()
            .ok_or(InterpretError::Invalid("frame"))?;
        let block = self.program.functions[frame.function]
            .blocks
            .get(edge.target as usize)
            .ok_or(InterpretError::Invalid("block"))?;
        if arguments.len() != block.parameters.len() {
            return Err(InterpretError::Invalid("edge arity"));
        }
        for (r, v) in block.parameters.iter().zip(arguments) {
            frame.values[*r as usize] = Some(v);
        }
        frame.block = edge.target as usize;
        frame.position = 0;
        Ok(())
    }
    fn predicate(&self, p: &Predicate) -> Result<bool, InterpretError> {
        Ok(match p {
            Predicate::True(r) => self.bits(*r)? == 1,
            Predicate::Nonzero(r) => self.bits(*r)? != 0,
            Predicate::BinaryFits {
                operation,
                left,
                right,
            } => scalar::binary_fits(
                *operation,
                self.kind(*left)?,
                self.bits(*left)?,
                self.bits(*right)?,
            ),
            Predicate::DivisionFits { left, right } => {
                scalar::division_fits(self.kind(*left)?, self.bits(*left)?, self.bits(*right)?)
            }
            Predicate::ShiftFits { value, count } => {
                self.bits(*count)? < u128::from(self.kind(*value)?.bits())
            }
            Predicate::NegationFits(r) => scalar::negation_fits(self.kind(*r)?, self.bits(*r)?),
            Predicate::ConversionFits {
                source,
                target,
                policy,
            } => scalar::convert(self.kind(*source)?, *target, *policy, self.bits(*source)?)
                .is_some(),
        })
    }
    fn execute(&mut self) -> Result<Outcome, InterpretError> {
        loop {
            self.step()?;
            let frame = self
                .frames
                .last()
                .ok_or(InterpretError::Invalid("empty stack"))?;
            let function = &self.program.functions[frame.function];
            let block = &function.blocks[frame.block];
            if let Some(op) = function.operations[block.operations.clone()].get(frame.position) {
                self.frames.last_mut().unwrap().position += 1;
                match op {
                    Op::Constant { result, bits } => self.set(*result, Value::Bits(*bits))?,
                    Op::Copy { result, source } => self.set(*result, self.value(*source)?)?,
                    Op::CanonicalNaN { result, source } => self.set(
                        *result,
                        Value::Bits(scalar::canonical_nan(
                            self.kind(*source)?,
                            self.bits(*source)?,
                        )),
                    )?,
                    Op::Primitive {
                        result,
                        primitive,
                        arguments,
                        ..
                    } => {
                        let kinds = arguments
                            .iter()
                            .map(|r| self.kind(*r))
                            .collect::<Result<Vec<_>, _>>()?;
                        let args = arguments
                            .iter()
                            .map(|r| self.bits(*r))
                            .collect::<Result<Vec<_>, _>>()?;
                        let bits = scalar::evaluate(primitive, &kinds, &args)
                            .ok_or(InterpretError::Invalid("primitive domain"))?;
                        self.set(*result, Value::Bits(bits))?;
                    }
                    Op::Call {
                        result,
                        function,
                        arguments,
                        ..
                    } => {
                        let mut inputs = Vec::with_capacity(arguments.len());
                        for a in arguments {
                            let value = self.value(a.value)?;
                            inputs.push(match value {
                                Value::Address(p) => Value::Address(p),
                                Value::Bits(bits) => {
                                    let kind = self.kind(a.value)?;
                                    // Materialize the fixed wire lanes, then decode the callee's
                                    // exact-width value. 128-bit values use low/high u64 lanes.
                                    let lanes = if a.extension == Extension::Sign {
                                        [kind.signed_value(bits) as u64, 0]
                                    } else {
                                        [bits as u64, (bits >> 64) as u64]
                                    };
                                    let bits = (u128::from(lanes[0])
                                        | (u128::from(lanes[1]) << 64))
                                        & kind.mask();
                                    Value::Bits(bits)
                                }
                            });
                        }
                        self.push(*function as usize, inputs, Some(*result))?;
                    }
                    Op::ParameterAddress { result, ordinal } => {
                        let pointer = *self
                            .frames
                            .last()
                            .unwrap()
                            .inout
                            .get(*ordinal as usize)
                            .ok_or(InterpretError::Invalid("parameter address"))?;
                        self.set(*result, Value::Address(pointer))?;
                    }
                    Op::LocalAddress {
                        result,
                        slot,
                        initial,
                    } => {
                        let pointer = *self
                            .frames
                            .last()
                            .unwrap()
                            .locals
                            .get(*slot as usize)
                            .ok_or(InterpretError::Invalid("local address"))?;
                        let kind = self.kind(*initial)?;
                        let bits = self.bits(*initial)?;
                        self.memory.write(
                            pointer,
                            &bits.to_le_bytes()[..kind.bytes()],
                            kind.bytes().max(1),
                        )?;
                        self.set(*result, Value::Address(pointer))?;
                    }
                    Op::Load { result, address } => {
                        let bits =
                            load(&self.memory, self.pointer(*address)?, self.kind(*result)?)?;
                        self.set(*result, Value::Bits(bits))?;
                    }
                    Op::Store { address, value } => {
                        let p = self.pointer(*address)?;
                        let kind = self.kind(*value)?;
                        let bits = self.bits(*value)?;
                        self.memory.write(
                            p,
                            &bits.to_le_bytes()[..kind.bytes()],
                            kind.bytes().max(1),
                        )?;
                    }
                    Op::Release { slot } => {
                        let pointer = *self
                            .frames
                            .last()
                            .unwrap()
                            .locals
                            .get(*slot as usize)
                            .ok_or(InterpretError::Invalid("release slot"))?;
                        self.memory.free(pointer)?;
                    }
                }
                continue;
            }
            match &block.end {
                End::Jump(e) => self.jump(e)?,
                End::Branch { condition, yes, no } => {
                    self.jump(if self.bits(*condition)? == 1 { yes } else { no })?
                }
                End::Guard { check, yes, no } => self.jump(
                    if self.predicate(&function.checks[*check as usize].predicate)? {
                        yes
                    } else {
                        no
                    },
                )?,
                End::Panic { site } => {
                    let site = &function.sites[*site as usize];
                    return Ok(Outcome::Panic(PanicInfo::new(
                        function.subject.clone(),
                        anvl_runtime::NodeSubject::new(function.subject.clone(), site.node),
                        site.payload
                            .clone()
                            .ok_or(InterpretError::Invalid("panic payload"))?,
                    )));
                }
                End::Return(r) => {
                    let kind = function.signature.result;
                    let bits = self.bits(*r)?;
                    let frame = self.frames.pop().unwrap();
                    self.live_values -= frame.values.len();
                    if let Some(destination) = frame.destination {
                        self.set(destination, Value::Bits(bits))?;
                    } else {
                        return Ok(Outcome::Return(
                            kind.decode(bits)
                                .ok_or(InterpretError::Invalid("return bits"))?,
                        ));
                    }
                }
            }
        }
    }
}
