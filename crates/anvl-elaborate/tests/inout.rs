use anvl_elaborate::compile_source;
use anvl_runtime::{
    BinaryOperator, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload,
    RuntimeValue, SemanticObservation, SemanticOp, TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;

fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: value.into(),
    }
}

#[test]
fn later_checked_argument_preserves_inout_on_success_and_panic() {
    let source = "module main; fn put(inout slot:u8,value:u8)->u8 !{} { slot = value; value } fn main(inout slot:u8,input:u8)->u8 !{panic} { put(inout slot,input + 1_u8) }";
    let success = observe(source, vec![byte(7), byte(41)]);
    assert_eq!(success.outcome(), Some(&Outcome::Return(byte(42))));
    assert_eq!(success.inout_outputs(), [byte(42)]);
    let failed = observe(source, vec![byte(7), byte(255)]);
    assert_eq!(failed.inout_outputs(), [byte(7)]);
    assert!(matches!(failed.outcome(), Some(Outcome::Panic(info))
        if info.payload() == &PanicPayload::Overflow));
}

#[test]
fn later_branch_and_loop_arguments_preserve_pending_access() {
    let branch = "module main; fn put(inout slot:u8,value:u8)->u8 !{} { slot=value;value } fn main(inout slot:u8,input:u8,flag:bool)->u8 !{panic} { put(inout slot,if flag { input+1_u8 } else { input+2_u8 }) }";
    for (input, flag, expected) in [
        (41, true, Some(42)),
        (41, false, Some(43)),
        (254, true, Some(255)),
        (254, false, None),
        (255, true, None),
    ] {
        let output = observe(branch, vec![byte(7), byte(input), RuntimeValue::Bool(flag)]);
        assert_eq!(output.inout_outputs(), [byte(expected.unwrap_or(7))]);
        match expected {
            Some(value) => assert_eq!(output.outcome(), Some(&Outcome::Return(byte(value)))),
            None => assert!(
                matches!(output.outcome(), Some(Outcome::Panic(info)) if info.payload()==&PanicPayload::Overflow)
            ),
        }
    }
    let looped = "module main; fn put(inout slot:u8,value:u8)->u8 !{} {slot=value;value} fn main(inout slot:u8,input:u8)->u8 !{panic} {put(inout slot,if true {var n=0_u8;while n<input {n=n+1_u8;};n}else{0_u8})}";
    for input in [0, 3] {
        let output = observe(looped, vec![byte(7), byte(input)]);
        assert_eq!(output.outcome(), Some(&Outcome::Return(byte(input))));
        assert_eq!(output.inout_outputs(), [byte(input)]);
    }
    let loop_panic = looped.replace("n=n+1_u8;", "n=n+1_u8;if n==2_u8 {n=1_u8/0_u8;};");
    let output = observe(&loop_panic, vec![byte(7), byte(3)]);
    assert_eq!(output.inout_outputs(), [byte(7)]);
    assert!(
        matches!(output.outcome(),Some(Outcome::Panic(info)) if info.payload()==&PanicPayload::DivideByZero)
    );
}

#[test]
fn later_nested_call_keeps_mutation_order_and_skips_outer_body_on_failure() {
    let source = "module main; fn step(inout trace:u8,digit:u8)->u8 !{panic} {trace=trace*10_u8+digit;digit} fn join(inout slot:u8,a:u8,b:u8)->u8 !{panic} {slot=a*10_u8+b;slot} fn main(inout slot:u8,inout trace:u8)->u8 !{panic} {join(inout slot,step(inout trace,1_u8),step(inout trace,2_u8))}";
    let success = observe(source, vec![byte(7), byte(0)]);
    assert_eq!(success.outcome(), Some(&Outcome::Return(byte(12))));
    assert_eq!(success.inout_outputs(), [byte(12), byte(12)]);
    let failed_source = source.replace(
        "trace=trace*10_u8+digit;digit",
        "trace=trace*10_u8+digit;if digit==2_u8 {1_u8/0_u8}else{digit}",
    );
    let failed = observe(&failed_source, vec![byte(7), byte(0)]);
    assert_eq!(failed.inout_outputs(), [byte(7), byte(12)]);
    assert!(
        matches!(failed.outcome(),Some(Outcome::Panic(info)) if info.payload()==&PanicPayload::DivideByZero)
    );
}

