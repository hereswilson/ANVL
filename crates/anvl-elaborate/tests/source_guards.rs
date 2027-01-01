use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: Result<u8, PanicPayload>) {
    check_unsigned(source, IntegerWidth::W8, expected.map(u16::from));
}

fn check_unsigned(source: &str, width: IntegerWidth, expected: Result<u16, PanicPayload>) {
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
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(reference, ssa, "{source}");
        assert!(reference.complete(), "{source}: {reference:?}");
        match &expected {
            Ok(value) => assert_eq!(
                reference.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width,
                    value: u128::from(*value)
                }))
            ),
            Err(payload) => assert!(
                matches!(reference.outcome(),Some(Outcome::Panic(info)) if info.payload()==payload)
            ),
        }
    }
}

#[test]
fn matching_the_scrutinee_again_in_a_guard_preserves_the_outer_payload() {
    check_unsigned(
        include_str!("../../../examples/basics/app_feedback/reports/match_again_in_a_guard.anvl"),
        IntegerWidth::W16,
        Ok(74),
    );
    // The payload exceeds u8. A false guard must fall through, and an Ok
    // must skip the guard entirely (entering it would return 7).
    for (input, answer, expected) in [
        ("Err(300)", true, 300),
        ("Err(300)", false, 19),
        ("Ok(4)", true, 23),
    ] {
        check_unsigned(
            &format!(
                "module main;
                fn f(r: Result<u8, u16>) -> u16 {{
                    match r {{
                        Result::Err(e) if {{
                            match r {{ Result::Ok(_) => {{ return 7; }}, Result::Err(_) => (), }};
                            {answer}
                        }} => e,
                        Result::Err(_) => 19,
                        Result::Ok(_) => 23,
                    }}
                }}
                fn main() -> u16 {{ f(Result::{input}) }}"
            ),
            IntegerWidth::W16,
            Ok(expected),
        );
    }
    // Reverse the variants. Only the inner Err edge reaches the guard exit.
    check_unsigned(
        "module main;
        fn f(r: Result<u8, u16>) -> u16 {
            match r {
                Result::Ok(n) if {
                    match r { Result::Ok(_) => { return 7; }, Result::Err(_) => (), };
                    true
                } => u16(n),
                Result::Ok(_) => 19,
                Result::Err(e) => e,
            }
        }
        fn main() -> u16 { f(Result::Ok(4)) + f(Result::Err(300)) }",
        IntegerWidth::W16,
        Ok(307),
    );
}

