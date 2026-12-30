use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, ReferenceCostPolicy,
    RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

#[test]
fn resident_compilation_rechecks_edits_and_keeps_the_caller_current() {
    use anvl_elaborate::{CompilationLimits, ResidentCompiler};
    use std::num::NonZeroUsize;
    let mut compiler = ResidentCompiler::new(true);
    let original = "module main; fn f()->u8 { 3_u8 } fn main()->u8 !{panic} { f()+2_u8 }";
    let limits = CompilationLimits::ordinary_programs();
    let workers = NonZeroUsize::MIN;
    let target = TargetPointerWidth::W64;
    for (digit, expected, hits) in [("3", 5, 0), ("6", 8, 1), ("6", 8, 2), ("3", 5, 1)] {
        let source = original.replace("3_u8", &format!("{digit}_u8"));
        let mut compiled = compiler
            .compile(source.as_bytes(), target, limits, &mut None)
            .unwrap();
        assert_eq!(compiler.stats().reused, hits);
        assert_eq!(compiler.stats().compared, hits);
        assert_eq!(compiler.stats().checked, 2 - hits);
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        compiled.program = compiled.program.admit(&mut budget).unwrap();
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
        assert_eq!(
            reference,
            SsaInterpreter::new_with_admitted_input(&compiled.program, input)
                .unwrap()
                .run()
        );
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: expected,
            }))
        );
    }
    let changed = original
        .replace("f()->u8", "f()->bool")
        .replace("3_u8", "true");
    let mut diagnostic = None;
    assert!(
        compiler
            .compile(changed.as_bytes(), target, limits, &mut diagnostic)
            .is_err()
    );
    let mut fresh = None;
    assert!(
        anvl_elaborate::compile_source_with_profile_and_workers(
            changed.as_bytes(),
            target,
            &mut AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap()),
            limits,
            &mut fresh,
            workers
        )
        .is_err()
    );
    let (a, b) = (diagnostic.unwrap(), fresh.unwrap());
    assert_eq!((a.code, a.offset, a.message), (b.code, b.offset, b.message));
    assert_eq!(compiler.stats().reused, 0);
    assert_eq!(compiler.ssa_stats(), Default::default());
}

#[test]
fn resident_compilation_rechecks_effects_offsets_and_pointer_width() {
    use anvl_elaborate::{CompilationLimits, ResidentCompiler};
    let mut compiler = ResidentCompiler::new(false);
    let mut diagnostic = None;
    let limits = CompilationLimits::ordinary_programs();
    let original = "module main; fn f()->u8 { 3_u8        } fn main()->u8 !{} { f() }";
    let shifted = original.replace("3_u8", "33_u8");
    // Keep main at the identical offset while making f infer panic.
    let risky = original.replace("3_u8        ", "panic(\"e\")  ");
    assert_eq!(risky.len(), original.len());
    let w64 = TargetPointerWidth::W64;
    let w32 = TargetPointerWidth::W32;
    for (source, target, hits, invalidated, expected) in [
        (original, w64, 0, 0, None),
        (&shifted, w64, 0, 1, None),
        (&shifted, w32, 0, 2, None),
        (original, w32, 0, 1, None),
        (&risky, w32, 1, 0, Some("E5001")),
        (original, w32, 0, 0, None),
        (original, w32, 2, 0, None),
    ] {
        let result = compiler.compile(source.as_bytes(), target, limits, &mut diagnostic);
        assert_eq!(
            result.is_ok(),
            expected.is_none(),
            "{source}: {diagnostic:?}"
        );
        assert_eq!(diagnostic.as_ref().map(|d| d.code), expected);
        assert_eq!(compiler.stats().reused, hits);
        assert_eq!(compiler.stats().invalidated_unchanged, invalidated);
        assert_eq!(compiler.stats().compared, 0);
    }
}

