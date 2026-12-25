use anvl_elaborate::compile_source_with_admission;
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
        .unwrap()
        .with_sufficient_resources();
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(reference, ssa);
        assert!(reference.complete(), "{reference:?}");
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(expected.clone()))
        );
    }
}

#[test]
fn propagation_succeeds_or_returns_before_later_mutation() {
    for (input, expected) in [("Option::Some(true)", true), ("Option::None", false)] {
        let source = format!(
            "module main; fn pass(inout n:u8, value:Option<bool>) -> Option<bool> !{{panic}} {{ n=n+1_u8; let v=value?; n=n+10_u8; Option::Some(v) }} fn main() -> bool !{{panic}} {{ var n=0_u8; let got=pass(inout n, {input}); match got {{ Option::Some(v) => v && n==11_u8, Option::None => n!=1_u8, }} }}"
        );
        check(&source, RuntimeValue::Bool(expected));
    }
    for (input, expected) in [("Result::Ok(true)", true), ("Result::Err(7_u8)", true)] {
        let source = format!(
            "module main; fn pass(inout n:u8, value:Result<bool,u8>) -> Result<bool,u8> !{{panic}} {{ n=n+1_u8; let v=value?; n=n+10_u8; Result::Ok(v) }} fn main() -> bool !{{panic}} {{ var n=0_u8; match pass(inout n, {input}) {{ Result::Ok(v) => v && n==11_u8, Result::Err(e) => e==7_u8 && n==1_u8, }} }}"
        );
        check(&source, RuntimeValue::Bool(expected));
    }
}

#[test]
fn propagation_handles_calls_and_nested_payloads() {
    check(
        "module main; fn get()->Option<Option<bool>> !{} { Option::Some(Option::Some(true)) } fn pass()->Option<bool> !{} { let v=get()??; Option::Some(v) } fn main()->bool !{} { match pass() { Option::Some(v)=>v, Option::None=>false, } }",
        RuntimeValue::Bool(true),
    );
    check(
        "module main; fn fail()->Result<bool,u8> !{} { Result::Err(7_u8) } fn pass()->Result<u32,u8> !{} { let v=fail()?; Result::Ok(42_u32) } fn main()->bool !{} { match pass() { Result::Ok(_)=>false, Result::Err(e)=>e==7_u8, } }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn propagation_retypes_success_with_a_live_affine_parameter() {
    for (input, ok, err) in [
        ("Result::Ok(true)", "n==42_u32", "false"),
        ("Result::Err(7_u8)", "false", "e==7_u8"),
    ] {
        let source = format!(
            "module main;
             fn pass(src:text, value:Result<bool,u8>) -> Result<u32,u8> {{
                 let v=value?;
                 Result::Ok(if v {{42_u32}} else {{0_u32}})
             }}
             fn main() -> bool {{
                 match pass(\"abc\", {input}) {{
                     Result::Ok(n) => {ok}, Result::Err(e) => {err},
                 }}
             }}"
        );
        check(&source, RuntimeValue::Bool(true));
    }
}

