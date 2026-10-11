//! Single-threaded structural-output experiment, not engine provenance, RSS or an OOM guarantee.
//! Run with --release. Existing production behavior is tested; no fail-first implementation claim.
use anvl_elaborate::compile_source;
use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, EvaluationLimit, HostEvent,
    HostResponse, HostTranscriptEntry, MachineInput, MachineLimits, Outcome, OutputValidationError,
    RuntimeValue, SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth,
    TypedInputError, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_type::{CanonicalType, PrimitiveType};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct CountedSystem;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
static FAIL_SIZE: AtomicUsize = AtomicUsize::new(0);
static FAIL_ALIGN: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);
fn fail(layout: Layout) -> bool {
    if layout.align() == FAIL_ALIGN.load(Relaxed)
        && FAIL_SIZE
            .compare_exchange(layout.size(), 0, Relaxed, Relaxed)
            .is_ok()
    {
        FAILURES.fetch_add(1, Relaxed);
        true
    } else {
        false
    }
}
fn added(size: usize) {
    CALLS.fetch_add(1, Relaxed);
    BYTES.fetch_add(size, Relaxed);
    let live = LIVE.fetch_add(size, Relaxed).wrapping_add(size);
    PEAK.fetch_max(live, Relaxed);
}
// SAFETY: Original pointers/layouts are forwarded unchanged to System. Injected
// null is a permitted allocation failure; failed realloc preserves its pointer.
// Accounting never allocates or unwinds. Injection is armed only around one call
// in this single-threaded standalone process, never around compiler construction.
unsafe impl GlobalAlloc for CountedSystem {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if fail(layout) {
            return std::ptr::null_mut();
        }
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            added(layout.size());
        }
        pointer
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if fail(layout) {
            return std::ptr::null_mut();
        }
        let pointer = unsafe { System.alloc_zeroed(layout) };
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
        if fail(Layout::from_size_align(size, layout.align()).unwrap()) {
            return std::ptr::null_mut();
        }
        let next = unsafe { System.realloc(pointer, layout, size) };
        if !next.is_null() {
            LIVE.fetch_sub(layout.size(), Relaxed);
            added(size);
        }
        next
    }
}
#[global_allocator]
static ALLOCATOR: CountedSystem = CountedSystem;

