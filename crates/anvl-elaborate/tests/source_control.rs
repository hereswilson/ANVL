use anvl_elaborate::compile_source_with_admission;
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
        for observation in [&reference, &ssa] {
            assert!(observation.complete(), "{source}: {observation:?}");
            assert_eq!(observation.invalid(), None, "{source}");
            assert_eq!(observation.limit(), None, "{source}");
            match &expected {
                Ok(value) => assert_eq!(
                    observation.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: (*value).into()
                    })),
                    "{source}"
                ),
                Err(payload) => assert!(
                    matches!(observation.outcome(), Some(Outcome::Panic(info)) if info.payload() == payload),
                    "{source}: {observation:?}"
                ),
            }
        }
    }
}

#[test]
fn loop_exits_and_nested_continue_keep_the_correct_scope() {
    for (body, expected) in [
        (
            "var i=0_u8; loop { match i { 5_u8=>{ break; }, _=>{ i=i+1_u8; }, }; }; i",
            5,
        ),
        (
            "var i=0_u8; var total=0_u8; while i<4_u8 { i=i+1_u8; match i { 2_u8=>{ continue; }, _=>{ total=total+i; }, }; }; total",
            8,
        ),
        (
            "var i=0_u8; loop { i=i+1_u8; if i==7_u8 { break; }; }; i",
            7,
        ),
        (
            "var outer=0_u8; var total=0_u8; loop { outer=outer+1_u8; var inner=0_u8; loop { inner=inner+1_u8; if inner==2_u8 { break; }; total=total+1_u8; }; if outer==3_u8 { break; }; }; total",
            3,
        ),
        (
            "var outer=0_u8; var total=0_u8; while outer<3_u8 { outer=outer+1_u8; var inner=0_u8; loop { inner=inner+1_u8; if inner==2_u8 { continue; }; if inner==4_u8 { break; }; total=total+1_u8; }; }; total",
            6,
        ),
        ("let answer=loop { break 7_u8; }; answer", 7),
        (
            "var i=0_u8; loop { i=i+1_u8; if i==3_u8 { break; }; continue; }; i",
            3,
        ),
        (
            "var i=0_u8; while i<3_u8 { i=i+1_u8; if i==2_u8 { continue; }; }; i",
            3,
        ),
    ] {
        check(
            &format!("module main; fn main()->u8 !{{panic}} {{ {body} }}"),
            Ok(expected),
        );
    }
}

#[test]
fn return_stops_later_work_and_preserves_completed_inout_updates() {
    check(
        "module main; fn consume(take value:text,x:u8)->u8 !{} { x } fn fail()->u8 !{panic} { 1_u8/0_u8 } fn main()->u8 !{panic} { consume(\"owned\",fail()) }",
        Err(PanicPayload::DivideByZero),
    );
    check(
        "module main; fn text_value(inout n:u8)->text !{panic} { n=n+1_u8; \"ab\" } fn stop()->usize !{panic} { 1_usize/0_usize } fn main()->u8 !{panic} { var n=0_u8; text::scalar_at(text_value(inout n),stop()); n }",
        Err(PanicPayload::DivideByZero),
    );
    check(
        "module main; fn mark(inout value:u8)->unit !{} { value=3_u8; return; value=7_u8; } fn main()->u8 !{panic} { var value=0_u8; mark(inout value); value }",
        Ok(3),
    );
    check(
        "module main; fn main()->u8 !{panic} { loop { loop { break 9_u16; }; return 7_u8; } }",
        Ok(7),
    );
    check(
        "module main; fn main()->u8 !{panic} { return 8_u8; 1_u8/0_u8 }",
        Ok(8),
    );
    check(
        "module main; fn exit(inout value:u8)->u8 !{} { value=7_u8; return value; value=9_u8; } fn main()->u8 !{panic} { var value=1_u8; let got=exit(inout value); value+got }",
        Ok(14),
    );
    check(
        "module main; fn main()->u8 !{panic} { loop { let value=255_u8+1_u8; break; }; 0_u8 }",
        Err(PanicPayload::Overflow),
    );
}

#[test]
fn control_exits_reject_incompatible_types_and_missing_targets() {
    for body in [
        "loop { if true { break 1_u8; } else { break false; } }",
        "while true { break 1_u8; }; 0_u8",
        "return false;",
        "break;",
        "continue;",
    ] {
        let source = format!("module main; fn main()->u8 !{{panic}} {{ {body} }}");
        assert!(
            anvl_elaborate::compile_source(source.as_bytes(), TargetPointerWidth::W64).is_err(),
            "{source}"
        );
    }
}
