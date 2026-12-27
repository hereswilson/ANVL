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
    assert!(
        error.contains("only hold values that are copied"),
        "{error}"
    );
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

const OWNED: &str = r#"module main;
fn made(n: u32) -> text !{alloc} { if n == 0_u32 { text::concat("a", "") } else { text::concat("a", "b") } }
fn pick(c: bool) -> Option<text> !{alloc} { if c { Option::Some(made(1_u32)) } else { Option::None } }
fn two(take t: text) -> bool !{} { text::byte_len(t) == 2_usize }
struct Named { name: text, n: u8, }
struct Row { note: Option<text>, }
struct Outer { inner: Named, }
fn named() -> Named !{alloc} { Named { name: made(1_u32), n: 5_u8 } }
fn add(inout t: text, n: u32) !{alloc} { if n == 1_u32 { t = text::concat(t, "c"); }; }
fn never() -> never !{panic} { panic("never") }
fn may(n: u32) -> u32 !{panic} { n + 0_u32 }
fn both(a: text, n: u32, b: text) -> u32 !{panic} { (u32(text::byte_len(a)) * 10_u32 + n) * 10_u32 + u32(text::byte_len(b)) }
"#;

#[test]
fn unused_owned_values_are_dropped_and_read_ones_are_kept() {
    for (body, expected) in [
        (
            "made(1_u32); box(3_u8); (made(1_u32), 3_u8); \"literal\"; 7_u32",
            7,
        ),
        ("let a = made(1_u32); take a; 4_u32", 4),
        // A statement that only reads a local or a field leaves it usable.
        (
            "let a = made(1_u32); a; if two(take a) { 1_u32 } else { 0_u32 }",
            1,
        ),
        (
            "let p = Named { name: made(1_u32), n: 5_u8 }; p.name; if p.name == \"ab\" { u32(p.n) } else { 0_u32 }",
            5,
        ),
        // Neither does reading it at the end of a branch or an arm.
        (
            "let a = made(1_u32); let b = made(0_u32); if true { a } else { b }; if two(take a) && !two(take b) { 1_u32 } else { 0_u32 }",
            1,
        ),
        (
            "let p = Named { name: made(1_u32), n: 5_u8 }; match p { Named { name, n: _ } => name, }; if p.name == \"ab\" { 1_u32 } else { 0_u32 }",
            1,
        ),
        (
            "let o = pick(true); match o { Option::Some(t) => t, Option::None => \"none\", }; match take o { Option::Some(t) => { if two(take t) { 1_u32 } else { 0_u32 } }, Option::None => 2_u32, }",
            1,
        ),
        // Matching a field only borrows it from the record.
        (
            "let r = Row { note: pick(true) }; match r.note { Option::Some(t) => t, Option::None => \"none\", }; match r.note { Option::Some(t) => u32(text::byte_len(t)), Option::None => 0_u32, }",
            2,
        ),
        (
            "var i = 0_u32; loop { i = i + 1_u32; if i > 2_u32 { break; }; made(1_u32) }; i",
            3,
        ),
        // Earlier operands are untouched by a statement inside a later one.
        (
            "let joined = text::concat(made(1_u32), { made(1_u32); made(0_u32) }); if joined == \"aba\" { 1_u32 } else { 0_u32 }",
            1,
        ),
        // Only one of the two paths still owns `a` before the statement ends.
        (
            "let a = made(1_u32); if false { take a } else { made(0_u32) }; 3_u32",
            3,
        ),
        (
            "match pick(true) { Option::Some(t) => take t, Option::None => made(0_u32), }; 6_u32",
            6,
        ),
        (
            "var i = 0_u32; loop { made(0_u32); i = i + 1_u32; if i == 4_u32 { made(1_u32); break; }; made(1_u32); }; i",
            4,
        ),
        ("loop { break made(1_u32); }; 2_u32", 2),
    ] {
        check(
            &format!("{OWNED} fn main() -> u32 !{{alloc, panic}} {{ {body} }}"),
            RuntimeValue::Unsigned {
                width: anvl_runtime::IntegerWidth::W32,
                value: expected,
            },
        );
    }
    let reused =
        format!("{OWNED} fn main() -> text !{{alloc}} {{ let a = made(1_u32); take a; take a }}");
    let error = compile_source(reused.as_bytes(), TargetPointerWidth::W64)
        .err()
        .unwrap();
    assert!(error.contains("O4001"), "{error}");
}

fn check_number(body: &str, expected: u128) {
    check(
        &format!("{OWNED} fn main() -> u32 !{{alloc, panic}} {{ {body} }}"),
        RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W32,
            value: expected,
        },
    );
}

