//! Share storage for large, plain SSA values only when their lifetimes
//! permit it. No address registers, local storage or caller memory participate.
use super::*;

// A single bitset bounds both the interference graph and the work per edge.
// Larger functions still compile with the ordinary distinct-slot lowering.
#[derive(Default)]
pub(super) struct Slots {
    roots: Vec<Reg>,
    disjoint: Option<Repr>,
}

fn bits(mut set: u128) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if set == 0 {
            return None;
        }
        let i = set.trailing_zeros() as usize;
        set &= set - 1;
        Some(i)
    })
}

#[derive(Default)]
struct Flow {
    params: u128,
    uses: u128,
    defs: u128,
    exit: u128,
    live_in: u128,
}

impl Slots {
    pub(super) fn root(&self, r: Reg) -> Reg {
        self.roots.get(r as usize).copied().unwrap_or(r)
    }

    // The caller has proved that the two groups are the same inout
    // place across a direct call and its immediate reload.
    pub(super) fn join_reload(&mut self, ty: Repr, old: Reg, reload: Reg) -> bool {
        if self.disjoint != Some(ty) {
            return false;
        }
        for root in &mut self.roots {
            if *root == reload {
                *root = old;
            }
        }
        true
    }

    // Merge only the entry and its proved reload groups. The certificate
    // covers every name of this type across all edges, including dead phi
    // destinations. Check the entire set before changing any root.
    pub(super) fn join_versions(
        &mut self,
        f: &Function,
        ty: Repr,
        entry: Reg,
        reloads: &[Reg],
    ) -> bool {
        if self.disjoint != Some(ty) {
            return false;
        }
        let mut allowed = vec![false; self.roots.len()];
        allowed[entry as usize] = true;
        for &r in reloads {
            allowed[self.root(r) as usize] = true;
        }
        if f.types
            .iter()
            .zip(&self.roots)
            .any(|(t, &r)| *t == Some(ty) && !allowed[r as usize])
        {
            return false;
        }
        for r in &mut self.roots {
            if allowed[*r as usize] {
                *r = entry;
            }
        }
        true
    }

