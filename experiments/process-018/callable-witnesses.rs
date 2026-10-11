// Research witnesses for callable-screening.md; not ANVL implementation tests.
use std::cell::Cell;

struct DropWitness<'a>(&'a Cell<usize>);

impl Drop for DropWitness<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn absent_map_skips_body_but_drops_owned_capture() {
    let bodies = Cell::new(0);
    let drops = Cell::new(0);
    let guard = DropWitness(&drops);
    let body_count = &bodies;
    let result = None::<i32>.map(move |n| {
        body_count.set(body_count.get() + 1);
        drop(guard);
        n + 1
    });
    assert_eq!(result, None);
    assert_eq!(drops.get(), 1);
    // Deliberately false oracle, selected only for the registered control run.
    assert_eq!(bodies.get(), if cfg!(wrong_exactly_once) { 1 } else { 0 });
}

#[test]
fn present_map_runs_once_and_releases_owned_capture() {
    let bodies = Cell::new(0);
    let drops = Cell::new(0);
    let guard = DropWitness(&drops);
    let body_count = &bodies;
    let result = Some(7).map(move |n| {
        body_count.set(body_count.get() + 1);
        drop(guard);
        n + 1
    });
    assert_eq!(result, Some(8));
    assert_eq!(bodies.get(), 1);
    assert_eq!(drops.get(), 1);
}

#[test]
fn owning_move_closure_can_satisfy_reusable_fn() {
    fn twice(f: impl Fn() -> usize) -> (usize, usize) {
        (f(), f())
    }
    let text = String::from("abc");
    assert_eq!(twice(move || text.len()), (3, 3));
}

#[test]
fn lazy_inspection_runs_only_for_taken_prefix() {
    let visits = std::cell::RefCell::new(Vec::new());
    let stream = [1, 2, 3].into_iter().inspect(|n| visits.borrow_mut().push(*n));
    assert!(visits.borrow().is_empty());
    let output: Vec<_> = stream.take(2).collect();
    assert_eq!(output, [1, 2]);
    assert_eq!(*visits.borrow(), [1, 2]);
}

#[test]
fn first_error_leaves_remainder_unvisited() {
    let mut stream = [1, 2, 3].into_iter();
    let mut visits = Vec::new();
    let result = stream.try_for_each(|n| {
        visits.push(n);
        if n == 2 { Err("stop") } else { Ok(()) }
    });
    assert_eq!(result, Err("stop"));
    assert_eq!(visits, [1, 2]);
    assert_eq!(stream.next(), Some(3));
}

#[test]
fn independent_pull_streams_can_advance_in_lockstep() {
    let pairs: Vec<_> = [1, 2].into_iter().zip([10, 20]).collect();
    assert_eq!(pairs, [(1, 10), (2, 20)]);
}

#[cfg(reject_twice)]
fn consuming_twice(f: impl FnOnce()) {
    f();
    f();
}

#[cfg(reject_escape)]
fn escaping_borrow() -> impl Fn() -> usize {
    let text = String::from("abc");
    || text.len()
}