#[test]
fn multiple_pending_accesses_distinguish_argument_and_callee_panics() {
    let source = "module main; fn put(inout a:u8,inout b:u8,value:u8)->u8 !{panic} {a=value;b=value+1_u8;b} fn main(inout a:u8,inout b:u8,input:u8)->u8 !{panic} {put(inout a,inout b,input+1_u8)}";
    for (input, first, second, returned) in
        [(40, 41, 42, true), (255, 7, 9, false), (254, 255, 9, false)]
    {
        let output = observe(source, vec![byte(7), byte(9), byte(input)]);
        assert_eq!(output.inout_outputs(), [byte(first), byte(second)]);
        if returned {
            assert_eq!(output.outcome(), Some(&Outcome::Return(byte(42))));
        } else {
            assert!(
                matches!(output.outcome(),Some(Outcome::Panic(info)) if info.payload()==&PanicPayload::Overflow)
            );
        }
    }
}

#[test]
fn short_circuit_argument_releases_or_preserves_access_on_each_path() {
    let source = "module main; fn probe(inout count:u8)->bool !{panic} {count=count+1_u8;true} fn choose(inout slot:u8,flag:bool)->u8 !{} {if flag {slot=1_u8;}else{slot=2_u8;};slot} fn main(inout slot:u8,inout count:u8,flag:bool)->u8 !{panic} {choose(inout slot,flag && probe(inout count))}";
    for (flag, count, expected_slot, expected_count, returned) in [
        (false, 255, 2, 255, true),
        (true, 0, 1, 1, true),
        (true, 255, 7, 255, false),
    ] {
        let output = observe(source, vec![byte(7), byte(count), RuntimeValue::Bool(flag)]);
        assert_eq!(
            output.inout_outputs(),
            [byte(expected_slot), byte(expected_count)]
        );
        if returned {
            assert_eq!(
                output.outcome(),
                Some(&Outcome::Return(byte(expected_slot)))
            );
        } else {
            assert!(
                matches!(output.outcome(),Some(Outcome::Panic(info)) if info.payload()==&PanicPayload::Overflow)
            );
        }
    }
}

#[test]
fn later_overlapping_argument_is_still_rejected() {
    for body in ["put(inout slot,slot)", "put(inout slot,bump(inout slot))"] {
        let source = format!(
            "module main; fn put(inout slot:u8,value:u8)->u8 !{{}} {{slot=value;value}} fn bump(inout slot:u8)->u8 !{{panic}} {{slot=slot+1_u8;slot}} fn main(inout slot:u8)->u8 !{{panic}} {{{body}}}"
        );
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let error = compile_source(source.as_bytes(), target)
                .err()
                .expect("overlapping reservation must reject");
            assert!(
                error.contains("O4004"),
                "must retain the source overlap diagnostic: {error}"
            );
        }
    }
}

