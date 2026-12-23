use anvl_elaborate::compile_source_with_admission;
use anvl_native::shared::{self, ExecutionLimits, Limits, Target};
use anvl_runtime::{
    IntegerWidth, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;
fn compare(source: &str, arguments: &[RuntimeValue]) -> anvl_runtime::SemanticObservation {
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let program =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
            .unwrap()
            .program;
    compare_program(&program, arguments)
}
fn compare_program(
    program: &anvl_ssa::VerifiedProgram,
    arguments: &[RuntimeValue],
) -> anvl_runtime::SemanticObservation {
    let input = MachineInput::new(arguments.iter().cloned(), [], [], MachineLimits::generous())
        .unwrap()
        .with_sufficient_resources();
    let reference = anvl_ssa::SsaInterpreter::new(program, input.clone()).run();
    for target in [Target::WindowsX64V2, Target::LinuxX64V2] {
        let verify = |n| {
            let workers = NonZeroUsize::new(n).unwrap();
            let raw = shared::lower(program, target, Limits::default(), workers).unwrap();
            let verified = shared::verify(program, raw, Limits::default(), workers).unwrap();
            assert_eq!(
                verified,
                shared::lower_and_verify(program, target, Limits::default(), workers).unwrap()
            );
            verified
        };
        let verified = verify(1);
        for workers in [2, 3, 7, 22] {
            assert_eq!(verified, verify(workers), "{target:?}, {workers} workers");
        }
        assert_eq!(
            shared::interpret_with_input(&verified, &input, ExecutionLimits::default()).unwrap(),
            reference
        );
        #[cfg(all(feature = "native-dev", anvl_native_sdk))]
        if arguments.is_empty()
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
    reference
}
fn byte(n: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: n,
    }
}
#[test]
fn array_calls_copies_nested_updates_and_repetition_keep_value_semantics() {
    let observation = compare(
        "module main; struct S {items:[[u8;2];2],} fn echo(a:[u8;2])->[u8;2] {a} fn wide(a:[u128;2])->[u128;2] {a} fn update(inout s:S,i:usize,j:usize) !{panic} {s.items[i][j]=9_u8;} fn seed(inout n:u8)->u8 !{panic} {n=n+1_u8;n} fn main()->bool !{panic} {var s=S {items:[[1_u8,2_u8],[3_u8,4_u8]]};let copy=s;update(inout s,1_usize,0_usize);var n=0_u8;let zero=[seed(inout n);0];let repeated=[seed(inout n);3];echo(s.items[1])==[9_u8,4_u8] && copy.items[1]==[3_u8,4_u8] && wide([1_u128,340282366920938463463374607431768211455_u128])==[1_u128,340282366920938463463374607431768211455_u128] && repeated==[2_u8,2_u8,2_u8] && n==2_u8}",
        &[],
    );
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}
#[test]
fn bounds_subjects_and_inout_commits_preserve_panic_order() {
    let source = "module main; fn main(inout a:[[u8;2];2],i:usize)->u8 !{panic} {a[0][1]=7_u8;a[1][i]=5_u8;1_u8/0_u8}";
    let array = RuntimeValue::Array(
        vec![
            RuntimeValue::Array(vec![byte(1), byte(2)].into()),
            RuntimeValue::Array(vec![byte(3), byte(4)].into()),
        ]
        .into(),
    );
    for index in [1, 2, u64::MAX] {
        let observation = compare(
            source,
            &[
                array.clone(),
                RuntimeValue::Unsigned {
                    width: IntegerWidth::Pointer64,
                    value: u128::from(index),
                },
            ],
        );
        let payload = if index < 2 {
            anvl_runtime::PanicPayload::DivideByZero
        } else {
            anvl_runtime::PanicPayload::Bounds
        };
        assert!(
            matches!(observation.outcome(),Some(Outcome::Panic(info)) if info.payload()==&payload)
        );
        assert_eq!(
            observation.inout_outputs(),
            &[RuntimeValue::Array(
                vec![
                    RuntimeValue::Array(vec![byte(1), byte(7)].into()),
                    RuntimeValue::Array(vec![byte(3), byte(if index < 2 { 5 } else { 4 })].into())
                ]
                .into()
            )]
        );
    }
}
#[test]
fn array_equality_obeys_ieee_and_repetition_does_not_copy_a_seed_effect() {
    let result = compare(
        "module main; fn main()->bool {let nan=0.0_f64/0.0_f64;[nan,0.0_f64]!=[nan,-0.0_f64] && [0.0_f64,-0.0_f64]==[-0.0_f64,0.0_f64] && [();0]==[();0]}",
        &[],
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}
#[test]
fn returning_saved_array_preserves_the_version_before_an_indexed_write() {
    let observation = compare(
        r#"module main;
fn snapshot(i:usize)->[u64;16] !{panic} {
    var data=[3_u64;16];
    let saved=data;
    data[i]=9_u64;
    saved
}
fn main()->bool !{panic} {
    let result=snapshot(0_usize);
    result[0]==3_u64 && result[15]==3_u64
}
"#,
        &[],
    );
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}
