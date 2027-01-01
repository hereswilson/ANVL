//! Storage refinements for verified, direct calls. The default plan keeps
//! every snapshot. No operation, edge, wire signature or commit point changes.
use super::*;

pub(super) struct Analysis<'a> {
    program: &'a LoweredProgram,
    direct: Vec<bool>,
}

// Only initialized, nonempty inline data. Never look through a pointer or
// inactive union payload. Memoize repeated sublayouts, not array elements.
fn plain(r: Repr, layouts: &[Layout], memo: &mut [Option<bool>]) -> bool {
    let Some(i) = r.aggregate_id().map(|i| i as usize) else {
        return r.scalar_kind().is_some_and(|k| k.bytes() != 0);
    };
    if let Some(ok) = memo[i] {
        return ok;
    }
    let l = &layouts[i];
    let ok = l.size != 0
        && !l.is_text
        && l.enum_schema.is_none()
        && l.callable.is_none()
        && l.box_element.is_none()
        && match l.array {
            Some(a) => a
                .element
                .scalar_kind()
                .is_some_and(|k| k.bytes() == a.stride),
            None => l.fields.iter().all(|f| plain(f.repr, layouts, memo)),
        };
    memo[i] = Some(ok);
    ok
}

// A table of records can be lent for a read without interpreting padding,
// inactive bytes or pointers. Check the row once, independent of array length.
fn packed_table(ty: Repr, layouts: &[Layout], rows: &mut Vec<Option<bool>>) -> bool {
    let Some(array) = ty.aggregate_id().and_then(|i| layouts[i as usize].array) else {
        return false;
    };
    let Some(id) = array.element.aggregate_id().map(|id| id as usize) else {
        return false;
    };
    if rows.is_empty() {
        rows.resize(layouts.len(), None);
    }
    let row = &layouts[id];
    array.count != 0
        && row.size == array.stride
        && *rows[id].get_or_insert_with(|| {
            if row.definition.is_none() || row.enum_schema.is_some() || row.fields.is_empty() {
                return false;
            }
            let mut end = 0;
            for field in &row.fields {
                let Some(k) = field.repr.scalar_kind() else {
                    return false;
                };
                if field.offset != end || k.bytes() == 0 {
                    return false;
                }
                end += k.bytes();
            }
            end == row.size
        })
}

impl<'a> Analysis<'a> {
    pub(super) fn new(p: &'a LoweredProgram) -> Self {
        let mut memo = vec![None; p.layouts.len()];
        let mut rows = Vec::new();
        let mut direct: Vec<_> =
            p.functions
                .iter()
                .map(|f| {
                    let sig = &f.signature;
                    let read_only = !p.stream
                        && sig.result.scalar_kind().is_some()
                        && sig
                            .parameters
                            .iter()
                            .all(|(_, mode, _)| *mode == ParameterMode::Read);
                    (sig.result_wire.class != WireClass::Address
                        || plain(sig.result, &p.layouts, &mut memo))
                        && !f.operations.iter().any(|op| {
                            matches!(
                                op,
                                Op::Call {
                                    function: Callee::Indirect(_),
                                    ..
                                }
                            )
                        })
                        && sig.parameters.iter().any(|(_, m, w)| {
                            *m == ParameterMode::Read && w.class == WireClass::Address
                        })
                        && sig.parameters.iter().all(|(ty, m, _)| {
                            matches!(m, ParameterMode::Read | ParameterMode::Inout)
                                && (plain(*ty, &p.layouts, &mut memo)
                                    || (read_only
                                        && ty.wire(&p.layouts) == WireClass::Address
                                        && packed_table(*ty, &p.layouts, &mut rows)))
                        })
                })
                .collect();
        Self::filter_callers(p, &mut direct);
        Self { program: p, direct }
    }

    // Apply the same whole-program exclusions to a separate LLVM leaf set.
    // Filtering never adds targets to the shared forwarding analysis.
    pub(super) fn filter_callers(p: &LoweredProgram, direct: &mut [bool]) {
        direct[p.entry as usize] = false;
        if !direct.contains(&true) {
            return;
        }
        let mut called = vec![false; p.functions.len()];
        // A read starts in its own snapshot, never an inout place. Verify
        // every caller before lending either side of the address boundary.
        for f in &p.functions {
            let mut local = None;
            for op in &f.operations {
                if let Op::Function { function, .. } = *op {
                    direct[function as usize] = false;
                }
                if let Op::Call {
                    function: Callee::Direct(id),
                    arguments,
                    ..
                } = *op
                    && direct[id as usize]
                {
                    called[id as usize] = true;
                    let sig = &p.functions[id as usize].signature;
                    let snapshots = local.get_or_insert_with(|| unique_locals(f, 1));
                    direct[id as usize] = f.call_arguments(arguments).is_ok_and(|args| {
                        args.len() == sig.parameters.len()
                            && args.iter().zip(&sig.parameters).all(|(a, (_, m, w))| {
                                *m == ParameterMode::Inout
                                    || w.class != WireClass::Address
                                    || snapshots[a.value as usize]
                            })
                    });
                }
            }
        }
        for (ok, seen) in direct.iter_mut().zip(called) {
            *ok &= seen;
        }
    }
}

