//! Share storage for large SSA values only when their lifetimes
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

// A verified Copy has the same type and a strictly dominating source.
// Follow only these edges (never phi arguments), compressing each chain
// to its definition. Register numbers need not follow dominance order.
fn copy_origin(roots: &mut [Reg], mut r: Reg) -> Reg {
    let mut def = r;
    while roots[def as usize] != def {
        def = roots[def as usize];
    }
    while r != def {
        r = std::mem::replace(&mut roots[r as usize], def);
    }
    def
}

enum Attempt {
    Complete(Slots),
    RetryRows,
    RetryPlain,
    RetryLarge(usize),
}

fn eligible_slot(
    repr: Repr,
    p: &LoweredProgram,
    tagged: &[bool],
    allow_rows: bool,
    minimum: usize,
) -> Option<(usize, bool)> {
    let id = repr.aggregate_id()? as usize;
    let layout = &p.layouts[id];
    if layout.size < minimum {
        return None;
    }
    // Rows stay separate from their outer SSA buffer. Distinct
    // buffers still copy the tag and only the active payload.
    let eligible = !tagged[id]
        || (allow_rows
            && layout
                .array
                .and_then(|a| a.element.aggregate_id())
                .is_some_and(|row| {
                    let row = &p.layouts[row as usize];
                    row.definition.is_some() && !row.fields.is_empty()
                }));
    (eligible && !repr.needs_drop(&p.layouts)).then_some((layout.size, tagged[id]))
}

