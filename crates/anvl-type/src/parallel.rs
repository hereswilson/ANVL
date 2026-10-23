//! Bounded definition work; only the ordered merge observes global state.
use std::{
    num::NonZeroUsize,
    sync::atomic::{AtomicBool, Ordering},
    sync::mpsc,
    thread,
};

pub fn for_each_ordered<T, R, E>(
    items: &[T],
    workers: NonZeroUsize,
    build: impl Fn(usize, &T) -> R + Sync,
    merge: impl FnMut(usize, R) -> Result<(), E>,
) -> Result<(), E>
where
    T: Sync,
    R: Send,
{
    for_each_ordered_with_state(
        items,
        workers,
        || (),
        |index, item, _| build(index, item),
        merge,
    )
}

pub fn for_each_ordered_with_state<T, R, E, S>(
    items: &[T],
    workers: NonZeroUsize,
    init: impl Fn() -> S + Sync,
    build: impl Fn(usize, &T, &mut S) -> R + Sync,
    mut merge: impl FnMut(usize, R) -> Result<(), E>,
) -> Result<(), E>
where
    T: Sync,
    R: Send,
{
    let width = workers.get().min(items.len());
    // Small bodies do not repay the cost of starting scoped OS threads.
    if width <= 1 || items.len() < 32 {
        let mut state = init();
        for (index, item) in items.iter().enumerate() {
            merge(index, build(index, item, &mut state))?;
        }
        return Ok(());
    }
    let cancelled = AtomicBool::new(false);
    thread::scope(|scope| {
        let mut receivers = Vec::with_capacity(width);
        for worker in 0..width {
            let (sender, receiver) = mpsc::sync_channel(1);
            let build = &build;
            let cancelled = &cancelled;
            let init = &init;
            scope.spawn(move || {
                let mut state = init();
                for index in (worker..items.len()).step_by(width) {
                    if cancelled.load(Ordering::Relaxed) {
                        break;
                    }
                    if sender
                        .send(build(index, &items[index], &mut state))
                        .is_err()
                    {
                        break;
                    }
                }
            });
            receivers.push(receiver);
        }
        let result = (|| {
            for index in 0..items.len() {
                let result = receivers[index % width]
                    .recv()
                    .expect("definition worker panicked");
                merge(index, result)?;
            }
            Ok(())
        })();
        cancelled.store(true, Ordering::Relaxed);
        // Unblock sends before the scope joins workers, including on rejection.
        drop(receivers);
        result
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn worker_state_is_reused_and_released_at_pass_end() {
        use std::sync::Arc;
        struct State {
            values: Vec<usize>,
            drops: Arc<AtomicUsize>,
        }
        impl Drop for State {
            fn drop(&mut self) {
                self.drops.fetch_add(1, Ordering::Relaxed);
            }
        }
        for workers in [1, 4] {
            let created = AtomicUsize::new(0);
            let drops = Arc::new(AtomicUsize::new(0));
            let mut merged = Vec::new();
            for_each_ordered_with_state(
                &[(); 128],
                NonZeroUsize::new(workers).unwrap(),
                || {
                    created.fetch_add(1, Ordering::Relaxed);
                    State {
                        values: Vec::new(),
                        drops: drops.clone(),
                    }
                },
                |index, _, state| {
                    state.values.clear();
                    state.values.push(index);
                    state.values[0]
                },
                |_, value| {
                    merged.push(value);
                    Ok::<_, ()>(())
                },
            )
            .unwrap();
            assert_eq!(merged, (0..128).collect::<Vec<_>>());
            assert_eq!(created.load(Ordering::Relaxed), workers);
            assert_eq!(drops.load(Ordering::Relaxed), workers);
        }
    }

    #[test]
    fn completion_order_cannot_change_merge_order() {
        let jobs = (0..128).collect::<Vec<_>>();
        for workers in [1, 4] {
            let mut output = Vec::new();
            for_each_ordered(
                &jobs,
                NonZeroUsize::new(workers).unwrap(),
                |index, value| {
                    if index % 5 == 0 {
                        thread::yield_now();
                    }
                    value * 3
                },
                |index, value| {
                    assert_eq!(index, output.len());
                    output.push(value);
                    Ok::<_, ()>(())
                },
            )
            .unwrap();
            assert_eq!(output, (0..384).step_by(3).collect::<Vec<_>>());
        }
    }

    #[test]
    fn rejection_is_ordered_and_stops_bounded_work_without_deadlock() {
        let built = AtomicUsize::new(0);
        let mut merged = Vec::new();
        let result = for_each_ordered(
            &[(); 128],
            NonZeroUsize::new(4).unwrap(),
            |index, ()| {
                built.fetch_add(1, Ordering::Relaxed);
                if index == 2 || index == 3 {
                    Err(index)
                } else {
                    Ok(index)
                }
            },
            |_, result| {
                merged.push(result?);
                Ok(())
            },
        );
        assert_eq!(result, Err(2));
        assert_eq!(merged, [0, 1]);
        assert!(built.load(Ordering::Relaxed) <= 15);
    }
}
