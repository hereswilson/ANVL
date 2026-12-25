//! EXP-007: `for i in start..end { body }`.
use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    SemanticObservation, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

/// Run a program without arguments in both interpreters, on both pointer widths.
fn observe(source: &str) -> [SemanticObservation; 2] {
    [TargetPointerWidth::W32, TargetPointerWidth::W64].map(|target| {
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(1_000_000, 100_000, 128).unwrap());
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
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(direct, ssa, "{source}");
        assert!(direct.complete(), "{source}: {direct:?}");
        direct
    })
}

/// What the program returns, which must not depend on the pointer width.
fn answer(source: &str) -> String {
    let [narrow, wide] = observe(source).map(|observed| match observed.outcome() {
        Some(Outcome::Return(RuntimeValue::Text(value))) => value.to_string(),
        Some(Outcome::Return(RuntimeValue::Unsigned { value, .. })) => value.to_string(),
        Some(Outcome::Return(RuntimeValue::Signed { value, .. })) => value.to_string(),
        other => panic!("{source}: {other:?}"),
    });
    assert_eq!(narrow, wide, "{source}");
    wide
}

fn number(body: &str) -> u128 {
    let source = format!("module main; fn main() -> u32 !{{panic}} {{ {body} }}");
    answer(&source).parse().unwrap()
}

#[test]
fn the_body_runs_once_for_each_number_below_the_end() {
    let digits = "var s = 0_u32; for i in RANGE { s = s * 10 + i; }; s";
    for (range, expected) in [
        ("1..4_u32", 123),
        ("1_u32..4", 123),
        ("1_u32..4_u32", 123),
        ("4..5_u32", 4),
        ("4..4_u32", 0),
        ("4..1_u32", 0),
        ("1 + 1_u32..2_u32 * 2", 23),
    ] {
        assert_eq!(number(&digits.replace("RANGE", range)), expected, "{range}");
    }
    assert_eq!(
        number("var n = 0_u32; for _ in 0..3 { for _ in 0..4 { n = n + 1; }; }; n"),
        12
    );
}

#[test]
fn counting_reaches_the_last_number_of_every_type_without_overflow() {
    for (ty, last, end) in [
        ("i8", "126", i8::MAX.to_string()),
        ("i16", "32766", i16::MAX.to_string()),
        ("i32", "2147483646", i32::MAX.to_string()),
        ("i64", "9223372036854775806", i64::MAX.to_string()),
        (
            "i128",
            "170141183460469231731687303715884105726",
            i128::MAX.to_string(),
        ),
        ("u8", "254", u8::MAX.to_string()),
        ("u16", "65534", u16::MAX.to_string()),
        ("u32", "4294967294", u32::MAX.to_string()),
        ("u64", "18446744073709551614", u64::MAX.to_string()),
        (
            "u128",
            "340282366920938463463374607431768211454",
            u128::MAX.to_string(),
        ),
        // The narrower of the two pointer widths decides what fits.
        ("usize", "4294967294", u32::MAX.to_string()),
    ] {
        // No `panic` in the signature: the loop itself cannot fail.
        let source = format!(
            "module main; fn main() -> {ty} !{{}} {{ var seen = 0_{ty}; for i in {last}_{ty}..{end}_{ty} {{ seen = i; }}; seen }}"
        );
        assert_eq!(answer(&source), last, "{ty}");
    }
    let signed = "module main; fn main() -> i8 !{panic} { var s = 0_i8; for i in i8::MIN..-125_i8 { s = s + (i + 125_i8); }; for i in -2_i8..2 { s = s * 2 + i; }; s }";
    // -3 - 2 - 1 = -6, then -14, -29, -58, -115.
    assert_eq!(answer(signed), "-115");
}

