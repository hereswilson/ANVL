use anvl_elaborate::compile_source_with_admission;
use anvl_native::shared::{self, ExecutionLimits, Limits, Target};
use anvl_runtime::{
    IntegerWidth, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use std::num::NonZeroUsize;

fn compile(source: &str) -> anvl_ssa::VerifiedProgram {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut budget)
        .unwrap()
        .program
}

#[test]
fn scalar_calls_checks_and_d1_panics() {
    let program = compile(
        "module main; fn add(x:u8)->u8 !{panic} { x + 1_u8 } fn main()->u8 !{panic} { add(7_u8) }",
    );
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let expected = SsaInterpreter::new(&program, input).run();
    assert!(matches!(
        expected.outcome(),
        Some(Outcome::Return(RuntimeValue::Unsigned { value: 8, .. }))
    ));
    let draft = shared::lower(
        &program,
        Target::WindowsX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let lowered = shared::verify(&program, draft, Limits::default(), NonZeroUsize::MIN).unwrap();
    assert_eq!(
        shared::interpret(&lowered, &[], ExecutionLimits::default()).unwrap(),
        expected
    );
}

fn compare(source: &str, args: &[RuntimeValue]) -> anvl_runtime::SemanticObservation {
    let program = compile(source);
    let expected = SsaInterpreter::new(
        &program,
        MachineInput::new(
            args.iter().cloned(),
            [],
            [],
            MachineLimits::generous().with_transitions(10_000_000),
        )
        .unwrap(),
    )
    .run();
    assert!(expected.complete(), "{expected:?}");
    let draft = shared::lower(
        &program,
        Target::WindowsX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let lowered = shared::verify(&program, draft, Limits::default(), NonZeroUsize::MIN).unwrap();
    let actual = shared::interpret(&lowered, args, ExecutionLimits::default()).unwrap();
    assert_eq!(actual, expected, "{source}");
    actual
}

#[test]
fn checked_boundaries_and_full_panic_subjects() {
    for (body, payload) in [
        ("255_u8 + 1_u8", PanicPayload::Overflow),
        ("let value=i8::MIN / -1_i8;0_u8", PanicPayload::Overflow),
        ("let value=i128::MIN % -1_i128;0_u8", PanicPayload::Overflow),
        ("let value=3_u64 / 0_u64;0_u8", PanicPayload::DivideByZero),
        ("3_u8 << 8_u64", PanicPayload::InvalidShift),
        ("3_u8 >> -1_i8", PanicPayload::InvalidShift),
        ("assert(false); 0_u8", PanicPayload::AssertionFailed),
        ("panic(\"stop\")", PanicPayload::Explicit("stop".into())),
    ] {
        let source = format!("module main; fn main()->u8 !{{panic}} {{{body}}}");
        let result = compare(&source, &[]);
        let Some(Outcome::Panic(info)) = result.outcome() else {
            panic!("{result:?}")
        };
        assert_eq!(info.payload(), &payload);
    }
}

#[test]
fn loops_recursion_and_contract_order() {
    let source = "module main; fn fib(n:u32)->u32 !{panic} { if n < 2_u32 { n } else { fib(n-1_u32)+fib(n-2_u32) } } fn main()->u32 !{panic} { var n=0_u32; var sum=0_u32; while n<11_u32 {sum=sum+fib(n);n=n+1_u32;};sum }";
    assert!(matches!(
        compare(source, &[]).outcome(),
        Some(Outcome::Return(RuntimeValue::Unsigned { value: 143, .. }))
    ));
    let source = "module main; fn bad()->u8 !{panic} ensures result == 9_u8; {8_u8} fn main()->u8 !{panic} {bad()+255_u8}";
    assert!(
        matches!(compare(source,&[]).outcome(),Some(Outcome::Panic(p)) if matches!(p.payload(),PanicPayload::ContractViolation{..}))
    );
}

#[test]
fn a_for_loop_counts_in_every_integer_type() {
    // Three numbers below the top, then three across the middle of a wide type.
    for (ty, from, to) in [
        ("i8", 124, i8::MAX as i128),
        ("i16", 32764, i16::MAX as i128),
        ("i32", 2147483644, i32::MAX as i128),
        ("i64", 9223372036854775804, i64::MAX as i128),
        ("i128", i128::MAX - 3, i128::MAX),
        ("i128", -18446744073709551617, -18446744073709551614),
        ("i8", -2, 1),
        ("u8", 252, u8::MAX as i128),
        ("u16", 65532, u16::MAX as i128),
        ("u32", 4294967292, u32::MAX as i128),
        ("u64", 18446744073709551612, u64::MAX as i128),
        ("u128", 18446744073709551614, 18446744073709551617),
        ("usize", 18446744073709551612, u64::MAX as i128),
    ] {
        let source = format!(
            "module main; fn main()->u8 !{{panic}} {{var n=0_u8;var last={from}_{ty};for i in {from}_{ty}..{to}_{ty} {{n=n+1_u8;last=i;}};assert(last=={}_{ty});n}}",
            to - 1
        );
        assert!(
            matches!(
                compare(&source, &[]).outcome(),
                Some(Outcome::Return(RuntimeValue::Unsigned { value: 3, .. }))
            ),
            "{source}"
        );
    }
}

#[test]
fn inout_is_write_through_including_callee_panic_and_loop_phis() {
    let source = "module main; fn set(inout x:u8) !{panic} {x=5_u8;panic(\"stop\")} fn main(inout x:u8)->u8 !{panic} {set(inout x);x}";
    let result = compare(
        source,
        &[RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 1,
        }],
    );
    assert_eq!(
        result.inout_outputs(),
        [RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 5
        }]
    );
    let source = "module main; fn bump(inout x:u8) !{panic} {x=x+1_u8;} fn forward(inout x:u8) !{panic} {while x<5_u8 {bump(inout x);};} fn main()->u8 !{panic} {var x=1_u8;forward(inout x);x}";
    assert!(matches!(
        compare(source, &[]).outcome(),
        Some(Outcome::Return(RuntimeValue::Unsigned { value: 5, .. }))
    ));
}

