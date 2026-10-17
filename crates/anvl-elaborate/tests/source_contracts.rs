use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    ContractPhase, ContractProofStatus, IntegerWidth, Interpreter, MachineInput, MachineLimits,
    Outcome, PanicPayload, RuntimeValue, SemanticOp, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: Result<u8, PanicPayload>) {
    check_entry(source, &[], expected, &[]);
}

fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: u128::from(value),
    }
}

fn check_entry(source: &str, arguments: &[u8], expected: Result<u8, PanicPayload>, inout: &[u8]) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget)
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
        let context = compiled.program.nominal_context().unwrap();
        let anvl_type::CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("entry is not a function");
        };
        assert_eq!(arguments.len(), parameters.len());
        let arguments = arguments
            .iter()
            .zip(parameters)
            .map(|(value, parameter)| {
                ValidatedValue::from_untyped(
                    byte(*value),
                    parameter.ty.clone(),
                    context.clone(),
                    target,
                    &mut budget,
                )
                .unwrap()
            })
            .collect::<Vec<_>>();
        let input = MachineInput::from_typed(
            arguments,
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
            reference.inout_outputs(),
            inout.iter().map(|value| byte(*value)).collect::<Vec<_>>()
        );
        match &expected {
            Ok(value) => assert_eq!(
                reference.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: u128::from(*value)
                }))
            ),
            Err(payload) => assert!(
                matches!(reference.outcome(),
                Some(Outcome::Panic(info)) if info.payload()==payload),
                "{source}: {reference:?}"
            ),
        }
    }
}

fn violation(ordinal: u32) -> PanicPayload {
    PanicPayload::ContractViolation {
        phase: ContractPhase::Requires,
        ordinal,
    }
}

#[test]
fn assertions_and_explicit_panics_keep_their_payloads() {
    check(
        "module main; fn main()->u8 !{panic} { assert(true); 5_u8 }",
        Ok(5),
    );
    check(
        "module main; fn main()->u8 !{panic} { assert(false); 5_u8 }",
        Err(PanicPayload::AssertionFailed),
    );
    for body in ["panic(\"stop\")", "let message=\"stop\"; panic(message)"] {
        check(
            &format!("module main; fn main()->u8 !{{panic}} {{ {body} }}"),
            Err(PanicPayload::Explicit("stop".into())),
        );
    }
    check(
        "module main; fn fail(message:text)->u8 !{panic} { panic(message) } fn main()->u8 !{panic} { let message=\"stop\"; fail(message) }",
        Err(PanicPayload::Explicit("stop".into())),
    );
    for body in ["panic(panic(\"first\"))", "assert(panic(\"first\")); 5_u8"] {
        check(
            &format!("module main; fn main()->u8 !{{panic}} {{ {body} }}"),
            Err(PanicPayload::Explicit("first".into())),
        );
    }
}

#[test]
fn panic_arguments_run_once_before_the_panic_and_preserve_inout() {
    check_entry(
        "module main; fn condition(inout x:u8)->bool !{panic} { x=x+1_u8; false } fn main(inout x:u8)->u8 !{panic} { assert(condition(inout x)); x=x+10_u8; 5_u8 }",
        &[3],
        Err(PanicPayload::AssertionFailed),
        &[4],
    );
    check_entry(
        "module main; fn message(inout x:u8)->text !{panic} { x=x+1_u8; \"stop\" } fn main(inout x:u8)->u8 !{panic} { panic(message(inout x)) }",
        &[3],
        Err(PanicPayload::Explicit("stop".into())),
        &[4],
    );
    check(
        "module main; fn message()->text !{panic} { let zero=0_u8; let n=1_u8/zero; \"stop\" } fn main()->u8 !{panic} { panic(message()) }",
        Err(PanicPayload::DivideByZero),
    );
}

