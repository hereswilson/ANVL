use super::{Options, compile, input, lowered, runtime_fixture};
use anvl_runtime::{
    AllocationOperation as Op, AllocationResponse as Reply, AllocationTranscriptEntry as Event,
    MachineInput, MachineLimits, Outcome, ResourceAbort, RuntimeValue,
};

// Count physical storage only. The real allocator protocol, returned values
// and live-object checks still run in the native child.
fn counted_runtime(calls: usize, bytes: usize) -> Vec<u8> {
    runtime_fixture(
        "native_aggregate_runtime.h",
        r#"#include "native_owned_runtime.h""#,
        &format!(
            r#"static size_t heap_calls,heap_bytes,heap_frees;
            static void *counted_malloc(size_t n) {{ ++heap_calls;heap_bytes+=n;return malloc(n); }}
            static void counted_free(void *p) {{ ++heap_frees;free(p); }}
            #define malloc counted_malloc
            #define free counted_free
            #include "native_owned_runtime.h"
            #undef free
            #undef malloc
            static void check_exit(void) {{
                owned_normal_exit();
                if (heap_calls!={calls} || heap_bytes!={bytes} || heap_frees!={calls}) infrastructure(34);
            }}
            #define owned_normal_exit check_exit"#
        ),
    )
}

#[test]
fn small_objects_reuse_slots_and_preserve_replay() {
    let program = lowered(
        r#"module main;
        fn batch() -> bool !{alloc} {
            let unit = box(());
            let empty = text::clone("");
            let full = text::concat("1234567890123456789012345678", "🦀");
            let number = box(42_u64);
            unbox(take unit);
            let n = unbox(take number);
            text::byte_len(empty) == 0_usize &&
            text::scalar_at(full, 28_usize) == Option::Some('🦀') && n == 42_u64
        }
        fn main() -> bool !{alloc} { batch() && batch() && batch() }"#,
    );
    let linked = compile(&program, &Options::default())
        .unwrap()
        .link_test_runtime(&counted_runtime(0, 0))
        .unwrap();
    let result = linked.execute(&input([])).unwrap().observation;
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
    let mut events = Vec::new();
    for base in [0, 4, 8] {
        events.extend([
            Event::new(base, Op::Box, 1, Reply::Success),
            Event::new(base + 1, Op::TextClone, 0, Reply::Success),
            Event::new(base + 2, Op::TextConcat, 32, Reply::Success),
            Event::new(base + 3, Op::Box, 1, Reply::Success),
        ]);
    }
    assert_eq!(result.allocation_events(), events);

    // A free slot must never override a failed logical allocation.
    events.truncate(6);
    events.push(Event::new(6, Op::TextConcat, 32, Reply::Failure));
    let replay = MachineInput::new([], events.clone(), [], MachineLimits::generous()).unwrap();
    let failed = linked.execute(&replay).unwrap().observation;
    assert_eq!(failed.allocation_events(), events);
    assert_eq!(
        failed.outcome(),
        Some(&Outcome::ResourceAbort(ResourceAbort::OutOfMemory))
    );
}

#[test]
fn large_and_ninth_live_payloads_spill_without_aliasing() {
    let program = lowered(
        r#"module main;
        fn main() -> (text, Box<text>, Box<text>, Box<text>, Box<text>, text) !{alloc} {
            (text::clone("123456789012345678901234567890123"),
             box(text::clone("a")), box(text::clone("b")),
             box(text::clone("c")), box(text::clone("d")), text::clone("水"))
        }"#,
    );
    // One 33-byte string bypasses the pool. Four boxed texts then fill all
    // eight slots, so the final three-byte string must use the heap too.
    let result = compile(&program, &Options::default())
        .unwrap()
        .link_test_runtime(&counted_runtime(2, 36))
        .unwrap()
        .execute(&input([]))
        .unwrap();
    let boxed = |allocation_ordinal, text: &str| RuntimeValue::LogicalBox {
        allocation_ordinal,
        value: anvl_runtime::Boxed::new(RuntimeValue::Text(text.into())),
    };
    assert_eq!(
        result.observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Tuple(
            vec![
                RuntimeValue::Text("123456789012345678901234567890123".into()),
                boxed(2, "a"),
                boxed(4, "b"),
                boxed(6, "c"),
                boxed(8, "d"),
                RuntimeValue::Text("水".into()),
            ]
            .into()
        )))
    );
}
