//! Narrow storage choices for arrays in verified, single-threaded code.
use super::*;

pub(super) const STACK_LIMIT: usize = 16 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Arrays {
    pub(super) large: Option<Reg>,
    parameter: Option<Reg>,
    multiple: Vec<Reg>,
    pub(super) nested: rustc_hash::FxHashMap<Reg, usize>,
    pub(super) read_candidates: Vec<(usize, Reg)>,
    pub(super) read_guards: Vec<(usize, Reg)>,
    pub(super) read_groups: Vec<(std::ops::Range<usize>, std::ops::Range<usize>)>,
    pub(super) locals: Vec<Option<Reg>>,
    pub(super) call_scratch: Vec<bool>,
    pub(super) write_candidates: Vec<(usize, Reg, Reg, bool)>,
    pub(super) reloaded: Vec<Reg>,
}

impl Arrays {
    pub(super) fn ordinal(&self, root: Reg) -> Option<usize> {
        if self.parameter == Some(root) {
            Some(0)
        } else {
            self.nested
                .get(&root)
                .copied()
                .or_else(|| self.multiple.iter().position(|&r| r == root))
        }
    }
}

#[derive(Clone, Copy)]
enum InoutPlace {
    Unknown,
    Parameter,
    UniqueLocal,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadSlot {
    Rows,
    PlainRows,
    EnumArray,
    Enum,
    TextSnapshot,
    ScalarArraySnapshot,
    Record,
    Other,
}

// Only arrays of records may lose a read copy. Other read captures and
// hidden results require disjoint private storage but keep their snapshots.
fn read_slot(p: &LoweredProgram, tagged: &[bool], ty: Repr) -> ReadSlot {
    let Some(id) = ty.aggregate_id() else {
        return ReadSlot::Other;
    };
    let layout = &p.layouts[id as usize];
    // Text may accompany a read but its descriptor keeps its snapshot.
    if !p.stream && layout.is_text {
        return ReadSlot::TextSnapshot;
    }
    let kind = if let Some(array) = layout.array {
        let Some(row) = array.element.aggregate_id() else {
            return if !p.stream
                && array.count != 0
                && array.stride != 0
                && array.element.scalar_kind().is_some()
                && !ty.needs_drop(&p.layouts)
            {
                ReadSlot::ScalarArraySnapshot
            } else {
                ReadSlot::Other
            };
        };
        let row = &p.layouts[row as usize];
        if array.count == 0 {
            return ReadSlot::Other;
        }
        if row.enum_schema.is_some() {
            ReadSlot::EnumArray
        } else if row.definition.is_some() && !row.fields.is_empty() {
            if tagged[id as usize] {
                ReadSlot::Rows
            } else if row.size != 0 && row.size == array.stride {
                // The same typed storage crosses the call. No packing or
                // interpretation of padding or inactive fields.
                ReadSlot::PlainRows
            } else {
                return ReadSlot::Other;
            }
        } else {
            return ReadSlot::Other;
        }
    } else if layout.enum_schema.is_some() {
        ReadSlot::Enum
    } else if layout.definition.is_some() && !layout.fields.is_empty() {
        ReadSlot::Record
    } else {
        return ReadSlot::Other;
    };
    // Even an inactive variant may require a drop.
    if p.stream || ty.needs_drop(&p.layouts) {
        ReadSlot::Other
    } else {
        kind
    }
}

// A read-only routine can consult a table without passing it on.
// Text inputs keep their private descriptors even when repeated.
pub(super) fn snapshot_reader(p: &LoweredProgram, f: &Function) -> bool {
    let sig = &f.signature;
    !f.locals.is_empty()
        && sig.result.scalar_kind().is_some()
        && sig
            .parameters
            .iter()
            .all(|(_, m, _)| *m == ParameterMode::Read)
        && sig.parameters.iter().any(|(ty, _, _)| {
            ty.aggregate_id()
                .is_some_and(|id| p.layouts[id as usize].is_text)
        })
        && !f.operations.iter().any(|op| {
            matches!(
                op,
                Op::ArraySet { .. }
                    | Op::Store { .. }
                    | Op::Load { .. }
                    | Op::ParameterAddress { .. }
            )
        })
}

// The leaf rule allows multiple reads of one type. For nested calls
// require distinct address types and only direct calls.
// Text and unrelated inouts retain their ordinary storage.
pub(super) fn read_borrows(
    p: &LoweredProgram,
    tagged: &[bool],
    credit_impossible: bool,
) -> Vec<bool> {
    let mut eligible = vec![false; p.functions.len()];
    if p.stream || !tagged.contains(&true) {
        return eligible;
    }
    let mut by_type = rustc_hash::FxHashMap::default();
    let mut classify = |ty| {
        *by_type
            .entry(ty)
            .or_insert_with(|| read_slot(p, tagged, ty))
    };
    for (ok, f) in eligible.iter_mut().zip(&p.functions) {
        let sig = &f.signature;
        let leaf = f.locals.is_empty();
        let reader = credit_impossible && snapshot_reader(p, f);
        // With no locals or calls the only possible store is through
        // ordinal zero of a distinct non-dropping record. Lend one table.
        let state = leaf
            && credit_impossible
            && sig
                .parameters
                .iter()
                .filter(|(_, m, _)| *m == ParameterMode::Inout)
                .count()
                == 1;
        // A read-only leaf may mix distinct non-dropping record tables.
        // A register enum result has no hidden destination. Its companion
        // enum array keeps its own snapshot, even when a row table is lent.
        let pair = leaf
            && credit_impossible
            && sig.result_wire.class == WireClass::ScalarPair
            && classify(sig.result) == ReadSlot::Enum;
        let mixed = leaf
            && credit_impossible
            && sig
                .parameters
                .iter()
                .all(|(_, mode, _)| *mode == ParameterMode::Read)
            && sig.parameters.iter().any(|&(ty, _, _)| {
                matches!(
                    (pair, classify(ty)),
                    (false, ReadSlot::PlainRows) | (true, ReadSlot::EnumArray)
                )
            });
        let mut addresses = rustc_hash::FxHashMap::default();
        let mut has_rows = false;
        // Nested calls can carry unrelated non-dropping values. Only
        // record arrays can be lent. Enum arrays keep their snapshots.
        // Keep array results and scalar-array inputs private. An enum
        // either has a separate hidden destination or returns in registers.
        let separate_result = !leaf
            && matches!(
                (sig.result_wire.class, classify(sig.result)),
                (
                    WireClass::Address,
                    ReadSlot::Record | ReadSlot::Enum | ReadSlot::ScalarArraySnapshot
                ) | (WireClass::ScalarPair, ReadSlot::Enum)
            );
        *ok = (sig.result.scalar_kind().is_some() || separate_result || (mixed && pair))
            && sig.parameters.iter().all(|&(ty, mode, ref w)| {
                if w.class != WireClass::Address {
                    return mode == ParameterMode::Read
                        && (ty.scalar_kind().is_some()
                            || (!leaf
                                && w.class == WireClass::ScalarPair
                                && matches!(classify(ty), ReadSlot::Enum | ReadSlot::Record)));
                }
                if state && mode == ParameterMode::Inout {
                    return classify(ty) == ReadSlot::Record;
                }
                if reader && classify(ty) == ReadSlot::TextSnapshot {
                    return true;
                }
                if (!leaf || mixed)
                    && ((separate_result && sig.result == ty)
                        || addresses.insert(ty, mode).is_some())
                {
                    return false;
                }
                let layout = ty.aggregate_id().map(|id| &p.layouts[id as usize]);
                if !leaf && mode == ParameterMode::Inout {
                    return layout.is_none_or(|l| l.array.is_none()) || !ty.needs_drop(&p.layouts);
                }
                if mode != ParameterMode::Read {
                    return false;
                }
                if !leaf && layout.is_some_and(|l| l.is_text) {
                    return true;
                }
                match classify(ty) {
                    ReadSlot::EnumArray if mixed && pair => true,
                    ReadSlot::Rows | ReadSlot::PlainRows if mixed => {
                        has_rows = true;
                        true
                    }
                    ReadSlot::Rows => {
                        if state && has_rows {
                            return false;
                        }
                        has_rows = true;
                        true
                    }
                    ReadSlot::PlainRows
                    | ReadSlot::Record
                    | ReadSlot::Enum
                    | ReadSlot::EnumArray
                    | ReadSlot::ScalarArraySnapshot => !leaf,
                    _ => false,
                }
            })
            && has_rows
            && !f.operations.iter().any(|op| match op {
                // The verifier gives base and result the same type. Slots
                // only coalesce equal types, so an update of a distinct
                // inout type cannot write a read root. Keep the final
                // immutable-root and caller checks even for these bodies.
                Op::ArraySet { result, .. } => f.types[*result as usize].is_none_or(|ty| {
                    // A local array of scalars cannot share a record array's slot.
                    addresses.get(&ty) != Some(&ParameterMode::Inout)
                        && (leaf || classify(ty) != ReadSlot::ScalarArraySnapshot)
                }),
                Op::Call {
                    function: Callee::Indirect(_),
                    ..
                } => true,
                Op::Call { .. } => leaf,
                Op::Request { .. }
                | Op::Drop { .. }
                | Op::LocalAddress { .. }
                | Op::Load { .. } => mixed,
                Op::Store { .. } => leaf && !state,
                Op::ParameterAddress { ordinal, .. } => leaf && (!state || *ordinal != 0),
                _ => false,
            })
            && !f
                .blocks
                .iter()
                .any(|b| verify::edges(&b.end).any(|e| e.target == 0));
    }
    storage::Analysis::filter_callers(p, &mut eligible);
    eligible
}

impl Emitter<'_> {
    // An additional virtual slot can invalidate duplicate_arguments.
    // Preserve that plan whenever credit might be possible. Otherwise
    // exclude both the captured type and its actual backing slot's type.
    fn private_arguments(&self) -> Option<rustc_hash::FxHashSet<Repr>> {
        let mut private = rustc_hash::FxHashSet::default();
        for (i, &ty) in self.f.locals.iter().enumerate() {
            if let Some(value) = self.storage.argument(i) {
                if !self.credit_impossible {
                    return None;
                }
                private.insert(ty);
                private.insert(self.repr(self.slots.root(value)));
            }
        }
        Some(private)
    }

