//! Focused tests for `let` and `var` pattern destructuring (item 18).
//! Expected answers are worked out by hand and verified on both engines and pointer widths.
use anvl_elaborate::{
    CompilationDiagnostic, ModuleSource, compile_modules_for_check_with_workers,
    compile_source_with_admission,
};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    SemanticObservation, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use std::num::NonZeroUsize;

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}

fn u32_val(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W32,
        value,
    }
}

fn observe(source: &str) -> Vec<SemanticObservation> {
    let mut observations = Vec::new();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget())
            .unwrap_or_else(|error| panic!("compile failed at {target:?}: {error:?}\n{source}"));
        let context = compiled.program.nominal_context().unwrap();
        let input = MachineInput::from_typed(
            Vec::new(),
            [],
            [],
            MachineLimits::generous(),
            context,
            compiled.program.entry(),
            target,
            &mut budget(),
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
        assert_eq!(
            reference, ssa,
            "engine disagreement at {target:?}\n{source}"
        );
        assert!(
            reference.complete(),
            "incomplete at {target:?}: {reference:?}"
        );
        assert!(reference.invalid().is_none());
        assert!(reference.limit().is_none());
        observations.extend([reference, ssa]);
    }
    observations
}

fn diagnostic_code(source: &str, modules: &[ModuleSource<'_>]) -> String {
    let mut diagnostic: Option<CompilationDiagnostic> = None;
    let result = compile_modules_for_check_with_workers(
        source.as_bytes(),
        modules,
        TargetPointerWidth::W64,
        &mut budget(),
        &mut diagnostic,
        NonZeroUsize::MIN,
    );
    assert!(result.is_err(), "expected rejection for:\n{source}");
    diagnostic
        .unwrap_or_else(|| panic!("expected structured diagnostic for:\n{source}"))
        .code
        .to_string()
}

#[test]
fn destructures_tuples_records_and_nested_patterns() {
    let source = "module main;
struct Point { x: u32, y: u32, }
enum Single { Only(u32), }
fn pair(n: u32) -> (u32, u32) !{panic} { (n + 1, n * 10) }
fn main() -> u32 !{panic} {
    let (first, second) = pair(3_u32);
    let ((a, _), Point { /* comment */ x, y: py }) = ((10_u32, 99_u32), Point { x: 7, y: 2 });
    let Point { x: only_x, .. } = Point { x: 5, y: 999 };
    let () = ();
    let Single::Only(one) = Single::Only(6_u32);
    let (typed, inferred): (u32, _) = (4, 8_u8);
    first + second + a + x + py + only_x + one + typed + u32(inferred)
}";
    // 4 + 30 + 10 + 7 + 2 + 5 + 6 + 4 + 8 = 76
    for observation in observe(source) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(76))));
    }
}

#[test]
fn destructures_mutable_var_patterns_including_write_only_and_inout() {
    let source = "module main;
struct Boxed { arr: [u32; 2], n: u32, }
fn bump(inout v: u32) !{panic} { v = v + 5; }
fn main() -> u32 !{panic} {
    var (a, b) = (10_u32, 20_u32);
    a = 100;
    bump(inout b);
    var (write_only, kept) = (1_u32, 3_u32);
    write_only = 99;
    let orig = Boxed { arr: [2, 4], n: 6 };
    var Boxed { arr, n } = orig;
    arr[0] = 50;
    var (arr_only, tag) = ([7_u32, 8], 9_u32);
    arr_only[1] = 77;
    // a=100, b=25, kept=3, orig.arr[0]=2, arr[0]=50, n=6, tag=9 -> 195
    a + b + kept + orig.arr[0] + arr[0] + n + tag
}";
    for observation in observe(source) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(195))));
    }
}