#[test]
fn owned_operands_survive_later_operands_that_branch_or_leave() {
    // `may(n)` returns n, but its addition gives every call a panic path.
    for (body, expected) in [
        (
            "let a = made(1_u32); if a == made(may(1_u32)) { 1_u32 } else { 0_u32 }",
            1,
        ),
        (
            "let a = made(1_u32); if a == (if a == \"ab\" { \"x\" } else { \"ab\" }) { 1_u32 } else { 2_u32 }",
            2,
        ),
        (
            "var a = made(1_u32); add(inout a, may(1_u32)); u32(text::byte_len(a))",
            3,
        ),
        (
            "var a = made(1_u32); add(inout a, if a == \"\" { 0_u32 } else { 1_u32 }); u32(text::byte_len(a))",
            3,
        ),
        // A field of a field, and a number from a record that has no name.
        (
            "let o = Outer { inner: Named { name: made(1_u32), n: 5_u8 } }; u32(o.inner.n) + u32(text::byte_len(o.inner.name))",
            7,
        ),
        ("u32(named().n)", 5),
        // Nothing after an operand that returns, or a call that never does.
        ("7_u32 + { return 4_u32; }", 4),
        (
            "let a = made(1_u32); if a == { return 6_u32; } { 1_u32 } else { 2_u32 }",
            6,
        ),
        ("if two(made(1_u32)) { 3_u32 } else { never() }", 3),
        (
            "match pick(true) { Option::Some(t) => u32(text::byte_len(t)), Option::None => never(), }",
            2,
        ),
    ] {
        check_number(body, expected);
    }
    // Native code reads a field in place, so its record must outlive the read.
    for unsafe_read in [
        "if p.name == { take p; made(1_u32) } { 1_u32 } else { 0_u32 }",
        "if p.name == { p = Named { name: made(0_u32), n: 1_u8 }; made(1_u32) } { 1_u32 } else { 0_u32 }",
        "if a == { a = made(0_u32); made(1_u32) } { 1_u32 } else { 0_u32 }",
    ] {
        let source = format!(
            "{OWNED} fn main() -> u32 !{{alloc}} {{ var a = made(1_u32); var p = Named {{ name: made(1_u32), n: 5_u8 }}; {unsafe_read} }}"
        );
        assert!(
            compile_source(source.as_bytes(), TargetPointerWidth::W64).is_err(),
            "{unsafe_read}"
        );
    }
}

#[test]
fn a_loop_can_leave_or_repeat_with_different_variables_full() {
    for (body, expected) in [
        (
            "let a = made(1_u32); let b = loop { break take a; }; u32(text::byte_len(b))",
            2,
        ),
        // One way out has used `a` up, the other has not.
        (
            "let a = made(1_u32); var i = 0_u32; loop { i = i + 1_u32; if i == 3_u32 { break; }; if i == 9_u32 { take a; break; }; }; i",
            3,
        ),
        (
            "var a = made(1_u32); var i = 0_u32; while i < 3_u32 && two(take a) { a = made(1_u32); i = i + 1_u32; }; i",
            3,
        ),
        (
            "var a = made(1_u32); var i = 0_u32; while i < 5_u32 { i = i + 1_u32; if i == 2_u32 { take a; break; }; }; i",
            2,
        ),
        // Empty at the start, filled on each pass, and usable after a `break`.
        (
            "var a = made(1_u32); take a; var i = 0_u32; while i < 3_u32 { a = made(i); i = i + 1_u32; }; i",
            3,
        ),
        (
            "var a = made(1_u32); take a; var i = 0_u32; loop { a = made(i); i = i + 1_u32; if i == 2_u32 { break; }; }; i + u32(text::byte_len(a))",
            4,
        ),
        (
            "var a = made(1_u32); take a; var i = 0_u32; loop { i = i + 1_u32; a = made(1_u32); if i < 4_u32 { continue; }; break; }; i + u32(text::byte_len(a))",
            6,
        ),
        // A loop without a value to give, in different forms.
        ("loop { break { return 8_u32; }; }", 8),
        ("loop { break ({ return 8_u32; }); }", 8),
        ("let a: u32 = loop { break { return 8_u32; }; }; a", 8),
        (
            "let a: u32 = loop { break if true { return 8_u32; } else { return 9_u32; }; }; a",
            8,
        ),
        (
            "let a: u32 = loop { break match 3_u8 { 3_u8 => { return 8_u32; }, _ => { return 9_u32; }, }; }; a",
            8,
        ),
        ("let a: u32 = loop { break loop { return 8_u32; }; }; a", 8),
        // Never called, but it still has to be built.
        (
            "if false { let a: u32 = loop { break never(); }; return a; }; 8",
            8,
        ),
        (
            "if false { let a: u32 = loop { break (never()); }; return a; }; 8",
            8,
        ),
        (
            "if false { let a: u32 = loop { if true { break never(); }; break 3; }; return a; }; 8",
            8,
        ),
        (
            "let a: u32 = loop { if false { break { return 9_u32; }; }; break 8; }; a",
            8,
        ),
        (
            "let a: u32 = loop { break if false { return 9_u32; } else { 8 }; }; a",
            8,
        ),
    ] {
        check_number(body, expected);
    }
}

