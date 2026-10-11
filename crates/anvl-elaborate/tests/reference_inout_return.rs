//! Private copyback optimization: literal semantics and an isolated copy-cost bound.
use anvl_elaborate::compile_source;
use anvl_runtime::{
    EvaluationLimit, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload,
    RuntimeValue, TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;

#[path = "../examples/support/admission_alloc.rs"]
mod allocation;
#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

fn byte(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    }
}
fn array(values: &[u128]) -> RuntimeValue {
    RuntimeValue::Array(values.iter().copied().map(byte).collect())
}

// Owned input and output boundaries should transfer payloads, not recreate them.
// Compilation, admission and fixture clones are outside the measured interval.
fn measure_owned_handoff(target: TargetPointerWidth, length: usize, inout: bool) -> Vec<[u128; 3]> {
    let mode = if inout { "inout " } else { "" };
    let source = format!("module main; fn main({mode}input:[u8;{length}])->u8 !{{}} {{9_u8}}");
    let compiled = compile_source(source.as_bytes(), target).unwrap();
    let expected = RuntimeValue::Array((0..length).map(|i| byte((i % 251) as u128)).collect());
    let template =
        MachineInput::new([expected.clone()], [], [], MachineLimits::generous()).unwrap();
    let mut samples = Vec::with_capacity(7);
    for iteration in 0..8 {
        let input = template.clone();
        let base = allocation::reset();
        let start = std::time::Instant::now();
        let result = Interpreter::new(&compiled.graph, input)
            .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
            .run();
        let nanos = start.elapsed().as_nanos();
        let [requests, peak] = allocation::requests_and_peak(base);
        assert!(result.complete());
        assert_eq!(result.invalid(), None);
        assert_eq!(result.limit(), None);
        assert_eq!(result.outcome(), Some(&Outcome::Return(byte(9))));
        assert_eq!(
            result.inout_outputs(),
            if inout {
                std::slice::from_ref(&expected)
            } else {
                &[]
            }
        );
        assert_eq!(
            (
                result.audit().transitions(),
                result.audit().value_bytes(),
                result.audit().value_elements()
            ),
            // Literal evaluation and completed return each charge one byte.
            (1, 2, 2)
        );
        assert!(result.host_events().is_empty());
        assert!(result.allocation_events().is_empty());
        assert!(result.audit().drops().is_empty());
        assert!(result.audit().temporary_drops().is_empty());
        if iteration != 0 {
            samples.push([requests as u128, peak as u128, nanos]);
        }
    }
    samples
}

#[test]
#[ignore = "isolated handoff comparison; release with one test thread"]
fn measure_owned_handoff_variants() {
    if cfg!(debug_assertions) {
        panic!("release diagnostic only");
    }
    allocation::self_check();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for length in [256, 4096, 65536] {
            for inout in [false, true] {
                let samples = measure_owned_handoff(target, length, inout);
                eprintln!(
                    "OWNED_HANDOFF,{target:?},length={length},inout={inout},requests_peak_nanos={samples:?}"
                );
            }
        }
    }
}

#[test]
#[ignore = "isolated handoff allocation regression; release with one test thread"]
fn owned_handoffs_do_not_copy_payloads() {
    if cfg!(debug_assertions) {
        panic!("release diagnostic only");
    }
    allocation::self_check();
    let length = 65536;
    let ceiling = length * std::mem::size_of::<&RuntimeValue>() + 16_384;
    assert!(ceiling < length * std::mem::size_of::<RuntimeValue>());
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for sample in measure_owned_handoff(target, length, true) {
            assert!(
                sample[0] < ceiling as u128,
                "{target:?}: requested{} ceiling{ceiling}",
                sample[0]
            );
        }
    }
}

