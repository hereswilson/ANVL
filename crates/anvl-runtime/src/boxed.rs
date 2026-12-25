use std::{fmt, ops::Deref, sync::Arc};

use crate::{RuntimeValue, TargetPointerWidth, ValueFacts};

/// What a `Box` holds, with its size. A program replaces the content of a box as
/// a whole, so copies of a value can share it. Lists and trees are made of
/// boxes, and measuring or copying all of one at every use would make a program
/// slower with everything it stores. Sharing never changes what is charged.
#[derive(Clone)]
pub struct Boxed(Arc<Content>);

struct Content {
    value: RuntimeValue,
    size: BoxSize,
}

/// Totals over everything inside a box, boxes further in included.
#[derive(Clone, Copy, Debug)]
pub struct BoxSize {
    /// Bytes, elements and depth, or `None` if a total does not fit.
    pub shape: Option<(usize, usize, usize)>,
    /// Whether something inside belongs to a 32-bit or a 64-bit target.
    pub narrow: bool,
    pub wide: bool,
}

impl BoxSize {
    pub const fn valid(&self, target: TargetPointerWidth) -> bool {
        match target {
            TargetPointerWidth::W32 => !self.wide,
            TargetPointerWidth::W64 => !self.narrow,
        }
    }
}

impl Boxed {
    pub fn new(value: RuntimeValue) -> Self {
        // Boxes inside this one already know their size.
        let facts = ValueFacts::new(&value);
        let size = BoxSize {
            shape: facts.shape(),
            narrow: !facts.valid(TargetPointerWidth::W64),
            wide: !facts.valid(TargetPointerWidth::W32),
        };
        Self(Arc::new(Content { value, size }))
    }

    pub fn size(&self) -> BoxSize {
        self.0.size
    }

    pub fn into_inner(self) -> RuntimeValue {
        match Arc::try_unwrap(self.0) {
            Ok(content) => content.value,
            Err(shared) => shared.value.clone(),
        }
    }
}

impl Deref for Boxed {
    type Target = RuntimeValue;

    fn deref(&self) -> &RuntimeValue {
        &self.0.value
    }
}

impl AsRef<RuntimeValue> for Boxed {
    fn as_ref(&self) -> &RuntimeValue {
        self
    }
}

impl fmt::Debug for Boxed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.value.fmt(formatter)
    }
}

impl PartialEq for Boxed {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.value == other.0.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IntegerWidth;

    /// Bytes, elements, depth, and whether anything belongs to a 32-bit or a
    /// 64-bit target. Goes through every box, so it shares nothing with `BoxSize`.
    fn walk(value: &RuntimeValue) -> (usize, usize, usize, bool, bool) {
        let mut wide = false;
        let mut narrow = false;
        let (own, children): (usize, Vec<&RuntimeValue>) = match value {
            RuntimeValue::Unit => (0, vec![]),
            RuntimeValue::Text(text) => (text.len(), vec![]),
            RuntimeValue::Unsigned { width, .. } => {
                narrow = *width == IntegerWidth::Pointer32;
                wide = *width == IntegerWidth::Pointer64;
                (usize::from(width.bits() / 8), vec![])
            }
            RuntimeValue::Tuple(values) | RuntimeValue::Array(values) => {
                (0, values.iter().collect())
            }
            RuntimeValue::LogicalBox { value, .. } => (0, vec![value]),
            other => unreachable!("{other:?}"),
        };
        children.into_iter().map(walk).fold(
            (own, 1, 1, narrow, wide),
            |(bytes, elements, depth, narrow, wide), child| {
                (
                    bytes + child.0,
                    elements + child.1,
                    depth.max(child.2 + 1),
                    narrow | child.3,
                    wide | child.4,
                )
            },
        )
    }

    struct Random(u64);

    impl Random {
        fn below(&mut self, limit: u64) -> u64 {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005) + 1;
            (self.0 >> 33) % limit
        }