    // Run after the complete read groups, before any local write redirection.
    pub(super) fn borrow_forwarded_tables(&mut self) {
        let sig = &self.f.signature;
        let entry = self
            .f
            .operands(self.f.blocks[0].parameters)
            .expect("verified parameters");
        let root = |r| self.slots.root(r);
        let mut forwarded = vec![false; self.f.types.len()];
        if let Some(private) = self.private_arguments() {
            // Outside those types a LocalAddress forwards a checked read
            // or copies to private scratch. The later write-candidate pass
            // excludes borrowed roots.
            for (&r, &(ty, mode, ref wire)) in entry.iter().zip(&sig.parameters) {
                if mode == ParameterMode::Read
                    && wire.class == WireClass::Address
                    && !private.contains(&ty)
                    && self.storage.return_offset(r).is_none()
                    && self.arrays.ordinal(r).is_none()
                    && self.arrays.large != Some(r)
                    && matches!(
                        read_slot(self.p, self.tagged, ty),
                        ReadSlot::Rows | ReadSlot::PlainRows
                    )
                {
                    forwarded[r as usize] = true;
                }
            }
            self.storage
                .borrow_inputs(self.f, entry, &root, &|r| forwarded[r as usize]);
            return;
        }
        // New virtual charges could invalidate duplicate_arguments. Keep
        // its original signature, update and complete-capture conditions.
        if sig.result.scalar_kind().is_none()
            || sig.parameters.iter().any(|&(ty, mode, _)| {
                mode == ParameterMode::Read
                    && ty.aggregate_id().is_some()
                    && !matches!(
                        read_slot(self.p, self.tagged, ty),
                        ReadSlot::TextSnapshot | ReadSlot::Rows
                    )
            })
        {
            return;
        }
        let inouts: rustc_hash::FxHashSet<_> = sig
            .parameters
            .iter()
            .filter_map(|&(ty, mode, _)| (mode == ParameterMode::Inout).then_some(ty))
            .collect();
        for &(slot, root) in &self.arrays.read_candidates {
            if self.arrays.locals[slot] == Some(root)
                && self.tagged_id(self.f.locals[slot]).is_some()
            {
                forwarded[root as usize] = true;
            }
        }
        for op in &self.f.operations {
            if let Op::ArraySet { result, .. } = *op
                && !inouts.contains(&self.repr(result))
            {
                return;
            }
            if let Op::LocalAddress { slot, initial, .. } = *op {
                let r = root(initial);
                if self.arrays.locals[slot as usize] != Some(r) {
                    forwarded[r as usize] = false;
                }
            }
        }
        self.storage
            .borrow_inputs(self.f, entry, &root, &|r| forwarded[r as usize]);
    }

