use anvl_elaborate::compile_source_with_admission;
use anvl_native::shared::{self, ExecutionLimits, Limits, Target};
use anvl_runtime::{
    AllocationOperation as A, AllocationResponse as R, AllocationTranscriptEntry as E,
    IntegerWidth, InvalidInput, MachineInput, MachineLimits, Outcome, RuntimeValue,
    SemanticObservation, TargetPointerWidth,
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
    let [result] = compare_program(&program, [machine_input(entries, sufficient)]);
    result
}
fn machine_input(entries: &[(A, u64, R)], sufficient: bool) -> MachineInput {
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
    if sufficient {
        input.with_sufficient_resources()
    } else {
        input
    }
}
fn compare_program<const N: usize>(
    program: &anvl_ssa::VerifiedProgram,
    inputs: [MachineInput; N],
) -> [SemanticObservation; N] {
    assert!(!inputs.is_empty(), "expected at least one heap input");
    let references = inputs
        .each_ref()
        .map(|input| anvl_ssa::SsaInterpreter::new(program, input.clone()).run());
    for target in [Target::WindowsX64V2, Target::LinuxX64V2] {
        let verify = |count| {
            let workers = NonZeroUsize::new(count).unwrap();
            let raw = shared::lower(program, target, Limits::default(), workers).unwrap();
            let verified = shared::verify(program, raw, Limits::default(), workers).unwrap();
            assert_eq!(
                verified,
                shared::lower_and_verify(program, target, Limits::default(), workers).unwrap()
            );
            verified
        };
        let verified = verify(1);
        for workers in [2, 3, 7, 22] {
            assert_eq!(verified, verify(workers), "{target:?}, {workers} workers");
        }
        for (input, reference) in inputs.iter().zip(&references) {
            assert_eq!(
                shared::interpret_with_input(&verified, input, ExecutionLimits::default()).unwrap(),
                *reference
            );
        }
        #[cfg(all(feature = "native-dev", anvl_native_sdk))]
        if target
            == if cfg!(windows) {
                Target::WindowsX64V2
            } else {
                Target::LinuxX64V2
            }
        {
            use shared::native::{self, NativeError, Optimization, Options};
            for optimization in [Optimization::None, Optimization::Speed] {
                let artifact = native::compile(
                    &verified,
                    &Options {
                        optimization,
                        verifier: true,
                        ..Options::default()
                    },
                )
                .unwrap();
                let linked = artifact.link(NonZeroUsize::MIN).unwrap();
                for (input, reference) in inputs.iter().zip(&references) {
                    match linked.execute(input) {
                        Ok(result) => assert_eq!(result.observation, *reference),
                        Err(NativeError::InvalidInput(invalid)) => {
                            assert_eq!(Some(&invalid), reference.invalid())
                        }
                        Err(NativeError::Incomplete(limit)) => {
                            assert_eq!(Some(limit), reference.limit())
                        }
                        Err(error) => panic!("native heap contract: {error:?}"),
                    }
                }
            }
        }
    }
    references
}
#[test]
fn read_parameters_leave_temporary_and_forwarded_heap_storage_with_the_caller() {
    let result = compare(
        r#"module main;
        enum Bag { Some(Box<usize>), None, }
        fn present(v: Bag) -> bool {
            match v { Bag::Some(_) => true, Bag::None => false, }
        }
        fn size(s: text) -> usize { text::byte_len(s) }
        fn main() -> bool !{alloc} {
            let v = Bag::Some(box(9_usize));
            let n = size(text::concat("a", "é"));
            let ok = present(v) && present(v);
            match take v {
                Bag::Some(b) => unbox(take b) == 9_usize && ok && n == 3_usize,
                Bag::None => false,
            }
        }"#,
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
fn field_and_pattern_reads_preserve_the_owners_text_across_branches() {
    let result = compare(
        r#"module main;
        struct Entry { value: text, }
        enum Item { Named(text), Empty, }
        fn size(entry: Entry) -> usize { text::byte_len(entry.value) }
        fn matches_name(item: Item) -> bool {
            match item {
                Item::Named(name) => text::byte_len(name) == 3_usize && name == "水",
                Item::Empty => false,
            }
        }
        fn main() -> text !{alloc} {
            let entry = Entry { value: text::concat("é", "x") };
            let copy = text::clone(entry.value);
            let item = Item::Named(text::clone("水"));
            if size(entry) != 3_usize || !matches_name(item) { return "bad"; };
            let ok = match entry { Entry { value } => value == copy, };
            if !ok { return "bad"; };
            match take item {
                Item::Named(name) => match take entry {
                    Entry { value } => text::concat(value, name),
                },
                Item::Empty => "bad",
            }
        }"#,
        &[],
        true,
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Text("éx水".into())))
    );
    assert_eq!(result.allocation_events().len(), 4);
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
    let (result, value) = if operation.is_fallible() {
        (
            format!("Result<{result},AllocError>"),
            format!("Result::Ok({value})"),
        )
    } else if operation == A::TextSlice {
        (
            format!("Option<{result}>"),
            format!("Option::Some({value})"),
        )
    } else {
        (result.to_owned(), value.to_owned())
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
    let (input_type, input_value) = if operation == A::TextFromChar {
        (P::Char, RuntimeValue::Character('🦀'))
    } else if operation == A::TextSlice {
        (P::Text, RuntimeValue::Text("owné🦀d".into()))
    } else {
        (P::Text, RuntimeValue::Text("owned".into()))
    };
    let first = graph
        .add_typed_node(
            owner.clone(),
            facts(T::Primitive(input_type), vec![], 0),
            SemanticOp::Literal(input_value),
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
    if operation == A::TextSlice {
        for (ordinal, value) in [(1, 2), (2, 5)] {
            let position = RuntimeValue::Unsigned {
                width: anvl_runtime::IntegerWidth::Pointer64,
                value,
            };
            let node = graph.add_typed_node(
                owner.clone(),
                facts(T::Primitive(P::Usize), vec![], ordinal),
                SemanticOp::Literal(position),
            );
            arguments.push(node.unwrap());
        }
    }
    let body = graph
        .add_typed_node(
            owner.clone(),
            facts(result_type.clone(), vec![Effect::Alloc], 3),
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
fn allocation_contracts_replay_success_failure_and_invalid_inputs() {
    for operation in [
        A::Box,
        A::TryBox,
        A::TextClone,
        A::TryTextClone,
        A::TextConcat,
        A::TryTextConcat,
        A::TextFromChar,
        A::TextSlice,
    ] {
        let program = allocation_program(operation);
        let (extent, expected) = match operation {
            A::Box | A::TryBox => (
                1,
                RuntimeValue::LogicalBox {
                    allocation_ordinal: u64::from(operation == A::TryBox),
                    value: anvl_runtime::Boxed::new(RuntimeValue::Text("owned".into())),
                },
            ),
            A::TextClone | A::TryTextClone => (5, RuntimeValue::Text("owned".into())),
            A::TextConcat | A::TryTextConcat => (11, RuntimeValue::Text("ownedé🦀".into())),
            A::TextFromChar => (4, RuntimeValue::Text("🦀".into())),
            A::TextSlice => {
                let context = program.nominal_context().unwrap();
                let some = RuntimeValue::Variant {
                    definition: context.builtin_subject("Option").unwrap().clone(),
                    variant_ordinal: 0,
                    payload: Some(Box::new(RuntimeValue::Text("né🦀".into()))),
                };
                (7, some)
            }
        };
        let prefix = if operation == A::TryBox {
            vec![(A::TextClone, 5, R::Success)]
        } else {
            vec![]
        };
        let success = (operation, extent, R::Success);
        let failure = (operation, extent, R::Failure);
        let transcript = |suffix: &[(A, u64, R)]| {
            let mut entries = prefix.clone();
            entries.extend_from_slice(suffix);
            machine_input(&entries, false)
        };
        let [succeeded, failed, missing, mismatch, extra] = compare_program(
            &program,
            [
                transcript(&[success]),
                transcript(&[failure]),
                transcript(&[]),
                transcript(&[(operation, extent + 1, R::Success)]),
                transcript(&[success, success]),
            ],
        );
        for (response, observation) in [(R::Success, &succeeded), (R::Failure, &failed)] {
            let mut entries = prefix.clone();
            entries.push((operation, extent, response));
            assert!(observation.complete());
            assert_eq!(
                observation.allocation_events(),
                &entries
                    .iter()
                    .enumerate()
                    .map(|(i, (a, n, r))| E::new(i as u64, *a, *n, *r))
                    .collect::<Vec<_>>()
            );
        }
        if matches!(operation, A::TryBox | A::TryTextClone | A::TryTextConcat) {
            let subjects = program.runtime_nominals().unwrap();
            let result = |variant_ordinal, payload| {
                Outcome::Return(RuntimeValue::Variant {
                    definition: subjects.result().clone(),
                    variant_ordinal,
                    payload: Some(Box::new(payload)),
                })
            };
            let out_of_memory = RuntimeValue::Variant {
                definition: subjects.alloc_error().clone(),
                variant_ordinal: 0,
                payload: None,
            };
            assert_eq!(succeeded.outcome(), Some(&result(0, expected)));
            assert_eq!(failed.outcome(), Some(&result(1, out_of_memory)));
        } else {
            assert_eq!(succeeded.outcome(), Some(&Outcome::Return(expected)));
            assert_eq!(
                failed.outcome(),
                Some(&Outcome::ResourceAbort(
                    anvl_runtime::ResourceAbort::OutOfMemory
                ))
            );
        }
        for (observation, reason) in [
            (missing, InvalidInput::MissingAllocatorResponse),
            (mismatch, InvalidInput::AllocatorRequestMismatch),
            (extra, InvalidInput::ExtraAllocatorResponse),
        ] {
            assert!(!observation.complete());
            assert_eq!(observation.invalid(), Some(&reason), "{operation:?}");
        }
    }
}

#[test]
fn verified_box_arrays_preserve_ordinals_and_drop_nested_heap_text() {
    use anvl_runtime::{
        EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder, ExecutableNodeFacts,
        SemanticOp,
    };
    use anvl_semantic::{AccessTransition, ValueCategory};
    use anvl_type::{CanonicalType as T, Effect, PrimitiveType as P};
    // Affine array source elaboration is still closed; exercise verified SSA's contracts.
    for (boxed, zero, discard) in [
        (true, false, false),
        (false, false, false),
        (true, false, true),
        (false, false, true),
        (true, true, false),
        (false, true, false),
    ] {
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
        let seed = compile_source_with_admission(
            b"module main;fn main()->Box<text> !{alloc}{box(\"seed\")}",
            TargetPointerWidth::W64,
            &mut budget,
        )
        .unwrap()
        .program;
        let signature = seed
            .functions()
            .iter()
            .find(|f| f.function().subject() == seed.entry())
            .unwrap()
            .function()
            .signature();
        let anvl_ssa::SsaType::Language(box_type) = signature.result() else {
            unreachable!()
        };
        let ty = T::Array {
            element: Box::new(if boxed {
                box_type.clone()
            } else {
                T::Primitive(P::Text)
            }),
            length: if zero { 0 } else { 2 },
        };
        let owner = seed.entry().clone();
        let mut graph = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
            .nominal_context(seed.nominal_context().unwrap().clone());
        let facts = |ty, effects, ordinal| {
            ExecutableNodeFacts::new(
                ty,
                effects,
                ValueCategory::Value,
                AccessTransition::None,
                ordinal,
            )
        };
        let mut boxes = Vec::new();
        for (i, text) in ["aé", "🦀"]
            .into_iter()
            .take(if zero { 1 } else { 2 })
            .enumerate()
        {
            let literal = graph
                .add_typed_node(
                    owner.clone(),
                    facts(T::Primitive(P::Text), vec![], i as u32 * 3),
                    SemanticOp::Literal(RuntimeValue::Text(text.into())),
                )
                .unwrap();
            let owned = graph
                .add_typed_node(
                    owner.clone(),
                    facts(T::Primitive(P::Text), vec![Effect::Alloc], i as u32 * 3 + 1),
                    SemanticOp::Allocate {
                        operation: A::TextClone,
                        arguments: Box::new([literal]),
                    },
                )
                .unwrap();
            boxes.push(if boxed {
                graph
                    .add_typed_node(
                        owner.clone(),
                        facts(box_type.clone(), vec![Effect::Alloc], i as u32 * 3 + 2),
                        SemanticOp::Allocate {
                            operation: A::Box,
                            arguments: Box::new([owned]),
                        },
                    )
                    .unwrap()
            } else {
                owned
            });
        }
        let initial = zero.then(|| boxes[0]);
        let body = graph
            .add_typed_node(
                owner.clone(),
                facts(
                    ty.clone(),
                    if zero { vec![] } else { vec![Effect::Alloc] },
                    6,
                ),
                SemanticOp::Array(if zero { Box::new([]) } else { boxes.into() }),
            )
            .unwrap();
        let body = if let Some(initial) = initial {
            graph
                .add_typed_node(
                    owner.clone(),
                    facts(ty.clone(), vec![Effect::Alloc], 7),
                    SemanticOp::Let {
                        binder: anvl_runtime::BinderId::new(owner.clone(), 0, 0),
                        initializer: initial,
                        body,
                        affine: true,
                    },
                )
                .unwrap()
        } else {
            body
        };
        let (body, result_type) = if discard {
            let tail = graph
                .add_typed_node(
                    owner.clone(),
                    facts(T::Primitive(P::U8), vec![], 7),
                    SemanticOp::Literal(RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: 7,
                    }),
                )
                .unwrap();
            let block = graph
                .add_typed_node(
                    owner.clone(),
                    facts(T::Primitive(P::U8), vec![Effect::Alloc], 8),
                    SemanticOp::Let {
                        binder: anvl_runtime::BinderId::new(owner.clone(), 0, 0),
                        initializer: body,
                        body: tail,
                        affine: true,
                    },
                )
                .unwrap();
            (block, T::Primitive(P::U8))
        } else {
            (body, ty)
        };
        let entry = graph
            .add_definition(ExecutableDefinition::new(owner, [], body))
            .unwrap();
        let graph = graph.finish(entry).unwrap();
        let program = anvl_ssa::lower_program(
            &graph,
            [(
                entry,
                anvl_ssa::LoweringSignature::new(
                    [],
                    anvl_ssa::SsaType::Language(result_type),
                    [Effect::Alloc],
                ),
            )],
            anvl_elaborate::CompilationLimits::default().ssa,
        )
        .unwrap();
        let [result] = compare_program(&program, [machine_input(&[], true)]);
        let expected = if discard {
            RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 7,
            }
        } else if zero {
            RuntimeValue::Array(Box::new([]))
        } else if boxed {
            RuntimeValue::Array(
                vec![
                    RuntimeValue::LogicalBox {
                        allocation_ordinal: 1,
                        value: anvl_runtime::Boxed::new(RuntimeValue::Text("aé".into())),
                    },
                    RuntimeValue::LogicalBox {
                        allocation_ordinal: 3,
                        value: anvl_runtime::Boxed::new(RuntimeValue::Text("🦀".into())),
                    },
                ]
                .into(),
            )
        } else {
            RuntimeValue::Array(
                vec![
                    RuntimeValue::Text("aé".into()),
                    RuntimeValue::Text("🦀".into()),
                ]
                .into(),
            )
        };
        assert_eq!(result.outcome(), Some(&Outcome::Return(expected)));
        assert_eq!(
            result.allocation_events().len(),
            if zero {
                if boxed { 2 } else { 1 }
            } else if boxed {
                4
            } else {
                2
            }
        );
    }
}