#[test]
fn requires_run_before_the_body_in_source_order() {
    check(
        "module main; fn divide(a:u8,b:u8)->u8 !{panic} requires b!=0_u8; { a/b } fn main()->u8 !{panic} { divide(10_u8,2_u8) }",
        Ok(5),
    );
    for (first, second, expected) in [(false, false, 0), (true, false, 1)] {
        check(
            &format!(
                "module main; fn checked(a:bool,b:bool)->u8 !{{panic}} requires a; requires b; {{ 1_u8/0_u8 }} fn main()->u8 !{{panic}} {{ checked({first},{second}) }}"
            ),
            Err(violation(expected)),
        );
    }
    check(
        "module main; fn main()->u8 !{panic} requires false; { 1_u8/0_u8 }",
        Err(violation(0)),
    );
}

#[test]
fn arguments_are_evaluated_before_requires() {
    check(
        "module main; fn checked(value:u8)->u8 !{panic} requires false; { value } fn main()->u8 !{panic} { checked(1_u8/0_u8) }",
        Err(PanicPayload::DivideByZero),
    );
    check(
        "module main; fn set(inout value:u8)->u8 !{} { value=7_u8; value } fn checked(value:u8)->u8 !{panic} requires value==7_u8; { value } fn main()->u8 !{panic} { var value=0_u8; checked(set(inout value)) }",
        Ok(7),
    );
}

#[test]
fn failed_requires_preserve_argument_updates_and_prevent_body_updates() {
    check_entry(
        "module main; fn set(inout value:u8)->u8 !{} { value=3_u8; value } fn checked(argument:u8,inout value:u8)->u8 !{panic} requires value==4_u8; { value=9_u8; argument } fn main(inout value:u8)->u8 !{panic} { checked(set(inout value),inout value) }",
        &[1],
        Err(violation(0)),
        &[3],
    );
    check_entry(
        "module main; fn main(inout value:u8)->u8 !{panic} requires value==3_u8; { value=7_u8; value }",
        &[3],
        Ok(7),
        &[7],
    );
    check_entry(
        "module main; fn main(inout value:u8)->u8 !{panic} requires value==3_u8; { value=7_u8; value }",
        &[2],
        Err(violation(0)),
        &[2],
    );
}

#[test]
fn constants_proofs_and_parameter_projections_are_read_only() {
    check(
        "module main; const LIMIT:u8=10_u8; struct Item { value:u8, } fn checked(item:Item)->u8 !{panic} requires item.value<=LIMIT; { item.value } fn main()->u8 !{panic} { checked(Item { value:10_u8, }) }",
        Ok(10),
    );
    check(
        "module main; const YES:bool=true; fn checked()->u8 !{panic} requires YES; requires 2_u8+3_u8==5_u8; { 7_u8 } fn main()->u8 !{panic} { checked() }",
        Ok(7),
    );
    check(
        "module main; fn checked(take word:text)->u8 !{panic} requires word==\"hello\"; { if word==\"hello\" { 7_u8 } else { 9_u8 } } fn main()->u8 !{panic} { checked(\"hello\") }",
        Ok(7),
    );
    check(
        "module main; fn checked(take word:text)->u8 !{panic} requires word==\"hello\"; { 1_u8/0_u8 } fn main()->u8 !{panic} { checked(\"wrong\") }",
        Err(violation(0)),
    );
}

#[test]
fn requires_borrow_parameters_and_unwind_owned_values() {
    check(
        "module main; fn checked(inout value:u8)->u8 !{panic} requires value==3_u8; { value=7_u8; value } fn main()->u8 !{panic} { var value=3_u8; let result=checked(inout value); if value==7_u8 { result } else { 0_u8 } }",
        Ok(7),
    );
    check(
        "module main; struct Item { word:text,value:u8, } fn checked(item:Item)->u8 !{panic} requires item.word==\"hello\"; requires item.value==3_u8; { item.value } fn main()->u8 !{panic} { let item=Item { word:\"hello\",value:3_u8, }; let result=checked(item); if item.word==\"hello\" { result } else { 0_u8 } }",
        Ok(3),
    );
    for (word, expected) in [("hello", Ok(7)), ("wrong", Err(violation(0)))] {
        check(
            &format!(
                "module main; fn checked(take word:text)->u8 !{{panic}} requires word==\"hello\"; {{ 7_u8 }} fn main()->u8 !{{panic}} {{ checked(\"{word}\") }}"
            ),
            expected,
        );
    }
}

