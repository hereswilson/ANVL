use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn byte(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    }
}

fn check(
    source: &str,
    expected: impl Fn(TargetPointerWidth, &anvl_elaborate::Compilation) -> RuntimeValue,
) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget)
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
        let answer = expected(target, &compiled);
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
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(answer)),
            "{source}"
        );
    }
}

#[test]
fn aliases_and_forward_constant_dependencies_execute_the_checked_value() {
    check(
        "module main; type Count=u8; const BASE:Count=LATER+1_u8; const LATER:Count=4_u8; const LIMIT:Count=BASE*2_u8; fn main()->Count !{} { LIMIT }",
        |_, _| byte(10),
    );
    check(
        "module main; const YES:bool=true || (1_u8/0_u8==0_u8); const NO:bool=false && (1_u8/0_u8==0_u8); fn main()->bool !{} { YES && !NO }",
        |_, _| RuntimeValue::Bool(true),
    );
    check(
        "module main; struct Item { value:u8, } const value:u8=7_u8; fn main()->u8 !{} { let item=Item { value, }; item.value }",
        |_, _| byte(7),
    );
    check(
        "module main; const VALUE:Option<(u8,u8)> = Option::Some((3_u8,4_u8)); fn main()->u8 !{panic} { match VALUE { Option::Some((a,b))=>a*10_u8+b, Option::None=>0_u8, } }",
        |_, _| byte(34),
    );
}

#[test]
fn a_type_of_the_program_can_have_the_name_of_a_built_in_one() {
    check(
        "module main; struct Box { side: u8, } const UNIT: Box = Box { side: 4 }; fn main() -> bool !{} { let same = Box { side: 4 }; UNIT == same && UNIT.side == 4 }",
        |_, _| RuntimeValue::Bool(true),
    );
    for source in [
        "module main; fn main() -> bool !{alloc} { box(1_u8) == box(1_u8) }",
        "module main; const C: Option<Box<u8>> = Option::None; fn main() -> u8 !{} { 1 }",
    ] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let target = TargetPointerWidth::W64;
        let refused = compile_source_with_admission(source.as_bytes(), target, &mut budget);
        assert!(refused.is_err(), "{source}");
    }
}

#[test]
fn aggregate_constants_preserve_field_order_and_nested_payloads() {
    check(
        "module main; struct Pair { left:u8, right:u8, } enum Choice { None, Some(u8), Pair(u8,u8), Named { value:u8, }, } const DATA:(Pair,[u8;2],Choice)=(Pair { right:5_u8, left:4_u8, },[2_u8,3_u8],Choice::Pair(6_u8,7_u8)); fn main()->u8 !{panic} { match DATA { (point,values,Choice::Pair(a,b))=>point.left+point.right+values[0_usize]+values[1_usize]+a+b, _=>0_u8, } }",
        |_, _| byte(27),
    );
    for (initializer, ordinal, payload) in [
        ("Choice::None", 0, None),
        ("Choice::Some(7_u8)", 1, Some(byte(7))),
        (
            "Choice::Pair(6_u8,7_u8)",
            2,
            Some(RuntimeValue::Tuple(vec![byte(6), byte(7)].into())),
        ),
        (
            "Choice::Named { value:9_u8, }",
            3,
            Some(RuntimeValue::Tuple(vec![byte(9)].into())),
        ),
    ] {
        check(
            &format!(
                "module main; enum Choice {{ None, Some(u8), Pair(u8,u8), Named {{ value:u8, }}, }} const VALUE:Choice={initializer}; fn main()->Choice !{{}} {{ VALUE }}"
            ),
            |_, compiled| RuntimeValue::Variant {
                // Only the opaque nominal identity comes from compilation;
                // ordinals and payload values are fixed by the declaration above.
                definition: compiled
                    .display_names
                    .iter()
                    .find(|(_, display)| display.name.as_ref() == "Choice")
                    .unwrap()
                    .0
                    .clone(),
                variant_ordinal: ordinal,
                payload: payload.clone().map(Box::new),
            },
        );
    }
}