    // After all private read captures have been decided, a forwarding
    // function can keep a table in the incoming place. Nothing here
    // changes the callee, the capture plan, or the original frame charge.
    pub(super) fn nested_tables(&self) -> Option<rustc_hash::FxHashMap<Reg, usize>> {
        let f = self.f;
        if self.p.stream || self.id == self.p.entry as usize || self.arrays.parameter.is_some() {
            return None;
        }
        let entry = f.operands(f.blocks[0].parameters).ok()?;
        let mut tables = rustc_hash::FxHashMap::default();
        let inouts = entry
            .iter()
            .zip(&f.signature.parameters)
            .filter(|(_, (_, mode, _))| *mode == ParameterMode::Inout);
        // Extend only a sole scalar-array destination. Its direct writes
        // cannot change eligibility of a sibling table or a stack credit.
        let mut scalar = None;
        let single = self.credit_impossible && inouts.clone().nth(1).is_none();
        for (ordinal, (&r, &(ty, _, _))) in inouts.enumerate() {
            let kind = read_slot(self.p, self.tagged, ty);
            if single && kind == ReadSlot::ScalarArraySnapshot {
                scalar = Some(ty);
            }
            if (matches!(kind, ReadSlot::Rows | ReadSlot::PlainRows) || scalar == Some(ty))
                && ty != f.signature.result
                && self.slots.root(r) == r
                && !self.storage.borrows(r)
                && self.storage.return_offset(r).is_none()
                && self.arrays.large != Some(r)
            {
                tables.insert(ty, (r, ordinal));
            }
        }
        if tables.is_empty() {
            return None;
        }
        for ty in self.private_arguments()? {
            tables.remove(&ty);
        }
        for &r in entry {
            let ty = self.repr(r);
            if tables.get(&ty).is_some_and(|&(root, _)| root != r) {
                tables.remove(&ty);
            }
        }
        // Copies and phi edges must be renamings of one physical slot.
        for (i, ty) in f.types.iter().enumerate() {
            if let Some(t) = ty
                && let Some(&(root, _)) = tables.get(t)
                && self.slots.root(i as Reg) != root
            {
                tables.remove(t);
            }
        }
        if tables.is_empty() {
            return None;
        }
        let mut places = vec![None; f.types.len()];
        for op in &f.operations {
            match *op {
                Op::ParameterAddress { result, ordinal } => {
                    places[result as usize] = Some(ordinal as usize)
                }
                // A nested call can now write a leaf before the whole-array
                // commit. Keep that array's pre-call SSA snapshot private.
                Op::IndexAddress { base, .. } => {
                    tables.remove(&self.repr(base).pointee()?);
                }
                // Keep unrelated scratch initializers and their charges.
                // A repeated array must not overwrite a candidate.
                Op::Repeat { result, .. } => {
                    let ty = self.repr(result);
                    match read_slot(self.p, self.tagged, ty) {
                        ReadSlot::EnumArray => {}
                        ReadSlot::ScalarArraySnapshot | ReadSlot::PlainRows
                            if self.credit_impossible && !tables.contains_key(&ty) => {}
                        _ => return None,
                    }
                }
                Op::Call {
                    function: Callee::Indirect(_),
                    ..
                } => return None,
                // No new scalar-array loans across a nested writeback.
                Op::Load { result, .. } if scalar == Some(self.repr(result)) => return None,
                Op::Copy { .. } | Op::Load { .. } | Op::ArraySet { .. } => {}
                _ => {
                    if let Some(r) = verify::result(op)
                        && let Some(t) = f.types[r as usize]
                    {
                        tables.remove(&t);
                    }
                }
            }
        }
        let mut forwarded = rustc_hash::FxHashMap::default();
        let mut last_call = rustc_hash::FxHashMap::default();
        for block in &f.blocks {
            // Match the whole reload run in argument order. The verifier
            // fixes each load type. No observation or panic can intervene
            // between a successful nested write and the SSA reload.
            let mut ops = f.operations[block.operations.clone()].iter();
            while let Some(op) = ops.next() {
                match *op {
                    Op::Call {
                        function: Callee::Direct(id),
                        arguments,
                        result,
                        ..
                    } => {
                        let sig = &self.p.functions[id as usize].signature;
                        for (arg, &(ty, mode, _)) in f
                            .call_arguments(arguments)
                            .ok()?
                            .iter()
                            .zip(&sig.parameters)
                        {
                            // A loaned read must never accompany a write of
                            // the same type. Require at most one use per call.
                            let table = tables.get(&ty);
                            if let Some(&(root, _)) = table
                                && (mode == ParameterMode::Take
                                    || last_call.insert(root, result) == Some(result))
                            {
                                return None;
                            }
                            if mode != ParameterMode::Inout {
                                continue;
                            }
                            let Op::Load { address, .. } = *ops.next()? else {
                                return None;
                            };
                            if address != arg.value {
                                return None;
                            }
                            if let Some(&(root, ordinal)) = table {
                                if places[address as usize] != Some(ordinal) {
                                    return None;
                                }
                                forwarded.insert(root, ordinal);
                            }
                        }
                    }
                    Op::ArraySet { result, .. } => {
                        let ty = self.repr(result);
                        let Some(&(root, ordinal)) = tables.get(&ty) else {
                            continue;
                        };
                        // The guard precedes the write. Besides same-slot renames,
                        // the success edge can carry one live text descriptor.
                        // Its private, untagged copy still runs in place and
                        // cannot observe the table or stop before the commit.
                        let private_text = |r| {
                            let repr = self.repr(r);
                            read_slot(self.p, self.tagged, repr) == ReadSlot::TextSnapshot
                                && self.tagged_id(repr).is_none()
                                && self.slots.root(r) == r
                                && r != root
                                && !self.storage.borrows(r)
                                && self.storage.return_offset(r).is_none()
                                && self.arrays.ordinal(r).is_none()
                                && self.arrays.large != Some(r)
                        };
                        let mut carried_text = false;
                        let mut current = result;
                        let mut tail = ops.clone();
                        let committed = loop {
                            match tail.next() {
                                Some(&Op::Copy { result, source })
                                    if source == current && self.slots.root(result) == root =>
                                {
                                    current = result;
                                }
                                Some(&Op::Copy { result, source })
                                    if self.credit_impossible
                                        && self.tagged_id(ty).is_some()
                                        && !carried_text
                                        && source != result
                                        && private_text(source)
                                        && private_text(result) =>
                                {
                                    carried_text = true;
                                }
                                Some(&Op::Store { address, value }) => {
                                    break value == current
                                        && places[address as usize] == Some(ordinal);
                                }
                                _ => break false,
                            }
                        };
                        if !committed || self.storage.update.is_some_and(|(r, _)| r == result) {
                            tables.remove(&ty);
                            forwarded.remove(&root);
                        } else if self.credit_impossible {
                            // A checked element write already commits to this exact
                            // inout. No nested call is needed to establish it.
                            forwarded.insert(root, ordinal);
                        }
                    }
                    // All eligible loads were consumed immediately above.
                    Op::Load { result, .. } if tables.contains_key(&self.repr(result)) => {
                        return None;
                    }
                    // Emission omits stores of forwarded roots. Prove
                    // each one already denotes the exact destination.
                    Op::Store { address, value }
                        if tables.get(&self.repr(value)).is_some_and(|&(_, ordinal)| {
                            places[address as usize] != Some(ordinal)
                        }) =>
                    {
                        return None;
                    }
                    _ => {}
                }
            }
        }
        Some(forwarded)
    }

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
                    Op::Call { .. } | Op::Stream { .. } | Op::IndexAddress { .. } => {
                        return Ok(None);
                    }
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