#[test]
fn reservations_precede_later_arithmetic_and_release_in_reverse_order() {
    use anvl_ssa::{CheckedOperation, EdgeArgument, Operation, Terminator};
    let source = "module main; fn put(inout a:u8,inout b:u8,value:u8)->u8 !{} {a=value;b=value;value} fn main(inout a:u8,inout b:u8,input:u8)->u8 !{panic} {put(inout a,inout b,input+1_u8)}";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source.as_bytes(), target).unwrap();
        let function = compiled
            .program
            .functions()
            .iter()
            .find(|item| item.function().subject() == compiled.program.entry())
            .unwrap()
            .function();
        let (block, arithmetic) = function
            .blocks_ref()
            .iter()
            .find_map(|block| {
                block
                    .instructions()
                    .iter()
                    .position(|instruction| {
                        matches!(
                            instruction.operation(),
                            Operation::Checked {
                                operation: CheckedOperation::Binary(BinaryOperator::Add),
                                ..
                            }
                        )
                    })
                    .map(|index| (block, index))
            })
            .expect("later checked argument");
        let reservations: Vec<_> = block.instructions()[..arithmetic]
            .iter()
            .filter_map(|instruction| {
                if matches!(instruction.operation(), Operation::BeginAccess { .. }) {
                    Some(instruction.results()[0].id())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            reservations.len(),
            2,
            "both reservations must predate argument arithmetic"
        );
        assert!(
            !block.instructions()[..arithmetic]
                .iter()
                .any(|instruction| matches!(instruction.operation(), Operation::EndAccess { .. }))
        );
        let Terminator::CheckedSwitch { success, panic, .. } = block.terminator() else {
            panic!("argument checked switch")
        };
        for (edge, failed) in [(success, false), (panic, true)] {
            let target_block = function
                .blocks_ref()
                .iter()
                .find(|block| block.id() == edge.target())
                .unwrap();
            let transferred: Vec<_> = reservations
                .iter()
                .map(|token| {
                    let index = edge
                        .arguments()
                        .iter()
                        .position(|arg| arg == &EdgeArgument::Value(*token))
                        .expect("reservation must cross both outcomes");
                    target_block.parameters()[index].id()
                })
                .collect();
            if failed {
                let released: Vec<_> = target_block
                    .instructions()
                    .iter()
                    .filter_map(|instruction| {
                        if let Operation::EndAccess { token } = instruction.operation() {
                            Some(*token)
                        } else {
                            None
                        }
                    })
                    .collect();
                assert_eq!(
                    released,
                    transferred.into_iter().rev().collect::<Vec<_>>(),
                    "argument panic releases established reservations in reverse order"
                );
                assert!(
                    !target_block
                        .instructions()
                        .iter()
                        .any(|instruction| matches!(
                            instruction.operation(),
                            Operation::Call { .. }
                                | Operation::Checked {
                                    operation: CheckedOperation::Call { .. },
                                    ..
                                }
                        ))
                );
            } else {
                let call = target_block
                    .instructions()
                    .iter()
                    .position(|instruction| {
                        matches!(
                            instruction.operation(),
                            Operation::Call { .. }
                                | Operation::Checked {
                                    operation: CheckedOperation::Call { .. },
                                    ..
                                }
                        )
                    })
                    .expect("callee after argument success");
                assert!(
                    !target_block.instructions()[..call]
                        .iter()
                        .any(|instruction| matches!(
                            instruction.operation(),
                            Operation::EndAccess { .. }
                        )),
                    "no early reservation release"
                );
                match target_block.instructions()[call].operation() {
                    Operation::Call { access_tokens, .. }
                    | Operation::Checked { access_tokens, .. } => assert_eq!(
                        access_tokens.iter().flatten().copied().collect::<Vec<_>>(),
                        transferred
                    ),
                    _ => unreachable!(),
                }
            }
        }
    }
}

