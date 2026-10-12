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
fn unicode_scalars_and_end_of_text_are_exact() {
    for (text, index, arm) in [
        ("aé🦀", "0_usize", "Option::Some('a')"),
        ("aé🦀", "1_usize", "Option::Some('é')"),
        ("aé🦀", "2_usize", "Option::Some('🦀')"),
        ("aé🦀", "3_usize", "Option::None"),
        ("", "0_usize", "Option::None"),
        ("aé🦀", "4294967295_usize", "Option::None"),
    ] {
        check(
            &format!(
                "module main; fn at(s:text,i:usize)->Option<char> !{{}} {{ text::scalar_at(s,i) }} fn main()->bool !{{}} {{ match at(\"{text}\",{index}) {{ {arm}=>true, _=>false, }} }}"
            ),
            RuntimeValue::Bool(true),
        );
    }
    check(
        "module main; fn main()->bool !{} { let s=\"aé🦀\"; text::byte_len(s)==7_usize && text::scalar_count(s)==3_usize }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn text_then_index_evaluate_once_and_do_not_consume_the_text() {
    check(
        "module main; fn text_value(inout n:u8)->text !{panic} { n=n*10_u8+1_u8; \"ab\" } fn index(inout n:u8)->usize !{panic} { n=n*10_u8+2_u8; 1_usize } fn main()->bool !{panic} { var n=0_u8; let c=text::scalar_at(text_value(inout n),index(inout n)); let s=\"é\"; let one=text::scalar_at(s,0_usize); let two=text::scalar_at(s,0_usize); match (c,one,two) { (Option::Some('b'),Option::Some('é'),Option::Some('é'))=>n==12_u8, _=>false, } }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn text_queries_require_exact_argument_types() {
    for (source, code) in [
        (
            "module main; fn main()->usize !{} { text::byte_len(true) }",
            "T3001",
        ),
        (
            "module main; fn main()->Option<char> !{} { text::scalar_at(\"abc\",0_u32) }",
            "T3003",
        ),
    ] {
        let error = anvl_elaborate::compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains(code), "{error}");
    }
}