#[test]
fn contracts_reject_partial_operators_calls_and_wrong_scope() {
    for (source, code, reason) in [
        (
            "module main; fn main()->u8 !{panic} requires 1_u8/0_u8==0_u8; { 7_u8 }",
            "E5002",
            "partial_operator",
        ),
        (
            "module main; fn yes()->bool !{} { true } fn main()->u8 !{panic} requires yes(); { 7_u8 }",
            "E5002",
            "call",
        ),
        (
            "module main; fn main()->u8 !{panic} requires result==7_u8; { 7_u8 }",
            "C6002",
            "result_scope",
        ),
        (
            "module main; fn main()->u8 !{panic} ensures true; requires true; { 7_u8 }",
            "C6002",
            "phase_order",
        ),
    ] {
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .expect("invalid contract accepted");
        assert!(
            error.contains(code) && error.contains(reason),
            "{source}: {error}"
        );
    }
}

#[test]
fn public_contract_fingerprints_include_ordered_conditions() {
    let compile = |name: &str, clauses: &str, body: &str| {
        compile_source(format!(
            "module main; pub fn checked({name}:u8)->u8 !{{panic}} {clauses} {{ {body} }} fn main()->u8 !{{panic}} {{ checked(7_u8) }}"
        ).as_bytes(), TargetPointerWidth::W64).unwrap_or_else(|error| panic!("{name} {clauses} {body}: {error}"))
    };
    let baseline = compile("value", "requires value<=10_u8;", "value");
    let changed = compile("value", "requires value<=20_u8;", "value");
    let renamed = compile("item", "requires /* trivia */ item <= 10_u8;", "item");
    let body_changed = compile("value", "requires value<=10_u8;", "9_u8");
    assert_ne!(
        baseline.interface.fingerprint(),
        changed.interface.fingerprint()
    );
    assert_eq!(
        baseline.interface.fingerprint(),
        renamed.interface.fingerprint()
    );
    assert_eq!(
        baseline.interface.fingerprint(),
        body_changed.interface.fingerprint()
    );
    let first = compile(
        "value",
        "requires value>0_u8; requires value<10_u8;",
        "value",
    );
    let reversed = compile(
        "value",
        "requires value<10_u8; requires value>0_u8;",
        "value",
    );
    assert_ne!(
        first.interface.fingerprint(),
        reversed.interface.fingerprint()
    );
}

#[test]
fn exact_proof_metadata_survives_lowering_without_skipping_runtime_checks() {
    let source = "module main; const YES:bool=true; fn checked(flag:bool)->u8 !{panic} requires /* trivia */ YES; requires 2_u8+3_u8==5_u8; requires flag; { 7_u8 } fn main()->u8 !{panic} { checked(false) }";
    let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
    let statuses = compiled
        .graph
        .nodes()
        .iter()
        .filter_map(|node| match node.operation() {
            SemanticOp::ContractCheck { proof_status, .. } => Some(*proof_status),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        statuses,
        [
            ContractProofStatus::Discharged,
            ContractProofStatus::Discharged,
            ContractProofStatus::Unknown
        ]
    );
    check(source, Err(violation(2)));
    for condition in ["false && true", "!true", "true == false"] {
        let source =
            format!("module main; fn main()->u8 !{{panic}} requires {condition}; {{ 7_u8 }}");
        let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
        assert!(compiled.graph.nodes().iter().any(|node| matches!(
            node.operation(),
            SemanticOp::ContractCheck {
                proof_status: ContractProofStatus::Unknown,
                ..
            }
        )));
        check(&source, Err(violation(0)));
    }
}

#[test]
fn requires_count_against_the_lowering_budget() {
    let limits = anvl_elaborate::CompilationLimits {
        elaboration: anvl_elaborate::ElaborationLimits::new(8, 4, 128),
        ..Default::default()
    };
    let error = anvl_elaborate::compile_source_with_compilation_limits(
        b"module main; fn main()->u8 !{panic} requires true; requires true; { 7_u8 }",
        TargetPointerWidth::W64,
        limits,
    )
    .err()
    .expect("contract nodes exceeded the admitted budget");
    assert!(error.contains("LimitExceeded(\"nodes\")"), "{error}");
}

#[test]
fn impure_requires_never_produce_an_executable_program() {
    for source in [
        include_str!("../../../examples/basics/contracts/40_reject_loop_in_contract.anvl"),
        include_str!("../../../examples/basics/contracts/41_reject_mutation_in_contract.anvl"),
        include_str!("../../../examples/basics/contracts/43_reject_take_in_contract.anvl"),
    ] {
        for width in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let error = compile_source(source.as_bytes(), width)
                .err()
                .expect("impure contracts must fail before execution");
            assert!(error.contains("E5002"), "{source}: {error}");
        }
    }
}

