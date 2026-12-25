//! Reference-private call storage: independent values and unchanged logical work.
use anvl_elaborate::compile_source;
use anvl_runtime::{
    EvaluationLimit, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;

#[path = "../examples/support/admission_alloc.rs"]
mod allocation;

#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

#[test]
fn immutable_identity_does_not_enlarge_every_runtime_slot() {
    eprintln!(
        "IDENTITY_STORAGE,digest={},runtime={}",
        std::mem::size_of::<anvl_semantic::DigestDescriptor>(),
        std::mem::size_of::<RuntimeValue>()
    );
    assert!(std::mem::size_of::<RuntimeValue>() <= 32);
}

#[test]
#[ignore = "isolated identity allocation guard; run release with one test thread"]
fn identity_clones_do_not_allocate() {
    use anvl_semantic::DigestDescriptor;
    allocation::self_check();
    let original =
        DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
            .unwrap();
    let base = allocation::reset();
    let copies: [_; 128] = std::array::from_fn(|_| std::hint::black_box(original.clone()));
    let memory = allocation::requests_and_peak(base);
    assert!(copies.iter().all(|copy| copy == &original));
    assert_eq!(
        memory,
        [0, 0],
        "immutable identity clones must not allocate"
    );
}

#[test]
#[ignore = "isolated allocation guard; run release with one test thread"]
fn scalar_input_shape_avoids_temporary_allocations() {
    allocation::self_check();
    let arguments = vec![byte(42); 4096];
    let limits = MachineLimits::generous().with_value_bytes(1);
    let base = allocation::reset();
    let input = MachineInput::new(arguments, [], [], limits).unwrap();
    let memory = allocation::requests_and_peak(base);
    assert_eq!(input.arguments().len(), 4096);
    assert!(input.arguments().iter().all(|value| *value == byte(42)));
    assert!(matches!(
        MachineInput::new([byte(42)], [], [], limits.with_value_bytes(0)),
        Err(anvl_runtime::InvalidInput::ValueSizeOverflow)
    ));
    assert_eq!(
        memory,
        [0, 0],
        "scalar validation allocated temporary storage"
    );
}

fn byte(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    }
}

#[test]
fn materialized_read_and_later_writes_keep_independent_source_values() {
    use anvl_runtime::ReferenceCostPolicy;
    use anvl_ssa::SsaInterpreter;
    let source = b"module main; fn edit(inout input:[u8;2])->u8 !{panic} {let old=input;input[0_usize]=9_u8;let seen=input;input[0_usize]=3_u8;old[0_usize]*10_u8+seen[0_usize]+input[0_usize]} fn main(inout input:[u8;2])->u8 !{panic} {edit(inout input)}";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source, target).unwrap();
        let input = MachineInput::new(
            [RuntimeValue::Array(vec![byte(7), byte(8)].into())],
            [],
            [],
            MachineLimits::generous(),
        )
        .unwrap();
        let ssa = SsaInterpreter::new(&compiled.program, input.clone()).run();
        assert_eq!(ssa.outcome(), Some(&Outcome::Return(byte(82))));
        assert_eq!(
            ssa.inout_outputs(),
            &[RuntimeValue::Array(vec![byte(3), byte(8)].into())]
        );
        for policy in [
            ReferenceCostPolicy::Legacy,
            ReferenceCostPolicy::BorrowedIndexV1,
        ] {
            let observed = Interpreter::new(&compiled.graph, input.clone())
                .with_cost_policy(policy)
                .run();
            assert!(observed.complete());
            assert_eq!(observed.outcome(), ssa.outcome());
            assert_eq!(observed.inout_outputs(), ssa.inout_outputs());
        }
    }
}

#[test]
fn earlier_argument_captures_a_value_not_a_live_binding() {
    for mutation in ["bytes[0_usize] = 7_u8;", "bytes = [7_u8,8_u8];"] {
        let program = |argument: &str| {
            format!(
                "module main; fn keep(input:[u8;2],ignored:u8)->u8 !{{panic}} {{input[0_usize]}} fn main()->u8 !{{panic}} {{var bytes=[1_u8,2_u8];let before=bytes;let seen=keep({argument},{{{mutation}0_u8}});seen*10_u8+bytes[0_usize]}}"
            )
        };
        // ACC-002 keeps every read argument active through the call, so the
        // caller cannot change it meanwhile. Decision 0025, item 8, asks for
        // an explicit copy instead, which must not follow the later change.
        let changed = compile_source(program("bytes").as_bytes(), TargetPointerWidth::W64);
        assert!(changed.err().unwrap().contains("O4004"), "{mutation}");
        let source = program("before");
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
            let reference = Interpreter::new(&compiled.graph, input.clone())
                .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
                .run();
            let ssa = SsaInterpreter::new(&compiled.program, input).run();
            for observed in [reference.semantic_observation(), ssa] {
                assert!(observed.complete(), "{target:?} {mutation}: {observed:?}");
                // Earlier captured1 and later caller7, not the live-alias result77.
                assert_eq!(observed.outcome(), Some(&Outcome::Return(byte(17))));
                assert!(observed.host_events().is_empty());
                assert!(observed.allocation_events().is_empty());
            }
        }
    }
}