#[test]
fn recursive_permuted_copyback_preserves_both_callers_on_all_exits() {
    for (name, inner, outer, expected, panic, stopped) in [
        ("normal", "9_u8", "tag", [[2, 4], [3, 9]], false, false),
        (
            "child-panic",
            "1_u8/0_u8",
            "tag",
            [[1, 4], [3, 8]],
            true,
            false,
        ),
        (
            "outer-panic",
            "9_u8",
            "1_u8/0_u8",
            [[2, 4], [3, 9]],
            true,
            false,
        ),
        // An incomplete evaluator stop does not unwind unfinished calls. These
        // are diagnostic entry bindings, not a completed language result.
        (
            "limit",
            "9_u8",
            "while true {0_u8;};tag",
            [[1, 2], [7, 8]],
            false,
            true,
        ),
    ] {
        let source = format!(
            "module main; fn walk(inout a:[u8;2],inout b:[u8;2],depth:u8)->u8 !{{panic}} {{if depth==0_u8 {{a[0_usize]=3_u8;b[1_usize]=4_u8;{inner}}} else {{let tag=walk(inout b,inout a,0_u8);a[0_usize]=a[0_usize]+1_u8;b[1_usize]=b[1_usize]+1_u8;{outer}}}}} fn main(inout left:[u8;2],inout right:[u8;2])->u8 !{{panic}} {{walk(inout left,inout right,1_u8)}}"
        );
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled =
                compile_source(source.as_bytes(), target).unwrap_or_else(|e| panic!("{name}: {e}"));
            let limits = if stopped {
                MachineLimits::generous().with_transitions(200)
            } else {
                MachineLimits::generous()
            };
            let input =
                MachineInput::new([array(&[1, 2]), array(&[7, 8])], [], [], limits).unwrap();
            let result = Interpreter::new(&compiled.graph, input.clone())
                .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
                .run();
            assert_eq!(result.invalid(), None, "{name} {target:?}");
            assert_eq!(
                result.inout_outputs(),
                expected.map(|values| array(&values)),
                "{name} {target:?}"
            );
            assert_eq!(
                result.limit(),
                stopped.then_some(EvaluationLimit::Transitions)
            );
            assert_eq!(result.complete(), !stopped);
            if stopped {
                assert!(result.outcome().is_none());
            } else {
                assert_eq!(
                    result.semantic_observation(),
                    SsaInterpreter::new(&compiled.program, input).run()
                );
                if panic {
                    assert!(
                        matches!(result.outcome(),Some(Outcome::Panic(info)) if info.payload()==&PanicPayload::DivideByZero)
                    );
                } else {
                    assert_eq!(result.outcome(), Some(&Outcome::Return(byte(9))));
                }
            }
            assert!(result.host_events().is_empty());
            assert!(result.allocation_events().is_empty());
            assert!(result.audit().drops().is_empty());
            assert!(result.audit().temporary_drops().is_empty());
            // Frozen on the pre-optimization runtime; these are nonsemantic
            // accounting regressions, alongside the independent literal oracle.
            let (transitions, continuations, locals, bytes32, bytes64, elements) = match name {
                "normal" => (43, 7, 6, 58, 82, 50),
                "child-panic" => (28, 6, 5, 28, 36, 28),
                "outer-panic" => (45, 7, 6, 56, 80, 48),
                "limit" => (200, 7, 6, 132, 156, 163),
                _ => unreachable!(),
            };
            assert_eq!(
                (
                    result.audit().transitions(),
                    result.audit().maximum_continuations(),
                    result.audit().maximum_locals(),
                    result.audit().maximum_call_frames(),
                    result.audit().heap_objects(),
                    result.audit().value_bytes(),
                    result.audit().value_elements()
                ),
                (
                    transitions,
                    continuations,
                    locals,
                    2,
                    0,
                    if target == TargetPointerWidth::W32 {
                        bytes32
                    } else {
                        bytes64
                    },
                    elements
                )
            );
            eprintln!("INOUT_RETURN_AUDIT,{name},{target:?},{:?}", result.audit());
        }
    }
}

#[test]
#[ignore = "isolated allocation discriminator; release with one test thread"]
fn completed_inout_calls_do_not_clone_discarded_payloads() {
    if cfg!(debug_assertions) {
        panic!("release diagnostic only");
    }
    allocation::self_check();
    // Seven argument-evaluation copies remain allowed. Seven return copies must
    // not remain. Metadata gets1MiB slack; this is NOT a language/profile limit.
    let payload_copies = 7 * 4096 * std::mem::size_of::<RuntimeValue>();
    let ceiling = payload_copies + 1_048_576.min(payload_copies / 2);
    assert!(ceiling < 2 * payload_copies);
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut requests = Vec::new();
        for calls in [1, 8] {
            let source = format!(
                "module main; fn ignore(inout input:[u8;4096])->u8 !{{}} {{1_u8}} fn main(inout input:[u8;4096])->u8 !{{}} {{{}0_u8}}",
                "ignore(inout input);".repeat(calls)
            );
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let expected = RuntimeValue::Array(vec![byte(7); 4096].into());
            let input = MachineInput::new(
                [expected.clone()],
                [],
                [],
                MachineLimits::generous().with_value_elements(1_000_000),
            )
            .unwrap();
            for measured in [false, true] {
                let input = input.clone();
                let base = allocation::reset();
                let result = Interpreter::new(&compiled.graph, input)
                    .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
                    .run();
                let [bytes, peak] = allocation::requests_and_peak(base);
                assert!(result.complete());
                assert_eq!(result.outcome(), Some(&Outcome::Return(byte(0))));
                assert_eq!(result.inout_outputs(), std::slice::from_ref(&expected));
                assert_eq!(
                    (
                        result.audit().transitions(),
                        result.audit().value_bytes(),
                        result.audit().value_elements()
                    ),
                    if calls == 1 {
                        (5, 4100, 4101)
                    } else {
                        (33, 32786, 32794)
                    }
                );
                if measured {
                    eprintln!(
                        "INOUT_RETURN_COST,{target:?},calls={calls},requests={bytes},peak={peak},live_delta={},audit={:?}",
                        allocation::live() as i128 - base as i128,
                        result.audit()
                    );
                    requests.push(bytes);
                }
            }
        }
        let additional = requests[1].checked_sub(requests[0]).unwrap();
        assert!(
            additional < ceiling,
            "{target:?}: seven additional calls request{additional}, ceiling{ceiling}"
        );
    }
}

