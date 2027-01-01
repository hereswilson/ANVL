//! Extra obligations for a checked loan through an entry array. This runs only
//! for functions with projected write-through, after ordinary type and CFG checks.
use super::*;
use anvl_ssa::{CheckedOperation, Constant, Operation};
use rustc_hash::FxHashMap as HashMap;

pub(super) fn verify(
    verified: &anvl_ssa::VerifiedFunction,
    f: &Function,
    facts: &source::Facts<'_>,
    guarded: &[Option<std::num::NonZeroU32>],
    places: &[Option<(bool, u32)>],
    fuel: &mut Fuel,
) -> Result<(), Error> {
    // Source origins are one-based in original block order, including discarded blocks.
    fuel.charge(facts.origins.len())?;
    let mut literals = HashMap::default();
    let mut bounds = HashMap::default();
    let mut calls = HashMap::default();
    let mut commits = HashMap::default();
    let active = source::reachable(verified.function(), fuel)?;
    for (i, (block, ins)) in verified
        .function()
        .blocks_ref()
        .iter()
        .flat_map(|b| b.instructions().iter().map(move |ins| (b, ins)))
        .enumerate()
    {
        if !active[block.id().get() as usize] {
            continue;
        }
        let origin = u32::try_from(i + 1).map_err(|_| Error::Limit("source origins"))?;
        match ins.operation() {
            Operation::Constant(Constant::Usize { value, .. }) => {
                literals.insert(ins.results()[0].id().get(), (origin, *value));
            }
            Operation::CommitEntryInout { ordinal, value } => {
                commits.insert(origin, (*ordinal, value.get()));
            }
            Operation::Checked {
                operation: CheckedOperation::Bounds,
                arguments,
                ..
            } => {
                bounds.insert(origin, (arguments[0].get(), arguments[1].get()));
            }
            _ => {}
        }
        if let Some(tokens) = facts.call_access.get(&origin) {
            fuel.charge(tokens.len())?;
            if tokens
                .iter()
                .flatten()
                .any(|t| facts.indexed_accesses.contains_key(t))
            {
                let anvl_ssa::Terminator::CheckedSwitch {
                    outcome, success, ..
                } = block.terminator()
                else {
                    return Err(Error::Invalid("indexed call binding"));
                };
                if ins.results().first().map(|d| d.id()) != Some(*outcome) {
                    return Err(Error::Invalid("indexed call result"));
                }
                let target = &verified.function().blocks_ref()[success.target().get() as usize];
                calls.insert(origin, (outcome.get(), target.parameters()));
            }
        }
    }

    let entry = f.blocks[0].operations.clone();
    let mut constants = HashSet::default();
    let mut addresses = HashMap::default();
    let mut tokens = HashSet::default();
    fuel.charge(f.operations.len())?;
    for (op, &origin) in f.operations.iter().zip(&f.origins) {
        match op {
            Op::Constant { result, bits }
                if literals.get(result) == Some(&(origin, constant_bits(bits))) =>
            {
                constants.insert(*result);
            }
            Op::IndexAddress {
                result,
                base,
                index,
                guard,
            } => {
                let &(ordinal, expected, bound) = facts
                    .indexed_accesses
                    .get(&origin)
                    .ok_or(Error::Invalid("indexed access origin"))?;
                let at = ordinal as usize;
                if !matches!(f.operations[entry.clone()].get(at),
                    Some(Op::ParameterAddress { result: r, ordinal: p }) if r == base && *p == ordinal)
                    || f.origins[entry.clone()][at] != 0
                {
                    return Err(Error::Invalid("indexed parameter binding"));
                }
                // The exact guard, not merely another check of an equal length.
                let check = &f.checks[*guard as usize];
                let success = guarded[*guard as usize]
                    .ok_or(Error::Invalid("indexed guard"))?
                    .get()
                    - 1;
                let block = &f.blocks[success as usize];
                let site = &f.sites[check.site as usize];
                if *index != expected
                    || site.origin != bound
                    || site.payload != Some(PanicPayload::Bounds)
                    || !tokens.insert(origin)
                    || !matches!(f.operations[block.operations.clone()].first(),
                        Some(Op::Index { base: source, index: used, guard: actual, .. })
                        if actual == guard && used == index && bounds.get(&bound) == Some(&(*source, *index))
                        && f.origins[block.operations.start] == bound)
                {
                    return Err(Error::Invalid("indexed source binding"));
                }
                addresses.insert(*result, (ordinal, *index));
            }
            _ => {}
        }
    }
    if tokens.len() != facts.indexed_accesses.len() {
        return Err(Error::Invalid("indexed address coverage"));
    }
    for &(_, index) in addresses.values() {
        if literals.contains_key(&index) && !constants.contains(&index) {
            return Err(Error::Invalid("indexed constant binding"));
        }
    }
    fuel.charge(f.operations.len())?;
    for block in &f.blocks {
        let mut reloads = HashSet::default();
        for pos in block.operations.clone() {
            match &f.operations[pos] {
                Op::Call {
                    result,
                    arguments,
                    site,
                    return_slot,
                    ..
                } => {
                    let origin = f.sites[*site as usize].origin;
                    let args = f.call_arguments(*arguments)?;
                    fuel.charge(args.len())?;
                    let Some((expected, parameters)) = calls.remove(&origin) else {
                        if args.iter().any(|a| addresses.contains_key(&a.value)) {
                            return Err(Error::Invalid("indexed call binding"));
                        }
                        continue;
                    };
                    if expected != *result || f.origins[pos] != origin {
                        return Err(Error::Invalid("indexed call binding"));
                    }
                    let mut whole = HashSet::default();
                    let mut siblings = HashSet::default();
                    let mut locals = HashSet::default();
                    if let Some(slot) = return_slot {
                        locals.insert(slot.get() - 1);
                    }
                    let mut next = pos;
                    for (i, arg) in args.iter().enumerate() {
                        let token = facts.call_access[&origin].get(i).copied().flatten();
                        if token.is_some() {
                            next += 1;
                        }
                        if let Some(&(parameter, index)) = addresses.get(&arg.value) {
                            if token.is_none()
                                || next >= block.operations.end
                                || !matches!(f.operations[next], Op::Load {address, ..} if address == arg.value)
                                || f.origins[next] != origin
                            {
                                return Err(Error::Invalid("indexed reload binding"));
                            }
                            reloads.insert(next);
                            // A dynamic index reserves the entire parameter. Only distinct
                            // verified constants justify simultaneous sibling loans.
                            if let Some(&(_, value)) = literals.get(&index) {
                                if !siblings.insert((parameter, value)) {
                                    return Err(Error::Invalid("overlapping inout arguments"));
                                }
                            } else if !whole.insert(parameter) {
                                return Err(Error::Invalid("overlapping inout arguments"));
                            }
                        } else if let Some((parameter, slot)) = places[arg.value as usize] {
                            let distinct = if parameter {
                                whole.insert(slot)
                            } else {
                                locals.insert(slot)
                            };
                            if !distinct {
                                return Err(Error::Invalid("overlapping inout arguments"));
                            }
                        }
                    }
                    if siblings.iter().any(|(p, _)| whole.contains(p)) {
                        return Err(Error::Invalid("overlapping inout arguments"));
                    }
                    fuel.charge(next - pos)?;
                    verify_projections(verified, f, block, pos, next, parameters)?;
                }
                Op::Store { address, value } => {
                    let Some((ordinal, source)) = commits.remove(&f.origins[pos]) else {
                        return Err(Error::Invalid("indexed commit origin"));
                    };
                    if source != *value || places[*address as usize] != Some((true, ordinal)) {
                        return Err(Error::Invalid("indexed commit binding"));
                    }
                }
                Op::Load { address, .. }
                    if addresses.contains_key(address) && !reloads.remove(&pos) =>
                {
                    return Err(Error::Invalid("indexed reload binding"));
                }
                _ => {}
            }
        }
    }
    if !calls.is_empty() {
        return Err(Error::Invalid("indexed call coverage"));
    }
    if !commits.is_empty() {
        return Err(Error::Invalid("indexed commit coverage"));
    }
    Ok(())
}

