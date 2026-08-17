#![forbid(unsafe_code)]

use std::time::Instant;

use anvl_semantic::DigestDescriptor;
use anvl_ssa::{
    Block, BlockId, Edge, EdgeArgument, EdgeId, Function, FunctionSignature, Ownership, ResultDef,
    SsaLimits, SsaType, Terminator, ValueId, recompute_dominator_sets, verify,
};
use anvl_type::{CanonicalType, PrimitiveType};

fn subject() -> DigestDescriptor {
    DigestDescriptor::parse("anvl-digest/1", "definition-v1", "sha256", &"44".repeat(32))
        .expect("fixed measurement subject")
}

fn bool_type() -> SsaType {
    SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool))
}

fn limits() -> SsaLimits {
    SsaLimits::new(128, 128, 128, 256, 256, 256, 1024, 1_000_000, 256, 32)
        .expect("nonzero measurement limits")
}

fn chain(block_count: u32, duplicate_successors: bool) -> Function {
    let ty = bool_type();
    let mut blocks = Vec::with_capacity(block_count as usize);
    let mut edge = 0_u32;
    for block in 0..block_count {
        let parameter = ResultDef::new(ValueId::new(block), ty.clone(), Ownership::Copy);
        let terminator = if block + 1 == block_count {
            Terminator::Return(ValueId::new(block))
        } else if duplicate_successors {
            let first = Edge::new(
                EdgeId::new(edge),
                BlockId::new(block + 1),
                [EdgeArgument::Value(ValueId::new(block))],
            );
            edge += 1;
            let second = Edge::new(
                EdgeId::new(edge),
                BlockId::new(block + 1),
                [EdgeArgument::Value(ValueId::new(block))],
            );
            edge += 1;
            Terminator::Branch {
                condition: ValueId::new(block),
                then_edge: first,
                else_edge: second,
            }
        } else {
            let next = Edge::new(
                EdgeId::new(edge),
                BlockId::new(block + 1),
                [EdgeArgument::Value(ValueId::new(block))],
            );
            edge += 1;
            Terminator::Jump(next)
        };
        blocks.push(Block::new(BlockId::new(block), [parameter], [], terminator));
    }
    Function::new(subject(), FunctionSignature::new([ty.clone()], ty), []).blocks(blocks)
}

fn measure(function: &Function, iterations: usize) -> (u128, u128, u128) {
    let mut samples = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let started = Instant::now();
        verify(function.clone(), limits()).expect("measurement fixture must verify");
        samples.push(started.elapsed().as_nanos());
    }
    samples.sort_unstable();
    (
        samples[0],
        samples[samples.len() / 2],
        samples[samples.len() - 1],
    )
}

fn main() {
    let ordinary = chain(8, false);
    let hostile = chain(64, true);
    let verified = verify(hostile.clone(), limits()).expect("hostile fixture must verify");
    let started = Instant::now();
    let oracle = recompute_dominator_sets(&verified, limits())
        .expect("independent dominance measurement must complete");
    let oracle_ns = started.elapsed().as_nanos();
    let (ordinary_min, ordinary_median, ordinary_max) = measure(&ordinary, 101);
    let (hostile_min, hostile_median, hostile_max) = measure(&hostile, 101);
    println!(
        "{{\"schema\":\"anvl-ssa-measurement/1\",\"profile\":\"unoptimized-development\",\"iterations\":101,\"ordinary\":{{\"blocks\":8,\"edges\":7,\"minimum_elapsed_ns\":{ordinary_min},\"median_elapsed_ns\":{ordinary_median},\"maximum_elapsed_ns\":{ordinary_max}}},\"hostile\":{{\"blocks\":64,\"edges\":126,\"minimum_elapsed_ns\":{hostile_min},\"median_elapsed_ns\":{hostile_median},\"maximum_elapsed_ns\":{hostile_max},\"independent_dominance_elapsed_ns\":{oracle_ns},\"dominator_sets\":{}}}}}",
        oracle.len(),
    );
}