#[test]
fn ensures_check_the_result_on_implicit_and_explicit_returns() {
    let failed = || {
        Err(PanicPayload::ContractViolation {
            phase: ContractPhase::Ensures,
            ordinal: 0,
        })
    };
    check(
        "module main; fn next(x:u8)->u8 !{panic} ensures result>x; { x+1_u8 } fn main()->u8 !{panic} { next(5_u8) }",
        Ok(6),
    );
    check(
        "module main; fn same(x:u8)->u8 !{panic} ensures result>x; { x } fn main()->u8 !{panic} { same(5_u8) }",
        failed(),
    );
    for (flag, expected) in [(true, Ok(8)), (false, failed())] {
        let source = format!(
            "module main; fn choose(flag:bool)->u8 !{{panic}} ensures result==8_u8; {{ if flag {{ return 8_u8; }}; 9_u8 }} fn main()->u8 !{{panic}} {{ choose({flag}) }}"
        );
        check(&source, expected);
    }
    check(
        "module main; fn fail()->u8 !{panic} ensures false; { 1_u8/0_u8 } fn main()->u8 !{panic} { fail() }",
        Err(PanicPayload::DivideByZero),
    );
}

#[test]
fn ensures_run_in_order_and_observe_final_inout_values() {
    let failed = |ordinal| {
        Err(PanicPayload::ContractViolation {
            phase: ContractPhase::Ensures,
            ordinal,
        })
    };
    check(
        "module main; fn main()->u8 !{panic} ensures result==3_u8; ensures result==4_u8; ensures false; { 3_u8 }",
        failed(1),
    );
    check_entry(
        "module main; fn main(inout x:u8)->u8 !{panic} requires x==3_u8; ensures x==7_u8; ensures result==3_u8; { let old=x; x=7_u8; old }",
        &[3],
        Ok(3),
        &[7],
    );
    check_entry(
        "module main; fn main(inout x:u8)->u8 !{panic} ensures x==3_u8; { x=7_u8; return 8_u8; }",
        &[3],
        failed(0),
        &[7],
    );
}