#[test]
fn resident_ssa_reuses_only_unchanged_lowerings_and_always_readmits() {
    use TargetPointerWidth::{W32, W64};
    use anvl_elaborate::{CompilationLimits, ResidentCompiler};
    use anvl_semantic::{AdmissionError, AdmissionLimit};
    use anvl_ssa::LoweringError;

    let limits = CompilationLimits::ordinary_programs();
    let original = "module main; fn leaf()->u8 { 3_u8 } fn sibling()->u8 { 2_u8 } \
                    fn main()->u8 !{panic} { leaf()+sibling() }";
    let edited = original.replace("3_u8", "6_u8");
    for verify in [false, true] {
        let mut compiler = ResidentCompiler::new(verify);
        // The call to leaf changes in SSA even though main's source is unchanged.
        for (source, target, value, hits) in [
            (original, W64, 5, 0),
            (original, W64, 5, 3),
            (&edited, W64, 8, 1),
            (&edited, W64, 8, 3),
            (&edited, W32, 8, 0),
            (&edited, W32, 8, 3),
        ] {
            let c = compiler
                .compile(source.as_bytes(), target, limits, &mut None)
                .unwrap();
            let stats = compiler.ssa_stats();
            assert_eq!(stats.verified, 3 - hits);
            assert_eq!(stats.reused, hits);
            assert_eq!(stats.compared, if verify { hits } else { 0 });
            assert_eq!(stats.context_dependent, 0);
            let mut tiny = AdmissionBudget::new(AdmissionLimits::new(1, 10_000, 128).unwrap());
            assert!(matches!(
                c.program.clone().admit(&mut tiny),
                Err(LoweringError::Admission(AdmissionError::Limit(
                    AdmissionLimit::Nodes
                )))
            ));
            let mut budget =
                AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
            let program = c.program.admit(&mut budget).unwrap();
            let input = MachineInput::from_typed(
                vec![],
                [],
                [],
                MachineLimits::generous(),
                c.graph.nominal_context().unwrap(),
                program.entry(),
                target,
                &mut budget,
            )
            .unwrap();
            let reference = Interpreter::new_with_admitted_input(&c.graph, input.clone())
                .unwrap()
                .run()
                .semantic_observation();
            assert_eq!(
                reference,
                SsaInterpreter::new_with_admitted_input(&program, input)
                    .unwrap()
                    .run()
            );
            assert_eq!(
                reference.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value,
                }))
            );
        }
    }
}

#[test]
fn resident_ssa_respects_changed_limits_and_recovers_from_rejection() {
    use anvl_elaborate::{CompilationLimits, ResidentCompiler};
    use anvl_ssa::SsaLimits;
    let mut compiler = ResidentCompiler::new(false);
    let source = b"module main; fn f()->u8 { 5_u8 } fn main()->u8 !{panic} { f() + 7_u8 }";
    let target = TargetPointerWidth::W64;
    let limits = CompilationLimits::default();
    for hits in [0, 2] {
        compiler.compile(source, target, limits, &mut None).unwrap();
        assert_eq!(compiler.ssa_stats().reused, hits);
    }
    let mut strict = limits;
    strict.ssa = SsaLimits::new(512, 512, 1, 4096, 4096, 4096, 8192, 65_536, 4096, 128).unwrap();
    let failed = compiler.compile(source, target, strict, &mut None);
    assert_eq!(
        failed.err().as_deref(),
        Some("Verification(Incomplete(Instructions))")
    );
    assert_eq!(compiler.ssa_stats(), Default::default());
    // A failed edit must not publish even a partial replacement snapshot.
    compiler.compile(source, target, limits, &mut None).unwrap();
    assert_eq!(compiler.ssa_stats().reused, 2);
    strict.ssa = SsaLimits::new(512, 512, 64, 4096, 4096, 4096, 8192, 65_536, 4096, 128).unwrap();
    compiler.compile(source, target, strict, &mut None).unwrap();
    assert_eq!(compiler.ssa_stats().invalidated_unchanged, 2);
    assert_eq!(compiler.ssa_stats().verified, 2);
    compiler.compile(source, target, strict, &mut None).unwrap();
    assert_eq!(compiler.ssa_stats().reused, 2);
}

#[test]
fn resident_ssa_reverifies_nominal_place_updates() {
    use anvl_elaborate::{CompilationLimits, ResidentCompiler};
    use anvl_ssa::{CheckedOperation, Operation};
    let mut compiler = ResidentCompiler::new(true);
    let source = b"module main; struct Data { values: [u32; 2], } fn main() -> u32 !{panic} {
        var d = Data { values: [1_u32, 2_u32], }; d.values[1_usize] = 9_u32; d.values[1_usize] }";
    let limits = CompilationLimits::ordinary_programs();
    for _ in 0..2 {
        let c = compiler
            .compile(source, TargetPointerWidth::W64, limits, &mut None)
            .unwrap();
        assert!(
            c.program.functions()[0]
                .function()
                .blocks_ref()
                .iter()
                .flat_map(anvl_ssa::Block::instructions)
                .any(|i| matches!(
                    i.operation(),
                    Operation::Checked {
                        operation: CheckedOperation::PlaceUpdate { .. },
                        ..
                    }
                ))
        );
        let stats = compiler.ssa_stats();
        assert_eq!(
            (
                stats.verified,
                stats.reused,
                stats.compared,
                stats.context_dependent
            ),
            (1, 0, 0, 1)
        );
    }
}

fn check(source: &str, expected: u8) {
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
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: u128::from(expected),
            })),
            "{source}"
        );
    }
}

