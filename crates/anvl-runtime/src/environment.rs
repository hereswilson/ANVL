//! Own the mutation boundary so cached metadata cannot outlive its value version.
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
};

use super::{
    BinderId, InvalidInput, RuntimeValue, TargetPointerWidth, TextSnapshot, ValueFacts,
    ValueProjection, ValueShape, runtime_value_is_affine, runtime_value_matches_target,
};

/// Private snapshots; public runtime values remain owned and independently mutable.
#[derive(Clone, Debug)]
pub(super) enum StoredValue {
    Owned(RuntimeValue, Option<Box<ValueFacts>>),
    Shared(Rc<SharedValue>),
    Text(Rc<TextSnapshot>),
}

/// Facts belong to this payload, not its current caller/callee binder. No budget,
/// nominal admission or authority decision is retained here.
#[derive(Clone, Debug)]
pub(super) struct SharedValue {
    value: RuntimeValue,
    checked: Cell<Option<(TargetPointerWidth, ValueShape)>>,
    affine: Cell<Option<bool>>,
    facts: RefCell<Option<ValueFacts>>,
}

impl SharedValue {
    fn checked_shape(&self, target: TargetPointerWidth) -> Result<ValueShape, InvalidInput> {
        if let Some(facts) = self.facts.borrow().as_ref() {
            if !facts.valid(target) {
                return Err(InvalidInput::TypeMismatch);
            }
            let (bytes, elements, maximum_depth) =
                facts.shape().ok_or(InvalidInput::ValueSizeOverflow)?;
            return Ok(ValueShape {
                bytes,
                elements,
                maximum_depth,
            });
        }
        if let Some((cached_target, shape)) = self.checked.get()
            && cached_target == target
        {
            return Ok(shape);
        }
        if !runtime_value_matches_target(&self.value, target) {
            return Err(InvalidInput::TypeMismatch);
        }
        let shape = self
            .value
            .checked_shape()
            .ok_or(InvalidInput::ValueSizeOverflow)?;
        self.checked.set(Some((target, shape)));
        Ok(shape)
    }

    fn is_affine(&self) -> bool {
        if let Some(affine) = self.affine.get() {
            return affine;
        }
        let affine = self.facts.borrow().as_ref().map_or_else(
            || runtime_value_is_affine(&self.value),
            ValueFacts::is_affine,
        );
        self.affine.set(Some(affine));
        affine
    }
}

impl From<RuntimeValue> for StoredValue {
    fn from(value: RuntimeValue) -> Self {
        let facts = matches!(
            value,
            RuntimeValue::Array(_) | RuntimeValue::Tuple(_) | RuntimeValue::Record { .. }
        )
        .then(|| Box::new(ValueFacts::new(&value)));
        Self::Owned(value, facts)
    }
}

impl StoredValue {
    pub(super) fn value(&self) -> &RuntimeValue {
        match self {
            Self::Owned(value, _) => value,
            Self::Shared(value) => &value.value,
            Self::Text(text) => text.value(),
        }
    }

    pub(super) fn into_owned(self) -> RuntimeValue {
        match self {
            Self::Owned(value, _) => value,
            Self::Shared(value) => Rc::unwrap_or_clone(value).value,
            Self::Text(text) => Rc::unwrap_or_clone(text).into_value(),
        }
    }
}

#[derive(Default)]
struct Bindings<'graph> {
    keys: &'graph [BinderId],
    slots: Vec<Option<StoredValue>>,
    occupied: usize,
    overflow: BTreeMap<BinderId, StoredValue>,
}

impl Bindings<'_> {
    // Generic binding operations resolve the same key as the prepared sites.
    // An unprepared key or a slot beyond the local cap uses the original map.
    fn index(&self, binder: &BinderId) -> usize {
        self.keys.binary_search(binder).unwrap_or(usize::MAX)
    }

    fn get(&self, binder: &BinderId, slot: usize) -> Option<&StoredValue> {
        match self.slots.get(slot) {
            Some(value) => value.as_ref(),
            None => self.overflow.get(binder),
        }
    }

    fn get_mut(&mut self, binder: &BinderId, slot: usize) -> Option<&mut StoredValue> {
        match self.slots.get_mut(slot) {
            Some(value) => value.as_mut(),
            None => self.overflow.get_mut(binder),
        }
    }
}

#[derive(Default)]
pub(super) struct Environment<'graph> {
    values: Bindings<'graph>,
    // ponytail: retain one entry for owned values; shared values carry their own
    // bounded facts. No per-binding map or allocation for scalar locals.
    indexed: Option<(BinderId, TargetPointerWidth, ValueShape)>,
    array_write_copies: u64,
}