// source::projected proves that success parameter i receives checked projection
// i for each loan (1-based). Bind the actual load to that parameter, whether
// the edge became inline copies or remained a jump. Scratch IDs are private.
fn verify_projections(
    verified: &anvl_ssa::VerifiedFunction,
    f: &Function,
    block: &Block,
    call: usize,
    last: usize,
    parameters: &[anvl_ssa::ResultDef],
) -> Result<(), Error> {
    const BAD: Error = Error::Invalid("indexed reload projection");
    let mut start = last + 1;
    if start < block.operations.end && matches!(f.operations[start], Op::Point { .. }) {
        start += 1; // End-of-source-block stream marker.
    }
    let copies = f.operations.get(start..block.operations.end).ok_or(BAD)?;
    let jump = if copies.is_empty() {
        let End::Jump(edge) = &block.end else {
            return Err(BAD);
        };
        Some((
            f.operands(edge.arguments)?,
            f.operands(f.blocks[edge.target as usize].parameters)?,
        ))
    } else {
        None
    };
    for i in 1..=last - call {
        let Op::Load { result, .. } = f.operations[call + i] else {
            return Err(BAD);
        };
        if (result as usize) < verified.value_count() {
            return Err(BAD);
        }
        let parameter = parameters.get(i).ok_or(BAD)?.id().get();
        let bound = match jump {
            Some((args, params)) => {
                args.get(i) == Some(&result) && params.get(i) == Some(&parameter)
            }
            None => matches!(copies.get(i), Some(Op::Copy {result: dest, source})
                if *dest == parameter && *source == result && f.origins[start+i] == 0),
        };
        if !bound {
            return Err(BAD);
        }
    }
    Ok(())
}