    pub(super) fn plan(
        f: &Function,
        p: &LoweredProgram,
        tagged: &[bool],
        hooks: Option<&Hooks>,
    ) -> Result<Self, NativeError> {
        let mut candidates = Vec::new();
        for (r, ty) in f.types.iter().enumerate() {
            if let Some(repr) = ty
                && let Some(id) = repr.aggregate_id()
            {
                let layout = &p.layouts[id as usize];
                if layout.size >= 32 && !tagged[id as usize] && !repr.needs_drop(&p.layouts) {
                    if candidates.len() == 128 {
                        return Ok(Self::default());
                    }
                    candidates.push(r as Reg);
                }
            }
        }
        if candidates.len() < 2 {
            return Ok(Self::default());
        }
        let mut masks = vec![0u128; f.types.len()];
        for (i, &r) in candidates.iter().enumerate() {
            masks[r as usize] = 1u128 << i;
        }
        // Copies name the same immutable SSA value. Every use of either
        // name keeps the original live, even across a loop or later mutation.
        for op in &f.operations {
            if let Op::Copy { result, source } = *op {
                let a = masks[result as usize];
                let b = masks[source as usize];
                if a != 0 && a != b {
                    for &r in &candidates {
                        let m = &mut masks[r as usize];
                        if *m == a.max(b) {
                            *m = a.min(b);
                        }
                    }
                }
            }
        }
        let mask = |r: Reg| masks[r as usize];
        let operands = |list| {
            f.operands(list)
                .map_err(|_| NativeError::Invalid("slot operands"))
        };
        let mut ops = Vec::with_capacity(f.operations.len());
        let mut preferences = Vec::new();
        let mut initial_values = vec![None; f.types.len()];
        for op in &f.operations {
            let def = verify::result(op).map_or(0, mask);
            let uses = match *op {
                Op::Stream { args, .. } => operands(args)?.iter().fold(0, |set, &r| set | mask(r)),
                Op::Point { block, pos } => hooks
                    .and_then(|h| h.get(&(f.source_index, block, pos)))
                    .ok_or(NativeError::Invalid("missing stream point"))?
                    .iter()
                    .fold(0, |set, hook| match *hook {
                        Hook::Shape(_, r) => set | mask(r),
                        Hook::Tick(..) => set,
                    }),
                Op::Copy { .. } => {
                    ops.push((0, 0));
                    continue;
                }
                Op::ArraySet { base, value, .. } => {
                    if def != 0 {
                        preferences.push((def, mask(base)));
                    }
                    mask(base) | mask(value)
                }
                Op::Index { base, .. }
                | Op::Project { base, .. }
                | Op::Payload { base, .. }
                | Op::ReadTag { base, .. } => mask(base),
                Op::Store { value, .. } | Op::Drop { value, .. } => mask(value),
                Op::LocalAddress {
                    initial, result, ..
                } => {
                    initial_values[result as usize] = Some(initial);
                    mask(initial)
                }
                Op::Load { address, .. } => {
                    // As with a loop edge, the reloaded value may reuse the
                    // initial storage only when no snapshot is live across it.
                    if def != 0
                        && let Some(old) = initial_values[address as usize]
                    {
                        preferences.push((def, mask(old)));
                    }
                    0
                }
                Op::NewBox { initial, .. } => mask(initial),
                Op::Repeat { seed, .. } => mask(seed),
                Op::Variant { payload, .. } => payload.map_or(0, mask),
                Op::Compose { fields, .. } => {
                    operands(fields)?.iter().fold(0, |set, &r| set | mask(r))
                }
                Op::Call { arguments, .. } => f
                    .call_arguments(arguments)
                    .map_err(|_| NativeError::Invalid("slot call"))?
                    .iter()
                    .fold(0, |set, a| set | mask(a.value)),
                // The remaining verified operands are scalars, addresses,
                // callable pointers, text or boxes.
                Op::Function { .. }
                | Op::FunctionView { .. }
                | Op::TextLiteral { .. }
                | Op::TextEqual { .. }
                | Op::TextLength { .. }
                | Op::TextScalar { .. }
                | Op::TextExtent { .. }
                | Op::SliceExtent { .. }
                | Op::Request { .. }
                | Op::Succeeded { .. }
                | Op::NewText { .. }
                | Op::NewSlice { .. }
                | Op::Unbox { .. }
                | Op::Contents { .. }
                | Op::Constant { .. }
                | Op::Impossible { .. }
                | Op::FitsConversion { .. }
                | Op::CheckedCast { .. }
                | Op::Primitive { .. }
                | Op::CanonicalNaN { .. }
                | Op::ParameterAddress { .. }
                | Op::Release { .. } => 0,
            };
            ops.push((def, uses));
        }
        let mut flow = Vec::with_capacity(f.blocks.len());
        for b in &f.blocks {
            let mut x = Flow::default();
            for &r in operands(b.parameters)? {
                x.params |= mask(r);
            }
            x.defs = x.params;
            for &(def, uses) in &ops[b.operations.clone()] {
                x.uses |= uses & !x.defs;
                x.defs |= def;
            }
            if let End::Return(r) = b.end {
                x.exit |= mask(r);
            }
            for edge in verify::edges(&b.end) {
                let params = operands(f.blocks[edge.target as usize].parameters)?;
                for (&src, &dst) in operands(edge.arguments)?.iter().zip(params) {
                    x.exit |= mask(src);
                    if mask(dst) != 0 {
                        preferences.push((mask(dst), mask(src)));
                    }
                }
            }
            flow.push(x);
        }

        // A bounded fixed point. Never use an incomplete solution.
        let mut changed = true;
        for _ in 0..32 {
            changed = false;
            for (i, b) in f.blocks.iter().enumerate().rev() {
                let live = verify::edges(&b.end)
                    .fold(flow[i].exit, |m, e| m | flow[e.target as usize].live_in);
                let x = &mut flow[i];
                x.exit = live;
                let input = x.uses | (live & !x.defs);
                changed |= input != x.live_in;
                x.live_in = input;
            }
            if !changed {
                break;
            }
        }
        if changed {
            return Ok(Self::default());
        }

        let mut conflicts = [0u128; 128];
        let mut interfere = |defs: u128, live: u128| {
            for i in bits(defs) {
                conflicts[i] |= live;
                for j in bits(live) {
                    conflicts[j] |= 1 << i;
                }
            }
        };
        for (b, x) in f.blocks.iter().zip(flow) {
            let mut live = x.exit;
            for &(def, uses) in ops[b.operations.clone()].iter().rev() {
                interfere(def, live & !def);
                live = uses | (live & !def);
            }
            // Edge copies are parallel. Even a dead destination is written.
            interfere(x.params, live | x.params);
        }
        // Join only same-type preferences supplied by the verifier. Account
        // for every member of a previously joined group, not just the pair.
        let mut groups: [u128; 128] = std::array::from_fn(|i| 1u128 << i);
        for (a, b) in preferences {
            let a = groups[a.trailing_zeros() as usize];
            let b = groups[b.trailing_zeros() as usize];
            if a != b && bits(a).all(|i| conflicts[i] & b == 0) {
                for i in bits(a | b) {
                    groups[i] = a | b;
                }
            }
        }
        let mut roots = (0..f.types.len() as Reg).collect::<Vec<_>>();
        for &r in &candidates {
            let group = groups[mask(r).trailing_zeros() as usize];
            roots[r as usize] = candidates[group.trailing_zeros() as usize];
        }
        // ParameterAddress has no LocalAddress initializer, so a reload
        // may form a separate group. Keep a certificate only if no
        // distinct values of the inout type interfere, including across
        // edges. A real snapshot conflicts even with a dead reload.
        let disjoint = f
            .signature
            .parameters
            .iter()
            .find(|(_, mode, _)| *mode == ParameterMode::Inout)
            .map(|&(ty, _, _)| ty)
            .filter(|&ty| {
                let set = candidates
                    .iter()
                    .filter(|&&r| f.types[r as usize] == Some(ty))
                    .fold(0u128, |m, &r| m | mask(r));
                set != 0 && bits(set).all(|i| conflicts[i] & set & !(1u128 << i) == 0)
            });
        Ok(Self { roots, disjoint })
    }
}