#[test]
fn indexed_updates_commit_only_after_rhs_and_bounds_success() {
    let array = |a, b| RuntimeValue::Array(vec![byte(a), byte(b)].into_boxed_slice());
    for (body, expected, panic) in [
        ("bytes[0_usize] = 7_u8; 0_u8", array(7, 2), None),
        (
            "bytes[0_usize] = 7_u8; bytes[2_usize] = 8_u8; 0_u8",
            array(7, 2),
            Some(PanicPayload::Bounds),
        ),
        (
            "bytes[0_usize] = 1_u8 / 0_u8; 0_u8",
            array(1, 2),
            Some(PanicPayload::DivideByZero),
        ),
        (
            "var pos = 0_usize; while pos < 2_usize { bytes[pos] = 7_u8; pos = pos + 1_usize; }; 0_u8",
            array(7, 7),
            None,
        ),
    ] {
        let source =
            format!("module main; fn main(inout bytes: [u8; 2]) -> u8 !{{panic}} {{ {body} }}");
        let result = observe(&source, vec![array(1, 2)]);
        assert_eq!(result.inout_outputs(), [expected]);
        assert_outcome(&result, panic);
    }
    // Index evaluation changes the same array; the untouched element must not
    // be restored from a snapshot taken before that call.
    let result = observe(
        "module main; fn index(inout values: [u8; 2]) -> usize !{} { values = [3_u8, 4_u8]; 1_usize } fn main(inout bytes: [u8; 2]) -> u8 !{panic} { bytes[index(inout bytes)] = 9_u8; 0_u8 }",
        vec![array(1, 2)],
    );
    assert_eq!(result.inout_outputs(), [array(3, 9)]);
    let result = observe(
        "module main; fn put(inout values: [u8; 2]) -> u8 !{} { values[0_usize] = 8_u8; 0_u8 } fn main(inout bytes: [u8; 2]) -> u8 !{panic} { put(inout bytes); 0_u8 }",
        vec![array(1, 2)],
    );
    assert_eq!(result.inout_outputs(), [array(8, 2)]);
}

fn assert_outcome(result: &SemanticObservation, panic: Option<PanicPayload>) {
    if let Some(expected) = panic {
        assert!(
            matches!(result.outcome(), Some(Outcome::Panic(info)) if info.payload() == &expected)
        );
    } else {
        assert_eq!(result.outcome(), Some(&Outcome::Return(byte(0))));
    }
}

fn observe(source: &str, arguments: Vec<RuntimeValue>) -> SemanticObservation {
    let mut result = None;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source.as_bytes(), target)
            .unwrap_or_else(|error| panic!("{source}: {error}"));
        let input =
            MachineInput::new(arguments.clone(), [], [], MachineLimits::generous()).unwrap();
        let primary = Interpreter::new(&compiled.graph, input.clone())
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new(&compiled.program, input).run();
        assert_eq!(primary, ssa, "source/SSA mismatch: {source}");
        assert!(primary.complete());
        assert_eq!(primary.invalid(), None);
        assert_eq!(primary.limit(), None);
        assert!(primary.host_events().is_empty());
        assert!(primary.allocation_events().is_empty());
        // Definition identity may legitimately include target-sensitive facts.
        if let Some(previous) = &result {
            let previous: &SemanticObservation = previous;
            assert_eq!(primary.inout_outputs(), previous.inout_outputs());
            // Propagate the caller's literal outcome oracle to BOTH widths.
            // Panic identities may be target-specific; payloads must not be.
            match (primary.outcome(), previous.outcome()) {
                (Some(Outcome::Return(actual)), Some(Outcome::Return(expected))) => {
                    assert_eq!(actual, expected, "target-dependent return: {source}");
                }
                (Some(Outcome::Panic(actual)), Some(Outcome::Panic(expected))) => {
                    assert_eq!(
                        actual.payload(),
                        expected.payload(),
                        "target-dependent panic: {source}"
                    );
                }
                outcomes => panic!("target-dependent outcome: {outcomes:?}; {source}"),
            }
        }
        result = Some(primary);
    }
    result.unwrap()
}

