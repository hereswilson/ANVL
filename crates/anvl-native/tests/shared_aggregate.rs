use anvl_elaborate::compile_source_with_admission;
use anvl_native::shared::{self, ExecutionLimits, Limits, Target};
use anvl_runtime::{
    IntegerWidth, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use std::num::NonZeroUsize;

fn compare(source: &str) -> RuntimeValue {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let program =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut budget)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"))
            .program;
    let expected = SsaInterpreter::new(
        &program,
        MachineInput::new([], [], [], MachineLimits::generous()).unwrap(),
    )
    .run();
    assert!(expected.complete());
    for target in [Target::WindowsX64V2, Target::LinuxX64V2] {
        for workers in [1, 2, 3, 7, 22] {
            let workers = NonZeroUsize::new(workers).unwrap();
            let draft = shared::lower(&program, target, Limits::default(), workers).unwrap();
            let verified = shared::verify(&program, draft, Limits::default(), workers).unwrap();
            assert_eq!(
                shared::lower_and_verify(&program, target, Limits::default(), workers).unwrap(),
                verified
            );
            assert_eq!(
                shared::interpret(&verified, &[], ExecutionLimits::default()).unwrap(),
                expected,
                "{source}"
            );
        }
    }
    let Some(Outcome::Return(value)) = expected.outcome() else {
        panic!("{expected:?}");
    };
    value.clone()
}

fn u32_value(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W32,
        value,
    }
}

#[test]
fn record_initializer_order_is_distinct_from_storage_order() {
    assert_eq!(
        compare(
            "module main; struct Pair { first:u32, second:u32, } fn next(inout n:u32)->u32 !{panic} {n=n+1_u32;n} fn main()->u32 !{panic} {var n=0_u32;let p=Pair {second:next(inout n),first:next(inout n)};p.first*10_u32+p.second}"
        ),
        u32_value(21)
    );
}

#[test]
fn scalar_pairs_and_large_aligned_aggregates_round_trip_calls() {
    assert_eq!(
        compare(
            "module main; fn pair(x:u32)->(u32,u32) !{panic} {(x,x+1_u32)} fn main()->u32 !{panic} {match pair(7_u32) {(a,b)=>a*10_u32+b,}}"
        ),
        u32_value(78)
    );
    assert_eq!(
        compare(
            "module main; struct Wide { a:u8,b:u64,c:u16, } fn change(x:Wide)->Wide !{} {var y=x;y.a=9_u8;y} fn main()->bool !{} {let x=Wide {a:1_u8,b:18446744073709551615_u64,c:65535_u16};let y=change(x);x.a==1_u8 && y.a==9_u8 && y.b==18446744073709551615_u64 && y.c==65535_u16}"
        ),
        RuntimeValue::Bool(true)
    );
    assert_eq!(
        compare(
            "module main; fn reverse(x:(u64,u64,u64))->(u64,u64,u64) !{} {match x {(a,b,c)=>(c,b,a),}} fn main()->bool !{} {reverse((1_u64,2_u64,3_u64))==(3_u64,2_u64,1_u64)}"
        ),
        RuntimeValue::Bool(true)
    );
}

#[test]
fn nested_field_updates_and_copy_snapshots_keep_value_semantics() {
    assert_eq!(
        compare(
            "module main; struct Inner { n:u32, } struct Outer { inner:Inner, tag:u8, } fn set(inout x:Outer) !{} {x.inner.n=9_u32;x.tag=7_u8;} fn main()->bool !{} {var x=Outer {inner:Inner {n:3_u32},tag:1_u8};let snapshot=x;set(inout x);snapshot.inner.n==3_u32 && snapshot.tag==1_u8 && x.inner.n==9_u32 && x.tag==7_u8}"
        ),
        RuntimeValue::Bool(true)
    );
}

#[test]
fn structural_equality_observes_float_semantics_and_nested_components() {
    for (a, b, expected) in [
        ("0.0_f64", "-0.0_f64", true),
        ("0.0_f64/0.0_f64", "0.0_f64/0.0_f64", false),
    ] {
        let source = format!(
            "module main; struct R {{ n:u8,p:(f64,u16), }} fn main()->bool !{{}} {{R {{n:7_u8,p:({a},9_u16)}}==R {{n:7_u8,p:({b},9_u16)}}}}"
        );
        assert_eq!(compare(&source), RuntimeValue::Bool(expected));
    }
    assert_eq!(
        compare(
            "module main; fn main()->bool !{} {() == () && (1_u8,(),(2_u32,3_u16)) != (1_u8,(),(2_u32,4_u16))}"
        ),
        RuntimeValue::Bool(true)
    );
}
