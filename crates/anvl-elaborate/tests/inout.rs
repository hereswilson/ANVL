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

fn observe(source: &str, arguments: Vec<RuntimeValue>) -> SemanticObservation {
    let mut result = None;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source.as_bytes(), target).unwrap();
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
        }
        result = Some(primary);
    }
    result.unwrap()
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
    assert_eq!(first.graph, second.graph);
    assert_eq!(
        format!("{:?}", first.program),
        format!("{:?}", second.program)
    );
}
