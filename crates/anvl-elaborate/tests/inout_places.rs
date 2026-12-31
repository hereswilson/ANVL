//! Focused tests for projected `inout` places (struct fields and array elements,
//! item 22 and Decision 0025 / LR12).
//! Expected answers are worked out by hand and verified across W32/W64 and both engines.
use anvl_elaborate::{
    CompilationDiagnostic, compile_modules_for_check_with_workers, compile_source_with_admission,
};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    SemanticObservation, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;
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

fn observe(source: &str, arguments: &[RuntimeValue]) -> Vec<SemanticObservation> {
    let mut observations = Vec::new();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget())
            .unwrap_or_else(|error| panic!("compile failed at {target:?}: {error:?}\n{source}"));
        let context = compiled.program.nominal_context().unwrap();
        let CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("expected function entry");
        };
        assert_eq!(arguments.len(), parameters.len());
        let values = arguments
            .iter()
            .zip(parameters)
            .map(|(value, parameter)| {
                ValidatedValue::from_untyped(
                    value.clone(),
                    parameter.ty.clone(),
                    context.clone(),
                    target,
                    &mut budget(),
                )
                .unwrap()
            })
            .collect();
        let input = MachineInput::from_typed(
            values,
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

fn diagnostic_code(source: &str) -> String {
    let mut diagnostic: Option<CompilationDiagnostic> = None;
    let result = compile_modules_for_check_with_workers(
        source.as_bytes(),
        &[],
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
fn lends_struct_fields_and_array_elements_including_disjoint_and_indirect_calls() {
    let report = include_str!("../../../examples/basics/app_feedback/reports/inout_field.anvl");
    for observation in observe(report, &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(2))));
    }

    let source = "module main;
struct Inner { count: u32, bonus: u32, }
struct State { inner: Inner, items: [u32; 3], }
fn swap_u32(inout a: u32, inout b: u32) !{} {
    let tmp = a;
    a = b;
    b = tmp;
}
fn add_ten(inout n: u32) -> u32 !{panic} {
    n = n + 10;
    n
}
fn next_index(inout k: usize) -> usize !{panic} {
    let out = k;
    k = k + 1;
    out
}
fn main() -> u32 !{panic} {
    var s = State { inner: Inner { count: 3, bonus: 7 }, items: [10, 20, 30] };
    swap_u32(inout s.inner.count, inout s.inner.bonus);
    swap_u32(inout s.items[0], inout s.items[2]);
    let f: fn(inout u32) -> u32 !{panic} = add_ten;
    var cursor = 1_usize;
    let r = f(inout s.items[next_index(inout cursor)]);
    // count=7, bonus=3, items=[30, 30, 10], r=30, cursor=2 (index evaluated once!)
    s.inner.count + s.inner.bonus + s.items[0] + s.items[1] + s.items[2] + r + u32(cursor)
}";
    // 7 + 3 + 30 + 30 + 10 + 30 + 2 = 112
    for observation in observe(source, &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(112))));
    }
}

