//! Own the mutation boundary so cached metadata cannot outlive its value version.
use std::{cell::Cell, collections::BTreeMap, rc::Rc};

use super::{
    BinderId, InvalidInput, RuntimeValue, TargetPointerWidth, ValueShape, runtime_value_is_affine,
    runtime_value_matches_target,
};

/// Private snapshots; public runtime values remain owned and independently mutable.
#[derive(Clone, Debug)]
pub(super) enum StoredValue {
    Owned(RuntimeValue),
    Shared(Rc<SharedValue>),
}

/// Facts belong to this payload, not its current caller/callee binder. No budget,
/// nominal admission or authority decision is retained here.
#[derive(Clone, Debug)]
pub(super) struct SharedValue {
    value: RuntimeValue,
    checked: Cell<Option<(TargetPointerWidth, ValueShape)>>,
    affine: Cell<Option<bool>>,
}

impl SharedValue {
    fn checked_shape(&self, target: TargetPointerWidth) -> Result<ValueShape, InvalidInput> {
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
        let affine = runtime_value_is_affine(&self.value);
        self.affine.set(Some(affine));
        affine
    }
}

impl From<RuntimeValue> for StoredValue {
    fn from(value: RuntimeValue) -> Self {
        Self::Owned(value)
    }
}

impl StoredValue {
    fn value(&self) -> &RuntimeValue {
        match self {
            Self::Owned(value) => value,
            Self::Shared(value) => &value.value,
        }
    }

    pub(super) fn into_owned(self) -> RuntimeValue {
        match self {
            Self::Owned(value) => value,
            Self::Shared(value) => Rc::unwrap_or_clone(value).value,
        }
    }
}

#[derive(Default)]
pub(super) struct Environment {
    values: BTreeMap<BinderId, StoredValue>,
    // ponytail: retain one entry for owned values; shared values carry their own
    // bounded facts. No per-binding map or allocation for scalar locals.
    indexed: Option<(BinderId, TargetPointerWidth, ValueShape)>,
}

impl Environment {
    pub(super) fn get(&self, binder: &BinderId) -> Option<&RuntimeValue> {
        self.values.get(binder).map(StoredValue::value)
    }

    pub(super) fn contains_key(&self, binder: &BinderId) -> bool {
        self.values.contains_key(binder)
    }

    pub(super) fn is_affine(&self, binder: &BinderId) -> Option<bool> {
        self.values.get(binder).map(|value| match value {
            StoredValue::Owned(value) => runtime_value_is_affine(value),
            StoredValue::Shared(value) => value.is_affine(),
        })
    }

    pub(super) fn len(&self) -> usize {
        self.values.len()
    }

    pub(super) fn values(&self) -> impl Iterator<Item = &RuntimeValue> {
        self.values.values().map(StoredValue::value)
    }

    pub(super) fn insert(
        &mut self,
        binder: BinderId,
        value: impl Into<StoredValue>,
    ) -> Option<StoredValue> {
        self.invalidate(&binder);
        self.values.insert(binder, value.into())
    }

    pub(super) fn remove(&mut self, binder: &BinderId) -> Option<StoredValue> {
        self.invalidate(binder);
        self.values.remove(binder)
    }

    pub(super) fn get_mut(&mut self, binder: &BinderId) -> Option<&mut RuntimeValue> {
        // Invalidate before exposing any mutable reference, even a failed write.
        self.invalidate(binder);
        match self.values.get_mut(binder)? {
            StoredValue::Owned(value) => Some(value),
            StoredValue::Shared(value) => {
                // Detach first: an earlier snapshot still owns its old facts.
                let shared = Rc::make_mut(value);
                shared.checked.set(None);
                shared.affine.set(None);
                Some(&mut shared.value)
            }
        }
    }

    /// Caller has checked read/inout non-affine eligibility and charged the value.
    pub(super) fn snapshot(&mut self, binder: &BinderId) -> Option<StoredValue> {
        let slot = self.values.get_mut(binder)?;
        if let StoredValue::Owned(value) = slot {
            let value = std::mem::replace(value, RuntimeValue::Unit);
            let checked = self.indexed.as_ref().and_then(|(cached, target, shape)| {
                (cached == binder).then_some((*target, *shape))
            });
            *slot = StoredValue::Shared(Rc::new(SharedValue {
                value,
                checked: Cell::new(checked),
                affine: Cell::new(None),
            }));
        }
        let StoredValue::Shared(value) = slot else {
            unreachable!()
        };
        // Logical value version is unchanged, so cached metadata remains valid.
        Some(StoredValue::Shared(Rc::clone(value)))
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

    pub(super) fn indexed_shape(
        &mut self,
        binder: &BinderId,
        target: TargetPointerWidth,
    ) -> Result<ValueShape, InvalidInput> {
        if let Some((cached, cached_target, shape)) = &self.indexed
            && cached == binder
            && *cached_target == target
        {
            return Ok(*shape);
        }
        let stored = self.values.get(binder).ok_or(InvalidInput::UnknownBinder)?;
        if let StoredValue::Shared(value) = stored {
            return value.checked_shape(target);
        }
        let value = stored.value();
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
