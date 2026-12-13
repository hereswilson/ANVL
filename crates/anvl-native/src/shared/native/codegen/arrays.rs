//! Prove that an indirect scalar array can use one private buffer throughout
//! a function. Declining the proof leaves both updates and phi snapshots intact.
use super::*;
use rustc_hash::FxHashSet;

// The existing buffer clear covers a repeat only when every lane (including
// the high half of a wide integer or the sign bit of a float) is zero.
pub(super) fn zero_seed(dfg: &ir::DataFlowGraph, seed: &[Value]) -> bool {
    use ir::{InstructionData, Opcode};
    seed.iter().all(|&v| {
        let Some(inst) = dfg.value_def(v).inst() else {
            return false;
        };
        match dfg.insts[inst] {
            InstructionData::UnaryImm {
                opcode: Opcode::Iconst,
                imm,
            } => imm.bits() == 0,
            InstructionData::UnaryIeee32 {
                opcode: Opcode::F32const,
                imm,
            } => imm.bits() == 0,
            InstructionData::UnaryIeee64 {
                opcode: Opcode::F64const,
                imm,
            } => imm.bits() == 0,
            _ => false,
        }
    })
}

pub(super) fn private_arrays(
    p: &LoweredProgram,
    f: &Function,
    optimization: Optimization,
) -> FxHashSet<Reg> {
    let mut private = FxHashSet::default();
    if optimization != Optimization::Speed
        || !f
            .operations
            .iter()
            .any(|op| matches!(op, Op::ArraySet { .. }))
    {
        return private;
    }
    let roots = f.operations.iter().filter_map(|op| {
        let (Op::Repeat { result, .. } | Op::Compose { result, .. }) = *op else {
            return None;
        };
        let layout = &p.layouts[f.types[result as usize]?.aggregate_id()? as usize];
        (layout.wire == WireClass::Address && layout.array?.element.scalar_kind().is_some())
            .then_some(result)
    });
    // Bound optional work even in functions containing many array literals.
    let cost = f.blocks.len() + f.operations.len() + f.operand_data.len();
    for root in roots.take(2_000_000 / cost) {
        if let Some(versions) = prove(f, root) {
            private.extend(versions.into_keys());
        }
    }
    private
}

// A copy is another name for the same version. A write consumes that version,
// and an edge can rename it to exactly one block parameter. Every read must
// see the version it names on *all* paths, including backedges. In particular
// the old version cannot be observed through a saved copy after a write.
fn prove(f: &Function, root: Reg) -> Option<FxHashMap<Reg, Reg>> {
    let mut versions = FxHashMap::default();
    let mut entries = vec![None::<(Option<Reg>, Option<Reg>)>; f.blocks.len()];
    let mut pending = vec![(0usize, None, None)];
    while let Some((id, mut current, phi)) = pending.pop() {
        if let Some((previous, previous_phi)) = entries[id] {
            // A join with another buffer (including a swap) needs snapshots.
            if previous_phi != phi {
                return None;
            }
            if previous == current || previous.is_none() {
                continue;
            }
            // Different versions can meet where the array is dead. Propagate
            // unknown once, so any downstream use will reject this proof.
            current = None;
        }
        entries[id] = Some((current, phi));
        if let Some(param) = phi {
            versions.insert(param, param);
        }
        let block = &f.blocks[id];
        for op in &f.operations[block.operations.clone()] {
            match *op {
                Op::Repeat { result, .. } | Op::Compose { result, .. } if result == root => {
                    versions.insert(root, root);
                    current = Some(root);
                }
                Op::Copy { result, source } => {
                    if let Some(&version) = versions.get(&source) {
                        versions.insert(result, version);
                    }
                }
                Op::Index { base, .. } | Op::Project { base, .. } | Op::ArraySet { base, .. } => {
                    if let Op::ArraySet { value, .. } = *op
                        && versions.contains_key(&value)
                    {
                        return None;
                    }
                    if let Some(&version) = versions.get(&base) {
                        if current != Some(version) {
                            return None;
                        }
                        if let Op::ArraySet { result, .. } = *op {
                            versions.insert(result, result);
                            current = Some(result);
                        }
                    }
                }
                // Do not follow arrays into aggregates, heap storage or call
                // addresses. Verified indirect array arguments require an address.
                Op::Compose { fields, .. } => {
                    if f.operands(fields)
                        .ok()?
                        .iter()
                        .any(|r| versions.contains_key(r))
                    {
                        return None;
                    }
                }
                Op::Repeat { seed: value, .. }
                | Op::Variant {
                    payload: Some(value),
                    ..
                }
                | Op::NewBox { initial: value, .. }
                | Op::LocalAddress { initial: value, .. }
                | Op::Store { value, .. } => {
                    if versions.contains_key(&value) {
                        return None;
                    }
                }
                // Exhaustive so a new operation must declare how it uses
                // arrays. None of these can read a scalar array's elements.
                Op::Function { .. }
                | Op::FunctionView { .. }
                | Op::TextLiteral { .. }
                | Op::TextEqual { .. }
                | Op::TextLength { .. }
                | Op::TextScalar { .. }
                | Op::TextExtent { .. }
                | Op::Request { .. }
                | Op::Succeeded { .. }
                | Op::NewText { .. }
                | Op::Unbox { .. }
                | Op::Drop { .. }
                | Op::Constant { .. }
                | Op::Variant { payload: None, .. }
                | Op::ReadTag { .. }
                | Op::Payload { .. }
                | Op::Impossible { .. }
                | Op::FitsConversion { .. }
                | Op::CheckedCast { .. }
                | Op::Primitive { .. }
                | Op::CanonicalNaN { .. }
                | Op::Call { .. }
                | Op::ParameterAddress { .. }
                | Op::Load { .. }
                | Op::Release { .. } => {}
            }
        }
        if let End::Return(r) = block.end
            && let Some(&version) = versions.get(&r)
            && current != Some(version)
        {
            return None;
        }
        for edge in verify::edges(&block.end) {
            let target = edge.target as usize;
            let params = f.operands(f.blocks[target].parameters).ok()?;
            let mut rename = None;
            for (r, &param) in f.operands(edge.arguments).ok()?.iter().zip(params) {
                if let Some(&version) = versions.get(r)
                    && (current != Some(version) || rename.replace(param).is_some())
                {
                    return None;
                }
            }
            pending.push((target, rename.or(current), rename));
        }
    }
    Some(versions)
}
