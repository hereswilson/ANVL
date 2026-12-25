use anvl_elaborate::compile_source_with_admission;
use anvl_native::shared::{self, ExecutionLimits, Limits, Target};
use anvl_runtime::{MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;

fn compare(source: &str, expected: RuntimeValue) {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let program =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut budget)
            .unwrap()
            .program;
    let reference = anvl_ssa::SsaInterpreter::new(
        &program,
        MachineInput::new([], [], [], MachineLimits::generous())
            .unwrap()
            .with_sufficient_resources(),
    )
    .run();
    assert_eq!(reference.outcome(), Some(&Outcome::Return(expected)));
    for target in [Target::WindowsX64V2, Target::LinuxX64V2] {
        for count in [1, 2, 3, 7, 22] {
            let workers = NonZeroUsize::new(count).unwrap();
            let raw = shared::lower(&program, target, Limits::default(), workers).unwrap();
            let verified = shared::verify(&program, raw, Limits::default(), workers).unwrap();
            assert_eq!(
                shared::lower_and_verify(&program, target, Limits::default(), workers).unwrap(),
                verified
            );
            assert_eq!(
                shared::interpret(&verified, &[], ExecutionLimits::default()).unwrap(),
                reference
            );
        }
    }
}

#[test]
fn declared_types_that_double_on_every_step_reach_a_limit_and_not_the_memory() {
    // `Box` lets the checker accept this chain, but its layouts double each time.
    let lower = |count: usize| {
        let chain = (0..count).map(|step| {
            let next = step + 1;
            format!("struct S{step}<T> {{ next:Option<Box<S{next}<(T,T)>>>, }} ")
        });
        let source = format!(
            "module main; {} struct S{count}<T> {{ value:T, }} \
             fn main()->u8 {{ let s:S0<u8> = S0 {{ next:Option::None }}; 7_u8 }}",
            chain.collect::<String>()
        );
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
        let target = TargetPointerWidth::W64;
        let program = compile_source_with_admission(source.as_bytes(), target, &mut budget)
            .unwrap()
            .program;
        shared::lower(
            &program,
            Target::LinuxX64V2,
            Limits::default(),
            NonZeroUsize::MIN,
        )
    };
    assert!(lower(8).is_ok());
    let error = lower(40).unwrap_err();
    assert!(matches!(error, shared::Error::Limit(_)), "{error:?}");
}

#[test]
fn register_pairs_and_address_enums_round_trip_without_reading_inactive_bytes() {
    compare(
        "module main; enum Wide { Empty, Data(u64,u64,u64), } fn echo(x:Wide)->Wide {x} fn option(x:Option<u64>)->Option<u64> {x} fn result(x:Result<u32,u32>)->Result<u32,u32> {x} fn main()->bool {echo(Wide::Empty)==Wide::Empty && echo(Wide::Data(1_u64,2_u64,3_u64))==Wide::Data(1_u64,2_u64,3_u64) && option(Option::Some(18446744073709551615_u64))==Option::Some(18446744073709551615_u64) && option(Option::None)==Option::None && result(Result::Err(4294967295_u32))==Result::Err(4294967295_u32)}",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn nested_record_patterns_guards_and_question_propagation_keep_arm_order() {
    compare(
        "module main; enum E { A {n:u32,tag:bool,}, B((u32,u8)), } struct Outer { e:E, } fn choose(x:Outer)->u32 {match x {Outer {e:E::A {n,tag:true}} if n>10_u32=>99_u32,Outer {e:E::A {n,tag:true}}=>n,Outer {e:E::A {n:_,tag:false}}=>0_u32,Outer {e:E::B((n,_))}=>n,}} fn half(x:u32)->Result<u32,u8> !{panic} {if x%2_u32==0_u32 {Result::Ok(x/2_u32)} else {Result::Err(3_u8)}} fn quarter(x:u32)->Result<u32,u8> !{panic} {let a=half(x)?;half(a)} fn main()->bool !{panic} {choose(Outer {e:E::A {n:7_u32,tag:true}})==7_u32 && choose(Outer {e:E::B((9_u32,2_u8))})==9_u32 && quarter(12_u32)==Result::Ok(3_u32) && quarter(6_u32)==Result::Err(3_u8)}",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn usize_literal_patterns_compare_all_64_bits_at_every_depth() {
    compare(
        "module main; struct S { at:usize, tag:u32, } fn pick(n:usize)->u32 {match n {0_usize=>1_u32,3_usize=>2_u32,4294967299_usize=>3_u32,18446744073709551615_usize=>4_u32,_=>5_u32,}} fn deep(x:Option<(usize,S)>)->u32 {match x {Option::Some((3_usize,S {at:4_usize,..}))=>6_u32,Option::Some((3_usize,_))=>7_u32,Option::Some(_)=>8_u32,Option::None=>9_u32,}} fn at(n:usize,m:usize)->Option<(usize,S)> {Option::Some((n,S {at:m,tag:4_u32}))} fn main()->(u32,u32,u32,u32,u32,u32,u32,u32,u32) {(pick(0_usize),pick(3_usize),pick(4294967299_usize),pick(usize::MAX),pick(4294967296_usize),deep(at(3_usize,4_usize)),deep(at(3_usize,5_usize)),deep(at(4_usize,4_usize)),deep(Option::None))}",
        RuntimeValue::Tuple(
            (1..=9)
                .map(|value| RuntimeValue::Unsigned {
                    width: anvl_runtime::IntegerWidth::W32,
                    value,
                })
                .collect(),
        ),
    );
}

#[test]
fn enum_equality_uses_active_fields_and_ieee_float_comparison() {
    compare(
        "module main; enum E { Empty, A(f64), B(f64), } fn main()->bool {let nan=0.0_f64/0.0_f64;E::Empty==E::Empty && E::A(0.0_f64)==E::A(-0.0_f64) && E::A(nan)!=E::A(nan) && E::A(nan)!=E::B(nan)}",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn exact_checked_conversions_cover_fractional_values_wide_bounds_and_unicode() {
    compare(
        r"module main; fn main()->bool {u8::checked_from(255_u128)==Option::Some(255_u8) && u8::checked_from(256_u128)==Option::None && i8::checked_from(-129_i128)==Option::None && i8::checked_from(-128_i128)==Option::Some(~127_i8) && u32::checked_from(-0.0_f64)==Option::Some(0_u32) && u32::checked_from(-0.9_f64)==Option::None && i32::checked_from(2.5_f64)==Option::None && i32::checked_from(0.0_f64/0.0_f64)==Option::None && i64::checked_from(9223372036854775808.0_f64)==Option::None && char::checked_from(65_u8)==Option::Some('A') && char::checked_from(-1_i8)==Option::None && char::checked_from(340282366920938463463374607431768211455_u128)==Option::None && char::checked_from(55296_u32)==Option::None && char::checked_from(1114111_u32)==Option::Some('\u{10FFFF}')}",
        RuntimeValue::Bool(true),
    );
}