#[test]
fn matching_an_owned_scrutinee_again_in_a_guard_preserves_the_outer_payload() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = include_str!(
            "../../../examples/basics/app_feedback/reports/match_again_in_a_guard_owned.anvl"
        );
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
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        let usize_width = match target {
            TargetPointerWidth::W32 => IntegerWidth::Pointer32,
            TargetPointerWidth::W64 => IntegerWidth::Pointer64,
        };
        assert_eq!(reference, ssa);
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(RuntimeValue::Tuple(Box::new([
                RuntimeValue::Unsigned {
                    width: usize_width,
                    value: 7,
                },
                RuntimeValue::Unsigned {
                    width: usize_width,
                    value: 4,
                },
            ]))))
        );
    }
    // Owned Result<u8, text>: true guard, false guard fallthrough, Copy payload
    // on an affine enum, and a guard that also takes an outside affine variable.
    for (input, answer, expected) in [
        (r#"Err("abcd")"#, true, 4),
        (r#"Err("abcd")"#, false, 19),
        ("Ok(5)", true, 25),
    ] {
        check_unsigned(
            &format!(
                r#"module main;
                fn eat(take s: text) -> bool !{{}} {{ text::byte_len(s) == 2 }}
                fn f(r: Result<u8, text>) -> u16 !{{alloc, panic}} {{
                    let extra = text::clone("hi");
                    match r {{
                        Result::Err(e) if {{
                            match r {{ Result::Ok(_) => {{ return 7; }}, Result::Err(_) => (), }};
                            eat(take extra) && {answer}
                        }} => u16::saturating_from(text::byte_len(e)),
                        Result::Err(_) => 19,
                        Result::Ok(n) => u16(n) + 20,
                    }}
                }}
                fn main() -> u16 !{{alloc, panic}} {{ f(Result::{input}) }}"#
            ),
            IntegerWidth::W16,
            Ok(expected),
        );
    }
    // Reversed variants: outer binds Copy `u8`, inner exits on `Ok` and continues on `Err`.
    check_unsigned(
        r#"module main;
        fn f(r: Result<u8, text>) -> u16 !{panic} {
            match r {
                Result::Ok(n) if {
                    match r { Result::Ok(_) => { return 7; }, Result::Err(_) => (), };
                    true
                } => u16(n),
                Result::Ok(_) => 19,
                Result::Err(e) => u16::saturating_from(text::byte_len(e)) + 100,
            }
        }
        fn main() -> u16 !{panic} { f(Result::Ok(4)) + f(Result::Err("hello")) }"#,
        IntegerWidth::W16,
        Ok(112),
    );
}

#[test]
fn guards_run_in_order_once_and_false_guards_preserve_updates() {
    for (value, expected) in [(5, 17), (2, 29)] {
        check(
            &format!(
                "module main; fn probe(inout visits:u8,answer:bool)->bool !{{panic}} {{ visits=visits+1_u8; answer }} fn main()->u8 !{{panic}} {{ var visits=0_u8; let result=match {value}_u8 {{ 0_u8 if probe(inout visits,true)=>99_u8, n if probe(inout visits,n==5_u8)=>7_u8, _ if probe(inout visits,true)=>9_u8, _=>0_u8, }}; visits*10_u8+result }}"
            ),
            Ok(expected),
        );
    }
    check(
        "module main; fn main()->u8 !{panic} { match 5_u8 { 0_u8 if 1_u8/0_u8==0_u8=>99_u8, _=>7_u8, } }",
        Ok(7),
    );
    check(
        "module main; fn main()->u8 !{panic} { match 5_u8 { n if 1_u8/0_u8==n=>99_u8, _=>7_u8, } }",
        Err(PanicPayload::DivideByZero),
    );
}

#[test]
fn wildcard_guards_do_not_reserve_an_affine_scrutinee() {
    // Decision 0025: a wildcard without a binding has no persistent access.
    // Both exits must observe the update, including a false guard's fallback.
    for (answer, expected) in [(true, 7), (false, 9)] {
        check(
            &format!(
                "module main; fn replace(inout word:text, answer:bool)->bool !{{}} {{ word=\"new\"; answer }} fn main()->u8 !{{}} {{ var word=\"old\"; match word {{ _ if replace(inout word,{answer})=>if word==\"new\" {{ 7_u8 }} else {{ 1_u8 }}, _=>if word==\"new\" {{ 9_u8 }} else {{ 2_u8 }}, }} }}"
            ),
            Ok(expected),
        );
    }
}

#[test]
fn failed_wildcard_guard_tests_the_current_affine_place_in_the_next_arm() {
    check(
        "module main; fn replace(inout word:text)->bool !{} { word=\"new\"; false } fn main()->u8 !{} { var word=\"old\"; match word { _ if replace(inout word)=>1_u8, observed=>if observed==\"new\" { 9_u8 } else { 2_u8 }, } }",
        Ok(9),
    );
    // Declared affine enums must be read as places even when their current
    // variant holds only Copy data. Cover both a local and an inout parameter.
    for expression in [
        "match value { _ if replace(inout value)=>1_u8, Item::Text(word)=>if word==\"new\" { 9_u8 } else { 2_u8 }, Item::Number(number)=>number, }",
        "choose(inout value)",
    ] {
        check(
            &format!(
                "module main; enum Item {{ Number(u8), Text(text), }} fn replace(inout value:Item)->bool !{{}} {{ value=Item::Text(\"new\"); false }} fn choose(inout value:Item)->u8 !{{}} {{ match value {{ _ if replace(inout value)=>1_u8, Item::Text(word)=>if word==\"new\" {{ 9_u8 }} else {{ 2_u8 }}, Item::Number(number)=>number, }} }} fn main()->u8 !{{}} {{ var value=Item::Number(3_u8); {expression} }}"
            ),
            Ok(9),
        );
    }
}

#[test]
fn never_guards_exit_without_entering_the_arm_body() {
    check(
        "module main; fn main()->u8 !{} { loop { match 1_u8 { n if { break 7_u8; }=>9_u8, _=>0_u8, }; } }",
        Ok(7),
    );
    check(
        "module main; fn main()->u8 !{} { match 1_u8 { n if { return 7_u8; }=>9_u8, _=>0_u8, } }",
        Ok(7),
    );
}

#[test]
fn failed_guards_leave_owned_payloads_for_the_selected_arm() {
    check(
        r#"module main; fn choose(take word:text)->text !{} { match take word { value if value=="hello"=>take value, value=>take value, } } fn main()->u8 !{} { if choose("hello")=="hello" { 7_u8 } else { 0_u8 } }"#,
        Ok(7),
    );
    check(
        r#"module main; enum Message { Missing, Data(text), } fn main()->u8 !{} { let message=Message::Data("hello"); match take message { Message::Data(value) if value=="wrong"=>9_u8, Message::Data(value)=>if value=="hello" { 7_u8 } else { 0_u8 }, Message::Missing=>0_u8, } }"#,
        Ok(7),
    );
    check(
        r#"module main; fn main()->u8 !{} { let word="hello"; let result=match word { value if value=="wrong"=>9_u8, value=>if value=="hello" { 7_u8 } else { 0_u8 }, }; if word=="hello" { result } else { 1_u8 } }"#,
        Ok(7),
    );
    check(
        r#"module main; fn main()->u8 !{panic} { let word="hello"; match take word { value if 1_u8/0_u8==0_u8=>9_u8, _=>7_u8, } }"#,
        Err(PanicPayload::DivideByZero),
    );
}

#[test]
fn guarded_payloads_cannot_move_and_fallthrough_tracks_outer_moves() {
    for (source, code) in [
        (
            r#"module main; fn main()->text !{} { let word="hello"; match word { value=>if value=="hello" { take word } else { "wrong" }, } }"#,
            "O4004",
        ),
        (
            r#"module main; fn consume(take value:text)->bool !{} { true } fn main()->u8 !{} { match "hello" { value if consume(take value)=>1_u8, _=>0_u8, } }"#,
            "O4005",
        ),
        (
            r#"module main; fn consume(take value:text)->bool !{} { false } fn main()->text !{} { let word="hello"; match true { _ if consume(take word)=>"first", _=>take word, } }"#,
            "O4001",
        ),
    ] {
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains(code), "{source}: {error}");
    }
}