#[test]
fn float_specials_wide_integers_and_rounding() {
    let source = "module main; fn main(x:f64)->f64 {x/x}";
    assert_eq!(
        compare(source, &[RuntimeValue::Float64(0)]).outcome(),
        Some(&Outcome::Return(RuntimeValue::Float64(
            0x7ff8_0000_0000_0000
        )))
    );
    let source = "module main; fn main(x:f64)->i128 !{panic} {i128::round_from(x)}";
    for (float, value) in [(-1.5f64, -2), (-0.5, -1), (0.5, 1), (1.5, 2)] {
        assert_eq!(
            compare(source, &[RuntimeValue::Float64(float.to_bits())]).outcome(),
            Some(&Outcome::Return(RuntimeValue::Signed {
                width: IntegerWidth::W128,
                value
            }))
        );
    }
    let source = "module main; fn id(x:u128)->u128 {x} fn main()->u128 !{panic} {id(340282366920938463463374607431768211455_u128)}";
    assert_eq!(
        compare(source, &[]).outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W128,
            value: u128::MAX
        }))
    );
}

#[test]
fn execution_limits_are_incomplete() {
    let program =
        compile("module main; fn main()->u8 !{panic} {var x=0_u8;while x<10_u8{x=x+1_u8;};x}");
    let draft = shared::lower(
        &program,
        Target::LinuxX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let p = shared::verify(&program, draft, Limits::default(), NonZeroUsize::MIN).unwrap();
    let result = shared::interpret(
        &p,
        &[],
        ExecutionLimits {
            transitions: 1,
            ..ExecutionLimits::default()
        },
    )
    .unwrap();
    assert!(!result.complete());
    assert_eq!(
        result.limit(),
        Some(anvl_runtime::EvaluationLimit::Transitions)
    );
    assert!(result.outcome().is_none());
    let program = compile("module main; fn main(inout x:u8)->u8 {x}");
    let draft = shared::lower(
        &program,
        Target::LinuxX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let p = shared::verify(&program, draft, Limits::default(), NonZeroUsize::MIN).unwrap();
    let args = [RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: 9,
    }];
    let result = shared::interpret(
        &p,
        &args,
        ExecutionLimits {
            storage_objects: 0,
            ..ExecutionLimits::default()
        },
    )
    .unwrap();
    assert!(!result.complete());
    assert_eq!(
        result.limit(),
        Some(anvl_runtime::EvaluationLimit::HeapObjects)
    );
    assert_eq!(result.inout_outputs(), args);
}

#[test]
fn generated_scalar_call_signature_shapes_preserve_exact_bits() {
    let cases = [
        ("unit", RuntimeValue::Unit),
        ("bool", RuntimeValue::Bool(true)),
        ("char", RuntimeValue::Character('🦀')),
        (
            "i8",
            RuntimeValue::Signed {
                width: IntegerWidth::W8,
                value: -128,
            },
        ),
        (
            "i16",
            RuntimeValue::Signed {
                width: IntegerWidth::W16,
                value: -32768,
            },
        ),
        (
            "i32",
            RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: i32::MIN.into(),
            },
        ),
        (
            "i64",
            RuntimeValue::Signed {
                width: IntegerWidth::W64,
                value: i64::MIN.into(),
            },
        ),
        (
            "i128",
            RuntimeValue::Signed {
                width: IntegerWidth::W128,
                value: i128::MIN,
            },
        ),
        (
            "u8",
            RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 255,
            },
        ),
        (
            "u16",
            RuntimeValue::Unsigned {
                width: IntegerWidth::W16,
                value: 65535,
            },
        ),
        (
            "u32",
            RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: u32::MAX.into(),
            },
        ),
        (
            "u64",
            RuntimeValue::Unsigned {
                width: IntegerWidth::W64,
                value: u64::MAX.into(),
            },
        ),
        (
            "u128",
            RuntimeValue::Unsigned {
                width: IntegerWidth::W128,
                value: u128::MAX,
            },
        ),
        (
            "usize",
            RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value: u64::MAX.into(),
            },
        ),
        ("f32", RuntimeValue::Float32(0x8000_0000)),
        ("f64", RuntimeValue::Float64(0xfff0_0000_0000_0000)),
    ];
    for (ty, value) in cases {
        for mode in ["", "inout "] {
            let source = format!(
                "module main; fn pass({mode}x:{ty}, marker:unit)->{ty} {{x}} fn main({mode}x:{ty})->{ty} {{pass({mode}x,())}}"
            );
            let actual = compare(&source, std::slice::from_ref(&value));
            assert_eq!(actual.outcome(), Some(&Outcome::Return(value.clone())));
        }
    }
    let mixed = "module main; fn mix(a:i8,b:f32,marker:unit,c:u128,d:f64,e:bool,f:char)->u128 !{panic} {assert(a == i8::MIN);assert(b == 1.5_f32);assert(d == -2.5_f64);assert(e);assert(f == '🦀');c} fn main(a:i8,b:f32,c:u128,d:f64,e:bool,f:char)->u128 !{panic} {mix(a,b,(),c,d,e,f)}";
    assert_eq!(
        compare(
            mixed,
            &[
                RuntimeValue::Signed {
                    width: IntegerWidth::W8,
                    value: -128
                },
                RuntimeValue::Float32(1.5_f32.to_bits()),
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W128,
                    value: u128::MAX
                },
                RuntimeValue::Float64((-2.5_f64).to_bits()),
                RuntimeValue::Bool(true),
                RuntimeValue::Character('🦀'),
            ]
        )
        .outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W128,
            value: u128::MAX
        }))
    );
}

