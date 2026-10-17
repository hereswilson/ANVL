use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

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
