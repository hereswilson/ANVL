use anvl_elaborate::compile_source_with_admission;
use anvl_native::shared::{self, ExecutionLimits, Limits, Target};
use anvl_runtime::{
    AllocationOperation as A, AllocationResponse as R, AllocationTranscriptEntry as E,
    IntegerWidth, MachineInput, MachineLimits, Outcome, RuntimeValue, SemanticObservation,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;
fn compare(source: &str, entries: &[(A, u64, R)], sufficient: bool) -> SemanticObservation {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let program =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut budget)
            .unwrap()
            .program;
    compare_program(&program, entries, sufficient)
}
fn compare_program(
    program: &anvl_ssa::VerifiedProgram,
    entries: &[(A, u64, R)],
    sufficient: bool,
) -> SemanticObservation {
    let input = MachineInput::new(
        [],
        entries
            .iter()
            .enumerate()
            .map(|(i, (op, n, r))| E::new(i as u64, *op, *n, *r)),
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let input = if sufficient {
        input.with_sufficient_resources()
    } else {
        input
    };
    let reference = anvl_ssa::SsaInterpreter::new(program, input.clone()).run();
    for target in [Target::WindowsX64V2, Target::LinuxX64V2] {
        let mut first = None;
        for count in [1, 2, 3, 7, 22] {
            let workers = NonZeroUsize::new(count).unwrap();
            let raw = shared::lower(program, target, Limits::default(), workers).unwrap();
            let verified = shared::verify(program, raw, Limits::default(), workers).unwrap();
            assert_eq!(
                verified,
                shared::lower_and_verify(program, target, Limits::default(), workers).unwrap()
            );
            if let Some(first) = &first {
                assert_eq!(first, &verified);
            } else {
                first = Some(verified.clone());
            }
            assert_eq!(
                shared::interpret_with_input(&verified, &input, ExecutionLimits::default())
                    .unwrap(),
                reference
            );
        }
    }
    reference
}
#[test]
fn utf8_static_heap_queries_equality_and_by_address_take_calls() {
    let result = compare(
        r#"module main; fn pass(take t:text)->text {take t} fn main()->bool !{alloc,panic} {let s=text::concat("aé🦀","");let t=pass(text::concat(s,""));text::byte_len(t)==7_usize && text::scalar_count(t)==3_usize && text::scalar_at(t,1_usize)==Option::Some('é') && text::scalar_at(t,3_usize)==Option::None && text::scalar_at(t,18446744073709551615_usize)==Option::None && t=="aé🦀" && t!="aé"}"#,
        &[],
        true,
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
    assert_eq!(result.allocation_events().len(), 2);
}
#[test]
fn recursive_boxes_zero_size_and_partial_moves_release_only_owned_parts() {
    let result = compare(
        r#"module main; enum List {End,Next(u8,Box<List>),} fn sum(take xs:List)->u8 !{panic} {match take xs {List::End=>0_u8,List::Next(n,tail)=>n+sum(unbox(take tail)),}} fn main()->u8 !{alloc,panic} {let empty=box(());unbox(take empty);let pair=(text::concat("discard",""),box(7_u8));let n=match take pair {(_,b)=>unbox(take b),};n+sum(List::Next(2_u8,box(List::Next(3_u8,box(List::End)))))}"#,
        &[],
        true,
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 12
        }))
    );
}
#[test]
fn d1_dynamic_text_panic_skips_unobservable_cleanup_and_oom_aborts() {
    let result = compare(
        r#"module main; fn main() !{alloc,panic} {let s=text::concat("st","op");panic(s)}"#,
        &[],
        true,
    );
    assert!(
        matches!(result.outcome(),Some(Outcome::Panic(info)) if info.payload()==&anvl_runtime::PanicPayload::Explicit("stop".into()))
    );
    let result = compare(
        "module main; fn main()->u8 !{alloc} {let b=box(1_u8);unbox(take b)}",
        &[(A::Box, 1, R::Failure)],
        false,
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::ResourceAbort(
            anvl_runtime::ResourceAbort::OutOfMemory
        ))
    );
}