#[test]
fn named_function_values_call_through_read_parameters() {
    check(
        "module main; fn twice(value:u8)->u8 !{panic} { value*2_u8 } fn apply(f:fn(u8)->u8 !{panic},value:u8)->u8 !{panic} { f(value) } fn main()->u8 !{panic} { apply(twice,4_u8) }",
        8,
    );
}

#[test]
fn function_locals_aliases_and_returns_keep_the_selected_target() {
    check(
        "module main; type F=fn(u8)->u8 !{panic}; fn twice(value:u8)->u8 !{panic} { value*2_u8 } fn main()->u8 !{panic} { let f:F=twice; f(3_u8)+f(4_u8) }",
        14,
    );
    for (flag, expected) in [(true, 8), (false, 5)] {
        check(
            &format!(
                "module main; type F=fn(u8)->u8 !{{panic}}; fn twice(value:u8)->u8 !{{panic}} {{ value*2_u8 }} fn next(value:u8)->u8 !{{panic}} {{ value+1_u8 }} fn choose(flag:bool)->F !{{}} {{ if flag {{ twice }} else {{ next }} }} fn main()->u8 !{{panic}} {{ let f=choose({flag}); f(4_u8) }}"
            ),
            expected,
        );
    }
}

#[test]
fn affine_function_values_move_with_take_and_borrow_for_calls() {
    check(
        "module main; type F=fn(u8)->u8 !{panic}; fn twice(value:u8)->u8 !{panic} { value*2_u8 } fn identity(take f:F)->F !{} { take f } fn main()->u8 !{panic} { let f=twice; let moved=identity(take f); moved(4_u8) }",
        8,
    );
    check(
        "module main; type F=fn(u8)->u8 !{panic}; fn twice(value:u8)->u8 !{panic} { value*2_u8 } fn run(take f:F)->u8 !{panic} { f(3_u8)+f(4_u8) } fn main()->u8 !{panic} { let f=twice; run(take f) }",
        14,
    );
}

#[test]
fn direct_function_values_admit_only_effect_inclusion() {
    for value in ["pure", "local"] {
        check(
            &format!(
                "module main; type F=fn(u8)->u8 !{{panic}}; fn pure(value:u8)->u8 !{{}} {{ value }} fn apply(f:F)->u8 !{{panic}} {{ f(7_u8) }} fn main()->u8 !{{panic}} {{ let local=pure; apply({value}) }}"
            ),
            7,
        );
    }
    for (source, code) in [
        (
            "module main; type F=fn(u8)->u8 !{panic}; fn wide(value:u16)->u8 !{} { 0_u8 } fn apply(f:F)->u8 !{panic} { f(7_u8) } fn main()->u8 !{panic} { apply(wide) }",
            "T3001",
        ),
        (
            "module main; type F=fn(u8)->u8 !{panic}; fn illegal(f:F)->F !{} { take f } fn main()->u8 !{} { 7_u8 }",
            "O4005",
        ),
        (
            "module main; type F=fn(u8)->u8 !{panic}; fn twice(value:u8)->u8 !{panic} { value*2_u8 } fn run(take f:F)->u8 !{panic} { f(4_u8) } fn main()->u8 !{panic} { let f=twice; run(f) }",
            "O4002",
        ),
    ] {
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .expect("invalid function use accepted");
        assert!(error.contains(code), "{source}: {error}");
    }
}

#[test]
fn generic_function_values_require_monomorphic_evidence() {
    let error = compile_source(
        b"module main; fn id<T>(take x:T)->T { take x } fn main()->u8 !{} { let f=id; 7_u8 }",
        TargetPointerWidth::W64,
    )
    .err()
    .expect("generic function generalized at a let binding");
    assert!(error.contains("T3004"), "{error}");
}

#[test]
fn omitted_private_effects_flow_into_function_value_calls() {
    check(
        "module main; fn next(value:u8)->u8 { value+1_u8 } fn main()->u8 !{panic} { let f=next; f(4_u8) }",
        5,
    );
    let error = compile_source(b"module main; fn next(value:u8)->u8 { value+1_u8 } fn main()->u8 !{} { let f=next; f(4_u8) }", TargetPointerWidth::W64).err().expect("panic effect lost through a function value");
    assert!(error.contains("E5001"), "{error}");
    let error = compile_source(b"module main; fn leaf(x:u8)->u8 { x+1_u8 } fn middle(x:u8)->u8 { let f=leaf; f(x) } fn outer(x:u8)->u8 { let f=middle; f(x) } fn main()->u8 !{} { let f=outer; f(4_u8) }", TargetPointerWidth::W64).err().expect("transitive panic effect lost through function values");
    assert!(error.contains("E5001"), "{error}");
}