#[test]
fn constants_include_empty_products_scalar_boundaries_and_target_width() {
    check(
        "module main; const MINIMUM:i8=i8::MIN; const MAXIMUM:u8=255_u8; const ROCKET:char='🚀'; const MAX_INDEX:usize=usize::MAX; const EMPTY:[u8;0]=[0_u8;0]; const SINGLE:(u8,)=(7_u8,); const NOTHING:unit=(); fn main()->(i8,u8,char,usize,[u8;0],(u8,),unit) !{} { (MINIMUM,MAXIMUM,ROCKET,MAX_INDEX,EMPTY,SINGLE,NOTHING) }",
        |target, _| {
            RuntimeValue::Tuple(
                vec![
                    RuntimeValue::Signed {
                        width: IntegerWidth::W8,
                        value: -128,
                    },
                    byte(255),
                    RuntimeValue::Character('🚀'),
                    RuntimeValue::Unsigned {
                        width: if target == TargetPointerWidth::W32 {
                            IntegerWidth::Pointer32
                        } else {
                            IntegerWidth::Pointer64
                        },
                        value: if target == TargetPointerWidth::W32 {
                            u128::from(u32::MAX)
                        } else {
                            u128::from(u64::MAX)
                        },
                    },
                    RuntimeValue::Array(Box::new([])),
                    RuntimeValue::Tuple(vec![byte(7)].into()),
                    RuntimeValue::Unit,
                ]
                .into(),
            )
        },
    );
    check(
        "module main; const VALUE:f32=1.5_f32*2.0_f32; fn main()->f32 !{} { VALUE }",
        |_, _| RuntimeValue::Float32(0x4040_0000),
    );
    check(
        "module main; const MINIMUM:i128=i128::MIN; const MAXIMUM:u128=u128::MAX; fn main()->(i128,u128) !{} { (MINIMUM,MAXIMUM) }",
        |_, _| {
            RuntimeValue::Tuple(
                vec![
                    RuntimeValue::Signed {
                        width: IntegerWidth::W128,
                        value: i128::MIN,
                    },
                    RuntimeValue::Unsigned {
                        width: IntegerWidth::W128,
                        value: u128::MAX,
                    },
                ]
                .into(),
            )
        },
    );
}

#[test]
fn constant_failures_keep_their_specific_checker_reasons() {
    for (declarations, code) in [
        ("const BAD:u8=255_u8+1_u8;", "K6103"),
        ("const BAD:i8=i8::MIN/-1_i8;", "K6103"),
        ("const BAD:u8=BAD;", "K6102"),
        ("const BAD:text=\"owned\";", "K6101"),
        ("const BAD:u8=make(); fn make()->u8 !{} { 7_u8 }", "K6101"),
    ] {
        let source = format!("module main; {declarations} fn main()->u8 !{{}} {{ 0_u8 }}");
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let error = compile_source(source.as_bytes(), target).err().unwrap();
            assert!(error.contains(code), "{source}: {error}");
        }
    }
    for (ty, initializer) in [("Option<text>", "Option::None"), ("Box<u8>", "box(7_u8)")] {
        let source =
            format!("module main; const BAD:{ty} = {initializer}; fn main()->u8 !{{}} {{ 0_u8 }}");
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(
            error.contains("K6101") && error.contains("non_copy_constant_storage"),
            "{error}"
        );
    }
}

#[test]
fn public_constant_interfaces_include_the_evaluated_value() {
    let compile = |initializer: &str| {
        compile_source(
            format!(
                "module main; pub const ANSWER:u8={initializer}; fn main()->u8 !{{}} {{ ANSWER }}"
            )
            .as_bytes(),
            TargetPointerWidth::W64,
        )
        .unwrap()
    };
    check(
        "module main; pub const ANSWER:u8=3_u8; fn main()->u8 !{} { ANSWER }",
        |_, _| byte(3),
    );
    let three = compile("3_u8");
    let equivalent = compile("1_u8+2_u8");
    let four = compile("4_u8");
    assert_eq!(
        three.interface.fingerprint(),
        equivalent.interface.fingerprint()
    );
    assert_ne!(three.interface.fingerprint(), four.interface.fingerprint());
    let record = |initializer: &str| {
        compile_source(
        format!("module main; struct Pair {{ left:u8,right:u8, }} pub const ANSWER:Pair={initializer}; fn main()->u8 !{{}} {{ 0_u8 }}").as_bytes(), TargetPointerWidth::W64,
    ).unwrap()
    };
    let left_first = record("Pair {left:3_u8,right:4_u8,}");
    let right_first = record("Pair {right:4_u8,left:3_u8,}");
    let swapped = record("Pair {left:4_u8,right:3_u8,}");
    assert_eq!(
        left_first.interface.fingerprint(),
        right_first.interface.fingerprint()
    );
    assert_ne!(
        left_first.interface.fingerprint(),
        swapped.interface.fingerprint()
    );
}

#[test]
fn materialized_constants_obey_the_existing_lowering_node_limit() {
    let limits = anvl_elaborate::CompilationLimits {
        elaboration: anvl_elaborate::ElaborationLimits::new(8, 16, 128),
        ..Default::default()
    };
    let error = anvl_elaborate::compile_source_with_compilation_limits(
        b"module main; const VALUES:[u8;32]=[0_u8,1_u8,2_u8,3_u8,4_u8,5_u8,6_u8,7_u8,8_u8,9_u8,10_u8,11_u8,12_u8,13_u8,14_u8,15_u8,16_u8,17_u8,18_u8,19_u8,20_u8,21_u8,22_u8,23_u8,24_u8,25_u8,26_u8,27_u8,28_u8,29_u8,30_u8,31_u8]; fn main()->[u8;32] !{} { VALUES }",
        TargetPointerWidth::W64,
        limits,
    )
    .err()
    .unwrap();
    assert!(error.contains("LimitExceeded(\"nodes\")"), "{error}");
}

