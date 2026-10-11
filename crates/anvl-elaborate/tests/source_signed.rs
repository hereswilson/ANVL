use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, width: IntegerWidth, expected: Result<i128, PanicPayload>) {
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
                    Some(&Outcome::Return(RuntimeValue::Signed {
                        width,
                        value: *value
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
fn signed_widths_preserve_boundaries_and_checked_arithmetic() {
    for (ty, width, min, max) in [
        (
            "i8",
            IntegerWidth::W8,
            i128::from(i8::MIN),
            i128::from(i8::MAX),
        ),
        (
            "i16",
            IntegerWidth::W16,
            i128::from(i16::MIN),
            i128::from(i16::MAX),
        ),
        (
            "i32",
            IntegerWidth::W32,
            i128::from(i32::MIN),
            i128::from(i32::MAX),
        ),
        (
            "i64",
            IntegerWidth::W64,
            i128::from(i64::MIN),
            i128::from(i64::MAX),
        ),
        ("i128", IntegerWidth::W128, i128::MIN, i128::MAX),
    ] {
        let minimum = format!("(0_{ty} - {max}_{ty} - 1_{ty})");
        for (body, expected) in [
            (format!("{max}_{ty}"), Ok(max)),
            (minimum.clone(), Ok(min)),
            (format!("-7_{ty}"), Ok(-7)),
            (format!("--7_{ty}"), Ok(7)),
            (format!("{max}_{ty} + 1_{ty}"), Err(PanicPayload::Overflow)),
            (format!("{minimum} - 1_{ty}"), Err(PanicPayload::Overflow)),
            (format!("-{minimum}"), Err(PanicPayload::Overflow)),
            (format!("(-7_{ty}) / 2_{ty}"), Ok(-3)),
            (format!("(-7_{ty}) % 2_{ty}"), Ok(-1)),
            (format!("7_{ty} / (-2_{ty})"), Ok(-3)),
            (format!("7_{ty} % (-2_{ty})"), Ok(1)),
            (
                format!("{minimum} / (-1_{ty})"),
                Err(PanicPayload::Overflow),
            ),
            (
                format!("{minimum} % (-1_{ty})"),
                Err(PanicPayload::Overflow),
            ),
            (format!("1_{ty} / 0_{ty}"), Err(PanicPayload::DivideByZero)),
            (format!("1_{ty} % 0_{ty}"), Err(PanicPayload::DivideByZero)),
        ] {
            let source = format!(
                "module main; fn id(x: {ty}) -> {ty} !{{}} {{ x }} fn main() -> {ty} !{{panic}} {{ id({body}) }}"
            );
            check(&source, width, expected);
        }
    }
}

#[test]
fn unary_boolean_negation_is_not_discarded() {
    let source = "module main; fn main() -> i8 !{panic} { if !false { -3_i8 } else { 7_i8 } }";
    check(source, IntegerWidth::W8, Ok(-3));
}
