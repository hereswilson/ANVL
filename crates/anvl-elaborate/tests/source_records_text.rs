use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: RuntimeValue) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget).unwrap();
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
fn text_moves_are_explicit_and_unsupported_aggregate_ownership_stays_closed() {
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
    for source in [
        r#"module main; fn main() -> bool !{} { let values = ["x"]; true }"#,
        r#"module main; struct Label { value: text, } fn main() -> bool !{} { let label = Label { value: "x" }; true }"#,
    ] {
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains("Unsupported"), "{error}");
    }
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
fn public_record_exports_wait_for_complete_interface_shape_metadata() {
    let error = compile_source(
        b"module main; pub struct Pair { value: u32, } fn main() -> u32 !{} { 0_u32 }",
        TargetPointerWidth::W64,
    )
    .err()
    .expect("public nominal shape must not be omitted from the interface");
    assert!(error.contains("Unsupported"), "{error}");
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