#[test]
fn indexed_write_calls_run_once_and_failure_stops_later_work() {
    let array = |a, b| RuntimeValue::Array(vec![byte(a), byte(b)].into_boxed_slice());
    for (rhs, expected_array, expected_count, panic) in [
        ("count = count + 1_u8; 9_u8", array(9, 2), 11, None),
        (
            "count = count + 1_u8; 1_u8 / 0_u8",
            array(1, 2),
            1,
            Some(PanicPayload::DivideByZero),
        ),
    ] {
        let source = format!(
            "module main; fn rhs(inout count: u8) -> u8 !{{panic}} {{ {rhs} }} fn index(inout count: u8) -> usize !{{panic}} {{ count = count + 10_u8; 0_usize }} fn main(inout bytes: [u8; 2], inout count: u8) -> u8 !{{panic}} {{ bytes[index(inout count)] = rhs(inout count); 0_u8 }}"
        );
        let result = observe(&source, vec![array(1, 2), byte(0)]);
        assert_eq!(
            result.inout_outputs(),
            [expected_array, byte(expected_count)]
        );
        assert_outcome(&result, panic);
    }
    let result = observe(
        "module main; fn leaf(inout values: [u8; 2]) -> u8 !{panic} { values[0_usize] = 7_u8; 1_u8 / 0_u8 } fn wrap(inout values: [u8; 2]) -> u8 !{panic} { leaf(inout values) } fn main(inout bytes: [u8; 2]) -> u8 !{panic} { bytes[1_usize] = wrap(inout bytes); 0_u8 }",
        vec![array(1, 2)],
    );
    assert_eq!(result.inout_outputs(), [array(7, 2)]);
    assert!(
        matches!(result.outcome(), Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::DivideByZero)
    );
    let result = observe(
        "module main; fn index(inout values: [u8; 2]) -> usize !{} { values[0_usize] = 7_u8; 2_usize } fn main(inout bytes: [u8; 2]) -> u8 !{panic} { bytes[index(inout bytes)] = 9_u8; 0_u8 }",
        vec![array(1, 2)],
    );
    assert_eq!(result.inout_outputs(), [array(7, 2)]);
    assert!(
        matches!(result.outcome(), Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::Bounds)
    );
}

#[test]
fn snapshots_preserve_distinct_versions_across_repeated_writes() {
    let result = observe(
        "module main; fn main() -> u8 !{panic} { var bytes = [1_u8, 2_u8]; let old = bytes; bytes[0_usize] = 7_u8; let middle = bytes; bytes[0_usize] = 9_u8; old[0_usize] + middle[0_usize] + bytes[0_usize] }",
        vec![],
    );
    assert_eq!(result.outcome(), Some(&Outcome::Return(byte(17))));
}

#[test]
fn internal_calls_keep_caller_parameter_and_mutated_copy_distinct() {
    for (name, width) in [("u8", IntegerWidth::W8), ("u32", IntegerWidth::W32)] {
        let source = format!(
            "module main; fn change(input:[{name};2])->{name} !{{panic}} {{ var copy=input; copy[0_usize]=9_{name}; input[0_usize]*10_{name}+copy[0_usize] }} fn main()->{name} !{{panic}} {{ let input=[7_{name},8_{name}]; let seen=change(input); seen+input[0_usize] }}"
        );
        let result = observe(&source, vec![]);
        // 7*10 +9 from the callee; original caller byte remains7.
        assert_eq!(
            result.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width,
                value: 86
            }))
        );
        assert!(result.inout_outputs().is_empty());
    }
}

#[test]
fn internal_call_sharing_does_not_deduplicate_logical_limits() {
    use anvl_runtime::EvaluationLimit;
    for (name, width, bytes) in [("u8", IntegerWidth::W8, 6), ("u32", IntegerWidth::W32, 24)] {
        let source = format!(
            "module main; fn echo(input:[{name};2])->[{name};2] !{{}} {{ input }} fn wrap(input:[{name};2])->[{name};2] !{{}} {{ echo(input) }} fn main(input:[{name};2])->[{name};2] !{{}} {{ wrap(input) }}"
        );
        let array = RuntimeValue::Array(
            [7, 8]
                .map(|value| RuntimeValue::Unsigned { width, value })
                .into(),
        );
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            // Three active frames retain three language arrays: two elements
            // plus one container EACH. Sharing cannot reduce9 logical elements.
            for (limits, expected) in [
                (
                    MachineLimits::generous()
                        .with_value_elements(9)
                        .with_value_bytes(bytes),
                    None,
                ),
                (
                    MachineLimits::generous()
                        .with_value_elements(8)
                        .with_value_bytes(bytes),
                    Some(EvaluationLimit::ValueElements),
                ),
                (
                    MachineLimits::generous()
                        .with_value_elements(9)
                        .with_value_bytes(bytes - 1),
                    Some(EvaluationLimit::ValueBytes),
                ),
            ] {
                let input = MachineInput::new([array.clone()], [], [], limits).unwrap();
                let output = SsaInterpreter::new(&compiled.program, input).run();
                assert_eq!(output.limit(), expected, "{target:?} {name}: {output:?}");
                assert_eq!(output.invalid(), None);
                if expected.is_none() {
                    assert!(output.complete());
                    assert_eq!(output.outcome(), Some(&Outcome::Return(array.clone())));
                } else {
                    assert!(!output.complete() && output.outcome().is_none());
                }
            }
        }
    }
}