#[test]
fn nothing_follows_a_loop_without_an_end() {
    // `b` never gets a value, so the outer loop does not end either.
    let endless = "loop { let b: u32 = loop { continue; break 1_u32; }; break b; }";
    for (body, expected) in [
        ("if may(1_u32) == 1_u32 { return 8_u32; }; ENDLESS", 8),
        (
            "let t = made(1_u32); if may(1_u32) == 1_u32 { return 8_u32; }; let a: u32 = ENDLESS; a + u32(text::byte_len(t))",
            8,
        ),
        (
            "if may(1_u32) == 1_u32 { return 8_u32; }; if loop { let b: u32 = loop { continue; break 1_u32; }; break b == 1_u32; } { 1_u32 } else { 2_u32 }",
            8,
        ),
        // Two of them, each on a way that is not taken.
        (
            "let a = if may(1_u32) == 1_u32 { 3_u32 } else { ENDLESS }; let c = if may(1_u32) == 2_u32 { ENDLESS } else { 5_u32 }; a + c",
            8,
        ),
        (
            "var i = 0_u32; while i < 8_u32 { i = i + 1_u32; if i > 9_u32 { ENDLESS; }; }; i",
            8,
        ),
    ] {
        check_number(&body.replace("ENDLESS", endless), expected);
    }
    // `f` has a normal way out and `g` has none. Both promise something about it.
    let promised = "module main;
        fn f(n: u32) -> u32 !{panic} ensures result < 9_u32; { if n == 1_u32 { return 8_u32; }; ENDLESS }
        fn g(n: u32) -> u32 !{panic} ensures result < 9_u32; { ENDLESS }
        fn main() -> u32 !{panic} { if f(1_u32) == 8_u32 { 8_u32 } else { g(1_u32) } }";
    check(
        &promised.replace("ENDLESS", endless),
        RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W32,
            value: 8,
        },
    );
}

#[test]
fn a_skipped_short_circuit_operand_drops_what_it_would_have_taken() {
    // `a` has two bytes and `b` has one.
    for (expression, expected) in [
        ("true && two(take a)", true),
        ("false && two(take a)", false),
        ("true || two(take b)", true),
        ("false || two(take b)", false),
        ("two(take a) && two(take b)", false),
        ("two(take b) && two(take a)", false),
        ("(false && two(take a)) || !two(take b)", true),
        ("true && (two(take b) || two(take a) && false)", false),
    ] {
        check(
            &format!(
                "{OWNED} fn main() -> bool !{{alloc}} {{
                    let a = made(1_u32); let b = made(0_u32); let live = made(1_u32);
                    let result = {expression};
                    if two(take live) {{ result }} else {{ !{expected} }}
                }}"
            ),
            RuntimeValue::Bool(expected),
        );
    }
    // The right operand can leave the function or the loop with its value.
    for (body, expected) in [
        (
            "let a = made(1_u32); let ok = left && { return two(take a); }; !ok",
            [true, true],
        ),
        (
            "var i = 0_u32; loop { let a = made(i); i = i + 1_u32; if (left || i > 2_u32) && two(take a) { break; }; }; i == 2_u32",
            [true, false],
        ),
        (
            "var i = 0_u32; while { let a = made(1_u32); i < 3_u32 && two(take a) } { i = i + 1_u32; }; (i == 3_u32) == left",
            [true, false],
        ),
        (
            "var a = made(1_u32); let ok = left && { let used = two(take a); a = made(0_u32); used }; ok && !two(take a)",
            [true, false],
        ),
    ] {
        for (left, expected) in [true, false].into_iter().zip(expected) {
            check(
                &format!(
                    "{OWNED} fn run(left: bool) -> bool !{{alloc, panic}} {{ {body} }}
                     fn main() -> bool !{{alloc, panic}} {{ run({left}) }}"
                ),
                RuntimeValue::Bool(expected),
            );
        }
    }
    // Skipped or not, the value cannot be used afterwards.
    let reused = format!(
        "{OWNED} fn main() -> bool !{{alloc}} {{ let a = made(1_u32); let ok = false && two(take a); two(take a) }}"
    );
    let error = compile_source(reused.as_bytes(), TargetPointerWidth::W64)
        .err()
        .unwrap();
    assert!(error.contains("O4001"), "{error}");
}

