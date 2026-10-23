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

#[derive(Clone)]
enum Value {
    Bits(u128),
    Components(Box<[Value]>),
    Variant {
        ordinal: u32,
        payload: Option<Box<Value>>,
    },
    Address(Pointer),
}
struct Frame {
    function: usize,
    block: usize,
    position: usize,
    values: Vec<Option<Value>>,
    inout: Vec<Pointer>,
    locals: Vec<Pointer>,
    destination: Option<(Reg, Option<Pointer>)>,
}
struct Machine<'a> {
    program: &'a LoweredProgram,
    memory: Memory,
    frames: Vec<Frame>,
    limits: ExecutionLimits,
    transitions: u64,
    live_values: usize,
    root_inout: Vec<(Repr, Pointer)>,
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
        .map(|((kind, _, _), a)| encode(&p.layouts, *kind, a))
        .collect::<Result<Vec<_>, _>>()?;
    let mut inout = signature
        .parameters
        .iter()
        .zip(arguments)
        .filter(|((_, mode, _), _)| *mode == ParameterMode::Inout)
        .map(|(_, a)| a.clone())
        .collect::<Vec<_>>();
    let result = (|| {
        let mut inputs = Vec::new();
        for ((kind, mode, _), bits) in signature.parameters.iter().zip(bits) {
            if *mode == ParameterMode::Inout {
                let pointer = machine
                    .memory
                    .allocate(kind.size(&p.layouts), kind.alignment(&p.layouts))?;
                store_value(&mut machine.memory, &p.layouts, pointer, *kind, &bits)?;
                machine.root_inout.push((*kind, pointer));
                inputs.push(Value::Address(pointer));
            } else {
                inputs.push(bits);
            }
        }
        machine.push(p.entry as usize, inputs, None)?;
        machine.execute()
    })();
    for (i, (kind, pointer)) in machine.root_inout.iter().copied().enumerate() {
        let value = load_value(&machine.memory, &p.layouts, pointer, kind)?;
        inout[i] = decode(&p.layouts, kind, &value)?;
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

fn encode(layouts: &[Layout], repr: Repr, input: &RuntimeValue) -> Result<Value, InterpretError> {
    if let Shape::Aggregate(id) = repr.shape()
        && let Some(schema) = &layouts[id as usize].enum_schema
    {
        let RuntimeValue::Variant {
            definition,
            variant_ordinal,
            payload,
        } = input
        else {
            return Err(InterpretError::Input);
        };
        if layouts[id as usize].definition.as_ref() != Some(definition) {
            return Err(InterpretError::Input);
        }
        let variant = schema
            .variants
            .get(*variant_ordinal as usize)
            .ok_or(InterpretError::Input)?;
        let payload = match (variant.payload, payload.as_deref()) {
            (None, None) => None,
            (Some(ty), Some(v)) => Some(Box::new(encode(layouts, ty, v)?)),
            _ => return Err(InterpretError::Input),
        };
        return Ok(Value::Variant {
            ordinal: *variant_ordinal,
            payload,
        });
    }
    match repr.shape() {
        Shape::Scalar(k) => k
            .encode(input)
            .map(Value::Bits)
            .ok_or(InterpretError::Input),
        Shape::Aggregate(id) => {
            let layout = &layouts[id as usize];
            let values = match input {
                RuntimeValue::Tuple(fields) if layout.definition.is_none() => fields,
                RuntimeValue::Record { definition, fields }
                    if layout.definition.as_ref() == Some(definition) =>
                {
                    fields
                }
                _ => return Err(InterpretError::Input),
            };
            if values.len() != layout.fields.len() {
                return Err(InterpretError::Input);
            }
            values
                .iter()
                .zip(&layout.fields)
                .map(|(v, f)| encode(layouts, f.repr, v))
                .collect::<Result<_, _>>()
                .map(Value::Components)
        }
    }
}
fn decode(layouts: &[Layout], repr: Repr, value: &Value) -> Result<RuntimeValue, InterpretError> {
    if let Shape::Aggregate(id) = repr.shape()
        && let Some(schema) = &layouts[id as usize].enum_schema
    {
        let Value::Variant { ordinal, payload } = value else {
            return Err(InterpretError::Invalid("enum value"));
        };
        let variant = schema
            .variants
            .get(*ordinal as usize)
            .ok_or(InterpretError::Invalid("enum tag"))?;
        let payload = match (variant.payload, payload.as_deref()) {
            (None, None) => None,
            (Some(ty), Some(v)) => Some(Box::new(decode(layouts, ty, v)?)),
            _ => return Err(InterpretError::Invalid("enum payload")),
        };
        return Ok(RuntimeValue::Variant {
            definition: layouts[id as usize]
                .definition
                .clone()
                .ok_or(InterpretError::Invalid("enum subject"))?,
            variant_ordinal: *ordinal,
            payload,
        });
    }
    match (repr.shape(), value) {
        (Shape::Scalar(k), Value::Bits(bits)) => k
            .decode(*bits)
            .ok_or(InterpretError::Invalid("scalar bits")),
        (Shape::Aggregate(id), Value::Components(values)) => {
            let layout = &layouts[id as usize];
            if values.len() != layout.fields.len() {
                return Err(InterpretError::Invalid("component count"));
            }
            let fields = values
                .iter()
                .zip(&layout.fields)
                .map(|(v, f)| decode(layouts, f.repr, v))
                .collect::<Result<_, _>>()?;
            Ok(if let Some(definition) = &layout.definition {
                RuntimeValue::Record {
                    definition: definition.clone(),
                    fields,
                }
            } else {
                RuntimeValue::Tuple(fields)
            })
        }
        _ => Err(InterpretError::Invalid("value representation")),
    }
}
fn validate(layouts: &[Layout], repr: Repr, value: &Value) -> Result<(), InterpretError> {
    if let Shape::Aggregate(id) = repr.shape()
        && let Some(schema) = &layouts[id as usize].enum_schema
    {
        let Value::Variant { ordinal, payload } = value else {
            return Err(InterpretError::Invalid("enum value"));
        };
        let variant = schema
            .variants
            .get(*ordinal as usize)
            .ok_or(InterpretError::Invalid("enum tag"))?;
        return match (variant.payload, payload.as_deref()) {
            (None, None) => Ok(()),
            (Some(ty), Some(v)) => validate(layouts, ty, v),
            _ => Err(InterpretError::Invalid("enum payload")),
        };
    }
    match (repr.shape(), value) {
        (Shape::Scalar(k), Value::Bits(bits)) if k.valid(*bits) => Ok(()),
        (Shape::Aggregate(id), Value::Components(values)) => {
            let fields = &layouts[id as usize].fields;
            if fields.len() != values.len() {
                return Err(InterpretError::Invalid("component count"));
            }
            for (v, f) in values.iter().zip(fields) {
                validate(layouts, f.repr, v)?;
            }
            Ok(())
        }
        _ => Err(InterpretError::Invalid("value representation")),
    }
}
fn field_pointer(pointer: Pointer, offset: usize) -> Result<Pointer, InterpretError> {
    Ok(Pointer {
        object: pointer.object,
        offset: pointer
            .offset
            .checked_add(offset)
            .ok_or(InterpretError::Memory(MemoryFault::Bounds))?,
    })
}
fn load_value(
    memory: &Memory,
    layouts: &[Layout],
    pointer: Pointer,
    repr: Repr,
) -> Result<Value, InterpretError> {
    match repr.shape() {
        Shape::Scalar(k) => load(memory, pointer, k).map(Value::Bits),
        Shape::Aggregate(id) => {
            let layout = &layouts[id as usize];
            memory.read(pointer, 0, layout.alignment)?;
            if let Some(schema) = &layout.enum_schema {
                let ordinal = u32::try_from(load(memory, pointer, ScalarType::Unsigned(32))?)
                    .map_err(|_| InterpretError::Invalid("enum tag"))?;
                let variant = schema
                    .variants
                    .get(ordinal as usize)
                    .ok_or(InterpretError::Invalid("enum tag"))?;
                let payload = variant
                    .payload
                    .map(|ty| {
                        load_value(
                            memory,
                            layouts,
                            field_pointer(pointer, schema.payload_offset)?,
                            ty,
                        )
                        .map(Box::new)
                    })
                    .transpose()?;
                return Ok(Value::Variant { ordinal, payload });
            }
            layout
                .fields
                .iter()
                .map(|f| load_value(memory, layouts, field_pointer(pointer, f.offset)?, f.repr))
                .collect::<Result<_, _>>()
                .map(Value::Components)
        }
    }
}
fn store_value(
    memory: &mut Memory,
    layouts: &[Layout],
    pointer: Pointer,
    repr: Repr,
    value: &Value,
) -> Result<(), InterpretError> {
    if let Shape::Aggregate(id) = repr.shape()
        && let Some(schema) = &layouts[id as usize].enum_schema
    {
        validate(layouts, repr, value)?;
        let Value::Variant { ordinal, payload } = value else {
            unreachable!()
        };
        memory.write(pointer, &ordinal.to_le_bytes(), 4)?;
        if let (Some(ty), Some(payload)) = (
            schema.variants[*ordinal as usize].payload,
            payload.as_deref(),
        ) {
            store_value(
                memory,
                layouts,
                field_pointer(pointer, schema.payload_offset)?,
                ty,
                payload,
            )?;
        }
        return Ok(());
    }
    match (repr.shape(), value) {
        (Shape::Scalar(k), Value::Bits(bits)) if k.valid(*bits) => memory
            .write(pointer, &bits.to_le_bytes()[..k.bytes()], k.bytes().max(1))
            .map_err(Into::into),
        (Shape::Aggregate(id), Value::Components(values)) => {
            let layout = &layouts[id as usize];
            memory.read(pointer, 0, layout.alignment)?;
            if values.len() != layout.fields.len() {
                return Err(InterpretError::Invalid("component count"));
            }
            for (v, f) in values.iter().zip(&layout.fields) {
                store_value(
                    memory,
                    layouts,
                    field_pointer(pointer, f.offset)?,
                    f.repr,
                    v,
                )?;
            }
            Ok(())
        }
        _ => Err(InterpretError::Invalid("stored representation")),
    }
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
        destination: Option<(Reg, Option<Pointer>)>,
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
        for ((reg, (kind, mode, _)), argument) in f
            .operands(f.blocks[0].parameters)
            .map_err(|_| InterpretError::Invalid("entry parameters"))?
            .iter()
            .zip(&f.signature.parameters)
            .zip(arguments)
        {
            let value = if let Value::Address(pointer) = argument {
                if *mode == ParameterMode::Inout {
                    inout.push(pointer);
                }
                load_value(&self.memory, &self.program.layouts, pointer, *kind)?
            } else {
                argument
            };
            validate(&self.program.layouts, *kind, &value)?;
            values[*reg as usize] = Some(value);
        }
        for kind in &f.locals {
            locals.push(self.memory.allocate(
                kind.size(&self.program.layouts),
                kind.alignment(&self.program.layouts),
            )?);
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
            .cloned()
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
        let ty = self.program.functions[frame.function]
            .types
            .get(r as usize)
            .copied()
            .flatten()
            .ok_or(InterpretError::Invalid("register type"))?;
        ty.scalar_kind()
            .or_else(|| ty.pointee().and_then(Repr::scalar_kind))
            .ok_or(InterpretError::Invalid("scalar type"))
    }
    fn repr(&self, r: Reg) -> Result<Repr, InterpretError> {
        let frame = self.frames.last().ok_or(InterpretError::Invalid("frame"))?;
        self.program.functions[frame.function]
            .types
            .get(r as usize)
            .copied()
            .flatten()
            .and_then(Ty::value)
            .ok_or(InterpretError::Invalid("value representation"))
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
        let function = &self.program.functions[self
            .frames
            .last()
            .ok_or(InterpretError::Invalid("frame"))?
            .function];
        let arguments = function
            .operands(edge.arguments)
            .map_err(|_| InterpretError::Invalid("edge operands"))?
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
        for (r, v) in self.program.functions[frame.function]
            .operands(block.parameters)
            .map_err(|_| InterpretError::Invalid("block parameters"))?
            .iter()
            .zip(arguments)
        {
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
                    Op::Constant { result, bits } => {
                        self.set(*result, Value::Bits(constant_bits(bits)))?
                    }
                    Op::Copy { result, source } => self.set(*result, self.value(*source)?)?,
                    Op::Variant {
                        result,
                        ordinal,
                        payload,
                    } => {
                        let value = Value::Variant {
                            ordinal: *ordinal,
                            payload: payload.map(|r| self.value(r).map(Box::new)).transpose()?,
                        };
                        let ty = function.types[*result as usize]
                            .ok_or(InterpretError::Invalid("variant type"))?;
                        validate(&self.program.layouts, ty, &value)?;
                        self.set(*result, value)?;
                    }
                    Op::ReadTag { result, base } => {
                        let Value::Variant { ordinal, .. } = self.value(*base)? else {
                            return Err(InterpretError::Invalid("tag base"));
                        };
                        self.set(*result, Value::Bits(u128::from(ordinal)))?;
                    }
                    Op::Payload {
                        result,
                        base,
                        ordinal,
                        ..
                    } => {
                        let Value::Variant {
                            ordinal: actual,
                            payload: Some(payload),
                        } = self.value(*base)?
                        else {
                            return Err(InterpretError::Invalid("payload base"));
                        };
                        if actual != *ordinal {
                            return Err(InterpretError::Invalid("inactive payload"));
                        }
                        self.set(*result, *payload)?;
                    }
                    Op::FitsConversion {
                        result,
                        source,
                        target,
                    } => {
                        let fits =
                            scalar::checked(self.kind(*source)?, *target, self.bits(*source)?)
                                .is_some();
                        self.set(*result, Value::Bits(u128::from(fits)))?;
                    }
                    Op::CheckedCast {
                        result,
                        source,
                        target,
                        ..
                    } => {
                        let bits =
                            scalar::checked(self.kind(*source)?, *target, self.bits(*source)?)
                                .ok_or(InterpretError::Invalid("unchecked conversion domain"))?;
                        self.set(*result, Value::Bits(bits))?;
                    }
                    Op::Impossible { .. } => {
                        return Err(InterpretError::Invalid("unreachable source match"));
                    }
                    Op::Compose { result, fields } => {
                        let values = function
                            .operands(*fields)
                            .map_err(|_| InterpretError::Invalid("bundle operands"))?
                            .iter()
                            .map(|r| self.value(*r))
                            .collect::<Result<_, _>>()?;
                        self.set(*result, Value::Components(values))?;
                    }
                    Op::Project {
                        result,
                        base,
                        field,
                    } => {
                        let Value::Components(fields) = self.value(*base)? else {
                            return Err(InterpretError::Invalid("component bundle"));
                        };
                        self.set(
                            *result,
                            fields
                                .get(*field as usize)
                                .cloned()
                                .ok_or(InterpretError::Invalid("component index"))?,
                        )?;
                    }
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
                        return_slot,
                        ..
                    } => {
                        let arguments = self.program.functions
                            [self.frames.last().unwrap().function]
                            .call_arguments(*arguments)
                            .map_err(|_| InterpretError::Invalid("call arguments"))?;
                        let mut inputs = Vec::with_capacity(arguments.len());
                        for a in arguments {
                            let value = self.value(a.value)?;
                            inputs.push(match value {
                                Value::Address(p) => Value::Address(p),
                                Value::Components(fields) => Value::Components(fields),
                                Value::Variant { ordinal, payload } => {
                                    Value::Variant { ordinal, payload }
                                }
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
                        let return_storage = return_slot.map(|slot| {
                            self.frames.last().unwrap().locals[(slot.get() - 1) as usize]
                        });
                        self.push(*function as usize, inputs, Some((*result, return_storage)))?;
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
                        let repr = self.repr(*initial)?;
                        let value = self.value(*initial)?;
                        store_value(
                            &mut self.memory,
                            &self.program.layouts,
                            pointer,
                            repr,
                            &value,
                        )?;
                        self.set(*result, Value::Address(pointer))?;
                    }
                    Op::Load { result, address } => {
                        let value = load_value(
                            &self.memory,
                            &self.program.layouts,
                            self.pointer(*address)?,
                            self.repr(*result)?,
                        )?;
                        self.set(*result, value)?;
                    }
                    Op::Store { address, value } => {
                        let p = self.pointer(*address)?;
                        let repr = self.repr(*value)?;
                        let value = self.value(*value)?;
                        store_value(&mut self.memory, &self.program.layouts, p, repr, &value)?;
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
                End::Unreachable => {
                    return Err(InterpretError::Invalid("unreachable guard failure"));
                }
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
                    let value = self.value(*r)?;
                    let frame = self.frames.pop().unwrap();
                    self.live_values -= frame.values.len();
                    if let Some((destination, storage)) = frame.destination {
                        let value = if let Some(pointer) = storage {
                            store_value(
                                &mut self.memory,
                                &self.program.layouts,
                                pointer,
                                kind,
                                &value,
                            )?;
                            load_value(&self.memory, &self.program.layouts, pointer, kind)?
                        } else {
                            value
                        };
                        self.set(destination, value)?;
                    } else {
                        return Ok(Outcome::Return(decode(
                            &self.program.layouts,
                            kind,
                            &value,
                        )?));
                    }
                }
            }
        }
    }
}
