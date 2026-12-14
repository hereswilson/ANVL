//! Data only. Even a forged table cannot express an operation other than
//! consuming one scalar, updating three bits and incrementing a counter once.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum ScanField {
    Bytes,
    Scalars,
    Count,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ScanPlan {
    pub transitions: Vec<u8>,
    pub output: Vec<ScanField>,
}

impl ScanPlan {
    // Rows 0..128 are ASCII. Row 128 represents every other Unicode scalar.
    // Columns are the incoming flags. Bit 3 adds one to the count.
    pub fn valid(&self) -> bool {
        let states = self.transitions.len() / 129;
        matches!(states, 1 | 2 | 4 | 8)
            && self.transitions.len() == states * 129
            && (1..=8).contains(&self.output.len())
            && self
                .transitions
                .iter()
                .all(|&b| b < 16 && usize::from(b & 7) < states)
    }

    // The launcher admits at most 65,536 UTF-8 bytes. Both counters are
    // bounded by that length, independent of the contents of the table.
    pub fn evaluate(&self, text: &str) -> ([u8; 64], usize) {
        let states = self.transitions.len() / 129;
        let mut state = 0;
        let mut count = 0u64;
        let mut step = |class: usize| {
            let transition = self.transitions[class * states + state];
            state = usize::from(transition & 7);
            count += u64::from(transition >> 3);
        };
        let scalars = if text.is_ascii() {
            for b in text.bytes() {
                step(usize::from(b));
            }
            text.len()
        } else {
            let mut n = 0;
            for c in text.chars() {
                step((c as usize).min(128));
                n += 1;
            }
            n
        };
        let mut bytes = [0; 64];
        for (dest, field) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(&self.output) {
            let value = match field {
                ScanField::Bytes => text.len() as u64,
                ScanField::Scalars => scalars as u64,
                ScanField::Count => count,
            };
            dest.copy_from_slice(&value.to_le_bytes());
        }
        (bytes, self.output.len() * 8)
    }
}