#[derive(Default)]
pub(super) struct Plan {
    // Keep the first formal separate for the common single-input case.
    pub(super) input: Option<Reg>,
    later: Vec<bool>,
    pub(super) result: Option<Reg>,
    // Move the entire private slot group, including edge snapshots and
    // checked array updates, into one disjoint subrange of the result.
    pub(super) field: Option<(Reg, usize)>,
    // SSA result of the one terminal array update, and its field offset.
    pub(super) update: Option<(Reg, usize)>,
    arguments: Vec<Option<Reg>>,
    reloads: Vec<bool>,
}

impl Plan {
    pub(super) fn borrows(&self, r: Reg) -> bool {
        self.input == Some(r) || self.later.get(r as usize).copied().unwrap_or(false)
    }

    pub(super) fn return_offset(&self, slot: Reg) -> Option<usize> {
        if self.result == Some(slot) {
            Some(0)
        } else {
            self.field
                .filter(|&(r, _)| r == slot)
                .map(|(_, offset)| offset)
        }
    }

    pub(super) fn argument(&self, slot: usize) -> Option<Reg> {
        self.arguments.get(slot).copied().flatten()
    }

    #[cfg(feature = "native-dev")]
    pub(super) fn reloaded(&self, value: Reg) -> bool {
        self.reloads.get(value as usize).copied().unwrap_or(false)
    }

    // Address results must be private destinations distinct from the argument
    // locals until successful return. Never plan a write to an inout place.
    // root is the backend's completed interference plan. private excludes
    // external, static and already forwarded local storage.
    pub(super) fn for_function(
        analysis: &Analysis<'_>,
        id: usize,
        root: impl Fn(Reg) -> Reg,
        private: impl Fn(Reg) -> bool,
    ) -> Self {
        let p = analysis.program;
        let f = &p.functions[id];
        let mut plan = Self::default();
        if analysis.direct[id]
            && !f
                .blocks
                .iter()
                .any(|b| verify::edges(&b.end).any(|e| e.target == 0))
        {
            let entry = f
                .operands(f.blocks[0].parameters)
                .expect("verified parameters");
            let sig = &f.signature;
            // Keep direct result construction restricted to read-only products.
            let product = |r: Repr| {
                r.aggregate_id()
                    .is_some_and(|i| !p.layouts[i as usize].fields.is_empty())
            };
            if sig.result_wire.class == WireClass::Address
                && product(sig.result)
                && sig
                    .parameters
                    .iter()
                    .all(|(_, mode, _)| *mode == ParameterMode::Read)
                && let Some((result, fields, prefix)) = final_product(f)
                && private(result)
                && root(result) == result
                && (0..f.types.len() as Reg).all(|r| r == result || root(r) != result)
            {
                plan.result = Some(result);
                let layout = &p.layouts[sig.result.aggregate_id().unwrap() as usize];
                // Keep whole-slot forwarding at its original scope.
                if sig
                    .parameters
                    .first()
                    .is_some_and(|(ty, _, w)| w.class == WireClass::Address && product(*ty))
                {
                    // Many fields can name the same input. Index physical roots once.
                    let mut entry_roots = vec![false; f.types.len()];
                    for &r in entry {
                        entry_roots[root(r) as usize] = true;
                    }
                    for (field, &value) in layout.fields.iter().zip(fields) {
                        let slot = root(value);
                        if let Some(i) = field.repr.aggregate_id()
                            && p.layouts[i as usize].array.is_some()
                            && p.layouts[i as usize].wire == WireClass::Address
                            && private(slot)
                            && !entry_roots[slot as usize]
                        {
                            plan.field = Some((slot, field.offset));
                            break;
                        }
                    }
                }
                if plan.field.is_none() {
                    plan.update = terminal_update(prefix, fields, layout, &root);
                }
            }
            plan.borrow_inputs(f, entry, &root, &private);
            // Ignoring the redirected definition can only affect its own
            // root. If that root failed any other borrow check, keep the copy.
            if plan.update.is_some_and(|(r, _)| !plan.borrows(root(r))) {
                plan.update = None;
            }
        }
        // A dead input may share the call result, so check physical roots too.
        if !f.locals.is_empty()
            && f.operations.iter().any(|op| match *op {
                Op::Call {
                    function: Callee::Direct(id),
                    ..
                } => analysis.direct[id as usize],
                _ => false,
            })
        {
            (plan.arguments, plan.reloads) = call_arguments(f, analysis, root, |r| {
                private(r) && plan.return_offset(r).is_none()
            });
        }
        plan
    }

