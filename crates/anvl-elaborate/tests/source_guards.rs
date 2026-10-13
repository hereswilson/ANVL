use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: Result<u8, PanicPayload>) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget)
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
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
        assert_eq!(reference, ssa, "{source}");
        assert!(reference.complete(), "{source}: {reference:?}");
        match &expected {
            Ok(value) => assert_eq!(
                reference.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: u128::from(*value)
                }))
            ),
            Err(payload) => assert!(
                matches!(reference.outcome(),Some(Outcome::Panic(info)) if info.payload()==payload)
            ),
        }
    }
}

#[test]
fn guards_run_in_order_once_and_false_guards_preserve_updates() {
    for (value, expected) in [(5, 17), (2, 29)] {
        check(
            &format!(
                "module main; fn probe(inout visits:u8,answer:bool)->bool !{{panic}} {{ visits=visits+1_u8; answer }} fn main()->u8 !{{panic}} {{ var visits=0_u8; let result=match {value}_u8 {{ 0_u8 if probe(inout visits,true)=>99_u8, n if probe(inout visits,n==5_u8)=>7_u8, _ if probe(inout visits,true)=>9_u8, _=>0_u8, }}; visits*10_u8+result }}"
            ),
            Ok(expected),
        );
    }
    check(
        "module main; fn main()->u8 !{panic} { match 5_u8 { 0_u8 if 1_u8/0_u8==0_u8=>99_u8, _=>7_u8, } }",
        Ok(7),
    );
    check(
        "module main; fn main()->u8 !{panic} { match 5_u8 { n if 1_u8/0_u8==n=>99_u8, _=>7_u8, } }",
        Err(PanicPayload::DivideByZero),
    );
}

#[test]
fn wildcard_guards_do_not_reserve_an_affine_scrutinee() {
    // Decision 0025: a wildcard without a binding has no persistent access.
    // Both exits must observe the update, including a false guard's fallback.
    for (answer, expected) in [(true, 7), (false, 9)] {
        check(
            &format!(
                "module main; fn replace(inout word:text, answer:bool)->bool !{{}} {{ word=\"new\"; answer }} fn main()->u8 !{{}} {{ var word=\"old\"; match word {{ _ if replace(inout word,{answer})=>if word==\"new\" {{ 7_u8 }} else {{ 1_u8 }}, _=>if word==\"new\" {{ 9_u8 }} else {{ 2_u8 }}, }} }}"
            ),
            Ok(expected),
        );
    }
}

#[test]
fn failed_wildcard_guard_tests_the_current_affine_place_in_the_next_arm() {
    check(
        "module main; fn replace(inout word:text)->bool !{} { word=\"new\"; false } fn main()->u8 !{} { var word=\"old\"; match word { _ if replace(inout word)=>1_u8, observed=>if observed==\"new\" { 9_u8 } else { 2_u8 }, } }",
        Ok(9),
    );
    // Declared affine enums must be read as places even when their current
    // variant holds only Copy data. Cover both a local and an inout parameter.
    for expression in [
        "match value { _ if replace(inout value)=>1_u8, Item::Text(word)=>if word==\"new\" { 9_u8 } else { 2_u8 }, Item::Number(number)=>number, }",
        "choose(inout value)",
    ] {
        check(
            &format!(
                "module main; enum Item {{ Number(u8), Text(text), }} fn replace(inout value:Item)->bool !{{}} {{ value=Item::Text(\"new\"); false }} fn choose(inout value:Item)->u8 !{{}} {{ match value {{ _ if replace(inout value)=>1_u8, Item::Text(word)=>if word==\"new\" {{ 9_u8 }} else {{ 2_u8 }}, Item::Number(number)=>number, }} }} fn main()->u8 !{{}} {{ var value=Item::Number(3_u8); {expression} }}"
            ),
            Ok(9),
        );
    }
}

#[test]
fn never_guards_exit_without_entering_the_arm_body() {
    check(
        "module main; fn main()->u8 !{} { loop { match 1_u8 { n if { break 7_u8; }=>9_u8, _=>0_u8, }; } }",
        Ok(7),
    );
    check(
        "module main; fn main()->u8 !{} { match 1_u8 { n if { return 7_u8; }=>9_u8, _=>0_u8, } }",
        Ok(7),
    );
}

#[test]
fn failed_guards_leave_owned_payloads_for_the_selected_arm() {
    check(
        r#"module main; fn choose(take word:text)->text !{} { match take word { value if value=="hello"=>take value, value=>take value, } } fn main()->u8 !{} { if choose("hello")=="hello" { 7_u8 } else { 0_u8 } }"#,
        Ok(7),
    );
    check(
        r#"module main; enum Message { Missing, Data(text), } fn main()->u8 !{} { let message=Message::Data("hello"); match take message { Message::Data(value) if value=="wrong"=>9_u8, Message::Data(value)=>if value=="hello" { 7_u8 } else { 0_u8 }, Message::Missing=>0_u8, } }"#,
        Ok(7),
    );
    check(
        r#"module main; fn main()->u8 !{} { let word="hello"; let result=match word { value if value=="wrong"=>9_u8, value=>if value=="hello" { 7_u8 } else { 0_u8 }, }; if word=="hello" { result } else { 1_u8 } }"#,
        Ok(7),
    );
    check(
        r#"module main; fn main()->u8 !{panic} { let word="hello"; match take word { value if 1_u8/0_u8==0_u8=>9_u8, _=>7_u8, } }"#,
        Err(PanicPayload::DivideByZero),
    );
}

#[test]
fn guarded_payloads_cannot_move_and_fallthrough_tracks_outer_moves() {
    for (source, code) in [
        (
            r#"module main; fn main()->text !{} { let word="hello"; match word { value=>if value=="hello" { take word } else { "wrong" }, } }"#,
            "O4004",
        ),
        (
            r#"module main; fn consume(take value:text)->bool !{} { true } fn main()->u8 !{} { match "hello" { value if consume(take value)=>1_u8, _=>0_u8, } }"#,
            "O4005",
        ),
        (
            r#"module main; fn consume(take value:text)->bool !{} { false } fn main()->text !{} { let word="hello"; match true { _ if consume(take word)=>"first", _=>take word, } }"#,
            "O4001",
        ),
    ] {
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains(code), "{source}: {error}");
    }
}
