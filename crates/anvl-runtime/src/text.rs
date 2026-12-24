use std::cell::Cell;

use super::{InvalidInput, RuntimeValue, TargetPointerWidth, TextQuery, query_text};

/// One immutable interpreter value. The position is never part of the public
/// runtime value, the allocation transcript or its logical resource charges.
#[derive(Clone, Debug)]
pub struct TextSnapshot {
    value: RuntimeValue,
    // Scalar index and byte offset of the last hit (or the end marker).
    position: Cell<(usize, usize)>,
    #[cfg(test)]
    decoded: Cell<usize>,
}

impl TextSnapshot {
    pub fn new(text: Box<str>) -> Self {
        Self {
            value: RuntimeValue::Text(text),
            position: Cell::new((0, 0)),
            #[cfg(test)]
            decoded: Cell::new(0),
        }
    }

    pub fn as_str(&self) -> &str {
        let RuntimeValue::Text(text) = &self.value else {
            unreachable!()
        };
        text
    }

    pub fn value(&self) -> &RuntimeValue {
        &self.value
    }

    pub(super) fn into_value(self) -> RuntimeValue {
        self.value
    }

    pub fn query(
        &self,
        operation: &TextQuery,
        index: Option<&RuntimeValue>,
        target: TargetPointerWidth,
    ) -> Result<RuntimeValue, InvalidInput> {
        query_text(operation, self.as_str(), index, target, |i| {
            self.scalar_at(i)
        })
    }

    pub fn scalar_at(&self, index: usize) -> Option<char> {
        let text = self.as_str();
        let (mut ordinal, mut start) = self.position.get();
        if index < ordinal {
            let steps = ordinal - index;
            if steps < index {
                // Nearer than the start of the text, as in a scanner lookback.
                let (offset, scalar) = text[..start].char_indices().rev().nth(steps - 1)?;
                #[cfg(test)]
                self.decoded.set(self.decoded.get() + steps);
                self.position.set((index, offset));
                return Some(scalar);
            }
            (ordinal, start) = (0, 0);
        }
        for (offset, scalar) in text[start..].char_indices() {
            #[cfg(test)]
            self.decoded.set(self.decoded.get() + 1);
            if ordinal == index {
                self.position.set((ordinal, start + offset));
                return Some(scalar);
            }
            ordinal += 1;
        }
        self.position.set((ordinal, text.len()));
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_queries_do_linear_work_including_a_final_miss() {
        let text = TextSnapshot::new("aé水🦀".repeat(128).into());
        let expected = ['a', 'é', '水', '🦀'];
        for i in 0..512 {
            assert_eq!(text.scalar_at(i), Some(expected[i % 4]));
        }
        assert_eq!(text.scalar_at(512), None);
        assert!(text.decoded.get() <= 1024, "rescan of UTF-8 prefixes");
        assert_eq!(text.scalar_at(usize::MAX), None);
        assert_eq!(text.scalar_at(2), Some('水'));
    }

    #[test]
    fn backward_queries_match_every_position_and_decode_the_shorter_side() {
        let chars = ['a', 'é', '水', '🦀', '\0', 'e', '\u{301}'];
        let text = TextSnapshot::new(chars.iter().cycle().take(70).collect::<String>().into());
        let expected = |i: usize| (i < 70).then(|| chars[i % 7]);
        for from in 0..72 {
            for to in (0..72).chain([usize::MAX]) {
                assert_eq!(text.scalar_at(from), expected(from));
                assert_eq!(text.scalar_at(to), expected(to), "{from} -> {to}");
            }
        }

        // Return to the start of a five-scalar word after reading past it,
        // as the bootstrap scanner does for each keyword candidate.
        for n in [128, 256, 512] {
            let text = TextSnapshot::new("const ".repeat(n).into());
            for word in 0..n {
                assert_eq!(text.scalar_at(6 * word + 5), Some(' '));
                for (i, c) in "const".chars().enumerate() {
                    assert_eq!(text.scalar_at(6 * word + i), Some(c));
                }
            }
            assert!(text.decoded.get() <= 24 * n, "{n}: {}", text.decoded.get());
        }
    }
}