impl<'graph> Environment<'graph> {
    pub(super) fn new(keys: &'graph [BinderId], limit: usize) -> Self {
        Self {
            values: Bindings {
                keys: &keys[..keys.len().min(limit)],
                ..Bindings::default()
            },
            ..Self::default()
        }
    }

    pub(super) fn array_write_copies(&self) -> u64 {
        self.array_write_copies
    }
    pub(super) fn get(&self, binder: &BinderId) -> Option<&RuntimeValue> {
        self.get_at(binder, self.values.index(binder))
    }

    pub(super) fn get_at(&self, binder: &BinderId, slot: usize) -> Option<&RuntimeValue> {
        self.values.get(binder, slot).map(StoredValue::value)
    }

    pub(super) fn assign(&mut self, binder: &BinderId, slot: usize, value: &RuntimeValue) -> bool {
        let Some(stored) = self.values.get_mut(binder, slot) else {
            return false;
        };
        *stored = value.clone().into();
        self.invalidate(binder);
        true
    }

    pub(super) fn is_affine(&self, binder: &BinderId) -> Option<bool> {
        self.is_affine_at(binder, self.values.index(binder))
    }

    pub(super) fn is_affine_at(&self, binder: &BinderId, slot: usize) -> Option<bool> {
        self.values.get(binder, slot).map(|value| match value {
            StoredValue::Owned(_, Some(facts)) => facts.is_affine(),
            StoredValue::Owned(value, None) => runtime_value_is_affine(value),
            StoredValue::Shared(value) => value.is_affine(),
            StoredValue::Text(_) => true,
        })
    }

    pub(super) fn len(&self) -> usize {
        self.values.occupied + self.values.overflow.len()
    }

    pub(super) fn values(&self) -> impl Iterator<Item = &RuntimeValue> {
        self.values
            .slots
            .iter()
            .flatten()
            .chain(self.values.overflow.values())
            .map(StoredValue::value)
    }

    pub(super) fn insert(
        &mut self,
        binder: BinderId,
        value: impl Into<StoredValue>,
    ) -> Option<StoredValue> {
        self.invalidate(&binder);
        let index = self.values.index(&binder);
        let len = self.values.slots.len();
        if index >= len && index < self.values.keys.len() {
            // A high first slot still needs its prefix, but dormant graphs allocate none.
            let end = (index + 1)
                .max(len.saturating_mul(2))
                .min(self.values.keys.len());
            if self.values.slots.try_reserve_exact(end - len).is_ok() {
                self.values.slots.resize_with(end, || None);
            } else {
                // Keep the suffix in overflow permanently so growth cannot hide a binding.
                self.values.keys = &self.values.keys[..len];
            }
        }
        let Some(slot) = self.values.slots.get_mut(index) else {
            return self.values.overflow.insert(binder, value.into());
        };
        let previous = slot.replace(value.into());
        self.values.occupied += usize::from(previous.is_none());
        previous
    }

    pub(super) fn remove(&mut self, binder: &BinderId) -> Option<StoredValue> {
        self.invalidate(binder);
        let index = self.values.index(binder);
        let Some(slot) = self.values.slots.get_mut(index) else {
            return self.values.overflow.remove(binder);
        };
        let value = slot.take()?;
        self.values.occupied -= 1;
        Some(value)
    }

    #[cfg(test)]
    pub(super) fn get_mut(&mut self, binder: &BinderId) -> Option<&mut RuntimeValue> {
        // Invalidate before exposing any mutable reference, even a failed write.
        self.invalidate(binder);
        let slot = self.values.get_mut(binder, self.values.index(binder))?;
        if let StoredValue::Text(text) = slot {
            *slot = StoredValue::Owned(text.value().clone(), None);
        }
        match slot {
            StoredValue::Owned(value, facts) => {
                *facts = None;
                Some(value)
            }
            StoredValue::Text(_) => unreachable!("detached above"),
            StoredValue::Shared(value) => {
                // Detach first: an earlier snapshot still owns its old facts.
                let shared = Rc::make_mut(value);
                shared.checked.set(None);
                shared.affine.set(None);
                *shared.facts.get_mut() = None;
                Some(&mut shared.value)
            }
        }
    }

    #[cfg(test)]
    fn snapshot(&mut self, binder: &BinderId) -> Option<StoredValue> {
        self.snapshot_at(binder, self.values.index(binder))
    }