    // The caller has ruled out indirect entry and backedges to block zero.
    pub(super) fn borrow_inputs(
        &mut self,
        f: &Function,
        entry: &[Reg],
        root: &impl Fn(Reg) -> Reg,
        private: &impl Fn(Reg) -> bool,
    ) {
        let stable = immutable(f, entry, root, self.update.map(|(r, _)| r));
        for (i, (&r, (_, mode, wire))) in entry.iter().zip(&f.signature.parameters).enumerate() {
            if *mode == ParameterMode::Read
                && wire.class == WireClass::Address
                && private(r)
                && stable[r as usize]
            {
                if i == 0 {
                    self.input = Some(r);
                } else {
                    if self.later.is_empty() {
                        self.later.resize(f.types.len(), false);
                    }
                    self.later[r as usize] = true;
                }
            }
        }
    }
}

// At the last checked update, copy a borrowed array into its unique
// destination field and edit it there. No later instruction may observe
// the updated register. Follow the exact SSA copy chain, not just slot reuse.
fn terminal_update(
    prefix: &[Op],
    fields: &[Reg],
    layout: &Layout,
    root: &impl Fn(Reg) -> Reg,
) -> Option<(Reg, usize)> {
    let pos = prefix
        .iter()
        .rposition(|op| matches!(op, Op::ArraySet { .. }))?;
    let Op::ArraySet { result, base, .. } = prefix[pos] else {
        return None;
    };
    let slot = root(result);
    if slot != root(base) {
        return None;
    }
    let mut uses = layout
        .fields
        .iter()
        .zip(fields)
        .filter(|(_, r)| root(**r) == slot);
    let (field, &value) = uses.next()?;
    if uses.next().is_some() {
        return None;
    }
    let mut wanted = value;
    for op in prefix[pos + 1..].iter().rev() {
        match *op {
            Op::Copy { result, source } => {
                if (root(result) == slot) != (root(source) == slot) {
                    return None;
                }
                if result == wanted {
                    wanted = source;
                }
            }
            Op::Constant { .. } => {}
            _ => return None,
        }
    }
    (wanted == result).then_some((result, field.offset))
}

// Copies and self edges between members of one coalesced group generate
// no writes. A distinct phi source can replace the snapshot, even in a loop.
fn immutable(
    f: &Function,
    entry: &[Reg],
    root: &impl Fn(Reg) -> Reg,
    redirected: Option<Reg>,
) -> Vec<bool> {
    // One scan for all inputs, including later parameters and shared roots.
    let mut stable = vec![true; f.types.len()];
    for &r in entry {
        let slot = root(r);
        if slot != r {
            stable[r as usize] = false;
            stable[slot as usize] = false;
        }
    }
    for op in &f.operations {
        if let Some(r) = verify::result(op)
            && Some(r) != redirected
        {
            let slot = root(r);
            if !matches!(*op, Op::Copy { source, .. } if root(source)==slot) {
                stable[slot as usize] = false;
            }
        }
    }
    for edge in f.blocks.iter().flat_map(|b| verify::edges(&b.end)) {
        let src = f.operands(edge.arguments).expect("verified edge");
        let dst = f
            .operands(f.blocks[edge.target as usize].parameters)
            .expect("verified parameters");
        for (&a, &b) in src.iter().zip(dst) {
            let slot = root(b);
            if root(a) != slot {
                stable[slot as usize] = false;
            }
        }
    }
    stable
}

// A straight return or the release-only storage epilogue made by lowering.
fn final_product(f: &Function) -> Option<(Reg, &[Reg], &[Op])> {
    let mut returns = f.blocks.iter().filter_map(|b| match b.end {
        End::Return(r) => Some(r),
        _ => None,
    });
    let r = returns.next()?;
    if returns.next().is_some() {
        return None;
    }
    for block in &f.blocks {
        let mut ops = f.operations[block.operations.clone()].iter();
        let Some(Op::Compose { result, fields }) = ops.rfind(|op| {
            verify::result(op).is_some() || matches!(op, Op::Store { .. } | Op::Drop { .. })
        }) else {
            continue;
        };
        if *result != r {
            continue;
        }
        if let End::Jump(ref edge) = block.end {
            let exit = &f.blocks[edge.target as usize];
            if edge.arguments.len() != 0
                || exit.end != End::Return(r)
                || !f.operations[exit.operations.clone()]
                    .iter()
                    .all(|op| matches!(op, Op::Release { .. }))
            {
                return None;
            }
        } else if block.end != End::Return(r) {
            return None;
        }
        return Some((r, f.operands(*fields).ok()?, ops.as_slice()));
    }
    None
}