// Reuse the discarded masks to rank eligible Copy classes. Each chain
// has one self-root, including chains not visited yet.
fn large_retry(
    f: &Function,
    p: &LoweredProgram,
    tagged: &[bool],
    roots: &[Reg],
    sizes: &mut [u128],
) -> Attempt {
    let minimum = 32;
    for (i, size) in sizes.iter_mut().enumerate() {
        *size = if roots[i] as usize == i {
            f.types[i]
                .and_then(|ty| eligible_slot(ty, p, tagged, true, minimum))
                .map_or(0, |(size, _)| size as u128)
        } else {
            0
        };
    }
    // Strictly above the 129th largest excludes the whole tie. At most
    // 128 classes can remain, never a prefix of a representation.
    let rank = sizes.len() - (u128::BITS as usize + 1);
    let (_, cutoff, larger) = sizes.select_nth_unstable(rank);
    let threshold = (*cutoff as usize).max(minimum - 1);
    if larger.iter().any(|&size| size > threshold as u128) {
        Attempt::RetryLarge(threshold + 1)
    } else {
        Attempt::RetryPlain
    }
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
        // Bare enum arrays may use spare bits, never displace the original
        // candidates or change the cutoff when the complete graph won't fit.
        let first = |enums| Self::try_plan(f, p, tagged, hooks, !p.stream, 32, enums);
        let mut plan = first(!p.stream && hooks.is_none())?;
        if matches!(plan, Attempt::RetryRows) {
            plan = first(false)?;
        }
        let (large, minimum) = match plan {
            Attempt::Complete(plan) => return Ok(plan),
            Attempt::RetryRows => return Ok(Self::default()),
            Attempt::RetryPlain => (false, 32),
            Attempt::RetryLarge(minimum) => (true, minimum),
        };
        let Attempt::Complete(mut plan) =
            Self::try_plan(f, p, tagged, hooks, large, minimum, false)?
        else {
            return Ok(Self::default());
        };
        // A ranked retry omits the entire cutoff tie. Multiple inouts
        // preclude exclusive_parameter, so each remaining value root
        // is charged even when borrowed or returned. Ignore sizes eligible
        // for static placement. Only retry a frame already certain to fail.
        let register_bytes = || {
            plan.roots
                .iter()
                .enumerate()
                .filter(|&(i, &root)| root as usize == i)
                .filter_map(|(i, _)| f.types[i]?.value())
                .map(|r| r.size(&p.layouts))
                .filter(|&size| size <= arrays::STACK_LIMIT)
                .fold(0usize, usize::saturating_add)
        };
        let cutoff = minimum - 1;
        let inouts = f
            .signature
            .parameters
            .iter()
            .filter_map(|&(ty, mode, _)| (mode == ParameterMode::Inout).then_some(ty));
        if large
            && !p.stream
            && hooks.is_none()
            && (33..=arrays::STACK_LIMIT / u128::BITS as usize).contains(&cutoff)
            && inouts.clone().nth(1).is_some()
            // Give the original inout parameters first choice. A local
            // table may be the omitted type instead.
            && let Some(ty) = inouts.chain(f.locals.iter().copied()).find(|&t| {
                t.aggregate_id()
                    .is_some_and(|id| p.layouts[id as usize].array.is_some())
                    && eligible_slot(t, p, tagged, false, cutoff) == Some((cutoff, false))
            })
            && register_bytes() > arrays::STACK_LIMIT
            && let Attempt::Complete(extra) =
                Self::try_plan(f, p, tagged, hooks, false, cutoff, false)?
        {
            // One independent plain graph, same mask and pass limits.
            // Keep the spare-class exclusions and import only this complete
            // type. Never import an address or a disjointness certificate.
            for (i, root) in plan.roots.iter_mut().enumerate() {
                if f.types[i] == Some(ty) {
                    *root = extra.root(i as Reg);
                }
            }
        }
        Ok(plan)
    }

    fn try_plan(
        f: &Function,
        p: &LoweredProgram,
        tagged: &[bool],
        hooks: Option<&Hooks>,
        allow_rows: bool,
        minimum: usize,
        allow_enums: bool,
    ) -> Result<Attempt, NativeError> {
        let mut added = rustc_hash::FxHashMap::default();
        let mut spare = 0u128;
        let mut has_enums = false;
        let mut extended = false;
        let mut candidates = Vec::new();
        let mut names = 0usize;
        let mut roots = Vec::new();
        let mut masks = Vec::new();
        for (r, ty) in f.types.iter().enumerate() {
            let Some(repr) = *ty else { continue };
            if let Some((_, is_tagged)) = eligible_slot(repr, p, tagged, allow_rows, minimum) {
                extended |= is_tagged;
            } else if allow_enums
                && let Some(id) = repr.aggregate_id()
                && let Some(layout) = p.layouts.get(id as usize)
                && layout.size >= minimum
                && let Some(element) = layout.array.and_then(|a| a.element.aggregate_id())
                && p.layouts[element as usize].enum_schema.is_some()
                && !repr.needs_drop(&p.layouts)
            {
                // Only the private SSA array. Elements, call captures and
                // inout pointers retain their own storage and tagged copies.
                added.insert(repr, (None, false));
                has_enums = true;
                extended = true;
            } else {
                continue;
            }
            names += 1;
            // The private stream path retains its original name bound.
            if p.stream && names > 128 {
                return Ok(Attempt::Complete(Self::default()));
            }
            if roots.is_empty() {
                roots.extend(0..f.types.len() as Reg);
                masks.resize(f.types.len(), 0u128);
                for op in &f.operations {
                    if let Op::Copy { result, source } = *op {
                        roots[result as usize] = source;
                    }
                }
            }
            // Give each complete class one bit, retaining the lowest
            // register as representative even if it is a copy.
            let def = copy_origin(&mut roots, r as Reg) as usize;
            if masks[def] == 0 {
                if candidates.len() == 128 {
                    if has_enums {
                        return Ok(Attempt::RetryRows);
                    }
                    if !extended {
                        return Ok(Attempt::Complete(Self::default()));
                    }
                    // Plain-only leaves every tagged class separate.
                    // Each is allocated or charged in full (never a
                    // plain argument credit, static or inout slot).
                    // Even this prefix must prove refusal before we
                    // can replace that fallback.
                    let bytes = candidates
                        .iter()
                        .filter_map(|&reg| {
                            let id = f.types[reg as usize]?.aggregate_id()? as usize;
                            tagged[id].then_some(p.layouts[id].size)
                        })
                        .fold(0usize, usize::saturating_add);
                    return Ok(if bytes > arrays::STACK_LIMIT {
                        large_retry(f, p, tagged, &roots, &mut masks)
                    } else {
                        Attempt::RetryPlain
                    });
                }
                masks[def] = 1u128 << candidates.len();
                // Only the ranked retry can add classes below its old cutoff.
                if minimum > 32
                    && repr.size(&p.layouts) <= arrays::STACK_LIMIT / u128::BITS as usize
                {
                    added.insert(repr, (None, false));
                    spare |= masks[def];
                }
                candidates.push(r as Reg);
            }
            masks[r] = masks[def];
        }
        if names < 2 {
            return Ok(Attempt::Complete(Self::default()));
        }
        let mut initial_values = vec![None; f.types.len()];
        if !added.is_empty() && !f.locals.is_empty() {
            // Merging even a Copy can make two captures share a root and
            // cost a much larger companion its forwarding. Retain every
            // name of the affected new types, including on every edge.
            for &(ty, mode, _) in &f.signature.parameters {
                if mode == ParameterMode::Read
                    && let Some((_, input)) = added.get_mut(&ty)
                {
                    *input = true;
                }
            }
            let mut keep = rustc_hash::FxHashSet::default();
            for (index, op) in f.operations.iter().enumerate() {
                match *op {
                    // Forwarding a local inout can block all other reads.
                    // Match the actual local reload for either call kind.
                    // ParameterAddress does not capture a local.
                    Op::LocalAddress {
                        result, initial, ..
                    } if spare != 0 => {
                        initial_values[result as usize] = Some(initial);
                    }
                    Op::Load { address, result }
                        if masks[result as usize] & spare != 0
                            && initial_values[address as usize].is_some()
                            // Only on the independent plain retry. The
                            // single-address rule in exclusive_calls requires
                            // Call then Load, never Load then Load.
                            && (allow_rows || index == 0 || !matches!(f.operations[index - 1], Op::Load { .. })) =>
                    {
                        keep.extend(f.types[result as usize]);
                    }
                    Op::Call {
                        function: Callee::Direct(id),
                        result,
                        ..
                    } => {
                        let sig = &p.functions[id as usize].signature;
                        for &(ty, mode, ref wire) in &sig.parameters {
                            // The result identifies this call, including when
                            // it has no hidden destination.
                            if mode == ParameterMode::Read
                                && wire.class == WireClass::Address
                                && let Some((last, input)) = added.get_mut(&ty)
                                && (last.replace(result) == Some(result)
                                    || sig.result == ty
                                    || *input)
                            {
                                keep.insert(ty);
                            }
                        }
                    }
                    _ => {}
                }
            }
            if spare != 0 {
                initial_values.fill(None);
            }
            if !keep.is_empty() {
                for (ty, mask) in f.types.iter().zip(&mut masks) {
                    if ty.is_some_and(|t| keep.contains(&t)) {
                        *mask = 0;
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
                | Op::IndexAddress { .. }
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
        let mut changed = 0;
        for _ in 0..32 {
            changed = 0;
            for (i, b) in f.blocks.iter().enumerate().rev() {
                let live = verify::edges(&b.end)
                    .fold(flow[i].exit, |m, e| m | flow[e.target as usize].live_in);
                let x = &mut flow[i];
                x.exit = live;
                let input = x.uses | (live & !x.defs);
                changed |= input ^ x.live_in;
                x.live_in = input;
            }
            if changed == 0 {
                break;
            }
        }
        if changed & !spare != 0 {
            return Ok(if has_enums {
                Attempt::RetryRows
            } else if extended {
                Attempt::RetryPlain
            } else {
                Attempt::Complete(Self::default())
            });
        }

        // Liveness propagates independently per bit. If only the extra
        // classes are unfinished, discard their entire size range. Keep
        // the original complete solution without another dataflow pass.
        if changed != 0 {
            for m in &mut masks {
                *m &= !spare;
            }
            preferences.retain(|&(a, b)| (a | b) & spare == 0);
        }
        let mask = |r: Reg| masks[r as usize];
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
        // Last preference only: reload into the parameter's private entry
        // copy if the complete groups do not interfere. Plain arrays need
        // multiple inouts: a single one may use caller storage instead
        // (exclusive_parameter). Keep all original pointer loads and stores.
        let multiple = !p.stream
            && f.signature
                .parameters
                .iter()
                .filter(|(_, mode, _)| *mode == ParameterMode::Inout)
                .nth(1)
                .is_some();
        if extended || multiple {
            let inouts: SmallVec<[Option<Reg>; 2]> = operands(f.blocks[0].parameters)?
                .iter()
                .zip(&f.signature.parameters)
                .filter(|(_, (_, mode, _))| *mode == ParameterMode::Inout)
                .map(|(&r, (ty, _, _))| {
                    (mask(r) != 0
                        && ty.aggregate_id().is_some_and(|id| {
                            tagged[id as usize]
                                || (multiple && p.layouts[id as usize].array.is_some())
                        }))
                    .then_some(r)
                })
                .collect();
            if inouts.iter().any(Option::is_some) {
                // Reuse the scratch map without retaining any LocalAddress.
                initial_values.fill(None);
                for op in &f.operations {
                    match *op {
                        Op::ParameterAddress { result, ordinal } => {
                            initial_values[result as usize] =
                                inouts.get(ordinal as usize).copied().flatten();
                        }
                        Op::Load { result, address } => {
                            if mask(result) != 0
                                && let Some(entry) = initial_values[address as usize]
                            {
                                preferences.push((mask(result), mask(entry)));
                            }
                        }
                        _ => {}
                    }
                }
            }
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
        // Replace the temporary Copy links for *all* names. Non-candidates
        // keep distinct storage, including copies of owned values.
        for (r, root) in roots.iter_mut().enumerate() {
            *root = if masks[r] == 0 {
                r as Reg
            } else {
                let group = groups[masks[r].trailing_zeros() as usize];
                candidates[group.trailing_zeros() as usize]
            };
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
        Ok(Attempt::Complete(Self { roots, disjoint }))
    }
}

#[cfg(all(test, anvl_native_sdk))]
#[test]
fn tagged_rows_with_an_owned_payload_keep_distinct_slots() {
    let mut p = super::super::conformance::lowered(
        "module main;
        enum Mark { Empty, Wide(u64), }
        struct Row { item: Mark, }
        fn main(i:usize)->Row !{panic,alloc} {
            let owned=box(7_u64);
            var a=[Row { item:Mark::Empty };4];
            a[i]=Row { item:Mark::Wide(unbox(take owned)) };
            a[i]
        }",
    )
    .program;
    let f = &p.functions[p.entry as usize];
    let (base, result) = f
        .operations
        .iter()
        .find_map(|op| match *op {
            Op::ArraySet { base, result, .. } => Some((base, result)),
            _ => None,
        })
        .unwrap();
    let shared = |p: &LoweredProgram| {
        let slots = Slots::plan(f, p, &aggregate::tagged_layouts(p), None).unwrap();
        slots.root(base) == slots.root(result)
    };
    assert!(shared(&p));

    // Substitute a real Box layout for the u64 variant payload
    // in the planner only. Never emit or execute the modified layout.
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
    assert!(f.types[base as usize].unwrap().needs_drop(&p.layouts));
    assert!(!shared(&p));
}

#[cfg(all(test, anvl_native_sdk))]
#[test]
fn slots_overflow_keeps_complete_large_tables_and_live_versions() {
    // Seven versions of a 3 MiB table cannot fit as separate buffers.
    // The 129 small updates must not take a prefix of the available bits.
    let mut program = String::from(
        r#"module main;
        enum Mark { Empty, Wide(u64), }
        struct Row { item:Mark, }
        fn main(second:bool)->bool !{panic} {
            let i=if second { 1_usize } else { 0_usize };
            var rows=[Row {item:Mark::Empty};196608];
            rows[i]=Row {item:Mark::Wide(1_u64)};
            rows[i]=Row {item:Mark::Wide(2_u64)};
            rows[i]=Row {item:Mark::Wide(3_u64)};
            rows[i]=Row {item:Mark::Wide(4_u64)};
            rows[i]=Row {item:Mark::Wide(5_u64)};
            let saved=rows;
            rows[i]=Row {item:Mark::Wide(17_u64)};
            var small=[0_u64;4];
    "#,
    );
    for n in 1..=129 {
        writeln!(program, "small[i]={n}_u64;").unwrap();
    }
    program.push_str(
        r#"
        let old=match saved[i].item {Mark::Empty=>0_u64,Mark::Wide(n)=>n,};
        let new=match rows[i].item {Mark::Empty=>0_u64,Mark::Wide(n)=>n,};
        old==5_u64 && new==17_u64 && small[i]==129_u64
    }"#,
    );
    let verified = super::super::conformance::lowered(&program);
    let p = &verified.program;
    let f = &p.functions[p.entry as usize];
    let slots = Slots::plan(f, p, &aggregate::tagged_layouts(p), None).unwrap();
    let mut rows = Vec::new();
    let mut small = 0;
    for op in &f.operations {
        if let Op::ArraySet { base, result, .. } = *op {
            let shared = slots.root(base) == slots.root(result);
            match f.types[base as usize].unwrap().size(&p.layouts) {
                3_145_728 => rows.push(shared),
                32 => {
                    assert!(!shared);
                    small += 1;
                }
                _ => unreachable!(),
            }
        }
    }
    assert_eq!(small, 129);
    assert_eq!(rows, [true, true, true, true, true, false]);

    // The admitted Windows x64 SDK includes LLVM. Other hosts may have
    // only the ordinary native SDK, which suffices for the planner check.
    #[cfg(all(windows, target_arch = "x86_64"))]
    {
        use anvl_runtime::{MachineInput, MachineLimits, Outcome, RuntimeValue};
        let input = MachineInput::new(
            [RuntimeValue::Bool(true)],
            [],
            [],
            MachineLimits::generous(),
        )
        .unwrap()
        .with_sufficient_resources();
        for optimization in [Optimization::None, Optimization::Speed] {
            let artifact = compile_llvm(
                &verified,
                &Options {
                    optimization,
                    ..Options::default()
                },
            )
            .unwrap();
            let linked = artifact.link(NonZeroUsize::MIN).unwrap();
            let execution = linked.execute(&input).unwrap();
            assert_eq!(
                execution.observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Bool(true)))
            );
        }
    }
}

#[cfg(all(test, anvl_native_sdk))]
#[test]
fn slots_retry_keeps_live_marks_at_the_old_per_bit_floor() {
    // Six 3 MiB tagged versions force the large retry. The 32-byte tie
    // fills the graph, leaving room above it for every 128 KiB version.
    let big = "rows[i]=seed;\n".repeat(5);
    let small = "tiny[i]=1_u64;\n".repeat(129);
    let verified = super::super::conformance::lowered(&format!(
        r#"module main;
        enum Kind {{ Empty, Wide(u64), }}
        struct Row {{ item:Kind, }}
        struct Mark {{ kind:u32, from:u32, value:u64, }}
        fn main(i:usize)->(Row,u64,u64,u64) !{{panic}} {{
            var rows=[Row {{item:Kind::Empty}};196608];
            let seed=Row {{item:Kind::Wide(17_u64)}};
            {big}
            var marks=[Mark {{kind:0,from:0,value:0}};8192];
            marks[i]=Mark {{kind:1,from:0,value:5}};
            let saved=marks;
            marks[i]=Mark {{kind:2,from:1,value:23}};
            var tiny=[0_u64;4];
            {small}
            (rows[i],saved[i].value,marks[i].value,tiny[i])
        }}"#
    ));
    let p = &verified.program;
    let f = &p.functions[p.entry as usize];
    let slots = Slots::plan(f, p, &aggregate::tagged_layouts(p), None).unwrap();
    let mut marks = Vec::new();
    let mut counts = [0, 0];
    for op in &f.operations {
        if let Op::ArraySet { base, result, .. } = *op {
            let shared = slots.root(base) == slots.root(result);
            let size = f.types[base as usize].unwrap().size(&p.layouts);
            match size {
                131_072 => marks.push(shared),
                3_145_728 | 32 => {
                    assert_eq!(shared, size != 32);
                    counts[usize::from(shared)] += 1;
                }
                _ => unreachable!(),
            }
        }
    }
    assert_eq!(counts, [129, 5]);
    assert_eq!(marks, [true, false]); // Recycle the zeroes, preserve the saved 5.
}

#[test]
fn slots_retry_discards_only_unfinished_spare_classes() {
    use crate::shared::tests::{compile, draft};

    // Three 6 MiB versions force the retry. Read both live versions
    // before the long chain. Only the 128 KiB versions live across it.
    let tiny = "tiny[i]=1_u64;\n".repeat(129);
    let source = compile(&format!(
        r#"module main;
        enum Mark {{ Empty, Wide(u64), }}
        struct Row {{ item:Mark, }}
        fn main(i:usize)->(Row,Row,u64,u64,u64) !{{panic}} {{
            var rows=[Row {{item:Mark::Empty}};393216];
            rows[i]=Row {{item:Mark::Wide(5_u64)}};
            let old=rows;
            rows[i]=Row {{item:Mark::Wide(7_u64)}};
            let a=old[i];
            let b=rows[i];
            var spare=[0_u64;16384];
            spare[i]=11_u64;
            let saved=spare;
            spare[i]=13_u64;
            var tiny=[0_u64;4];
            {tiny}
            (a,b,saved[i],spare[i],tiny[i])
        }}"#
    ));
    let mut p = draft(&source);
    for reverse in [false, true] {
        if reverse {
            // Preserve entry and every edge. Backward liveness now crosses
            // only one of the 129 successive bounds guards per reverse scan.
            let blocks = &mut p.functions[p.entry as usize].blocks;
            let n = blocks.len() as u32;
            blocks[1..].reverse();
            let remap = |e: &mut Edge| {
                if e.target != 0 {
                    e.target = n - e.target;
                }
            };
            for block in blocks {
                match &mut block.end {
                    End::Jump(e) => remap(e),
                    End::Guard { yes, no, .. } | End::Branch { yes, no, .. } => {
                        remap(yes);
                        remap(no);
                    }
                    _ => {}
                }
            }
        }
        p = crate::shared::verify(&source, p, Limits::default(), NonZeroUsize::MIN)
            .unwrap()
            .program;
        let f = &p.functions[p.entry as usize];
        let slots = Slots::plan(f, &p, &aggregate::tagged_layouts(&p), None).unwrap();
        let mut shared = Vec::new();
        for op in &f.operations {
            if let Op::ArraySet { base, result, .. } = *op
                && f.types[base as usize].unwrap().size(&p.layouts) > 32
            {
                shared.push(slots.root(base) == slots.root(result));
            }
        }
        // In each pair the second write must preserve the saved first value.
        assert_eq!(shared, [true, false, !reverse, false]);
    }
}

#[cfg(all(test, anvl_native_sdk))]
#[test]
fn slots_retry_excludes_the_entire_cutoff_tie_and_keeps_live_values() {
    // 128 tagged versions at 160 KiB plus larger plain and tagged versions
    // overflow both the original graph and the old 128 KiB retry.
    let updates = "rows[i]=seed;\n".repeat(127);
    let verified = super::super::conformance::lowered(&format!(
        r#"module main;
        enum Mark {{ Empty, Wide(u64), }}
        struct Row {{ item:Mark, }}
        fn main(i:usize)->(u64,u64,Row,Row) !{{panic}} {{
            var a=[1_u64;32768];
            a[i]=5_u64;
            let saved=a;
            a[i]=17_u64;
            var big=[Row {{item:Mark::Empty}};16384];
            big[i]=Row {{item:Mark::Wide(23_u64)}};
            var rows=[Row {{item:Mark::Empty}};10240];
            let seed=Row {{item:Mark::Wide(7_u64)}};
            {updates}
            (saved[i],a[i],big[i],rows[i])
        }}"#
    ));
    let p = &verified.program;
    let f = &p.functions[p.entry as usize];
    let slots = Slots::plan(f, p, &aggregate::tagged_layouts(p), None).unwrap();
    let mut updates = Vec::new();
    let mut ties = 0;
    for op in &f.operations {
        if let Op::ArraySet { base, result, .. } = *op {
            let shared = slots.root(base) == slots.root(result);
            if f.types[base as usize].unwrap().size(&p.layouts) == 262_144 {
                updates.push(shared);
            } else {
                assert!(!shared);
                ties += 1;
            }
        }
    }
    // Reuse the dead initial 1. The saved 5 must survive writing 17.
    assert_eq!(updates, [true, false, true]);
    assert_eq!(ties, 127);
}

#[cfg(all(test, anvl_native_sdk))]
#[test]
fn slots_retry_excludes_ineligible_enum_arrays_from_the_cutoff() {
    // Exactly 128 tagged row versions fit the graph. The equal-sized
    // array of bare enums must not displace them on retry.
    let updates = "rows[i]=seed;\n".repeat(127);
    let verified = super::super::conformance::lowered(&format!(
        r#"module main;
        enum Mark {{ Empty, Wide(u64), }}
        struct Row {{ item:Mark, }}
        fn main(i:usize)->(Row,Mark,u64) !{{panic}} {{
            let other=[Mark::Empty;10240];
            var rows=[Row {{item:Mark::Empty}};10240];
            let seed=Row {{item:Mark::Wide(7_u64)}};
            {updates}
            var small=[0_u64;4];
            small[i]=3_u64;
            (rows[i],other[i],small[i])
        }}"#
    ));
    let p = &verified.program;
    let f = &p.functions[p.entry as usize];
    let slots = Slots::plan(f, p, &aggregate::tagged_layouts(p), None).unwrap();
    let mut counts = [0, 0];
    for op in &f.operations {
        if let Op::ArraySet { base, result, .. } = *op {
            let large = f.types[base as usize].unwrap().size(&p.layouts) == 163_840;
            assert_eq!(slots.root(base) == slots.root(result), large);
            counts[usize::from(large)] += 1;
        }
    }
    assert_eq!(counts, [1, 127]);
}

#[cfg(all(test, anvl_native_sdk))]
#[test]
fn slots_retry_keeps_a_saved_cutoff_inout_and_only_replans_on_refusal() {
    // 68 tagged 512 KiB versions and 65 plain 64 KiB versions cannot
    // share one graph. The ranked retry keeps the 196 plain registers
    // (including copies) separate: 12.25 MiB plus one 512 KiB table.
    // The 1 MiB fixed table fits; the 12 MiB fixed table does not.
    let big = "rows[i]=seed;\n".repeat(67);
    let updates = "a[i]=5_u64;\n".repeat(63);
    for (count, retry) in [(65536, false), (786432, true)] {
        let verified = super::super::conformance::lowered(&format!(
            r#"module main;
            enum Mark {{ Empty, Wide(u64), }}
            struct Row {{ item:Mark, }}
            fn edit(inout a:[u64;8192],inout side:u64,i:usize)->u64 !{{panic}} {{
                let seed=Row {{item:Mark::Wide(7_u64)}};
                let fixed=[seed;{count}];
                var rows=[seed;32768];
                {big}
                {updates}
                let saved=a;
                a[i]=17_u64;
                side=match rows[i].item {{ Mark::Empty=>0_u64, Mark::Wide(v)=>v, }};
                let other=match fixed[i].item {{ Mark::Empty=>0_u64, Mark::Wide(v)=>v, }};
                side=side+other;
                saved[i]+a[i]
            }}
            fn main(i:usize)->u64 !{{panic}} {{
                var a=[0_u64;8192];
                var side=0_u64;
                let result=edit(inout a,inout side,i);
                result+side
            }}"#
        ));
        let p = &verified.program;
        let f = p
            .functions
            .iter()
            .find(|f| f.signature.parameters.len() == 3)
            .unwrap();
        let slots = Slots::plan(f, p, &aggregate::tagged_layouts(p), None).unwrap();
        let mut writes = Vec::new();
        for op in &f.operations {
            if let Op::ArraySet { base, result, .. } = *op {
                let shared = slots.root(base) == slots.root(result);
                if f.types[base as usize].unwrap().size(&p.layouts) == 65_536 {
                    writes.push(shared);
                } else {
                    assert!(shared);
                }
            }
        }
        assert_eq!(writes.len(), 64);
        assert!(writes[..63].iter().all(|&shared| shared == retry));
        assert!(!writes[63]); // The saved 5 must survive the final write of 17.
    }
}
