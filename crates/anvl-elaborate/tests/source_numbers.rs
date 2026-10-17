use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: RuntimeValue) {
    check_outcome(source, Ok(expected));
}

fn check_outcome(source: &str, expected: Result<RuntimeValue, PanicPayload>) {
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
                Some(&Outcome::Return(value.clone())),
                "{source}"
            ),
            Err(payload) => assert!(
                matches!(reference.outcome(), Some(Outcome::Panic(info)) if info.payload() == payload),
                "{source}: {reference:?}"
            ),
        }
    }
}

#[test]
fn operator_facts_keep_each_spelling_at_shared_expression_spans() {
    check(
        "module main; fn main()->i32 !{panic} { if !false && true || false { 20_i32 + 8_i32 - 3_i32 * 2_i32 } else { ~(-1_i32) } }",
        RuntimeValue::Signed {
            width: IntegerWidth::W32,
            value: 22,
        },
    );
}

#[test]
fn float_literals_and_contextual_integers_keep_their_width() {
    check(
        "module main; fn main()->f32 { 3.25_f32 }",
        RuntimeValue::Float32(3.25_f32.to_bits()),
    );
    check(
        "module main; fn main()->f64 { 1_000.25_f64 }",
        RuntimeValue::Float64(1000.25_f64.to_bits()),
    );
    check(
        "module main; fn main()->f32 { let x:f32=16777216; x }",
        RuntimeValue::Float32(16777216_f32.to_bits()),
    );
    check(
        "module main; fn main()->f64 { let x:f64=9007199254740992; x }",
        RuntimeValue::Float64(9007199254740992_f64.to_bits()),
    );
    check(
        "module main; fn id<T>(take x:T)->T { take x } fn main()->f64 !{panic} { let xs=[2.5_f64,3.5_f64]; id(xs[1_usize]) }",
        RuntimeValue::Float64(3.5_f64.to_bits()),
    );
}

#[test]
fn float_body_arithmetic_is_ieee_and_negation_is_pure() {
    check(
        "module main; fn main()->f32 { let x=3.0_f32; -(x*2.0_f32-1.0_f32)/4.0_f32 }",
        RuntimeValue::Float32((-1.25_f32).to_bits()),
    );
    check(
        "module main; fn main()->f64 { let x=3.0_f64; x*2.0_f64+1.5_f64 }",
        RuntimeValue::Float64(7.5_f64.to_bits()),
    );
    check(
        "module main; fn main()->f64 { -0.0_f64 }",
        RuntimeValue::Float64((-0.0_f64).to_bits()),
    );
    check(
        "module main; fn main()->f32 { 1.0_f32/0.0_f32 }",
        RuntimeValue::Float32(f32::INFINITY.to_bits()),
    );
    check(
        "module main; fn main()->f64 { 0.0_f64/0.0_f64 }",
        RuntimeValue::Float64(0x7ff8_0000_0000_0000),
    );
    check(
        "module main; fn main()->f32 { -(0.0_f32/0.0_f32) }",
        RuntimeValue::Float32(0x7fc0_0000),
    );
}

#[test]
fn wide_integer_literals_cover_the_full_scalar_range() {
    check(
        "module main; fn main()->u128 { 340282366920938463463374607431768211455_u128 }",
        RuntimeValue::Unsigned {
            width: IntegerWidth::W128,
            value: u128::MAX,
        },
    );
    check(
        "module main; fn main()->u128 !{panic} { let xs=[340282366920938463463374607431768211455_u128;2]; xs[1_usize] }",
        RuntimeValue::Unsigned {
            width: IntegerWidth::W128,
            value: u128::MAX,
        },
    );
    check(
        "module main; fn main()->i128 { 170141183460469231731687303715884105727_i128 }",
        RuntimeValue::Signed {
            width: IntegerWidth::W128,
            value: i128::MAX,
        },
    );
    check(
        "module main; fn main()->i128 !{panic} { -170141183460469231731687303715884105727_i128-1_i128 }",
        RuntimeValue::Signed {
            width: IntegerWidth::W128,
            value: i128::MIN,
        },
    );
}

#[test]
fn wide_integer_arithmetic_remains_checked() {
    check_outcome(
        "module main; fn main()->u128 !{panic} { let x=340282366920938463463374607431768211455_u128; x+1_u128 }",
        Err(PanicPayload::Overflow),
    );
    check_outcome(
        "module main; fn main()->i128 !{panic} { let x=-170141183460469231731687303715884105727_i128-1_i128; x / -1_i128 }",
        Err(PanicPayload::Overflow),
    );
    check_outcome(
        "module main; fn main()->i128 !{panic} { let x=-170141183460469231731687303715884105727_i128-1_i128; x % -1_i128 }",
        Err(PanicPayload::Overflow),
    );
}
