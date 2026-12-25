use std::collections::BTreeMap;

use crate::{RuntimeValue, TargetPointerWidth, required_target, value_nodes};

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
        // Consecutive siblings share a depth, even when their payloads differ.
        let mut run_depth = start;
        let mut run_len = 0_usize;
        for (value, depth, byte_children) in value_nodes(root) {
            facts.elements = facts
                .elements
                .and_then(|count| count.checked_add(1)?.checked_add(byte_children));
            let depth = start + depth;
            if depth != run_depth {
                *facts.depths.entry(run_depth).or_default() += run_len;
                run_depth = depth;
                run_len = 0;
            }
            run_len += 1;
            if byte_children != 0 {
                *facts.depths.entry(depth + 1).or_default() += byte_children;
            }
            match required_target(value) {
                Some(TargetPointerWidth::W32) => facts.invalid64 += 1,
                Some(TargetPointerWidth::W64) => facts.invalid32 += 1,
                None => {}
            }
            let bytes = match value {
                RuntimeValue::Array(_) => byte_children,
                RuntimeValue::Tuple(_)
                | RuntimeValue::Record { .. }
                | RuntimeValue::Variant { .. }
                | RuntimeValue::Unit => 0,
                RuntimeValue::Bool(_) => 1,
                RuntimeValue::Character(_) | RuntimeValue::Float32(_) => 4,
                RuntimeValue::Float64(_) => 8,
                RuntimeValue::Signed { width, .. } | RuntimeValue::Unsigned { width, .. } => {
                    usize::from(width.bits() / 8)
                }
                RuntimeValue::Text(text) => {
                    facts.affine += 1;
                    text.len()
                }
                RuntimeValue::Function { target, .. } => {
                    facts.affine += 1;
                    usize::from(target.bits() / 8)
                }
                RuntimeValue::LogicalBox { value, .. } => {
                    facts.affine += 1;
                    let size = value.size();
                    facts.invalid32 += usize::from(size.wide);
                    facts.invalid64 += usize::from(size.narrow);
                    // Its deepest element stands for everything inside.
                    let (bytes, elements, inner) = size.shape.unwrap_or_default();
                    *facts.depths.entry(depth + inner).or_default() += 1;
                    let total = facts.elements.and_then(|count| count.checked_add(elements));
                    facts.elements = total.filter(|_| size.shape.is_some());
                    bytes
                }
            };
            facts.bytes = facts.bytes.and_then(|count| count.checked_add(bytes));
        }
        *facts.depths.entry(run_depth).or_default() += run_len;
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
    fn separated_runs_at_the_same_depth_survive_subtree_replacement() {
        let byte = RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 255,
        };
        let bytes = |n| RuntimeValue::Array(vec![byte.clone(); n].into());
        let root = RuntimeValue::Tuple(vec![bytes(4096), bytes(3)].into());
        // Subtree starting at depth two: tuple, two arrays and 4099 leaves at depth four.
        let mut facts = ValueFacts::at_depth(&root, 2);
        assert_eq!(facts.shape(), Some((4099, 4102, 4)));
        let RuntimeValue::Tuple(fields) = &root else {
            unreachable!()
        };
        facts.replace(&fields[0], &RuntimeValue::Unit, 3);
        assert_eq!(facts.shape(), Some((3, 6, 4)));
        facts.replace(&fields[1], &RuntimeValue::Unit, 3);
        assert_eq!(facts.shape(), Some((0, 3, 3)));
    }

    #[test]
    fn mixed_run_keeps_width_and_affinity_facts_for_every_slot() {
        let unsigned = |width, value| RuntimeValue::Unsigned { width, value };
        // Raw metadata records widths, not a proof of integer range or admissibility.
        let mut slots = vec![unsigned(IntegerWidth::W8, 0); 32];
        slots.extend([
            unsigned(IntegerWidth::W8, 256),
            unsigned(IntegerWidth::Pointer32, 1),
            RuntimeValue::Text("xy".into()),
            unsigned(IntegerWidth::Pointer64, 1),
        ]);
        let root = RuntimeValue::Array(slots.into());
        let mut facts = ValueFacts::new(&root);
        assert_eq!(facts.shape(), Some((47, 37, 2)));
        assert!(facts.is_affine());
        assert!(!facts.valid(TargetPointerWidth::W32));
        assert!(!facts.valid(TargetPointerWidth::W64));
        let RuntimeValue::Array(slots) = &root else {
            unreachable!()
        };
        facts.replace(&slots[35], &RuntimeValue::Unit, 2);
        assert_eq!(facts.shape(), Some((39, 37, 2)));
        assert!(facts.valid(TargetPointerWidth::W32));
        assert!(!facts.valid(TargetPointerWidth::W64));
        assert!(facts.is_affine());
    }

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