#[test]
fn destructures_affine_values_with_take_var_and_wildcard_drop() {
    let source = "module main;
struct Pair { left: text, right: text, }
fn main() -> u32 !{alloc, panic} {
    let p = Pair { left: text::concat(\"hi\", \"!\"), right: text::concat(\"ab\", \"cd\") };
    let Pair { left, right } = take p;
    let (kept, _) = (take left, take right);
    var (mut_a, mut_b) = (take kept, text::concat(\"x\", \"y\"));
    mut_a = text::concat(\"hello\", \" world\");
    var (write_only, tail) = (text::concat(\"drop\", \"me\"), text::concat(\"o\", \"k\"));
    write_only = text::concat(\"replaced\", \"!\");
    // len(\"hello world\")=11, len(\"xy\")=2, len(\"ok\")=2 -> 15
    u32(text::byte_len(mut_a) + text::byte_len(mut_b) + text::byte_len(tail))
}";
    for observation in observe(source) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(15))));
    }
}

#[test]
fn destructuring_rejects_refutable_duplicate_missing_take_and_private_fields() {
    assert_eq!(
        diagnostic_code(
            "module main; fn main() -> u32 { let Option::Some(x) = Option::Some(1_u32); x }",
            &[]
        ),
        "T3020"
    );
    assert_eq!(
        diagnostic_code(
            "module main; fn main() -> u32 { let 1_u32 = 1_u32; 0 }",
            &[]
        ),
        "T3020"
    );
    assert_eq!(
        diagnostic_code(
            "module main; fn main() -> u32 { let (a, a) = (1_u32, 2_u32); a }",
            &[]
        ),
        "N2002"
    );
    assert_eq!(
        diagnostic_code(
            "module main; fn main() -> u32 { let a = 1_u32; let (a, b) = (2_u32, 3_u32); b }",
            &[]
        ),
        "N2002"
    );
    assert_eq!(
        diagnostic_code(
            "module main; fn main() -> u32 !{alloc} { let pair = (text::concat(\"a\", \"b\"), 1_u32); let (s, n) = pair; n }",
            &[]
        ),
        "O4002"
    );
    assert_eq!(
        diagnostic_code(
            "module main; fn main() -> u32 { let (a, b) = (1_u32, 2_u32); a = 3; a + b }",
            &[]
        ),
        "O4007"
    );
    let secret = ModuleSource {
        path: "secret",
        bytes: b"module secret; pub struct Secret { pub open: u32, hidden: u32, } pub fn make() -> Secret !{} { Secret { open: 1, hidden: 2 } }",
    };
    assert_eq!(
        diagnostic_code(
            "module main; use secret::{Secret, make}; fn main() -> u32 { let Secret { open, hidden } = make(); open + hidden }",
            &[secret]
        ),
        "N2005"
    );
}

#[test]
fn destructuring_works_in_branches_loops_generics_and_diverging_rhs() {
    let source = "module main;
struct Pair<A, B> { left: A, right: B, }
fn early(flag: bool) -> u32 !{panic} {
    let (a, b): (u32, u32) = if flag { return 42; } else { (10, 20) };
    a + b
}
fn main() -> u32 !{alloc, panic} {
    var total = 0_u32;
    for i in 0..4_u32 {
        let Pair { left, right }: Pair<_, _> = Pair { left: i, right: i * 2 };
        let (x, _) = if i == 2 {
            var (tmp, s) = (left + right, text::concat(\"a\", \"b\"));
            tmp = tmp + 10;
            (tmp, take s)
        } else {
            (left + right, text::concat(\"c\", \"d\"))
        };
        total = total + x;
    };
    // loop: i=0 -> 0, i=1 -> 3, i=2 -> 16, i=3 -> 9 => sum = 28
    // early(true)=42, early(false)=30 => 28 + 42 + 30 = 100
    total + early(true) + early(false)
}";
    for observation in observe(source) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(100))));
    }

    let let_tuple = include_str!("../../../examples/basics/app_feedback/reports/let_tuple.anvl");
    for observation in observe(let_tuple) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(3))));
    }
}
