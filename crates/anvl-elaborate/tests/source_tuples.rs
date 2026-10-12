use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: RuntimeValue) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget).unwrap();
        let input = MachineInput::from_typed(
            vec![],
            [],
            [],
            MachineLimits::generous(),
            compiled.program.nominal_context().unwrap(),
            compiled.program.entry(),
            target,
            &mut budget,
        )
        .unwrap();
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(reference, ssa);
        assert!(reference.complete(), "{reference:?}");
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(expected.clone()))
        );
    }
}

#[test]
fn tuple_shapes_nesting_and_calls() {
    for (body, expected) in [
        ("()", RuntimeValue::Unit),
        (
            "(true,)",
            RuntimeValue::Tuple(Box::new([RuntimeValue::Bool(true)])),
        ),
        (
            "((true, false), ())",
            RuntimeValue::Tuple(Box::new([
                RuntimeValue::Tuple(Box::new([
                    RuntimeValue::Bool(true),
                    RuntimeValue::Bool(false),
                ])),
                RuntimeValue::Unit,
            ])),
        ),
    ] {
        let ty = match body {
            "()" => "unit",
            "(true,)" => "(bool,)",
            _ => "((bool, bool), unit)",
        };
        check(
            &format!(
                "module main; fn pair() -> {ty} !{{}} {{ {body} }} fn main() -> {ty} !{{}} {{ pair() }}"
            ),
            expected,
        );
    }
    check(
        "module main; fn main() -> bool !{} { let t = ((true, false), (false,)); match t { ((a, b), (c,)) => a && !b && !c, } }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn tuple_elements_run_once_in_order() {
    check(
        "module main; fn mark(inout n: u8, x: u8) -> bool !{panic} { n = n * 10_u8 + x; true } fn main() -> bool !{panic} { var n = 0_u8; let t = (mark(inout n, 1_u8), mark(inout n, 2_u8)); match t { (a, b) => a && b && n == 12_u8, } }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn tuple_arity_and_element_types_are_checked() {
    for source in [
        "module main; fn main() -> (bool,) !{} { (true, false) }",
        "module main; fn main() -> (bool, u8) !{} { (true, false) }",
    ] {
        let error = anvl_elaborate::compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains("T3001"), "{error}");
    }
}

#[test]
fn characters_keep_unicode_scalar_values_in_literals_calls_and_patterns() {
    check(
        "module main; fn scalar()->char !{} { '🦀' } fn main()->char !{} { scalar() }",
        RuntimeValue::Character('🦀'),
    );
    for body in [
        "let c='\\n'; c=='\\u{a}' && 'é'!='e'",
        "match ('é','🦀') { ('é','🦀')=>true, _=>false, }",
        "match 'e' { 'é'=>false, 'e'=>true, _=>false, }",
        "match '\\u{10ffff}' { '\\u{10ffff}'=>true, _=>false, }",
    ] {
        check(
            &format!("module main; fn main()->bool !{{}} {{ {body} }}"),
            RuntimeValue::Bool(true),
        );
    }
    let error = anvl_elaborate::compile_source(
        b"module main; fn main()->bool !{} { 'a' }",
        TargetPointerWidth::W64,
    )
    .err()
    .unwrap();
    assert!(error.contains("T3001"), "{error}");
}
