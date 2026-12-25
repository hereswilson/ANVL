#![deny(unsafe_code)]
//! How the command line tool uses memory.
use std::alloc::{GlobalAlloc, Layout};
use std::cell::Cell;
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};

/// An allocator that ends the process before it takes up the whole computer.
///
/// The limits of a run count work, not memory. Endless recursion with an array in
/// every call needs only seconds to fill 30 GB, and a limit on work that stopped
/// it sooner would also stop long programs that need little memory.
pub struct Capped<A>(pub A);

const GIB: isize = 1 << 30;
/// A thread reports what it uses in steps, so that threads seldom meet.
const STEP: isize = 1 << 20;

static CAP: AtomicIsize = AtomicIsize::new(4 * GIB);
static USED: AtomicIsize = AtomicIsize::new(0);

thread_local! {
    static UNREPORTED: Cell<isize> = const { Cell::new(0) };
}

/// Allow this many GiB in place of 4. `None` if the number is out of range.
pub fn allow_gib(count: usize) -> Option<()> {
    let count = isize::try_from(count).ok().filter(|count| *count > 0)?;
    CAP.store(count.checked_mul(GIB)?, Relaxed);
    Some(())
}

/// Count memory that is taken or, if negative, given back. Whether it still fits.
fn count(change: isize) -> bool {
    // A thread that is ending has no storage of its own left.
    let change = UNREPORTED.try_with(|unreported| {
        let total = unreported.get() + change;
        let reported = if total.abs() < STEP { 0 } else { total };
        unreported.set(total - reported);
        reported
    });
    match change {
        Ok(0) | Err(_) => true,
        Ok(change) => USED.fetch_add(change, Relaxed) + change <= CAP.load(Relaxed),
    }
}

fn take(size: usize) {
    if !count(size.cast_signed()) {
        // Nothing here allocates. A process that is out of memory cannot go on.
        use std::io::Write;
        let gib = CAP.load(Relaxed) / GIB;
        let _ = writeln!(
            std::io::stderr(),
            "anvl: stopped, because this needs more than {gib} GiB of memory. --memory GIB allows more."
        );
        std::process::exit(1);
    }
}

fn give(size: usize) {
    count(-size.cast_signed());
}

// SAFETY: every call goes to `A` unchanged, and counting touches no memory of its
// own but one static and one thread-local number.
#[allow(unsafe_code)]
unsafe impl<A: GlobalAlloc> GlobalAlloc for Capped<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        take(layout.size());
        unsafe { self.0.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        take(layout.size());
        unsafe { self.0.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        take(size);
        give(layout.size());
        unsafe { self.0.realloc(pointer, layout, size) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        give(layout.size());
        unsafe { self.0.dealloc(pointer, layout) }
    }
}

// Both mimalloc v2 and v3 use 15; libmimalloc-sys does not expose this constant.
const PURGE_DELAY: libmimalloc_sys::mi_option_t = 15;

/// Called once by the one-shot CLI before it starts any worker threads.
/// A future resident checker retains the allocator's default purging policy.
#[allow(unsafe_code)]
pub fn configure_one_shot_cli() {
    // SAFETY: startup is single-threaded; this is a valid pinned runtime option.
    unsafe { libmimalloc_sys::mi_option_set(PURGE_DELAY, -1) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_report_in_steps_and_only_what_is_in_use_counts() {
        let half = (STEP / 2).cast_unsigned();
        std::thread::spawn(move || {
            let before = USED.load(Relaxed);
            take(half);
            assert_eq!(USED.load(Relaxed), before);
            take(half);
            assert_eq!(USED.load(Relaxed), before + STEP);
            give(half);
            give(half);
            assert_eq!(USED.load(Relaxed), before);
            // Far more than the cap goes through as long as little is in use.
            for _ in 0..100 {
                take((GIB / 4).cast_unsigned());
                give((GIB / 4).cast_unsigned());
            }
            assert_eq!(USED.load(Relaxed), before);
            assert!(count(3 * GIB) && !count(2 * GIB));
            assert!(count(-5 * GIB));
        })
        .join()
        .unwrap();
        assert_eq!(allow_gib(0), None);
        assert_eq!(allow_gib(usize::MAX), None);
        assert_eq!(allow_gib(1 << 40), None);
    }

    #[test]
    #[allow(unsafe_code)]
    fn startup_disables_purging() {
        super::configure_one_shot_cli();
        // SAFETY: this test process has no other users of mimalloc's options.
        assert_eq!(
            unsafe { libmimalloc_sys::mi_option_get(super::PURGE_DELAY) },
            -1
        );
    }
}