#[test]
fn mutable_roots_preserve_statement_order_and_lexical_bindings() {
    let result = observe(
        "module main; fn main() -> u8 !{panic} { var state = 1_u8; state = state + 2_u8; let saved = state; state = state + 3_u8; saved + state }",
        vec![],
    );
    assert_eq!(result.outcome(), Some(&Outcome::Return(byte(9))));
    assert!(result.inout_outputs().is_empty());
    let result = observe(
        "module main; fn main() -> bool !{} { var flag = false; if true { flag = true; flag } else { false } }",
        vec![],
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}

#[test]
fn entry_updates_follow_parameter_order_without_copying_read_parameters_back() {
    let result = observe(
        "module main; fn main(first: u8, inout slot: u8, inout flag: bool, last: u8) -> u8 !{panic} { slot = slot + first; flag = true; slot + last }",
        vec![byte(2), byte(3), RuntimeValue::Bool(false), byte(4)],
    );
    assert_eq!(result.outcome(), Some(&Outcome::Return(byte(9))));
    assert_eq!(result.inout_outputs(), [byte(5), RuntimeValue::Bool(true)]);
}

const NESTED: &str = "module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 2_u8; x } fn wrap(inout y: u8) -> u8 !{panic} { leaf(inout y); y = y + 3_u8; y } fn main(inout value: u8) -> u8 !{panic} { wrap(inout value); value = value + 1_u8; value }";

#[test]
fn nested_inout_calls_commit_updates_before_subsequent_statements() {
    for value in [0, 1, 10, 248, 249] {
        let result = observe(NESTED, vec![byte(value)]);
        assert_eq!(result.outcome(), Some(&Outcome::Return(byte(value + 6))));
        assert_eq!(result.inout_outputs(), [byte(value + 6)]);
    }
    let result = observe(
        "module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 1_u8; x } fn main() -> u8 !{panic} { var value = 41_u8; leaf(inout value); value }",
        vec![],
    );
    assert_eq!(result.outcome(), Some(&Outcome::Return(byte(42))));
}

#[test]
fn panic_copies_back_all_completed_nested_mutations_with_original_panic_site() {
    let source = "module main; fn leaf(inout x: u8) -> u8 !{panic} { x = x + 2_u8; 1_u8 / 0_u8 } fn wrap(inout y: u8) -> u8 !{panic} { leaf(inout y); y = 99_u8; y } fn main(inout value: u8, inout flag: bool) -> u8 !{panic} { flag = true; wrap(inout value) }";
    let result = observe(source, vec![byte(10), RuntimeValue::Bool(false)]);
    assert_eq!(result.inout_outputs(), [byte(12), RuntimeValue::Bool(true)]);
    let Some(Outcome::Panic(info)) = result.outcome() else {
        panic!("expected ANVL panic")
    };
    assert_eq!(info.payload(), &PanicPayload::DivideByZero);
    let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
    let site = compiled
        .graph
        .nodes()
        .iter()
        .find(|node| {
            matches!(
                node.operation(),
                SemanticOp::Binary {
                    operator: BinaryOperator::Divide,
                    ..
                }
            )
        })
        .unwrap();
    assert_eq!(info.node(), site.subject());
    assert_eq!(info.definition(), compiled.graph.definitions()[0].subject());
}

#[test]
fn failing_assignment_rhs_does_not_overwrite_the_last_committed_value() {
    let result = observe(
        "module main; fn main(inout value: u8) -> u8 !{panic} { value = 7_u8; value = 255_u8 + 1_u8; value }",
        vec![byte(1)],
    );
    assert_eq!(result.inout_outputs(), [byte(7)]);
    assert!(
        matches!(result.outcome(), Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::Overflow)
    );
}

#[test]
fn branch_updates_join_and_survive_later_panic() {
    for flag in [false, true] {
        let source = "module main; fn main(inout value: u8, flag: bool) -> u8 !{panic} { if flag { value = 5_u8; value } else { value = 7_u8; value }; value = value + 2_u8; 1_u8 / 0_u8 }";
        let result = observe(source, vec![byte(0), RuntimeValue::Bool(flag)]);
        assert_eq!(result.inout_outputs(), [byte(if flag { 7 } else { 9 })]);
        assert!(
            matches!(result.outcome(), Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::DivideByZero)
        );
    }
}

#[test]
fn every_nested_overflow_boundary_keeps_exactly_the_completed_updates() {
    for value in 250..=255 {
        let result = observe(NESTED, vec![byte(value)]);
        let updated = match value {
            250 => 255,
            251..=253 => value + 2,
            _ => value,
        };
        assert_eq!(result.inout_outputs(), [byte(updated)], "input {value}");
        assert!(
            matches!(result.outcome(), Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::Overflow)
        );
    }
}

#[test]
fn aliases_read_mutation_and_missing_inout_markers_remain_checker_errors() {
    let cases = [
        "module main; fn pair(inout a: u8, inout b: u8) -> u8 !{} { a } fn main() -> u8 !{} { var x = 1_u8; pair(inout x, inout x) }",
        "module main; fn pair(a: u8, inout b: u8) -> u8 !{} { a } fn main() -> u8 !{} { var x = 1_u8; pair(x, inout x) }",
        "module main; fn main(value: u8) -> u8 !{} { value = 2_u8; value }",
        "module main; fn main() -> u8 !{} { let value = 1_u8; value = 2_u8; value }",
        "module main; fn change(inout a: u8) -> u8 !{} { a } fn main() -> u8 !{} { var x = 1_u8; change(x) }",
        "module main; fn change(inout a: u8) -> u8 !{} { a } fn main() -> u8 !{} { let x = 1_u8; change(inout x) }",
    ];
    for source in cases {
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W32)
            .err()
            .expect("invalid source was accepted");
        assert!(
            error.starts_with("program rejected:"),
            "not a checker rejection: {error}"
        );
    }
}