#[test]
fn shared_recursive_parameter_restores_its_caller_version() {
    let source = b"module main; fn peek(input:[u8;2],depth:u8)->u8 !{panic} {if depth==0_u8 {input[0_usize]} else {let child=[3_u8,4_u8];let seen=peek(child,0_u8);seen+input[0_usize]+input[1_usize]}} fn main()->u8 !{panic} {let original=[7_u8,8_u8];peek(original,1_u8)}";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source, target).unwrap();
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        let reference = Interpreter::new(&compiled.graph, input.clone())
            .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
            .run();
        let ssa = SsaInterpreter::new(&compiled.program, input).run();
        for observed in [reference.semantic_observation(), ssa] {
            assert!(observed.complete());
            // Child first3 plus restored caller7+8, not child3+3+4.
            assert_eq!(observed.outcome(), Some(&Outcome::Return(byte(18))));
        }
    }
}

#[test]
fn raw_later_move_consumes_the_binding_but_preserves_the_captured_value() {
    use anvl_runtime::{
        BinderId, CallArgument, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition,
        ExecutableGraphBuilder, Parameter, ParameterMode, SemanticOp,
    };
    use anvl_semantic::DigestDescriptor;
    let subject = |digit: char| {
        DigestDescriptor::parse(
            "anvl-digest/1",
            "definition-v2",
            "sha256",
            &digit.to_string().repeat(64),
        )
        .unwrap()
    };
    for (array, elements, bytes) in [
        (RuntimeValue::Array(vec![byte(1), byte(2)].into()), 33, 20),
        // Raw affine input retains its old behavior; not a source Copy claim.
        (
            RuntimeValue::Array(vec![RuntimeValue::Text("a".into())].into()),
            23,
            10,
        ),
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let caller = subject('a');
            let callee = subject('b');
            let root = BinderId::new(caller.clone(), 0, 0);
            let first = BinderId::new(callee.clone(), 0, 0);
            let second = BinderId::new(callee.clone(), 0, 1);
            let mut builder =
                ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
            let first_read = builder
                .add_node(
                    callee.clone(),
                    SemanticOp::LocalRead {
                        binder: first.clone(),
                    },
                )
                .unwrap();
            let second_read = builder
                .add_node(
                    callee.clone(),
                    SemanticOp::LocalRead {
                        binder: second.clone(),
                    },
                )
                .unwrap();
            let result = builder
                .add_node(
                    callee.clone(),
                    SemanticOp::Tuple(vec![first_read, second_read].into()),
                )
                .unwrap();
            let function = builder
                .add_definition(ExecutableDefinition::new(
                    callee,
                    [
                        Parameter::new(first, ParameterMode::Read),
                        Parameter::new(second, ParameterMode::Read),
                    ],
                    result,
                ))
                .unwrap();
            let captured = builder
                .add_node(
                    caller.clone(),
                    SemanticOp::LocalRead {
                        binder: root.clone(),
                    },
                )
                .unwrap();
            let moved = builder
                .add_node(
                    caller.clone(),
                    SemanticOp::Move {
                        binder: root.clone(),
                    },
                )
                .unwrap();
            let call = builder
                .add_node(
                    caller.clone(),
                    SemanticOp::Call {
                        definition: function,
                        arguments: vec![
                            CallArgument::new(captured, ParameterMode::Read, None),
                            CallArgument::new(moved, ParameterMode::Read, None),
                        ]
                        .into(),
                    },
                )
                .unwrap();
            let entry = builder
                .add_definition(ExecutableDefinition::new(
                    caller,
                    [Parameter::new(root, ParameterMode::Inout)],
                    call,
                ))
                .unwrap();
            let graph = builder.finish(entry).unwrap();
            let result = Interpreter::new(
                &graph,
                MachineInput::new([array.clone()], [], [], MachineLimits::generous()).unwrap(),
            )
            .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
            .run();
            assert!(result.complete());
            assert_eq!(
                result.outcome(),
                Some(&Outcome::Return(RuntimeValue::Tuple(
                    vec![array.clone(), array.clone()].into()
                )))
            );
            assert!(
                result.inout_outputs().is_empty(),
                "moved caller binding must be absent"
            );
            // Four input-shaped evaluations plus tuple construction and two
            // tuple-valued function completions; no private sharing discount.
            assert_eq!(
                (
                    result.audit().value_elements(),
                    result.audit().value_bytes(),
                    result.audit().transitions()
                ),
                (elements, bytes, 6)
            );
            assert!(result.audit().drops().is_empty());
            assert!(result.audit().temporary_drops().is_empty());
        }
    }
}