#[test]
#[ignore = "isolated allocation discriminator; release with one test thread"]
fn nested_inout_calls_copy_at_mutation_not_each_entry() {
    if cfg!(debug_assertions) {
        panic!("release diagnostic only");
    }
    allocation::self_check();
    // Compare wrapped and direct slopes to exclude the shared mutation/output
    // work. One extra layer may validate with two pointer stacks and one
    // (pointer, depth) stack, plus64KiB metadata, but must not copy the payload.
    let payload = 7 * 4096 * std::mem::size_of::<RuntimeValue>();
    let ceiling = (7
        * 4096
        * (2 * std::mem::size_of::<&RuntimeValue>()
            + std::mem::size_of::<(&RuntimeValue, usize)>())
        + 65_536)
        .min(payload - 1);
    assert!(ceiling < payload);
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut slopes = Vec::new();
        for wrapped in [false, true] {
            let mut requests = Vec::new();
            for calls in [1, 8] {
                let call = if wrapped { "wrap" } else { "leaf" };
                let source = format!(
                    "module main; fn leaf(inout input:[u8;4096])->u8 !{{panic}} {{input[0_usize]=input[0_usize]+1_u8;1_u8}} fn wrap(inout input:[u8;4096])->u8 !{{panic}} {{leaf(inout input)}} fn main(inout input:[u8;4096])->u8 !{{panic}} {{{}0_u8}}",
                    format!("{call}(inout input);").repeat(calls)
                );
                let compiled = compile_source(source.as_bytes(), target).unwrap();
                let input = MachineInput::new(
                    [RuntimeValue::Array(vec![byte(7); 4096].into())],
                    [],
                    [],
                    MachineLimits::generous().with_value_elements(1_000_000),
                )
                .unwrap();
                let mut expected = vec![byte(7); 4096];
                expected[0] = byte(if calls == 1 { 8 } else { 15 });
                let expected = RuntimeValue::Array(expected.into());
                for measured in [false, true] {
                    let input = input.clone();
                    let base = allocation::reset();
                    let result = Interpreter::new(&compiled.graph, input)
                        .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
                        .run();
                    let [bytes, peak] = allocation::requests_and_peak(base);
                    assert!(result.complete());
                    assert_eq!(result.invalid(), None);
                    assert_eq!(result.outcome(), Some(&Outcome::Return(byte(0))));
                    assert_eq!(result.inout_outputs(), std::slice::from_ref(&expected));
                    assert!(result.host_events().is_empty());
                    assert!(result.allocation_events().is_empty());
                    assert!(result.audit().drops().is_empty());
                    assert!(result.audit().temporary_drops().is_empty());
                    // The wrapper adds one array read and one byte return
                    // charge; direct calls have neither of those evaluations.
                    let bytes_per_call = (if wrapped { 12_302 } else { 8_205 })
                        + if target == TargetPointerWidth::W64 {
                            8
                        } else {
                            0
                        };
                    assert_eq!(
                        (
                            result.audit().transitions(),
                            result.audit().value_elements(),
                            result.audit().value_bytes()
                        ),
                        (
                            (if wrapped { 14 } else { 12 }) * u64::try_from(calls).unwrap() + 1,
                            (if wrapped { 12_300 } else { 8_202 }) * calls + 2,
                            bytes_per_call * calls + 2
                        )
                    );
                    if measured {
                        eprintln!(
                            "INOUT_ENTRY_COST,{target:?},wrapped={wrapped},calls={calls},requests={bytes},peak={peak},audit={:?}",
                            result.audit()
                        );
                        requests.push(bytes);
                    }
                }
            }
            let additional = requests[1].checked_sub(requests[0]).unwrap();
            slopes.push(additional);
        }
        let extra_layer = slopes[1].saturating_sub(slopes[0]);
        assert!(
            extra_layer < ceiling,
            "{target:?}: extra wrapped layer requests{extra_layer}, ceiling{ceiling}, slopes{slopes:?}"
        );
    }
}
