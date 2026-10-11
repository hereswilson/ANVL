//! Literal callback oracles. These fixtures intentionally have no OS handles.
use anvl_runtime::{
    EXECUTABLE_GRAPH_SCHEMA, EvaluationLimit, ExecutableDefinition, ExecutableGraph,
    ExecutableGraphBuilder, HostResponse, HostTranscriptEntry, Interpreter, InvalidInput,
    MachineInput, MachineLimits, Outcome, RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_semantic::DigestDescriptor;

fn graph(target: TargetPointerWidth, count: usize) -> ExecutableGraph {
    let owner =
        DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"a".repeat(64))
            .unwrap();
    let mut builder =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
    let mut calls = Vec::new();
    for _ in 0..count {
        calls.push(
            builder
                .add_node(
                    owner.clone(),
                    SemanticOp::HostCall {
                        capability: "test.trace".into(),
                        operation: "emit".into(),
                        arguments: Box::new([]),
                    },
                )
                .unwrap(),
        );
    }
    let root = builder
        .add_node(
            owner.clone(),
            SemanticOp::Block {
                tail: calls.pop(),
                statements: calls.into_boxed_slice(),
            },
        )
        .unwrap();
    let entry = builder
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    builder.finish(entry).unwrap()
}

#[test]
fn live_callback_runs_once_per_request_in_order_and_keeps_a_bounded_summary() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let graph = graph(target, 3);
        let mut calls = 0;
        let output = Interpreter::new(
            &graph,
            MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
        )
        .run_with_host(&mut |request| {
            assert_eq!(request.ordinal(), calls);
            assert_eq!(request.capability(), "test.trace");
            assert_eq!(request.operation(), "emit");
            assert!(request.arguments().is_empty());
            calls += 1;
            Ok(HostResponse::Value(RuntimeValue::Bool(calls == 3)))
        });
        assert_eq!(calls, 3);
        assert!(output.complete());
        assert_eq!(
            output.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
        assert_eq!(output.summary().host_attempts, 3);
        assert_eq!(output.summary().host_responses, 3);
        assert!(!output.summary().counter_overflow);
    }
}

#[test]
fn both_limits_stop_before_the_next_callback() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for cap in [0, 2] {
            for (limits, expected) in [
                (
                    MachineLimits::generous().with_host_requests(cap),
                    EvaluationLimit::HostRequests,
                ),
                (
                    MachineLimits::generous().with_trace_events(cap),
                    EvaluationLimit::TraceEvents,
                ),
            ] {
                let graph = graph(target, 3);
                let mut calls = 0;
                let output =
                    Interpreter::new(&graph, MachineInput::new([], [], [], limits).unwrap())
                        .run_with_host(&mut |_| {
                            calls += 1;
                            Ok(HostResponse::Value(RuntimeValue::Unit))
                        });
                assert_eq!(calls, cap);
                assert_eq!(output.limit(), Some(&expected));
                assert_eq!(output.summary().host_responses, cap as u64);
            }
        }
    }
}

#[test]
fn rejected_callback_stops_and_preserves_prior_attempts() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let graph = graph(target, 4);
        let mut calls = 0;
        let output = Interpreter::new(
            &graph,
            MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
        )
        .run_with_host(&mut |_| {
            calls += 1;
            if calls == 3 {
                Err(InvalidInput::TypeMismatch)
            } else {
                Ok(HostResponse::Value(RuntimeValue::Unit))
            }
        });
        assert_eq!(calls, 3);
        assert_eq!(output.invalid(), Some(&InvalidInput::TypeMismatch));
        assert_eq!(output.summary().host_attempts, 3);
        assert_eq!(output.summary().host_responses, 2);
    }
}

#[test]
fn accepted_response_survives_later_value_budget_failure() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (budget, expected_calls, omissions) in [(0, 1, 1), (1, 2, 0)] {
            let graph = graph(target, 2);
            let mut calls = 0;
            let output = Interpreter::new(
                &graph,
                MachineInput::new(
                    [],
                    [],
                    [],
                    MachineLimits::generous().with_value_elements(budget),
                )
                .unwrap(),
            )
            .run_with_host(&mut |_| {
                calls += 1;
                Ok(HostResponse::Value(RuntimeValue::Bool(true)))
            });
            assert_eq!(calls, expected_calls);
            assert_eq!(output.limit(), Some(&EvaluationLimit::ValueElements));
            assert_eq!(output.summary().host_attempts, expected_calls);
            assert_eq!(output.summary().host_responses, expected_calls);
            assert_eq!(output.summary().omitted_responses, omissions);
        }
    }
}

#[test]
fn nonempty_replay_input_never_becomes_live_authority() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let graph = graph(target, 1);
        let entry = HostTranscriptEntry::new(
            0,
            "test.trace",
            "emit",
            [],
            HostResponse::Value(RuntimeValue::Unit),
        );
        let output = Interpreter::new(
            &graph,
            MachineInput::new([], [], [entry], MachineLimits::generous()).unwrap(),
        )
        .run_with_host(&mut |_| panic!("must reject before callback"));
        assert_eq!(output.invalid(), Some(&InvalidInput::ExtraHostResponse));
        assert_eq!(output.summary().host_attempts, 0);
        assert_eq!(output.summary().host_responses, 0);
    }
}

#[test]
fn digest_is_repeatable_and_distinguishes_order_and_rejection() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let graph = graph(target, 2);
        let run = |reverse: bool, reject: bool| {
            let mut index = 0;
            Interpreter::new(
                &graph,
                MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
            )
            .run_with_host(&mut |_| {
                index += 1;
                if reject && index == 2 {
                    Err(InvalidInput::TypeMismatch)
                } else {
                    Ok(HostResponse::Value(RuntimeValue::Bool(
                        (index == 1) ^ reverse,
                    )))
                }
            })
        };
        let original = run(false, false);
        assert_eq!(original.summary(), run(false, false).summary());
        assert_ne!(original.summary().digest, run(true, false).summary().digest);
        assert_ne!(original.summary().digest, run(false, true).summary().digest);
        assert_eq!(original.summary().omitted_responses, 0);
    }
}