#[test]
fn both_ends_are_worked_out_once_and_in_order() {
    let source = "module main;
        fn log(inout seen: text, name: text, value: u32) -> u32 !{alloc} { seen = text::concat(seen, name); value }
        fn main() -> text !{alloc, panic} {
            var seen = \"\";
            for i in log(inout seen, \"a\", 1_u32)..log(inout seen, \"b\", 4_u32) {
                seen = text::concat(seen, if i == 2_u32 { \"two\" } else { \".\" });
            };
            take seen
        }";
    assert_eq!(answer(source), "ab.two.");
    // Changing what the end was read from changes nothing.
    assert_eq!(
        number(
            "var n = 3_u32; var passes = 0_u32; for i in 0..n { n = n + 10; passes = passes + 1; }; passes * 100 + n"
        ),
        333
    );
}

#[test]
fn control_flow_leaves_or_goes_on_with_the_next_number() {
    for (body, expected) in [
        (
            "var s = 0_u32; for i in 0..100_u32 { if i % 2 == 0_u32 { continue; }; if i > 9 { break; }; s = s * 10 + i; }; s",
            13579,
        ),
        // `break` and `continue` belong to the loop around them.
        (
            "var s = 0_u32; for i in 1..4_u32 { for j in i..4 { if j == 3_u32 && i == 2_u32 { break; }; s = s * 10 + i * j; }; }; s",
            12349,
        ),
        (
            "var s = 0_u32; for i in 0..3_u32 { var n = 0_u32; while true { n = n + 1; if n < 3 { continue; }; break; }; s = s * 10 + n + i; }; s",
            345,
        ),
        (
            "for i in 0..9_u32 { for j in 0..9_u32 { if i * j == 12 { return i * 10 + j; }; }; }; 0",
            26,
        ),
        // A `break` in either end leaves the loop outside.
        (
            "var s = 1_u32; loop { for i in 0..(if s == 1 { break; } else { 3_u32 }) { s = 9; }; }; s",
            1,
        ),
        (
            "var s = 1_u32; loop { while { if s == 1 { break; }; true } { s = 9; }; }; s",
            1,
        ),
    ] {
        assert_eq!(number(body), expected, "{body}");
    }
    let panics = "module main; fn main() -> u8 !{panic} { var s = 200_u8; for i in 0..100_u8 { s = s + i; }; s }";
    for observed in observe(panics) {
        assert!(matches!(observed.outcome(), Some(Outcome::Panic(info))
            if info.payload() == &PanicPayload::Overflow));
    }
}

#[test]
fn owned_values_survive_every_way_through_a_loop() {
    for (body, expected) in [
        (
            "var t = text::clone(\"-\"); for i in 0..4 { t = text::concat(t, \"x\"); }; take t",
            "-xxxx",
        ),
        (
            "var t = text::clone(\"a\"); for i in 0..4 { let u = take t; if i == 2 { t = text::concat(u, \"!\"); break; }; t = text::concat(u, \"b\"); }; take t",
            "abb!",
        ),
        // Made anew in each pass, and dropped on each way out of it.
        (
            "var t = \"\"; for i in 0..5 { let word = text::clone(\"w\"); if i == 1 { continue; }; if i == 3 { break; }; t = text::concat(t, word); }; take t",
            "ww",
        ),
        (
            "for i in 0..5 { let word = text::clone(\"early\"); if i == 2 { return take word; }; }; text::clone(\"late\")",
            "early",
        ),
        // Taken before the loop and filled only inside it.
        (
            "var t = text::clone(\"a\"); let kept = take t; t = \"\"; for i in 0..3 { t = text::concat(t, kept); }; take t",
            "aaa",
        ),
    ] {
        let source = format!("module main; fn main() -> text !{{alloc, panic}} {{ {body} }}");
        assert_eq!(answer(&source), expected, "{body}");
    }
}

#[test]
fn the_counter_is_new_in_each_pass_and_belongs_to_the_body() {
    // Changing a copy of it does not move the count.
    let source = "module main; fn bump(inout n: u32) !{panic} { n = n + 100; }
        fn main() -> u32 !{panic} { var s = 0_u32; for i in 0..3_u32 { var x = i; bump(inout x); s = s + x + i; }; for i in 5..7_u32 { s = s * 10 + i; }; let i = s; i }";
    // 100 + 0, 101 + 1 and 102 + 2 make 306. Then come the digits 5 and 6.
    assert_eq!(answer(source), "30656");
    for (body, code) in [
        ("for i in 0..3_u32 { i = 5; }; 1", "O4007"),
        ("for i in 0..3_u32 { }; i", "N2001"),
        ("let i = 1_u32; for i in 0..3_u32 { }; i", "N2002"),
        ("for i in 0..3_u32 { let i = 2_u32; }; 1", "N2002"),
        ("for i in 0..i { }; 1", "N2001"),
        ("for u8 in 0..3 { }; 1", "N2002"),
        ("for i in 0..3 { break 1_u32; }; 1", "T3001"),
        ("for i in 0..3 { 1_u32 }; 1", "T3001"),
        ("for i in 0..3 { }", "T3001"),
        ("for i in 0..3 1", "P1101"),
    ] {
        let source = format!("module main; fn main() -> u32 !{{panic}} {{ {body} }}");
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let error = compile_source(source.as_bytes(), target).err();
            let error = error.unwrap_or_else(|| panic!("{body} was accepted"));
            assert!(error.contains(code), "{body}: {error}");
        }
    }
}
