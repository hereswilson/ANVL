//! Prove that an indirect array can use one private buffer throughout
//! a function. Declining the proof leaves both updates and phi snapshots intact.
use super::*;
use rustc_hash::FxHashSet;

#[path = "inout.rs"]
mod inout;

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

// A flat record is loaded into independent scalar lanes, even if its ABI
// passes the record by address. Keeping an indexed value across a later
// store cannot retain a pointer into the array. Exclude owned and indirect
// members as well as unions, which have their own storage conventions.
pub(super) fn flat_element(p: &LoweredProgram, element: Repr) -> bool {
    if let Some(id) = element.aggregate_id() {
        let layout = &p.layouts[id as usize];
        layout.definition.is_some()
            && layout.enum_schema.is_none()
            && !layout.fields.is_empty()
            && layout.fields.iter().all(|f| f.repr.scalar_kind().is_some())
    } else {
        element.scalar_kind().is_some()
    }
}

pub(in super::super) const ENTRY_ARRAY_NS: u32 = 4;

// Only the hosted, single-invocation leaf entry may have one oversized plain
// repeat. The emitter also requires its successful private version proof.
pub(in super::super) fn entry_array(p: &LoweredProgram) -> Option<(Reg, usize)> {
    let f = &p.functions[p.entry as usize];
    if !matches!(p.target, Target::WindowsX64V2 | Target::LinuxX64V2)
        || f.signature.result.scalar_kind().is_none()
        || f.signature
            .parameters
            .iter()
            .any(|(r, mode, _)| *mode != ParameterMode::Read || r.scalar_kind().is_none())
    {
        return None;
    }
    let mut root = None;
    for op in &f.operations {
        let result = match *op {
            Op::Call { .. } => return None,
            Op::Repeat { result, .. } | Op::Compose { result, .. } => result,
            _ => continue,
        };
        let repr = f.types[result as usize]?;
        let size = repr.size(&p.layouts);
        if size <= STACK_LIMIT {
            continue;
        }
        let layout = &p.layouts[repr.aggregate_id()? as usize];
        if root.is_some()
            || !matches!(op, Op::Repeat { .. })
            || size > 64 * 1024 * 1024
            || layout.wire != WireClass::Address
            || layout.array?.element.scalar_kind().is_none()
        {
            return None;
        }
        root = Some((result, size));
    }
    root
}

pub fn private_arrays(p: &LoweredProgram, f: &Function) -> FxHashSet<Reg> {
    let mut private = FxHashSet::default();
    if !f
        .operations
        .iter()
        .any(|op| matches!(op, Op::ArraySet { .. } | Op::LocalAddress { .. }))
    {
        return private;
    }
    let roots = f.operations.iter().filter_map(|op| {
        let (Op::Repeat { result, .. } | Op::Compose { result, .. }) = *op else {
            return None;
        };
        let layout = &p.layouts[f.types[result as usize]?.aggregate_id()? as usize];
        (layout.wire == WireClass::Address && flat_element(p, layout.array?.element))
            .then_some(result)
    });
    let parameter = inout::parameter(p, f).map(|(r, address)| (r, Some(address)));
    let writes = inout::writebacks(p, f);
    // Bound optional work even in functions containing many array literals.
    let cost = f.blocks.len() + f.operations.len() + f.operand_data.len();
    for (root, address) in parameter
        .into_iter()
        .chain(roots.map(|r| (r, None)))
        .take(2_000_000 / cost)
    {
        if let Some(versions) = prove(f, root, address, &writes) {
            private.extend(versions.into_keys());
        }
    }
    private
}

// A copy is another name for the same version. A write consumes that version,
// and an edge can rename it to exactly one block parameter. Every read must
// see the version it names on *all* paths, including backedges. In particular
// the old version cannot be observed through a saved copy after a write.
fn prove(
    f: &Function,
    root: Reg,
    parameter: Option<Reg>,
    writes: &FxHashMap<Reg, Reg>,
) -> Option<FxHashMap<Reg, Reg>> {
    let mut versions = FxHashMap::default();
    let mut entries = vec![None::<(Option<Reg>, Option<Reg>)>; f.blocks.len()];
    let initial = parameter.map(|_| root);
    let mut pending = vec![(0usize, initial, initial)];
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
        for i in block.operations.clone() {
            let op = &f.operations[i];
            match *op {
                Op::Point { .. } | Op::Stream { .. } => return None,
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
                            if let Some(address) = parameter
                                && !inout::committed(
                                    address,
                                    result,
                                    &f.operations[i + 1..block.operations.end],
                                )
                            {
                                return None;
                            }
                            versions.insert(result, result);
                            current = Some(result);
                        }
                    }
                }
                Op::LocalAddress {
                    result, initial, ..
                } => {
                    if let Some(&version) = versions.get(&initial) {
                        if parameter.is_some() || current != Some(version) {
                            return None;
                        }
                        let &after = writes.get(&result)?;
                        versions.insert(after, after);
                        current = Some(after);
                    }
                }
                Op::Store { address, value } => {
                    if parameter == Some(address) {
                        if current != Some(*versions.get(&value)?) {
                            return None;
                        }
                    } else if versions.contains_key(&value) {
                        return None;
                    }
                }
                // Do not follow arrays into aggregates or heap storage.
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
                | Op::NewBox { initial: value, .. } => {
                    if versions.contains_key(&value) {
                        return None;
                    }
                }
                // Exhaustive so a new operation must declare how it uses
                // arrays. None of these can read a private array's elements.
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