#[test]
fn projected_functions_and_callee_evaluation_order() {
    check(
        "module main; fn twice(x:u8)->u8 !{panic} { x*2_u8 } fn select(inout calls:u8)->fn(u8)->u8 !{panic} !{panic} { calls=calls+1_u8; twice } fn main()->u8 !{panic} { var c=3_u8; select(inout c)(c) }",
        8,
    );
    check(
        "module main; fn pure(x:u8)->u8 !{} { x } fn twice(x:u8)->u8 !{panic} { x*2_u8 } fn main()->u8 !{panic} { let ops:[fn(u8)->u8 !{panic};2]=[pure,twice]; var x=4_u8; var i=0_usize; while i<2_usize { x=ops[i](x); i=i+1_usize; }; x }",
        8,
    );
    check(
        "module main; struct Holder { f:fn(u8)->u8 !{panic}, } fn twice(x:u8)->u8 !{panic} { x*2_u8 } fn main()->u8 !{panic} { let h=Holder { f:twice }; let maybe=Option::Some(twice); h.f(2_u8)+(match maybe { Option::Some(f)=>f(2_u8), Option::None=>0_u8, }) }",
        8,
    );
}

#[test]
fn indirect_calls_preserve_modes_contracts_and_builtin_queries() {
    check(
        "module main; fn bump(inout x:u8)->unit !{panic} requires(x<10_u8); ensures(x==5_u8); { x=x+1_u8; } fn run(f:fn(inout u8)->unit !{panic},inout x:u8)->unit !{panic} { f(inout x); } fn main()->u8 !{panic} { var x=4_u8; run(bump,inout x); x }",
        5,
    );
    check(
        "module main; fn size(take t:text)->usize !{} { text::byte_len(t) } fn run(f:fn(take text)->usize !{},take t:text)->usize !{} { f(take t) } fn main()->u8 !{} { let t=\"seventy\"; if run(size,take t)==7_usize { 8_u8 } else { 0_u8 } }",
        8,
    );
    check(
        "module main; fn main()->u8 !{} { let bytes=text::byte_len; let count=text::scalar_count; let at=text::scalar_at; if bytes(\"é🐈\")==6_usize && count(\"é🐈\")==2_usize && (match at(\"é🐈\",1_usize) { Option::Some(c)=>c=='🐈', Option::None=>false, }) { 8_u8 } else { 0_u8 } }",
        8,
    );
}

#[test]
fn callee_borrow_survives_argument_evaluation() {
    let error = compile_source(b"module main; struct R { f:fn(take R)->u8 !{}, } fn discard(take r:R)->u8 !{} { 7_u8 } fn main()->u8 !{} { let r=R { f:discard }; r.f(take r) }", TargetPointerWidth::W64).err().expect("argument moved the live callee's root");
    assert!(error.contains("O4004"), "{error}");
}

#[test]
fn function_payload_admission_rejects_wrong_targets_widths_and_effects() {
    use anvl_runtime::{
        EXECUTABLE_GRAPH_SCHEMA, ExecutableGraphBuilder, ExecutableNodeFacts, GraphError,
        SemanticOp,
    };
    use anvl_type::CanonicalType;
    let source = b"module main; fn twice(x:u8)->u8 !{panic} { x*2_u8 } fn main()->u8 !{panic} { let f=twice; f(4_u8) }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source, target, &mut budget).unwrap();
        let context = compiled.graph.nominal_context().unwrap();
        for mutation in 0..4 {
            let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA)
                .target_pointer_width(target)
                .nominal_context(context.clone());
            let mut changed = false;
            for node in compiled.graph.nodes() {
                let mut operation = node.operation().clone();
                let mut facts = node.facts().clone();
                if let SemanticOp::Literal(RuntimeValue::Function {
                    definition,
                    signature,
                    target: width,
                }) = &mut operation
                {
                    changed = true;
                    match mutation {
                        0 => {}
                        1 => *definition = compiled.program.entry().clone(),
                        2 => {
                            *width = if target == TargetPointerWidth::W32 {
                                TargetPointerWidth::W64
                            } else {
                                TargetPointerWidth::W32
                            }
                        }
                        3 => {
                            let CanonicalType::Function { effects, .. } =
                                std::sync::Arc::make_mut(signature)
                            else {
                                panic!("function signature");
                            };
                            *effects = Box::new([]);
                            facts = ExecutableNodeFacts::new(
                                signature.as_ref().clone(),
                                facts.effects().iter().copied(),
                                facts.value_category(),
                                facts.access(),
                                facts.provenance_ordinal().unwrap(),
                            );
                        }
                        _ => unreachable!(),
                    }
                }
                builder
                    .add_typed_node(node.subject().owner().clone(), facts, operation)
                    .unwrap();
            }
            assert!(changed);
            for definition in compiled.graph.definitions() {
                builder.add_definition(definition.clone()).unwrap();
            }
            let result = builder.finish_with_admission_budget(compiled.graph.entry(), &mut budget);
            if mutation == 0 {
                assert!(result.is_ok());
            } else {
                assert_eq!(result.unwrap_err(), GraphError::InvalidValue);
            }
        }
        let functions = compiled
            .program
            .functions()
            .iter()
            .filter(|function| function.function().subject() == compiled.program.entry())
            .cloned()
            .collect::<Vec<_>>();
        assert!(matches!(
            anvl_ssa::link_program_with_admission(
                compiled.program.entry().clone(),
                target,
                None,
                functions.clone(),
                context.clone(),
                &mut budget
            ),
            Err(anvl_ssa::LoweringError::Signature)
        ));
        assert!(matches!(
            anvl_ssa::link_program_with_context(
                compiled.program.entry().clone(),
                target,
                None,
                functions,
                Some(context)
            ),
            Err(anvl_ssa::LoweringError::Signature)
        ));
    }
}

