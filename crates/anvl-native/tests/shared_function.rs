use anvl_elaborate::compile_source_with_admission;
use anvl_native::shared::{self, ExecutionLimits, Limits, Target};
use anvl_runtime::{MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;
fn compile(source: &str) -> anvl_ssa::VerifiedProgram {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut budget)
        .unwrap()
        .program
}
fn compare(source: &str) -> anvl_runtime::SemanticObservation {
    compare_with_arguments(source, &[])
}
fn compare_with_arguments(
    source: &str,
    arguments: &[RuntimeValue],
) -> anvl_runtime::SemanticObservation {
    let program = compile(source);
    let input = MachineInput::new(arguments.iter().cloned(), [], [], MachineLimits::generous())
        .unwrap()
        .with_sufficient_resources();
    let reference = anvl_ssa::SsaInterpreter::new(&program, input.clone()).run();
    for target in [Target::WindowsX64V2, Target::LinuxX64V2] {
        let mut first = None;
        for n in [1, 2, 3, 7, 22] {
            let workers = NonZeroUsize::new(n).unwrap();
            let raw = shared::lower(&program, target, Limits::default(), workers).unwrap();
            let verified = shared::verify(&program, raw, Limits::default(), workers).unwrap();
            assert_eq!(
                verified,
                shared::lower_and_verify(&program, target, Limits::default(), workers).unwrap()
            );
            if let Some(first) = &first {
                assert_eq!(first, &verified);
            } else {
                first = Some(verified.clone());
            }
            assert_eq!(
                shared::interpret_with_input(&verified, &input, ExecutionLimits::default())
                    .unwrap(),
                reference
            );
            #[cfg(all(feature = "native-dev", anvl_native_sdk))]
            if n == 1
                && arguments.is_empty()
                && target
                    == if cfg!(windows) {
                        Target::WindowsX64V2
                    } else {
                        Target::LinuxX64V2
                    }
            {
                use shared::native::{self, Optimization, Options};
                for optimization in [Optimization::None, Optimization::Speed] {
                    let artifact = native::compile(
                        &verified,
                        &Options {
                            optimization,
                            verifier: true,
                            ..Options::default()
                        },
                    )
                    .unwrap();
                    assert_eq!(
                        artifact
                            .link(NonZeroUsize::MIN)
                            .unwrap()
                            .execute(&input)
                            .unwrap()
                            .observation,
                        reference
                    );
                }
            }
        }
    }
    reference
}
#[test]
fn generated_indirect_signatures_preserve_narrow_wide_float_and_aggregate_lanes() {
    for (ty, value) in [
        ("u8", "255_u8"),
        ("i8", "~127_i8"),
        ("u16", "65535_u16"),
        ("i16", "~32767_i16"),
        ("u32", "4294967295_u32"),
        ("i32", "~2147483647_i32"),
        ("u64", "18446744073709551615_u64"),
        ("i64", "~9223372036854775807_i64"),
        ("u128", "340282366920938463463374607431768211455_u128"),
        ("i128", "~170141183460469231731687303715884105727_i128"),
        ("f32", "-0.0_f32"),
        ("f64", "1.5_f64"),
        ("char", "'🦀'"),
        ("bool", "true"),
        ("unit", "()"),
        ("text", "\"é🦀\""),
        ("(u8,u64)", "(255_u8,18446744073709551615_u64)"),
        (
            "[u128;2]",
            "[1_u128,340282366920938463463374607431768211455_u128]",
        ),
        ("Option<u64>", "Option::Some(18446744073709551615_u64)"),
        ("Result<u32,u32>", "Result::Err(4294967295_u32)"),
    ] {
        let source = format!(
            "module main; fn echo(take x:{ty})->{ty} {{take x}} fn apply(f:fn(take {ty})->{ty},take x:{ty})->{ty} {{f(take x)}} fn main()->bool {{apply(echo,{value})=={value}}} "
        );
        assert_eq!(
            compare(&source).outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true))),
            "{ty}"
        );
    }
    assert_eq!(compare("module main; fn mix(z:unit,a:i8,b:u128,c:f32,d:(u32,u32),e:Option<u64>)->(u64,f64) {if a==~127_i8 && b==340282366920938463463374607431768211455_u128 && c==1.5_f32 && d==(4294967295_u32,7_u32) && e==Option::Some(18446744073709551615_u64) {(7_u64,-0.0_f64)} else {(0_u64,3.0_f64)}} fn main()->bool {let f=mix;f((),~127_i8,340282366920938463463374607431768211455_u128,1.5_f32,(4294967295_u32,7_u32),Option::Some(18446744073709551615_u64))==(7_u64,0.0_f64)}").outcome(),Some(&Outcome::Return(RuntimeValue::Bool(true))));
}
#[test]
fn function_pointers_round_trip_arrays_records_boxes_and_return_values() {
    let observation = compare(
        "module main; struct R {op:fn(u8)->u8 !{panic},} fn first(x:u8)->u8 !{panic} {x+1_u8} fn second(x:u8)->u8 !{panic} {x+7_u8} fn choose(flag:bool)->fn(u8)->u8 !{panic} {if flag {first} else {second}} fn main()->u8 !{alloc,panic} {let ops=[first,second];let r=R {op:choose(false)};let boxed=box(choose(true));let f=unbox(take boxed);ops[0](1_u8)+ops[1](2_u8)+r.op(3_u8)+f(4_u8)}",
    );
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W8,
            value: 26
        }))
    );
    let observation = compare(
        "module main; fn next(x:u8)->u8 !{panic} {x+1_u8} fn main()->fn(u8)->u8 !{panic} {next}",
    );
    assert!(matches!(
        observation.outcome(),
        Some(Outcome::Return(RuntimeValue::Function {
            target: TargetPointerWidth::W64,
            ..
        }))
    ));
}
#[test]
fn indirect_inout_is_write_through_across_argument_checks_and_d1_panic() {
    let observation = compare_with_arguments(
        "module main; fn stop(inout n:u8,value:u8) !{panic} {n=value;panic(\"stop\");} fn invoke(f:fn(inout u8,u8)->unit !{panic},inout n:u8) !{panic} {f(inout n,[7_u8][0]);} fn main(inout n:u8)->u8 !{panic} {invoke(stop,inout n);n}",
        &[RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W8,
            value: 1,
        }],
    );
    assert!(
        matches!(observation.outcome(),Some(Outcome::Panic(info)) if info.payload()==&anvl_runtime::PanicPayload::Explicit("stop".into()))
    );
}
#[test]
fn concrete_generic_callbacks_keep_per_instance_panic_subjects() {
    let observation = compare(
        "module main; fn id<T>(take x:T)->T {take x} fn plus(x:u8)->u8 !{panic} {x+1_u8} fn apply<T>(f:fn(T)->T !{panic},take x:T)->T !{panic} {f(take x)} fn main()->u8 !{panic} {apply(plus,id(255_u8))}",
    );
    assert!(
        matches!(observation.outcome(),Some(Outcome::Panic(info)) if info.payload()==&anvl_runtime::PanicPayload::Overflow)
    );
}
