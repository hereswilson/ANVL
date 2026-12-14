use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: RuntimeValue) {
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
        .unwrap()
        .with_sufficient_resources();
        let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        assert_eq!(
            direct,
            SsaInterpreter::new_with_admitted_input(&compiled.program, input)
                .unwrap()
                .run()
        );
        assert!(direct.complete());
        assert_eq!(direct.outcome(), Some(&Outcome::Return(expected.clone())));
    }
}

#[test]
fn literal_records_and_shorthand_fields_execute() {
    for initializer in [
        "Pair { second: 7_u32, first: 5_u32 }",
        "Pair { second, first }",
    ] {
        check(
            &format!(
                "module main; struct Pair {{ first: u32, second: u32, }} fn main() -> u32 !{{panic}} {{ let first = 5_u32; let second = 7_u32; let pair = {initializer}; pair.first + pair.second }}"
            ),
            RuntimeValue::Unsigned {
                width: anvl_runtime::IntegerWidth::W32,
                value: 12,
            },
        );
    }
}

#[test]
fn text_locals_move_explicitly_and_can_be_compared_without_consuming() {
    check(
        r#"module main; fn main() -> text !{} { let value = "héllo"; take value }"#,
        RuntimeValue::Text("héllo".into()),
    );
    check(
        r#"module main; fn main() -> bool !{} { let value = "héllo"; value == "héllo" }"#,
        RuntimeValue::Bool(true),
    );
}

#[test]
fn take_text_parameters_move_returns_and_drop_unselected_values() {
    for source in [
        r#"module main; fn identity(take value:text)->text !{} { take value } fn main()->text !{} { let first=identity("héllo"); identity(take first) }"#,
        r#"module main; fn choose(take left:text,take right:text,flag:bool)->text !{} { if flag { take left } else { take right } } fn main()->text !{} { choose("discard","héllo",false) }"#,
        r#"module main; fn identity(take value:text)->text !{} { return take value; } fn main()->text !{} { identity("héllo") }"#,
        r#"module main; fn choose(take value:text,flag:bool)->text !{} { if flag { take value } else { "other" } } fn main()->text !{} { choose("héllo",if true { true } else { false }) }"#,
    ] {
        check(source, RuntimeValue::Text("héllo".into()));
    }
}

#[test]
fn take_text_calls_reject_implicit_moves_and_double_moves() {
    for (body, code) in [
        ("identity(value)", "O4002"),
        (
            "let first=identity(take value); identity(take value)",
            "O4001",
        ),
    ] {
        let source = format!(
            "module main; fn identity(take value:text)->text !{{}} {{ take value }} fn main()->text !{{}} {{ let value=\"x\"; {body} }}"
        );
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains(code), "{source}: {error}");
    }
}

#[test]
fn concat_reads_both_operands_and_returns_owned_utf8() {
    check(
        r#"module main; fn main()->text !{alloc} { let left="hé"; let right="🦀"; let joined=text::concat(left,right); if left=="hé" && right=="🦀" { take joined } else { "wrong" } }"#,
        RuntimeValue::Text("hé🦀".into()),
    );
    for body in [
        r#"let left="hé"; text::concat(left,if true { "🦀" } else { "wrong" })"#,
        r#"text::concat("hé",if true { "🦀" } else { "wrong" })"#,
    ] {
        check(
            &format!("module main; fn main()->text !{{alloc}} {{ {body} }}"),
            RuntimeValue::Text("hé🦀".into()),
        );
    }
}

#[test]
fn boxes_move_through_parameters_and_unbox_once() {
    for source in [
        "module main; fn main()->u32 !{alloc} { let value=box(5_u32); unbox(take value) }",
        "module main; fn identity(take value:Box<u32>)->Box<u32> !{} { take value } fn main()->u32 !{alloc} { unbox(identity(box(5_u32))) }",
        "module main; enum Pair { Values(Box<u32>,bool), } fn main()->u32 !{alloc} { match Pair::Values(box(5_u32),if true { true } else { false }) { Pair::Values(value,_)=>unbox(take value), } }",
    ] {
        check(
            source,
            RuntimeValue::Unsigned {
                width: anvl_runtime::IntegerWidth::W32,
                value: 5,
            },
        );
    }
}