    // Match one contiguous suffix in reverse argument order. No instruction
    // may recycle a captured source before the call. Reject the whole group
    // if an address escapes or a root repeats. A mutable local must keep
    // separate storage and be reloaded immediately after the call.
    fn tagged_read_call(
        &self,
        prefix: &[Op],
        tail: &[Op],
        uses: &[u8],
        slots: &[u8],
        places: &[InoutPlace],
        classify: &mut impl FnMut(Repr) -> ReadSlot,
    ) -> Option<SmallVec<[(usize, Reg); 2]>> {
        let (call, after) = tail.split_first()?;
        let Op::Call {
            function: Callee::Direct(id),
            arguments,
            result,
            return_slot,
            ..
        } = *call
        else {
            return None;
        };
        let sig = &self.p.functions[id as usize].signature;
        let args = self.f.call_arguments(arguments).ok()?;
        let mut source = prefix.iter().rev();
        let mut captures = SmallVec::new();
        let mut roots = rustc_hash::FxHashSet::default();
        let mut scalar_array_result = false;
        let mut scalar_array_read = false;
        // Verification binds the return slot to the result type. invoke
        // writes to the result register, so check that root independently.
        if let Some(s) = return_slot {
            let slot = s.get() as usize - 1;
            if sig.result_wire.class != WireClass::Address || slots[slot] != 1 {
                return None;
            }
            let root = self.slots.root(result);
            // Owned destinations remain private guards. Admit text and
            // two-variant enums with one record payload, never a table.
            match classify(sig.result) {
                ReadSlot::Record | ReadSlot::Enum => {}
                ReadSlot::TextSnapshot if root == result => {}
                ReadSlot::ScalarArraySnapshot if root == result => scalar_array_result = true,
                ReadSlot::Other if root == result => {
                    let layout = &self.p.layouts[sig.result.aggregate_id()? as usize];
                    let [a, b] = layout.enum_schema.as_ref()?.variants.as_slice() else {
                        return None;
                    };
                    let id = a.payload.xor(b.payload)?.aggregate_id()?;
                    let record = &self.p.layouts[id as usize];
                    if record.definition.is_none() || record.fields.is_empty() {
                        return None;
                    }
                }
                _ => return None,
            }
            roots.insert(root);
            captures.push((slot, root));
        } else if sig.result.scalar_kind().is_none() {
            // Decoding a register result writes only its own SSA definition
            // after the call. No hidden address crosses the call.
            if sig.result_wire.class != WireClass::ScalarPair
                || !matches!(classify(sig.result), ReadSlot::Enum | ReadSlot::Record)
                || self.slots.root(result) != result
            {
                return None;
            }
            roots.insert(result);
        }
        // Keep the hidden destination private. It must have its own root
        // above and a different type from every mutable companion below.
        let guarded_result = return_slot.is_some()
            && self.slots.root(result) == result
            && matches!(
                classify(sig.result),
                ReadSlot::TextSnapshot | ReadSlot::Record
            );
        let mut inouts = rustc_hash::FxHashSet::default();
        // Reloads follow parameter order, but the captures are visited backwards.
        let mut reloads = sig
            .parameters
            .iter()
            .filter(|(_, mode, _)| *mode == ParameterMode::Inout)
            .count();
        for (a, (kind, mode, wire)) in args.iter().zip(&sig.parameters).rev() {
            match *mode {
                ParameterMode::Read if wire.class == WireClass::Address => {
                    let &Op::LocalAddress {
                        result,
                        slot,
                        initial,
                    } = source.next()?
                    else {
                        return None;
                    };
                    let slot = slot as usize;
                    let root = self.slots.root(initial);
                    if result != a.value
                        || uses[result as usize] != 1
                        || slots[slot] != 1
                        || !roots.insert(root)
                    {
                        return None;
                    }
                    match classify(*kind) {
                        ReadSlot::Rows
                        | ReadSlot::PlainRows
                        | ReadSlot::TextSnapshot
                        | ReadSlot::Record
                        | ReadSlot::Enum => {}
                        ReadSlot::EnumArray if return_slot.is_some() => {}
                        ReadSlot::ScalarArraySnapshot if *kind != sig.result => {
                            scalar_array_read = true;
                        }
                        _ => return None,
                    }
                    captures.push((slot, root));
                }
                ParameterMode::Read if kind.scalar_kind().is_some() => {}
                // encode reads the lanes before invoke, copying only active
                // payloads for tagged values. No record address escapes.
                ParameterMode::Read if wire.class == WireClass::ScalarPair => {
                    match classify(*kind) {
                        ReadSlot::Enum if return_slot.is_none() => {}
                        ReadSlot::Record
                            if (sig.result.scalar_kind().is_some() || guarded_result)
                                && roots.insert(self.slots.root(a.value)) => {}
                        _ => return None,
                    }
                }
                // Mutable companions keep their own storage. Require a
                // single capture, call and consecutive reload for a local.
                // Distinct types below also separate every reload from
                // the read roots, even after slot coalescing.
                ParameterMode::Inout => {
                    reloads -= 1;
                    let address = a.value as usize;
                    match places[address] {
                        InoutPlace::Parameter => {}
                        InoutPlace::UniqueLocal => {
                            let Op::Load {
                                address: loaded, ..
                            } = after.get(reloads)?
                            else {
                                return None;
                            };
                            if *loaded != a.value
                                || uses[address] != 2
                                || (sig.result.scalar_kind().is_none() && !guarded_result)
                            {
                                return None;
                            }
                        }
                        InoutPlace::Unknown => return None,
                    }
                    if (sig.result.scalar_kind().is_none() && sig.result == *kind)
                        || !inouts.insert(*kind)
                    {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        // Only extend hidden array returns for a separate scalar array
        // read. Both stay private guards, never forwarding candidates.
        if (scalar_array_result && !scalar_array_read)
            || captures
                .iter()
                .any(|&(slot, _)| inouts.contains(&self.f.locals[slot]))
        {
            return None;
        }
        Some(captures)
    }

    // Caller side. The verified address must be used only in this call and
    // its immediate reload. A saved snapshot forces a different reload root.
    fn exclusive_calls(&mut self, arrays: &mut Arrays) -> Result<(), NativeError> {
        let mut uses = vec![0u8; self.f.types.len()];
        // Share classification of locals and register results across calls.
        let (p, tagged) = (self.p, self.tagged);
        let mut by_type = rustc_hash::FxHashMap::default();
        let mut classify = |ty| {
            *by_type
                .entry(ty)
                .or_insert_with(|| read_slot(p, tagged, ty))
        };
        let mut readable = Vec::new();
        let mut places = Vec::new();
        if !self.p.stream && self.f.locals.iter().any(|&ty| self.tagged_id(ty).is_some()) {
            readable = self.f.locals.iter().copied().map(&mut classify).collect();
            if readable.contains(&ReadSlot::Rows) {
                places.resize(self.f.types.len(), InoutPlace::Unknown);
            }
        }
        let mut slots = vec![0u8; arrays.locals.len()];
        for op in &self.f.operations {
            match *op {
                Op::Call {
                    return_slot: Some(s),
                    ..
                } if self.p.stream || !places.is_empty() => {
                    let count = &mut slots[s.get() as usize - 1];
                    *count = count.saturating_add(1);
                }
                Op::ParameterAddress { result, .. } if !places.is_empty() => {
                    places[result as usize] = InoutPlace::Parameter;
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
            if !places.is_empty()
                && let Op::LocalAddress { result, slot, .. } = *op
                && slots[slot as usize] == 1
                && let Some(id) = self.f.locals[slot as usize].aggregate_id()
            {
                // Owned records are only companions, never lent. For arrays
                // use the cached non-dropping layout or a scalar element.
                let layout = &p.layouts[id as usize];
                if (layout.definition.is_some() && !layout.fields.is_empty())
                    || layout
                        .array
                        .is_some_and(|a| a.element.scalar_kind().is_some())
                    || matches!(
                        readable[slot as usize],
                        ReadSlot::Rows | ReadSlot::PlainRows | ReadSlot::EnumArray
                    )
                {
                    places[result as usize] = InoutPlace::UniqueLocal;
                }
            }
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
        let mut last_scratch = rustc_hash::FxHashMap::default();
        let mut locals = Vec::new();
        for block in &self.f.blocks {
            let ops = &self.f.operations[block.operations.clone()];
            let mut start = 0;
            for (i, op) in ops.iter().enumerate() {
                let since_call = &ops[start..i];
                if matches!(op, Op::Call { .. }) {
                    start = i + 1;
                }
                // A private snapshot is live from LocalAddress through its
                // sole direct read call. Require adjacent captures in this
                // block. No store, reload or return slot may use it.
                if !places.is_empty()
                    && let Op::Call {
                        function: Callee::Direct(id),
                        arguments,
                        result: call,
                        ..
                    } = *op
                {
                    let sig = &p.functions[id as usize].signature;
                    let args = self
                        .f
                        .call_arguments(arguments)
                        .map_err(|_| NativeError::Invalid("array call"))?;
                    let mut prefix = ops[..i].iter().rev();
                    for (arg, (ty, mode, wire)) in args.iter().zip(&sig.parameters).rev() {
                        if *mode == ParameterMode::Inout || wire.class != WireClass::Address {
                            continue;
                        }
                        let Some(&Op::LocalAddress { slot, result, .. }) = prefix.next() else {
                            break;
                        };
                        if arg.value != result {
                            break;
                        }
                        let slot = slot as usize;
                        // At most one scratch user per representation per
                        // call, including repeated reads of the same input.
                        if *mode == ParameterMode::Read
                            && uses[result as usize] == 1
                            && slots[slot] == 1
                            // Enum arrays stay copied, including the active
                            // payload. Keep hidden-result guards separate.
                            && (matches!(readable[slot], ReadSlot::Rows | ReadSlot::PlainRows)
                                || (readable[slot] == ReadSlot::EnumArray
                                    && sig.result.scalar_kind().is_some()))
                            && last_scratch.insert(*ty, call) != Some(call)
                        {
                            arrays.call_scratch.resize(slots.len(), false);
                            arrays.call_scratch[slot] = true;
                        }
                    }
                    // A local inout may share the same scratch pool only if
                    // captured after the previous call in this block and
                    // consumed by this call and its immediate reload alone.
                    // Match in order, including the reloads of parameters.
                    let mut captures =
                        since_call
                            .iter()
                            .enumerate()
                            .filter_map(|(at, op)| match *op {
                                Op::LocalAddress {
                                    result,
                                    slot,
                                    initial,
                                } => Some((result, slot as usize, initial, at)),
                                _ => None,
                            });
                    let mut reloads = ops[i + 1..].iter();
                    let mut parameter = false;
                    let mut complete = true;
                    locals.clear();
                    for (arg, (ty, mode, _)) in args.iter().zip(&sig.parameters) {
                        if *mode != ParameterMode::Inout {
                            continue;
                        }
                        let Some(&Op::Load { address, result }) = reloads.next() else {
                            complete = false;
                            break;
                        };
                        if address != arg.value {
                            complete = false;
                            break;
                        }
                        if matches!(places[arg.value as usize], InoutPlace::Parameter) {
                            parameter = true;
                            continue;
                        }
                        let Some((addr, slot, initial, at)) =
                            captures.find(|&(r, ..)| r == arg.value)
                        else {
                            complete = false;
                            break;
                        };
                        if uses[addr as usize] != 2 || slots[slot] != 1 {
                            continue;
                        }
                        let scratch =
                            matches!(readable[slot], ReadSlot::Rows | ReadSlot::PlainRows)
                                && last_scratch.insert(*ty, call) != Some(call);
                        if scratch {
                            arrays.call_scratch.resize(slots.len(), false);
                            arrays.call_scratch[slot] = true;
                        }
                        let root = self.slots.root(initial);
                        if (scratch
                            || matches!(
                                readable[slot],
                                ReadSlot::EnumArray | ReadSlot::ScalarArraySnapshot
                            ))
                            && self.slots.root(result) == root
                        {
                            locals.push((slot, root, result, *ty, at));
                        }
                    }
                    // Preserve the original mixed-call exemption for just the
                    // first tagged candidate. Additional loans retain their
                    // charges and must not disturb a possible stack credit.
                    if !locals.is_empty()
                        && (parameter || (self.credit_impossible && locals.len() > 1))
                    {
                        let first = locals
                            .iter()
                            .position(|&(slot, ..)| readable[slot] == ReadSlot::Rows);
                        // Nothing may recycle an initial root before its call.
                        // A unique type excludes aliasing with all arguments,
                        // the result and every preceding reload.
                        let start = since_call
                            .iter()
                            .rposition(|op| match *op {
                                Op::LocalAddress { .. }
                                | Op::ParameterAddress { .. }
                                | Op::Constant { .. } => false,
                                Op::Project { result, .. } => {
                                    self.repr(result).scalar_kind().is_none()
                                }
                                _ => true,
                            })
                            .map_or(0, |i| i + 1);
                        let mut unique = rustc_hash::FxHashMap::default();
                        for &(ty, _, _) in &sig.parameters {
                            unique.entry(ty).and_modify(|v| *v = false).or_insert(true);
                        }
                        for (j, &(slot, root, result, ty, at)) in locals.iter().enumerate() {
                            let charged = !parameter || first != Some(j);
                            // A matched prefix alone cannot authorize new loans.
                            if (!charged || (complete && self.credit_impossible))
                                && at >= start
                                && sig.result != ty
                                && unique[&ty]
                            {
                                arrays.write_candidates.push((slot, root, result, charged));
                            }
                        }
                    }
                }
                if !places.is_empty()
                    && let Some(captures) = self.tagged_read_call(
                        &ops[..i],
                        &ops[i..],
                        &uses,
                        &slots,
                        &places,
                        &mut classify,
                    )
                    && captures
                        .iter()
                        .any(|&(slot, _)| readable[slot] == ReadSlot::Rows)
                {
                    // Still require tagged rows in this call. Keep the
                    // complete group until the final storage plan is known.
                    let first = arrays.read_candidates.len();
                    let guard = arrays.read_guards.len();
                    for (slot, root) in captures {
                        if matches!(readable[slot], ReadSlot::Rows | ReadSlot::PlainRows) {
                            arrays.read_candidates.push((slot, root));
                        } else {
                            arrays.read_guards.push((slot, root));
                        }
                    }
                    arrays.read_groups.push((
                        first..arrays.read_candidates.len(),
                        guard..arrays.read_guards.len(),
                    ));
                }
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

#[cfg(all(test, anvl_native_sdk))]
#[test]
fn tagged_read_refuses_a_drop_in_an_inactive_variant() {
    let mut p = super::super::conformance::lowered(
        "module main;
        enum Mark { Empty, Wide(u64), }
        struct Row { item:Mark, }
        fn peek(a:[Row;4],i:usize)->u64 !{panic} {
            match a[i].item {Mark::Empty=>0_u64, Mark::Wide(n)=>n,}
        }
        fn main(i:usize)->u64 !{panic,alloc} {
            let b=box(1_u64);
            let a=[Row {item:Mark::Empty};4];
            peek(a,i)+unbox(take b)
        }",
    )
    .program;
    let eligible = |p: &LoweredProgram| {
        let locals = &p.functions[p.entry as usize].locals;
        assert_eq!(locals.len(), 1);
        read_slot(p, &aggregate::tagged_layouts(p), locals[0]) == ReadSlot::Rows
    };
    assert!(eligible(&p));
    // Same-width ownership substitution only in the analysis, never emitted.
    let boxed = p
        .layouts
        .iter()
        .position(|l| l.box_element.is_some())
        .unwrap();
    let schema = p
        .layouts
        .iter_mut()
        .find_map(|l| l.enum_schema.as_mut())
        .unwrap();
    schema.variants[1].payload = Some(Repr::aggregate(boxed as u32));
    assert!(!eligible(&p));
}

#[cfg(all(test, anvl_native_sdk))]
#[test]
fn write_each_mismatched_tail_keeps_the_original_single_table_plan() {
    let mut budget = anvl_semantic::AdmissionBudget::new(
        anvl_semantic::AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap(),
    );
    let input = b"module main;
        enum Mark { Empty, Wide(u64), }
        struct Row { item:Mark, }
        fn edit(inout n:u64,inout a:[Row;8],inout b:[u64;8],inout x:u64,inout y:u64,i:usize,again:bool) !{panic} {
            if again { edit(inout n,inout a,inout b,inout x,inout y,i,false); };
            n=n+1_u64;
            a[i]=Row {item:Mark::Wide(n)};
            b[i]=x+y;
            x=n;
            y=b[i];
        }
        fn visit(inout n:u64,i:usize)->u64 !{panic} {
            var a=[Row {item:Mark::Empty};8];
            var b=[2_u64;8];
            var x=3_u64;
            var y=4_u64;
            edit(inout n,inout a,inout b,inout x,inout y,i,true);
            let v=match a[i].item {Mark::Empty=>0_u64,Mark::Wide(z)=>z,};
            v+b[i]+x+y
        }
        fn main(i:usize)->u64 !{panic} {
            var n=0_u64;
            visit(inout n,i)
        }";
    let source = anvl_elaborate::compile_source_with_admission(
        input,
        anvl_runtime::TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap();
    let mut p = crate::shared::lower(
        &source.program,
        Target::DarwinX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let check = |p, expected: usize| {
        let verified =
            crate::shared::verify(&source.program, p, Limits::default(), NonZeroUsize::MIN)
                .unwrap();
        let ir = emit_hosted_llvm(&verified).unwrap();
        let locals = |bytes| {
            ir.lines()
                .filter(|line| {
                    line.contains("%local") && line.contains(&format!("alloca i8, i64 {bytes},"))
                })
                .count()
        };
        assert_eq!(locals(128), 0); // Existing mixed-call exemption for a.
        assert_eq!(locals(64), expected);
    };
    check(p.clone(), 0);
    // Reorder only the final two independent scalar loads, including
    // their definitions. The earlier table reloads still match.
    let visit = p
        .functions
        .iter_mut()
        .find(|f| f.signature.parameters.len() == 2)
        .unwrap();
    let call = visit
        .operations
        .iter()
        .position(|op| matches!(op, Op::Call { .. }))
        .unwrap();
    assert!(
        visit.operations[call + 1..=call + 5]
            .iter()
            .all(|op| matches!(op, Op::Load { .. }))
    );
    visit.operations.swap(call + 4, call + 5);
    visit.origins.swap(call + 4, call + 5);
    check(p, 1);
}
