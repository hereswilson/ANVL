use super::{End, Function, IntCC, verify};
use cranelift_codegen::ir::{DataFlowGraph, InstructionData, Opcode, Value, types};

// A fact is local to a branch edge. Never reuse one across a join, a loop
// header, or an entry reached without taking the branch. The CLIF Value
// identity follows ordinary SSA copies but cannot follow a reassignment.
#[derive(Clone, Copy, Default)]
pub(super) struct Incoming {
    edges: usize,
    bound: Option<(Value, u64)>,
}

pub(super) fn incoming(f: &Function) -> Vec<Incoming> {
    let mut result = vec![Incoming::default(); f.blocks.len()];
    result[0].edges = 1;
    for block in &f.blocks {
        for edge in verify::edges(&block.end) {
            result[edge.target as usize].edges += 1;
        }
    }
    result
}

impl Incoming {
    pub(super) fn proves(self, index: Value, length: u64) -> bool {
        self.edges == 1
            && self
                .bound
                .is_some_and(|(v, end)| index == v && end <= length)
    }

    pub(super) fn record(incoming: &mut [Self], dfg: &DataFlowGraph, condition: Value, end: &End) {
        let End::Branch { yes, no, .. } = end else {
            return;
        };
        let Some(inst) = dfg.value_def(condition).inst() else {
            return;
        };
        let InstructionData::IntCompare {
            opcode: Opcode::Icmp,
            cond,
            args: [index, limit],
        } = dfg.insts[inst]
        else {
            return;
        };
        let Some(limit) = literal(dfg, limit) else {
            return;
        };
        let (edge, bound) = match cond {
            IntCC::UnsignedLessThan => (yes, Some(limit)),
            IntCC::UnsignedGreaterThanOrEqual => (no, Some(limit)),
            IntCC::UnsignedLessThanOrEqual => (yes, limit.checked_add(1)),
            IntCC::UnsignedGreaterThan => (no, limit.checked_add(1)),
            _ => return,
        };
        incoming[edge.target as usize].bound = bound.map(|end| (index, end));
    }
}

fn definition(dfg: &DataFlowGraph, value: Value) -> Option<&InstructionData> {
    if dfg.value_type(value) != types::I64 {
        return None;
    }
    Some(&dfg.insts[dfg.value_def(value).inst()?])
}

fn literal(dfg: &DataFlowGraph, value: Value) -> Option<u64> {
    match definition(dfg, value)? {
        InstructionData::UnaryImm {
            opcode: Opcode::Iconst,
            imm,
        } => Some(imm.bits() as u64),
        _ => None,
    }
}

// Keep the verified guard and its source site intact. Inspect only the actual
// usize value used for addressing, never looking through casts or block params.
pub(super) fn proven(dfg: &DataFlowGraph, index: Value, length: u64) -> bool {
    match definition(dfg, index) {
        // An unsigned AND cannot exceed either operand.
        Some(InstructionData::Binary {
            opcode: Opcode::Band,
            args,
        }) => args
            .iter()
            .any(|&v| literal(dfg, v).is_some_and(|mask| mask < length)),
        // The divisor is an exclusive bound. Preserve the separate zero guard.
        Some(InstructionData::Binary {
            opcode: Opcode::Urem,
            args,
        }) => literal(dfg, args[1]).is_some_and(|d| d != 0 && d <= length),
        _ => literal(dfg, index).is_some_and(|n| n < length),
    }
}