    /// Caller has checked eligibility and charged the value. Text is read-only.
    pub(super) fn snapshot_at(&mut self, binder: &BinderId, index: usize) -> Option<StoredValue> {
        let slot = self.values.get_mut(binder, index)?;
        if let StoredValue::Owned(value, facts) = slot {
            let value = std::mem::replace(value, RuntimeValue::Unit);
            if let RuntimeValue::Text(text) = value {
                *slot = StoredValue::Text(Rc::new(TextSnapshot::new(text)));
                return Some(slot.clone());
            }
            let checked = self.indexed.as_ref().and_then(|(cached, target, shape)| {
                (cached == binder).then_some((*target, *shape))
            });
            *slot = StoredValue::Shared(Rc::new(SharedValue {
                value,
                checked: Cell::new(checked),
                affine: Cell::new(None),
                facts: RefCell::new(facts.take().map(|facts| *facts)),
            }));
        }
        // Logical value version is unchanged, so cached metadata remains valid.
        Some(slot.clone())
    }

    fn invalidate(&mut self, binder: &BinderId) {
        if self
            .indexed
            .as_ref()
            .is_some_and(|(cached, _, _)| cached == binder)
        {
            self.indexed = None;
        }
    }

    #[cfg(test)]
    fn indexed_shape(
        &mut self,
        binder: &BinderId,
        target: TargetPointerWidth,
    ) -> Result<ValueShape, InvalidInput> {
        self.indexed_shape_at(binder, self.values.index(binder), target)
    }

    pub(super) fn indexed_shape_at(
        &mut self,
        binder: &BinderId,
        slot: usize,
        target: TargetPointerWidth,
    ) -> Result<ValueShape, InvalidInput> {
        if let Some((cached, cached_target, shape)) = &self.indexed
            && cached == binder
            && *cached_target == target
        {
            return Ok(*shape);
        }
        let stored = self
            .values
            .get(binder, slot)
            .ok_or(InvalidInput::UnknownBinder)?;
        if let StoredValue::Shared(value) = stored {
            return value.checked_shape(target);
        }
        let value = stored.value();
        if let StoredValue::Owned(_, Some(facts)) = stored {
            if !facts.valid(target) {
                return Err(InvalidInput::TypeMismatch);
            }
            let (bytes, elements, maximum_depth) =
                facts.shape().ok_or(InvalidInput::ValueSizeOverflow)?;
            let shape = ValueShape {
                bytes,
                elements,
                maximum_depth,
            };
            self.indexed = Some((binder.clone(), target, shape));
            return Ok(shape);
        }
        if !runtime_value_matches_target(value, target) {
            return Err(InvalidInput::TypeMismatch);
        }
        let shape = value
            .checked_shape()
            .ok_or(InvalidInput::ValueSizeOverflow)?;
        // Cache only successful validation, never a budget decision or a value.
        self.indexed = Some((binder.clone(), target, shape));
        Ok(shape)
    }

    pub(super) fn write_element(
        &mut self,
        binder: &BinderId,
        index: usize,
        replacement: RuntimeValue,
    ) -> Result<bool, InvalidInput> {
        self.write_path(binder, &[ValueProjection::Index(index)], replacement)
    }