#[test]
fn generic_copies_close_calls_binders_and_function_values() {
    // EXP-008. The call has a type from its argument before either join.
    check(
        "module main; fn id<T>(take x:T)->T { take x } fn main()->u8 !{panic} { let a=[0,id(9_u8)]; let b=if a[0]==0 { a[1] } else { 0 }; b }",
        9,
    );
    check(
        "module main; fn swap<T,U>(take a:T,take b:U,n:u8)->u8 !{panic} { if n==0_u8 { 7_u8 } else { swap(take b,take a,n-1_u8) } } fn main()->u8 !{panic} { swap(3_u32,true,3_u8) }",
        7,
    );
    check(
        "module main; fn reset<T>(take x:T,n:u8)->u8 !{panic} { if n==0_u8 { 7_u8 } else { reset(true,n-1_u8) } } fn main()->u8 !{panic} { reset(\"owned\",3_u8) }",
        7,
    );
    check(
        "module main; fn id<T>(take x:T)->T { take x } fn main()->u8 { id(7_u8) }",
        7,
    );
    check(
        "module main; fn id<T>(take x:T)->T { take x } fn main()->u8 { let a=id(3_u8); let b=id(true); if b { a } else { 0_u8 } }",
        3,
    );
    check(
        "module main; fn id<T>(take x:T)->T { take x } fn main()->u8 { let f:fn(take u8)->u8 = id; f(9_u8) }",
        9,
    );
    check(
        "module main; fn id<T>(take x:T)->T { take x } fn inc(take x:u8)->u8 !{panic} { x+1_u8 } fn apply<T>(f:fn(take T)->T !{panic},take x:T)->T !{panic} { f(take x) } fn main()->u8 !{panic} { apply(inc,6_u8) }",
        7,
    );
    check(
        "module main; fn id<T>(take x:T)->T { take x } fn apply<T>(f:fn(take T)->T,take x:T)->T { f(take x) } fn main()->u8 { apply(id,7_u8) }",
        7,
    );
    check(
        "module main; struct Boxed<T> { value:T, } fn boxed<T>(take x:T)->Boxed<T> { Boxed {value:take x} } fn main()->u8 { let b=boxed(11_u8); b.value }",
        11,
    );
}

#[test]
fn generic_function_values_keep_both_origin_and_closed_arguments() {
    check(
        r#"module main;
        fn first<T>(x:T)->u8 { 5_u8 }
        fn second<T>(x:T)->u8 { 13_u8 }
        fn use_both<T>(take x:T)->u8 !{panic} {
            let a:fn(T)->u8 = first;
            let b:fn(T)->u8 = second;
            a(x) * 2_u8 + b(x)
        }
        fn main()->u8 !{panic} { use_both(true) + use_both(7_u32) }"#,
        46,
    );
}

#[test]
fn generic_copy_names_use_readable_prelude_types() {
    let compiled = compile_source(b"module main; fn stop<T>(take x:T)->u8 !{panic} { assert(false); 0_u8 } fn main()->u8 !{panic} { stop(Option::Some(7_u8)) }", TargetPointerWidth::W64).unwrap();
    assert!(
        compiled
            .instance_names
            .values()
            .any(|name| name.as_ref() == "stop<Option<u8>>")
    );
}

