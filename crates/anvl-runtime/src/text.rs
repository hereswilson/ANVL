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

    /// The scalars from `start` up to `end`, if the text has that many.
    pub fn slice(&self, start: usize, end: usize) -> Option<&str> {
        // The end first. That leaves the position where the slice begins.
        let last = self.offset(end)?;
        let first = self.offset(start)?;
        self.as_str().get(first..last)
    }

    /// The byte offset of a scalar, or of the end just after the last one.
    fn offset(&self, index: usize) -> Option<usize> {
        let Some(before) = index.checked_sub(1) else {
            return Some(0);
        };
        let scalar = self.scalar_at(before)?;
        Some(self.position.get().1 + scalar.len_utf8())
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

/// The scalars of `text` from `start` up to `end`, if it has that many.
pub fn text_slice(text: &str, start: usize, end: usize) -> Option<&str> {
    let mut starts = text.char_indices().map(|(at, _)| at).chain([text.len()]);
    let count = end.checked_sub(start)?;
    let first = starts.nth(start)?;
    let last = match count.checked_sub(1) {
        Some(rest) => starts.nth(rest)?,
        None => first,
    };
    text.get(first..last)
}

/// The two positions of a slice, if they are of the right type. A position past
/// what this computer can count is past the end of every text.
pub fn slice_positions(
    start: &RuntimeValue,
    end: &RuntimeValue,
    target: TargetPointerWidth,
) -> Option<(usize, usize)> {
    let position = |value: &RuntimeValue| match value {
        RuntimeValue::Unsigned { width, value } if *width == target.usize_width() => {
            Some(usize::try_from(*value).unwrap_or(usize::MAX))
        }
        _ => None,
    };
    position(start).zip(position(end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_cost_locates_redundant_prefix_scans() {
        // Replay identifier and punctuation reads, including one scalar of lookahead.
        // This counts source decoding only, not the ANVL scanner or its XID table.
        fn replay(initial: char, line_bytes: usize, n: usize, restart: bool) -> (usize, usize) {
            let source: String = (1..=n).map(|i| format!("{initial}{i:03};\n")).collect();
            let text = TextSnapshot::new(source.into());
            let mut cursor = (0, 0);
            let mut offsets = 0;
            for row in 0..n {
                let name = format!("{initial}{:03}", row + 1);
                for (column, expected, lookahead) in [(0, name.as_str(), ';'), (4, ";", '\n')] {
                    let start = row * 6 + column;
                    // The fault recomputes each token's byte offset from the beginning
                    // instead of decoding only the disjoint run since the last token.
                    let before = text.decoded.get();
                    let (from, mut byte) = if restart { (0, 0) } else { cursor };
                    for i in from..start {
                        byte += text.scalar_at(i).unwrap().len_utf8();
                    }
                    offsets += text.decoded.get() - before;
                    cursor = (start, byte);

                    let want = row * line_bytes + if column == 0 { 0 } else { line_bytes - 2 };
                    assert_eq!(byte, want);
                    for (i, c) in expected.chars().chain([lookahead]).enumerate() {
                        assert_eq!(text.scalar_at(start + i), Some(c));
                    }
                }
            }
            assert_eq!(text.scalar_at(6 * n), None);
            (offsets, text.decoded.get() - offsets)
        }

        for (initial, line_bytes) in [('x', 6), ('π', 7)] {
            for restart in [false, true] {
                let costs = [128, 256, 512].map(|n| replay(initial, line_bytes, n, restart));
                for (site, [a, b, c], warn) in [
                    ("byte_offset", costs.map(|v| v.0), restart),
                    ("token_read", costs.map(|v| v.1), false),
                ] {
                    let over_3x = [b > 3 * a, c > 3 * b];
                    eprintln!(
                        "{initial} restart={restart} {site} decoded=[{a}, {b}, {c}] over_3x={over_3x:?}"
                    );
                    assert!(a > 0 && b > 0 && c > 0);
                    assert_eq!(over_3x, [warn; 2], "{initial} {restart} {site}");
                }
            }
        }
    }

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
    fn slices_copy_exactly_the_scalars_between_two_positions() {
        let chars = ['a', 'é', '水', '🦀', '\0', 'e', '\u{301}'];
        for length in [0, 1, 7, 63, 64, 65, 130] {
            let all = chars.iter().cycle().take(length).collect::<Vec<_>>();
            let text = all.iter().copied().collect::<String>();
            let snapshot = TextSnapshot::new(text.clone().into());
            for start in 0..length + 3 {
                for end in 0..length + 3 {
                    let wanted = (start <= end && end <= length)
                        .then(|| all[start..end].iter().copied().collect::<String>());
                    let wanted = wanted.as_deref();
                    assert_eq!(snapshot.slice(start, end), wanted, "{start}..{end}");
                    assert_eq!(text_slice(&text, start, end), wanted, "{start}..{end}");
                }
            }
            for (start, end) in [(0, usize::MAX), (usize::MAX, usize::MAX), (usize::MAX, 0)] {
                assert_eq!(snapshot.slice(start, end), None);
                assert_eq!(text_slice(&text, start, end), None);
            }
        }
        // Reading a word and then copying it stays near the word.
        for n in [128, 256, 512] {
            let text = TextSnapshot::new("conté ".repeat(n).into());
            for word in 0..n {
                for i in 0..6 {
                    assert!(text.scalar_at(6 * word + i).is_some());
                }
                assert_eq!(text.slice(6 * word, 6 * word + 5), Some("conté"));
            }
            assert!(text.decoded.get() <= 24 * n, "{n}: {}", text.decoded.get());
        }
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
