use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: Result<RuntimeValue, PanicPayload>) {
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
        assert_eq!(reference, ssa, "{source}");
        assert!(reference.complete(), "{source}: {reference:?}");
        match &expected {
            Ok(value) => assert_eq!(
                reference.outcome(),
                Some(&Outcome::Return(value.clone())),
                "{source}"
            ),
            Err(payload) => assert!(
                matches!(reference.outcome(),Some(Outcome::Panic(info)) if info.payload()==payload),
                "{source}: {reference:?}"
            ),
        }
    }
}

#[test]
fn runtime_integer_policies_cover_unsigned_and_signed_extremes() {
    check(
        r#"module main;
fn main()->bool !{panic} {
    let max=340282366920938463463374607431768211455_u128;
    let negative=-1_i64;
    let too_big=256_u32;
    u8::wrapping_from(negative)==255_u8 &&
    i8::saturating_from(max)==127_i8 &&
    i128::wrapping_from(max)==-1_i128 &&
    (match u8::checked_from(too_big) { Option::None=>true, Option::Some(x)=>false, }) &&
    (match i128::checked_from(max) { Option::None=>true, Option::Some(x)=>false, })
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn runtime_float_policies_round_before_range_checks() {
    check(
        r#"module main;
fn main()->bool !{panic} {
    let a=2.5_f64; let b=-2.5_f32;
    let fractional=1.5_f64; let zero=-0.0_f64;
    let nan=0.0_f64/0.0_f64; let infinity=1.0_f64/0.0_f64;
    i8::round_from(a)==3_i8 && i8::round_from(b)==-3_i8 &&
    i8::trunc_from(b)==-2_i8 && i8::ceil_from(b)==-2_i8 && i8::floor_from(b)==-3_i8 &&
    i32::saturating_from(nan)==0_i32 && u8::saturating_from(infinity)==255_u8 &&
    (match i8::checked_from(fractional) { Option::None=>true, Option::Some(x)=>false, }) &&
    (match u8::checked_from(zero) { Option::Some(x)=>x==0_u8, Option::None=>false, })
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
    check(
        "module main; fn main()->i8 !{panic} { let x=127.5_f64; i8::round_from(x) }",
        Err(PanicPayload::Overflow),
    );
}

#[test]
fn float_destinations_round_without_panicking() {
    check(
        r#"module main; fn main()->bool !{} {
    let n=16777217_u32; let max=340282366920938463463374607431768211455_u128;
    let huge=1e300_f64;
    f32(n)==16777216.0_f32 && f32(max)==1.0_f32/0.0_f32 && f32(huge)==1.0_f32/0.0_f32
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn unicode_conversions_accept_only_scalar_values() {
    check(
        r#"module main; fn main()->bool !{panic} {
    let c='λ'; let surrogate=55296_u32; let last=1114111_u32;
    u32(c)==955_u32 &&
    (match char::checked_from(surrogate) { Option::None=>true, Option::Some(x)=>false, }) &&
    (match char::checked_from(last) { Option::Some(x)=>x=='\u{10ffff}', Option::None=>false, })
}"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn safe_constant_operands_agree_with_the_ssa_verifier() {
    check(
        "module main; const N:u32=5_u32; fn main()->u8 !{} { u8(N)+2_u8 }",
        Ok(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7,
        }),
    );
    check(
        "module main; fn main()->i64 !{} { -1_i64 }",
        Ok(RuntimeValue::Signed {
            width: IntegerWidth::W64,
            value: -1,
        }),
    );
    check(
        "module main; fn main()->u8 !{panic} { u8(256_u32) }",
        Err(PanicPayload::Overflow),
    );
    check(
        "module main; fn main()->u8 !{panic} { u8(panic(\"stop\")) }",
        Err(PanicPayload::Explicit("stop".into())),
    );
}

#[test]
fn conversion_constants_include_option_results_and_rounding() {
    check(
        r#"module main;
const C:Option<u8> = u8::checked_from(256_u32);
const R:i8 = i8::round_from(-2.5_f64);
fn main()->bool !{} { (match C { Option::None=>true, Option::Some(x)=>false, }) && R == -3_i8 }
"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn transparent_integer_aliases_keep_the_conversion_api() {
    check(
        "module main; type Byte=u8; fn main()->Byte !{panic} { let n=7_u32; Byte(n) }",
        Ok(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7,
        }),
    );
}

#[test]
fn rejected_conversions_have_the_intended_reason() {
    for (source, code) in [
        (
            "module main; fn main()->u8 !{} { let n=5_u32; u8(n) }",
            "E5001",
        ),
        (
            "module main; fn main()->usize !{} { let n=5_u64; usize(n) }",
            "E5001",
        ),
        (
            "module main; const N:u8=u8(256_u32); fn main()->u8 { N }",
            "K6103",
        ),
        (
            "module main; const N:i8=i8::trunc_from(0.0_f64/0.0_f64); fn main()->i8 { N }",
            "K6103",
        ),
        ("module main; fn main()->u8 !{panic} { u8(true) }", "T3001"),
        (
            "module main; fn main()->i32 !{} { i32::wrapping_from(1.5_f64) }",
            "T3001",
        ),
        (
            "module main; fn u32(x:u32)->u32 { x } fn main()->u32 { 1_u32 }",
            "N2002",
        ),
        ("module main; fn main()->u8 { let u32=7_u8; u32 }", "N2002"),
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let error = compile_source(source.as_bytes(), target)
                .err()
                .expect("invalid conversion accepted");
            assert!(error.contains(code), "{source}: {error}");
        }
    }
}

#[test]
fn conversion_operands_run_once_and_propagate_the_first_panic() {
    check(
        r#"module main;
fn bump(inout n:u32)->u32 !{panic} { n=n+1_u32; n }
fn main()->bool !{panic} { var n=0_u32; let value=u8(bump(inout n)); value==1_u8 && n==1_u32 }
"#,
        Ok(RuntimeValue::Bool(true)),
    );
    check(
        r#"module main; fn main()->u8 !{panic} { u8(1_u32/0_u32) }"#,
        Err(PanicPayload::DivideByZero),
    );
}

#[test]
fn reserved_value_names_have_standard_diagnostic_help_and_text_unit_stay_valid() {
    use anvl_elaborate::compile_source_with_admission_and_diagnostics;
    let source = b"module main; fn main()->u8 !{} { let u32=0_u8; 0_u8 }";
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
    let mut diagnostic = None;
    assert!(
        compile_source_with_admission_and_diagnostics(
            source,
            TargetPointerWidth::W64,
            &mut budget,
            &mut diagnostic
        )
        .is_err()
    );
    let diagnostic = diagnostic.unwrap();
    assert_eq!(diagnostic.code, "N2002");
    assert!(diagnostic.message.contains("Choose a distinct name"));
    assert!(diagnostic.message.contains("u32_1"));
    check(
        r#"module main; fn main()->bool !{} { let text="ok"; let unit=7_u8; let never=false; text::byte_len(text)==2_usize && unit==7_u8 && !never }"#,
        Ok(RuntimeValue::Bool(true)),
    );
}

#[test]
fn reserved_binding_diagnostics_point_after_leading_comments() {
    use anvl_elaborate::compile_source_with_admission_and_diagnostics;
    for declaration in [
        "fn /* binding */ u32()->u8 {0_u8} fn main()->u8 {0_u8}",
        "const /* binding */ u32:u8=0_u8; fn main()->u8 {0_u8}",
        "fn f(/* binding */ u32:u8)->u8 {0_u8} fn main()->u8 {0_u8}",
        "fn main()->u8 {let /* binding */ u32=0_u8;0_u8}",
        "fn main()->u8 {var /* binding */ u32=0_u8;0_u8}",
        "fn main()->u8 {match 0_u8 {/* binding */ u32=>0_u8,}}",
        "struct S {u32:u8,} fn main()->u8 {let s=S {u32:0_u8}; match s {S {/* binding */ u32}=>0_u8,}}",
        "fn main()->u8 {let /* binding */ // next line\n u32=0_u8;0_u8}",
    ] {
        let source = format!("module main;\n{declaration}");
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
            let diagnostic = diagnostic.expect("reserved binding diagnostic");
            assert_eq!(diagnostic.code, "N2002", "{source}");
            assert_eq!(diagnostic.offset, source.rfind("u32").unwrap(), "{source}");
            assert!(diagnostic.message.contains("u32_1"), "{source}");
        }
    }
}
