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

// Only packed records of indirect scalar arrays. The first lane is the
// address of the entire record; no padding or extra storage is required.
fn table_record(p: &LoweredProgram, layouts: &[layout::ValueLayout], repr: Repr) -> bool {
    let Some(id) = repr.aggregate_id() else {
        return false;
    };
    let l = &p.layouts[id as usize];
    if l.wire != WireClass::Address
        || l.definition.is_none()
        || l.enum_schema.is_some()
        || l.fields.is_empty()
        || l.size > STACK_LIMIT
    {
        return false;
    }
    let mut end = 0;
    for field in &l.fields {
        let Some(array) = field
            .repr
            .aggregate_id()
            .and_then(|i| p.layouts[i as usize].array)
        else {
            return false;
        };
        if field.offset != end
            || !storage::indirect(field.repr, layouts)
            || array.element.scalar_kind().is_none()
        {
            return false;
        }
        end += field.repr.size(&p.layouts);
    }
    end == l.size
}

// Speed shares return scratch by representation. Only borrow an exclusive
// return slot: a second call of that type or another definition of the
// local could otherwise overwrite a result still in use.
fn exclusive_returns(f: &Function, private: &FxHashSet<Reg>) -> FxHashSet<Reg> {
    let mut results = FxHashMap::default();
    if !private.is_empty() && !f.locals.is_empty() {
        for op in &f.operations {
            let (slot, value) = match *op {
                Op::Call {
                    result,
                    return_slot: Some(slot),
                    ..
                } => (slot.get() - 1, private.contains(&result).then_some(result)),
                Op::LocalAddress { slot, .. } => (slot, None),
                _ => continue,
            };
            results
                .entry(f.locals[slot as usize])
                .and_modify(|r| *r = None)
                .or_insert(value);
        }
    }
    results.into_values().flatten().collect()
}

/// Which aggregate names can share storage.
#[derive(Default)]
pub struct Shared {
    /// All versions of one of these share a buffer, which updates change in place.
    pub private: FxHashSet<Reg>,
    /// Private arrays whose ABI result already has its own storage.
    pub returns: FxHashSet<Reg>,
    /// Entry repeats placed directly into disjoint fields of one record.
    pub fields: FxHashMap<Reg, (Reg, usize)>,
    pub bases: FxHashMap<Reg, Value>,
    /// Names of stable arguments and packed local records.
    pub borrowed: FxHashSet<Reg>,
}

impl Shared {
    pub fn of(p: &LoweredProgram, f: &Function, layouts: &[layout::ValueLayout]) -> Self {
        let private = private_arrays(p, f, layouts);
        let mut fields = FxHashMap::default();
        let borrowed = borrowed(p, f, layouts, &private, &mut fields);
        Self {
            returns: exclusive_returns(f, &private),
            private,
            borrowed,
            fields,
            bases: FxHashMap::default(),
        }
    }

    pub fn contains(&self, r: &Reg) -> bool {
        self.private.contains(r) || self.borrowed.contains(r)
    }
}

/// A copy or block parameter can use an immutable buffer if every path,
/// including every backedge, passes the same origin.
fn borrowed(
    p: &LoweredProgram,
    f: &Function,
    layouts: &[layout::ValueLayout],
    private: &FxHashSet<Reg>,
    fields: &mut FxHashMap<Reg, (Reg, usize)>,
) -> FxHashSet<Reg> {
    #[derive(Clone, Copy, PartialEq)]
    enum Origin {
        Unseen,
        Stable(Reg),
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
    let read_only = f
        .signature
        .parameters
        .iter()
        .all(|(_, mode, _)| *mode == ParameterMode::Read);
    for (r, (repr, mode, _)) in entry.iter().zip(&f.signature.parameters) {
        let lent = (*mode != ParameterMode::Inout && storage::indirect(*repr, layouts))
            || (read_only && table_record(p, layouts, *repr));
        found |= lent;
        origins[*r as usize] = if lent {
            Origin::Stable(*r)
        } else {
            Origin::Other
        };
    }
    // Construct once, outside all loops. Each field needs its own repeat
    // and may not participate in any in-place update. Consuming the repeat
    // rejects duplicate fields and sharing across different records.
    if !f
        .blocks
        .iter()
        .any(|b| verify::edges(&b.end).any(|e| e.target == 0))
    {
        let mut repeats = FxHashSet::default();
        for op in &f.operations[f.blocks[0].operations.clone()] {
            match *op {
                Op::Repeat { result, .. } if !private.contains(&result) => {
                    repeats.insert(result);
                }
                Op::Compose {
                    result,
                    fields: args,
                } => {
                    let Some(repr) = f.types[result as usize] else {
                        continue;
                    };
                    if !table_record(p, layouts, repr) {
                        continue;
                    }
                    let Ok(args) = f.operands(args) else { continue };
                    if args.iter().all(|r| repeats.remove(r)) {
                        let l = &p.layouts[repr.aggregate_id().unwrap() as usize];
                        for (&r, field) in args.iter().zip(&l.fields) {
                            fields.insert(r, (result, field.offset));
                        }
                        origins[result as usize] = Origin::Stable(result);
                        found = true;
                    }
                }
                _ => {}
            }
        }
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
    let names = names.filter(|(_, origin)| matches!(origin, Origin::Stable(_)));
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
