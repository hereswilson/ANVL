//! Local proof obligations at the two ends of an exclusive array call.
//! Either end may still use ordinary ABI snapshots independently.
use super::*;

fn scalar_array(p: &LoweredProgram, repr: Repr) -> bool {
    repr.aggregate_id().is_some_and(|id| {
        let layout = &p.layouts[id as usize];
        layout.wire == WireClass::Address
            && layout
                .array
                .is_some_and(|a| a.element.scalar_kind().is_some())
    })
}

// Only one physical parameter place, never read through its address or lent
// to another function. The version proof checks all its commits separately.
pub(super) fn parameter(p: &LoweredProgram, f: &Function) -> Option<(Reg, Reg)> {
    let mut parameters = f
        .signature
        .parameters
        .iter()
        .enumerate()
        .filter(|(_, (_, mode, _))| *mode == ParameterMode::Inout);
    let (index, (repr, ..)) = parameters.next()?;
    if parameters.next().is_some() || !scalar_array(p, *repr) {
        return None;
    }
    let root = *f.operands(f.blocks[0].parameters).ok()?.get(index)?;
    let mut addresses = f.operations.iter().filter_map(|op| match *op {
        Op::ParameterAddress { result, .. } => Some(result),
        _ => None,
    });
    let address = addresses.next()?;
    if addresses.next().is_some()
        || f.call_argument_data.iter().any(|a| a.value == address)
        || f.operations
            .iter()
            .any(|op| matches!(op, Op::Load{address:a,..} if *a == address))
    {
        return None;
    }
    Some((root, address))
}

// A local copy of a parameter can itself be updated without committing
// anything. Never mutate the caller in that case, even if no later read of
// the original is visible here. No panic or effect can precede the store.
pub(super) fn committed(address: Reg, mut value: Reg, tail: &[Op]) -> bool {
    for op in tail {
        match *op {
            Op::Copy { result, source } if source == value => value = result,
            Op::Store {
                address: a,
                value: v,
            } => return a == address && v == value,
            _ => return false,
        }
    }
    false
}

// A verified address can feed only calls, loads and stores. Require a unique
// slot, a single direct inout call and the immediate post-call load. This
// lets the version proof treat the whole sequence as one array update.
pub(super) fn writebacks(p: &LoweredProgram, f: &Function) -> FxHashMap<Reg, Reg> {
    let mut writes = FxHashMap::default();
    if f.locals.is_empty() || f.call_argument_data.is_empty() {
        return writes;
    }
    let mut uses = vec![0usize; f.types.len()];
    let mut slots = vec![0usize; f.locals.len()];
    for op in &f.operations {
        match *op {
            Op::Call {
                arguments,
                return_slot,
                ..
            } => {
                if let Some(slot) = return_slot {
                    slots[slot.get() as usize - 1] += 1;
                }
                for arg in f.call_arguments(arguments).expect("verified call") {
                    uses[arg.value as usize] += 1;
                }
            }
            Op::LocalAddress { slot, .. } => slots[slot as usize] += 1,
            Op::Load { address, .. } | Op::Store { address, .. } => uses[address as usize] += 1,
            _ => {}
        }
    }
    for block in &f.blocks {
        for i in block.operations.clone() {
            let Op::LocalAddress {
                result: address,
                slot,
                ..
            } = f.operations[i]
            else {
                continue;
            };
            if slots[slot as usize] != 1
                || uses[address as usize] != 2
                || !scalar_array(p, f.locals[slot as usize])
            {
                continue;
            }
            let mut tail = f.operations[i + 1..block.operations.end]
                .iter()
                .skip_while(|op| matches!(op, Op::Constant { .. }));
            let (
                Some(Op::Call {
                    function: Callee::Direct(id),
                    arguments,
                    ..
                }),
                Some(Op::Load { address: a, result }),
            ) = (tail.next(), tail.next())
            else {
                continue;
            };
            if *a == address
                && f.call_arguments(*arguments)
                    .expect("verified call")
                    .iter()
                    .zip(&p.functions[*id as usize].signature.parameters)
                    .any(|(arg, (_, mode, _))| {
                        arg.value == address && *mode == ParameterMode::Inout
                    })
            {
                writes.insert(address, *result);
            }
        }
    }
    writes
}
