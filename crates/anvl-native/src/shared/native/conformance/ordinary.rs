use super::{NativeError, NonZeroUsize, Options, compile, input, lowered, runtime_fixture};
use anvl_runtime::{
    AllocationOperation as Op, AllocationResponse as Reply, AllocationTranscriptEntry as Event,
    EvaluationLimit, InvalidInput, MachineInput, MachineLimits, Outcome, PanicPayload,
    ResourceAbort, RuntimeValue,
};

fn limited(limits: MachineLimits) -> MachineInput {
    MachineInput::new([], [], [], limits)
        .unwrap()
        .with_sufficient_resources()
}

#[test]
fn ordinary_receipts_preserve_limits_and_storage_checks() {
    let p = lowered(
        r#"module main;
        fn main() -> bool !{alloc, panic} {
            let a = text::clone("123456789012345678901234567890123");
            let b = text::from_char('🦀');
            let pair = text::concat(a, b);
            let n = box(text::byte_len(pair));
            unbox(take n) == 37_usize
        }"#,
    );
    let artifact = compile(&p, &Options::default()).unwrap();
    let linked = artifact.link(NonZeroUsize::MIN).unwrap();
    let limits = MachineLimits::generous()
        .with_allocator_requests(4)
        .with_trace_events(4);
    let exact = limited(limits);
    let full = linked.execute(&exact).unwrap().observation;
    assert_eq!(
        full.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
    assert_eq!(
        full.allocation_events(),
        [
            Event::new(0, Op::TextClone, 33, Reply::Success),
            Event::new(1, Op::TextFromChar, 4, Reply::Success),
            Event::new(2, Op::TextConcat, 37, Reply::Success),
            Event::new(3, Op::Box, 1, Reply::Success),
        ]
    );
    let local = linked.execute_ordinary(&exact).unwrap().observation;
    assert_eq!(local.outcome(), full.outcome());
    assert!(local.allocation_events().is_empty());
    for (requests, trace, stop) in [
        (3, 4, EvaluationLimit::AllocatorRequests),
        (4, 3, EvaluationLimit::TraceEvents),
        (3, 3, EvaluationLimit::AllocatorRequests),
    ] {
        let machine = limited(
            limits
                .with_allocator_requests(requests)
                .with_trace_events(trace),
        );
        assert_eq!(
            linked.execute_ordinary(&machine).err(),
            Some(NativeError::Incomplete(stop))
        );
    }
    let infra = Some(NativeError::Protocol("runtime infrastructure failure"));
    for cap in [limits.with_heap_objects(3), limits.with_value_bytes(32)] {
        assert_eq!(linked.execute_ordinary(&limited(cap)).err(), infra);
    }
    // A successful ordinary run must not send requests, even if replies would succeed.
    let trap = runtime_fixture(
        "native_owned_runtime.h",
        "send_report(24,ALLOC_REQUEST);",
        "infrastructure(35);",
    );
    let trapped = artifact.link_test_runtime(&trap).unwrap();
    assert_eq!(trapped.execute(&exact).err(), infra);
    assert_eq!(
        trapped
            .execute_ordinary(&exact)
            .unwrap()
            .observation
            .outcome(),
        full.outcome()
    );
    let bad = runtime_fixture(
        "native_owned_runtime.h",
        "put64(report,allocation_ordinal);",
        "put64(report,allocation_ordinal-1);",
    );
    let short = limited(limits.with_allocator_requests(3));
    assert_eq!(
        artifact
            .link_test_runtime(&bad)
            .unwrap()
            .execute_ordinary(&short)
            .err(),
        Some(NativeError::Protocol("allocator request binding"))
    );
    // The 33-byte clone needs physical storage even after logical success.
    let fail = runtime_fixture(
        "native_owned_runtime.h",
        "pointer=malloc(size?(size_t)size:1);",
        "pointer=NULL;",
    );
    assert_eq!(
        artifact
            .link_test_runtime(&fail)
            .unwrap()
            .execute_ordinary(&exact)
            .err(),
        infra
    );
}

// Source elaboration has no try_box arm. As in tests/shared_heap.rs, use
// checked prelude identities and lower a typed graph through both verifiers.
fn conditional_try_box() -> crate::shared::VerifiedLoweredProgram {
    use anvl_runtime::{
        ExecutableGraphBuilder, RuntimeNominalSubjects, SemanticOp as S, TargetPointerWidth,
    };
    use anvl_ssa::{LoweringParameter, LoweringSignature, Ownership, SsaType};
    use anvl_type::{CanonicalType, Effect, PrimitiveType};

    let mut budget = anvl_semantic::AdmissionBudget::new(
        anvl_semantic::AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap(),
    );
    let seed = anvl_elaborate::compile_source_with_admission(
        br#"module main; fn main(f: bool) -> bool !{alloc} {
            let t = text::clone("x");
            if f { let attempt: Result<Box<u8>, AllocError> = Result::Ok(box(1_u8)); };
            text::byte_len(t) == 1_usize
        }"#,
        TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap()
    .graph;
    let context = seed.nominal_context().unwrap();
    let subjects = RuntimeNominalSubjects::new(
        context.builtin_subject("Result").unwrap().clone(),
        context.builtin_subject("AllocError").unwrap().clone(),
    );
    let mut graph = ExecutableGraphBuilder::new(seed.schema())
        .nominal_context(context)
        .runtime_nominals(subjects.clone());
    // Replace Ok(box(x)) with try_box({x}), retaining all node indices,
    // the affine binding and its drop on the taken branch.
    let mut boxed = None;
    for (index, node) in seed.nodes().iter().enumerate() {
        let mut facts = node.facts().clone();
        let op = match node.operation() {
            S::Allocate {
                operation: Op::Box,
                arguments,
            } => {
                let [arg] = arguments.as_ref() else {
                    unreachable!()
                };
                assert!(boxed.replace(index).is_none());
                facts = anvl_runtime::ExecutableNodeFacts::new(
                    seed.nodes()[arg.get() as usize]
                        .facts()
                        .canonical_type()
                        .clone(),
                    [],
                    facts.value_category(),
                    facts.access(),
                    facts.provenance_ordinal().unwrap(),
                );
                S::Block {
                    statements: Box::new([]),
                    tail: Some(*arg),
                }
            }
            S::ConstructVariant {
                definition,
                variant_ordinal: 0,
                payload: Some(value),
            } => {
                assert_eq!(definition, subjects.result());
                assert_eq!(boxed.take(), Some(value.get() as usize));
                S::Allocate {
                    operation: Op::TryBox,
                    arguments: Box::new([*value]),
                }
            }
            op => op.clone(),
        };
        graph
            .add_typed_node(node.subject().owner().clone(), facts, op)
            .unwrap();
    }
    assert!(boxed.is_none());
    let [main] = seed.definitions() else {
        unreachable!()
    };
    let entry = graph.add_definition(main.clone()).unwrap();
    let graph = graph
        .finish_with_admission_budget(entry, &mut budget)
        .unwrap();
    let boolean = SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool));
    let param = LoweringParameter::new(
        main.parameters()[0].binder().clone(),
        boolean.clone(),
        Ownership::Copy,
    );
    let ssa = anvl_ssa::lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new([param], boolean, [Effect::Alloc]),
        )],
        anvl_elaborate::CompilationLimits::default().ssa,
    )
    .unwrap()
    .admit(&mut budget)
    .unwrap();
    crate::shared::lower_and_verify(
        &ssa,
        super::host_target(),
        crate::shared::Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap()
}

