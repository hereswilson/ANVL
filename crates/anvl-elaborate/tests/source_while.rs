use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(body: &str, expected: Option<u8>) {
    check_program(
        &format!("module main; fn main() -> u8 !{{panic}} {{ {body} }}"),
        expected,
    );
}

fn check_program(source: &str, expected: Option<u8>) {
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
        .unwrap()
        .with_sufficient_resources();
        let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(direct, ssa, "{source}");
        assert!(direct.complete());
        assert_eq!(direct.invalid(), None);
        assert_eq!(direct.limit(), None);
        if let Some(value) = expected {
            assert_eq!(
                direct.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: value.into(),
                }))
            );
        } else {
            assert!(matches!(direct.outcome(), Some(Outcome::Panic(info))
                if info.payload() == &PanicPayload::Overflow));
        }
    }
}

#[test]
fn while_zero_iterations_skips_body_and_accepts_empty_body() {
    check(
        "var n = 9_u8; while false { n = 255_u8 + 1_u8; }; n",
        Some(9),
    );
    check("while false {}; 7_u8", Some(7));
}

#[test]
fn while_rechecks_condition_and_carries_mutation() {
    check("var n = 0_u8; while n < 3_u8 { n = n + 1_u8; }; n", Some(3));
    check("var n = 0_u8; while n < 1_u8 { n = n + 1_u8; }; n", Some(1));
}

#[test]
fn nested_while_preserves_outer_state_and_reinitializes_locals() {
    check(
        "var n = 0_u8; var total = 0_u8; while n < 3_u8 { var inner = 0_u8; while inner < 2_u8 { total = total + 1_u8; inner = inner + 1_u8; }; n = n + 1_u8; }; total",
        Some(6),
    );
}

#[test]
fn while_preserves_checked_arithmetic_failure() {
    check("var n = 254_u8; while n > 0_u8 { n = n + 1_u8; }; n", None);
}

#[test]
fn invalid_while_is_rejected_by_existing_frontend() {
    for body in [
        "while 1_u8 {}; 0_u8",
        "let n = 0_u8; while n < 1_u8 { n = 1_u8; }; n",
        "while false { 1_u8 }; 0_u8",
    ] {
        let source = format!("module main; fn main() -> u8 !{{panic}} {{ {body} }}");
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .expect("invalid source accepted");
        assert!(error.starts_with("program rejected:"), "{body}: {error}");
    }
}

#[test]
fn loop_local_cannot_escape_checked_pipeline() {
    let source =
        b"module main; fn main() -> u8 !{panic} { while false { let hidden = 1_u8; }; hidden }";
    let error = compile_source(source, TargetPointerWidth::W64)
        .err()
        .unwrap();
    assert!(error.starts_with("program rejected:"), "{error}");
    assert!(error.contains("N2001"), "{error}");
}

const OWNED: &str = r#"module main;
fn f() -> text !{alloc} { text::clone("a") }
fn g(n: u8) -> text !{alloc} { if n == 0_u8 { text::clone("a") } else { text::clone("b") } }
fn eat(take t: text) -> bool { t == "a" }
fn pair(take t: text) -> (text, u8) { (take t, 1_u8) }
"#;