#[test]
fn assignment_and_inout_binder_identity_ignore_alpha_renaming_and_trivia() {
    let first = compile_source(NESTED.as_bytes(), TargetPointerWidth::W32).unwrap();
    let renamed = NESTED
        .replace("value", "state")
        .replace("x", "slot")
        .replace("y", "cell")
        .replace("cell =", "/* comment */ cell =");
    let second = compile_source(renamed.as_bytes(), TargetPointerWidth::W32).unwrap();
    assert_eq!(first.graph.schema(), second.graph.schema());
    assert_eq!(first.graph.nodes(), second.graph.nodes());
    assert_eq!(first.graph.definitions(), second.graph.definitions());
    assert_eq!(first.graph.entry(), second.graph.entry());
    assert_eq!(
        first.graph.target_pointer_width(),
        second.graph.target_pointer_width()
    );
    assert_eq!(
        first.graph.runtime_nominals(),
        second.graph.runtime_nominals()
    );
    // Structural identity ignores spelling; checked source bindings must not.
    assert_ne!(
        first.graph.nominal_context(),
        second.graph.nominal_context()
    );
    assert_eq!(
        first.program.functions().len(),
        second.program.functions().len()
    );
    for (first, second) in first
        .program
        .functions()
        .iter()
        .zip(second.program.functions())
    {
        assert_eq!(first.function(), second.function());
        assert_eq!(first.edge_count(), second.edge_count());
        assert_eq!(first.inferred_effects(), second.inferred_effects());
        for block in first.function().blocks_ref() {
            assert_eq!(
                first.immediate_dominator(block.id()),
                second.immediate_dominator(block.id())
            );
        }
    }
    assert_eq!(first.program.entry(), second.program.entry());
    assert_eq!(
        first.program.target_pointer_width(),
        second.program.target_pointer_width()
    );
    assert_eq!(
        first.program.runtime_nominals(),
        second.program.runtime_nominals()
    );
    assert_ne!(
        first.program.nominal_context(),
        second.program.nominal_context()
    );
}