/// The next arm runs after a failed pattern or a false guard. Only one of them
/// still holds a value that the guard takes or fills.
#[test]
fn guards_can_take_and_fill_outside_variables() {
    const HELPERS: &str = r#"module main;
fn f() -> text !{alloc} { text::clone("a") }
fn eat(take t: text) -> bool { t == "a" }
fn two(n: u8) -> Option<text> !{alloc} { if n == 0_u8 { Option::None } else { Option::Some(text::clone("t")) } }
"#;
    for (body, expected) in [
        (
            r#"let a = f(); match 1_u8 { 1_u8 if eat(take a) => 1_u8, _ => 2_u8, }"#,
            Ok(1),
        ),
        (
            r#"let a = f(); match 1_u8 { 1_u8 if !eat(take a) => 1_u8, _ => 2_u8, }"#,
            Ok(2),
        ),
        (
            r#"let a = f(); match 3_u8 { 1_u8 if eat(take a) => 1_u8, _ => 2_u8, }"#,
            Ok(2),
        ),
        (
            r#"let a = f(); let b = text::clone("z"); match 1_u8 { 1_u8 if !eat(take a) => 1_u8, 1_u8 if eat(take b) => 2_u8, _ => 3_u8, }"#,
            Ok(3),
        ),
        (
            r#"let a = f(); let b = f(); match 1_u8 { 1_u8 if !eat(take a) => 1_u8, 1_u8 if eat(take b) => 2_u8, _ => 3_u8, }"#,
            Ok(2),
        ),
        (
            r#"let a = f(); let c = 1_u8; match 1_u8 { 1_u8 if c == 2_u8 && eat(take a) => 1_u8, _ => 2_u8, }"#,
            Ok(2),
        ),
        (
            r#"let a = f(); let c = 2_u8; match 1_u8 { 1_u8 if c == 2_u8 && eat(take a) => 1_u8, _ => 2_u8, }"#,
            Ok(1),
        ),
        (
            r#"var i = 0_u8; var n = 0_u8; while i < 4_u8 { let a = f(); let d = match i { 1_u8 if eat(take a) => 3_u8, 2_u8 if false => 9_u8, _ => 1_u8, }; n = n + d; i = i + 1_u8; }; n"#,
            Ok(6),
        ),
        (
            r#"var a = f(); match 1_u8 { 1_u8 if eat(take a) => { a = text::clone("c"); if a == "c" { 2_u8 } else { 3_u8 } }, _ => 4_u8, }"#,
            Ok(2),
        ),
        (
            r#"let a = f(); var n = 5_u8; match 1_u8 { 1_u8 if { n = n + 1_u8; !eat(take a) } => 1_u8, _ => { n = n * 10_u8 - 3_u8; n }, }"#,
            Ok(57),
        ),
        (
            r#"let a = f(); var n = 5_u8; match 2_u8 { 1_u8 if { n = n + 1_u8; !eat(take a) } => 1_u8, _ => { n = n * 10_u8 - 3_u8; n }, }"#,
            Ok(47),
        ),
        (
            r#"let a = f(); match 1_u8 { 1_u8 if eat(take a) => {}, _ => {}, }; 8_u8"#,
            Ok(8),
        ),
        (
            r#"let a = f(); let b = f(); match 1_u8 { 1_u8 if { assert(!eat(take a)); true } => 1_u8, _ => 2_u8, }"#,
            Err(PanicPayload::AssertionFailed),
        ),
        (
            r#"let a = f(); let b = f(); match 1_u8 { 1_u8 if { if eat(take a) { return 9_u8; }; true } => 1_u8, _ => 2_u8, }"#,
            Ok(9),
        ),
        (
            r#"let a = f(); let c = false; match 1_u8 { 1_u8 if { if c { eat(take a); }; false } => 1_u8, _ => 2_u8, }"#,
            Ok(2),
        ),
        (
            r#"let a = f(); let c = true; match 1_u8 { 1_u8 if { if c { eat(take a) } else { false } } => 1_u8, _ => 2_u8, }"#,
            Ok(1),
        ),
        (
            r#"let a = f(); let b = f(); match 1_u8 { 1_u8 if match 2_u8 { 2_u8 if eat(take a) => eat(take b), _ => false, } => 4_u8, _ => 5_u8, }"#,
            Ok(4),
        ),
        (
            r#"var a = f(); let e = eat(take a); let r = match 1_u8 { 1_u8 if { a = text::clone("b"); e } => take a, _ => f(), }; if r == "b" { 1_u8 } else { 2_u8 }"#,
            Ok(1),
        ),
        (
            r#"var a = f(); let e = eat(take a); let r = match 1_u8 { 1_u8 if { a = text::clone("b"); !e } => take a, _ => f(), }; if r == "b" { 1_u8 } else { 2_u8 }"#,
            Ok(2),
        ),
        (
            r#"var a = f(); let e = eat(take a); let r = match 2_u8 { 1_u8 if { a = text::clone("b"); e } => take a, _ => f(), }; if r == "b" { 1_u8 } else { 2_u8 }"#,
            Ok(2),
        ),
        (
            r#"let a = f(); let r = match two(1_u8) { Option::Some(t) if !eat(take a) => f(), Option::Some(t) => take t, Option::None => f(), }; if r == "t" { 1_u8 } else { 2_u8 }"#,
            Ok(1),
        ),
        (
            r#"let a = f(); let r = match two(0_u8) { Option::Some(t) if !eat(take a) => f(), Option::Some(t) => take t, Option::None => text::clone("n"), }; if r == "n" { 1_u8 } else { 2_u8 }"#,
            Ok(1),
        ),
    ] {
        check(
            &format!("{HELPERS}fn main() -> u8 !{{alloc, panic}} {{ {body} }}"),
            expected,
        );
    }
}