#[test]
fn read_call_charges_are_cumulative_not_deduplicated() {
    let source = b"module main; fn echo(input:[u8;2])->[u8;2] !{} {input} fn wrap(input:[u8;2])->[u8;2] !{} {echo(input)} fn main(input:[u8;2])->[u8;2] !{} {wrap(input)}";
    let array = RuntimeValue::Array(vec![byte(7), byte(8)].into());
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source, target).unwrap();
        let run = |limits| {
            Interpreter::new(
                &compiled.graph,
                MachineInput::new([array.clone()], [], [], limits).unwrap(),
            )
            .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
            .run()
        };
        let baseline = run(MachineLimits::generous());
        eprintln!(
            "REFERENCE_CALL_ACCOUNTING,{target:?},{:?}",
            baseline.audit()
        );
        assert_eq!(baseline.outcome(), Some(&Outcome::Return(array.clone())));
        // Three evaluated local reads and three function completions each
        // charge one three-element/two-byte array:18 elements and12 bytes.
        assert_eq!(baseline.audit().value_elements(), 18);
        assert_eq!(baseline.audit().value_bytes(), 12);
        // Two call nodes plus three reads; three live call scopes/binders,
        // with two internal frames (the entry frame is not counted).
        assert_eq!(
            (
                baseline.audit().transitions(),
                baseline.audit().maximum_continuations(),
                baseline.audit().maximum_locals(),
                baseline.audit().maximum_call_frames()
            ),
            (5, 3, 3, 2)
        );
        for (limits, expected) in [
            (
                MachineLimits::generous()
                    .with_value_elements(18)
                    .with_value_bytes(12)
                    .with_transitions(5)
                    .with_continuations(3)
                    .with_locals(3)
                    .with_frames(2),
                None,
            ),
            (
                MachineLimits::generous().with_value_elements(17),
                Some(EvaluationLimit::ValueElements),
            ),
            (
                MachineLimits::generous().with_value_bytes(11),
                Some(EvaluationLimit::ValueBytes),
            ),
            (
                MachineLimits::generous().with_transitions(4),
                Some(EvaluationLimit::Transitions),
            ),
            (
                MachineLimits::generous().with_continuations(2),
                Some(EvaluationLimit::Continuations),
            ),
            (
                MachineLimits::generous().with_locals(2),
                Some(EvaluationLimit::Locals),
            ),
            (
                MachineLimits::generous().with_frames(1),
                Some(EvaluationLimit::Frames),
            ),
        ] {
            let result = run(limits);
            assert_eq!(result.limit(), expected);
            assert_eq!(result.invalid(), None);
            assert_eq!(result.complete(), expected.is_none());
            if expected.is_none() {
                assert_eq!(result.outcome(), Some(&Outcome::Return(array.clone())));
            }
        }
    }
}

#[test]
fn last_read_argument_stays_live_during_callee_array_construction() {
    use anvl_runtime::ReferenceCostPolicy::ElementChargeV2;
    let source = b"module main;
        fn pair(first:[u8;4096])->u8 !{panic} {
            let second = [9_u8;4096];
            first[0_usize] + second[4095_usize]
        }
        fn main()->u8 !{panic} { let data = [7_u8;4096]; pair(data) }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source, target).unwrap();
        let input = |limits| MachineInput::new([], [], [], limits).unwrap();
        let reference = Interpreter::new(&compiled.graph, input(MachineLimits::generous()))
            .with_cost_policy(ElementChargeV2)
            .run();
        assert_eq!(reference.outcome(), Some(&Outcome::Return(byte(16))));

        // The caller no longer uses data, but the callee still needs its full
        // payload. At repeat preflight both arrays and the seed are live.
        // Only SSA uses a live limit; reference work is cumulative.
        let run = |limits| {
            SsaInterpreter::new(&compiled.program, input(limits))
                .with_cost_policy(ElementChargeV2)
                .run()
        };
        let exact = MachineLimits::generous()
            .with_value_elements(2 * 4097 + 1)
            .with_value_bytes(2 * 4096 + 1);
        assert_eq!(run(exact), reference.semantic_observation());
        for (limit, reason) in [
            (
                exact.with_value_elements(8194),
                EvaluationLimit::ValueElements,
            ),
            (exact.with_value_bytes(8192), EvaluationLimit::ValueBytes),
        ] {
            let stopped = run(limit);
            assert_eq!(stopped.limit(), Some(reason));
            assert_eq!(stopped.invalid(), None);
            assert_eq!(stopped.outcome(), None);
        }
    }
}