#[test]
fn sufficient_resources_is_opt_in_and_explicit_allocation_failure_wins() {
    use anvl_runtime::{
        AllocationOperation, AllocationResponse, AllocationTranscriptEntry, InvalidInput,
        ResourceAbort,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(
            b"module main; fn main()->u32 !{alloc} { unbox(box(5_u32)) }",
            target,
            &mut budget,
        )
        .unwrap();
        for (sufficient, failure) in [(false, false), (true, false), (true, true)] {
            let entries = failure.then(|| {
                AllocationTranscriptEntry::new(
                    0,
                    AllocationOperation::Box,
                    1,
                    AllocationResponse::Failure,
                )
            });
            let mut input = MachineInput::from_typed(
                vec![],
                entries,
                [],
                MachineLimits::generous(),
                compiled.program.nominal_context().unwrap(),
                compiled.program.entry(),
                target,
                &mut budget,
            )
            .unwrap();
            if sufficient {
                input = input.with_sufficient_resources();
            }
            let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
                .unwrap()
                .run()
                .semantic_observation();
            let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
                .unwrap()
                .run();
            assert_eq!(direct, ssa);
            if failure {
                assert_eq!(
                    direct.outcome(),
                    Some(&Outcome::ResourceAbort(ResourceAbort::OutOfMemory))
                );
            } else if sufficient {
                assert_eq!(
                    direct.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Unsigned {
                        width: anvl_runtime::IntegerWidth::W32,
                        value: 5
                    }))
                );
            } else {
                assert_eq!(
                    direct.invalid(),
                    Some(&InvalidInput::MissingAllocatorResponse)
                );
            }
        }
    }
}

#[test]
fn affine_enum_match_moves_disjoint_fields_and_drops_unused_fields() {
    for source in [
        r#"module main; enum Pair { Empty, Values(text,text), } fn choose(take value:Pair)->text !{} { match take value { Pair::Empty=>"empty", Pair::Values(left,right)=> { if true { take right } else { take left } }, } } fn main()->text !{} { choose(Pair::Values("discard","héllo")) }"#,
        r#"module main; enum Pair { Values(text,text), } fn main()->text !{} { let value=Pair::Values("héllo","discard"); match take value { Pair::Values(left,_)=>take left, } }"#,
        r#"module main; fn main()->text !{} { var value="discard"; value="héllo"; take value }"#,
        r#"module main; fn main()->text !{} { var value="héllo"; value=take value; take value }"#,
    ] {
        check(source, RuntimeValue::Text("héllo".into()));
    }
}

#[test]
fn affine_tuple_returns_and_copy_take_parameters_execute() {
    check(
        r#"module main; fn main()->(u8,text) !{} { (1_u8,"affine") }"#,
        RuntimeValue::Tuple(Box::new([
            RuntimeValue::Unsigned {
                width: anvl_runtime::IntegerWidth::W8,
                value: 1,
            },
            RuntimeValue::Text("affine".into()),
        ])),
    );
    check(
        "module main; fn identity(take value:u32)->u32 !{} { take value } fn main()->u32 !{} { let value=5_u32; identity(take value) }",
        RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W32,
            value: 5,
        },
    );
}

#[test]
fn affine_records_move_through_parameters_and_returns() {
    check(
        r#"module main; struct Label { value:text, flag:bool, } fn identity(take value:Label)->Label !{} { take value } fn main()->bool !{} { let label=Label { value:"héllo", flag:if true { true } else { false } }; let result=identity(take label); result.flag && text::byte_len(result.value)==6_usize }"#,
        RuntimeValue::Bool(true),
    );
}