        fn value(&mut self, depth: u32) -> RuntimeValue {
            let unsigned = |width, value| RuntimeValue::Unsigned { width, value };
            let kind = self.below(if depth == 0 { 5 } else { 11 });
            let count = self.below(4);
            match kind {
                0 => RuntimeValue::Unit,
                1 => RuntimeValue::Text("x".repeat(count as usize).into()),
                2 => unsigned(IntegerWidth::W8, 7),
                3 if self.below(6) == 0 => unsigned(IntegerWidth::Pointer32, 1),
                3 if self.below(6) == 0 => unsigned(IntegerWidth::Pointer64, 1),
                3 | 4 => unsigned(IntegerWidth::W32, 9),
                5 => RuntimeValue::Array(vec![unsigned(IntegerWidth::W8, 1); 5].into()),
                6 | 7 => RuntimeValue::Tuple((0..count).map(|_| self.value(depth - 1)).collect()),
                _ => RuntimeValue::LogicalBox {
                    allocation_ordinal: count,
                    value: Boxed::new(self.value(depth - 1)),
                },
            }
        }
    }

    fn check(value: &RuntimeValue, facts: &ValueFacts) {
        let (bytes, elements, depth, narrow, wide) = walk(value);
        assert_eq!(facts.shape(), Some((bytes, elements, depth)), "{value:?}");
        assert_eq!(facts.valid(TargetPointerWidth::W64), !narrow, "{value:?}");
        assert_eq!(facts.valid(TargetPointerWidth::W32), !wide, "{value:?}");
        let shape = value.checked_shape().unwrap();
        assert_eq!(
            (shape.bytes, shape.elements, shape.maximum_depth),
            (bytes, elements, depth),
            "{value:?}"
        );
        for (target, fits) in [
            (TargetPointerWidth::W64, !narrow),
            (TargetPointerWidth::W32, !wide),
        ] {
            assert_eq!(value.checked_shape_for(Some(target)).is_ok(), fits);
            assert_eq!(crate::runtime_value_matches_target(value, target), fits);
        }
    }

    #[test]
    fn a_remembered_size_equals_a_walk_through_every_box() {
        let mut random = Random(11);
        let mut boxes = 0;
        for _ in 0..3000 {
            let mut fields = (0..3).map(|_| random.value(6)).collect::<Vec<_>>();
            let whole = |fields: &[RuntimeValue]| RuntimeValue::Tuple(fields.into());
            let mut facts = ValueFacts::new(&whole(&fields));
            check(&whole(&fields), &facts);
            // Replacing one element changes only what that element counted for.
            let next = random.value(6);
            let place = random.below(3) as usize;
            facts.replace(&fields[place], &next, 2);
            fields[place] = next;
            check(&whole(&fields), &facts);
            boxes += usize::from(format!("{fields:?}").contains("LogicalBox"));
        }
        assert!(boxes > 1000, "{boxes}");
    }

    #[test]
    fn copies_share_the_content_until_one_is_opened() {
        let list = (0..3).fold(RuntimeValue::Unit, |rest, ordinal| {
            RuntimeValue::Tuple(
                vec![
                    RuntimeValue::Text("item".into()),
                    RuntimeValue::LogicalBox {
                        allocation_ordinal: ordinal,
                        value: Boxed::new(rest),
                    },
                ]
                .into(),
            )
        });
        let tail = |value: &RuntimeValue| {
            let RuntimeValue::Tuple(fields) = value else {
                unreachable!()
            };
            let RuntimeValue::LogicalBox { value, .. } = &fields[1] else {
                unreachable!()
            };
            value.clone()
        };
        let copy = list.clone();
        assert!(std::ptr::eq(&*tail(&list), &*tail(&copy)));
        assert_eq!(list, copy);
        // Opening a shared box leaves the other copy whole.
        let opened = tail(&copy).into_inner();
        drop(copy);
        assert_eq!(opened, *tail(&list));
        assert_eq!(walk(&list).1, 3 * 3 + 1);
    }
}
