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

// Loading an element copies all of it into separate lanes, so a value that was read
// keeps no pointer into the array. Owned elements have to be released one by one.
fn plain_array(p: &LoweredProgram, layouts: &[layout::ValueLayout], repr: Repr) -> bool {
    storage::indirect(repr, layouts)
        && repr
            .aggregate_id()
            .and_then(|id| p.layouts[id as usize].array)
            .is_some_and(|array| {
                let cells = layout::cells(array.element, layouts);
                cells.iter().all(|cell| cell.indirect.is_none())
                    && !array.element.needs_drop(&p.layouts)
            })
}

/// Which arrays and enums need no copy for another name or a new version.
#[derive(Default)]
pub struct Shared {
    /// All versions of one of these share a buffer, which updates change in place.
    pub private: FxHashSet<Reg>,
    /// These stand for an argument, which nothing changes.
    pub borrowed: FxHashSet<Reg>,
}

impl Shared {
    pub fn of(p: &LoweredProgram, f: &Function, layouts: &[layout::ValueLayout]) -> Self {
        Self {
            private: private_arrays(p, f, layouts),
            borrowed: borrowed(f, layouts),
        }
    }

    pub fn contains(&self, r: &Reg) -> bool {
        self.private.contains(r) || self.borrowed.contains(r)
    }
}

/// The names of arrays and enums that this function was lent to read, or given. Their
/// storage does not change before it returns, so each name can stand for the original.
/// Block parameters often pass such a value on unchanged, for example around a loop.
fn borrowed(f: &Function, layouts: &[layout::ValueLayout]) -> FxHashSet<Reg> {
    #[derive(Clone, Copy, PartialEq)]
    enum Origin {
        Unseen,
        Parameter(Reg),
        Other,
    }
    fn meet(origins: &mut [Origin], to: Reg, from: Reg) -> bool {
        let (known, new) = (origins[to as usize], origins[from as usize]);
        let next = match (known, new) {
            (Origin::Unseen, _) => new,
            (_, Origin::Unseen) => known,
            _ if known == new => known,
            _ => Origin::Other,
        };
        origins[to as usize] = next;
        next != known
    }
    let mut origins = vec![Origin::Unseen; f.types.len()];
    for op in &f.operations {
        if !matches!(op, Op::Copy { .. })
            && let Some(result) = verify::result(op)
        {
            origins[result as usize] = Origin::Other;
        }
    }
    let entry = f.operands(f.blocks[0].parameters).unwrap_or_default();
    let mut found = false;
    for (r, (repr, mode, _)) in entry.iter().zip(&f.signature.parameters) {
        let lent = *mode != ParameterMode::Inout && storage::indirect(*repr, layouts);
        found |= lent;
        origins[*r as usize] = if lent {
            Origin::Parameter(*r)
        } else {
            Origin::Other
        };
    }
    // Each round moves some name down one of two steps, so this ends.
    let mut changed = found;
    while changed {
        changed = false;
        for block in &f.blocks {
            for op in &f.operations[block.operations.clone()] {
                if let Op::Copy { result, source } = *op {
                    changed |= meet(&mut origins, result, source);
                }
            }
            for edge in verify::edges(&block.end) {
                let to = f.operands(f.blocks[edge.target as usize].parameters);
                let (Ok(to), Ok(from)) = (to, f.operands(edge.arguments)) else {
                    return FxHashSet::default();
                };
                for (to, from) in to.iter().zip(from) {
                    changed |= meet(&mut origins, *to, *from);
                }
            }
        }
    }
    let names = origins.iter().enumerate();
    let names = names.filter(|(_, origin)| matches!(origin, Origin::Parameter(_)));
    names.map(|(r, _)| r as Reg).collect()
}

fn private_arrays(
    p: &LoweredProgram,
    f: &Function,
    layouts: &[layout::ValueLayout],
) -> FxHashSet<Reg> {
    let mut private = FxHashSet::default();
    let updates = |op: &Op| {
        matches!(
            op,
            Op::ArraySet { .. } | Op::LocalAddress { .. } | Op::ParameterAddress { .. }
        )
    };
    if !f.operations.iter().any(updates) {
        return private;
    }
    let plain = |r: Reg| f.types[r as usize].is_some_and(|repr| plain_array(p, layouts, repr));
    let roots = f.operations.iter().filter_map(|op| match *op {
        // The caller copies the result of a call out of the storage for returns.
        Op::Repeat { result, .. }
        | Op::Compose { result, .. }
        | Op::Call {
            result,
            return_slot: Some(_),
            ..
        } => plain(result).then_some(result),
        _ => None,
    });
    let entry = f.operands(f.blocks[0].parameters).unwrap_or_default();
    let modes = f.signature.parameters.iter().map(|(_, mode, _)| *mode);
    let lent = entry.iter().zip(modes);
    let lent = lent.filter(|(_, mode)| *mode == ParameterMode::Inout);
    let lent = lent.enumerate().filter(|(_, (r, _))| plain(**r));
    let lent = lent.map(|(ordinal, (r, _))| (*r, Some(ordinal as u32)));
    // Bound optional work even in functions containing many array literals.
    let cost = f.blocks.len() + f.operations.len() + f.operand_data.len();
    for (root, parameter) in lent.chain(roots.map(|r| (r, None))).take(2_000_000 / cost) {
        if let Some(versions) = inout::prove(p, f, root, parameter) {
            private.extend(versions.into_keys());
        }
    }
    private
}
