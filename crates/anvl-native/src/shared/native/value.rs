use super::*;
use anvl_runtime::{MachineLimits, RuntimeValue};

// Only the result's wire shape is needed to verify a worker reply. A packaged
// runtime never constructs or deserializes a compiler program.
pub(super) trait Outputs {
    type Item: Output;
    fn layout(&self, id: u32) -> Result<&Self::Item, NativeError>;
    fn function(&self, _: Repr, _: u32) -> Result<RuntimeValue, NativeError> {
        Err(NativeError::Protocol("unexpected function result"))
    }
}
pub(super) trait Output {
    fn text(&self) -> bool;
    fn boxed(&self) -> Option<Repr>;
    fn variants(&self) -> bool;
    fn variant(&self, tag: usize) -> Option<Option<Repr>>;
    fn callable(&self) -> bool;
    fn fields(&self) -> impl Iterator<Item = Repr>;
    fn array(&self) -> bool;
    fn definition(&self) -> Option<&DigestDescriptor>;
}
impl Output for Layout {
    fn text(&self) -> bool {
        self.is_text
    }
    fn boxed(&self) -> Option<Repr> {
        self.box_element
    }
    fn variants(&self) -> bool {
        self.enum_schema.is_some()
    }
    fn variant(&self, tag: usize) -> Option<Option<Repr>> {
        Some(self.enum_schema.as_ref()?.variants.get(tag)?.payload)
    }
    fn callable(&self) -> bool {
        self.callable.is_some()
    }
    fn fields(&self) -> impl Iterator<Item = Repr> {
        self.components().map(|f| f.repr)
    }
    fn array(&self) -> bool {
        self.array.is_some()
    }
    fn definition(&self) -> Option<&DigestDescriptor> {
        self.definition.as_ref()
    }
}
impl Outputs for LinkedProgram<'_> {
    type Item = Layout;
    fn layout(&self, id: u32) -> Result<&Layout, NativeError> {
        self.lowered()
            .layouts
            .get(id as usize)
            .ok_or(NativeError::Protocol("result layout"))
    }
    fn function(&self, repr: Repr, id: u32) -> Result<RuntimeValue, NativeError> {
        super::super::interpret::function_value(self.lowered(), repr, id)
            .map_err(|_| NativeError::Protocol("function value signature"))
    }
}

pub(super) fn decode(
    program: &impl Outputs,
    repr: Repr,
    bytes: &[u8],
    limits: MachineLimits,
    events: &[anvl_runtime::AllocationTranscriptEntry],
) -> Result<RuntimeValue, NativeError> {
    struct Reader<'a> {
        bytes: &'a [u8],
        remaining: usize,
        limits: MachineLimits,
        events: &'a [anvl_runtime::AllocationTranscriptEntry],
        boxes: rustc_hash::FxHashSet<u64>,
    }
    impl Reader<'_> {
        fn take(&mut self, n: usize) -> Result<&[u8], NativeError> {
            let out = self
                .bytes
                .get(..n)
                .ok_or(NativeError::Protocol("truncated value"))?;
            self.bytes = &self.bytes[n..];
            Ok(out)
        }
        fn read(
            &mut self,
            p: &impl Outputs,
            repr: Repr,
            depth: usize,
        ) -> Result<RuntimeValue, NativeError> {
            if depth > self.limits.value_depth() || self.remaining == 0 {
                return Err(NativeError::Protocol("value budget"));
            }
            self.remaining -= 1;
            if let Some(k) = repr.scalar_kind() {
                let bytes = self.take(k.bytes())?;
                let mut bits = [0u8; 16];
                bits[..bytes.len()].copy_from_slice(bytes);
                return k
                    .decode(u128::from_le_bytes(bits))
                    .ok_or(NativeError::Protocol("aggregate scalar validity"));
            }
            let l = p.layout(
                repr.aggregate_id()
                    .ok_or(NativeError::Protocol("result type"))?,
            )?;
            if l.text() {
                let n = u64::from_le_bytes(self.take(8)?.try_into().unwrap());
                let n = usize::try_from(n).map_err(|_| NativeError::Protocol("text length"))?;
                return Ok(RuntimeValue::Text(
                    std::str::from_utf8(self.take(n)?)
                        .map_err(|_| NativeError::Protocol("value UTF-8"))?
                        .into(),
                ));
            }
            if let Some(element) = l.boxed() {
                let ordinal = u64::from_le_bytes(self.take(8)?.try_into().unwrap());
                let entry = usize::try_from(ordinal)
                    .ok()
                    .and_then(|n| self.events.get(n))
                    .ok_or(NativeError::Protocol("Box allocation ordinal"))?;
                if !matches!(
                    entry.request().operation(),
                    anvl_runtime::AllocationOperation::Box
                        | anvl_runtime::AllocationOperation::TryBox
                ) || entry.response() != anvl_runtime::AllocationResponse::Success
                    || self.boxes.len() >= self.limits.heap_objects()
                    || !self.boxes.insert(ordinal)
                {
                    return Err(NativeError::Protocol("Box allocation identity"));
                }
                return Ok(RuntimeValue::LogicalBox {
                    allocation_ordinal: ordinal,
                    value: anvl_runtime::Boxed::new(self.read(p, element, depth + 1)?),
                });
            }
            if l.variants() {
                let tag = u32::from_le_bytes(self.take(4)?.try_into().unwrap());
                let v = l
                    .variant(tag as usize)
                    .ok_or(NativeError::Protocol("value variant"))?;
                let payload = v
                    .map(|r| self.read(p, r, depth + 1).map(Box::new))
                    .transpose()?;
                return Ok(RuntimeValue::Variant {
                    definition: l
                        .definition()
                        .cloned()
                        .ok_or(NativeError::Protocol("enum identity"))?,
                    variant_ordinal: tag,
                    payload,
                });
            }
            if l.callable() {
                let id = u32::from_le_bytes(self.take(4)?.try_into().unwrap());
                return p.function(repr, id);
            }
            let fields = l
                .fields()
                .map(|r| self.read(p, r, depth + 1))
                .collect::<Result<_, _>>()?;
            Ok(if l.array() {
                RuntimeValue::Array(fields)
            } else if let Some(d) = l.definition() {
                RuntimeValue::Record {
                    definition: d.clone(),
                    fields,
                }
            } else {
                RuntimeValue::Tuple(fields)
            })
        }
    }
    if bytes.len() > limits.value_bytes() {
        return Err(NativeError::Protocol("value byte budget"));
    }
    let mut r = Reader {
        bytes,
        remaining: limits.value_elements(),
        limits,
        events,
        boxes: rustc_hash::FxHashSet::default(),
    };
    let result = r.read(program, repr, 1)?;
    if !r.bytes.is_empty() {
        return Err(NativeError::Protocol("extra value bytes"));
    }
    Ok(result)
}
