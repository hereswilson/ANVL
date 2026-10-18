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
    mut merge: impl FnMut(usize, R) -> Result<(), E>,
) -> Result<(), E>
where
    T: Sync,
    R: Send,
{
    let width = workers.get().min(items.len());
    // Small bodies do not repay the cost of starting scoped OS threads.
    if width <= 1 || items.len() < 32 {
        for (index, item) in items.iter().enumerate() {
            merge(index, build(index, item))?;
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
            scope.spawn(move || {
                for index in (worker..items.len()).step_by(width) {
                    if cancelled.load(Ordering::Relaxed) {
                        break;
                    }
                    if sender.send(build(index, &items[index])).is_err() {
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
