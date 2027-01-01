use super::memory::{Memory, Pointer};
use super::*;
use anvl_runtime::{
    AllocationResponse, EvaluationLimit, InvalidInput, MachineInput, MachineLimits, Outcome,
    PanicInfo, ResourceAbort, RuntimeValue, SemanticObservation, TextSnapshot,
};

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
    InvalidInput(InvalidInput),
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
    Function(FunctionId),
    // Immutable buffers make reads cheap; updates copy before writing.
    Components(std::sync::Arc<[Value]>),
    Variant {
        ordinal: u32,
        payload: Option<Box<Value>>,
    },
    Text {
        pointer: Pointer,
        len: usize,
        heap: bool,
    },
    Box {
        pointer: Pointer,
        ordinal: u64,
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
    read_inputs: Vec<(Repr, Value)>,
    returned: Option<(Repr, Value)>,
    allocator: replay::Allocator,
    literal_pointers: Vec<Vec<Option<Pointer>>>,
}

/// Execute only the independently verified form, never SSA/reference operations.
/// Inout entries here are virtual storage for differential tests, not native admission.
pub fn interpret(
    program: &VerifiedLoweredProgram,
    arguments: &[RuntimeValue],
    limits: ExecutionLimits,
) -> Result<SemanticObservation, InterpretError> {
    let input = MachineInput::new(arguments.iter().cloned(), [], [], MachineLimits::generous())
        .map_err(|_| InterpretError::Input)?
        .with_sufficient_resources();
    interpret_with_input(program, &input, limits)
}

