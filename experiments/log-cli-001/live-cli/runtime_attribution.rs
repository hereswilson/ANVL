//! Disposable instrumentation loaded only by runtime_attribution.py.
//! No exported production API or production measurement overhead is retained.
use std::{cell::RefCell, time::Instant};
use crate::RuntimeValue;

pub const LABELS: [&str; 18] = ["shape", "target", "affine", "clone_read", "clone_write",
    "clone_replace", "clone_literal", "clone_host", "clone_ensures", "clone_builtin",
    "clone_pattern", "cow", "unwrap_copy", "cache_hit", "cache_miss", "invalidate", "snapshot", "cache_lookup"];
pub const BUCKETS: [&str; 5] = ["array65536", "array4096", "array256", "other_aggregate", "scalar"];
type Rows = [[[u64; 3]; 5]; 18]; // calls, visited nodes / direct copy slots, elapsed ns
#[derive(Default)]
struct State { active: bool, started: Option<Instant>, elapsed: u64, rows: Rows, phases: [u64; 3] }
thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }

fn bucket(value: &RuntimeValue) -> usize {
    match value {
        RuntimeValue::Array(values) => match values.len() { 65536 => 0, 4096 => 1, 256 => 2, _ => 3 },
        RuntimeValue::Tuple(_) | RuntimeValue::Record { .. } | RuntimeValue::Variant { .. }
        | RuntimeValue::LogicalBox { .. } | RuntimeValue::Text(_) => 3,
        _ => 4,
    }
}
fn direct_slots(value: &RuntimeValue) -> u64 {
    match value {
        RuntimeValue::Array(v) | RuntimeValue::Tuple(v) => v.len() as u64,
        RuntimeValue::Record { fields, .. } => fields.len() as u64,
        RuntimeValue::Variant { payload, .. } => u64::from(payload.is_some()),
        RuntimeValue::LogicalBox { .. } => 1,
        _ => 0,
    }
}
pub fn start() { STATE.with(|s| *s.borrow_mut() = State { active: true, started: Some(Instant::now()), ..State::default() }); }
pub fn stop() { STATE.with(|s| { let mut s = s.borrow_mut(); s.elapsed = s.started.unwrap().elapsed().as_nanos() as u64; s.active = false; }); }
pub fn report() -> (Rows, u64) { STATE.with(|s| { let s=s.borrow(); (s.rows, s.elapsed) }) }
pub fn record_phases(phases: [u64; 3]) { STATE.with(|s| s.borrow_mut().phases = phases); }
pub fn phases() -> [u64; 3] { STATE.with(|s| s.borrow().phases) }
pub struct Walk { kind: usize, bucket: usize, active: bool, started: Option<Instant>, pub nodes: u64 }
impl Walk {
    pub fn new(kind: usize, value: &RuntimeValue) -> Self {
        let active = STATE.with(|s| s.borrow().active);
        let bucket = bucket(value);
        Self { kind, bucket, active, started: (active && bucket != 4).then(Instant::now), nodes: 0 }
    }
}
impl Drop for Walk {
    fn drop(&mut self) {
        if self.active {
            let elapsed = self.started.map_or(0, |s| s.elapsed().as_nanos() as u64);
            STATE.with(|s| { let mut s = s.borrow_mut(); let row = &mut s.rows[self.kind][self.bucket];
                row[0] += 1; row[1] += self.nodes; row[2] += elapsed; });
        }
    }
}
pub fn event(kind: usize, value: &RuntimeValue) {
    STATE.with(|s| { let mut s = s.borrow_mut(); if s.active { s.rows[kind][bucket(value)][0] += 1; } });
}
pub fn copy(kind: usize, value: &RuntimeValue) -> RuntimeValue {
    let mut guard = Walk::new(kind, value);
    guard.nodes = direct_slots(value);
    value.clone()
}
pub fn copy_guard(kind: usize, value: &RuntimeValue) -> Walk {
    let mut guard = Walk::new(kind, value); guard.nodes = direct_slots(value); guard
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BinderId, IntegerWidth, TargetPointerWidth, environment::Environment,
        runtime_value_is_affine, runtime_value_matches_target};
    use anvl_semantic::DigestDescriptor;
    fn binder() -> BinderId { BinderId::new(DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64)).unwrap(), 0, 0) }
    fn byte(n: u128) -> RuntimeValue { RuntimeValue::Unsigned { width: IntegerWidth::W8, value: n } }
    #[test]
    fn literal_visits_include_nested_children_and_early_exit() {
        let tree = RuntimeValue::Tuple(vec![byte(9), RuntimeValue::Array(vec![byte(8), byte(7)].into())].into());
        start();
        assert_eq!(tree.checked_shape().unwrap().elements, 5);
        assert!(runtime_value_matches_target(&tree, TargetPointerWidth::W64));
        assert!(!runtime_value_is_affine(&tree));
        stop();
        for kind in 0..3 { assert_eq!(&report().0[kind][3][..2], &[1, 5]); }
        let early = RuntimeValue::Array(vec![byte(1), RuntimeValue::Unsigned { width: IntegerWidth::Pointer64, value: 0 }].into());
        start(); assert!(!runtime_value_matches_target(&early, TargetPointerWidth::W32)); stop();
        assert_eq!(&report().0[1][3][..2], &[1, 2]);
        let early = RuntimeValue::Array(vec![byte(1), RuntimeValue::Text("x".into())].into());
        start(); assert!(runtime_value_is_affine(&early)); stop();
        assert_eq!(&report().0[2][3][..2], &[1, 2]);
    }
    #[test]
    fn cache_miss_hit_mutation_and_snapshot_have_literal_counts() {
        let mut env = Environment::default(); let key = binder();
        env.insert(key.clone(), RuntimeValue::Array(vec![byte(1), byte(2)].into()));
        start();
        env.indexed_shape(&key, TargetPointerWidth::W64).unwrap();
        env.indexed_shape(&key, TargetPointerWidth::W64).unwrap();
        let captured = env.snapshot(&key).unwrap();
        let RuntimeValue::Array(values) = env.get_mut(&key).unwrap() else { panic!() };
        values[0] = byte(7);
        env.indexed_shape(&key, TargetPointerWidth::W64).unwrap();
        stop();
        assert_eq!(captured.into_owned(), RuntimeValue::Array(vec![byte(1), byte(2)].into()));
        let rows = report().0;
        for (kind, expected) in [(13, 1), (14, 2), (15, 1), (16, 1), (11, 1), (17, 3)] {
            assert_eq!(rows[kind][3][0], expected, "{}", LABELS[kind]);
        }
        assert_eq!(rows[11][3][1], 2);
        assert_eq!(&rows[0][3][..2], &[2, 6]);
    }
    #[test]
    fn shared_facts_are_counted_across_bindings_and_invalidated_on_mutation() {
        let mut env = Environment::default(); let first = binder();
        let second = BinderId::new(DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64)).unwrap(), 1, 0);
        env.insert(first.clone(), RuntimeValue::Array(vec![byte(1), byte(2)].into()));
        start();
        env.indexed_shape(&first, TargetPointerWidth::W64).unwrap();
        let snapshot = env.snapshot(&first).unwrap(); env.insert(second.clone(), snapshot);
        env.indexed_shape(&second, TargetPointerWidth::W64).unwrap();
        let RuntimeValue::Array(values) = env.get_mut(&second).unwrap() else { panic!() };
        values[1] = byte(9);
        env.indexed_shape(&second, TargetPointerWidth::W64).unwrap();
        env.indexed_shape(&first, TargetPointerWidth::W64).unwrap();
        stop();
        let rows = report().0;
        for (kind, expected) in [(13, 2), (14, 2), (17, 4), (11, 1)] {
            assert_eq!(rows[kind][3][0], expected, "{}", LABELS[kind]);
        }
        for buckets in rows.iter().take(2) { assert_eq!(&buckets[3][..2], &[2, 6]); }
        assert_eq!(env.remove(&first).unwrap().into_owned(), RuntimeValue::Array(vec![byte(1), byte(2)].into()));
        assert_eq!(env.remove(&second).unwrap().into_owned(), RuntimeValue::Array(vec![byte(1), byte(9)].into()));
    }
    #[test]
    fn copy_helper_records_direct_slots_and_preserves_independence() {
        let original = RuntimeValue::Array(vec![byte(11), byte(22), byte(33)].into());
        start(); let mut copied = copy(3, &original); stop();
        let RuntimeValue::Array(v) = &mut copied else { panic!() }; v[1] = byte(99);
        assert_eq!(original, RuntimeValue::Array(vec![byte(11), byte(22), byte(33)].into()));
        assert_eq!(&report().0[3][3][..2], &[1, 3]);
    }
}
