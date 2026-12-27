//! Narrow storage choices for plain arrays in verified, single-threaded code.
use super::*;

pub(super) const STACK_LIMIT: usize = 16 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Arrays {
    pub(super) large: Option<Reg>,
    parameter: Option<Reg>,
    multiple: Vec<Reg>,
    pub(super) locals: Vec<Option<Reg>>,
    pub(super) reloaded: Vec<Reg>,
}

impl Arrays {
    pub(super) fn ordinal(&self, root: Reg) -> Option<usize> {
        if self.parameter == Some(root) {
            Some(0)
        } else {
            self.multiple.iter().position(|&r| r == root)
        }
    }
}

impl Emitter<'_> {
    pub(super) fn plain_array(&self, r: Repr) -> bool {
        r.aggregate_id().is_some_and(|id| {
            self.p.layouts[id as usize].array.is_some()
                && !self.tagged[id as usize]
                && !r.needs_drop(&self.p.layouts)
        })
    }

    pub(super) fn array_storage(&mut self, ir: &mut String) -> Result<Arrays, NativeError> {
        let mut arrays = Arrays {
            locals: vec![None; self.f.locals.len()],
            ..Arrays::default()
        };
        arrays.parameter = self.exclusive_parameter(&mut arrays.reloaded)?;
        if self.p.stream
            && let Some(roots) = self.stream_parameters()
        {
            for &root in &roots {
                let ty = self.repr(root);
                self.account_slot(self.size(ty), self.alignment(ty));
            }
            arrays.multiple = roots;
        }
        // A hosted worker enters once and terminates on return or panic.
        // A leaf entry cannot re-enter. Reserve at most one private zero-fill
        // region, retaining the original initializer and the normal stack cap.
        if self.id == self.p.entry as usize
            && matches!(self.p.target, Target::WindowsX64V2 | Target::LinuxX64V2)
            && !self
                .f
                .operations
                .iter()
                .any(|op| matches!(op, Op::Call { .. }))
        {
            for (i, repr) in self.f.types.iter().enumerate() {
                if let Some(r) = repr
                    && self.slots.root(i as Reg) == i as Reg
                    && self.plain_array(*r)
                    && (STACK_LIMIT + 1..=64 * 1024 * 1024).contains(&self.size(*r))
                {
                    writeln!(
                        ir,
                        "@entry_array = private global [{} x i8] zeroinitializer, align 16",
                        self.size(*r)
                    )
                    .unwrap();
                    arrays.large = Some(i as Reg);
                    break;
                }
            }
        }
        if !self.f.locals.is_empty() {
            self.exclusive_calls(&mut arrays)?;
        }
        Ok(arrays)
    }

    // Callee side. In-place writes require a single SSA storage group for
    // the array and an immediate commit for EVERY mutation. A local derived
    // from a dead argument can share its slot without being a write through
    // the argument, so liveness by itself is insufficient.
    fn exclusive_parameter(&mut self, reloaded: &mut Vec<Reg>) -> Result<Option<Reg>, NativeError> {
        let mut params = self
            .f
            .signature
            .parameters
            .iter()
            .enumerate()
            .filter(|(_, (_, mode, _))| *mode == ParameterMode::Inout);
        let Some((index, (ty, _, _))) = params.next() else {
            return Ok(None);
        };
        if params.next().is_some() || !self.plain_array(*ty) {
            return Ok(None);
        }
        let entry = self
            .f
            .operands(self.f.blocks[0].parameters)
            .map_err(|_| NativeError::Invalid("entry parameters"))?;
        let root = self.slots.root(entry[index]);
        let ty = *ty;
        let mut places = self.f.operations.iter().filter_map(|op| match *op {
            Op::ParameterAddress { result, ordinal: 0 } => Some(result),
            _ => None,
        });
        // The entry commit address and a nested access token can be
        // distinct SSA registers for the same parameter ordinal.
        let place = places.next();
        let nested = places.next();
        if self.p.stream
            && (place.is_none()
                || places.next().is_some()
                || self.f.signature.result_wire.class == WireClass::Address)
        {
            return Ok(None);
        }
        // Repeated nested accesses each get their own SSA address, but
        // only ParameterAddress(0) denotes the actual caller's buffer.
        let others: rustc_hash::FxHashSet<_> = places.collect();
        let mut reloads = Regs::new();
        let mut account_entry = false;
        for block in &self.f.blocks {
            let mut pending = None;
            let body = &self.f.operations[block.operations.clone()];
            let mut ops = body.iter();
            while let Some(op) = ops.next() {
                match *op {
                    Op::Copy { result, source }
                        if self.repr(result) == ty
                            && self.slots.root(source) == self.slots.root(result) => {}
                    Op::Store { address, value }
                        if pending == Some(self.slots.root(value)) && Some(address) == place =>
                    {
                        pending = None
                    }
                    Op::Store { .. } => return Ok(None),
                    _ if pending.is_some() => return Ok(None),
                    Op::ArraySet { base, result, .. }
                        if self.repr(base) == ty
                            && self.slots.root(base) == self.slots.root(result) =>
                    {
                        if self.p.stream {
                            // Follow the actual SSA value through the checked success edge.
                            if !self.immediate_commit(&mut ops, result, place) {
                                return Ok(None);
                            }
                            account_entry = true;
                        } else {
                            pending = Some(self.slots.root(result));
                        }
                    }
                    Op::Call {
                        function: Callee::Direct(id),
                        arguments,
                        result,
                        return_slot,
                        ..
                    } => {
                        account_entry = true;
                        let args = self
                            .f
                            .call_arguments(arguments)
                            .map_err(|_| NativeError::Invalid("array call"))?;
                        let sig = &self.p.functions[id as usize].signature;
                        if return_slot.is_some() {
                            let prefix = &body[..body.len() - ops.len() - 1];
                            if self.p.stream || !self.record_step(sig, args, result, prefix.last())
                            {
                                return Ok(None);
                            }
                            continue;
                        }
                        if self.repr(result).scalar_kind().is_none() {
                            return Ok(None);
                        }
                        let mut passed = false;
                        for (arg, &(kind, mode, _)) in args.iter().zip(&sig.parameters) {
                            if mode == ParameterMode::Read && kind.scalar_kind().is_some() {
                                continue;
                            }
                            // No second address, indirect argument, or intervening use.
                            if mode != ParameterMode::Inout
                                || kind != ty
                                || passed
                                || (![place, nested].contains(&Some(arg.value))
                                    && !others.contains(&arg.value))
                                || (self.p.stream
                                    && (!reloads.is_empty() || nested != Some(arg.value)))
                            {
                                return Ok(None);
                            }
                            let Some(&Op::Load { result, address }) = ops.next() else {
                                return Ok(None);
                            };
                            if address != arg.value
                                || !self.immediate_commit(&mut ops, result, place)
                            {
                                return Ok(None);
                            }
                            passed = true;
                            reloads.push(result);
                        }
                    }
                    Op::Call { .. } | Op::Stream { .. } => return Ok(None),
                    _ if verify::result(op)
                        .is_some_and(|r| self.f.types[r as usize] == Some(ty)) =>
                    {
                        return Ok(None);
                    }
                    _ => {}
                }
            }
            if pending.is_some() {
                return Ok(None);
            }
        }
        if reloads.len() > 1 {
            // Every nested call wrote the same place and committed its exact
            // reload. No saved version may be live across any of those writes.
            if self.f.signature.result.scalar_kind().is_none()
                || !self.slots.join_versions(self.f, ty, root, &reloads)
            {
                return Ok(None);
            }
            // As for one nested call, reserve the entry and a reload. The
            // disjointness proof lets all reloads use the same storage.
            self.account_slot(self.size(ty), self.alignment(ty));
            self.account_slot(self.size(ty), self.alignment(ty));
            reloaded.extend(reloads);
            return Ok(Some(root));
        }
        let second = reloads
            .first()
            .map(|&r| self.slots.root(r))
            .filter(|&r| r != root);
        if self.f.types.iter().enumerate().any(|(i, t)| {
            *t == Some(ty)
                && self.slots.root(i as Reg) != root
                && Some(self.slots.root(i as Reg)) != second
        }) {
            return Ok(None);
        }
        if let Some(other) = second {
            // All edges of this type already have coalescing preferences.
            // With no interference their original roots agree on each edge.
            if !self.slots.join_reload(ty, root, other) {
                return Ok(None);
            }
            self.account_slot(self.size(ty), self.alignment(ty));
        }
        if account_entry {
            // Preserve the original entry allocation even for leaf stream writers.
            self.account_slot(self.size(ty), self.alignment(ty));
        }
        reloaded.extend(reloads);
        Ok(Some(root))
    }

    // One small, flat state record passed and returned by address, plus
    // scalar reads. The local or its forwarded initial value and the call
    // result are distinct from one another and from the plain array.
    fn record_step(
        &self,
        sig: &Signature,
        args: &[Argument],
        result: Reg,
        prev: Option<&Op>,
    ) -> bool {
        let Some(Op::LocalAddress {
            result: addr,
            initial,
            ..
        }) = prev
        else {
            return false;
        };
        let Some(id) = sig.result.aggregate_id() else {
            return false;
        };
        let Some(((kind, ParameterMode::Read, _), tail)) = sig.parameters.split_first() else {
            return false;
        };
        let layout = &self.p.layouts[id as usize];
        layout.size <= 16
            && !layout.fields.is_empty()
            && layout.fields.len() <= 16
            && layout
                .fields
                .iter()
                .all(|field| field.repr.scalar_kind().is_some())
            && args.first().is_some_and(|a| a.value == *addr)
            && self.slots.root(*initial) != self.slots.root(result)
            && *kind == sig.result
            && tail
                .iter()
                .all(|(r, m, _)| *m == ParameterMode::Read && r.scalar_kind().is_some())
    }

    // Checked success can also project a scalar call result. Points remain
    // in the emitted code: only a proven empty hook list may precede a commit.
    fn immediate_commit(
        &self,
        ops: &mut std::slice::Iter<'_, Op>,
        mut current: Reg,
        place: Option<Reg>,
    ) -> bool {
        for op in ops {
            match *op {
                Op::Point { block, pos }
                    if self.p.stream
                        && self
                            .hooks
                            .and_then(|h| h.get(&(self.f.source_index, block, pos)))
                            .is_some_and(Vec::is_empty) => {}
                Op::Copy { result, .. } if self.repr(result).scalar_kind().is_some() => {}
                Op::Copy { result, source }
                    if source == current && self.slots.root(result) == self.slots.root(current) =>
                {
                    current = result
                }
                Op::Store { address, value } => return Some(address) == place && value == current,
                _ => return false,
            }
        }
        false
    }

    // Caller side. The verified address must be used only in this call and
    // its immediate reload. A saved snapshot forces a different reload root.
    fn exclusive_calls(&mut self, arrays: &mut Arrays) -> Result<(), NativeError> {
        let mut uses = vec![0u8; self.f.types.len()];
        let mut slots = vec![0u8; arrays.locals.len()];
        for op in &self.f.operations {
            match *op {
                Op::Call {
                    return_slot: Some(s),
                    ..
                } if self.p.stream => {
                    let count = &mut slots[s.get() as usize - 1];
                    *count = count.saturating_add(1);
                }
                Op::LocalAddress { slot, .. } => {
                    let count = &mut slots[slot as usize];
                    *count = count.saturating_add(1);
                }
                Op::Load { address, .. } | Op::Store { address, .. } => {
                    let count = &mut uses[address as usize];
                    *count = count.saturating_add(1);
                }
                _ => {}
            }
        }
        for op in &self.f.operations {
            if let Op::Call { arguments, .. } = *op {
                for a in self
                    .f
                    .call_arguments(arguments)
                    .map_err(|_| NativeError::Invalid("array call"))?
                {
                    let count = &mut uses[a.value as usize];
                    *count = count.saturating_add(1);
                }
            }
        }
        let stream_caller = self.p.stream
            && arrays.large.is_none()
            && self
                .f
                .signature
                .parameters
                .iter()
                .all(|(_, m, _)| *m == ParameterMode::Read);
        for block in &self.f.blocks {
            let ops = &self.f.operations[block.operations.clone()];
            for (i, op) in ops.iter().enumerate() {
                if stream_caller
                    && let Some(plan) =
                        self.stream_call_storage(&ops[..i], op, &ops[i + 1..], &uses, &slots)
                {
                    for (slot, root, result) in plan {
                        let ty = self.f.locals[slot];
                        self.account_slot(self.size(ty), self.alignment(ty));
                        arrays.locals[slot] = Some(root);
                        arrays.reloaded.push(result);
                    }
                    continue;
                }
                let Op::LocalAddress {
                    result: addr,
                    slot,
                    initial,
                } = *op
                else {
                    continue;
                };
                if slots[slot as usize] != 1
                    || uses[addr as usize] != 2
                    || !self.plain_array(self.repr(initial))
                {
                    continue;
                }
                let mut next = ops[i + 1..]
                    .iter()
                    .skip_while(|op| matches!(op, Op::Constant { .. }));
                let (
                    Some(Op::Call {
                        arguments,
                        return_slot: None,
                        ..
                    }),
                    Some(Op::Load { address, result }),
                ) = (next.next(), next.next())
                else {
                    continue;
                };
                let args = self
                    .f
                    .call_arguments(*arguments)
                    .map_err(|_| NativeError::Invalid("array call"))?;
                let root = self.slots.root(initial);
                if *address == addr
                    && self.slots.root(*result) == root
                    && args.iter().any(|a| a.value == addr)
                    && args
                        .iter()
                        .all(|a| a.value == addr || self.repr(a.value).scalar_kind().is_some())
                {
                    arrays.locals[slot as usize] = Some(root);
                    arrays.reloaded.push(*result);
                }
            }
        }
        Ok(())
    }
}