#[test]
#[ignore = "isolated allocation discriminator; run release with one test thread"]
fn repeated_read_calls_do_not_recopy_large_payloads() {
    check_read_allocations(anvl_runtime::ReferenceCostPolicy::Legacy);
    check_read_allocations(anvl_runtime::ReferenceCostPolicy::ElementChargeV2);
}

fn check_read_allocations(policy: anvl_runtime::ReferenceCostPolicy) {
    allocation::self_check();
    if cfg!(debug_assertions) {
        panic!("release diagnostic only");
    }
    // Seven full4096-slot payload copies alone exceed this diagnostic ceiling.
    // Not an ANVL logical limit, stable profile, RSS budget or timing promise.
    // Keep the guard discriminating when runtime slots become smaller: seven
    // accidental copies must still exceed it by at least a factor of two.
    let ceiling = 2_000_000.min(7 * 4096 * std::mem::size_of::<RuntimeValue>() / 2);
    assert!(7 * 4096 * std::mem::size_of::<RuntimeValue>() > ceiling);
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut requests = Vec::new();
        for calls in [1, 8] {
            let source = format!(
                "module main; fn ignore(input:[u8;4096])->u8 !{{}} {{1_u8}} fn main(input:[u8;4096])->u8 !{{}} {{{}0_u8}}",
                "ignore(input);".repeat(calls)
            );
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let input = MachineInput::new(
                [RuntimeValue::Array(vec![byte(0); 4096].into())],
                [],
                [],
                MachineLimits::generous().with_value_elements(1_000_000),
            )
            .unwrap();
            for measured in [false, true] {
                let input = input.clone();
                let base = allocation::reset();
                let result = Interpreter::new(&compiled.graph, input)
                    .with_cost_policy(policy)
                    .run();
                let memory = allocation::requests_and_peak(base);
                assert!(result.complete(), "{result:?}");
                assert_eq!(result.outcome(), Some(&Outcome::Return(byte(0))));
                if measured {
                    eprintln!(
                        "REFERENCE_CALL_COST,{target:?},calls={calls},requests={},peak={},live_delta={},policy={policy:?}",
                        memory[0],
                        memory[1],
                        allocation::live() as i128 - base as i128
                    );
                    requests.push(memory[0]);
                }
            }
        }
        let additional = requests[1].checked_sub(requests[0]).unwrap();
        assert!(
            additional < ceiling,
            "{target:?}: seven additional calls request {additional} bytes, ceiling {ceiling}"
        );
    }
}

#[test]
#[ignore = "isolated metadata allocation discriminator; run release with one test thread"]
fn alternating_shared_calls_reuse_metadata_across_bindings() {
    allocation::self_check();
    if cfg!(debug_assertions) {
        panic!("release diagnostic only");
    }
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut requests = Vec::new();
        for pairs in [1, 8] {
            let source = format!(
                "module main; fn peek(input:[u8;4096])->u8 !{{panic}} {{input[0_usize]}} fn main(left:[u8;4096],right:[u8;4096])->u8 !{{panic}} {{var sum=0_u8;{}sum}}",
                "sum=sum+peek(left);sum=sum+peek(right);".repeat(pairs)
            );
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let input = MachineInput::new(
                [
                    RuntimeValue::Array(vec![byte(1); 4096].into()),
                    RuntimeValue::Array(vec![byte(2); 4096].into()),
                ],
                [],
                [],
                MachineLimits::generous().with_value_elements(1_000_000),
            )
            .unwrap();
            let base = allocation::reset();
            let result = Interpreter::new(&compiled.graph, input)
                .with_cost_policy(anvl_runtime::ReferenceCostPolicy::Legacy)
                .run();
            let memory = allocation::requests_and_peak(base);
            assert!(result.complete(), "{result:?}");
            assert_eq!(
                result.outcome(),
                Some(&Outcome::Return(byte(3 * pairs as u128)))
            );
            assert!(result.host_events().is_empty());
            assert!(result.allocation_events().is_empty());
            eprintln!(
                "METADATA_LIFETIME,{target:?},pairs={pairs},requested={},peak={},elements={},bytes={}",
                memory[0],
                memory[1],
                result.audit().value_elements(),
                result.audit().value_bytes()
            );
            requests.push(memory[0]);
        }
        // Fourteen additional calls must not rebuild full4096-entry validation
        // worklists. This allows128KiB bookkeeping; it is not a runtime budget.
        let additional = requests[1].saturating_sub(requests[0]);
        assert!(
            additional < 131_072,
            "{target:?}: extra calls requested {additional}"
        );
    }
}
