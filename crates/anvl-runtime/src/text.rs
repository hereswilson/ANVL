use std::cell::{Cell, OnceCell, RefCell};

use super::{InvalidInput, RuntimeValue, TargetPointerWidth, TextQuery, query_text};

/// A mark is kept for every scalar at a multiple of this position.
const STRIDE: usize = 64;

/// One immutable interpreter value. The position and the marks are never part
/// of the public runtime value, the allocation transcript or its logical
/// resource charges.
#[derive(Clone, Debug)]
pub struct TextSnapshot {
    value: RuntimeValue,
    // Scalar index and byte offset of the last hit (or the end marker).
    position: Cell<(usize, usize)>,
    // Byte offsets of scalars 0, 64, 128 and so on, up to the furthest jump.
    // Reading in order never makes any.
    marks: OnceCell<Box<RefCell<Vec<u32>>>>,
    #[cfg(test)]
    decoded: Cell<usize>,
}

impl TextSnapshot {
    pub fn new(text: Box<str>) -> Self {
        Self {
            value: RuntimeValue::Text(text),
            position: Cell::new((0, 0)),
            marks: OnceCell::new(),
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
        if index.abs_diff(ordinal) > STRIDE {
            (ordinal, start) = self.last_mark(index);
        } else if index < ordinal {
            // A short way back, as in a scanner lookback.
            let steps = ordinal - index;
            let (offset, scalar) = text[..start].char_indices().rev().nth(steps - 1)?;
            #[cfg(test)]
            self.decoded.set(self.decoded.get() + steps);
            self.position.set((index, offset));
            return Some(scalar);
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

    /// The last marked scalar at or before `index`, and its byte offset. Adds
    /// the marks up to there, unless the text ends first.
    fn last_mark(&self, index: usize) -> (usize, usize) {
        let text = self.as_str();
        let marks = self.marks.get_or_init(|| Box::new(RefCell::new(vec![0])));
        let mut marks = marks.borrow_mut();
        let page = index / STRIDE;
        while marks.len() <= page {
            let last = marks[marks.len() - 1] as usize;
            let Some((offset, _)) = text[last..].char_indices().nth(STRIDE) else {
                break;
            };
            #[cfg(test)]
            self.decoded.set(self.decoded.get() + STRIDE);
            // A text past 4 GiB keeps its first marks and walks from there.
            let Ok(offset) = u32::try_from(last + offset) else {
                break;
            };
            marks.push(offset);
        }
        let page = page.min(marks.len() - 1);
        (page * STRIDE, marks[page] as usize)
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

        // Every read far from the last one starts at a mark, so it decodes at
        // most 64 scalars. The first jumps also place the marks, once each.
        let chars = ['a', 'é', '水', '🦀', '\0', 'e', '\u{301}'];
        for length in [0, 1, 63, 64, 65, 127, 128, 129, 1000, 4096] {
            let text = chars.iter().cycle().take(length).collect::<String>();
            let text = TextSnapshot::new(text.into());
            let mut at = 0;
            for _ in 0..3000 {
                at = (at * 1021 + 617) % (length + 70);
                assert_eq!(text.scalar_at(at), (at < length).then(|| chars[at % 7]));
            }
            assert!(text.decoded.get() <= 3000 * 65 + length, "{length}");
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
