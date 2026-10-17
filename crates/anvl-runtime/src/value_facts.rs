use std::collections::BTreeMap;

use crate::{RuntimeValue, TargetPointerWidth, runtime_value_matches_target};

/// Version-local shape facts; physical sharing never contributes to charges.
#[derive(Clone, Debug, Default)]
pub struct ValueFacts {
    bytes: Option<usize>,
    elements: Option<usize>,
    depths: BTreeMap<usize, usize>,
    invalid32: usize,
    invalid64: usize,
    affine: usize,
}

impl ValueFacts {
    pub fn new(value: &RuntimeValue) -> Self {
        Self::at_depth(value, 1)
    }

    fn at_depth(root: &RuntimeValue, start: usize) -> Self {
        let mut facts = Self {
            bytes: Some(0),
            elements: Some(0),
            ..Self::default()
        };
        let mut pending = vec![(root, start)];
        while let Some((value, depth)) = pending.pop() {
            facts.elements = facts.elements.and_then(|count| count.checked_add(1));
            *facts.depths.entry(depth).or_default() += 1;
            let bytes = match value {
                RuntimeValue::Tuple(values) | RuntimeValue::Array(values) => {
                    pending.extend(values.iter().map(|value| (value, depth + 1)));
                    0
                }
                RuntimeValue::Record { fields, .. } => {
                    pending.extend(fields.iter().map(|value| (value, depth + 1)));
                    0
                }
                RuntimeValue::Variant { payload, .. } => {
                    if let Some(value) = payload {
                        pending.push((value, depth + 1));
                    }
                    0
                }
                RuntimeValue::LogicalBox { value, .. } => {
                    facts.affine += 1;
                    pending.push((value, depth + 1));
                    0
                }
                value => {
                    facts.invalid32 += usize::from(!runtime_value_matches_target(
                        value,
                        TargetPointerWidth::W32,
                    ));
                    facts.invalid64 += usize::from(!runtime_value_matches_target(
                        value,
                        TargetPointerWidth::W64,
                    ));
                    match value {
                        RuntimeValue::Unit => 0,
                        RuntimeValue::Bool(_) => 1,
                        RuntimeValue::Character(_) | RuntimeValue::Float32(_) => 4,
                        RuntimeValue::Float64(_) => 8,
                        RuntimeValue::Signed { width, .. }
                        | RuntimeValue::Unsigned { width, .. } => usize::from(width.bits() / 8),
                        RuntimeValue::Text(text) => {
                            facts.affine += 1;
                            text.len()
                        }
                        RuntimeValue::Function { target, .. } => {
                            facts.affine += 1;
                            usize::from(target.bits() / 8)
                        }
                        _ => unreachable!(),
                    }
                }
            };
            facts.bytes = facts.bytes.and_then(|count| count.checked_add(bytes));
        }
        facts
    }

    pub fn shape(&self) -> Option<(usize, usize, usize)> {
        Some((
            self.bytes?,
            self.elements?,
            *self.depths.last_key_value()?.0,
        ))
    }

    pub fn valid(&self, target: TargetPointerWidth) -> bool {
        match target {
            TargetPointerWidth::W32 => self.invalid32 == 0,
            TargetPointerWidth::W64 => self.invalid64 == 0,
        }
    }

    pub fn is_affine(&self) -> bool {
        self.affine != 0
    }

    /// Visit only the replaced subtree. A scalar element update is constant work.
    pub fn replace(&mut self, old: &RuntimeValue, new: &RuntimeValue, depth: usize) {
        let old = Self::at_depth(old, depth);
        let new = Self::at_depth(new, depth);
        self.bytes = self
            .bytes
            .zip(old.bytes)
            .zip(new.bytes)
            .and_then(|((total, old), new)| total.checked_sub(old)?.checked_add(new));
        self.elements = self
            .elements
            .zip(old.elements)
            .zip(new.elements)
            .and_then(|((total, old), new)| total.checked_sub(old)?.checked_add(new));
        self.invalid32 = self.invalid32 - old.invalid32 + new.invalid32;
        self.invalid64 = self.invalid64 - old.invalid64 + new.invalid64;
        self.affine = self.affine - old.affine + new.affine;
        for (depth, count) in old.depths {
            let remaining = self.depths[&depth] - count;
            if remaining == 0 {
                self.depths.remove(&depth);
            } else {
                self.depths.insert(depth, remaining);
            }
        }
        for (depth, count) in new.depths {
            *self.depths.entry(depth).or_default() += count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IntegerWidth;

    #[test]
    fn replacing_the_deepest_or_invalid_element_updates_every_fact() {
        let pointer = RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer64,
            value: 1,
        };
        let text = RuntimeValue::Text("abc".into());
        let mut value = RuntimeValue::Array(
            vec![
                RuntimeValue::Array(vec![pointer.clone()].into()),
                text.clone(),
            ]
            .into(),
        );
        let mut facts = ValueFacts::new(&value);
        assert_eq!(facts.shape(), Some((11, 4, 3)));
        assert!(!facts.valid(TargetPointerWidth::W32));
        assert!(facts.valid(TargetPointerWidth::W64) && facts.is_affine());
        let RuntimeValue::Array(values) = &mut value else {
            unreachable!()
        };
        facts.replace(&values[0], &RuntimeValue::Bool(true), 2);
        values[0] = RuntimeValue::Bool(true);
        facts.replace(&values[1], &RuntimeValue::Unit, 2);
        values[1] = RuntimeValue::Unit;
        assert_eq!(facts.shape(), Some((1, 3, 2)));
        assert!(facts.valid(TargetPointerWidth::W32) && !facts.is_affine());
        let independent = value.checked_shape().unwrap();
        assert_eq!(
            facts.shape(),
            Some((
                independent.bytes,
                independent.elements,
                independent.maximum_depth
            ))
        );
    }
}