#[test]
fn repeated_constants_lower_one_seed_per_dimension() {
    let source = b"module main; const GRID:[[u8;40];40]=[[3_u8;40];40]; fn main()->[[u8;40];40] !{} { GRID }";
    let limits = anvl_elaborate::CompilationLimits {
        elaboration: anvl_elaborate::ElaborationLimits::new(8, 64, 128),
        ..Default::default()
    };
    let compiled = anvl_elaborate::compile_source_with_compilation_limits(
        source,
        TargetPointerWidth::W64,
        limits,
    )
    .expect("a repeat lowers its seed once, rather than 1,600 elements");
    let repeats = compiled
        .graph
        .nodes()
        .iter()
        .filter_map(|node| match node.operation() {
            anvl_runtime::SemanticOp::ArrayRepeat { length, .. } => Some(*length),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(repeats, [40, 40]);
    check(std::str::from_utf8(source).unwrap(), |_, _| {
        RuntimeValue::Array(vec![RuntimeValue::Array(vec![byte(3); 40].into()); 40].into())
    });
}

#[test]
fn repeated_constant_reads_share_storage_without_sharing_mutations() {
    let source = "module main; const VALUES:[u8;32]=[3_u8;32]; fn main()->u8 !{panic} { var total=0_u8; var i=0_u8; while i<10_u8 { var a=VALUES; a[0_usize]=a[0_usize]+1_u8; total=total+a[0_usize]; i=i+1_u8; }; total }";
    check(source, |_, _| byte(40));
    for policy in [
        anvl_runtime::ReferenceCostPolicy::Legacy,
        anvl_runtime::ReferenceCostPolicy::ElementChargeV2,
    ] {
        let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        let reference = Interpreter::new(&compiled.graph, input.clone())
            .with_cost_policy(policy)
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new(&compiled.program, input)
            .with_cost_policy(policy)
            .run();
        assert_eq!(reference, ssa);
        assert_eq!(ssa.outcome(), Some(&Outcome::Return(byte(40))));
        assert_eq!(
            compiled
                .graph
                .nodes()
                .iter()
                .filter(|node| matches!(
                    node.operation(),
                    anvl_runtime::SemanticOp::ArrayRepeat { .. }
                ))
                .count(),
            1
        );
    }
}

#[test]
fn dynamic_repeat_seeds_are_rebuilt_at_each_iteration() {
    let source = "module main; fn main()->u8 !{panic} { var total=0_u8; var i=0_u8; while i<10_u8 { let a=[i;4]; total=total+a[0_usize]; i=i+1_u8; }; total }";
    check(source, |_, _| byte(45));
    let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let ssa = SsaInterpreter::new(&compiled.program, input).run();
    assert_eq!(ssa.outcome(), Some(&Outcome::Return(byte(45))));
}

#[test]
fn aggregate_constant_materialization_stays_outside_loops_and_after_requires() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = b"module main; const VALUES:[u8;1024]=[3_u8;1024]; fn main()->u8 !{panic} { var total=0_u8; var i=0_usize; while i<10_usize { if VALUES[i]==3_u8 { total=total+1_u8; }; i=i+1_usize; }; total }";
        let compiled = compile_source(source, target).unwrap();
        let input = MachineInput::new(
            [],
            [],
            [],
            MachineLimits::generous().with_value_elements(2_000),
        )
        .unwrap();
        let reference = Interpreter::new(&compiled.graph, input.clone())
            .with_cost_policy(anvl_runtime::ReferenceCostPolicy::ElementChargeV2)
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new(&compiled.program, input)
            .with_cost_policy(anvl_runtime::ReferenceCostPolicy::ElementChargeV2)
            .run();
        assert_eq!(reference, ssa);
        assert_eq!(ssa.outcome(), Some(&Outcome::Return(byte(10))), "{ssa:?}");

        let compiled = compile_source(b"module main; const VALUES:[u8;4096]=[3_u8;4096]; fn main()->u8 !{panic} requires false; { VALUES[0_usize] }", target).unwrap();
        let input = MachineInput::new(
            [],
            [],
            [],
            MachineLimits::generous().with_value_elements(100),
        )
        .unwrap();
        let reference = Interpreter::new(&compiled.graph, input.clone())
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new(&compiled.program, input).run();
        assert_eq!(reference, ssa);
        assert!(
            matches!(ssa.outcome(), Some(Outcome::Panic(info)) if info.payload() == &anvl_runtime::PanicPayload::ContractViolation {
                phase: anvl_runtime::ContractPhase::Requires,
                ordinal: 0,
            }),
            "{ssa:?}"
        );
    }
}
