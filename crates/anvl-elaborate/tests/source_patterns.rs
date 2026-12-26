use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: Result<RuntimeValue, PanicPayload>) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        check_on(target, source, &expected);
    }
}

fn check_on(
    target: TargetPointerWidth,
    source: &str,
    expected: &Result<RuntimeValue, PanicPayload>,
) {
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget)
        .unwrap_or_else(|error| panic!("{target:?} {source}: {error:?}"));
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
    match expected {
        Ok(value) => assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(value.clone())),
            "{target:?} {source}"
        ),
        Err(payload) => assert!(
            matches!(reference.outcome(),Some(Outcome::Panic(info)) if info.payload()==payload),
            "{source}: {reference:?}"
        ),
    }
}

#[test]
fn generic_record_patterns_keep_declaration_order_and_nested_bindings() {
    check(
        r#"module main;
struct Pair<T> { first:T, second:T, }
struct Nested { pair:Pair<u32>, ignored:bool, }
fn sum(p:Pair<u32>)->u32 !{panic} { match p { Pair { second, first } => first*10_u32+second, } }
fn main()->bool !{panic} {
    let p:Pair<u32> = Pair { second:7_u32, first:3_u32 };
    let n=Nested { pair:p, ignored:true };
    sum(p)==37_u32 && (match n { Nested { pair:Pair { first:3_u32, second:s }, .. } => s==7_u32, _=>false, })
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn record_variants_preserve_source_evaluation_order_and_payload_layout() {
    check(
        r#"module main;
enum Shape { Rect { w:u32, h:u32, }, Dot, }
fn bump(inout n:u32)->u32 !{panic} { n=n+1_u32; n }
fn main()->bool !{panic} {
    var n=0_u32;
    let s=Shape::Rect { h:bump(inout n), w:bump(inout n) };
    (match s { Shape::Rect { w, h }=>w==2_u32 && h==1_u32, Shape::Dot=>false, }) && n==2_u32
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn affine_record_pattern_bindings_move_only_into_the_selected_arm() {
    check(
        r#"module main;
enum Message { Text { value:text, }, Empty, }
fn main()->bool !{panic} {
    let m=Message::Text { value:"abc" };
    match take m {
        Message::Text { value } if false=>text::byte_len(value)==0_usize,
        Message::Text { value }=>text::byte_len(value)==3_usize,
        Message::Empty=>false,
    }
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn exhaustive_arms_restore_a_moved_local_across_loop_iterations() {
    check(
        r#"module main;
fn step(take t: text, i: usize) -> (text, Option<usize>) {
    if i == 1_usize { (take t, Option::None) } else { (take t, Option::Some(i)) }
}
fn main() -> text !{panic} {
    var t = "start";
    var i = 0_usize;
    while i < 3_usize {
        match step(take t, i) {
            (value, Option::Some(n)) => {
                assert(n == i);
                t = take value;
            },
            (value, Option::None) => {
                assert(value == "start");
                t = "updated";
            },
        };
        i = i + 1_usize;
    };
    take t
}"#,
        Ok(RuntimeValue::Text("updated".into())),
    );
}

#[test]
fn else_if_chains_evaluate_only_reached_conditions_and_bodies() {
    check(
        r#"module main;
fn bump(inout n:u32)->u32 !{panic} { n=n+1_u32; n }
fn choose(n:u32)->u32 !{panic} {
    if n==0_u32 { 10_u32 } else if n==1_u32 { 20_u32 } else if n==2_u32 { 30_u32 } else { 40_u32 }
}
fn main()->bool !{panic} {
    var n=0_u32;
    let x=if bump(inout n)==9_u32 { 90_u32 } else if bump(inout n)==2_u32 { 22_u32 } else if bump(inout n)==3_u32 { 33_u32 } else { 44_u32 };
    x==22_u32 && n==2_u32 && choose(0_u32)==10_u32 && choose(1_u32)==20_u32 && choose(2_u32)==30_u32 && choose(3_u32)==40_u32
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
    check(
        r#"module main; fn main()->u32 !{panic} { if false { 1_u32 } else if true { panic("chosen") } else { 2_u32 } }"#,
        Err(PanicPayload::Explicit("chosen".into())),
    );
}

#[test]
fn constant_aggregates_infer_operand_types_and_compare_structurally() {
    check(
        r#"module main;
struct Point { x:u16, y:u16, }
enum E { Pair(u8, bool), Record { n:u16, }, }
const ARRAYS:bool = [7_u16;3] != [7_u16,7_u16,8_u16];
const ENUMS:bool = E::Pair(3_u8,true)==E::Pair(3_u8,true);
const RECORDS:bool = Point { x:3_u16,y:4_u16 } != Point { x:4_u16,y:3_u16 };
const VARIANTS:bool = E::Record { n:7_u16 } != E::Record { n:8_u16 };
fn main()->bool !{} { ARRAYS && ENUMS && RECORDS && VARIANTS }
"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn prelude_integer_bounds_and_enum_equality_work_in_bodies() {
    check(
        r#"module main;
fn same(a:Option<u32>,b:Option<u32>)->bool !{} { a==b }
fn main()->bool !{} {
    let a:Option<u32> =Option::Some(7_u32);
    let b:Option<u32> =Option::Some(8_u32);
    let r:Result<u32,bool> =Result::Ok(7_u32);
    u128::MAX==340282366920938463463374607431768211455_u128 &&
    i128::MIN == -170141183460469231731687303715884105727_i128-1_i128 &&
    u8::MIN==0_u8 && i8::MIN == -127_i8-1_i8 &&
    same(a,a) && !same(a,b) && r==Result::Ok(7_u32) && r!=Result::Err(false)
}
"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn frontend_rejections_have_specific_codes_and_source_locations() {
    use anvl_elaborate::compile_source_with_admission_and_diagnostics;
    for (source, code, marker, message) in [
        (
            "module main;\nstruct S {}\ntype S=u8;\nfn main() {}",
            "N2002",
            "S=u8",
            "",
        ),
        (
            "module main;\ntype A=B;\ntype B=A;\nfn main() {}",
            "T3001",
            "A=B",
            "cycle",
        ),
        (
            "module main;\ntype A=Box<A>;\nfn main() {}",
            "T3001",
            "A=Box",
            "cycle",
        ),
        (
            "module main;\nconst N:_=1_u32;\nfn main()->u32 { N }",
            "T3001",
            "_=1",
            "Only a variable can leave its type open",
        ),
        (
            "module main;\nfn main()->u32 { ?value }",
            "A7001",
            "?value",
            "",
        ),
        (
            "module main;\nconst N:u32=?value;\nfn main()->u32 { N }",
            "A7001",
            "?value",
            "",
        ),
        (
            "module main;\nfn main()->u32 !{panic} requires ?condition; { 7_u32 }",
            "A7001",
            "?condition",
            "",
        ),
        (
            "module main;\nconst A:u32=B;\nconst B:u32=A;\nfn main()->u32 { A }",
            "K6102",
            "",
            "",
        ),
        (
            "module main;\nstruct Node { next:Node, }\nfn main() {}",
            "T3006",
            "Node",
            "",
        ),
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let mut budget =
                AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
            let mut diagnostic = None;
            assert!(
                compile_source_with_admission_and_diagnostics(
                    source.as_bytes(),
                    target,
                    &mut budget,
                    &mut diagnostic
                )
                .is_err(),
                "{source}"
            );
            let diagnostic = diagnostic.unwrap_or_else(|| panic!("no diagnostic: {source}"));
            assert_eq!(diagnostic.code, code, "{source}: {diagnostic:?}");
            assert!(
                diagnostic.offset >= source.find('\n').unwrap(),
                "{source}: {diagnostic:?}"
            );
            if !marker.is_empty() {
                let token = source.find(marker).unwrap();
                assert!(
                    diagnostic.offset <= token
                        && source[diagnostic.offset..token].trim().is_empty(),
                    "{source}: {diagnostic:?}"
                );
            }
            assert!(
                diagnostic.message.contains(message),
                "{source}: {diagnostic:?}"
            );
        }
    }
}

#[test]
fn source_declaration_limit_has_a_readable_diagnostic() {
    use anvl_elaborate::{CompilationLimits, compile_source_with_profile};
    let mut source = String::from("module main;\nfn main() {}\n");
    for n in 0..4096 {
        source.push_str(&format!("fn f{n}() {{}}\n"));
    }
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1_000_000, 100_000, 256).unwrap());
    let mut diagnostic = None;
    assert!(
        compile_source_with_profile(
            source.as_bytes(),
            TargetPointerWidth::W64,
            &mut budget,
            CompilationLimits::restricted_programs(),
            &mut diagnostic
        )
        .is_err()
    );
    let diagnostic = diagnostic.expect("readable declaration limit");
    assert_eq!(diagnostic.code, "CLI0001");
    assert!(
        diagnostic.message.contains("4096 declarations"),
        "{diagnostic:?}"
    );
}

#[test]
fn record_variant_payloads_keep_zero_and_one_field_shapes_and_panic_order() {
    check(
        r#"module main;
enum E { Empty {}, One { n:u8, }, }
fn main()->bool !{} {
    let a=E::Empty {}; let b=E::One { n:7_u8 };
    (match a { E::Empty {}=>true, E::One { .. }=>false, }) &&
    (match b { E::One { n }=>n==7_u8, E::Empty {}=>false, })
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
    check(
        r#"module main;
enum E { Pair { first:(u8,u8), second:u8, }, }
fn main()->bool !{} {
    let x=E::Pair { second:7_u8, first:(1_u8,2_u8) };
    match x { E::Pair { first:(a,b),second }=>a==1_u8 && b==2_u8 && second==7_u8, }
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
    check(
        r#"module main;
enum E { Pair { first:u8,second:u8, }, }
fn main()->E !{panic} { E::Pair { second:panic("first"), first:panic("later") } }
"#,
        Err(PanicPayload::Explicit("first".into())),
    );
}

#[test]
fn record_constructor_and_pattern_rejections_point_to_the_intended_error() {
    for (body, code) in [
        ("let s=E::Pair { a:1_u8 }; true", "T3001"),
        ("let s=E::Pair { a:1_u8,a:2_u8 }; true", "T3001"),
        ("let s=E::Pair { a:1_u8,b:2_u32 }; true", "T3003"),
        (
            "let s=E::Pair { a:1_u8,b:2_u8 }; match s { E::Pair { a }=>true, }",
            "T3001",
        ),
        (
            "let s=E::Pair { a:1_u8,b:2_u8 }; match s { E::Pair { a,bad,.. }=>true, }",
            "T3001",
        ),
    ] {
        let source = format!(
            "module main; enum E {{ Pair {{ a:u8,b:u8, }}, }} fn main()->bool !{{}} {{ {body} }}"
        );
        let error = anvl_elaborate::compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .expect("invalid record accepted");
        assert!(error.contains(code), "{source}: {error}");
    }
}

#[test]
fn record_field_panics_preserve_order_and_clean_up_prior_affine_fields() {
    check(
        r#"module main;
struct Pair { first:u8, second:u8, }
fn main()->Pair !{panic} { Pair { second:panic("first"), first:panic("later") } }
"#,
        Err(PanicPayload::Explicit("first".into())),
    );
    check(
        r#"module main;
struct Message { first:text, second:u8, }
fn make(b:bool)->Message !{panic} {
    if b { Message { first:"temporary", second:panic("stop") } }
    else { Message { first:"ok", second:7_u8 } }
}
fn main()->Message !{panic} { make(true) }
"#,
        Err(PanicPayload::Explicit("stop".into())),
    );
    check(
        r#"module main;
enum E { Pair { first:(u8,u8), second:u8, }, }
fn main()->E !{panic} {
    E::Pair { second:7_u8, first:(1_u8,panic("nested")) }
}
"#,
        Err(PanicPayload::Explicit("nested".into())),
    );
}

#[test]
fn ordinary_profile_boundary_reports_the_configured_active_limit() {
    use anvl_elaborate::{CompilationLimits, compile_source_with_profile};
    let ordinary = CompilationLimits::ordinary_programs();
    assert_eq!(
        CompilationLimits::restricted_programs().max_declarations,
        4096
    );
    assert_eq!(ordinary.max_declarations, 16_384);
    assert_eq!(ordinary.semantic.max_definitions(), 16_384);
    let profile = CompilationLimits {
        max_declarations: 4,
        ..ordinary
    };
    for (count, accepted) in [(4, true), (5, false)] {
        let mut source = String::from("module main; fn main() {}\n");
        for n in 1..count {
            source.push_str(&format!("fn f{n}() {{}}\n"));
        }
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(1_000_000, 100_000, 256).unwrap());
        let mut diagnostic = None;
        let result = compile_source_with_profile(
            source.as_bytes(),
            TargetPointerWidth::W64,
            &mut budget,
            profile,
            &mut diagnostic,
        );
        assert_eq!(result.is_ok(), accepted, "{:?}", result.as_ref().err());
        if !accepted {
            let diagnostic = diagnostic.unwrap();
            assert_eq!(diagnostic.code, "CLI0001");
            assert!(diagnostic.message.contains("4 declarations"));
        }
    }
}

fn digits(value: u128) -> Result<RuntimeValue, PanicPayload> {
    Ok(RuntimeValue::Unsigned {
        width: anvl_runtime::IntegerWidth::W32,
        value,
    })
}

// Each call adds one decimal digit, so a wrong arm changes the answer.
#[test]
fn usize_literal_patterns_choose_arms_by_value_on_both_targets() {
    check(
        r#"module main;
const THREE: usize = 3_usize;
fn pick(n: usize) -> u32 !{} {
    match n { 0_usize => 1_u32, 3_usize => 2_u32, 4294967295_usize => 3_u32, _ => 4_u32, }
}
fn guarded(n: usize) -> u32 !{} {
    match n { 3_usize if false => 1_u32, m if m == 2_usize => 2_u32, 3_usize => 3_u32, _ => 4_u32, }
}
fn plain(n: usize) -> u32 !{} { match n { 7 => 5_u32, _ => 6_u32, } }
fn main() -> u32 !{panic} {
    var d = pick(0_usize);
    d = d * 10_u32 + pick(THREE);
    d = d * 10_u32 + pick(4294967295_usize);
    d = d * 10_u32 + pick(4_usize);
    d = d * 10_u32 + guarded(3_usize);
    d = d * 10_u32 + guarded(2_usize);
    d = d * 10_u32 + plain(7_usize);
    d * 10_u32 + (match text::byte_len("ab") { 0_usize => 7_u32, 1_usize => 8_u32, 2_usize => 9_u32, _ => 0_u32, })
}"#,
        digits(12343259),
    );
}

#[test]
fn nested_usize_literals_keep_their_own_type_beside_fixed_widths() {
    check(
        r#"module main;
enum Step { Skip(usize), Range { from: usize, to: usize, }, Stop, }
struct Span { start: usize, tag: u32, }
struct Wrap<T> { value: T, }
fn option(o: Option<usize>) -> u32 !{} {
    match o { Option::Some(3_usize) => 1_u32, Option::Some(_) => 2_u32, Option::None => 3_u32, }
}
fn pair(p: (usize, u32)) -> u32 !{} {
    match p { (3_usize, 3_u32) => 4_u32, (3_usize, _) => 5_u32, (_, 3_u32) => 6_u32, _ => 7_u32, }
}
fn step(s: Step) -> u32 !{} {
    match s {
        Step::Skip(1_usize) => 1_u32,
        Step::Range { from: 1_usize, to: 2_usize } => 2_u32,
        Step::Range { to: 2_usize, .. } => 3_u32,
        Step::Stop => 4_u32,
        _ => 5_u32,
    }
}
fn span(s: Span) -> u32 !{} {
    match s { Span { start: 9_usize, tag: 9_u32 } => 6_u32, Span { start: 9_usize, .. } => 7_u32, _ => 8_u32, }
}
fn generic(w: Wrap<(usize, bool)>) -> u32 !{} {
    match w { Wrap { value: (5_usize, true) } => 1_u32, _ => 2_u32, }
}
fn main() -> u32 !{panic} {
    var d = option(Option::Some(3_usize));
    d = d * 10_u32 + option(Option::Some(4_usize));
    d = d * 10_u32 + pair((3_usize, 3_u32));
    d = d * 10_u32 + pair((3_usize, 4_u32));
    d = d * 10_u32 + pair((4_usize, 3_u32));
    d = d * 10_u32 + step(Step::Range { from: 1_usize, to: 2_usize });
    d = d * 10_u32 + step(Step::Range { from: 3_usize, to: 2_usize });
    d = d * 10_u32 + step(Step::Skip(2_usize));
    d * 10_u32 + (span(Span { start: 9_usize, tag: 8_u32 }) + generic(Wrap { value: (5_usize, true) }))
}"#,
        digits(124562358),
    );
}

#[test]
fn usize_literal_patterns_reach_each_target_maximum() {
    for (target, highest, over) in [
        (TargetPointerWidth::W32, "4294967295", "4294967296"),
        (
            TargetPointerWidth::W64,
            "18446744073709551615",
            "18446744073709551616",
        ),
    ] {
        let source = |literal: &str| {
            format!(
                "module main; fn main() -> u32 !{{}} {{ match usize::MAX {{ 0_usize => 1_u32, {literal}_usize => 2_u32, _ => 3_u32, }} }}"
            )
        };
        check_on(target, &source(highest), &digits(2));
        // One less than the maximum must not match it.
        let below = highest.parse::<u128>().unwrap() - 1;
        check_on(target, &source(&below.to_string()), &digits(3));
        let source = source(over);
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let mut diagnostic = None;
        assert!(
            anvl_elaborate::compile_source_with_admission_and_diagnostics(
                source.as_bytes(),
                target,
                &mut budget,
                &mut diagnostic
            )
            .is_err(),
            "{target:?} accepts {over}"
        );
        // The code and place that the same literal gets in an expression.
        let diagnostic = diagnostic.unwrap();
        assert_eq!(
            (diagnostic.code, source[diagnostic.offset..].trim_start()),
            ("T3002", &source[source.find(over).unwrap()..]),
            "{target:?}"
        );
    }
    // A value past 32 bits must not lose its high half.
    check_on(
        TargetPointerWidth::W64,
        "module main; fn main() -> u32 !{} { match 4294967299_usize { 3_usize => 1_u32, 4294967299_usize => 2_u32, _ => 3_u32, } }",
        &digits(2),
    );
}