fn arm<T>(count: usize) {
    let layout = Layout::array::<T>(count).unwrap();
    FAIL_ALIGN.store(layout.align(), Relaxed);
    FAIL_SIZE.store(layout.size(), Relaxed);
    FAILURES.store(0, Relaxed);
}
fn disarm() {
    FAIL_SIZE.store(0, Relaxed);
    FAIL_ALIGN.store(0, Relaxed);
    assert_eq!(
        FAILURES.load(Relaxed),
        1,
        "exact reservation must be hit once"
    );
}
fn reset() -> usize {
    let base = LIVE.load(Relaxed);
    PEAK.store(base, Relaxed);
    CALLS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    base
}
fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(10000, 10000, 128).unwrap())
}
fn remaining(mut fuel: AdmissionBudget) -> usize {
    let mut count = 0;
    while fuel.charge(1, false).is_ok() {
        count += 1;
    }
    count
}
fn source(count: usize) -> String {
    let parameters = (0..count)
        .map(|i| format!("inout p{i}: bool"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("module main; fn main({parameters}) -> text !{{}} {{ \"ok\" }}")
}
fn observation(bytes: usize, count: usize, state: &str) -> SemanticObservation {
    let request = HostTranscriptEntry::new(
        0,
        "fixture.write",
        "write",
        [RuntimeValue::Bool(true)],
        HostResponse::Value(RuntimeValue::Unit),
    );
    let mut inout = vec![RuntimeValue::Bool(true); count];
    if state == "late" {
        *inout.last_mut().unwrap() = RuntimeValue::Unit;
    }
    SemanticObservation::new(
        state != "stopped",
        (state != "stopped").then(|| Outcome::Return(RuntimeValue::Text("x".repeat(bytes).into()))),
        (state == "stopped").then_some(EvaluationLimit::Transitions),
        None,
        [HostEvent::new(
            request.request().clone(),
            RuntimeValue::Text("e".repeat(bytes).into()),
        )],
        [AllocationTranscriptEntry::new(
            0,
            AllocationOperation::TryBox,
            1,
            AllocationResponse::Success,
        )],
        inout,
    )
}
fn recover(
    result: Result<StructurallyValidatedOutput, anvl_runtime::OutputValidationFailure>,
    state: &str,
) -> SemanticObservation {
    match (state, result) {
        ("late", Err(failure)) => {
            assert!(matches!(
                failure.reason,
                OutputValidationError::Admission(_)
            ));
            failure.observation
        }
        ("stopped", Ok(StructurallyValidatedOutput::Stopped(raw))) => raw,
        ("success", Ok(StructurallyValidatedOutput::Complete(typed))) => typed.into_observation(),
        _ => panic!("unexpected output classification"),
    }
}
fn fault_checks(target: TargetPointerWidth) {
    const COUNT: usize = 17;
    let compiled = compile_source(source(COUNT).as_bytes(), target).unwrap();
    let context = compiled.semantic.nominal_context().unwrap();
    let entry = compiled.program.entry();
    let original = observation(65536, COUNT, "success");
    let original_slots = original.inout_outputs().as_ptr();
    let expected = original.clone();
    let mut success_fuel = budget();
    let success = expected
        .clone()
        .validate_structure(context.clone(), entry, target, &mut success_fuel)
        .unwrap();
    drop(success);
    let mut fuel = budget();
    arm::<ValidatedValue>(COUNT);
    let result = original.validate_structure(context.clone(), entry, target, &mut fuel);
    disarm();
    let failure = result.unwrap_err();
    assert_eq!(failure.reason, OutputValidationError::Reservation);
    assert_eq!(failure.observation, expected);
    assert_eq!(failure.observation.inout_outputs().as_ptr(), original_slots);
    assert_eq!(
        remaining(fuel),
        remaining(success_fuel),
        "failure must not refund validation fuel"
    );

    let values = || {
        (0..COUNT)
            .map(|i| {
                ValidatedValue::from_untyped(
                    RuntimeValue::Bool(i % 2 == 0),
                    CanonicalType::Primitive(PrimitiveType::Bool),
                    context.clone(),
                    target,
                    &mut budget(),
                )
                .unwrap()
            })
            .collect::<Vec<_>>()
    };
    let mut success_fuel = budget();
    drop(
        MachineInput::from_typed_preserving(
            values(),
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            entry,
            target,
            &mut success_fuel,
        )
        .unwrap(),
    );
    let arguments = values();
    let original_arguments = arguments.as_ptr();
    let mut fuel = budget();
    arm::<RuntimeValue>(COUNT);
    let result = MachineInput::from_typed_preserving(
        arguments,
        [],
        [],
        MachineLimits::generous(),
        context.clone(),
        entry,
        target,
        &mut fuel,
    );
    disarm();
    let failure = result.unwrap_err();
    assert_eq!(failure.reason, TypedInputError::Reservation);
    assert_eq!(failure.arguments.len(), COUNT);
    assert_eq!(failure.arguments.as_ptr(), original_arguments);
    for (i, value) in failure.arguments.iter().enumerate() {
        assert_eq!(value.payload(), &RuntimeValue::Bool(i % 2 == 0));
    }
    assert_eq!(
        remaining(fuel),
        remaining(success_fuel),
        "handoff must not refund fuel"
    );
    // Explicit retry of preparation only; no interpreter or external host ran.
    assert!(
        MachineInput::from_typed_preserving(
            failure.arguments,
            [],
            [],
            MachineLimits::generous(),
            context.clone(),
            entry,
            target,
            &mut budget()
        )
        .is_ok()
    );
    eprintln!(
        "reservation controls passed: {target:?}; output original evidence and typed input retained"
    );
}
fn main() {
    if cfg!(debug_assertions) {
        eprintln!("run with --release");
        std::process::exit(2);
    }
    // SAFETY: Direct allocator check avoids allocation-elision opportunities;
    // nonzero layouts match pointers, and all successful allocations are freed.
    let base = reset();
    unsafe {
        let layout = Layout::from_size_align(17, 8).unwrap();
        let pointer = ALLOCATOR.alloc(layout);
        assert!(!pointer.is_null());
        let pointer = ALLOCATOR.realloc(pointer, layout, 41);
        assert!(!pointer.is_null());
        let pointer = ALLOCATOR.realloc(pointer, Layout::from_size_align(41, 8).unwrap(), 9);
        assert!(!pointer.is_null());
        ALLOCATOR.dealloc(pointer, Layout::from_size_align(9, 8).unwrap());
        let pointer = ALLOCATOR.alloc_zeroed(layout);
        assert!(!pointer.is_null());
        assert_eq!(*pointer, 0);
        ALLOCATOR.dealloc(pointer, layout);
    }
    assert_eq!(LIVE.load(Relaxed), base);
    assert_eq!(BYTES.load(Relaxed), 84);
    assert_eq!(CALLS.load(Relaxed), 4);
    assert_eq!(PEAK.load(Relaxed), base + 41);
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        fault_checks(target);
    }
    if std::env::args().any(|arg| arg == "--fault-only") {
        return;
    }
    println!(
        "width,text_bytes_each,inouts,state,path,sample,ns,calls,requested_bytes,peak_extra_requested_bytes,retained_extra_requested_bytes"
    );
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for count in [0, 17] {
            let compiled = compile_source(source(count).as_bytes(), target).unwrap();
            let context = compiled.semantic.nominal_context().unwrap();
            for bytes in [16, 1048576] {
                for state in ["success", "stopped", "late"] {
                    if state == "late" && count == 0 {
                        continue;
                    }
                    for sample in 0..9 {
                        for offset in 0..2 {
                            let clone = (sample + offset) % 2 == 1;
                            let raw = observation(bytes, count, state);
                            let expected = raw.clone(); // unmeasured oracle, not production preservation
                            let mut fuel = budget();
                            let base = reset();
                            let start = Instant::now();
                            let (input, retained) = if clone {
                                (raw.clone(), Some(raw))
                            } else {
                                (raw, None)
                            };
                            let result = input.validate_structure(
                                context.clone(),
                                compiled.program.entry(),
                                target,
                                &mut fuel,
                            );
                            let recovered = black_box(recover(result, state));
                            black_box(&retained);
                            let ns = start.elapsed().as_nanos();
                            let calls = CALLS.load(Relaxed);
                            let allocated = BYTES.load(Relaxed);
                            let peak = PEAK.load(Relaxed).saturating_sub(base);
                            let live = LIVE.load(Relaxed).saturating_sub(base);
                            assert_eq!(recovered, expected);
                            if sample != 0 {
                                println!(
                                    "{},{bytes},{count},{state},{},{sample},{ns},{calls},{allocated},{peak},{live}",
                                    target.bits(),
                                    if clone { "clone" } else { "move" }
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