pub fn interpret_with_input(
    program: &VerifiedLoweredProgram,
    input: &MachineInput,
    limits: ExecutionLimits,
) -> Result<SemanticObservation, InterpretError> {
    if program.program.stream {
        return Err(InterpretError::Invalid("private stream route"));
    }
    let arguments = input.arguments();
    let p = &program.program;
    let mut machine = Machine {
        program: p,
        memory: Memory::new(limits.storage_objects, limits.storage_bytes),
        frames: Vec::new(),
        limits,
        transitions: 0,
        live_values: 0,
        root_inout: Vec::new(),
        read_inputs: Vec::new(),
        returned: None,
        allocator: replay::Allocator::new(input),
        literal_pointers: p
            .functions
            .iter()
            .map(|f| vec![None; f.literals.len()])
            .collect(),
    };
    let signature = &p.functions[p.entry as usize].signature;
    if arguments.len() != signature.parameters.len() {
        return Err(InterpretError::Input);
    }
    let bits = signature
        .parameters
        .iter()
        .zip(arguments)
        .map(|((kind, _, _), a)| encode(p, *kind, a, &mut machine.memory))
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
                if *mode == ParameterMode::Read && kind.needs_drop(&p.layouts) {
                    machine.read_inputs.push((*kind, bits.clone()));
                }
                inputs.push(bits);
            }
        }
        machine.push(p.entry as usize, inputs, None)?;
        machine.execute()
    })();
    for (i, (kind, pointer)) in machine.root_inout.iter().copied().enumerate() {
        let value = load_value(&machine.memory, &p.layouts, pointer, kind)?;
        inout[i] = decode(p, kind, &value, &machine.memory)?;
    }
    let result = result.and_then(|outcome| {
        machine.allocator.finish().map_err(replay_error)?;
        if !input.host().is_empty() {
            return Err(InterpretError::InvalidInput(
                InvalidInput::ExtraHostResponse,
            ));
        }
        Ok(outcome)
    });
    match result {
        Ok(outcome) => {
            if matches!(outcome, Outcome::Return(_)) {
                if let Some((ty, value)) = machine.returned.take() {
                    machine.drop_value(ty, value, &[])?;
                }
                for (ty, pointer) in machine.root_inout.clone() {
                    let value = load_value(&machine.memory, &p.layouts, pointer, ty)?;
                    machine.drop_value(ty, value, &[])?;
                    machine.memory.free(pointer)?;
                }
                for (ty, value) in std::mem::take(&mut machine.read_inputs) {
                    machine.drop_value(ty, value, &[])?;
                }
                machine.memory.normal_exit()?;
            }
            Ok(SemanticObservation::new(
                true,
                Some(outcome),
                None,
                None,
                [],
                machine.allocator.events,
                inout,
            ))
        }
        Err(InterpretError::Limit(limit)) => Ok(SemanticObservation::new(
            false,
            None,
            Some(limit),
            None,
            [],
            machine.allocator.events,
            inout,
        )),
        Err(InterpretError::InvalidInput(invalid)) => Ok(SemanticObservation::new(
            false,
            None,
            None,
            Some(invalid),
            [],
            machine.allocator.events,
            inout,
        )),
        Err(e) => Err(e),
    }
}
fn replay_error(error: replay::ReplayError) -> InterpretError {
    match error {
        replay::ReplayError::Invalid(i) => InterpretError::InvalidInput(i),
        replay::ReplayError::Limit(l) => InterpretError::Limit(l),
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

fn encode(
    program: &LoweredProgram,
    repr: Repr,
    input: &RuntimeValue,
    memory: &mut Memory,
) -> Result<Value, InterpretError> {
    let layouts = &program.layouts;
    if let Shape::Aggregate(id) = repr.shape() {
        let layout = &layouts[id as usize];
        if layout.callable.is_some() {
            let RuntimeValue::Function {
                definition,
                signature,
                target,
            } = input
            else {
                return Err(InterpretError::Input);
            };
            if *target != anvl_runtime::TargetPointerWidth::W64
                || signature.as_ref() != &layout.source
            {
                return Err(InterpretError::Input);
            }
            let id = program
                .functions
                .iter()
                .position(|f| &f.subject == definition)
                .ok_or(InterpretError::Input)?;
            function_entry(program, repr, id as u32).map_err(|_| InterpretError::Input)?;
            return Ok(Value::Function(id as u32));
        }
        if layout.is_text {
            let RuntimeValue::Text(text) = input else {
                return Err(InterpretError::Input);
            };
            let pointer = memory.allocate_static(text)?;
            return Ok(Value::Text {
                pointer,
                len: text.len(),
                heap: false,
            });
        }
        if let Some(element) = layout.box_element {
            let RuntimeValue::LogicalBox {
                allocation_ordinal,
                value,
            } = input
            else {
                return Err(InterpretError::Input);
            };
            let value = encode(program, element, value, memory)?;
            let pointer = memory.allocate_box(
                element.size(layouts),
                element.alignment(layouts),
                *allocation_ordinal,
            )?;
            store_value(memory, layouts, pointer, element, &value)?;
            return Ok(Value::Box {
                pointer,
                ordinal: *allocation_ordinal,
            });
        }
    }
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
            (Some(ty), Some(v)) => Some(Box::new(encode(program, ty, v, memory)?)),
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
                RuntimeValue::Array(fields) if layout.array.is_some() => fields,
                RuntimeValue::Tuple(fields)
                    if layout.definition.is_none() && layout.array.is_none() =>
                {
                    fields
                }
                RuntimeValue::Record { definition, fields }
                    if layout.definition.as_ref() == Some(definition) =>
                {
                    fields
                }
                _ => return Err(InterpretError::Input),
            };
            if values.len() != layout.component_count() {
                return Err(InterpretError::Input);
            }
            values
                .iter()
                .zip(layout.components())
                .map(|(v, f)| encode(program, f.repr, v, memory))
                .collect::<Result<_, _>>()
                .map(Value::Components)
        }
    }
}
fn decode(
    program: &LoweredProgram,
    repr: Repr,
    value: &Value,
    memory: &Memory,
) -> Result<RuntimeValue, InterpretError> {
    decode_depth(program, repr, value, memory, 1)
}
fn decode_depth(
    program: &LoweredProgram,
    repr: Repr,
    value: &Value,
    memory: &Memory,
    depth: usize,
) -> Result<RuntimeValue, InterpretError> {
    let layouts = &program.layouts;
    if depth > 256 {
        return Err(InterpretError::Limit(EvaluationLimit::ValueDepth));
    }
    if let Shape::Aggregate(id) = repr.shape() {
        let layout = &layouts[id as usize];
        if layout.callable.is_some() {
            let Value::Function(id) = value else {
                return Err(InterpretError::Invalid("function value"));
            };
            return function_value(program, repr, *id);
        }
        if layout.is_text {
            return Ok(RuntimeValue::Text(
                text_view(memory, value)?.as_str().into(),
            ));
        }
        if let Some(element) = layout.box_element {
            let Value::Box { pointer, ordinal } = value else {
                return Err(InterpretError::Invalid("Box value"));
            };
            if memory.box_ordinal(*pointer)? != *ordinal {
                return Err(InterpretError::Invalid("Box identity"));
            }
            let payload = load_value(memory, layouts, *pointer, element)?;
            return Ok(RuntimeValue::LogicalBox {
                allocation_ordinal: *ordinal,
                value: anvl_runtime::Boxed::new(decode_depth(
                    program,
                    element,
                    &payload,
                    memory,
                    depth + 1,
                )?),
            });
        }
    }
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
            (Some(ty), Some(v)) => Some(Box::new(decode_depth(program, ty, v, memory, depth + 1)?)),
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
            if values.len() != layout.component_count() {
                return Err(InterpretError::Invalid("component count"));
            }
            let fields = values
                .iter()
                .zip(layout.components())
                .map(|(v, f)| decode_depth(program, f.repr, v, memory, depth + 1))
                .collect::<Result<_, _>>()?;
            Ok(if layout.array.is_some() {
                RuntimeValue::Array(fields)
            } else if let Some(definition) = &layout.definition {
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
    if let Shape::Aggregate(id) = repr.shape() {
        let layout = &layouts[id as usize];
        if layout.callable.is_some() {
            return if matches!(value, Value::Function(_)) {
                Ok(())
            } else {
                Err(InterpretError::Invalid("function value"))
            };
        }
        if layout.is_text {
            return if matches!(value, Value::Text { .. }) {
                Ok(())
            } else {
                Err(InterpretError::Invalid("text value"))
            };
        }
        if layout.box_element.is_some() {
            return if matches!(value, Value::Box { .. }) {
                Ok(())
            } else {
                Err(InterpretError::Invalid("Box value"))
            };
        }
    }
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
            let layout = &layouts[id as usize];
            let fields = layout.components();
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
// Only plain scalar fields can be compared as bytes. Every byte must
// belong to a field, and stepping by one row must preserve its alignment.
fn packed_row(row: &Layout, stride: usize) -> bool {
    if row.size != stride || stride == 0 || !stride.is_multiple_of(row.alignment) {
        return false;
    }
    let mut end = 0;
    for field in &row.fields {
        let Some(kind) = field.repr.scalar_kind() else {
            return false;
        };
        if field.offset != end || !stride.is_multiple_of(kind.bytes().max(1)) {
            return false;
        }
        end += kind.bytes();
    }
    end == stride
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
            if layout.callable.is_some() {
                let word = load(memory, pointer, ScalarType::Unsigned(64))?;
                let id = u32::try_from(
                    word.checked_sub(1)
                        .ok_or(InterpretError::Invalid("function entry word"))?,
                )
                .map_err(|_| InterpretError::Invalid("function entry word"))?;
                return Ok(Value::Function(id));
            }
            if layout.is_text {
                let data =
                    memory.word_pointer(load(memory, pointer, ScalarType::Unsigned(64))? as u64)?;
                let len = usize::try_from(load(
                    memory,
                    field_pointer(pointer, 8)?,
                    ScalarType::Unsigned(64),
                )?)
                .map_err(|_| InterpretError::Invalid("text length"))?;
                let kind = load(
                    memory,
                    field_pointer(pointer, 16)?,
                    ScalarType::Unsigned(64),
                )?;
                if kind > 1 {
                    return Err(InterpretError::Invalid("text storage kind"));
                }
                let value = Value::Text {
                    pointer: data,
                    len,
                    heap: kind == 0,
                };
                text_view(memory, &value)?;
                return Ok(value);
            }
            if layout.box_element.is_some() {
                let pointer =
                    memory.word_pointer(load(memory, pointer, ScalarType::Unsigned(64))? as u64)?;
                let ordinal = memory.box_ordinal(pointer)?;
                return Ok(Value::Box { pointer, ordinal });
            }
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
            // Repeated initializers often leave long runs of equal records.
            // Compare only inside this immutable, fully initialized read.
            // If the range check fails, preserve field-by-field fault order.
            if let Some(array) = layout.array
                && array.count > 1
                && let Some(id) = array.element.aggregate_id()
                && array.stride.checked_mul(array.count) == Some(layout.size)
                && packed_row(&layouts[id as usize], array.stride)
                && let Ok(bytes) = memory.read(pointer, layout.size, layout.alignment)
            {
                let mut values = Vec::<Value>::with_capacity(array.count);
                let mut previous: &[u8] = &[];
                for (index, chunk) in bytes.chunks_exact(array.stride).enumerate() {
                    let value = if let Some(last) = values.last()
                        && chunk == previous
                    {
                        last.clone()
                    } else {
                        let at = field_pointer(pointer, index * array.stride)?;
                        load_value(memory, layouts, at, array.element)?
                    };
                    values.push(value);
                    previous = chunk;
                }
                return Ok(Value::Components(values.into()));
            }
            layout
                .components()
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
    if let Shape::Aggregate(id) = repr.shape() {
        let layout = &layouts[id as usize];
        if layout.callable.is_some() {
            let Value::Function(id) = value else {
                return Err(InterpretError::Invalid("function store"));
            };
            memory.write(pointer, &(u64::from(*id) + 1).to_le_bytes(), 8)?;
            return Ok(());
        }
        if layout.is_text {
            let Value::Text {
                pointer: data,
                len,
                heap,
            } = value
            else {
                return Err(InterpretError::Invalid("text store"));
            };
            text_view(memory, value)?;
            let word = memory.pointer_word(*data)?;
            memory.write(pointer, &word.to_le_bytes(), 8)?;
            memory.write(field_pointer(pointer, 8)?, &(*len as u64).to_le_bytes(), 8)?;
            memory.write(
                field_pointer(pointer, 16)?,
                &u64::from(!heap).to_le_bytes(),
                8,
            )?;
            return Ok(());
        }
        if layout.box_element.is_some() {
            let Value::Box {
                pointer: data,
                ordinal,
            } = value
            else {
                return Err(InterpretError::Invalid("Box store"));
            };
            if memory.box_ordinal(*data)? != *ordinal {
                return Err(InterpretError::Invalid("Box identity"));
            }
            let word = memory.pointer_word(*data)?;
            memory.write(pointer, &word.to_le_bytes(), 8)?;
            return Ok(());
        }
    }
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
            if values.len() != layout.component_count() {
                return Err(InterpretError::Invalid("component count"));
            }
            for (v, f) in values.iter().zip(layout.components()) {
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

fn function_entry(
    program: &LoweredProgram,
    repr: Repr,
    id: FunctionId,
) -> Result<&Function, InterpretError> {
    let function = program
        .functions
        .get(id as usize)
        .ok_or(InterpretError::Invalid("function entry"))?;
    let signature = callable_signature(repr, &program.layouts)
        .map_err(|_| InterpretError::Invalid("callable type"))?;
    if function.signature.as_ref() != signature
        || function.effects
            & !callable_effects(repr, &program.layouts)
                .map_err(|_| InterpretError::Invalid("callable effects"))?
            != 0
    {
        return Err(InterpretError::Invalid("function entry signature"));
    }
    Ok(function)
}
pub(super) fn function_value(
    program: &LoweredProgram,
    repr: Repr,
    id: FunctionId,
) -> Result<RuntimeValue, InterpretError> {
    let function = function_entry(program, repr, id)?;
    let layout = &program.layouts[repr
        .aggregate_id()
        .ok_or(InterpretError::Invalid("function layout"))?
        as usize];
    Ok(RuntimeValue::Function {
        definition: function.subject.clone(),
        signature: std::sync::Arc::new(layout.source.clone()),
        target: anvl_runtime::TargetPointerWidth::W64,
    })
}
fn text_source<'a>(
    memory: &'a Memory,
    value: &Value,
    buffer: &'a mut [u8; 4],
) -> Result<&'a str, InterpretError> {
    if let Value::Bits(bits) = value {
        let c = u32::try_from(*bits)
            .ok()
            .and_then(char::from_u32)
            .ok_or(InterpretError::Invalid("Unicode scalar"))?;
        Ok(c.encode_utf8(buffer))
    } else {
        Ok(text_view(memory, value)?.as_str())
    }
}
enum TextView<'a> {
    Sealed(&'a TextSnapshot),
    Slice(&'a str),
}
impl<'a> TextView<'a> {
    fn as_str(&self) -> &'a str {
        match self {
            Self::Sealed(text) => text.as_str(),
            Self::Slice(text) => text,
        }
    }
    fn scalar_at(&self, index: usize) -> Option<char> {
        match self {
            Self::Sealed(text) => text.scalar_at(index),
            Self::Slice(text) => text.chars().nth(index),
        }
    }
    fn slice(&self, start: usize, end: usize) -> Option<&str> {
        match self {
            Self::Sealed(text) => text.slice(start, end),
            Self::Slice(text) => anvl_runtime::text_slice(text, start, end),
        }
    }
}
fn text_view<'a>(memory: &'a Memory, value: &Value) -> Result<TextView<'a>, InterpretError> {
    let Value::Text { pointer, len, .. } = value else {
        return Err(InterpretError::Invalid("text operand"));
    };
    if let Some(text) = memory.text_snapshot(*pointer, *len)? {
        return Ok(TextView::Sealed(text));
    }
    let bytes = memory.read(*pointer, *len, 1)?;
    std::str::from_utf8(bytes)
        .map(TextView::Slice)
        .map_err(|_| InterpretError::Invalid("UTF-8"))
}

impl Machine<'_> {
    fn drop_value(
        &mut self,
        ty: Repr,
        value: Value,
        keep: &[Box<[anvl_ssa::PatternStep]>],
    ) -> Result<(), InterpretError> {
        enum Task {
            Value(Repr, Value, Vec<Vec<anvl_ssa::PatternStep>>),
            Free(Pointer),
        }
        let mut tasks = vec![Task::Value(
            ty,
            value,
            keep.iter().map(|p| p.to_vec()).collect(),
        )];
        while let Some(task) = tasks.pop() {
            self.step()?;
            let Task::Value(ty, value, keep) = task else {
                let Task::Free(pointer) = task else {
                    unreachable!()
                };
                self.memory.free(pointer)?;
                continue;
            };
            if !ty.needs_drop(&self.program.layouts) {
                continue;
            }
            if keep.iter().any(Vec::is_empty) {
                continue;
            }
            let Some(id) = ty.aggregate_id() else {
                continue;
            };
            let layout = &self.program.layouts[id as usize];
            if layout.is_text {
                let Value::Text { pointer, heap, .. } = value else {
                    return Err(InterpretError::Invalid("text drop"));
                };
                if heap {
                    self.memory.free(pointer)?;
                }
                continue;
            }
            if let Some(element) = layout.box_element {
                let Value::Box { pointer, ordinal } = value else {
                    return Err(InterpretError::Invalid("Box drop"));
                };
                if self.memory.box_ordinal(pointer)? != ordinal {
                    return Err(InterpretError::Invalid("Box identity"));
                }
                let child = load_value(&self.memory, &self.program.layouts, pointer, element)?;
                tasks.push(Task::Free(pointer));
                tasks.push(Task::Value(element, child, Vec::new()));
                continue;
            }
            if let Some(schema) = &layout.enum_schema {
                let Value::Variant { ordinal, payload } = value else {
                    return Err(InterpretError::Invalid("enum drop"));
                };
                let variant = schema
                    .variants
                    .get(ordinal as usize)
                    .ok_or(InterpretError::Invalid("enum tag"))?;
                if let (Some(ty), Some(value)) = (variant.payload, payload) {
                    let retained = keep
                        .iter()
                        .filter(|p| {
                            matches!(p.first(), Some(anvl_ssa::PatternStep::VariantPayload))
                        })
                        .map(|p| p[1..].to_vec())
                        .collect();
                    tasks.push(Task::Value(ty, *value, retained));
                }
                continue;
            }
            let Value::Components(values) = value else {
                return Err(InterpretError::Invalid("aggregate drop"));
            };
            if values.len() != layout.component_count() {
                return Err(InterpretError::Invalid("aggregate drop arity"));
            }
            for (index, (value, field)) in values
                .iter()
                .cloned()
                .zip(layout.components())
                .enumerate()
                .rev()
            {
                let retained =
                    keep.iter()
                        .filter_map(|p| match p.first() {
                            Some(
                                anvl_ssa::PatternStep::Tuple(i) | anvl_ssa::PatternStep::Field(i),
                            ) if *i as usize == index => Some(p[1..].to_vec()),
                            _ => None,
                        })
                        .collect();
                tasks.push(Task::Value(field.repr, value, retained));
            }
        }
        Ok(())
    }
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
    fn position(&self, r: Reg) -> Result<usize, InterpretError> {
        usize::try_from(self.bits(r)?).map_err(|_| InterpretError::Invalid("text position"))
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
            Predicate::InBounds { index, length } => self.bits(*index)? < u128::from(*length),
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
                    Op::Stream { .. } | Op::Point { .. } => {
                        return Err(InterpretError::Invalid("private stream route"));
                    }
                    Op::Function { result, function } => {
                        self.set(*result, Value::Function(*function))?
                    }
                    Op::FunctionView { result, source } => {
                        self.set(*result, self.value(*source)?)?
                    }
                    Op::Repeat { result, seed } => {
                        let repr = self.repr(*result)?;
                        let id = repr
                            .aggregate_id()
                            .ok_or(InterpretError::Invalid("repeat type"))?;
                        let count = self.program.layouts[id as usize]
                            .array
                            .ok_or(InterpretError::Invalid("repeat type"))?
                            .count;
                        if count > self.limits.values {
                            return Err(InterpretError::Limit(EvaluationLimit::ValueElements));
                        }
                        let value = self.value(*seed)?;
                        let mut values = Vec::with_capacity(count);
                        for _ in 0..count {
                            self.step()?;
                            values.push(value.clone());
                        }
                        self.set(*result, Value::Components(values.into()))?;
                    }
                    Op::Index {
                        result,
                        base,
                        index,
                        ..
                    } => {
                        let Value::Components(values) = self.value(*base)? else {
                            return Err(InterpretError::Invalid("array representation"));
                        };
                        let index = usize::try_from(self.bits(*index)?)
                            .map_err(|_| InterpretError::Memory(MemoryFault::Bounds))?;
                        let value = values
                            .get(index)
                            .cloned()
                            .ok_or(InterpretError::Memory(MemoryFault::Bounds))?;
                        self.set(*result, value)?;
                    }
                    Op::ArraySet {
                        result,
                        base,
                        index,
                        value,
                        ..
                    } => {
                        let Value::Components(mut values) = self.value(*base)? else {
                            return Err(InterpretError::Invalid("array representation"));
                        };
                        let index = usize::try_from(self.bits(*index)?)
                            .map_err(|_| InterpretError::Memory(MemoryFault::Bounds))?;
                        let value = self.value(*value)?;
                        let slot = std::sync::Arc::make_mut(&mut values)
                            .get_mut(index)
                            .ok_or(InterpretError::Memory(MemoryFault::Bounds))?;
                        *slot = value;
                        self.set(*result, Value::Components(values))?;
                    }
                    Op::TextLiteral { result, literal } => {
                        let function_id = self.frames.last().unwrap().function;
                        let pointer = if let Some(pointer) =
                            self.literal_pointers[function_id][*literal as usize]
                        {
                            pointer
                        } else {
                            let pointer = self
                                .memory
                                .allocate_static(&function.literals[*literal as usize])?;
                            self.literal_pointers[function_id][*literal as usize] = Some(pointer);
                            pointer
                        };
                        self.set(
                            *result,
                            Value::Text {
                                pointer,
                                len: function.literals[*literal as usize].len(),
                                heap: false,
                            },
                        )?;
                    }
                    Op::TextEqual {
                        result,
                        left,
                        right,
                    } => {
                        let a = self.value(*left)?;
                        let b = self.value(*right)?;
                        let equal = text_view(&self.memory, &a)?.as_str()
                            == text_view(&self.memory, &b)?.as_str();
                        self.set(*result, Value::Bits(u128::from(equal)))?;
                    }
                    Op::TextLength {
                        result,
                        source,
                        scalars,
                    } => {
                        let value = self.value(*source)?;
                        let text = text_view(&self.memory, &value)?.as_str();
                        let n = if *scalars {
                            text.chars().count()
                        } else {
                            text.len()
                        };
                        self.set(*result, Value::Bits(n as u128))?;
                    }
                    Op::TextScalar {
                        result,
                        source,
                        index,
                    } => {
                        let value = self.value(*source)?;
                        let text = text_view(&self.memory, &value)?;
                        let index = usize::try_from(self.bits(*index)?)
                            .map_err(|_| InterpretError::Invalid("scalar index"))?;
                        let scalar = text.scalar_at(index).map(u32::from).unwrap_or(u32::MAX);
                        self.set(*result, Value::Bits(u128::from(scalar)))?;
                    }
                    Op::TextExtent {
                        result,
                        left,
                        right,
                    } => {
                        let a = self.value(*left)?;
                        let n = text_source(&self.memory, &a, &mut [0; 4])?.len() as u128;
                        let n = if let Some(right) = right {
                            let b = self.value(*right)?;
                            n + text_view(&self.memory, &b)?.as_str().len() as u128
                        } else {
                            n
                        };
                        self.set(*result, Value::Bits(n))?;
                    }
                    Op::SliceExtent {
                        result,
                        source,
                        start,
                        end,
                    } => {
                        let text = self.value(*source)?;
                        let (start, end) = (self.position(*start)?, self.position(*end)?);
                        let view = text_view(&self.memory, &text)?;
                        let extent = view
                            .slice(start, end)
                            .map_or(u128::MAX, |piece| piece.len() as u128);
                        self.set(*result, Value::Bits(extent))?;
                    }
                    Op::Request {
                        result,
                        operation,
                        extent,
                    } => {
                        let extent = u64::try_from(self.bits(*extent)?)
                            .map_err(|_| InterpretError::Invalid("allocation extent"))?;
                        let (ordinal, response) = self
                            .allocator
                            .request(*operation, extent, 0)
                            .map_err(replay_error)?;
                        self.set(
                            *result,
                            Value::Bits(
                                (u128::from(ordinal) << 1)
                                    | u128::from(response == AllocationResponse::Success),
                            ),
                        )?;
                    }
                    Op::Succeeded { result, receipt } => {
                        self.set(*result, Value::Bits(self.bits(*receipt)? & 1))?;
                    }
                    Op::NewBox {
                        result,
                        initial,
                        receipt,
                        ..
                    } => {
                        let receipt = self.bits(*receipt)?;
                        if receipt & 1 == 0 {
                            return Err(InterpretError::Invalid("failed allocation receipt"));
                        }
                        let ordinal = u64::try_from(receipt >> 1)
                            .map_err(|_| InterpretError::Invalid("allocation ordinal"))?;
                        let ty = function.types[*result as usize]
                            .ok_or(InterpretError::Invalid("Box type"))?;
                        let id = ty
                            .aggregate_id()
                            .ok_or(InterpretError::Invalid("Box type"))?;
                        let element = self.program.layouts[id as usize]
                            .box_element
                            .ok_or(InterpretError::Invalid("Box layout"))?;
                        let value = self.value(*initial)?;
                        let pointer = self.memory.allocate_box(
                            element.size(&self.program.layouts),
                            element.alignment(&self.program.layouts),
                            ordinal,
                        )?;
                        store_value(
                            &mut self.memory,
                            &self.program.layouts,
                            pointer,
                            element,
                            &value,
                        )?;
                        self.set(*result, Value::Box { pointer, ordinal })?;
                    }
                    Op::NewText {
                        result,
                        left,
                        right,
                        receipt,
                        ..
                    } => {
                        if self.bits(*receipt)? & 1 == 0 {
                            return Err(InterpretError::Invalid("failed allocation receipt"));
                        }
                        let a = self.value(*left)?;
                        let mut text = text_source(&self.memory, &a, &mut [0; 4])?.to_owned();
                        if let Some(right) = right {
                            let b = self.value(*right)?;
                            text.push_str(text_view(&self.memory, &b)?.as_str());
                        }
                        let len = text.len();
                        let pointer = self.memory.allocate_text(text)?;
                        self.set(
                            *result,
                            Value::Text {
                                pointer,
                                len,
                                heap: true,
                            },
                        )?;
                    }
                    Op::NewSlice {
                        result,
                        source,
                        start,
                        extent,
                        receipt,
                        ..
                    } => {
                        if self.bits(*receipt)? & 1 == 0 {
                            return Err(InterpretError::Invalid("failed allocation receipt"));
                        }
                        let text = self.value(*source)?;
                        let start = self.position(*start)?;
                        let len = self.position(*extent)?;
                        let view = text_view(&self.memory, &text)?;
                        let bytes = view.as_str();
                        let from = view
                            .slice(0, start)
                            .ok_or(InterpretError::Invalid("slice start"))?
                            .len();
                        let piece = from
                            .checked_add(len)
                            .and_then(|to| bytes.get(from..to))
                            .ok_or(InterpretError::Invalid("slice extent"))?
                            .to_owned();
                        let pointer = self.memory.allocate_text(piece)?;
                        self.set(
                            *result,
                            Value::Text {
                                pointer,
                                len,
                                heap: true,
                            },
                        )?;
                    }
                    Op::Contents { result, boxed } => {
                        let Value::Box { pointer, ordinal } = self.value(*boxed)? else {
                            return Err(InterpretError::Invalid("box contents"));
                        };
                        if self.memory.box_ordinal(pointer)? != ordinal {
                            return Err(InterpretError::Invalid("Box identity"));
                        }
                        let ty = function.types[*result as usize]
                            .ok_or(InterpretError::Invalid("box contents type"))?;
                        let value = load_value(&self.memory, &self.program.layouts, pointer, ty)?;
                        self.set(*result, value)?;
                    }
                    Op::Unbox { result, boxed } => {
                        let Value::Box { pointer, ordinal } = self.value(*boxed)? else {
                            return Err(InterpretError::Invalid("unbox value"));
                        };
                        if self.memory.box_ordinal(pointer)? != ordinal {
                            return Err(InterpretError::Invalid("Box identity"));
                        }
                        let ty = function.types[*result as usize]
                            .ok_or(InterpretError::Invalid("unbox type"))?;
                        let value = load_value(&self.memory, &self.program.layouts, pointer, ty)?;
                        self.memory.free(pointer)?;
                        self.set(*result, value)?;
                    }
                    Op::Drop { value, keep } => {
                        let ty = function.types[*value as usize]
                            .ok_or(InterpretError::Invalid("drop type"))?;
                        let value = self.value(*value)?;
                        let keep = function
                            .drop_masks
                            .get(*keep as usize)
                            .ok_or(InterpretError::Invalid("drop mask"))?
                            .clone();
                        self.drop_value(ty, value, &keep)?;
                    }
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
                        let function = match function {
                            Callee::Direct(id) => *id,
                            Callee::Indirect(value) => {
                                let Value::Function(id) = self.value(*value)? else {
                                    return Err(InterpretError::Invalid("indirect callee"));
                                };
                                function_entry(self.program, self.repr(*value)?, id)?;
                                id
                            }
                        };
                        let arguments = self.program.functions
                            [self.frames.last().unwrap().function]
                            .call_arguments(*arguments)
                            .map_err(|_| InterpretError::Invalid("call arguments"))?;
                        let mut inputs = Vec::with_capacity(arguments.len());
                        for a in arguments {
                            let value = self.value(a.value)?;
                            inputs.push(match value {
                                Value::Function(id) => Value::Function(id),
                                Value::Address(p) => Value::Address(p),
                                Value::Components(fields) => Value::Components(fields),
                                Value::Variant { ordinal, payload } => {
                                    Value::Variant { ordinal, payload }
                                }
                                Value::Text { pointer, len, heap } => {
                                    Value::Text { pointer, len, heap }
                                }
                                Value::Box { pointer, ordinal } => Value::Box { pointer, ordinal },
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
                        self.push(function as usize, inputs, Some((*result, return_storage)))?;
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
                    Op::IndexAddress {
                        result,
                        base,
                        index,
                        ..
                    } => {
                        // The guard already succeeded. Keep the parameter's object and
                        // offset so each callee store survives even a nonreturning panic.
                        let array = function.types[*base as usize]
                            .and_then(Ty::pointee)
                            .and_then(Repr::aggregate_id)
                            .and_then(|id| self.program.layouts[id as usize].array)
                            .ok_or(InterpretError::Invalid("array address"))?;
                        let offset = usize::try_from(self.bits(*index)?)
                            .ok()
                            .filter(|&i| i < array.count)
                            .and_then(|i| i.checked_mul(array.stride))
                            .ok_or(InterpretError::Memory(MemoryFault::Bounds))?;
                        let pointer = field_pointer(self.pointer(*base)?, offset)?;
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
                End::Abort => return Ok(Outcome::ResourceAbort(ResourceAbort::OutOfMemory)),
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
                End::Panic { site, text } => {
                    let site = &function.sites[*site as usize];
                    return Ok(Outcome::Panic(PanicInfo::new(
                        function.subject.clone(),
                        anvl_runtime::NodeSubject::new(function.subject.clone(), site.node),
                        if let Some(text) = text {
                            let value = self.value(*text)?;
                            PanicPayload::Explicit(text_view(&self.memory, &value)?.as_str().into())
                        } else {
                            site.payload
                                .clone()
                                .ok_or(InterpretError::Invalid("panic payload"))?
                        },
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
                        let decoded = decode(self.program, kind, &value, &self.memory)?;
                        self.returned = Some((kind, value));
                        return Ok(Outcome::Return(decoded));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_rows_share_only_within_a_checked_load() {
        use crate::shared::tests::{compile, draft};

        let program = draft(&compile(
            "module main; struct Row { id: u32, mark: char, }
             fn main(rows: [Row; 4]) -> u32 !{panic} { rows[0].id }",
        ));
        let repr = program.functions[program.entry as usize]
            .signature
            .parameters[0]
            .0;
        let mut memory = Memory::new(1, 32);
        let p = memory.allocate(32, 4).unwrap();
        let read = |memory: &Memory| load_value(memory, &program.layouts, p, repr);
        let mark = field_pointer(p, 20).unwrap();
        memory.write(p, &[0; 24], 4).unwrap();
        // The unread tail has equal backing bytes, but is not initialized.
        assert!(matches!(
            read(&memory),
            Err(InterpretError::Memory(MemoryFault::Uninitialized))
        ));
        let tail = field_pointer(p, 24).unwrap();
        memory.write(tail, &[0; 8], 4).unwrap();
        let Value::Components(before) = read(&memory).unwrap() else {
            panic!()
        };
        memory.write(mark, &65_u32.to_le_bytes(), 4).unwrap();
        let Value::Components(after) = read(&memory).unwrap() else {
            panic!()
        };
        fn fields(row: &Value) -> &std::sync::Arc<[Value]> {
            let Value::Components(fields) = row else {
                panic!()
            };
            fields
        }
        assert_eq!(after.len(), 4);
        assert!(matches!(fields(&before[2])[1], Value::Bits(0)));
        for (row, expected) in after.iter().zip([0_u128, 0, 65, 0]) {
            let pair = fields(row).as_ref();
            assert!(matches!(pair, [Value::Bits(0), Value::Bits(x)] if *x == expected));
        }
        memory.write(mark, &0xd800_u32.to_le_bytes(), 4).unwrap();
        assert!(matches!(
            read(&memory),
            Err(InterpretError::Invalid("stored scalar bits"))
        ));
        memory.free(p).unwrap();
        assert!(matches!(
            read(&memory),
            Err(InterpretError::Memory(MemoryFault::UseAfterFree))
        ));
        // Equal neighbors should require only one immutable field buffer.
        assert!(std::sync::Arc::ptr_eq(fields(&after[0]), fields(&after[1])));
    }

    #[test]
    fn text_queries_validate_the_actual_range_and_object_on_each_read() {
        let mut memory = Memory::new(3, 12);
        let pointer = memory.allocate_text("éab".into()).unwrap();
        let read = |memory: &Memory, pointer, len, index| {
            let value = Value::Text {
                pointer,
                len,
                heap: true,
            };
            text_view(memory, &value).map(|view| view.scalar_at(index))
        };
        assert_eq!(read(&memory, pointer, 4, 0), Ok(Some('é')));
        assert_eq!(read(&memory, pointer, 4, 1), Ok(Some('a')));
        assert_eq!(read(&memory, pointer, 4, 2), Ok(Some('b')));
        assert_eq!(read(&memory, pointer, 4, 3), Ok(None));
        assert_eq!(read(&memory, pointer, 2, 1), Ok(None));
        assert_eq!(
            read(&memory, pointer, 1, 0),
            Err(InterpretError::Invalid("UTF-8"))
        );
        assert_eq!(
            read(&memory, pointer, 5, 0),
            Err(InterpretError::Memory(MemoryFault::Bounds))
        );
        memory.free(pointer).unwrap();
        let next = memory.allocate_static("abé").unwrap();
        assert_eq!(read(&memory, next, 4, 1), Ok(Some('b')));
        assert_eq!(
            read(&memory, pointer, 4, 1),
            Err(InterpretError::Memory(MemoryFault::UseAfterFree))
        );

        let raw = memory.allocate(2, 1).unwrap();
        memory.write(raw, b"a", 1).unwrap();
        assert_eq!(
            read(&memory, raw, 2, 0),
            Err(InterpretError::Memory(MemoryFault::Uninitialized))
        );
        memory.write(raw, b"ab", 1).unwrap();
        assert_eq!(read(&memory, raw, 2, 1), Ok(Some('b')));
        memory.write(raw, &[b'a', 0xff], 1).unwrap();
        assert_eq!(
            read(&memory, raw, 2, 0),
            Err(InterpretError::Invalid("UTF-8"))
        );
    }
}