#[test]
fn generic_copies_do_not_consume_source_declarations() {
    use anvl_elaborate::{CompilationLimits, compile_source_with_compilation_limits};
    let mut source = String::from(
        "module main; fn ignore<T>(take x:T)->u8 { 7_u8 } fn unused<T>(take x:T)->T { take x } fn dormant()->u8 { unused(1_u8) } fn main()->u8 { ",
    );
    for length in 0..16 {
        source.push_str(&format!("ignore([0_u8;{length}]);"));
    }
    source.push_str("7_u8 }");
    let mut limits = CompilationLimits::ordinary_programs();
    limits.max_declarations = 4;
    limits.elaboration = anvl_elaborate::ElaborationLimits::new(4, 262_144, 256);
    let compiled =
        compile_source_with_compilation_limits(source.as_bytes(), TargetPointerWidth::W64, limits)
            .unwrap();
    assert_eq!(compiled.generic_copies["ignore"], 16);
    assert_eq!(compiled.generic_copies["unused"], 0);
    assert_eq!(compiled.graph.definitions().len(), 17);
    limits.elaboration = limits.elaboration.with_max_instantiations(15);
    let error =
        compile_source_with_compilation_limits(source.as_bytes(), TargetPointerWidth::W64, limits)
            .err()
            .expect("total copy limit was bypassed");
    assert!(error.contains("GenericLimit"), "{error}");
}

#[test]
fn per_definition_generic_limit_has_its_own_error() {
    use anvl_elaborate::{CompilationLimits, compile_source_with_compilation_limits};
    let source = include_str!("../../../examples/basics/generics/51_fanout_4m_copies.anvl");
    let error = compile_source_with_compilation_limits(
        source.as_bytes(),
        TargetPointerWidth::W64,
        CompilationLimits::ordinary_programs(),
    )
    .err()
    .expect("copy cap was bypassed");
    assert!(
        error.contains("GenericLimit") && error.contains("count: 8192"),
        "{error}"
    );
}

#[test]
fn exactly_8192_copies_are_accepted_without_consuming_declarations() {
    use anvl_elaborate::{CompilationLimits, compile_source_with_compilation_limits};
    let mut source =
        String::from("module main; enum One<T> { It(T), } fn l0<T>(take x:T,b:bool)->u8 { 7_u8 } ");
    for level in 1..=13 {
        let previous = level - 1;
        source.push_str(&format!("fn l{level}<T>(take x:T,b:bool)->u8 {{ if b {{ l{previous}(Option::Some(take x),b) }} else {{ l{previous}(One::It(take x),b) }} }} "));
    }
    source.push_str("fn main()->u8 { l13(0_u8,true) }");
    let mut limits = CompilationLimits::ordinary_programs();
    limits.max_declarations = 16;
    limits.elaboration = anvl_elaborate::ElaborationLimits::new(16, 262_144, 256);
    let compiled =
        compile_source_with_compilation_limits(source.as_bytes(), TargetPointerWidth::W64, limits)
            .unwrap();
    assert_eq!(compiled.generic_copies["l0"], 8192);
    assert_eq!(compiled.generic_copies.values().sum::<usize>(), 16383);
    assert_eq!(compiled.graph.definitions().len(), 16384);
}

#[test]
fn types_that_double_on_every_step_are_rejected_before_they_are_built() {
    use anvl_elaborate::{CompilationLimits, compile_source_with_compilation_limits};
    let check = |(declarations, main): (String, &str)| {
        let source = format!("module main; {declarations} fn main()->u8 {{ {main} 7_u8 }}");
        let limits = CompilationLimits::ordinary_programs();
        compile_source_with_compilation_limits(source.as_bytes(), TargetPointerWidth::W64, limits)
            .map(|_| ())
            .map_err(|error| error.to_string())
    };
    let steps = |count: usize, line: &dyn Fn(usize, usize) -> String| -> String {
        (0..count).map(|step| line(step, step + 1)).collect()
    };
    let pairs = |count| {
        let lines = steps(count, &|x, next| format!("let x{next}=(x{x},x{x}); "));
        format!("fn pairs()->u8 {{ let x0=1_u8; {lines} 7_u8 }}")
    };
    let aliases = |count| {
        let lines = steps(count, &|a, next| format!("type A{next}=(A{a},A{a}); "));
        format!("type A0=u8; {lines} struct Holds {{ a:Option<A{count}>, }}")
    };
    // Each alias hands its doubled argument on, and names it only once.
    let passed = |count| {
        let lines = steps(count, &|p, next| format!("type P{p}<T> = P{next}<(T,T)>; "));
        format!("{lines} type P{count}<T> = T;")
    };
    // Finding out whether a record can be copied expands its fields.
    let records = |count| {
        let lines = steps(count, &|r, next| {
            format!("struct R{r}<T> {{ next:Option<R{next}<(T,T)>>, }} ")
        });
        format!("{lines} struct R{count}<T> {{ value:T, }}")
    };
    // Every copy of a generic function calls the next with a doubled type.
    let calls = |count| {
        let lines = steps(count, &|call, next| {
            format!("fn c{call}<T>(take x:Option<T>)->u8 {{ c{next}(pair(take x)) }} ")
        });
        format!(
            "fn pair<T>(take x:Option<T>)->Option<(T,T)> {{ Option::None }} {lines} \
             fn c{count}<T>(take x:Option<T>)->u8 {{ 7_u8 }}"
        )
    };
    let empty = "let x:Option<P0<u8>> = Option::None;";
    let copied = "let r:R0<u8> = R0 { next:Option::None }; let s=r;";
    for (small, large) in [
        ((pairs(8), ""), (pairs(60), "")),
        ((aliases(8), ""), (aliases(60), "")),
        ((passed(8), empty), (passed(60), empty)),
        ((records(6), copied), (records(60), copied)),
        (
            (calls(8), "c0(Option::Some(1_u8));"),
            (calls(60), "c0(Option::Some(1_u8));"),
        ),
    ] {
        assert_eq!(check(small), Ok(()));
        // 60 steps ask for more parts than any memory holds.
        let error = check(large).unwrap_err();
        assert!(error.contains("T3007"), "{error}");
    }
}