#[test]
fn ordinary_falls_back_for_scripts_fallibility_and_box_results() {
    let p = lowered(
        r#"module main; fn main() -> bool !{alloc} { let t = text::clone("x"); t == "x" }"#,
    );
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap();
    let event = Event::new(0, Op::TextClone, 1, Reply::Failure);
    let script = MachineInput::new([], [event.clone()], [], MachineLimits::generous())
        .unwrap()
        .with_sufficient_resources();
    let failed = linked.execute_ordinary(&script).unwrap().observation;
    assert_eq!(failed.allocation_events(), [event]);
    assert_eq!(
        failed.outcome(),
        Some(&Outcome::ResourceAbort(ResourceAbort::OutOfMemory))
    );
    let empty = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    assert_eq!(
        linked.execute_ordinary(&empty).err(),
        Some(NativeError::InvalidInput(
            InvalidInput::MissingAllocatorResponse
        ))
    );

    let p = conditional_try_box();
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap();
    let skipped = linked
        .execute_ordinary(&input([RuntimeValue::Bool(false)]))
        .unwrap()
        .observation;
    assert_eq!(
        skipped.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
    assert_eq!(
        skipped.allocation_events(),
        [Event::new(0, Op::TextClone, 1, Reply::Success)]
    );
    assert_eq!(
        linked
            .execute_ordinary(&input([RuntimeValue::Bool(true)]))
            .err(),
        Some(NativeError::InvalidInput(
            InvalidInput::MissingAllocatorResponse
        ))
    );

    let events = [
        Event::new(0, Op::TextClone, 1, Reply::Success),
        Event::new(1, Op::TryBox, 1, Reply::Failure),
    ];
    let scripted = MachineInput::new(
        [RuntimeValue::Bool(true)],
        events.clone(),
        [],
        MachineLimits::generous(),
    )
    .unwrap()
    .with_sufficient_resources();
    let caught = linked.execute_ordinary(&scripted).unwrap().observation;
    assert_eq!(caught.allocation_events(), events);
    assert_eq!(
        caught.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );

    let p = lowered("module main;fn main()->Box<u8> !{alloc}{box(7_u8)}");
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap();
    let returned = linked.execute_ordinary(&input([])).unwrap().observation;
    assert_eq!(
        returned.outcome(),
        Some(&Outcome::Return(RuntimeValue::LogicalBox {
            allocation_ordinal: 0,
            value: anvl_runtime::Boxed::new(RuntimeValue::Unsigned {
                width: anvl_runtime::IntegerWidth::W8,
                value: 7,
            }),
        }))
    );
    assert_eq!(
        returned.allocation_events(),
        [Event::new(0, Op::Box, 1, Reply::Success)]
    );
}

#[test]
fn ordinary_panic_before_an_unfunded_request_keeps_its_site() {
    let p = lowered(
        r#"module main; fn main() -> bool !{alloc, panic} {
        let t = text::clone("x");
        assert(text::byte_len(t) == 2_usize);
        let later = text::clone("a"); later == "b"
    }"#,
    );
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap();
    let machine = limited(MachineLimits::generous().with_allocator_requests(1));
    let full = linked.execute(&machine).unwrap().observation;
    assert!(
        matches!(full.outcome(), Some(Outcome::Panic(p)) if p.payload() == &PanicPayload::AssertionFailed)
    );
    let local = linked.execute_ordinary(&machine).unwrap().observation;
    assert_eq!(local.outcome(), full.outcome());
    assert!(local.allocation_events().is_empty());
}