fn unique_locals(f: &Function, expected_uses: u8) -> Vec<bool> {
    // Address registers are never SSA values on edges. The verifier permits
    // their use only in projections, loads, stores and address arguments.
    let mut uses = vec![0u8; f.types.len()];
    let mut locals = vec![0u8; f.locals.len()];
    for op in &f.operations {
        let mut count = |r: Reg| {
            let n = &mut uses[r as usize];
            *n = n.saturating_add(1);
        };
        match *op {
            Op::LocalAddress { slot, .. } => {
                let n = &mut locals[slot as usize];
                *n = n.saturating_add(1);
            }
            Op::IndexAddress { base, .. } => count(base),
            Op::Load { address, .. } | Op::Store { address, .. } => count(address),
            Op::Call { arguments, .. } => {
                for a in f.call_arguments(arguments).expect("verified call") {
                    count(a.value);
                }
            }
            _ => {}
        }
    }
    // A unique read cannot be an array writeback local: that optimization
    // requires a second address use for the post-call reload.
    let mut unique = vec![false; f.types.len()];
    for op in &f.operations {
        if let Op::LocalAddress { slot, result, .. } = *op {
            unique[result as usize] =
                locals[slot as usize] == 1 && uses[result as usize] == expected_uses;
        }
    }
    unique
}