#[test]
fn a_thousand_checked_statements_in_a_row_do_not_nest() {
    use anvl_elaborate::{CompilationLimits, compile_source_with_compilation_limits};
    let lets = (0..1000).map(|n| format!("let x{}=x{n}+2_u64; ", n + 1));
    let writes = "total=total+1_u64; ".repeat(1000);
    let source = format!(
        "module main; fn main()->u64 !{{panic}} {{ \
         let x0=5_u64; {} var total=x1000; {writes} total }}",
        lets.collect::<String>()
    );
    let target = TargetPointerWidth::W64;
    let limits = CompilationLimits::ordinary_programs();
    let compiled =
        compile_source_with_compilation_limits(source.as_bytes(), target, limits).unwrap();
    let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
    let observed = SsaInterpreter::new(&compiled.program, input).run();
    // 5 + 1000 * 2 + 1000 * 1
    assert_eq!(
        observed.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W64,
            value: 3005,
        }))
    );
}

#[test]
fn a_function_that_outgrows_a_limit_is_named_where_it_is_declared() {
    use anvl_elaborate::{CompilationLimits, ResidentCompiler};
    use anvl_ssa::SsaLimits;
    // Every text stays owned to the end, so each checked sum passes them all on.
    let texts = |count| {
        let lines =
            (0..count).map(|n| format!("let t{n}=text::concat(\"a\",\"b\"); total=total+1_u8; "));
        format!("var total=0_u8; {} total", lines.collect::<String>())
    };
    let deep = format!(
        "{}1_u8{}",
        "if n==0_u8 { ".repeat(20),
        " } else { n }".repeat(20)
    );
    let compile = |source: &str, block_parameters| {
        let limits = CompilationLimits {
            ssa: SsaLimits::new(
                4096,
                block_parameters,
                65_536,
                65_536,
                65_536,
                65_536,
                65_536,
                1 << 20,
                65_536,
                128,
            )
            .unwrap(),
            ..CompilationLimits::ordinary_programs()
        };
        let mut diagnostic = None;
        let compiled = ResidentCompiler::new(false).compile(
            source.as_bytes(),
            TargetPointerWidth::W64,
            limits,
            &mut diagnostic,
        );
        assert_eq!(compiled.is_ok(), diagnostic.is_none());
        diagnostic
    };
    for (source, name) in [
        (
            format!(
                "module main; fn main()->u8 {{ big() }} fn big()->u8 {{ {} }}",
                texts(40)
            ),
            "big",
        ),
        // The error points at the generic function, not at one of its copies.
        (
            format!(
                "module main; fn main()->u8 {{ copy(1_u8) }} fn copy<T>(take x:T)->u8 {{ {} }}",
                texts(40)
            ),
            "copy",
        ),
    ] {
        assert!(compile(&source, 65_536).is_none());
        // Far past the limit, so lowering stops before the verifier counts.
        for limit in [20, 700] {
            let issue = compile(&source, limit).unwrap();
            assert_eq!(issue.code, "CLI0001");
            // An offset can lie in the blank before the name. The command skips it.
            assert!(source[issue.offset..].trim_start().starts_with(name));
            assert!(
                issue.message.contains(&format!("`{name}` is too large")),
                "{}",
                issue.message
            );
        }
    }
    let nested =
        format!("module main; fn main()->u8 {{ deep(1_u8) }} fn deep(n:u8)->u8 {{ {deep} }}");
    assert!(compile(&nested, 65_536).is_none());
}