#[test]
fn an_owned_field_of_an_unnamed_value_can_be_read() {
    // `may(n)` returns n, but its addition gives every call a panic path, so the
    // unnamed record must also be dropped there.
    for (body, expected) in [
        ("u32(text::byte_len(named().name))", 2),
        (
            "u32(text::byte_len(Outer { inner: named() }.inner.name))",
            2,
        ),
        ("if named().name == \"ab\" { 1_u32 } else { 2_u32 }", 1),
        (
            "u32(text::byte_len(text::concat(named().name, named().name)))",
            4,
        ),
        (
            "both(named().name, may(5_u32), Outer { inner: named() }.inner.name)",
            252,
        ),
        ("both(named().name, loop { break may(3_u32); }, \"c\")", 231),
        ("both(named().name, { return may(8_u32); }, \"c\")", 8),
        (
            "both(named().name, if may(1_u32) == 2_u32 { return 9_u32; } else { 4_u32 }, \"c\")",
            241,
        ),
        (
            "var n = 0_u32; while u32(text::byte_len(named().name)) + n < 6_u32 { n = n + may(1_u32); }; n",
            4,
        ),
        ("named().name; Outer { inner: named() }.inner; 6_u32", 6),
        (
            "var a = \"c\"; a = text::concat(named().name, a); u32(text::byte_len(a))",
            3,
        ),
        // At the end of a block, the record outlives the variables of the block.
        ("u32(text::byte_len({ let n = 1_u32; named().name }))", 2),
        (
            "both({ let t = made(1_u32); named().name }, may(5_u32), { let c = 1_u32; { let d = c; Outer { inner: named() }.inner.name } })",
            252,
        ),
        (
            "both({ let n = 1_u32; named().name }, { return may(8_u32); }, \"c\")",
            8,
        ),
        (
            "both({ let n = 1_u32; named().name }, loop { break may(3_u32); }, \"c\")",
            231,
        ),
        (
            "if { let t = made(0_u32); named().name } == \"ab\" { 1_u32 } else { 2_u32 }",
            1,
        ),
        ("{ let n = 1_u32; named().name }; 6_u32", 6),
        (
            "var n = 0_u32; while u32(text::byte_len({ let t = made(1_u32); named().name })) + n < 6_u32 { n = n + may(1_u32); }; n",
            4,
        ),
        (
            "u32(text::byte_len({ let n = 1_u32; unbox(box(made(1_u32))) }))",
            2,
        ),
    ] {
        check_number(body, expected);
    }
}

#[test]
fn a_value_can_be_matched_again_after_an_earlier_match_ruled_a_case_out() {
    // In the later `Err` arm both tests hold on paper, so nothing reaches it.
    // Its payload must still have the type of the arm it is in.
    for (first, call, expected) in [
        (
            "match r { Result::Ok(_) => (), Result::Err(e) => { return e; }, }",
            "Result::Ok(3_u8)",
            3,
        ),
        (
            "match r { Result::Ok(_) => (), Result::Err(e) => { return e; }, }",
            "Result::Err(7_u16)",
            7,
        ),
        (
            "match r { Result::Ok(n) => { return u16(n) + 1_u16; }, Result::Err(_) => (), }",
            "Result::Ok(3_u8)",
            4,
        ),
        (
            "match r { Result::Ok(n) => { return u16(n) + 1_u16; }, Result::Err(_) => (), }",
            "Result::Err(7_u16)",
            7,
        ),
        (
            "match r { Result::Ok(_) => (), Result::Err(_) => panic(\"none\"), }",
            "Result::Ok(3_u8)",
            3,
        ),
    ] {
        check(
            &format!(
                "module main; fn f(r: Result<u8, u16>) -> u16 !{{panic}} {{ {first}; \
                 match r {{ Result::Ok(n) => u16(n), Result::Err(e) => e, }} }} \
                 fn main() -> u16 !{{panic}} {{ f({call}) }}"
            ),
            RuntimeValue::Unsigned {
                width: anvl_runtime::IntegerWidth::W16,
                value: expected,
            },
        );
    }
    check_number(
        "let r: Result<text, Option<u32>> = Result::Ok(made(4_u32)); \
         match r { Result::Ok(_) => match r { Result::Err(Option::Some(n)) => n, \
         Result::Err(Option::None) => 90_u32, Result::Ok(t) => u32(text::byte_len(t)), }, \
         Result::Err(_) => 91_u32, }",
        2,
    );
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