#[test]
fn records_construct_in_source_order_and_project_by_declared_field() {
    check(
        "module main; struct Pair { first: u32, second: u32, } fn next(inout count: u32) -> u32 !{panic} { count = count + 1_u32; count } fn main() -> u32 !{panic} { var count = 0_u32; let pair = Pair { second: next(inout count), first: next(inout count), }; pair.first * 10_u32 + pair.second }",
        RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W32,
            value: 21,
        },
    );
}

#[test]
fn wide_record_fields_use_normalized_names_and_declared_ordinals() {
    let fields: String = (1..=64).map(|i| format!("f{i}: u32, ")).collect();
    let initializers: String = (2..=64).rev().map(|i| format!("f{i}: {i}_u32, ")).collect();
    let source = |last: &str| {
        format!(
            "module main;
             struct Wide<T> {{ {fields} café: T, }}
             fn main() -> u32 !{{panic}} {{
                 var x: Wide<u32> = Wide {{ cafe\u{301}: 65_u32, {initializers} {last}: 1_u32 }};
                 x.café = x.café + x.f1;
                 x.cafe\u{301} * 100_u32 + x.f64
             }}"
        )
    };
    check(
        &source("f1"),
        RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W32,
            value: 6664,
        },
    );
    for last in ["unknown", "café"] {
        let error = compile_source(source(last).as_bytes(), TargetPointerWidth::W64)
            .err()
            .expect("invalid field must be rejected");
        assert!(error.contains("T3001"), "{last}: {error}");
    }
}

#[test]
fn malformed_record_initializers_are_rejected_by_the_checker() {
    for initializer in [
        "Pair { first: 1_u32 }",
        "Pair { first: 1_u32, first: 2_u32 }",
        "Pair { first: 1_u32, unknown: 2_u32 }",
        "Pair { first: true, second: 2_u32 }",
    ] {
        let source = format!(
            "module main; struct Pair {{ first: u32, second: u32, }} fn main() -> u32 !{{}} {{ let pair = {initializer}; pair.first }}"
        );
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.starts_with("program rejected:"), "{error}");
    }
}

#[test]
fn text_literals_keep_decoded_utf8_and_escapes() {
    check(
        r#"module main; fn main() -> text !{} { "héllo\n\"\\" }"#,
        RuntimeValue::Text("héllo\n\"\\".into()),
    );
}

#[test]
fn record_failure_stops_later_fields_and_preserves_prior_side_effects() {
    let source = "module main; struct Pair { first: u32, second: u32, } fn fail(inout count: u32) -> u32 !{panic} { count = 7_u32; 1_u32 / 0_u32 } fn next(inout count: u32) -> u32 !{} { count = 9_u32; count } fn main(inout count: u32) -> u32 !{panic} { let pair = Pair { second: fail(inout count), first: next(inout count), }; pair.first }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget).unwrap();
        let value = |value| RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W32,
            value,
        };
        let context = compiled.program.nominal_context().unwrap();
        let argument = anvl_runtime::ValidatedValue::from_untyped(
            value(0),
            anvl_type::CanonicalType::Primitive(anvl_type::PrimitiveType::U32),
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
        let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        assert_eq!(
            direct,
            SsaInterpreter::new_with_admitted_input(&compiled.program, input)
                .unwrap()
                .run()
        );
        assert!(direct.complete());
        assert!(matches!(direct.outcome(), Some(Outcome::Panic(_))));
        assert_eq!(direct.inout_outputs(), &[value(7)]);
    }
}