#[test]
fn break_and_continue_without_a_loop_are_reported_where_they_stand() {
    use anvl_elaborate::{CompilationLimits, ResidentCompiler};
    for (body, statement) in [
        ("break; 3_u8", "break;"),
        ("if true { continue; }; 3_u8", "continue;"),
        ("let x = { break 4_u8; }; 3_u8", "break 4_u8;"),
        // A condition is outside its own loop.
        ("while { break; true } {}; 3_u8", "break;"),
        ("loop { break; }; continue; 3_u8", "continue;"),
    ] {
        let source = format!("module main; fn main()->u8 {{ {body} }}");
        let mut diagnostic = None;
        let compiled = ResidentCompiler::new(false).compile(
            source.as_bytes(),
            TargetPointerWidth::W64,
            CompilationLimits::ordinary_programs(),
            &mut diagnostic,
        );
        assert!(compiled.is_err(), "{body}");
        let issue = diagnostic.unwrap();
        assert_eq!(issue.code, "CLI0001");
        assert!(issue.message.contains("need a loop around them"));
        // An offset can lie in the blank before the statement.
        let found = source[issue.offset..].trim_start();
        assert!(found.starts_with(statement), "{body}: {found}");
    }
    // A condition can leave the loop that surrounds it.
    let source = "module main; fn main()->u8 !{panic} { var n=0_u8; loop { n=n+1_u8; \
                  while { if n==3_u8 { break; }; false } {}; if n>5_u8 { break; }; }; n }";
    compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
}

#[test]
fn programs_that_cannot_be_built_yet_say_where() {
    use anvl_elaborate::{CompilationLimits, ResidentCompiler};
    let nested = |depth: usize| {
        let (open, close) = ("(1_u8 + ".repeat(depth), ")".repeat(depth));
        format!("module main; fn main()->u8 !{{panic}} {{ {open}1_u8{close} }}")
    };
    let array = "module main; fn main()->u8 { let a=[\"a\", \"b\"]; 7_u8 }";
    // `_` inside a pattern must not pass for a binding without a name.
    let pattern = "module main; fn main()->u8 { let (_, b)=(1_u8, 2_u8); 7_u8 }";
    for (source, found, message) in [
        (array, "[\"a\", \"b\"]", "Keep text and boxes in a Vec"),
        (pattern, "(_, b)", "This can only take one name for now."),
        (&nested(60), "(1_u8 + 1_u8)", "nests too deeply"),
    ] {
        let mut diagnostic = None;
        let compiled = ResidentCompiler::new(false).compile(
            source.as_bytes(),
            TargetPointerWidth::W64,
            CompilationLimits::ordinary_programs(),
            &mut diagnostic,
        );
        assert!(compiled.is_err(), "{source}");
        let issue = diagnostic.unwrap();
        assert_eq!(issue.code, "CLI0001");
        assert!(issue.message.contains(message), "{}", issue.message);
        // An offset can lie in the blank before the text it marks.
        let marked = source[issue.offset..].trim_start();
        assert!(marked.starts_with(found), "{marked}");
    }
}

#[test]
fn a_value_without_a_name_is_freed_at_once() {
    // Decision 0056, item 2. `seed` holds 1,000 bytes, and so does each copy.
    let peak = |names: [&str; 4], binding: &str| {
        let copies = names.map(|name| format!("let {name}{binding};"));
        let source = format!(
            "module main; fn main() -> u8 !{{alloc}} {{ let seed = \"{}\"; {} 7_u8 }}",
            "x".repeat(1000),
            copies.concat()
        );
        let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
        let input = MachineInput::new([], [], [], MachineLimits::generous())
            .unwrap()
            .with_sufficient_resources();
        // The policy of `anvl run`, which counts a value until its last use.
        let policy = ReferenceCostPolicy::ElementChargeV2;
        let reference = Interpreter::new(&compiled.graph, input.clone())
            .with_cost_policy(policy)
            .run();
        let (ssa, audit) = SsaInterpreter::new(&compiled.program, input)
            .with_cost_policy(policy)
            .run_with_audit();
        assert_eq!(reference.semantic_observation(), ssa);
        assert!(matches!(
            reference.outcome(),
            Some(Outcome::Return(RuntimeValue::Unsigned { value: 7, .. }))
        ));
        // Discarding a result must still evaluate every initializer.
        assert_eq!(ssa.allocation_events().len(), 4);
        for event in ssa.allocation_events() {
            let request = event.request();
            assert_eq!(
                request.operation(),
                anvl_runtime::AllocationOperation::TextClone
            );
            assert_eq!(request.logical_extent(), 1000);
        }
        audit.peak_value_bytes
    };
    // The variant adds no logical bytes. Only the live payloads count.
    for binding in [
        " = text::clone(seed)",
        ": Result<text, u8> = Result::Ok(text::clone(seed))",
        ": Result<u8, text> = Result::Err(text::clone(seed))",
    ] {
        let unnamed = peak(["_"; 4], binding);
        assert!((2000..3000).contains(&unnamed), "{binding}: {unnamed}");
        let named = peak(["a", "b", "c", "d"], binding);
        assert!((5000..6000).contains(&named), "{binding}: {named}");
    }
}
