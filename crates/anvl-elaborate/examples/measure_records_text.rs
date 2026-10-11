//! Bounded qualification experiment, not a performance gate or RSS measurement.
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

// Keep the frozen array experiment unchanged. This identical accounting scheme
// measures requested heap bytes, not resident memory or allocator overhead.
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
// SAFETY: Forward original valid pointers/layouts to System; nonallocating
// atomic accounting is observational only and never establishes memory safety.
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
fn self_check() {
    let base = reset();
    // SAFETY: Nonzero valid layouts, direct calls avoid allocation elision;
    // successful pointers are released with the corresponding current layout.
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
fn main() {
    if cfg!(debug_assertions) {
        eprintln!("run with --release");
        std::process::exit(2);
    }
    self_check();
    println!(
        "engine,target,kind,length,iterations,sample,ns,allocation_calls,requested_bytes,peak_extra_requested_bytes,retained_extra_requested_bytes"
    );
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for kind in ["scalar", "record", "text", "record_text"] {
            for length in [16, 4096] {
                if matches!(kind, "scalar" | "record") && length != 16 {
                    continue;
                }
                for iterations in [1_u32, 64, 256] {
                    let word = "x".repeat(length);
                    let record = matches!(kind, "record" | "record_text");
                    let text = matches!(kind, "text" | "record_text");
                    let locals = if record {
                        "let pair = Pair { second: 2_u32, first: count };"
                    } else {
                        ""
                    };
                    let expression = if record {
                        "pair.first + pair.second"
                    } else {
                        "count + 2_u32"
                    };
                    let addition = format!("sum = sum + {expression};");
                    let body = if text {
                        format!("let word = \"{word}\"; if word == \"{word}\" {{ {addition} }};")
                    } else {
                        addition
                    };
                    let source = format!(
                        "module main; struct Pair {{ first: u32, second: u32, }} fn main() -> u32 !{{panic}} {{ var count = 0_u32; var sum = 0_u32; while count < {iterations}_u32 {{ {locals} {body} count = count + 1_u32; }}; sum }}"
                    );
                    let compiled = compile_source(source.as_bytes(), target).unwrap();
                    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
                    let expected = Interpreter::new(&compiled.graph, input.clone())
                        .run()
                        .semantic_observation();
                    assert!(expected.complete());
                    assert_eq!(
                        expected.outcome(),
                        Some(&Outcome::Return(RuntimeValue::Unsigned {
                            width: IntegerWidth::W32,
                            value: u128::from(iterations * (iterations - 1) / 2 + 2 * iterations),
                        }))
                    );
                    // One unreported warmup per engine, seven samples, alternating
                    // order. Compilation/setup excluded; input clone included.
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
                                Interpreter::new(
                                    black_box(&compiled.graph),
                                    black_box(input.clone()),
                                )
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
                                    "{},{},{kind},{length},{iterations},{sample},{ns},{calls},{bytes},{peak},{retained}",
                                    if ssa { "ssa" } else { "reference" },
                                    target.bits()
                                );
                            }
                            drop(observation);
                        }
                    }
                }
            }
        }
    }
}