    pub(super) fn write_path(
        &mut self,
        binder: &BinderId,
        path: &[ValueProjection],
        replacement: RuntimeValue,
    ) -> Result<bool, InvalidInput> {
        let stored = self
            .values
            .get_mut(binder, self.values.index(binder))
            .ok_or(InvalidInput::UnknownBinder)?;
        if stored.value().project(path).is_none() {
            return Ok(false);
        }
        let (value, facts) = match stored {
            StoredValue::Text(_) => {
                // The only place within a text value is the whole binding.
                *stored = replacement.into();
                self.invalidate(binder);
                return Ok(true);
            }
            StoredValue::Owned(value, facts) => {
                let facts = facts
                    .get_or_insert_with(|| Box::new(ValueFacts::new(value)))
                    .as_mut();
                (value, facts)
            }
            StoredValue::Shared(shared) => {
                self.array_write_copies += u64::from(Rc::strong_count(shared) > 1);
                let shared = Rc::make_mut(shared);
                shared.checked.set(None);
                shared.affine.set(None);
                let facts = shared
                    .facts
                    .get_mut()
                    .get_or_insert_with(|| ValueFacts::new(&shared.value));
                (&mut shared.value, facts)
            }
        };
        let slot = value.project_mut(path).expect("validated place path");
        facts.replace(slot, &replacement, path.len() + 1);
        *slot = replacement;
        if let Some((cached, target, shape)) = &mut self.indexed
            && cached == binder
        {
            if let Some((bytes, elements, maximum_depth)) =
                facts.shape().filter(|_| facts.valid(*target))
            {
                *shape = ValueShape {
                    bytes,
                    elements,
                    maximum_depth,
                };
            } else {
                self.indexed = None;
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IntegerWidth;
    use anvl_semantic::DigestDescriptor;

    fn binder(index: u32) -> BinderId {
        BinderId::new(
            DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
                .unwrap(),
            index,
            0,
        )
    }

    fn text(value: &str) -> RuntimeValue {
        RuntimeValue::Array(vec![RuntimeValue::Text(value.into())].into())
    }

    fn shape(bytes: usize) -> ValueShape {
        ValueShape {
            bytes,
            elements: 2,
            maximum_depth: 2,
        }
    }

    #[test]
    fn dormant_slots_allocate_only_on_prepared_insert() {
        let keys = [binder(0), binder(1), binder(2), binder(3)];
        let mut env = Environment::new(&keys, 3);
        assert_eq!(env.values.slots.capacity(), 0);
        assert!(env.get_at(&keys[2], 2).is_none());
        env.insert(keys[3].clone(), RuntimeValue::Bool(true));
        assert_eq!(env.values.slots.capacity(), 0);
        env.insert(keys[0].clone(), RuntimeValue::Unit);
        assert_eq!(env.values.slots.capacity(), 1);
        env.insert(keys[2].clone(), RuntimeValue::Bool(false));
        assert_eq!(env.values.slots.len(), 3);
        assert_eq!(env.get_at(&keys[3], 3), Some(&RuntimeValue::Bool(true)));
        assert_eq!(env.len(), 3);
    }

    #[test]
    fn local_write_requires_a_live_slot_and_invalidates_only_on_success() {
        let keys = [binder(0), binder(1)];
        let mut env = Environment::new(&keys, 1);
        env.insert(keys[0].clone(), text("old"));
        assert_eq!(
            env.indexed_shape(&keys[0], TargetPointerWidth::W64),
            Ok(shape(3))
        );
        assert!(!env.assign(&keys[1], 1, &text("missing")));
        assert!(env.indexed.is_some());
        assert_eq!(env.len(), 1);
        let snapshot = env.snapshot(&keys[0]).unwrap();
        env.insert(keys[1].clone(), text("overflow"));
        assert_eq!(env.values.slots.len(), 1);
        assert_eq!(env.values.overflow.len(), 1);
        assert_eq!(env.values().count(), 2);
        assert!(env.assign(&keys[1], 1, &text("other")));
        assert!(env.indexed.is_some());
        assert!(env.assign(&keys[0], 0, &text("changed")));
        assert!(env.indexed.is_none());
        assert_eq!(snapshot.value(), &text("old"));
        assert_eq!(
            env.indexed_shape(&keys[0], TargetPointerWidth::W64),
            Ok(shape(7))
        );
        assert_eq!(env.remove(&keys[0]).unwrap().value(), &text("changed"));
        assert!(!env.assign(&keys[0], 0, &text("absent")));
        assert!(env.remove(&keys[0]).is_none());
        assert_eq!(env.len(), 1);
        assert_eq!(env.get_at(&keys[1], 1), Some(&text("other")));
        assert_eq!(
            env.indexed_shape(&keys[0], TargetPointerWidth::W64),
            Err(InvalidInput::UnknownBinder)
        );
    }

    #[test]
    fn replacement_and_restoration_recompute_the_current_shape() {
        let mut env = Environment::default();
        let key = binder(0);
        env.insert(key.clone(), text("a"));
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W64),
            Ok(shape(1))
        );
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W64),
            Ok(shape(1))
        );
        let previous = env.insert(key.clone(), text("longer")).unwrap();
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W64),
            Ok(shape(6))
        );
        env.insert(key.clone(), previous);
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W64),
            Ok(shape(1))
        );
    }

    #[test]
    fn mutable_access_invalidates_shape_and_target_facts() {
        let mut env = Environment::default();
        let key = binder(0);
        env.insert(key.clone(), text("a"));
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W32),
            Ok(shape(1))
        );
        let RuntimeValue::Array(values) = env.get_mut(&key).unwrap() else {
            panic!("array")
        };
        values[0] = RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer64,
            value: 0,
        };
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W32),
            Err(InvalidInput::TypeMismatch)
        );
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W64),
            Ok(shape(8))
        );
        // Target changes must not reuse a fact established on another width.
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W32),
            Err(InvalidInput::TypeMismatch)
        );
        *env.get_mut(&key).unwrap() = RuntimeValue::Array(vec![text("abc")].into());
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W32),
            Ok(ValueShape {
                bytes: 3,
                elements: 3,
                maximum_depth: 3
            })
        );
    }

    #[test]
    fn removal_drops_the_entry_and_reinsertion_is_not_a_hit() {
        let mut env = Environment::default();
        let key = binder(0);
        env.insert(key.clone(), text("a"));
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W64),
            Ok(shape(1))
        );
        assert_eq!(
            env.remove(&key).map(StoredValue::into_owned),
            Some(text("a"))
        );
        assert!(env.indexed.is_none());
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W64),
            Err(InvalidInput::UnknownBinder)
        );
        env.insert(key.clone(), text("restored"));
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W64),
            Ok(shape(8))
        );
    }

    #[test]
    fn held_snapshot_survives_mutation_shadow_and_shape_invalidation() {
        let mut env = Environment::default();
        let key = binder(0);
        let pointer =
            |width| RuntimeValue::Array(vec![RuntimeValue::Unsigned { width, value: 1 }].into());
        env.insert(key.clone(), pointer(IntegerWidth::W8));
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W32),
            Ok(shape(1))
        );
        let snapshot = env.snapshot(&key).unwrap();
        // Mutating with a captured alias must split storage and invalidate the
        // caller's cached shape/target facts without changing the captured value.
        let RuntimeValue::Array(values) = env.get_mut(&key).unwrap() else {
            panic!("array")
        };
        values[0] = RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer64,
            value: 7,
        };
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W32),
            Err(InvalidInput::TypeMismatch)
        );
        assert_eq!(snapshot.value(), &pointer(IntegerWidth::W8));
        let saved = env.insert(key.clone(), snapshot).unwrap();
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W32),
            Ok(shape(1))
        );
        env.insert(key.clone(), saved);
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W32),
            Err(InvalidInput::TypeMismatch)
        );
        assert_eq!(
            env.indexed_shape(&key, TargetPointerWidth::W64),
            Ok(shape(8))
        );
        let restored = env.snapshot(&key).unwrap().into_owned();
        let RuntimeValue::Array(values) = restored else {
            panic!("array")
        };
        assert_eq!(
            values[0],
            RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value: 7
            }
        );
    }

    #[test]
    fn cache_is_single_entry_and_unrelated_scalar_writes_preserve_it() {
        let mut env = Environment::default();
        let first = binder(0);
        let second = binder(1);
        let scalar = binder(2);
        env.insert(first.clone(), text("a"));
        env.insert(second.clone(), text("bb"));
        env.indexed_shape(&first, TargetPointerWidth::W64).unwrap();
        env.insert(scalar.clone(), RuntimeValue::Bool(false));
        *env.get_mut(&scalar).unwrap() = RuntimeValue::Bool(true);
        env.remove(&scalar);
        assert_eq!(env.indexed.as_ref().map(|(key, _, _)| key), Some(&first));
        assert_eq!(
            env.indexed_shape(&second, TargetPointerWidth::W64),
            Ok(shape(2))
        );
        assert_eq!(env.indexed.as_ref().map(|(key, _, _)| key), Some(&second));
        assert_eq!(
            env.indexed_shape(&first, TargetPointerWidth::W64),
            Ok(shape(1))
        );
    }

    #[test]
    fn affinity_follows_nested_replacements_and_detached_snapshots() {
        let mut env = Environment::default();
        let key = binder(0);
        let alias = binder(1);
        env.insert(
            key.clone(),
            RuntimeValue::Array(vec![RuntimeValue::Unit; 2].into()),
        );
        // A plain text binding has no aggregate facts. Restore the original version.
        let saved = env
            .insert(key.clone(), RuntimeValue::Text("x".into()))
            .unwrap();
        assert_eq!(env.is_affine(&key), Some(true));
        env.insert(key.clone(), saved);
        assert_eq!(env.is_affine(&key), Some(false));
        assert_eq!(env.write_element(&key, 0, text("first")), Ok(true));
        assert_eq!(env.is_affine(&key), Some(true));
        assert_eq!(env.write_element(&key, 1, text("second")), Ok(true));

        let captured = env.snapshot(&key).unwrap();
        env.insert(alias.clone(), captured);
        assert_eq!(env.is_affine(&key), Some(true));
        let clear = |env: &mut Environment, index| {
            let path = [ValueProjection::Index(index), ValueProjection::Index(0)];
            assert_eq!(env.write_path(&key, &path, RuntimeValue::Unit), Ok(true));
        };
        clear(&mut env, 0);
        assert_eq!(env.is_affine(&key), Some(true));
        clear(&mut env, 1);
        assert_eq!(env.is_affine(&key), Some(false));
        assert_eq!(env.is_affine(&alias), Some(true));

        // Raw mutation discards the facts. Subsequent writes must start from this payload.
        *env.get_mut(&key).unwrap() = text("new");
        assert_eq!(env.is_affine(&key), Some(true));
        assert_eq!(env.write_element(&key, 0, RuntimeValue::Unit), Ok(true));
        assert_eq!(env.is_affine(&key), Some(false));
    }

    #[test]
    fn shared_facts_follow_snapshots_but_not_unique_or_aliased_mutation() {
        for aliased in [false, true] {
            let mut env = Environment::default();
            let key = binder(0);
            let alias = binder(1);
            let bytes = RuntimeValue::Array(
                vec![RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 7,
                }]
                .into(),
            );
            env.insert(key.clone(), bytes.clone());
            assert_eq!(
                env.indexed_shape(&key, TargetPointerWidth::W32),
                Ok(shape(1))
            );
            let captured = env.snapshot(&key).unwrap();
            if aliased {
                env.insert(alias.clone(), captured);
            } else {
                drop(captured);
            }
            assert_eq!(env.is_affine(&key), Some(false));
            *env.get_mut(&key).unwrap() = text("abc");
            assert_eq!(env.is_affine(&key), Some(true));
            assert_eq!(
                env.indexed_shape(&key, TargetPointerWidth::W32),
                Ok(shape(3))
            );
            if aliased {
                assert_eq!(env.get(&alias), Some(&bytes));
                assert_eq!(env.is_affine(&alias), Some(false));
                assert_eq!(
                    env.indexed_shape(&alias, TargetPointerWidth::W32),
                    Ok(shape(1))
                );
            }
            *env.get_mut(&key).unwrap() = RuntimeValue::Array(
                vec![RuntimeValue::Unsigned {
                    width: IntegerWidth::Pointer64,
                    value: 9,
                }]
                .into(),
            );
            assert_eq!(env.is_affine(&key), Some(false));
            assert_eq!(
                env.indexed_shape(&key, TargetPointerWidth::W64),
                Ok(shape(8))
            );
            assert_eq!(
                env.indexed_shape(&key, TargetPointerWidth::W32),
                Err(InvalidInput::TypeMismatch)
            );
            // A failed target check must not poison a previously valid width.
            assert_eq!(
                env.indexed_shape(&key, TargetPointerWidth::W64),
                Ok(shape(8))
            );
            let removed = env.remove(&key).unwrap();
            env.insert(key.clone(), text("replacement"));
            assert_eq!(
                env.indexed_shape(&key, TargetPointerWidth::W32),
                Ok(shape(11))
            );
            env.insert(key.clone(), removed);
            assert_eq!(
                env.indexed_shape(&key, TargetPointerWidth::W32),
                Err(InvalidInput::TypeMismatch)
            );
            assert_eq!(
                env.indexed_shape(&key, TargetPointerWidth::W64),
                Ok(shape(8))
            );
        }
    }

    #[test]
    fn raw_affine_snapshot_never_inherits_a_non_affine_assumption() {
        let mut env = Environment::default();
        let key = binder(0);
        let other = binder(1);
        env.insert(key.clone(), text("x"));
        let captured = env.snapshot(&key).unwrap();
        env.insert(other.clone(), captured);
        assert_eq!(env.is_affine(&key), Some(true));
        assert_eq!(env.is_affine(&other), Some(true));
        assert_eq!(
            env.indexed_shape(&other, TargetPointerWidth::W32),
            Ok(shape(1))
        );
        assert_eq!(env.remove(&key).unwrap().into_owned(), text("x"));
        assert_eq!(env.get(&other), Some(&text("x")));
        eprintln!(
            "SHARED_METADATA_LAYOUT,value={},shared={},stored={}",
            std::mem::size_of::<RuntimeValue>(),
            std::mem::size_of::<SharedValue>(),
            std::mem::size_of::<StoredValue>()
        );
    }
}
