//! Focused tests for mutating fields (and Copy array elements) on owned records (item 17).
//! Expected answers are hand-worked and compared across W32/W64 and both engines.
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
fn mutates_copy_and_affine_fields_on_owned_records() {
    let report =
        include_str!("../../../examples/basics/app_feedback/reports/set_field_beside_text.anvl");
    for observation in observe(report, &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(2))));
    }

    let source = "module main;
struct Person { name: text, visits: u32, tag: text, }
struct Single { label: text, }
fn main() -> u32 !{alloc, panic} {
    var p = Person { name: text::concat(\"A\", \"da\"), visits: 1, tag: text::concat(\"v\", \"1\") };
    p.visits = p.visits + 4;
    p.name = text::concat(p.name, \" Lovelace\");
    var s = Single { label: text::concat(\"old\", \"!\") };
    s.label = text::concat(s.label, \"new\");
    // visits=5, len(\"Ada Lovelace\")=12, len(\"v1\")=2, len(\"old!new\")=7 -> 26
    p.visits + u32(text::byte_len(p.name) + text::byte_len(p.tag) + text::byte_len(s.label))
}";
    for observation in observe(source, &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(26))));
    }
}

#[test]
fn mutates_nested_owned_and_generic_records_including_inout_and_copy_arrays() {
    let source = "module main;
struct Stats { hits: u32, misses: u32, }
struct Entry<T> { label: text, stats: Stats, item: T, }
struct Holder { name: text, counts: [u32; 3], }
fn set_item<T>(inout entry: Entry<T>, take value: T) !{panic} {
    entry.stats.hits = entry.stats.hits + 1;
    entry.item = take value;
}
fn main() -> u32 !{alloc, panic} {
    var entry: Entry<text> = Entry {
        label: text::concat(\"k\", \"ey\"),
        stats: Stats { hits: 2, misses: 3 },
        item: text::concat(\"a\", \"b\"),
    };
    set_item(inout entry, text::concat(\"hello\", \"!\"));
    var holder = Holder { name: text::concat(\"h\", \"1\"), counts: [10, 20, 30] };
    holder.counts[1] = holder.counts[0] + 5;
    // label=3, hits=3, misses=3, item=6, name=2, counts[0]=10, counts[1]=15, counts[2]=30 -> 72
    u32(text::byte_len(entry.label) + text::byte_len(entry.item) + text::byte_len(holder.name))
        + entry.stats.hits + entry.stats.misses
        + holder.counts[0] + holder.counts[1] + holder.counts[2]
}";
    for observation in observe(source, &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(72))));
    }
}

#[test]
fn panic_during_rhs_or_index_leaves_owned_record_intact() {
    let source = "module main;
struct Holder { name: text, visits: u32, counts: [u32; 2], }
fn boom(n: u32) -> u32 !{panic} { n / 0 }
fn main(inout h: Holder, mode: u32) -> u32 !{panic} {
    if mode == 0 {
        h.visits = boom(1);
    } else {
        h.counts[2] = 99;
    };
    h.visits
}";
    for mode in [0_u128, 1_u128] {
        let compiled = compile_source_with_admission(
            source.as_bytes(),
            TargetPointerWidth::W64,
            &mut budget(),
        )
        .unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("expected function entry");
        };
        let CanonicalType::Nominal { symbol, .. } = &parameters[0].ty else {
            panic!("expected Holder parameter");
        };
        let definition = context.declaration(symbol).unwrap().subject().clone();
        let initial = RuntimeValue::Record {
            definition,
            fields: Box::new([
                RuntimeValue::Text("Ada".into()),
                u32_val(7),
                RuntimeValue::Array(Box::new([u32_val(1), u32_val(2)])),
            ]),
        };
        for observation in observe(source, &[initial.clone(), u32_val(mode)]) {
            assert_eq!(observation.inout_outputs(), std::slice::from_ref(&initial));
            let expected_panic = if mode == 0 {
                PanicPayload::DivideByZero
            } else {
                PanicPayload::Bounds
            };
            assert!(matches!(
                observation.outcome(),
                Some(Outcome::Panic(info)) if info.payload() == &expected_panic
            ));
        }
    }
}

#[test]
fn owned_field_mutation_preserves_ownership_diagnostics() {
    // Missing `take` when moving affine variable into a field.
    assert_eq!(
        diagnostic_code(
            "module main; struct P { name: text, } fn main() -> u32 !{alloc} { var p = P { name: \"a\" }; let other = text::concat(\"b\", \"c\"); p.name = other; 0 }"
        ),
        "O4002"
    );
    // Writing field on immutable `let` owned record.
    assert_eq!(
        diagnostic_code(
            "module main; struct P { name: text, visits: u32, } fn main() -> u32 { let p = P { name: \"a\", visits: 1 }; p.visits = 2; p.visits }"
        ),
        "O4007"
    );
    // Writing field after `take` moved the record out.
    assert_eq!(
        diagnostic_code(
            "module main; struct P { name: text, visits: u32, } fn main() -> u32 { var p = P { name: \"a\", visits: 1 }; let q = take p; p.visits = 2; q.visits }"
        ),
        "O4001"
    );
}

#[test]
fn indexed_assignment_needs_the_root_after_the_index() {
    let source = "module main;
struct Row { name: text, cells: [u32; 2], }
fn pick(take row: Row, take label: text) -> usize !{} { 1_usize }
fn main() -> u32 !{panic} {
    var row = Row { name: \"x\", cells: [3, 4] };
    let label = \"key\";
    row.cells[pick(take row, take label)] = 9;
    0
}";
    // No later read of row can be the reason for O4001.
    assert_eq!(diagnostic_code(source), "O4001");
    // An error inside the index still takes precedence over the missing root.
    let bad_index = source.replace(", take label)", ", label)");
    assert_eq!(diagnostic_code(&bad_index), "O4002");
}

#[test]
fn indexed_assignment_uses_the_replacement_on_the_continuing_path() {
    let source = "module main;
struct Row { name: text, cells: [u32; 2], }
fn main(stop: bool) -> u32 !{panic} {
    var row = Row { name: \"x\", cells: [3, 4] };
    row.cells[{
        let old = take row;
        if stop { return old.cells[0]; };
        row = Row { name: \"new\", cells: [5, 6] };
        1_usize
    }] = 9;
    row.cells[0] * 10 + row.cells[1] + u32(text::byte_len(row.name))
}";
    // Early return reads the original 3. Otherwise [5, 9] and "new" give 50 + 9 + 3.
    for (stop, expected) in [(true, 3), (false, 62)] {
        for observation in observe(source, &[RuntimeValue::Bool(stop)]) {
            let answer = Outcome::Return(u32_val(expected));
            assert_eq!(observation.outcome(), Some(&answer));
        }
    }
}

#[test]
fn mutates_owned_record_in_loop_and_handles_diverging_rhs() {
    let source = "module main;
struct Log { text: text, steps: u32, }
fn early(flag: bool) -> u32 !{alloc} {
    var log = Log { text: text::concat(\"a\", \"b\"), steps: 0 };
    log.steps = if flag { return 42; } else { 9 };
    log.steps
}
fn main() -> u32 !{alloc, panic} {
    var log = Log { text: text::concat(\"\", \"\"), steps: 0 };
    for i in 0..4_u32 {
        log.text = text::concat(log.text, \"x\");
        log.steps = log.steps + i;
    };
    // len(\"xxxx\")=4, steps=0+1+2+3=6, early(true)=42, early(false)=9 -> 61
    u32(text::byte_len(log.text)) + log.steps + early(true) + early(false)
}";
    for observation in observe(source, &[]) {
        assert_eq!(observation.outcome(), Some(&Outcome::Return(u32_val(61))));
    }
}