#[test]
fn text_moves_are_explicit_and_affine_arrays_stay_closed() {
    for body in [
        r#"let value = "x"; value"#,
        r#"let value = "x"; let first = take value; take value"#,
    ] {
        let source = format!("module main; fn main() -> text !{{}} {{ {body} }}");
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(
            error.starts_with("program rejected:") && error.contains("O400"),
            "{error}"
        );
    }
    let error = compile_source(
        br#"module main; fn main() -> bool !{} { let values = ["x"]; true }"#,
        TargetPointerWidth::W64,
    )
    .err()
    .unwrap();
    assert!(error.contains("Unsupported"), "{error}");
    let compiled = compile_source(
        br#"module main; fn main() -> text !{} { let value = "x"; take value }"#,
        TargetPointerWidth::W64,
    )
    .unwrap();
    assert!(compiled.graph.nodes().iter().any(|node| matches!(
        node.operation(),
        anvl_runtime::SemanticOp::Let { affine: true, .. }
    )));
    assert!(compiled.graph.nodes().iter().any(|node| matches!(
        node.operation(),
        anvl_runtime::SemanticOp::Move { .. }
    ) && node.facts().access()
        == anvl_semantic::AccessTransition::Take));
}

#[test]
fn unknown_fields_and_scalar_field_access_are_rejected() {
    for body in [
        "let pair = Pair { first: 1_u32, second: 2_u32 }; pair.missing",
        "let value = 1_u32; value.missing",
    ] {
        let source = format!(
            "module main; struct Pair {{ first: u32, second: u32, }} fn main() -> u32 !{{}} {{ {body} }}"
        );
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(
            error.starts_with("program rejected:") && error.contains("T3001"),
            "{error}"
        );
    }
}

#[test]
fn shorthand_does_not_silently_copy_affine_fields() {
    let source = br#"module main; struct Label { value: text, } fn main() -> bool !{} { let value = "x"; let label = Label { value }; true }"#;
    let error = compile_source(source, TargetPointerWidth::W64)
        .err()
        .unwrap();
    assert!(
        error.starts_with("program rejected:") && error.contains("O400"),
        "{error}"
    );
}

#[test]
fn public_record_fields_execute_with_checked_interface_metadata() {
    check(
        "module main; pub struct Pair { value:u32, } fn main()->u32 !{} { let value=Pair { value:7_u32, }; value.value }",
        RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W32,
            value: 7,
        },
    );
}

#[test]
fn affine_text_moves_on_exclusive_branches() {
    for condition in ["true", "false"] {
        check(
            &format!(
                r#"module main; fn main() -> text !{{}} {{ let value = "branch"; if {condition} {{ take value }} else {{ take value }} }}"#
            ),
            RuntimeValue::Text("branch".into()),
        );
    }
}

#[test]
fn conditional_and_loop_moves_cannot_reuse_affine_text() {
    for body in [
        r#"let value = "x"; if true { let consumed = take value; }; take value"#,
        r#"let value = "x"; var count = 0_u32; while count < 2_u32 { let consumed = take value; count = count + 1_u32; }; "done""#,
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let source = format!("module main; fn main() -> text !{{panic}} {{ {body} }}");
            let error = compile_source(source.as_bytes(), target)
                .err()
                .expect("affine reuse must be rejected");
            assert!(
                error.starts_with("program rejected:") && error.contains("O400"),
                "{error}"
            );
        }
    }
}

#[test]
fn record_and_text_loop_locals_are_reinitialized_each_iteration() {
    check(
        r#"module main; struct Pair { first: u32, second: u32, } fn main() -> u32 !{panic} { var count = 0_u32; var sum = 0_u32; while count < 3_u32 { let word = "loop"; let pair = Pair { first: count, second: 2_u32 }; if word == "loop" { sum = sum + pair.first + pair.second; }; count = count + 1_u32; }; sum }"#,
        RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W32,
            value: 9,
        },
    );
}

#[test]
fn inner_text_local_does_not_consume_outer_text() {
    check(
        r#"module main; fn main() -> text !{} { let value = "outer"; if true { let inner = "inner"; let consumed = take inner; }; take value }"#,
        RuntimeValue::Text("outer".into()),
    );
}