fn call_arguments(
    f: &Function,
    analysis: &Analysis<'_>,
    root: impl Fn(Reg) -> Reg,
    private: impl Fn(Reg) -> bool,
) -> (Vec<Option<Reg>>, Vec<bool>) {
    let mut forwarded = vec![None; f.locals.len()];
    let mut reloads = Vec::new();
    let mut writebacks = None;
    for block in &f.blocks {
        let ops = &f.operations[block.operations.clone()];
        for (i, op) in ops.iter().enumerate() {
            let Op::Call {
                function: Callee::Direct(id),
                result,
                arguments,
                ..
            } = *op
            else {
                continue;
            };
            if !analysis.direct[id as usize] || !private(root(result)) {
                continue;
            }
            let args = f.call_arguments(arguments).expect("verified call");
            let sig = &analysis.program.functions[id as usize].signature;
            // Only adjacent snapshot creation can intervene. Other operations
            // may recycle a dead initial slot. If the next op reloads an
            // inout, prove its physical root distinct from every read.
            let reads = args
                .iter()
                .zip(&sig.parameters)
                .rev()
                .filter(|(_, (_, mode, w))| {
                    *mode == ParameterMode::Read && w.class == WireClass::Address
                });
            let mut reload = match ops.get(i + 1) {
                Some(&Op::Load { address, result })
                    if sig.result_wire.class == WireClass::Address =>
                {
                    Some((address, result))
                }
                _ => None,
            };
            let mut prefix = ops[..i].iter().rev();
            for (arg, _) in reads {
                let Some(&Op::LocalAddress {
                    initial,
                    slot,
                    result: addr,
                }) = prefix.next()
                else {
                    reload = None;
                    break;
                };
                if arg.value != addr {
                    reload = None;
                    break;
                }
                let source = root(initial);
                if reload.is_some_and(|(_, r)| root(r) == source) {
                    reload = None;
                }
                if source != root(result) && private(source) {
                    forwarded[slot as usize] = Some(initial);
                }
            }
            // Exactly one plain array inout. Its local cannot escape, and
            // the slot planner rejects reuse if a pre-call value stays live.
            // Nothing may overwrite the root between capture and call.
            let Some((address, loaded)) = reload else {
                continue;
            };
            let mut writes = args
                .iter()
                .zip(&sig.parameters)
                .filter(|(_, (_, mode, _))| *mode == ParameterMode::Inout);
            let Some((arg, (ty, _, _))) = writes.next() else {
                continue;
            };
            if writes.next().is_some()
                || arg.value != address
                || !ty
                    .aggregate_id()
                    .is_some_and(|j| analysis.program.layouts[j as usize].array.is_some())
            {
                continue;
            }
            let Some(&Op::LocalAddress {
                result: addr,
                slot,
                initial,
            }) = prefix.find(|op| match **op {
                Op::Constant { .. } => false,
                Op::Copy { result, source } => root(result) != root(source),
                _ => true,
            })
            else {
                continue;
            };
            let source = root(initial);
            if addr == address
                && source == root(loaded)
                && source != root(result)
                && private(source)
                && writebacks.get_or_insert_with(|| unique_locals(f, 2))[addr as usize]
            {
                forwarded[slot as usize] = Some(initial);
                if reloads.is_empty() {
                    reloads.resize(f.types.len(), false);
                }
                reloads[loaded as usize] = true;
            }
        }
    }
    (forwarded, reloads)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroUsize;

    fn fixture() -> LoweredProgram {
        let src = b"module main;
            struct R { tag:u8, data:[u8;40], count:u64, }
            fn pack(x:R)->R { R { tag:7_u8, data:x.data, count:x.count } }
            fn main()->u64 {
                let old=R {tag:1_u8,data:[9_u8;40],count:23_u64};
                pack(old).count
            }";
        compile(src)
    }

    fn compile(src: &[u8]) -> LoweredProgram {
        lower_fixture(src, Target::WindowsX64V2).program
    }

    fn lower_fixture(src: &[u8], target: Target) -> VerifiedLoweredProgram {
        let mut budget = anvl_semantic::AdmissionBudget::new(
            anvl_semantic::AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap(),
        );
        let source = anvl_elaborate::compile_source_with_admission(
            src,
            anvl_runtime::TargetPointerWidth::W64,
            &mut budget,
        )
        .unwrap();
        lower_and_verify(
            &source.program,
            target,
            Limits::default(),
            NonZeroUsize::MIN,
        )
        .unwrap()
    }

    fn callee(p: &LoweredProgram) -> usize {
        p.functions[p.entry as usize]
            .operations
            .iter()
            .find_map(|op| match *op {
                Op::Call {
                    function: Callee::Direct(id),
                    ..
                } => Some(id as usize),
                _ => None,
            })
            .unwrap()
    }

    #[test]
    fn lent_table_requires_plain_rows_and_a_stable_read() {
        for (ty, value, eligible) in [
            ("u64", "1_u64", true),
            ("u8", "1_u8", false), // seven bytes of padding
            ("Tag", "Tag::A", false),
        ] {
            let row = format!("Row {{ field:{value}, value:9_u64 }}");
            let source = format!(
                "module main;
                enum Tag {{ A, B, }}
                struct Row {{ field:{ty}, value:u64, }}
                fn peek(rows:[Row;4])->u64 !{{panic}} {{ rows[0_usize].value }}
                fn main()->u64 !{{panic,alloc}} {{
                    let rows=[{row},{row},{row},{row}];
                    let owned=box(1_u64);
                    peek(rows)+unbox(take owned)
                }}"
            );
            let mut p = compile(source.as_bytes());
            let id = callee(&p);
            let f = &p.functions[id];
            let r = f.operands(f.blocks[0].parameters).unwrap()[0];
            let analysis = Analysis::new(&p);
            let plan = Plan::for_function(&analysis, id, |r| r, |_| true);
            assert_eq!(plan.borrows(r), eligible, "{ty}");
            assert!(!Plan::for_function(&analysis, id, |r| r, |_| false).borrows(r));
            if eligible {
                // Affine array construction isn't a source feature. Substitute a
                // real pointer-sized Box layout in the analysis only, never emit it.
                let boxed = p
                    .layouts
                    .iter()
                    .position(|l| l.box_element.is_some())
                    .unwrap();
                let table = f.signature.parameters[0].0.aggregate_id().unwrap();
                let row = p.layouts[table as usize]
                    .array
                    .unwrap()
                    .element
                    .aggregate_id()
                    .unwrap();
                let pointer = Repr::aggregate(boxed as u32);
                assert!(pointer.needs_drop(&p.layouts));
                p.layouts[row as usize].fields[0].repr = pointer;
                assert!(!Analysis::new(&p).direct[id]);
            }
        }
    }

    #[test]
    fn disjoint_read_and_padded_product_use_private_result_storage() {
        let p = fixture();
        let analysis = Analysis::new(&p);
        let id = callee(&p);
        let f = &p.functions[id];
        let plan = Plan::for_function(&analysis, id, |r| r, |_| true);
        let input = f.operands(f.blocks[0].parameters).unwrap()[0];
        assert_eq!(plan.input, Some(input));
        let (result, fields) = f
            .operations
            .iter()
            .find_map(|op| match *op {
                Op::Compose { result, fields } => Some((result, f.operands(fields).unwrap())),
                _ => None,
            })
            .unwrap();
        assert_eq!(plan.result, Some(result));
        // One byte tag, forty data bytes, seven padding bytes, eight byte count.
        assert_eq!(plan.return_offset(result), Some(0));
        assert_eq!(plan.return_offset(fields[1]), Some(1));
        assert_eq!(plan.return_offset(fields[2]), None);
        let blocked = Plan::for_function(&analysis, id, |r| r, |r| r != fields[1]);
        assert_eq!(blocked.result, Some(result));
        assert_eq!(blocked.field, None);
        let aliased = Plan::for_function(
            &analysis,
            id,
            |r| if r == result { input } else { r },
            |_| true,
        );
        assert_eq!((aliased.input, aliased.result), (None, None));
    }

    #[cfg(feature = "native-dev")]
    #[test]
    fn scalar_first_pair_composes_directly_after_checked_update() {
        let lowered = lower_fixture(
            b"module main;
            struct Pair { first:[u8;64], second:[u8;64], }
            fn pair(at:usize,left:[u8;64],right:[u8;64])->Pair !{panic} {
                var a=left; a[at]=right[0]; Pair { first:a, second:right }
            }
            fn main(at:usize)->u8 !{panic} {
                var a=[11_u8;64]; a[63]=17_u8; pair(at,a,a).first[63]
            }",
            Target::DarwinX64V2,
        );
        let p = &lowered.program;
        let id = callee(p);
        let analysis = Analysis::new(p);
        let (result, _, _) = final_product(&p.functions[id]).unwrap();
        // Without coalescing, the scratch array still needs its own slot.
        // The two input addresses may be identical.
        let plan = Plan::for_function(&analysis, id, |r| r, |_| true);
        assert_eq!(plan.field, None);
        assert_eq!(plan.update, None);
        assert_eq!(plan.result, Some(result));
        let ir = native::emit_hosted_llvm(&lowered).unwrap();
        let signature = format!(" @f{id}(ptr %return,");
        let pair = ir
            .split("\ndefine ")
            .find(|body| body.lines().next().unwrap().contains(&signature))
            .unwrap();
        assert!(pair.contains("icmp ult i64") && pair.contains("@anvl_panic("));
        // Two inputs can alias. Copy each field once, after the dynamic
        // bounds check, without updating the borrowed array itself.
        let mut transfers = pair.match_indices(", i64 64, i1 false)");
        assert!(
            transfers.next().unwrap().0 > pair.rfind("icmp ult i64").unwrap(),
            "{pair}"
        );
        assert_eq!(transfers.count(), 1, "{pair}");
        // Two 64-byte fields fill 128 bytes exactly. No whole-result
        // zero-fill or transfer through a temporary is needed.
        assert!(
            !pair
                .lines()
                .any(|l| l.contains("@llvm.mem") && l.contains(", i64 128, i1 false)")),
            "{pair}"
        );
    }

    #[cfg(feature = "native-dev")]
    #[test]
    fn both_fields_must_observe_the_updated_snapshot() {
        use anvl_runtime::{Outcome, RuntimeValue};
        let lowered = lower_fixture(
            b"module main;
            struct Pair { first:[u8;64], second:[u8;64], }
            fn pair(at:usize,left:[u8;64],right:[u8;64])->Pair !{panic} {
                var a=left; a[at]=right[0]; Pair { first:a, second:a }
            }
            fn main()->bool !{panic} {
                var a=[11_u8;64]; a[63]=17_u8; let p=pair(63_usize,a,a);
                p.first[63]==11_u8 && p.second[63]==11_u8 && a[63]==17_u8
            }",
            Target::DarwinX64V2,
        );
        assert_eq!(
            interpret(&lowered, &[], ExecutionLimits::default())
                .unwrap()
                .outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
        let ir = native::emit_hosted_llvm(&lowered).unwrap();
        let signature = format!(" @f{}(ptr %return,", callee(&lowered.program));
        let pair = ir
            .split("\ndefine ")
            .find(|body| body.lines().next().unwrap().contains(&signature))
            .unwrap();
        // This optimization has no second destination for the updated value.
        // Retain the private copy and both field copies.
        assert_eq!(pair.matches(", i64 64, i1 false)").count(), 3, "{pair}");
    }

    #[cfg(feature = "native-dev")]
    #[test]
    fn two_read_arrays_reach_the_callee_without_whole_buffer_copies() {
        let p = lower_fixture(
            b"module main;
            fn pick(a:[u8;64],b:[u8;64])->bool !{panic} { a[0]==b[63] }
            fn main()->bool !{panic} { pick([7_u8;64],[19_u8;64]) }",
            Target::DarwinX64V2,
        );
        let ir = native::emit_hosted_llvm(&p).unwrap();
        // Both arrays still have to be initialized and read. Neither the
        // caller's argument snapshots nor the two callee spills are needed.
        assert!(
            ir.lines().any(|l| l.contains("define internal")
                && l.contains("(ptr ")
                && l.contains(", ptr "))
        );
        assert_eq!(
            ir.lines()
                .filter(|l| l.contains("@llvm.memset.") && l.contains(", i64 64, i1 false)"))
                .count(),
            2
        );
        assert!(
            !ir.lines().any(
                |l| (l.contains("@llvm.memmove.") || l.contains("@llvm.memcpy."))
                    && l.contains(", i64 64, i1 false)")
            ),
            "{ir}"
        );
    }

    #[test]
    fn both_array_reads_can_borrow_until_a_write_or_overlap() {
        let p = compile(
            b"module main;
            fn blend(a:[u8;64],b:[u8;64])->[u8;64] !{panic} {
                var out=a; out[0]=b[63]; out
            }
            fn main()->u8 !{panic} { blend([7_u8;64],[19_u8;64])[0] }",
        );
        let id = callee(&p);
        let f = &p.functions[id];
        let &[a, b] = f.operands(f.blocks[0].parameters).unwrap() else {
            panic!()
        };
        let analysis = Analysis::new(&p);
        let plan = Plan::for_function(&analysis, id, |r| r, |_| true);
        assert!(plan.borrows(a) && plan.borrows(b));
        let shared = Plan::for_function(&analysis, id, |r| if r == b { a } else { r }, |_| true);
        assert!(!shared.borrows(a) && !shared.borrows(b));
        let update = f
            .operations
            .iter()
            .find_map(|op| match op {
                Op::ArraySet { result, .. } => Some(*result),
                _ => None,
            })
            .unwrap();
        let overwritten =
            Plan::for_function(&analysis, id, |r| if r == update { b } else { r }, |_| true);
        assert!(overwritten.borrows(a) && !overwritten.borrows(b));

        let caller = p.entry as usize;
        let ops = &p.functions[caller].operations;
        let (args, result) = ops
            .windows(3)
            .find_map(|ops| match ops {
                [
                    Op::LocalAddress {
                        slot: s,
                        initial: x,
                        ..
                    },
                    Op::LocalAddress {
                        slot: t,
                        initial: y,
                        ..
                    },
                    Op::Call { result, .. },
                ] => Some(([(*s as usize, *x), (*t as usize, *y)], *result)),
                _ => None,
            })
            .unwrap();
        let plan = Plan::for_function(&analysis, caller, |r| r, |_| true);
        for (slot, value) in args {
            assert_eq!(plan.argument(slot), Some(value));
            let overlap = Plan::for_function(
                &analysis,
                caller,
                |r| if r == result { value } else { r },
                |_| true,
            );
            assert_eq!(overlap.argument(slot), None);
        }
    }

    #[test]
    fn fallible_inout_never_borrows_its_destination_or_a_shared_snapshot() {
        let mut p = compile(
            b"module main;
            fn stamp(inout dst:[u8;64],src:[u8;64],i:usize)->u8 !{panic} {
                dst[0]=src[63]; dst[i]
            }
            fn main(i:usize)->u8 !{panic} {
                var dst=[3_u8;64]; stamp(inout dst,[29_u8;64],i)
            }",
        );
        let caller = p.entry as usize;
        let id = callee(&p);
        let f = &p.functions[id];
        let &[dst, src, _] = f.operands(f.blocks[0].parameters).unwrap() else {
            panic!()
        };
        let analysis = Analysis::new(&p);
        let plan = Plan::for_function(&analysis, id, |r| r, |_| true);
        assert!(!plan.borrows(dst) && plan.borrows(src));
        let addresses: Vec<_> = p.functions[caller]
            .operations
            .iter()
            .filter_map(|op| match *op {
                Op::LocalAddress { slot, initial, .. } => Some((slot as usize, initial)),
                _ => None,
            })
            .collect();
        let &[(write, _), (read, value)] = addresses.as_slice() else {
            panic!()
        };
        let args = Plan::for_function(&analysis, caller, |r| r, |_| true);
        assert_eq!(args.argument(write), None);
        assert_eq!(args.argument(read), Some(value));
        // An intervening definition ends the initial register's safe window,
        // even though the separate local is still usable by the callee.
        let mut stale = p.clone();
        let f = &mut stale.functions[caller];
        let call = f
            .operations
            .iter()
            .position(|op| matches!(op, Op::Call { .. }))
            .unwrap();
        let other = f.types.len() as Reg;
        f.types.push(f.types[value as usize]);
        f.operations.insert(
            call,
            Op::Copy {
                result: other,
                source: addresses[0].1,
            },
        );
        for b in &mut f.blocks {
            if b.operations.start > call {
                b.operations.start += 1;
            }
            if b.operations.end > call {
                b.operations.end += 1;
            }
        }
        let stale = Analysis::new(&stale);
        assert_eq!(
            Plan::for_function(
                &stale,
                caller,
                |r| if r == other { value } else { r },
                |_| true
            )
            .argument(read),
            None
        );

        // Even distinct address registers cannot share the inout storage.
        for op in &mut p.functions[caller].operations {
            if let Op::LocalAddress { slot, .. } = op
                && *slot as usize == read
            {
                *slot = write as u32;
            }
        }
        let changed = Analysis::new(&p);
        assert!(!Plan::for_function(&changed, id, |r| r, |_| true).borrows(src));
        assert_eq!(
            Plan::for_function(&changed, caller, |r| r, |_| true).argument(write),
            None
        );
    }

    #[test]
    fn repeated_input_fields_do_not_rescan_entry_roots() {
        const N: usize = 32;
        let mut fields = String::new();
        let mut values = String::new();
        for i in 0..N {
            fields.push_str(&format!("f{i}:[u8;40],"));
            values.push_str(&format!("f{i}:last,"));
        }
        let parameters = (0..N).map(|i| format!("p{i}:u8,")).collect::<String>();
        let arguments = "0_u8,".repeat(N);
        let src = format!(
            "module main;
             struct Input {{ data:[u8;40], }}
             struct Output {{ {fields} }}
             fn pack(first:Input,{parameters}last:[u8;40])->Output {{ Output {{ {values} }} }}
             fn main()->u8 !{{panic}} {{
                 let input=Input {{ data:[9_u8;40] }};
                 pack(input,{arguments}[7_u8;40]).f0[0]
             }}"
        );
        let p = compile(src.as_bytes());
        let id = callee(&p);
        let f = &p.functions[id];
        let entry = f.operands(f.blocks[0].parameters).unwrap();
        let (result, fields, _) = final_product(f).unwrap();
        assert_eq!(entry.len(), N + 2);
        assert_eq!(fields, &[*entry.last().unwrap(); N]);
        let visits = std::cell::Cell::new(0);
        let plan = Plan::for_function(
            &Analysis::new(&p),
            id,
            |r| {
                visits.set(visits.get() + 1);
                r
            },
            |_| true,
        );
        assert_eq!(plan.result, Some(result));
        assert_eq!(plan.field, None);
        assert!(plan.borrows(entry[0]) && plan.borrows(entry[N + 1]));
        assert!(!plan.borrows(entry[1]));
        let bound = 4 * (f.types.len() + fields.len());
        assert!(
            visits.get() <= bound,
            "{} root visits > {bound}",
            visits.get()
        );
    }

    #[test]
    fn backedge_may_preserve_an_input_but_never_overwrite_it() {
        let p = fixture();
        let mut f = p.functions[callee(&p)].clone();
        let entry = f.operands(f.blocks[0].parameters).unwrap().to_vec();
        let input = entry[0];
        let (other, _, _) = final_product(&f).unwrap();
        // Model a loop-carried block parameter coalesced with the input.
        let phi = f.types.len() as Reg;
        f.types.push(f.types[input as usize]);
        let start = f.operand_data.len() as u32;
        f.operand_data.extend([phi, input]);
        let target = f.blocks.len() as BlockId;
        f.blocks.push(Block {
            parameters: Operands { start, count: 1 },
            operations: 0..0,
            end: End::Jump(Edge {
                target,
                arguments: Operands {
                    start: start + 1,
                    count: 1,
                },
            }),
        });
        let root = |r| if r == phi { input } else { r };
        assert!(immutable(&f, &entry, &root, None)[input as usize]);
        f.operand_data[start as usize + 1] = other;
        assert!(!immutable(&f, &entry, &root, None)[input as usize]);
    }

    #[test]
    fn read_argument_keeps_snapshot_on_result_overlap_or_address_escape() {
        let mut p = fixture();
        let id = p.entry as usize;
        let f = &p.functions[id];
        let (slot, initial, result) = f
            .operations
            .windows(2)
            .find_map(|pair| match pair {
                [
                    Op::LocalAddress { slot, initial, .. },
                    Op::Call { result, .. },
                ] => Some((*slot as usize, *initial, *result)),
                _ => None,
            })
            .unwrap();
        let analysis = Analysis::new(&p);
        let plan = Plan::for_function(&analysis, id, |r| r, |_| true);
        assert_eq!(plan.argument(slot), Some(initial));
        let overlap = Plan::for_function(
            &analysis,
            id,
            |r| if r == result { initial } else { r },
            |_| true,
        );
        assert_eq!(overlap.argument(slot), None);
        let target = callee(&p);
        let mut writable = p.clone();
        std::sync::Arc::make_mut(&mut writable.functions[target].signature).parameters[0].1 =
            ParameterMode::Inout;
        let changed = Analysis::new(&writable);
        assert_eq!(
            Plan::for_function(&changed, id, |r| r, |_| true).argument(slot),
            None
        );
        assert_eq!(
            Plan::for_function(&changed, target, |r| r, |_| true).input,
            None
        );
        // Inject a function-value edge. Its indirect callers are outside the proof.
        p.functions[id].operations.push(Op::Function {
            result,
            function: target as FunctionId,
        });
        let indirect = Analysis::new(&p);
        assert_eq!(
            Plan::for_function(&indirect, id, |r| r, |_| true).argument(slot),
            None
        );
        assert_eq!(
            Plan::for_function(&indirect, target, |r| r, |_| true).result,
            None
        );
    }
}
