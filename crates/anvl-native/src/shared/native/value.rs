use super::*;
use anvl_runtime::{MachineLimits, RuntimeValue};

pub(super) fn decode(
    program: &LoweredProgram,
    repr: Repr,
    bytes: &[u8],
    limits: MachineLimits,
) -> Result<RuntimeValue, NativeError> {
    struct Reader<'a> {
        bytes: &'a [u8],
        remaining: usize,
        limits: MachineLimits,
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
            p: &LoweredProgram,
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
            let l = &p.layouts[repr.aggregate_id().unwrap() as usize];
            if let Some(e) = &l.enum_schema {
                let tag = u32::from_le_bytes(self.take(4)?.try_into().unwrap());
                let v = e
                    .variants
                    .get(tag as usize)
                    .ok_or(NativeError::Protocol("value variant"))?;
                let payload = v
                    .payload
                    .map(|r| self.read(p, r, depth + 1).map(Box::new))
                    .transpose()?;
                return Ok(RuntimeValue::Variant {
                    definition: l
                        .definition
                        .clone()
                        .ok_or(NativeError::Protocol("enum identity"))?,
                    variant_ordinal: tag,
                    payload,
                });
            }
            if l.is_text || l.box_element.is_some() || l.array.is_some() || l.callable.is_some() {
                return Err(NativeError::Unsupported("owned outcome"));
            }
            let fields = l
                .components()
                .map(|f| self.read(p, f.repr, depth + 1))
                .collect::<Result<_, _>>()?;
            Ok(if let Some(d) = &l.definition {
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
    };
    let result = r.read(program, repr, 1)?;
    if !r.bytes.is_empty() {
        return Err(NativeError::Protocol("extra value bytes"));
    }
    Ok(result)
}
