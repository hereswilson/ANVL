//! Same System-allocation accounting used by the frozen records/text experiment.
//! Kept local to this experiment so historical performance harnesses do not change.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

pub struct CountedSystem;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

fn added(size: usize) {
    BYTES.fetch_add(size, Relaxed);
    let live = LIVE.fetch_add(size, Relaxed).wrapping_add(size);
    PEAK.fetch_max(live, Relaxed);
}

// SAFETY: All pointers/layouts are forwarded unchanged to System. Accounting
// uses only nonallocating atomics and does not change allocation semantics.
unsafe impl GlobalAlloc for CountedSystem {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            added(layout.size());
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let next = unsafe { System.realloc(pointer, layout, size) };
        if !next.is_null() {
            LIVE.fetch_sub(layout.size(), Relaxed);
            added(size);
        }
        next
    }
}

pub fn reset() -> usize {
    let base = LIVE.load(Relaxed);
    PEAK.store(base, Relaxed);
    BYTES.store(0, Relaxed);
    base
}

pub fn snapshot(base: usize) -> [usize; 3] {
    [
        BYTES.load(Relaxed),
        PEAK.load(Relaxed) - base,
        LIVE.load(Relaxed) - base,
    ]
}

/// A consuming operation may free allocations that existed before reset.
/// Report new requests and peak separately, without unsigned live subtraction.
pub fn requests_and_peak(base: usize) -> [usize; 2] {
    [BYTES.load(Relaxed), PEAK.load(Relaxed) - base]
}

pub fn live() -> usize {
    LIVE.load(Relaxed)
}

pub fn self_check() {
    let base = reset();
    // SAFETY: Direct allocator calls use valid nonzero layouts and release the
    // successfully allocated pointer with its current layout; no elision assumed.
    unsafe {
        let layout = Layout::from_size_align(17, 8).unwrap();
        let pointer = CountedSystem.alloc(layout);
        assert!(!pointer.is_null());
        let pointer = CountedSystem.realloc(pointer, layout, 41);
        assert!(!pointer.is_null());
        let pointer = CountedSystem.realloc(pointer, Layout::from_size_align(41, 8).unwrap(), 9);
        assert!(!pointer.is_null());
        CountedSystem.dealloc(pointer, Layout::from_size_align(9, 8).unwrap());
    }
    assert_eq!(snapshot(base), [67, 41, 0]);
}
