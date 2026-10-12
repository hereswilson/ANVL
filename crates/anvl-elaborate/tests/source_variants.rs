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
fn enum_payloads_and_copy_values_keep_their_shape() {
    for source in [
        "module main; enum E { Unit, Empty(), One(bool), Pair(bool, bool), } fn main() -> bool !{} { let e = E::Pair(true, false); let copy = e; match (e, copy) { (E::Pair(a,b), E::Pair(c,d)) => a && c && !b && !d, _ => false, } }",
        "module main; enum E { Unit, Empty(), One(bool), } fn make() -> E !{} { E::Empty() } fn main() -> bool !{} { match make() { E::Empty() => true, E::One(_) => false, E::Unit => false, } }",
        "module main; enum E<T> { Empty, Pair(T,T), } fn make() -> E<bool> !{} { E::Pair(true, false) } fn main() -> bool !{} { match make() { E::Pair(a,b) => a && !b, E::Empty => false, } }",
        "module main; enum E { V((bool,bool)), } fn main() -> bool !{} { match E::V((true,false)) { E::V((a,b)) => a && !b, } }",
    ] {
        check(source, RuntimeValue::Bool(true));
    }
}

#[test]
fn option_and_result_nested_payloads_and_empty_cases() {
    for source in [
        "module main; fn some() -> Option<bool> !{} { Option::Some(true) } fn main() -> bool !{} { match some() { Option::Some(v) => v, Option::None => false, } }",
        "module main; fn none() -> Option<bool> !{} { Option::None } fn main() -> bool !{} { match none() { Option::Some(_) => false, Option::None => true, } }",
        "module main; fn value() -> Result<bool, Option<bool>> !{} { Result::Err(Option::Some(true)) } fn main() -> bool !{} { match value() { Result::Ok(_) => false, Result::Err(Option::Some(v)) => v, Result::Err(Option::None) => false, } }",
    ] {
        check(source, RuntimeValue::Bool(true));
    }
}

#[test]
fn variant_arguments_run_once_in_order() {
    check(
        "module main; enum E { Pair(bool,bool), } fn mark(inout n: u8, x: u8) -> bool !{panic} { n = n * 10_u8 + x; true } fn main() -> bool !{panic} { var n=0_u8; let e=E::Pair(mark(inout n, 1_u8), mark(inout n, 2_u8)); match e { E::Pair(a,b) => a && b && n == 12_u8, } }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn public_enum_execution_waits_for_complete_interface_metadata() {
    let error = anvl_elaborate::compile_source(
        b"module main; pub enum E { V, } fn main()->bool !{} { true }",
        TargetPointerWidth::W64,
    )
    .err()
    .expect("public enum interface remains unsupported");
    assert!(
        error.contains("Unsupported(\"public_enum_interface\")"),
        "{error}"
    );
}
