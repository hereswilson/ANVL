//! Narrow storage choices for plain arrays in verified, single-threaded code.
use super::*;

pub(super) const STACK_LIMIT: usize = 16 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Arrays {
    pub(super) large: Option<Reg>,
    pub(super) parameter: Option<Reg>,
    pub(super) locals: Vec<Option<Reg>>,
    pub(super) reloaded: Vec<Reg>,
}

impl Emitter<'_> {
    fn plain_array(&self, r: Repr) -> bool {
        r.aggregate_id().is_some_and(|id| {
            self.p.layouts[id as usize].array.is_some()
                && !self.tagged[id as usize]
                && !r.needs_drop(&self.p.layouts)
        })
    }

    pub(super) fn array_storage(&self, ir: &mut String) -> Result<Arrays, NativeError> {
        let mut arrays = Arrays {
            parameter: self.exclusive_parameter()?,
            locals: vec![None; self.f.locals.len()],
            ..Arrays::default()
        };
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
    fn exclusive_parameter(&self) -> Result<Option<Reg>, NativeError> {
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
        let place = self.f.operations.iter().find_map(|op| match *op {
            Op::ParameterAddress { result, ordinal: 0 } => Some(result),
            _ => None,
        });
        if self
            .f
            .types
            .iter()
            .enumerate()
            .any(|(i, t)| *t == Some(*ty) && self.slots.root(i as Reg) != root)
        {
            return Ok(None);
        }
        for block in &self.f.blocks {
            let mut pending = false;
            for op in &self.f.operations[block.operations.clone()] {
                match *op {
                    Op::Call { .. } => return Ok(None),
                    Op::Copy { result, source }
                        if self.slots.root(result) == root && self.slots.root(source) == root => {}
                    Op::Store { address, value }
                        if pending && Some(address) == place && self.slots.root(value) == root =>
                    {
                        pending = false
                    }
                    Op::Store { .. } => return Ok(None),
                    _ if pending => return Ok(None),
                    Op::ArraySet { base, result, .. }
                        if self.slots.root(base) == root && self.slots.root(result) == root =>
                    {
                        pending = true
                    }
                    _ if verify::result(op).is_some_and(|r| self.slots.root(r) == root) => {
                        return Ok(None);
                    }
                    _ => {}
                }
            }
            if pending {
                return Ok(None);
            }
        }
        Ok(Some(root))
    }

    // Caller side. The verified address must be used only in this call and
    // its immediate reload. A saved snapshot forces a different reload root.
    fn exclusive_calls(&self, arrays: &mut Arrays) -> Result<(), NativeError> {
        let mut uses = vec![0u8; self.f.types.len()];
        let mut slots = vec![0u8; arrays.locals.len()];
        for op in &self.f.operations {
            match *op {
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
        for block in &self.f.blocks {
            let ops = &self.f.operations[block.operations.clone()];
            for (i, op) in ops.iter().enumerate() {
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
