//! Private 2^3 byte-buffer mechanism experiment, NOT an ANVL interpreter.
use anvl_runtime::{IntegerWidth, RuntimeValue, TargetPointerWidth};
use std::{hint::black_box, time::Instant};
#[path = "support/admission_alloc.rs"]
#[allow(dead_code)]
mod allocation;
#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shape {
    bytes: usize,
    elements: usize,
    depth: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Error {
    Byte,
    Extent,
    Budget,
    Index,
}
fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: u128::from(value),
    }
}
fn decode(value: &RuntimeValue) -> Result<u8, Error> {
    match value {
        RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        } => u8::try_from(*value).map_err(|_| Error::Byte),
        _ => Err(Error::Byte),
    }
}
fn shape(length: usize, target: TargetPointerWidth) -> Result<Shape, Error> {
    if target == TargetPointerWidth::W32 && length > u32::MAX as usize {
        return Err(Error::Extent);
    }
    Ok(Shape {
        bytes: length,
        elements: length.checked_add(1).ok_or(Error::Extent)?,
        depth: if length == 0 { 1 } else { 2 },
    })
}

enum Storage {
    Expanded(Box<[RuntimeValue]>),
    Packed(Box<[u8]>),
}
struct Buffer {
    values: Storage,
    mask: u8,
    cached: Option<(TargetPointerWidth, Shape)>,
}
impl Buffer {
    fn from_raw(values: Box<[RuntimeValue]>, mask: u8) -> Result<Self, Error> {
        let values = if mask & 4 != 0 {
            Storage::Packed(
                values
                    .into_iter()
                    .map(|value| decode(&value))
                    .collect::<Result<_, _>>()?,
            )
        } else {
            for value in &values {
                decode(value)?;
            }
            Storage::Expanded(values)
        };
        Ok(Self {
            values,
            mask,
            cached: None,
        })
    }
    fn from_bytes(bytes: &[u8], mask: u8) -> Self {
        Self::from_raw(bytes.iter().copied().map(byte).collect(), mask).unwrap()
    }
    fn metadata(&mut self, target: TargetPointerWidth, budget: usize) -> Result<Shape, Error> {
        let hit = self
            .cached
            .filter(|(cached_target, _)| *cached_target == target);
        let result = if let Some((_, shape)) = hit {
            shape
        } else {
            let length = match &self.values {
                Storage::Expanded(values) => {
                    if self.mask & 1 != 0 {
                        for value in values.iter().rev() {
                            decode(value)?;
                        }
                    } else {
                        let mut pending: Vec<_> = values.iter().collect();
                        while let Some(value) = pending.pop() {
                            decode(value)?;
                        }
                    }
                    values.len()
                }
                // Private checked construction/u8 writes maintain this invariant.
                // A is redundant here, not an extra synthetic scan.
                Storage::Packed(values) => values.len(),
            };
            let result = shape(length, target)?;
            if self.mask & 2 != 0 {
                self.cached = Some((target, result));
            }
            result
        };
        if result.elements > budget {
            return Err(Error::Budget);
        }
        Ok(result)
    }
    fn read(&self, index: usize) -> Result<u8, Error> {
        match &self.values {
            Storage::Expanded(values) => decode(values.get(index).ok_or(Error::Index)?),
            Storage::Packed(values) => values.get(index).copied().ok_or(Error::Index),
        }
    }
    fn write(&mut self, index: usize, value: u8) -> Result<(), Error> {
        self.cached = None;
        match &mut self.values {
            Storage::Expanded(values) => *values.get_mut(index).ok_or(Error::Index)? = byte(value),
            Storage::Packed(values) => *values.get_mut(index).ok_or(Error::Index)? = value,
        }
        Ok(())
    }
    #[cfg(test)]
    fn replace(&mut self, bytes: &[u8]) {
        self.values = Self::from_bytes(bytes, self.mask).values;
        self.cached = None;
    }
    fn into_raw(self) -> Box<[RuntimeValue]> {
        match self.values {
            Storage::Expanded(values) => values,
            Storage::Packed(values) => values.into_iter().map(byte).collect(),
        }
    }
    fn payload_bytes(&self) -> usize {
        match &self.values {
            Storage::Expanded(values) => values.len() * std::mem::size_of::<RuntimeValue>(),
            Storage::Packed(values) => values.len(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Work {
    sum: usize,
    bytes: usize,
    elements: usize,
}
fn operate(buffer: &mut Buffer, length: usize, reads: usize, mutate: bool) -> Work {
    let mut work = Work {
        sum: 0,
        bytes: 0,
        elements: 0,
    };
    for i in 0..reads {
        let index = i * 17 % length;
        if mutate {
            buffer.write(index, (i * 7 % 251) as u8).unwrap();
        }
        let metadata = buffer
            .metadata(TargetPointerWidth::W64, usize::MAX)
            .unwrap();
        work.bytes += metadata.bytes;
        work.elements += metadata.elements;
        work.sum += usize::from(buffer.read(index).unwrap());
    }
    work
}
fn oracle(bytes: &mut [u8], reads: usize, mutate: bool) -> Work {
    let mut sum = 0;
    for i in 0..reads {
        let index = i * 17 % bytes.len();
        if mutate {
            bytes[index] = (i * 7 % 251) as u8;
        }
        sum += usize::from(bytes[index]);
    }
    Work {
        sum,
        bytes: reads * bytes.len(),
        elements: reads * (bytes.len() + 1),
    }
}
fn validate_output(values: &[RuntimeValue], expected: &[u8]) {
    assert_eq!(values.len(), expected.len());
    for (value, expected) in values.iter().zip(expected) {
        assert_eq!(value, &byte(*expected));
    }
}
fn shuffled(state: &mut u64) -> [u8; 8] {
    let mut order = [0, 1, 2, 3, 4, 5, 6, 7];
    for i in (1..8).rev() {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        order.swap(i, (*state >> 32) as usize % (i + 1));
    }
    order
}
fn main() {
    if cfg!(debug_assertions) {
        panic!("release diagnostic only");
    }
    allocation::self_check();
    println!(
        "phase,length,workload,block,order,mask,ns,requested_bytes,peak_extra_bytes,resident_payload_bytes,logical_bytes,logical_elements,checksum"
    );
    let mut seed = 0xa8_2026_1006;
    for length in [16, 256, 4096, 65536] {
        let fixture: Vec<_> = (0..length).map(|i| (i % 251) as u8).collect();
        for (workload, reads, mutate) in [
            ("read1", 1, false),
            ("read32", 32, false),
            ("write_read32", 32, true),
        ] {
            let mut expected = fixture.clone();
            let wanted = oracle(&mut expected, reads, mutate);
            for cold in [false, true] {
                for block in 0..8 {
                    for (position, mask) in shuffled(&mut seed).into_iter().enumerate() {
                        let prepared = (!cold).then(|| Buffer::from_bytes(&fixture, mask));
                        let base = allocation::reset();
                        let start = Instant::now();
                        let mut buffer = Some(
                            prepared
                                .unwrap_or_else(|| Buffer::from_bytes(black_box(&fixture), mask)),
                        );
                        let resident = buffer.as_ref().unwrap().payload_bytes();
                        assert_eq!(buffer.as_ref().unwrap().mask, mask);
                        let work =
                            operate(black_box(buffer.as_mut().unwrap()), length, reads, mutate);
                        // Cold includes the existing expanded-value output boundary.
                        let output = if cold {
                            Some(buffer.take().unwrap().into_raw())
                        } else {
                            None
                        };
                        let ns = start.elapsed().as_nanos();
                        let [requested, peak] = allocation::requests_and_peak(base);
                        assert_eq!(work, wanted);
                        if let Some(output) = &output {
                            validate_output(output, &expected);
                        } else {
                            let buffer = buffer.as_ref().unwrap();
                            for (index, expected) in expected.iter().copied().enumerate() {
                                assert_eq!(buffer.read(index), Ok(expected));
                            }
                        }
                        if block > 0 {
                            println!(
                                "{},{length},{workload},{block},{position},{mask},{ns},{requested},{peak},{resident},{},{},{}",
                                if cold { "cold" } else { "hot" },
                                work.bytes,
                                work.elements,
                                work.sum
                            );
                        }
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
    fn all_variants_have_literal_shape_contents_and_logical_work() {
        for mask in 0..8 {
            for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
                let mut empty = Buffer::from_bytes(&[], mask);
                assert_eq!(
                    empty.metadata(target, 1),
                    Ok(Shape {
                        bytes: 0,
                        elements: 1,
                        depth: 1
                    })
                );
                let mut value = Buffer::from_bytes(&[11, 22, 33], mask);
                assert_eq!(
                    value.metadata(target, 4),
                    Ok(Shape {
                        bytes: 3,
                        elements: 4,
                        depth: 2
                    })
                );
                // Indices0,2,1,0; writes0,7,14,21 give sum42 and final21,14,7.
                assert_eq!(
                    operate(&mut value, 3, 4, true),
                    Work {
                        sum: 42,
                        bytes: 12,
                        elements: 16
                    }
                );
                validate_output(&value.into_raw(), &[21, 14, 7]);
            }
        }
    }
    #[test]
    fn admission_rejects_malformed_bytes_without_truncation() {
        for mask in 0..8 {
            for bad in [
                RuntimeValue::Bool(false),
                RuntimeValue::Array(vec![byte(1)].into()),
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 256,
                },
                RuntimeValue::Unsigned {
                    width: IntegerWidth::Pointer64,
                    value: 1,
                },
            ] {
                for position in 0..3 {
                    let mut values = vec![byte(7); 3];
                    values[position] = bad.clone();
                    assert!(matches!(
                        Buffer::from_raw(values.into(), mask),
                        Err(Error::Byte)
                    ));
                }
            }
        }
    }
    #[test]
    fn fresh_budgets_rebinding_targets_and_snapshots_cannot_reuse_stale_success() {
        for mask in 0..8 {
            let mut value = Buffer::from_bytes(&[3, 7], mask);
            assert_eq!(
                value.metadata(TargetPointerWidth::W32, 3),
                Ok(Shape {
                    bytes: 2,
                    elements: 3,
                    depth: 2
                })
            );
            assert_eq!(
                value.metadata(TargetPointerWidth::W32, 2),
                Err(Error::Budget)
            );
            assert_eq!(
                value.metadata(TargetPointerWidth::W64, 3),
                Ok(Shape {
                    bytes: 2,
                    elements: 3,
                    depth: 2
                })
            );
            let snapshot = [value.read(0).unwrap(), value.read(1).unwrap()];
            value.write(0, 99).unwrap();
            assert_eq!(snapshot, [3, 7]);
            assert_eq!(value.read(0), Ok(99));
            assert_eq!(value.write(2, 1), Err(Error::Index));
            assert_eq!(
                value.metadata(TargetPointerWidth::W64, 3),
                Ok(Shape {
                    bytes: 2,
                    elements: 3,
                    depth: 2
                })
            );
            value.replace(&[1, 2, 3, 4]);
            assert_eq!(
                value.metadata(TargetPointerWidth::W64, 3),
                Err(Error::Budget)
            );
            assert_eq!(
                value.metadata(TargetPointerWidth::W32, 5),
                Ok(Shape {
                    bytes: 4,
                    elements: 5,
                    depth: 2
                })
            );
            validate_output(&value.into_raw(), &[1, 2, 3, 4]);
        }
        assert_eq!(
            shape(usize::MAX, TargetPointerWidth::W64),
            Err(Error::Extent)
        );
        if usize::BITS > 32 {
            assert_eq!(
                shape(u32::MAX as usize + 1, TargetPointerWidth::W32),
                Err(Error::Extent)
            );
        }
    }
    fn validation_cost(mask: u8, repeats: usize) -> usize {
        allocation::self_check();
        let mut value = Buffer::from_bytes(&vec![7; 4096], mask);
        let base = allocation::reset();
        for _ in 0..repeats {
            assert_eq!(
                black_box(value.metadata(TargetPointerWidth::W64, 4097)),
                Ok(Shape {
                    bytes: 4096,
                    elements: 4097,
                    depth: 2
                })
            );
        }
        allocation::requests_and_peak(base)[0]
    }
    #[test]
    #[ignore = "release single-thread allocation discriminator"]
    fn flat_validation_removes_pending_reference_allocation() {
        if cfg!(debug_assertions) {
            panic!("release only");
        }
        let bytes = validation_cost(1, 1);
        assert!(bytes < 1024, "flat requested{bytes}");
    }
    #[test]
    #[ignore = "release single-thread allocation discriminator"]
    fn reuse_removes_repeated_validation_allocation() {
        if cfg!(debug_assertions) {
            panic!("release only");
        }
        let bytes = validation_cost(2, 32);
        assert!(
            bytes < 2 * 4096 * std::mem::size_of::<&RuntimeValue>(),
            "reuse requested{bytes}"
        );
    }
    #[test]
    fn packing_uses_one_byte_per_element_and_roundtrips_exactly() {
        let value = Buffer::from_bytes(&[0, 1, 254, 255], 4);
        assert_eq!(value.payload_bytes(), 4);
        validate_output(&value.into_raw(), &[0, 1, 254, 255]);
    }
}
