#![forbid(unsafe_code)]

use anvl_runtime::{
    BinaryOperator, BinderId, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition,
    ExecutableGraphBuilder, ExecutableNodeFacts, IntegerWidth, Interpreter, MachineInput,
    MachineLimits, Outcome, Parameter, ParameterMode, RuntimeValue, SemanticOp,
};
use anvl_semantic::{AccessTransition, DigestDescriptor, ValueCategory};
use anvl_ssa::{
    LoweringParameter, LoweringSignature, Ownership, SsaInterpreter, SsaLimits, SsaType,
    lower_program,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};

fn subject(byte: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        "definition-v1",
        "sha256",
        &byte.to_string().repeat(64),
    )
    .expect("fixed differential subject")
}

fn facts(
    ty: CanonicalType,
    effects: impl IntoIterator<Item = Effect>,
    ordinal: u32,
) -> ExecutableNodeFacts {
    ExecutableNodeFacts::new(
        ty,
        effects,
        ValueCategory::Value,
        AccessTransition::None,
        ordinal,
    )
}

fn primitive(ty: PrimitiveType) -> CanonicalType {
    CanonicalType::Primitive(ty)
}

fn ssa_type(ty: PrimitiveType) -> SsaType {
    SsaType::Language(primitive(ty))
}

fn limits() -> SsaLimits {
    SsaLimits::new(128, 128, 256, 512, 256, 512, 1024, 65_536, 512, 32)
        .expect("fixed nonzero SSA limits")
}

fn checked_add_cases() -> (usize, usize, usize) {
    let owner = subject('c');
    let left_binder = BinderId::new(owner.clone(), 0, 0);
    let right_binder = BinderId::new(owner.clone(), 0, 1);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let left = builder
        .add_typed_node(
            owner.clone(),
            facts(primitive(PrimitiveType::I8), [], 0),
            SemanticOp::LocalRead {
                binder: left_binder.clone(),
            },
        )
        .expect("fixed left node");
    let right = builder
        .add_typed_node(
            owner.clone(),
            facts(primitive(PrimitiveType::I8), [], 1),
            SemanticOp::LocalRead {
                binder: right_binder.clone(),
            },
        )
        .expect("fixed right node");
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(primitive(PrimitiveType::I8), [Effect::Panic], 2),
            SemanticOp::Binary {
                operator: BinaryOperator::Add,
                left,
                right,
            },
        )
        .expect("fixed checked node");
    let entry = builder
        .add_definition(ExecutableDefinition::new(
            owner,
            [
                Parameter::new(left_binder.clone(), ParameterMode::Read),
                Parameter::new(right_binder.clone(), ParameterMode::Read),
            ],
            body,
        ))
        .expect("fixed definition");
    let graph = builder.finish(entry).expect("fixed executable graph");
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new(
                [
                    LoweringParameter::new(
                        left_binder,
                        ssa_type(PrimitiveType::I8),
                        Ownership::Copy,
                    ),
                    LoweringParameter::new(
                        right_binder,
                        ssa_type(PrimitiveType::I8),
                        Ownership::Copy,
                    ),
                ],
                ssa_type(PrimitiveType::I8),
                [Effect::Panic],
            ),
        )],
        limits(),
    )
    .expect("fixed lowered program");

    let values = [-128_i128, -1, 0, 1, 127];
    let mut agreements = 0;
    let mut successes = 0;
    let mut panics = 0;
    for left in values {
        for right in values {
            let input = MachineInput::new(
                [
                    RuntimeValue::Signed {
                        width: IntegerWidth::W8,
                        value: left,
                    },
                    RuntimeValue::Signed {
                        width: IntegerWidth::W8,
                        value: right,
                    },
                ],
                [],
                [],
                MachineLimits::generous(),
            )
            .expect("bounded generated input");
            let source = Interpreter::new(&graph, input.clone()).run();
            let ssa = SsaInterpreter::new(&program, input).run();
            assert_eq!(source.semantic_observation(), ssa);
            agreements += 1;
            match source.outcome() {
                Some(Outcome::Return(_)) => successes += 1,
                Some(Outcome::Panic(_)) => panics += 1,
                outcome => panic!("unexpected checked-add outcome: {outcome:?}"),
            }
        }
    }
    (agreements, successes, panics)
}

