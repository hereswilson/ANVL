//! Call storage for verified code. Keep the logical locals and their release
//! order intact. Only their physical stack locations may change.
use super::*;
use std::collections::hash_map::Entry;

pub(super) fn indirect(repr: Repr, layouts: &[layout::ValueLayout]) -> bool {
    repr.aggregate_id().is_some_and(|id| {
        let cells = &layouts[id as usize].cells;
        cells.len() == 1 && cells[0].indirect == Some(repr)
    })
}

#[derive(Clone, Copy)]
enum Definition {
    Unused,
    Address(Reg, usize),
    Return,
    Private,
}

#[derive(Eq, PartialEq, Hash)]
enum Role {
    Argument(usize),
    Return,
}

/// A missing slot passes the original indirect snapshot to a reader or to
/// a proven exclusive writer whose result replaces the previous version.
pub fn allocate(
    b: &mut FunctionBuilder<'_>,
    p: &LoweredProgram,
    f: &Function,
    layouts: &[layout::ValueLayout],
    optimization: Optimization,
    private_arrays: &rustc_hash::FxHashSet<Reg>,
    borrowed: &rustc_hash::FxHashSet<Reg>,
    bytes: &mut usize,
) -> Result<Vec<Option<ir::StackSlot>>, NativeError> {
    let speed = optimization == Optimization::Speed;
    let in_place = !private_arrays.is_empty() || !borrowed.is_empty();
    if f.locals.is_empty() || !(speed || in_place) {
        return f
            .locals
            .iter()
            .map(|&repr| create_slot(b, repr, p, bytes).map(Some))
            .collect();
    }

    // Verified addresses can only feed calls, loads or stores. Copies, edge
    // arguments and returns must be values. A second use in *any* block, even
    // an earlier block in emission order, disqualifies a candidate.
    let mut definitions = vec![Definition::Unused; f.locals.len()];
    let mut define = |slot: u32, definition| {
        let current = &mut definitions[slot as usize];
        *current = match current {
            Definition::Unused => definition,
            _ => Definition::Private,
        };
    };
    let mut uses = FxHashMap::default();
    for block in &f.blocks {
        let mut start = block.operations.start;
        for i in block.operations.clone() {
            match f.operations[i] {
                Op::LocalAddress { result, slot, .. } => {
                    define(slot, Definition::Address(result, i));
                    continue;
                }
                Op::Call {
                    function,
                    arguments,
                    return_slot,
                    ..
                } => {
                    let direct = match function {
                        Callee::Direct(id) => Some(&p.functions[id as usize].signature),
                        Callee::Indirect(_) => None,
                    };
                    let args = f
                        .call_arguments(arguments)
                        .map_err(|_| NativeError::Invalid("call arguments"))?;
                    for (position, arg) in args.iter().enumerate() {
                        if f.types[arg.value as usize]
                            .and_then(Repr::pointee)
                            .is_none()
                        {
                            continue;
                        }
                        let scope = direct
                            .filter(|sig| sig.parameters[position].1 == ParameterMode::Read)
                            .map(|_| (start..i, position));
                        uses.entry(arg.value)
                            .and_modify(|u| *u = None)
                            .or_insert(scope);
                    }
                    if let Some(slot) = return_slot {
                        let definition = if direct.is_some() {
                            Definition::Return
                        } else {
                            Definition::Private
                        };
                        define(slot.get() - 1, definition);
                    }
                }
                Op::Load { address, .. } | Op::Store { address, .. } => {
                    uses.insert(address, None);
                }
                _ => {}
            }
            start = i + 1;
        }
    }

    // Only consecutive address definitions immediately before a single
    // direct call qualify. Each argument position and the result get distinct
    // storage. The caller loads (and snapshots) the result before its next op.
    let mut scratch = FxHashMap::default();
    let mut locals = Vec::with_capacity(f.locals.len());
    for (&repr, definition) in f.locals.iter().zip(definitions) {
        if let Definition::Address(_, index) = definition
            && let Op::LocalAddress { initial, .. } = f.operations[index]
            && private_arrays.contains(&initial)
        {
            locals.push(None);
            continue;
        }
        let role = match definition {
            Definition::Return => Some(Role::Return),
            Definition::Address(reg, index) => uses
                .get(&reg)
                .and_then(Option::as_ref)
                .filter(|(scope, _)| scope.contains(&index))
                .map(|(_, position)| Role::Argument(*position)),
            _ => None,
        };
        // A reader can have the storage that this function was lent itself.
        if let (Some(Role::Argument(_)), Definition::Address(_, index)) = (&role, definition)
            && let Op::LocalAddress { initial, .. } = f.operations[index]
            && borrowed.contains(&initial)
        {
            locals.push(None);
            continue;
        }
        let slot = if speed
            && let Some(role) = role
            && !repr.needs_drop(&p.layouts)
        {
            if matches!(role, Role::Argument(_)) && indirect(repr, layouts) {
                locals.push(None);
                continue;
            }
            match scratch.entry((repr, role)) {
                Entry::Occupied(e) => *e.get(),
                Entry::Vacant(e) => *e.insert(create_slot(b, repr, p, bytes)?),
            }
        } else {
            create_slot(b, repr, p, bytes)?
        };
        locals.push(Some(slot));
    }
    Ok(locals)
}
