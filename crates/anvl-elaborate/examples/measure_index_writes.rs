//! Single-threaded, instrumented release experiment; not a production allocator.
use anvl_elaborate::compile_source;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct CountedSystem;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
fn added(size: usize) {
    CALLS.fetch_add(1, Relaxed);
    BYTES.fetch_add(size, Relaxed);
    let live = LIVE.fetch_add(size, Relaxed).wrapping_add(size);
    PEAK.fetch_max(live, Relaxed);
}
// SAFETY: All allocation operations forward the original valid pointer/layout
// to System. Accounting uses only non-allocating atomics, never unwinds, and is
// not used to establish memory safety. Failed realloc leaves old accounting live.
unsafe impl GlobalAlloc for CountedSystem {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            added(layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            added(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let next = unsafe { System.realloc(p, layout, size) };
        if !next.is_null() {
            LIVE.fetch_sub(layout.size(), Relaxed);
            added(size);
        }
        next
    }
}
#[global_allocator]
static ALLOCATOR: CountedSystem = CountedSystem;

fn reset() -> usize {
    let base = LIVE.load(Relaxed);
    PEAK.store(base, Relaxed);
    CALLS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    base
}
fn allocator_self_check() {
    let base = reset();
    // SAFETY: Direct calls deliberately bypass allocation-elision opportunities.
    // Nonzero layouts match their pointers; every successful allocation is freed.
    unsafe {
        let layout = Layout::from_size_align(17, 8).unwrap();
        let p = ALLOCATOR.alloc(layout);
        assert!(!p.is_null());
        let p = ALLOCATOR.realloc(p, layout, 41);
        assert!(!p.is_null());
        let p = ALLOCATOR.realloc(p, Layout::from_size_align(41, 8).unwrap(), 9);
        assert!(!p.is_null());
        ALLOCATOR.dealloc(p, Layout::from_size_align(9, 8).unwrap());
    }
    assert_eq!(LIVE.load(Relaxed), base);
    assert_eq!(CALLS.load(Relaxed), 3);
    assert_eq!(BYTES.load(Relaxed), 67);
    assert_eq!(PEAK.load(Relaxed), base + 41);
}
fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: value.into(),
    }
}
fn main() {
    if cfg!(debug_assertions) {
        eprintln!("run with --release");
        std::process::exit(2);
    }
    allocator_self_check();
    println!(
        "engine,length,writes,snapshots,sample,ns,allocation_calls,requested_bytes,peak_extra_requested_bytes,retained_extra_requested_bytes"
    );
    for length in [16, 256, 4096] {
        for writes in [1, 64] {
            for snapshots in [0, 4] {
                let declarations = (0..snapshots)
                    .map(|i| format!("let saved{i} = bytes; "))
                    .collect::<String>();
                let sum = (0..snapshots)
                    .map(|i| format!(" + saved{i}[0_usize]"))
                    .collect::<String>();
                let source = format!(
                    "module main; fn main(inout bytes: [u8; {length}]) -> u8 !{{panic}} {{ {declarations} var pos = 0_usize; while pos < {writes}_usize {{ bytes[pos % {length}_usize] = 7_u8; pos = pos + 1_usize; }}; bytes[0_usize]{sum} }}"
                );
                let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
                let input = MachineInput::new(
                    [RuntimeValue::Array(
                        vec![byte(1); length].into_boxed_slice(),
                    )],
                    [],
                    [],
                    MachineLimits::generous(),
                )
                .unwrap();
                let expected = Interpreter::new(&compiled.graph, input.clone())
                    .run()
                    .semantic_observation();
                assert!(expected.complete());
                assert_eq!(
                    expected.outcome(),
                    Some(&Outcome::Return(byte(7 + snapshots)))
                );
                let expected_array = RuntimeValue::Array(
                    (0..length)
                        .map(|i| byte(if i < writes { 7 } else { 1 }))
                        .collect(),
                );
                assert_eq!(expected.inout_outputs(), [expected_array]);
                // Warm each engine once, then alternate their order per sample.
                for sample in 0..8 {
                    for offset in 0..2 {
                        let ssa = (sample + offset) % 2 == 1;
                        let baseline = reset();
                        let start = Instant::now();
                        let observation = if ssa {
                            SsaInterpreter::new(
                                black_box(&compiled.program),
                                black_box(input.clone()),
                            )
                            .run()
                        } else {
                            Interpreter::new(black_box(&compiled.graph), black_box(input.clone()))
                                .run()
                                .semantic_observation()
                        };
                        black_box(&observation);
                        let ns = start.elapsed().as_nanos();
                        let calls = CALLS.load(Relaxed);
                        let bytes = BYTES.load(Relaxed);
                        let peak = PEAK.load(Relaxed).saturating_sub(baseline);
                        let retained = LIVE.load(Relaxed) as i128 - baseline as i128;
                        assert_eq!(observation, expected);
                        if sample != 0 {
                            println!(
                                "{},{length},{writes},{snapshots},{sample},{ns},{calls},{bytes},{peak},{retained}",
                                if ssa { "ssa" } else { "reference" }
                            );
                        }
                        drop(observation);
                    }
                }
            }
        }
    }
}