#[test]
fn ensures_borrow_affine_results_and_live_owned_parameters() {
    check(
        "module main; struct Named { name:text,count:u8, } fn inspect(n:Named)->u8 !{panic} ensures n.name==\"abc\"; ensures result==n.count; { n.count } fn main()->u8 !{panic} { let n=Named { name:\"abc\",count:7_u8, }; let x=inspect(n); if n.name==\"abc\" { x } else { 0_u8 } }",
        Ok(7),
    );
    check(
        "module main; struct Named { name:text,count:u8, } fn inspect(inout n:Named)->u8 !{panic} ensures n.name==\"abc\"; ensures result==n.count; { n.count } fn main()->u8 !{panic} { var n=Named { name:\"abc\",count:7_u8, }; let x=inspect(inout n); if n.name==\"abc\" { x } else { 0_u8 } }",
        Ok(7),
    );
    check(
        "module main; struct Named { name:text,count:u8, } fn renew(take n:Named)->Named !{panic} requires n.count==7_u8; ensures result.count==8_u8; ensures result.name==\"abcd\"; { let old=take n; Named { name:\"abcd\",count:old.count+1_u8, } } fn main()->u8 !{panic} { let m=renew(Named { name:\"abc\",count:7_u8, }); if m.name==\"abcd\" { m.count } else { 0_u8 } }",
        Ok(8),
    );
    for body in ["8_u8", "return 8_u8;"] {
        for (word, expected) in [
            ("abc", Ok(8)),
            (
                "wrong",
                Err(PanicPayload::ContractViolation {
                    phase: ContractPhase::Ensures,
                    ordinal: 0,
                }),
            ),
        ] {
            check(
                &format!(
                    "module main; fn keep(take word:text)->u8 !{{panic}} ensures word==\"abc\"; {{ {body} }} fn main()->u8 !{{panic}} {{ keep(\"{word}\") }}"
                ),
                expected,
            );
        }
    }
    check(
        "module main; fn next(ok:bool)->Result<u8,u8> !{panic} ensures ok; { let value:Result<u8,u8> = Result::Err(7_u8); let x=value?; Result::Ok(x) } fn main()->u8 !{panic} { match next(false) { Result::Ok(x)=>x, Result::Err(e)=>e, } }",
        Err(PanicPayload::ContractViolation {
            phase: ContractPhase::Ensures,
            ordinal: 0,
        }),
    );
}

#[test]
fn ensures_cannot_read_a_parameter_after_a_move_on_a_normal_exit() {
    for body in ["take n", "return take n;", "let value=take n; take value"] {
        let source = format!(
            "module main; struct Named {{ name:text,count:u8, }} fn pass(take n:Named)->Named !{{panic}} ensures n.count==result.count; {{ {body} }} fn main()->u8 !{{panic}} {{ let m=pass(Named {{ name:\"abc\",count:7_u8, }}); m.count }}"
        );
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .expect("postcondition read a moved parameter");
        assert!(error.contains("O4001"), "{source}: {error}");
    }
}

#[test]
fn ensures_preserve_interface_conditions_and_lowering_limits() {
    let compile = |name: &str, bound: u8, body: &str| {
        compile_source(
        format!("module main; pub fn checked({name}:u8)->u8 !{{panic}} ensures result<={name}; ensures result<{bound}_u8; {{ {body} }} fn main()->u8 !{{panic}} {{ checked(7_u8) }}").as_bytes(), TargetPointerWidth::W64
    ).unwrap()
    };
    let baseline = compile("x", 10, "x");
    assert_eq!(
        baseline.interface.fingerprint(),
        compile("renamed", 10, "renamed").interface.fingerprint()
    );
    assert_eq!(
        baseline.interface.fingerprint(),
        compile("x", 10, "5_u8").interface.fingerprint()
    );
    assert_eq!(
        baseline.interface.fingerprint(),
        compile("x", 10, "if true { x } else { 5_u8 }")
            .interface
            .fingerprint()
    );
    assert_ne!(
        baseline.interface.fingerprint(),
        compile("x", 11, "x").interface.fingerprint()
    );
    let limits = anvl_elaborate::CompilationLimits {
        elaboration: anvl_elaborate::ElaborationLimits::new(8, 4, 128),
        ..Default::default()
    };
    let error = anvl_elaborate::compile_source_with_compilation_limits(
        b"module main; fn main()->u8 !{panic} ensures true; ensures true; { 7_u8 }",
        TargetPointerWidth::W64,
        limits,
    )
    .err()
    .expect("ensures must consume the node budget");
    assert!(error.contains("LimitExceeded(\"nodes\")"), "{error}");
}

#[test]
fn ensures_do_not_create_an_unreachable_return_for_never_bodies() {
    compile_source(
        b"module main; fn main()->never !{panic} ensures false; { loop {} }",
        TargetPointerWidth::W64,
    )
    .unwrap();
}