/// The variable holds a value when the loop starts and none when it repeats.
#[test]
fn a_loop_can_use_up_a_variable_that_it_assigns_first() {
    for (body, expected) in [
        (
            r#"var a = f(); var i = 0_u8; loop { a = f(); if eat(take a) { i = i + 1_u8; }; if i == 3_u8 { break; }; }; i"#,
            Some(3),
        ),
        (
            r#"var a = text::clone("x"); var i = 0_u8; loop { a = f(); i = i + 1_u8; if i == 3_u8 { break; }; eat(take a); }; if a == "a" { i } else { 99_u8 }"#,
            Some(3),
        ),
        (
            r#"var a = f(); var i = 0_u8; while i < 3_u8 { a = f(); if eat(take a) { i = i + 1_u8; }; }; i"#,
            Some(3),
        ),
        (
            r#"var a = f(); var i = 0_u8; while i > 3_u8 { a = f(); if eat(take a) { i = i + 1_u8; }; }; i"#,
            Some(0),
        ),
        (
            r#"var a = f(); var i = 0_u8; loop { a = f(); eat(take a); i = i + 1_u8; if i == 3_u8 { break; }; }; a = f(); if a == "a" { i + 1_u8 } else { 0_u8 }"#,
            Some(4),
        ),
        (
            r#"var a = f(); var i = 0_u8; var n = 0_u8; loop { a = g(i); i = i + 1_u8; if i == 5_u8 { break; }; if i == 2_u8 { continue; }; if eat(take a) { n = n + 9_u8; continue; }; n = n + 5_u8; }; n"#,
            Some(19),
        ),
        (
            r#"var a = f(); var b = f(); var i = 0_u8; var n = 0_u8; while i < 3_u8 { a = f(); var j = 0_u8; while j < 3_u8 { b = f(); if eat(take b) { n = n + 1_u8; }; j = j + 1_u8; }; eat(take a); i = i + 1_u8; }; n"#,
            Some(9),
        ),
        (
            r#"var a = f(); var i = 0_u8; var n = 0_u8; while i < 2_u8 { var j = 0_u8; while j < 3_u8 { a = f(); if eat(take a) { n = n + 1_u8; }; j = j + 1_u8; }; i = i + 1_u8; }; n"#,
            Some(6),
        ),
        (
            r#"var a = f(); var i = 0_u8; var n = 0_u8; while i < 2_u8 { a = f(); var j = 0_u8; while j < 3_u8 { a = f(); if eat(take a) { n = n + 1_u8; }; j = j + 1_u8; }; i = i + 1_u8; }; n"#,
            Some(6),
        ),
        (
            r#"var a = f(); let k = text::clone("k"); var i = 0_u8; while i < 3_u8 { a = f(); eat(take a); i = i + 1_u8; }; if k == "k" { i + 10_u8 } else { i }"#,
            Some(13),
        ),
        (
            r#"var a = f(); var b = f(); var i = 0_u8; var n = 0_u8; while i < 3_u8 { b = f(); a = f(); if eat(take a) { n = n + 1_u8; }; if eat(take b) { n = n + 1_u8; }; i = i + 1_u8; }; n"#,
            Some(6),
        ),
        (
            r#"var a = f(); var i = 0_u8; while i < 3_u8 { a = f(); if i == 1_u8 { eat(take a); }; i = i + 1_u8; }; i"#,
            Some(3),
        ),
        (
            r#"var a = f(); var b = text::clone("b"); var i = 0_u8; loop { let t = take a; a = take b; b = take t; i = i + 1_u8; if i == 2_u8 { break; }; }; if a == "a" { i } else { 0_u8 }"#,
            Some(2),
        ),
        (
            r#"var a = f(); var n = 0_u8; loop { a = f(); match pair(take a) { (t, k) => { if t == "a" { n = n + k; }; }, }; if n == 3_u8 { break; }; }; n"#,
            Some(3),
        ),
        (
            r#"var a = f(); var i = 0_u8; loop { a = f(); eat(take a); i = i + 100_u8; if i == 3_u8 { break; }; }; i"#,
            None,
        ),
        (
            r#"var a = f(); var i = 0_u8; loop { a = f(); i = i + 1_u8; if i == 2_u8 { return 7_u8; }; eat(take a); }"#,
            Some(7),
        ),
        (
            r#"var a = f(); var i = 0_u8; loop { a = f(); i = i + 1_u8; let done = match i { 5_u8 if eat(take a) => true, _ => false, }; if done { break; }; }; i"#,
            Some(5),
        ),
        (
            r#"var a = f(); eat(take a); var i = 0_u8; loop { a = f(); eat(take a); i = i + 1_u8; if i == 3_u8 { break; }; }; i"#,
            Some(3),
        ),
        (
            r#"var a = f(); var i = 0_u8; let r = loop { a = f(); i = i + 1_u8; if i == 4_u8 { break i; }; eat(take a); }; r"#,
            Some(4),
        ),
        (
            r#"var a = f(); var i = 0_u8; while { a = f(); eat(take a) && i < 3_u8 } { i = i + 1_u8; }; i"#,
            Some(3),
        ),
    ] {
        let main = format!("fn main() -> u8 !{{alloc, panic}} {{ {body} }}");
        check_program(&format!("{OWNED}{main}"), expected);
    }
}

/// Nothing can read it before that, or after a loop that may have used it up.
#[test]
fn a_variable_that_a_loop_uses_up_cannot_be_read() {
    for body in [
        r#"var a = f(); var i = 0_u8; while i < 3_u8 { a = f(); if eat(take a) { i = i + 1_u8; }; }; if a == "a" { 1_u8 } else { 2_u8 }"#,
        r#"var a = f(); var i = 0_u8; loop { if a == "a" { i = i + 1_u8; }; a = f(); eat(take a); if i == 3_u8 { break; }; }; i"#,
        r#"var a = f(); var i = 0_u8; loop { eat(take a); i = i + 1_u8; if i == 3_u8 { break; }; }; i"#,
    ] {
        let main = format!("fn main() -> u8 !{{alloc, panic}} {{ {body} }}");
        let source = format!("{OWNED}{main}");
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains("O4001"), "{body}: {error}");
    }
}