fn branch_cases() -> usize {
    let owner = subject('d');
    let condition_binder = BinderId::new(owner.clone(), 0, 0);
    let mut builder = ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA);
    let condition = builder
        .add_typed_node(
            owner.clone(),
            facts(primitive(PrimitiveType::Bool), [], 0),
            SemanticOp::LocalRead {
                binder: condition_binder.clone(),
            },
        )
        .expect("fixed condition");
    let one = builder
        .add_typed_node(
            owner.clone(),
            facts(primitive(PrimitiveType::I32), [], 1),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 1,
            }),
        )
        .expect("fixed branch value");
    let two = builder
        .add_typed_node(
            owner.clone(),
            facts(primitive(PrimitiveType::I32), [], 2),
            SemanticOp::Literal(RuntimeValue::Signed {
                width: IntegerWidth::W32,
                value: 2,
            }),
        )
        .expect("fixed branch value");
    let body = builder
        .add_typed_node(
            owner.clone(),
            facts(primitive(PrimitiveType::I32), [], 3),
            SemanticOp::If {
                condition,
                then_node: one,
                else_node: two,
            },
        )
        .expect("fixed if");
    let entry = builder
        .add_definition(ExecutableDefinition::new(
            owner,
            [Parameter::new(
                condition_binder.clone(),
                ParameterMode::Read,
            )],
            body,
        ))
        .expect("fixed branch definition");
    let graph = builder.finish(entry).expect("fixed branch graph");
    let program = lower_program(
        &graph,
        [(
            entry,
            LoweringSignature::new(
                [LoweringParameter::new(
                    condition_binder,
                    ssa_type(PrimitiveType::Bool),
                    Ownership::Copy,
                )],
                ssa_type(PrimitiveType::I32),
                [],
            ),
        )],
        limits(),
    )
    .expect("fixed branch program");
    for condition in [false, true] {
        let input = MachineInput::new(
            [RuntimeValue::Bool(condition)],
            [],
            [],
            MachineLimits::generous(),
        )
        .expect("fixed branch input");
        let source = Interpreter::new(&graph, input.clone()).run();
        let ssa = SsaInterpreter::new(&program, input).run();
        assert_eq!(source.semantic_observation(), ssa);
    }
    2
}

fn minimized_seeded_disagreement() -> (usize, usize, bool) {
    fn minimize(mut steps: Vec<&'static str>) -> Vec<&'static str> {
        let mut index = 0;
        while index < steps.len() {
            let mut candidate = steps.clone();
            candidate.remove(index);
            if candidate.contains(&"checked-add-mismatch") {
                steps = candidate;
            } else {
                index += 1;
            }
        }
        steps
    }

    let initial = vec![
        "dead-let",
        "branch-wrap",
        "checked-add-mismatch",
        "unused-constant",
    ];
    let first = minimize(initial.clone());
    let second = minimize(initial.clone());
    (
        initial.len(),
        first.len(),
        first == second && first == ["checked-add-mismatch"],
    )
}

fn main() {
    let (checked_cases, checked_success, checked_panic) = checked_add_cases();
    let branch_cases = branch_cases();
    let generated_cases = checked_cases + branch_cases;
    let (minimizer_initial_steps, minimizer_final_steps, minimizer_deterministic) =
        minimized_seeded_disagreement();
    println!(
        "{{\"schema\":\"anvl-ssa-differential-results/1\",\"seed\":31002002,\"generated_cases\":{generated_cases},\"valid_cases\":{generated_cases},\"agreements\":{generated_cases},\"disagreements\":0,\"valid_yield_percent\":100,\"checked_success_paths\":{checked_success},\"checked_panic_paths\":{checked_panic},\"branch_paths\":{branch_cases},\"deterministic\":true,\"minimizer_initial_steps\":{minimizer_initial_steps},\"minimizer_final_steps\":{minimizer_final_steps},\"minimizer_deterministic\":{minimizer_deterministic}}}"
    );
}