#[test]
fn malformed_entry_inputs_fail_before_execution_or_storage_admission() {
    let program = compile("module main; fn main(x:i64)->i64 {x}");
    let draft = shared::lower(
        &program,
        Target::WindowsX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let p = shared::verify(&program, draft, Limits::default(), NonZeroUsize::MIN).unwrap();
    for value in [
        RuntimeValue::Signed {
            width: IntegerWidth::Pointer64,
            value: 1,
        },
        RuntimeValue::Signed {
            width: IntegerWidth::W64,
            value: i128::MAX,
        },
        RuntimeValue::Unsigned {
            width: IntegerWidth::W64,
            value: 1,
        },
    ] {
        assert_eq!(
            shared::interpret(&p, &[value], ExecutionLimits::default()),
            Err(shared::InterpretError::Input)
        );
    }
    assert_eq!(
        shared::interpret(&p, &[], ExecutionLimits::default()),
        Err(shared::InterpretError::Input)
    );
}

// Change only instruction choices a second SSA producer can make. Keep the
// checked signatures, control flow and semantic subjects of the source.
fn alternate(
    source: &str,
    mut rewrite: impl FnMut(&anvl_ssa::Instruction) -> Option<anvl_ssa::Instruction>,
) -> anvl_ssa::VerifiedProgram {
    let p = compile(source);
    let functions = p.functions().iter().map(|verified| {
        let mut f = verified.function().clone();
        for block in f.blocks_mut() {
            *block = anvl_ssa::Block::new(
                block.id(),
                block.parameters().iter().cloned(),
                block.instructions().iter().filter_map(&mut rewrite),
                block.terminator().clone(),
            );
        }
        f
    });
    anvl_ssa::link_foreign_program(
        p.entry().clone(),
        p.target_pointer_width(),
        p.runtime_nominals().cloned(),
        functions,
        p.nominal_context().unwrap(),
        anvl_ssa::SsaLimits::new(100, 100, 100, 100, 100, 100, 100, 10000, 100, 10).unwrap(),
        &mut AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 256).unwrap()),
    )
    .unwrap()
}

