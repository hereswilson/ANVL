use cranelift_codegen::ir::{DataFlowGraph, InstructionData, Opcode, Value, types};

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
