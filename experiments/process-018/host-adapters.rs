//! Research-only adapter comparison; see host-boundary-review.md.
#![deny(unsafe_code)]
#[allow(unsafe_code, dead_code)]
#[path = "../../crates/anvl-elaborate/examples/support/admission_alloc.rs"]
mod admission_alloc;
#[global_allocator]
static ALLOC: admission_alloc::CountedSystem = admission_alloc::CountedSystem;

use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Version,
    Active,
    Sequence,
    Length,
    Label,
}
const SCHEMA: [Field; 5] = [
    Field::Version,
    Field::Active,
    Field::Sequence,
    Field::Length,
    Field::Label,
];
#[derive(Clone, Copy, Debug)]
struct Plan {
    offsets: [usize; 5],
}
#[derive(Debug, PartialEq, Eq)]
enum Error {
    Schema,
    Header,
    Version,
    Bool,
    Length,
    Text,
    Allocation,
}
#[derive(Debug, PartialEq, Eq)]
struct Record {
    active: bool,
    sequence: u32,
    label: String,
}
#[derive(Clone, Copy, Debug)]
enum Form {
    Manual,
    PerMessage,
    Cached,
}

impl Plan {
    fn new(schema: &[Field]) -> Result<Self, Error> {
        if schema.len() != 5 || schema.last() != Some(&Field::Label) {
            return Err(Error::Schema);
        }
        let mut seen = [false; 5];
        let mut offsets = [0; 5];
        let mut offset = 0;
        for &field in schema {
            let index = field as usize;
            if seen[index] {
                return Err(Error::Schema);
            }
            seen[index] = true;
            offsets[index] = offset;
            offset += match field {
                Field::Version | Field::Active => 1,
                Field::Sequence => 4,
                Field::Length => 2,
                Field::Label => 0,
            };
        }
        Ok(Self { offsets })
    }
}
#[inline(never)]
fn decode(form: Form, bytes: &[u8], plan: &Plan) -> Result<Record, Error> {
    if bytes.len() < 8 {
        return Err(Error::Header);
    }
    let (active, sequence, length, body) = match form {
        Form::Manual => {
            if bytes[0] != 1 {
                return Err(Error::Version);
            }
            if bytes[1] > 1 && !cfg!(b7_bad_bool) {
                return Err(Error::Bool);
            }
            (
                bytes[1] != 0,
                u32::from_le_bytes(bytes[2..6].try_into().unwrap()),
                u16::from_le_bytes(bytes[6..8].try_into().unwrap()) as usize,
                8,
            )
        }
        Form::PerMessage | Form::Cached => {
            let constructed;
            let p = if matches!(form, Form::PerMessage) {
                constructed = Plan::new(black_box(&SCHEMA))?;
                &constructed
            } else {
                plan
            };
            let [version, active, sequence, length, body] = p.offsets;
            if bytes[version] != 1 {
                return Err(Error::Version);
            }
            if bytes[active] > 1 {
                return Err(Error::Bool);
            }
            let mut value = u32::from_le_bytes(bytes[sequence..sequence + 4].try_into().unwrap());
            if cfg!(b7_bad_endian) && matches!(form, Form::Cached) {
                value = value.swap_bytes();
            }
            (
                bytes[active] != 0,
                value,
                u16::from_le_bytes(bytes[length..length + 2].try_into().unwrap()) as usize,
                body,
            )
        }
    };
    if length > 32 || bytes.len() != body + length {
        return Err(Error::Length);
    }
    let text = std::str::from_utf8(&bytes[body..]).map_err(|_| Error::Text)?;
    let mut label = String::new();
    label
        .try_reserve_exact(length)
        .map_err(|_| Error::Allocation)?;
    label.push_str(text);
    Ok(Record {
        active,
        sequence,
        label,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan() -> Plan {
        Plan::new(&SCHEMA).unwrap()
    }
    fn literals(form: Form) {
        let p = plan();
        for (bytes, active, sequence, label) in [
            (&[1, 0, 0, 0, 0, 0, 0, 0][..], false, 0, ""),
            (
                &[1, 1, 0x78, 0x56, 0x34, 0x12, 4, 0, 65, 0, 0xc3, 0xa9][..],
                true,
                0x12345678,
                "A\0é",
            ),
        ] {
            assert_eq!(
                decode(form, bytes, &p),
                Ok(Record {
                    active,
                    sequence,
                    label: label.into()
                }),
                "literal {form:?}"
            );
        }
        let max: &[u8] = b"\x01\x01\xff\xff\xff\xff\x20\x0012345678901234567890123456789012";
        assert_eq!(
            decode(form, max, &p),
            Ok(Record {
                active: true,
                sequence: u32::MAX,
                label: "12345678901234567890123456789012".into()
            })
        );
    }
    fn malformed(form: Form) {
        // A literal plan lets rejection tests run against decoder stubs independently.
        let p = Plan {
            offsets: [0, 1, 2, 6, 8],
        };
        let good = [1, 0, 0, 0, 0, 0, 0, 0];
        for end in 0..8 {
            assert!(
                decode(form, &good[..end], &p).is_err(),
                "truncated header {form:?} {end}"
            );
        }
        for bytes in [
            &[2, 0, 0, 0, 0, 0, 0, 0][..],                   // unsupported version
            &[1, 2, 0, 0, 0, 0, 0, 0][..],                   // bool must not coerce
            &[1, 0, 0, 0, 0, 0, 1, 0][..],                   // missing body
            &[1, 0, 0, 0, 0, 0, 0, 0, 65][..],               // trailing data
            &[1, 0, 0, 0, 0, 0, 33, 0][..],                  // above bounded length
            &[1, 0, 0, 0, 0, 0, 0, 1][..],                   // endian-sensitive length
            &[1, 0, 0, 0, 0, 0, 2, 0, 0xc0, 0x80][..],       // overlong UTF-8
            &[1, 0, 0, 0, 0, 0, 3, 0, 0xed, 0xa0, 0x80][..], // surrogate
            &[1, 0, 0, 0, 0, 0, 1, 0, 0xc3][..],             // partial scalar
        ] {
            assert!(
                decode(form, bytes, &p).is_err(),
                "malformed {form:?} {bytes:?}"
            );
        }
    }
    #[test]
    fn literal_manual() {
        literals(Form::Manual);
    }
    #[test]
    fn literal_schema() {
        literals(Form::PerMessage);
    }
    #[test]
    fn literal_plan() {
        literals(Form::Cached);
    }
    #[test]
    fn malformed_manual() {
        malformed(Form::Manual);
    }
    #[test]
    fn malformed_schema() {
        malformed(Form::PerMessage);
    }
    #[test]
    fn malformed_plan() {
        malformed(Form::Cached);
    }
    #[test]
    fn reordered_layout() {
        let p = Plan::new(&[
            Field::Sequence,
            Field::Length,
            Field::Active,
            Field::Version,
            Field::Label,
        ])
        .unwrap();
        assert_eq!(
            decode(Form::Cached, &[0x78, 0x56, 0x34, 0x12, 1, 0, 1, 1, 90], &p),
            Ok(Record {
                active: true,
                sequence: 0x12345678,
                label: "Z".into()
            })
        );
    }
    #[test]
    fn rejected_schemas() {
        for schema in [
            vec![],
            vec![Field::Version, Field::Active, Field::Sequence, Field::Label],
            vec![
                Field::Version,
                Field::Active,
                Field::Sequence,
                Field::Length,
                Field::Length,
            ],
            vec![
                Field::Version,
                Field::Active,
                Field::Label,
                Field::Sequence,
                Field::Length,
            ],
        ] {
            assert!(matches!(Plan::new(&schema), Err(Error::Schema)));
        }
    }
    #[test]
    fn owned_copy_survives_input_reuse() {
        for form in [Form::Manual, Form::PerMessage, Form::Cached] {
            let mut bytes = vec![1, 0, 0, 0, 0, 0, 1, 0, 65];
            let record = decode(form, &bytes, &plan()).unwrap();
            bytes.fill(0xff);
            assert_eq!(record.label, "A");
        }
    }
    #[test]
    fn allocator_counter_self_check() {
        admission_alloc::self_check();
    }
}

fn main() {
    admission_alloc::self_check();
    let plan = Plan::new(&SCHEMA).unwrap();
    println!("PLAN_BYTES {}", std::mem::size_of::<Plan>());
    const COUNT: u64 = 50_000;
    for round in 0..6 {
        let base = admission_alloc::reset();
        let started = Instant::now();
        for _ in 0..100_000 {
            black_box(Plan::new(black_box(&SCHEMA)).unwrap());
        }
        let ns = started.elapsed().as_nanos();
        let usage = admission_alloc::snapshot(base);
        assert_eq!(usage, [0, 0, 0]);
        println!(
            "SETUP round={round} count=100000 ns={ns} requested={} peak={} residual={}",
            usage[0], usage[1], usage[2]
        );
        for length in [0u8, 8, 32] {
            let mut bytes = vec![1, 1, 42, 0, 0, 0, length, 0];
            bytes.resize(8 + length as usize, b'x');
            let forms = [Form::Manual, Form::PerMessage, Form::Cached];
            for index in 0..3 {
                let form = forms[(index + round) % 3];
                let base = admission_alloc::reset();
                let started = Instant::now();
                let mut checksum = 0u64;
                for _ in 0..COUNT {
                    let record =
                        decode(black_box(form), black_box(&bytes), black_box(&plan)).unwrap();
                    checksum += u64::from(record.sequence)
                        + u64::from(record.active)
                        + record.label.len() as u64;
                    black_box(record);
                }
                let ns = started.elapsed().as_nanos();
                let usage = admission_alloc::snapshot(base);
                assert_eq!(checksum, (43 + u64::from(length)) * COUNT);
                assert_eq!(
                    usage,
                    [length as usize * COUNT as usize, length as usize, 0]
                );
                println!(
                    "CELL round={round} length={length} form={form:?} count={COUNT} ns={ns} requested={} peak={} residual={} checksum={checksum}",
                    usage[0], usage[1], usage[2]
                );
            }
        }
    }
}
