use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: u32) {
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
            assert_eq!(
                observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: expected.into()
                })),
                "{source}"
            );
        }
    }
}

#[test]
fn field_writes_preserve_siblings_snapshots_and_inout_updates() {
    for (source, expected) in [
        (
            "module main; struct P {x:u32,y:u32,} fn main()->u32 !{panic} {var p=P{x:1_u32,y:2_u32}; let old=p; p.x=10_u32; old.x+p.x+p.y}",
            13,
        ),
        (
            "module main; struct P {x:u32,y:u32,} struct R {a:P,b:P,} fn main()->u32 !{panic} {var r=R{a:P{x:1_u32,y:2_u32},b:P{x:3_u32,y:4_u32}}; r.a.x=10_u32; r.a.x+r.a.y+r.b.x+r.b.y}",
            19,
        ),
        (
            "module main; struct P {x:u32,y:u32,} fn set(inout p:P)->unit !{} {p.y=9_u32;} fn main()->u32 !{panic} {var p=P{x:1_u32,y:2_u32}; set(inout p); p.x+p.y}",
            10,
        ),
        (
            "module main; struct P {x:u32,y:u32,} fn next(inout n:u32)->u32 !{panic} {n=n+1_u32; n} fn main()->u32 !{panic} {var p=P{x:1_u32,y:2_u32}; var calls=0_u32; p.y=next(inout calls); p.x+p.y+calls}",
            3,
        ),
        (
            "module main; struct P {x:u32,} struct R {p:P,} fn main()->u32 !{} {var r=R{p:P{x:1_u32}}; r.p.x=9_u32; r.p.x}",
            9,
        ),
        (
            "module main; struct P {x:u32,y:u32,} fn change(inout p:P)->u32 !{} {p.y=9_u32; 7_u32} fn main()->u32 !{panic} {var p=P{x:1_u32,y:2_u32}; p.x=change(inout p); p.x+p.y}",
            16,
        ),
    ] {
        check(source, expected);
    }
}

#[test]
fn bitwise_operators_keep_width_sign_and_precedence() {
    for (body, expected) in [
        ("(12_u32 & 10_u32) | (1_u32 ^ 3_u32)", 10),
        ("15_u32 & 10_u32 ^ 3_u32 | 4_u32", 13),
        ("~~7_u32", 7),
        ("if ((-1_i8) & 3_i8)==3_i8 { 1_u32 } else { 0_u32 }", 1),
        ("if (~0_i128)==(-1_i128) { 1_u32 } else { 0_u32 }", 1),
    ] {
        check(
            &format!("module main; fn main()->u32 !{{panic}} {{ {body} }}"),
            expected,
        );
    }
}

#[test]
fn field_writes_do_not_admit_read_only_wrong_type_or_unknown_fields() {
    for body in [
        "let p=P{x:1_u32,y:2_u32}; p.x=3_u32; 0_u32",
        "var p=P{x:1_u32,y:2_u32}; p.x=false; 0_u32",
        "var p=P{x:1_u32,y:2_u32}; p.unknown=3_u32; 0_u32",
    ] {
        let source = format!(
            "module main; struct P {{x:u32,y:u32,}} fn main()->u32 !{{panic}} {{ {body} }}"
        );
        assert!(
            anvl_elaborate::compile_source(source.as_bytes(), TargetPointerWidth::W64).is_err(),
            "{source}"
        );
    }
}

#[test]
fn failing_field_rhs_preserves_only_completed_inout_writes() {
    let source = "module main; struct P {x:u32,y:u32,} fn main(inout p:P)->u32 !{panic} {p.x=7_u32; p.y=1_u32/0_u32; 0_u32}";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget).unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let anvl_type::CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("function type");
        };
        let anvl_type::CanonicalType::Nominal { symbol, .. } = &parameters[0].ty else {
            panic!("record type");
        };
        let definition = compiled.semantic.subject(symbol).unwrap().clone();
        let scalar = |value| RuntimeValue::Unsigned {
            width: IntegerWidth::W32,
            value,
        };
        let value = RuntimeValue::Record {
            definition: definition.clone(),
            fields: vec![scalar(1), scalar(2)].into_boxed_slice(),
        };
        let argument = anvl_runtime::ValidatedValue::from_untyped(
            value,
            parameters[0].ty.clone(),
            context.clone(),
            target,
            &mut budget,
        )
        .unwrap();
        let input = MachineInput::from_typed(
            vec![argument],
            [],
            [],
            MachineLimits::generous(),
            context,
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
            assert!(observation.complete());
            assert!(
                matches!(observation.outcome(), Some(Outcome::Panic(info)) if info.payload() == &anvl_runtime::PanicPayload::DivideByZero)
            );
            assert_eq!(
                observation.inout_outputs(),
                [RuntimeValue::Record {
                    definition: definition.clone(),
                    fields: vec![scalar(7), scalar(2)].into_boxed_slice()
                }]
            );
        }
    }
}