#[test]
fn alternate_ssa_inout_requires_the_current_value_on_every_path() {
    let source = "module main; fn main(inout x:u8, left:bool)->u8 {
        x=2_u8; if left { x=9_u8; } else { x=8_u8; }; 3_u8 }";
    let byte = |value| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    };
    // Keep all commits, omit each branch separately, then drop all.
    for omit in [&[][..], &[1], &[2], &[0, 1, 2]] {
        let mut count = 0;
        let p = alternate(source, |i| {
            if matches!(i.operation(), anvl_ssa::Operation::CommitEntryInout { .. }) {
                count += 1;
                if omit.contains(&(count - 1)) {
                    return None;
                }
            }
            Some(i.clone())
        });
        assert_eq!(count, 3);
        let lowered = shared::lower_and_verify(
            &p,
            Target::WindowsX64V2,
            Limits::default(),
            NonZeroUsize::MIN,
        );
        for (left, expected) in [(true, 9), (false, 8)] {
            let args = [byte(1), RuntimeValue::Bool(left)];
            let input = MachineInput::new(args.clone(), [], [], MachineLimits::generous()).unwrap();
            let result = SsaInterpreter::new(&p, input).run();
            assert_eq!(result.outcome(), Some(&Outcome::Return(byte(3))));
            assert_eq!(result.inout_outputs(), [byte(expected)]);
            if omit.is_empty() {
                let native =
                    shared::interpret(lowered.as_ref().unwrap(), &args, ExecutionLimits::default())
                        .unwrap();
                assert_eq!(native.inout_outputs(), [byte(expected)]);
            }
        }
        if !omit.is_empty() {
            assert_eq!(
                lowered.err(),
                Some(shared::Error::Unsupported("uncommitted inout exit"))
            );
        }
    }
}

#[test]
fn alternate_ssa_static_panic_text_cannot_be_silently_erased() {
    let p = alternate(
        r#"module main; fn main()->u8 !{panic} {panic("old")}"#,
        |i| {
            if matches!(i.operation(), anvl_ssa::Operation::MakePanic { .. }) {
                return Some(anvl_ssa::Instruction::new(
                    i.results().iter().cloned(),
                    anvl_ssa::Operation::MakePanic {
                        payload: Some(PanicPayload::Explicit("held out".into())),
                        message: None,
                    },
                    i.semantic_subject().cloned(),
                    i.report_provenance(),
                ));
            }
            Some(i.clone())
        },
    );
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let result = SsaInterpreter::new(&p, input).run();
    assert!(matches!(result.outcome(), Some(Outcome::Panic(info))
        if info.payload() == &PanicPayload::Explicit("held out".into())));
    assert_eq!(
        shared::lower_and_verify(&p, Target::LinuxX64V2, Limits::default(), NonZeroUsize::MIN)
            .err(),
        Some(shared::Error::Unsupported("static explicit panic text"))
    );
}

#[test]
fn alternate_ssa_consumed_inout_needs_a_commit_only_on_returning_paths() {
    // The match consumes x. Its impossible fallback names a dummy x,
    // whereas the real arms both reach the assignment.
    let source = r#"module main;
        enum Item { Empty, Named(text), }
        fn flip(inout x:Item) {
            x = match take x { Item::Empty => Item::Named("new"), Item::Named(_) => Item::Empty, };
        }
        fn main()->bool {
            var x = Item::Empty;
            flip(inout x);
            match take x { Item::Named(name) => name == "new", Item::Empty => false, }
        }"#;
    assert_eq!(
        compare(source, &[]).outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
    let missing = alternate(source, |i| {
        (!matches!(i.operation(), anvl_ssa::Operation::CommitEntryInout { .. })).then(|| i.clone())
    });
    assert_eq!(
        shared::lower_and_verify(
            &missing,
            Target::WindowsX64V2,
            Limits::default(),
            NonZeroUsize::MIN
        )
        .err(),
        Some(shared::Error::Unsupported("uncommitted inout exit"))
    );
}