#[test]
fn lends_copy_and_affine_fields_on_owned_records_including_sibling_reads() {
    let source = "module main;
struct Person { name: text, visits: u32, counts: [u32; 2], }
struct Pair { left: text, right: text, }
fn bump(inout n: u32) !{panic} { n = n + 1; }
fn append(inout s: text, suffix: text) !{alloc} {
    s = text::concat(s, suffix);
}
fn swap_text(inout a: text, inout b: text) !{} {
    let tmp = take a;
    a = take b;
    b = take tmp;
}
fn append_from(suffix: text, inout target: text) -> text !{alloc} {
    target = text::concat(target, suffix);
    text::concat(target, \"!\")
}
fn main() -> u32 !{alloc, panic} {
    var p = Person { name: text::concat(\"A\", \"da\"), visits: 4, counts: [1, 2] };
    bump(inout p.visits);
    bump(inout p.counts[1]);
    append(inout p.name, \"!\");
    var pair = Pair { left: text::concat(\"hi\", \"\"), right: text::concat(\"yo\", \"!\") };
    swap_text(inout pair.left, inout pair.right);
    let out = append_from(pair.right, inout pair.left);
    // p.name=\"Ada!\"(4), p.visits=5, p.counts=[1,3](4)
    // after swap: pair.left=\"yo!\", pair.right=\"hi\"
    // after append_from: pair.left=\"yo!hi\"(5), pair.right=\"hi\"(2), out=\"yo!hi!\"(6)
    // total: 4 + 5 + 1 + 3 + 5 + 2 + 6 = 26
    u32(text::byte_len(p.name) + text::byte_len(pair.left) + text::byte_len(pair.right) + text::byte_len(out))
        + p.visits + p.counts[0] + p.counts[1]
}";
    for observation in observe(source, &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(26))));
    }
}

#[test]
fn panic_inside_callee_preserves_projected_inout_updates() {
    let copy_source = "module main;
struct State { count: u32, items: [u32; 2], }
fn mutate_then_panic(inout a: u32, inout b: u32) -> u32 !{panic} {
    a = a + 50;
    b = b + 70;
    1 / 0
}
fn main(inout s: State) -> u32 !{panic} {
    mutate_then_panic(inout s.count, inout s.items[1])
}";
    let compiled = compile_source_with_admission(
        copy_source.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget(),
    )
    .unwrap();
    let context = compiled.program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(compiled.program.entry()).unwrap()
    else {
        panic!("expected entry");
    };
    let CanonicalType::Nominal { symbol, .. } = &parameters[0].ty else {
        panic!("expected State");
    };
    let state_def = context.declaration(symbol).unwrap().subject().clone();
    let initial = RuntimeValue::Record {
        definition: state_def.clone(),
        fields: Box::new([
            u32_val(5),
            RuntimeValue::Array(Box::new([u32_val(1), u32_val(2)])),
        ]),
    };
    let expected = RuntimeValue::Record {
        definition: state_def,
        fields: Box::new([
            u32_val(55),
            RuntimeValue::Array(Box::new([u32_val(1), u32_val(72)])),
        ]),
    };
    for observation in observe(copy_source, &[initial]) {
        assert_eq!(observation.inout_outputs(), std::slice::from_ref(&expected));
        assert!(matches!(
            observation.outcome(),
            Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::DivideByZero
        ));
    }

    let owned_source = "module main;
struct Person { name: text, visits: u32, }
fn mutate_then_panic(inout name: text, inout visits: u32) -> u32 !{alloc, panic} {
    name = text::concat(name, \"!\");
    visits = visits + 10;
    1 / 0
}
fn main(inout p: Person) -> u32 !{alloc, panic} {
    mutate_then_panic(inout p.name, inout p.visits)
}";
    let compiled = compile_source_with_admission(
        owned_source.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget(),
    )
    .unwrap();
    let context = compiled.program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(compiled.program.entry()).unwrap()
    else {
        panic!("expected entry");
    };
    let CanonicalType::Nominal { symbol, .. } = &parameters[0].ty else {
        panic!("expected Person");
    };
    let person_def = context.declaration(symbol).unwrap().subject().clone();
    let initial = RuntimeValue::Record {
        definition: person_def.clone(),
        fields: Box::new([RuntimeValue::Text("Ada".into()), u32_val(3)]),
    };
    let expected = RuntimeValue::Record {
        definition: person_def,
        fields: Box::new([RuntimeValue::Text("Ada!".into()), u32_val(13)]),
    };
    for observation in observe(owned_source, &[initial]) {
        assert_eq!(observation.inout_outputs(), std::slice::from_ref(&expected));
        assert!(matches!(
            observation.outcome(),
            Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::DivideByZero
        ));
    }
}

#[test]
fn pure_constant_index_inout_requires_no_panic_effect() {
    let source = "module main;
fn set_nine(inout x: u32) !{} { x = 9; }
fn main() -> u32 !{} {
    var items = [1_u32, 2_u32];
    set_nine(inout items[0_usize]);
    items[0_usize]
}";
    for observation in observe(source, &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(9))));
    }
}

#[test]
fn overlapping_projected_inout_places_remain_rejected() {
    assert_eq!(
        diagnostic_code(
            "module main; struct S { a: u32, b: u32, } fn f(inout x: u32, inout y: u32) !{} {} fn main() -> u32 { var s = S { a: 1, b: 2 }; f(inout s.a, inout s.a); 0 }"
        ),
        "O4004"
    );
    assert_eq!(
        diagnostic_code(
            "module main; fn f(inout x: u32, inout y: u32) !{} {} fn main(i: usize, j: usize) -> u32 !{panic} { var a = [1_u32, 2_u32]; f(inout a[i], inout a[j]); 0 }"
        ),
        "O4004"
    );
}

#[test]
fn handles_owned_indexed_panic_mixed_fields_affine_return_and_lent_once_policy() {
    // 1. Callee returning affine text while mutating indexed inout place (checked and unchecked)
    //    plus mixing affine field and Copy indexed field of the same owned record in one call.
    let source = "module main;
struct Holder { name: text, counts: [u32; 2], }
fn make_and_set(inout slot: u32) -> text !{alloc} {
    slot = 9;
    text::concat(\"ok\", \"!\")
}
fn mix_and_make(inout name: text, inout count: u32) -> text !{alloc, panic} {
    name = text::concat(name, \"*\");
    count = count + 5;
    text::concat(name, \"!\")
}
fn main() -> u32 !{alloc, panic} {
    var items = [1_u32, 2_u32];
    let a = make_and_set(inout items[0_usize]);
    var h = Holder { name: text::concat(\"A\", \"da\"), counts: [3, 4] };
    let b = mix_and_make(inout h.name, inout h.counts[1]);
    // items=[9,2], a=\"ok!\"(3), h.name=\"Ada*\"(4), h.counts=[3,9](12), b=\"Ada*!\"(5)
    // 9 + 2 + 3 + 4 + 3 + 9 + 5 = 35
    items[0] + items[1] + h.counts[0] + h.counts[1]
        + u32(text::byte_len(a) + text::byte_len(h.name) + text::byte_len(b))
}";
    for observation in observe(source, &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(35))));
    }

    // 2. Panic inside callee after mutating indexed Copy field on an owned record,
    //    tested under both Legacy and LentOnceV3 reference cost policies.
    let panic_owned_idx = "module main;
struct Holder { name: text, counts: [u32; 2], }
fn bump_then_panic(inout n: u32) -> u32 !{panic} {
    n = n + 40;
    1 / 0
}
fn main(inout h: Holder) -> u32 !{panic} {
    bump_then_panic(inout h.counts[1])
}";
    let compiled = compile_source_with_admission(
        panic_owned_idx.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget(),
    )
    .unwrap();
    let context = compiled.program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(compiled.program.entry()).unwrap()
    else {
        panic!("expected entry");
    };
    let CanonicalType::Nominal { symbol, .. } = &parameters[0].ty else {
        panic!("expected Holder");
    };
    let holder_def = context.declaration(symbol).unwrap().subject().clone();
    let initial = RuntimeValue::Record {
        definition: holder_def.clone(),
        fields: Box::new([
            RuntimeValue::Text("Ada".into()),
            RuntimeValue::Array(Box::new([u32_val(1), u32_val(2)])),
        ]),
    };
    let expected = RuntimeValue::Record {
        definition: holder_def,
        fields: Box::new([
            RuntimeValue::Text("Ada".into()),
            RuntimeValue::Array(Box::new([u32_val(1), u32_val(42)])),
        ]),
    };
    for observation in observe(panic_owned_idx, std::slice::from_ref(&initial)) {
        assert_eq!(observation.inout_outputs(), std::slice::from_ref(&expected));
        assert!(matches!(
            observation.outcome(),
            Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::DivideByZero
        ));
    }
    // Also verify ReferenceCostPolicy::LentOnceV3 directly on the reference engine.
    let input = MachineInput::from_typed(
        vec![
            ValidatedValue::from_untyped(
                initial,
                parameters[0].ty.clone(),
                context.clone(),
                TargetPointerWidth::W64,
                &mut budget(),
            )
            .unwrap(),
        ],
        [],
        [],
        MachineLimits::generous(),
        context,
        compiled.program.entry(),
        TargetPointerWidth::W64,
        &mut budget(),
    )
    .unwrap()
    .with_sufficient_resources();
    let lent_once = Interpreter::new_with_admitted_input(&compiled.graph, input)
        .unwrap()
        .with_cost_policy(anvl_runtime::ReferenceCostPolicy::LentOnceV3)
        .run()
        .semantic_observation();
    assert_eq!(lent_once.inout_outputs(), std::slice::from_ref(&expected));
    assert!(matches!(
        lent_once.outcome(),
        Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::DivideByZero
    ));
}
