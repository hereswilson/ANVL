//! Extra storage proofs only for the verified, direct-call stream route.
//! The two ends are independent: a rejected proof keeps its ABI snapshot.
use super::*;

impl Emitter<'_> {
    // Each writable array has its own representation. Other arguments are
    // scalar reads or separately materialized plain records. No hidden sret.
    fn stream_arrays(&self, sig: &Signature) -> Option<Vec<Repr>> {
        if !self.p.stream || sig.result_wire.class == WireClass::Address {
            return None;
        }
        let mut types = Vec::new();
        for &(ty, mode, ref wire) in &sig.parameters {
            match mode {
                ParameterMode::Read if ty.scalar_kind().is_some() => {}
                ParameterMode::Read
                    if ty.aggregate_id().is_some_and(|i| {
                        !self.p.layouts[i as usize].fields.is_empty()
                            && !self.tagged[i as usize]
                            && !ty.needs_drop(&self.p.layouts)
                    }) => {}
                ParameterMode::Inout
                    if wire.class == WireClass::Address
                        && ty.wire(&self.p.layouts) == WireClass::Address
                        && self.plain_array(ty)
                        && !types.contains(&ty) =>
                {
                    types.push(ty)
                }
                _ => return None,
            }
        }
        (types.len() >= 2).then_some(types)
    }

    // Each type has exactly one interference group, including all copies,
    // loop parameters and edge destinations. The only definitions allowed
    // in that group are the entry, edge renamings, copies and checked sets.
    pub(super) fn stream_parameters(&self) -> Option<Vec<Reg>> {
        let f = self.f;
        let types = self.stream_arrays(&f.signature)?;
        let params = f.operands(f.blocks[0].parameters).ok()?;
        let roots: Vec<_> = params
            .iter()
            .zip(&f.signature.parameters)
            .filter(|(_, (_, m, _))| *m == ParameterMode::Inout)
            .map(|(&r, _)| self.slots.root(r))
            .collect();
        for (i, ty) in f.types.iter().enumerate() {
            if let Some(ty) = ty
                && let Some(n) = types.iter().position(|t| t == ty)
                && self.slots.root(i as Reg) != roots[n]
            {
                return None;
            }
        }
        let mut places = vec![None; roots.len()];
        for op in &f.operations {
            if let Op::ParameterAddress { result, ordinal } = *op
                && places.get_mut(ordinal as usize)?.replace(result).is_some()
            {
                return None;
            }
        }
        let places: Vec<_> = places.into_iter().collect::<Option<_>>()?;
        if f.call_argument_data
            .iter()
            .any(|a| places.contains(&a.value))
        {
            return None;
        }
        let mut written = vec![false; roots.len()];
        for b in &f.blocks {
            let mut pending: Option<(usize, Reg)> = None;
            for op in &f.operations[b.operations.clone()] {
                if let Some((n, current)) = pending {
                    // No charge, effect, trap or other instruction may occur
                    // between the in-place set and its exact SSA commit.
                    if let Some(next) =
                        commit_step(op, current, places[n], f.source_index, self.hooks?)?
                    {
                        pending = Some((n, next));
                    } else {
                        written[n] = true;
                        pending = None;
                    }
                    continue;
                }
                match *op {
                    Op::Store { .. } | Op::Load { .. } | Op::Stream { .. } => return None,
                    Op::Call {
                        function: Callee::Indirect(_),
                        ..
                    } => return None,
                    Op::Call {
                        function: Callee::Direct(id),
                        ..
                    } if self.p.functions[id as usize]
                        .signature
                        .parameters
                        .iter()
                        .any(|(_, m, _)| *m != ParameterMode::Read) =>
                    {
                        return None;
                    }
                    Op::ArraySet { result, base, .. } => {
                        let root = self.slots.root(base);
                        let n = roots.iter().position(|&r| r == root)?;
                        if self.slots.root(result) != root {
                            return None;
                        }
                        pending = Some((n, result));
                    }
                    Op::Copy { .. } => {}
                    _ if verify::result(op)
                        .is_some_and(|r| roots.contains(&self.slots.root(r))) =>
                    {
                        return None;
                    }
                    _ => {}
                }
            }
            if pending.is_some() {
                return None;
            }
        }
        written.into_iter().all(|x| x).then_some(roots)
    }

    // LocalAddress snapshots and the following reloads form one direct
    // call in one block. Only markers may separate them: they remain in
    // place, and no write is moved across a marker. No outer inout aliases.
    pub(super) fn stream_call_storage(
        &self,
        prefix: &[Op],
        call: &Op,
        suffix: &[Op],
        uses: &[u8],
        slots: &[u8],
    ) -> Option<Vec<(usize, Reg, Reg)>> {
        let Op::Call {
            function: Callee::Direct(id),
            arguments,
            return_slot: None,
            ..
        } = *call
        else {
            return None;
        };
        let sig = &self.p.functions[id as usize].signature;
        let types = self.stream_arrays(sig)?;
        let args = self.f.call_arguments(arguments).ok()?;
        let mut captures = prefix
            .iter()
            .rev()
            .filter(|op| !matches!(op, Op::Point { .. }));
        let mut sources = Vec::new();
        for (arg, &(_, mode, ref wire)) in args.iter().zip(&sig.parameters).rev() {
            if wire.class != WireClass::Address {
                continue;
            }
            let Op::LocalAddress {
                result,
                initial,
                slot,
            } = *captures.next()?
            else {
                return None;
            };
            let slot = slot as usize;
            let writable = mode == ParameterMode::Inout;
            if result != arg.value
                || slots[slot] != 1
                || uses[result as usize] != (if writable { 2 } else { 1 })
            {
                return None;
            }
            if writable {
                sources.push((slot, result, self.slots.root(initial)));
            }
        }
        if sources.len() != types.len() {
            return None;
        }
        match_reloads(sources, suffix, |r| self.slots.root(r))
    }
}