#[test]
fn ordinary_plain_text_keeps_the_wire_decoder() {
    let p = lowered(r#"module main;fn main(src:text)->text !{alloc,panic}{text::concat(src,"!")}"#);
    let artifact = compile(&p, &Options::default()).unwrap();
    let linked = artifact.link(NonZeroUsize::MIN).unwrap();
    let machine = input([RuntimeValue::Text("é\0🦀".into())]);
    let expected = Outcome::Return(RuntimeValue::Text("é\0🦀!".into()));
    let full = linked.execute(&machine).unwrap().observation;
    assert_eq!(full.outcome(), Some(&expected));
    assert_eq!(
        full.allocation_events(),
        [Event::new(0, Op::TextConcat, 8, Reply::Success)]
    );
    let local = linked.execute_ordinary(&machine).unwrap().observation;
    assert_eq!(local.outcome(), Some(&expected));
    assert!(local.allocation_events().is_empty());

    let bad = runtime_fixture(
        "native_aggregate_runtime.h",
        "value_write((const unsigned char *)(uintptr_t)get64(bytes),length);",
        "const unsigned char invalid[8]={0xff};value_write(invalid,sizeof invalid);",
    );
    assert_eq!(
        artifact
            .link_test_runtime(&bad)
            .unwrap()
            .execute_ordinary(&machine)
            .err(),
        Some(NativeError::Protocol("value UTF-8"))
    );
}

#[test]
fn ordinary_requires_explicit_opt_in_and_consumed_receipts() {
    let p = lowered(r#"module main;fn main()->bool !{alloc}{let s=text::clone("x");s=="x"}"#);
    let artifact = compile(&p, &Options::default()).unwrap();
    let machine = input([]);
    // Force the legacy sufficient-only flag, even for an ordinary call.
    // The worker must ask the parent, which refuses a premature request.
    let legacy = runtime_fixture(
        "native_runtime.c",
        "const unsigned char *start = start_frame;",
        "put32(start_frame+8,1);const unsigned char *start = start_frame;",
    );
    let linked = artifact.link_test_runtime(&legacy).unwrap();
    assert_eq!(
        linked
            .execute(&machine)
            .unwrap()
            .observation
            .allocation_events(),
        [Event::new(0, Op::TextClone, 1, Reply::Success)]
    );
    assert_eq!(
        linked.execute_ordinary(&machine).err(),
        Some(NativeError::Protocol("allocator request binding"))
    );

    let missing = runtime_fixture(
        "native_runtime.c",
        "    owned_normal_exit();",
        "    (void)anvl_owned(OWN_REQUEST,2,1,0,0,0); owned_normal_exit();",
    );
    assert_eq!(
        artifact
            .link_test_runtime(&missing)
            .unwrap()
            .execute_ordinary(&machine)
            .err(),
        Some(NativeError::Protocol("runtime infrastructure failure"))
    );
}

#[test]
fn ordinary_slice_counts_bytes_and_only_requests_valid_ranges() {
    let p = lowered(
        r#"module main;
        fn main(valid: bool) -> text !{alloc} {
            if valid {
                let src = text::clone("a🦀é水");
                match text::slice(src, 1, 3) {
                    Option::Some(piece) => take piece,
                    Option::None => "missing",
                }
            } else {
                match text::slice("a🦀é水", 1, 5) {
                    Option::Some(piece) => take piece,
                    Option::None => "missing",
                }
            }
        }"#,
    );
    let artifact = compile(&p, &Options::default()).unwrap();
    let linked = artifact.link(NonZeroUsize::MIN).unwrap();
    let machine = |valid, requests, trace| {
        let limits = MachineLimits::generous()
            .with_allocator_requests(requests)
            .with_trace_events(trace);
        MachineInput::new([RuntimeValue::Bool(valid)], [], [], limits)
            .unwrap()
            .with_sufficient_resources()
    };
    // The slice spans two scalars but six UTF-8 bytes. An out-of-range
    // endpoint is not a byte position and must not consume a receipt.
    let events = [
        Event::new(0, Op::TextClone, 10, Reply::Success),
        Event::new(1, Op::TextSlice, 6, Reply::Success),
    ];
    for (valid, text, count) in [(false, "missing", 0), (true, "🦀é", 2)] {
        let expected = Outcome::Return(RuntimeValue::Text(text.into()));
        let exact = machine(valid, 2, 2);
        let full = linked.execute(&exact).unwrap().observation;
        assert_eq!(full.outcome(), Some(&expected));
        assert_eq!(full.allocation_events(), &events[..count]);
        let local = linked.execute_ordinary(&exact).unwrap().observation;
        assert_eq!(local.outcome(), Some(&expected));
        assert!(local.allocation_events().is_empty());
    }
    for (requests, trace, stop) in [
        (1, 2, EvaluationLimit::AllocatorRequests),
        (2, 1, EvaluationLimit::TraceEvents),
        (1, 1, EvaluationLimit::AllocatorRequests),
    ] {
        let short = machine(true, requests, trace);
        let expected = Some(NativeError::Incomplete(stop));
        assert_eq!(linked.execute(&short).err(), expected);
        assert_eq!(linked.execute_ordinary(&short).err(), expected);
    }
    for unknown in [7, 10] {
        let bad = runtime_fixture(
            "native_owned_runtime.h",
            "if (op==OWN_REQUEST) {",
            &format!("if (op==OWN_REQUEST) {{ if (a==8) a={unknown};"),
        );
        let altered = artifact.link_test_runtime(&bad).unwrap();
        let exact = machine(true, 2, 2);
        let error = Some(NativeError::Protocol("runtime infrastructure failure"));
        assert_eq!(altered.execute(&exact).err(), error);
        assert_eq!(altered.execute_ordinary(&exact).err(), error);
    }
}