// `text` is not Copy, so `?` must move it exactly once on each path (ERR-005).
const OWNED: &str = "module main;
struct Row { id: u8, name: text, }
fn some(n: u8) -> Option<text> { if n == 0_u8 { Option::None } else { Option::Some(\"v\") } }
fn res(n: u8) -> Result<text, text> { if n == 0_u8 { Result::Err(\"bad\") } else { Result::Ok(\"ok\") } }
fn small(n: u8) -> Result<u8, text> { if n == 0_u8 { Result::Err(\"small\") } else { Result::Ok(n) } }
fn nest(n: u8) -> Option<Option<text>> {
    if n == 0_u8 { Option::None } else { if n == 1_u8 { Option::Some(Option::None) } else { Option::Some(Option::Some(\"in\")) } }
}
fn row(n: u8) -> Result<Row, text> { if n == 0_u8 { Result::Err(\"no row\") } else { Result::Ok(Row { id: n, name: \"ann\" }) } }
fn show(take r: Result<text, text>) -> text { match take r { Result::Ok(v) => take v, Result::Err(e) => take e, } }
fn seen(take o: Option<text>) -> text { match take o { Option::Some(v) => take v, Option::None => \"none\", } }

fn same_option(n: u8) -> Option<text> { let v = some(n)?; Option::Some(text::concat(v, \"!\")) }
fn new_option(n: u8) -> Option<usize> { let v = some(n)?; Option::Some(text::byte_len(v)) }
fn same_result(n: u8) -> Result<text, text> { let v = res(n)?; Result::Ok(text::concat(v, \"!\")) }
fn new_success(n: u8) -> Result<usize, text> { let v = res(n)?; Result::Ok(text::byte_len(v)) }
fn copy_success(n: u8) -> Result<text, text> { let k = small(n)?; if k == 7_u8 { Result::Ok(\"seven\") } else { Result::Ok(\"other\") } }
fn beside_a_live_value(n: u8) -> Result<text, text> { let a = text::concat(\"x\", \"y\"); let b = res(n)?; Result::Ok(text::concat(a, b)) }
fn two_operands(n: u8, m: u8) -> Result<text, text> { Result::Ok(text::concat(res(n)?, res(m)?)) }
fn named(take r: Result<text, text>) -> Result<text, text> { let v = (take r)?; Result::Ok(take v) }
fn step(i: u8, stop: u8) -> Result<text, text> { if i == stop { Result::Err(\"stopped\") } else { Result::Ok(\"ab\") } }
fn in_a_loop(stop: u8) -> Result<text, text> !{alloc, panic} {
    var out = \"\";
    var i = 0_u8;
    while i < 3_u8 { out = text::concat(out, step(i, stop)?); i = i + 1_u8; };
    Result::Ok(take out)
}
fn twice(n: u8) -> Option<text> { let v = nest(n)??; Option::Some(take v) }
fn from_a_record(n: u8) -> Result<text, text> { let r = row(n)?; match take r { Row { id: _, name } => Result::Ok(take name), } }
fn unused(n: u8) -> Option<u8> { let v = some(n)?; Option::Some(5_u8) }
fn counted(inout n: u8, k: u8) -> Result<text, text> !{panic} { n = n + 1_u8; let v = res(k)?; n = n + 10_u8; Result::Ok(take v) }
";

#[test]
fn propagation_moves_an_owned_payload_exactly_once() {
    for (call, expected) in [
        ("seen(same_option(1_u8))", "v!"),
        ("seen(same_option(0_u8))", "none"),
        ("show(same_result(1_u8))", "ok!"),
        ("show(same_result(0_u8))", "bad"),
        ("show(copy_success(7_u8))", "seven"),
        ("show(copy_success(0_u8))", "small"),
        ("show(beside_a_live_value(1_u8))", "xyok"),
        ("show(beside_a_live_value(0_u8))", "bad"),
        ("show(two_operands(1_u8, 1_u8))", "okok"),
        ("show(two_operands(1_u8, 0_u8))", "bad"),
        ("show(two_operands(0_u8, 1_u8))", "bad"),
        ("show(named(Result::Ok(\"moved\")))", "moved"),
        ("show(named(Result::Err(\"kept\")))", "kept"),
        ("show(in_a_loop(9_u8))", "ababab"),
        ("show(in_a_loop(2_u8))", "stopped"),
        ("seen(twice(2_u8))", "in"),
        ("seen(twice(1_u8))", "none"),
        ("seen(twice(0_u8))", "none"),
        ("show(from_a_record(3_u8))", "ann"),
        ("show(from_a_record(0_u8))", "no row"),
    ] {
        check(
            &format!("{OWNED}fn main() -> text !{{alloc, panic}} {{ {call} }}"),
            RuntimeValue::Text(expected.into()),
        );
    }
}

#[test]
fn propagation_changes_the_success_type_of_an_owned_operand() {
    for (body, expected) in [
        // "v" is one byte and "ok" is two.
        (
            "match new_option(1_u8) { Option::Some(n) => n == 1_usize, Option::None => false, }",
            true,
        ),
        (
            "match new_option(0_u8) { Option::Some(_) => false, Option::None => true, }",
            true,
        ),
        (
            "match new_success(1_u8) { Result::Ok(n) => n == 2_usize, Result::Err(_) => false, }",
            true,
        ),
        (
            "match new_success(0_u8) { Result::Ok(_) => false, Result::Err(e) => e == \"bad\", }",
            true,
        ),
        // The payload is dropped here, not returned.
        (
            "match unused(1_u8) { Option::Some(n) => n == 5_u8, Option::None => false, }",
            true,
        ),
        (
            "match unused(0_u8) { Option::Some(_) => false, Option::None => true, }",
            true,
        ),
        // The failure returns after the first change to `n`, before the second.
        (
            "var n = 0_u8; let r = counted(inout n, 1_u8); let s = show(take r); n == 11_u8 && s == \"ok\"",
            true,
        ),
        (
            "var n = 0_u8; let r = counted(inout n, 0_u8); let s = show(take r); n == 1_u8 && s == \"bad\"",
            true,
        ),
    ] {
        check(
            &format!("{OWNED}fn main() -> bool !{{alloc, panic}} {{ {body} }}"),
            RuntimeValue::Bool(expected),
        );
    }
}

#[test]
fn a_named_owned_operand_still_needs_take() {
    // Allowing this would leave `r` usable after its text moved out.
    let error = anvl_elaborate::compile_source(
        b"module main; fn f(take r: Result<text, u8>) -> Result<text, u8> { let v = r?; Result::Ok(take v) } fn main() -> bool { match f(Result::Err(1_u8)) { Result::Ok(_) => false, Result::Err(_) => true, } }",
        TargetPointerWidth::W64,
    )
    .err()
    .unwrap();
    assert!(error.contains("O4002"), "{error}");
}

#[test]
fn propagation_requires_the_same_family_and_exact_error_type() {
    for source in [
        "module main; fn main()->Option<bool> !{} { let v: Result<bool,u8> = Result::Err(7_u8); Option::Some(v?) }",
        "module main; fn main()->Result<bool,u32> !{} { let v: Result<bool,u8> = Result::Err(7_u8); Result::Ok(v?) }",
        "module main; fn main()->bool !{} { let v=Option::Some(true); v? }",
    ] {
        let error = anvl_elaborate::compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains("T3001"), "{error}");
    }
}