// Some(None) is the commit itself. None rejects the entire callee plan.
fn commit_step(
    op: &Op,
    current: Reg,
    place: Reg,
    source: u32,
    hooks: &Hooks,
) -> Option<Option<Reg>> {
    match *op {
        Op::Point { block, pos } if hooks.get(&(source, block, pos))?.is_empty() => {
            Some(Some(current))
        }
        Op::Copy { source, result } if source == current => Some(Some(result)),
        Op::Store { address, value } if address == place && value == current => Some(None),
        _ => None,
    }
}

fn match_reloads(
    captures: Vec<(usize, Reg, Reg)>,
    suffix: &[Op],
    root: impl Fn(Reg) -> Reg,
) -> Option<Vec<(usize, Reg, Reg)>> {
    let mut reloads = suffix.iter().filter(|op| !matches!(op, Op::Point { .. }));
    let mut plan = Vec::with_capacity(captures.len());
    for (slot, address, storage) in captures.into_iter().rev() {
        let Op::Load {
            address: from,
            result,
        } = *reloads.next()?
        else {
            return None;
        };
        // A saved snapshot live at the load interferes even when
        // the new result itself is dead. Never force a slot join.
        if from != address || root(result) != storage {
            return None;
        }
        plan.push((slot, storage, result));
    }
    Some(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_meter_event_or_stale_store_prevents_in_place_update() {
        let mut hooks = Hooks::new();
        let point = Op::Point { block: 5, pos: 2 };
        let key = (3, 5, 2);
        assert_eq!(commit_step(&point, 8, 4, 3, &hooks), None);
        hooks.insert(key, vec![]);
        assert_eq!(commit_step(&point, 8, 4, 3, &hooks), Some(Some(8)));
        hooks.insert(key, vec![Hook::Tick(9, None)]);
        assert_eq!(commit_step(&point, 8, 4, 3, &hooks), None);
        hooks.insert(key, vec![Hook::Shape(1, 7)]);
        assert_eq!(commit_step(&point, 8, 4, 3, &hooks), None);
        let store = Op::Store {
            address: 4,
            value: 8,
        };
        assert_eq!(commit_step(&store, 8, 4, 3, &hooks), Some(None));
        assert_eq!(commit_step(&store, 9, 4, 3, &hooks), None);
        assert_eq!(commit_step(&store, 8, 6, 3, &hooks), None);
    }

    #[test]
    fn a_single_snapshot_or_swapped_reload_rejects_the_whole_call() {
        let captured = vec![(1, 11, 5), (0, 10, 3)];
        let mut tail = [
            Op::Load {
                address: 10,
                result: 20,
            },
            Op::Load {
                address: 11,
                result: 21,
            },
        ];
        let disjoint = |r| if r == 20 { 3 } else { 5 };
        assert_eq!(
            match_reloads(captured.clone(), &tail, disjoint),
            Some(vec![(0, 3, 20), (1, 5, 21)])
        );
        // Old value in slot 5 stays live across the call, forcing slot 7.
        assert_eq!(
            match_reloads(captured.clone(), &tail, |r| if r == 20 { 3 } else { 7 }),
            None
        );
        tail.swap(0, 1);
        assert_eq!(
            match_reloads(captured, &tail, |r| if r == 21 { 3 } else { 5 }),
            None
        );
    }
}
