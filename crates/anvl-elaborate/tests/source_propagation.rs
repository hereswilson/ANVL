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
fn propagation_succeeds_or_returns_before_later_mutation() {
    for (input, expected) in [("Option::Some(true)", true), ("Option::None", false)] {
        let source = format!(
            "module main; fn pass(inout n:u8, value:Option<bool>) -> Option<bool> !{{panic}} {{ n=n+1_u8; let v=value?; n=n+10_u8; Option::Some(v) }} fn main() -> bool !{{panic}} {{ var n=0_u8; let got=pass(inout n, {input}); match got {{ Option::Some(v) => v && n==11_u8, Option::None => n!=1_u8, }} }}"
        );
        check(&source, RuntimeValue::Bool(expected));
    }
    for (input, expected) in [("Result::Ok(true)", true), ("Result::Err(7_u8)", true)] {
        let source = format!(
            "module main; fn pass(inout n:u8, value:Result<bool,u8>) -> Result<bool,u8> !{{panic}} {{ n=n+1_u8; let v=value?; n=n+10_u8; Result::Ok(v) }} fn main() -> bool !{{panic}} {{ var n=0_u8; match pass(inout n, {input}) {{ Result::Ok(v) => v && n==11_u8, Result::Err(e) => e==7_u8 && n==1_u8, }} }}"
        );
        check(&source, RuntimeValue::Bool(expected));
    }
}

#[test]
fn propagation_handles_calls_and_nested_payloads() {
    check(
        "module main; fn get()->Option<Option<bool>> !{} { Option::Some(Option::Some(true)) } fn pass()->Option<bool> !{} { let v=get()??; Option::Some(v) } fn main()->bool !{} { match pass() { Option::Some(v)=>v, Option::None=>false, } }",
        RuntimeValue::Bool(true),
    );
    check(
        "module main; fn fail()->Result<bool,u8> !{} { Result::Err(7_u8) } fn pass()->Result<u32,u8> !{} { let v=fail()?; Result::Ok(42_u32) } fn main()->bool !{} { match pass() { Result::Ok(_)=>false, Result::Err(e)=>e==7_u8, } }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn propagation_retypes_success_with_a_live_affine_parameter() {
    for (input, ok, err) in [
        ("Result::Ok(true)", "n==42_u32", "false"),
        ("Result::Err(7_u8)", "false", "e==7_u8"),
    ] {
        let source = format!(
            "module main;
             fn pass(src:text, value:Result<bool,u8>) -> Result<u32,u8> {{
                 let v=value?;
                 Result::Ok(if v {{42_u32}} else {{0_u32}})
             }}
             fn main() -> bool {{
                 match pass(\"abc\", {input}) {{
                     Result::Ok(n) => {ok}, Result::Err(e) => {err},
                 }}
             }}"
        );
        check(&source, RuntimeValue::Bool(true));
    }
}

#[test]
fn propagation_requires_the_same_family_and_exact_error_type() {
    for source in [
        "module main; fn main()->Option<bool> !{} { let v: Result<bool,u8> = Result::Err(7_u8); Option::Some(v?) }",
        "module main; fn main()->Result<bool,u32> !{} { let v: Result<bool,u8> = Result::Err(7_u8); Result::Ok(v?) }",
        "module main; fn main()->bool !{} { let v=Option::Some(true); v? }",
    ] {
        let error = anvl_elaborate::compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains("T3001"), "{error}");
    }
}