#[test]
fn an_inout_text_can_be_taken_and_filled_again() {
    // Trial. `observe` requires both interpreters to agree on the result and on
    // what goes back to the caller.
    let text = |value: &str| RuntimeValue::Text(value.into());
    let turn = "module main; fn next(take t:text)->text !{} { if t==\"one\" { \"two\" } else if t==\"two\" { \"three\" } else { take t } }
        fn turn(inout t:text)->u8 !{} { let old=take t; let size=if old==\"one\" { 1_u8 } else { 2_u8 }; t=next(take old); size }
        fn main(inout t:text,n:u8)->u8 !{panic} { var sum=0_u8; var i=0_u8; while i<n { sum=sum+turn(inout t); i=i+1_u8; }; sum }";
    for (n, sum, left) in [
        (0, 0, "one"),
        (1, 1, "two"),
        (2, 3, "three"),
        (4, 7, "three"),
    ] {
        let output = observe(turn, vec![text("one"), byte(n)]);
        assert_eq!(output.outcome(), Some(&Outcome::Return(byte(sum))));
        assert_eq!(output.inout_outputs(), [text(left)]);
    }
    let swap = "module main; fn main(inout a:text,inout b:text)->u8 !{} { let t=take a; a=take b; b=take t; 1_u8 }";
    let output = observe(swap, vec![text("left"), text("right")]);
    assert_eq!(output.inout_outputs(), [text("right"), text("left")]);
    // A panic while `b` is out has only `a` to give back.
    for (body, returned) in [
        (
            "let old=take b; a=\"done\"; let k=6_u8/n; b=take old; k",
            vec!["done"],
        ),
        (
            "a=\"done\"; let k=6_u8/n; let old=take b; b=take old; k",
            vec!["done", "q"],
        ),
        (
            "let old=take b; let k=part(inout a,n); b=take old; k",
            vec!["part"],
        ),
        (
            "let old=take b; let k=lose(inout a,n); b=take old; k",
            vec![],
        ),
    ] {
        let source = format!(
            "module main; fn part(inout t:text,n:u8)->u8 !{{panic}} {{ t=\"part\"; 6_u8/n }}
             fn lose(inout t:text,n:u8)->u8 !{{panic}} {{ let old=take t; let k=6_u8/n; t=take old; k }}
             fn main(inout a:text,inout b:text,n:u8)->u8 !{{panic}} {{ {body} }}"
        );
        let output = observe(&source, vec![text("p"), text("q"), byte(2)]);
        assert_eq!(output.outcome(), Some(&Outcome::Return(byte(3))), "{body}");
        assert_eq!(output.inout_outputs().len(), 2, "{body}");
        let failed = observe(&source, vec![text("p"), text("q"), byte(0)]);
        assert!(matches!(failed.outcome(), Some(Outcome::Panic(info))
            if info.payload() == &PanicPayload::DivideByZero));
        let returned = returned.into_iter().map(text).collect::<Vec<_>>();
        assert_eq!(failed.inout_outputs(), returned, "{body}");
    }
}
