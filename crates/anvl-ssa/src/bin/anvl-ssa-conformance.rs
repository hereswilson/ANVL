#![forbid(unsafe_code)]

use anvl_semantic::DigestDescriptor;
use anvl_ssa::{
    Block, BlockId, Constant, Edge, EdgeArgument, EdgeId, Function, FunctionSignature, Instruction,
    Ownership, ResultDef, SsaLimits, SsaType, Terminator, ValueId, recompute_dominator_sets,
    verify,
};
use anvl_type::{CanonicalType, PrimitiveType};

fn subject() -> DigestDescriptor {
    DigestDescriptor::parse("anvl-digest/1", "definition-v1", "sha256", &"33".repeat(32))
        .expect("fixed conformance subject")
}

fn ty(primitive: PrimitiveType) -> SsaType {
    SsaType::Language(CanonicalType::Primitive(primitive))
}

fn value(id: u32, ty: SsaType) -> ResultDef {
    ResultDef::new(ValueId::new(id), ty, Ownership::Copy)
}

fn constant(id: u32, literal: i128) -> Instruction {
    Instruction::new(
        [value(id, ty(PrimitiveType::I32))],
        anvl_ssa::Operation::Constant(Constant::Signed {
            width: 32,
            value: literal,
        }),
        None,
        None,
    )
}

fn limits() -> SsaLimits {
    SsaLimits::new(16, 16, 16, 32, 16, 16, 64, 256, 32, 16).expect("nonzero conformance limits")
}

fn fixture() -> Function {
    let bool_type = ty(PrimitiveType::Bool);
    let integer_type = ty(PrimitiveType::I32);
    Function::new(
        subject(),
        FunctionSignature::new([bool_type.clone()], integer_type.clone()),
        [],
    )
    .blocks([
        Block::new(
            BlockId::new(0),
            [value(0, bool_type)],
            [constant(1, 10), constant(2, 20)],
            Terminator::Branch {
                condition: ValueId::new(0),
                then_edge: Edge::new(
                    EdgeId::new(0),
                    BlockId::new(1),
                    [EdgeArgument::Value(ValueId::new(1))],
                ),
                else_edge: Edge::new(
                    EdgeId::new(1),
                    BlockId::new(1),
                    [EdgeArgument::Value(ValueId::new(2))],
                ),
            },
        ),
        Block::new(
            BlockId::new(1),
            [value(3, integer_type)],
            [],
            Terminator::Return(ValueId::new(3)),
        ),
    ])
}

fn main() {
    let first = verify(fixture(), limits()).expect("fixed Core SSA fixture must verify");
    let second = verify(fixture(), limits()).expect("repeated fixture must verify");
    let dominators = recompute_dominator_sets(&first, limits())
        .expect("independent dominance recomputation must complete");
    let deterministic = first.function() == second.function();
    let dominance_agrees = dominators[0].as_ref() == [BlockId::new(0)]
        && dominators[1].as_ref() == [BlockId::new(0), BlockId::new(1)]
        && first.immediate_dominator(BlockId::new(1)) == Some(BlockId::new(0));
    println!(
        "{{\"schema\":\"anvl-ssa-conformance-results/1\",\"case\":\"typed-same-target-diamond\",\"status\":\"verified\",\"blocks\":{},\"edges\":{},\"values\":4,\"instructions\":2,\"effects\":{},\"deterministic\":{},\"independent_dominance_agrees\":{}}}",
        first.block_count(),
        first.edge_count(),
        first.inferred_effects().len(),
        deterministic,
        dominance_agrees,
    );
}