// These allocation primitives already exist in verified SSA; their source spellings
// are outside this lowering slice. Build typed semantic inputs independently.
fn allocation_program(operation: A) -> anvl_ssa::VerifiedProgram {
    use anvl_runtime::{
        EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder, ExecutableNodeFacts,
        RuntimeNominalSubjects, SemanticOp,
    };
    use anvl_semantic::{AccessTransition, ValueCategory};
    use anvl_type::{CanonicalType as T, Effect, PrimitiveType as P};
    let is_box = matches!(operation, A::Box | A::TryBox);
    let is_concat = matches!(operation, A::TextConcat | A::TryTextConcat);
    let value = if is_box {
        "box(\"owned\")"
    } else {
        "\"owned\""
    };
    let result = if is_box { "Box<text>" } else { "text" };
    let result = if operation.is_fallible() {
        format!("Result<{result},AllocError>")
    } else {
        result.into()
    };
    let value = if operation.is_fallible() {
        format!("Result::Ok({value})")
    } else {
        value.into()
    };
    let source = format!("module main; fn main()->{result} !{{alloc}} {{{value}}}");
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let seed =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut budget)
            .unwrap()
            .program;
    let context = seed.nominal_context().unwrap();
    let signature = seed
        .functions()
        .iter()
        .find(|f| f.function().subject() == seed.entry())
        .unwrap()
        .function()
        .signature();
    let anvl_ssa::SsaType::Language(result_type) = signature.result() else {
        unreachable!()
    };
    let mut graph =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).nominal_context(context.clone());
    if operation.is_fallible() {
        let T::Nominal { symbol, arguments } = result_type else {
            unreachable!()
        };
        let T::Nominal { symbol: error, .. } = &arguments[1] else {
            unreachable!()
        };
        graph = graph.runtime_nominals(RuntimeNominalSubjects::new(
            context.declaration(symbol).unwrap().subject().clone(),
            context.declaration(error).unwrap().subject().clone(),
        ));
    }
    let owner = seed.entry().clone();
    let facts = |ty, effects: Vec<Effect>, ordinal| {
        ExecutableNodeFacts::new(
            ty,
            effects,
            ValueCategory::Value,
            AccessTransition::None,
            ordinal,
        )
    };
    let first = graph
        .add_typed_node(
            owner.clone(),
            facts(T::Primitive(P::Text), vec![], 0),
            SemanticOp::Literal(RuntimeValue::Text("owned".into())),
        )
        .unwrap();
    let first = if operation == A::TryBox {
        graph
            .add_typed_node(
                owner.clone(),
                facts(T::Primitive(P::Text), vec![Effect::Alloc], 1),
                SemanticOp::Allocate {
                    operation: A::TextClone,
                    arguments: Box::new([first]),
                },
            )
            .unwrap()
    } else {
        first
    };
    let mut arguments = vec![first];
    if is_concat {
        let second = graph
            .add_typed_node(
                owner.clone(),
                facts(T::Primitive(P::Text), vec![], 1),
                SemanticOp::Literal(RuntimeValue::Text("é🦀".into())),
            )
            .unwrap();
        arguments.push(second);
    }
    let body = graph
        .add_typed_node(
            owner.clone(),
            facts(result_type.clone(), vec![Effect::Alloc], 2),
            SemanticOp::Allocate {
                operation,
                arguments: arguments.into_boxed_slice(),
            },
        )
        .unwrap();
    let entry = graph
        .add_definition(ExecutableDefinition::new(owner, [], body))
        .unwrap();
    let graph = graph.finish(entry).unwrap();
    anvl_ssa::lower_program(
        &graph,
        [(
            entry,
            anvl_ssa::LoweringSignature::new([], signature.result().clone(), [Effect::Alloc]),
        )],
        anvl_elaborate::CompilationLimits::default().ssa,
    )
    .unwrap()
}
#[test]
fn all_six_allocation_contracts_replay_success_failure_and_invalid_inputs() {
    for operation in [
        A::Box,
        A::TryBox,
        A::TextClone,
        A::TryTextClone,
        A::TextConcat,
        A::TryTextConcat,
    ] {
        let program = allocation_program(operation);
        let extent = match operation {
            A::Box | A::TryBox => 1,
            A::TextClone | A::TryTextClone => 5,
            _ => 11,
        };
        let prefix = if operation == A::TryBox {
            vec![(A::TextClone, 5, R::Success)]
        } else {
            vec![]
        };
        for response in [R::Success, R::Failure] {
            let mut entries = prefix.clone();
            entries.push((operation, extent, response));
            let observation = compare_program(&program, &entries, false);
            assert!(observation.complete());
            assert_eq!(
                observation.allocation_events(),
                &entries
                    .iter()
                    .enumerate()
                    .map(|(i, (a, n, r))| E::new(i as u64, *a, *n, *r))
                    .collect::<Vec<_>>()
            );
            if !operation.is_fallible() && response == R::Failure {
                assert_eq!(
                    observation.outcome(),
                    Some(&Outcome::ResourceAbort(
                        anvl_runtime::ResourceAbort::OutOfMemory
                    ))
                );
            }
        }
        for entries in [
            vec![],
            vec![(operation, extent + 1, R::Success)],
            vec![
                (operation, extent, R::Success),
                (operation, extent, R::Success),
            ],
        ] {
            let mut input = prefix.clone();
            input.extend(entries);
            assert!(!compare_program(&program, &input, false).complete());
        }
    }
}
