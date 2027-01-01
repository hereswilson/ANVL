//! Source-bound obligations checked independently of the lowered instructions.
use super::*;
pub(super) mod projected;
use anvl_ssa::{
    CheckedOperation as C, Constant, EdgeArgument as A, Operation as S, PureOperation as P,
    Terminator as T,
};
use rustc_hash::FxHashMap as HashMap;

pub(super) fn normal_edges(t: &T) -> impl DoubleEndedIterator<Item = &anvl_ssa::Edge> {
    let (cases, first, second): (&[anvl_ssa::SwitchCase], _, _) = match t {
        T::Jump(e) => (&[], Some(e), None),
        T::Branch {
            then_edge,
            else_edge,
            ..
        } => (&[], Some(then_edge), Some(else_edge)),
        T::CheckedSwitch { success, .. } => (&[], Some(success), None),
        T::Switch { cases, default, .. } => (cases, Some(default), None),
        _ => (&[], None, None),
    };
    cases.iter().map(|c| &c.edge).chain(first).chain(second)
}
pub(super) fn reachable(f: &anvl_ssa::Function, fuel: &mut Fuel) -> Result<Vec<bool>, Error> {
    let mut active = vec![false; f.blocks_ref().len()];
    let mut todo = vec![0u32];
    while let Some(i) = todo.pop() {
        fuel.charge(1)?;
        let slot = active
            .get_mut(i as usize)
            .ok_or(Error::Invalid("source block"))?;
        if *slot {
            continue;
        }
        *slot = true;
        for e in normal_edges(f.blocks_ref()[i as usize].terminator()) {
            todo.push(e.target().get());
        }
    }
    Ok(active)
}

/// Exclusive tokens forwarded across checked edges keep their originating access.
/// Different origins at a merge are deliberately unsupported, never guessed.
pub(super) fn exclusive_accesses(
    f: &anvl_ssa::Function,
    active: &[bool],
    count: usize,
    fuel: &mut Fuel,
) -> Result<Vec<Option<(Reg, u32)>>, Error> {
    let mut aliases = vec![None; count];
    let mut forwards = Vec::new();
    let mut origin = 1u32;
    for block in f.blocks_ref() {
        for ins in block.instructions() {
            fuel.charge(1)?;
            if active[block.id().get() as usize] {
                match ins.operation() {
                    S::BeginAccess {
                        root,
                        mode: anvl_ssa::AccessMode::Inout,
                    } => aliases[ins.results()[0].id().get() as usize] = Some((root.get(), origin)),
                    S::Copy { value } | S::Move { value }
                        if ins.results()[0].ty() == &anvl_ssa::SsaType::AccessToken =>
                    {
                        forwards.push((ins.results()[0].id().get(), value.get()))
                    }
                    _ => {}
                }
            }
            origin = origin
                .checked_add(1)
                .ok_or(Error::Limit("source origins"))?;
        }
        if active[block.id().get() as usize] {
            for edge in normal_edges(block.terminator()) {
                for (p, a) in f.blocks_ref()[edge.target().get() as usize]
                    .parameters()
                    .iter()
                    .zip(edge.arguments())
                {
                    if p.ty() == &anvl_ssa::SsaType::AccessToken
                        && let A::Value(a) = a
                    {
                        forwards.push((p.id().get(), a.get()));
                    }
                }
            }
        }
    }
    loop {
        let mut changed = false;
        for &(to, from) in &forwards {
            fuel.charge(1)?;
            if let Some(root) = aliases[from as usize] {
                match aliases[to as usize] {
                    None => {
                        aliases[to as usize] = Some(root);
                        changed = true;
                    }
                    Some(prior) if prior != root => {
                        return Err(Error::Unsupported("merged exclusive access origins"));
                    }
                    _ => {}
                }
            }
        }
        if !changed {
            break;
        }
    }
    Ok(aliases)
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PlaceOrigin {
    Unknown,
    Value,
    Borrowed,
    Parameter(u32),
}

/// Assignment commits identify current inout values; copies are snapshots,
/// not aliases. An affine read is live in SSA until its logical drop, but
/// the caller or enclosing aggregate retains its storage across block arguments.
pub(super) fn parameter_places(
    f: &anvl_ssa::Function,
    active: &[bool],
    owned: &mut [bool],
    fuel: &mut Fuel,
) -> Result<Vec<Option<u32>>, Error> {
    let params = f.blocks_ref()[0].parameters();
    let modes = f.signature().parameter_modes();
    if !modes.contains(&ParameterMode::Inout) && !owned.contains(&true) {
        return Ok(Vec::new());
    }
    let count = owned.len();
    let mut state = vec![PlaceOrigin::Value; count];
    let mut pinned = vec![false; count];
    let mut ordinal = 0;
    for (p, mode) in params.iter().zip(modes) {
        let i = p.id().get() as usize;
        state[i] = match mode {
            ParameterMode::Inout => {
                ordinal += 1;
                PlaceOrigin::Parameter(ordinal - 1)
            }
            ParameterMode::Read if owned[i] => PlaceOrigin::Borrowed,
            _ => continue,
        };
        pinned[i] = true;
    }
    for block in f
        .blocks_ref()
        .iter()
        .filter(|b| active[b.id().get() as usize])
    {
        if block.id().get() != 0 {
            for p in block.parameters() {
                state[p.id().get() as usize] = PlaceOrigin::Unknown;
            }
        }
        for ins in block.instructions() {
            fuel.charge(1)?;
            let (i, origin) = match ins.operation() {
                S::CommitEntryInout { ordinal, value } => {
                    (value.get() as usize, PlaceOrigin::Parameter(*ordinal))
                }
                // Reading a field or matching by reference creates a view.
                // A consuming match uses UnpackPattern and owns its results.
                S::Pure {
                    operation: P::ProjectField { .. } | P::Contents | P::PatternBorrow { .. },
                    ..
                } if owned[ins.results()[0].id().get() as usize] => {
                    (ins.results()[0].id().get() as usize, PlaceOrigin::Borrowed)
                }
                _ => continue,
            };
            if pinned[i] && state[i] != origin {
                return Err(Error::Unsupported("ambiguous inout snapshot"));
            }
            state[i] = origin;
            pinned[i] = true;
        }
    }
    if !pinned.contains(&true) {
        return Ok(Vec::new());
    }
    loop {
        fuel.charge(count)?;
        let mut incoming = vec![PlaceOrigin::Unknown; count];
        for block in f
            .blocks_ref()
            .iter()
            .filter(|b| active[b.id().get() as usize])
        {
            for e in normal_edges(block.terminator()) {
                let target = &f.blocks_ref()[e.target().get() as usize];
                for (p, a) in target.parameters().iter().zip(e.arguments()) {
                    fuel.charge(1)?;
                    let i = p.id().get() as usize;
                    if pinned[i] {
                        continue;
                    }
                    let candidate = match a {
                        A::Value(v) => state[v.get() as usize],
                        _ => PlaceOrigin::Value,
                    };
                    incoming[i] = match (incoming[i], candidate) {
                        (PlaceOrigin::Unknown, x) => x,
                        (x, PlaceOrigin::Unknown) => x,
                        (a, b) if a == b => a,
                        (PlaceOrigin::Borrowed, _) | (_, PlaceOrigin::Borrowed) => {
                            return Err(Error::Unsupported("merged owned and borrowed values"));
                        }
                        _ => PlaceOrigin::Value,
                    };
                }
            }
        }
        let mut changed = false;
        for (i, value) in incoming.into_iter().enumerate() {
            if !pinned[i] && value != PlaceOrigin::Unknown {
                let next = if state[i] == PlaceOrigin::Value {
                    PlaceOrigin::Value
                } else {
                    value
                };
                if state[i] != next {
                    state[i] = next;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    for (is_owned, origin) in owned.iter_mut().zip(&state) {
        if *origin == PlaceOrigin::Borrowed {
            *is_owned = false;
        }
    }
    if ordinal == 0 {
        return Ok(Vec::new());
    }
    Ok(state
        .into_iter()
        .map(|s| {
            if let PlaceOrigin::Parameter(i) = s {
                Some(i)
            } else {
                None
            }
        })
        .collect())
}

#[derive(Clone, Copy, Default)]
struct PanicMark {
    epoch: u32,
    alias: Option<u32>,
    panic: bool,
}
#[derive(Default)]
pub(super) struct PanicPaths {
    values: Vec<PanicMark>,
    seen: Vec<u32>,
    forward: Vec<(u32, Option<u32>, bool)>,
    epoch: u32,
}
impl PanicPaths {
    #[cfg(test)]
    pub(super) fn new(values: usize, blocks: usize) -> Self {
        Self {
            values: vec![PanicMark::default(); values],
            seen: vec![0; blocks],
            forward: Vec::new(),
            epoch: 0,
        }
    }
    fn get(&self, id: u32) -> PanicMark {
        let mark = self.values[id as usize];
        if mark.epoch == self.epoch {
            mark
        } else {
            PanicMark::default()
        }
    }
    fn mark(&mut self, id: u32, alias: Option<u32>, panic: bool) {
        let previous = self.get(id);
        self.values[id as usize] = PanicMark {
            epoch: self.epoch,
            alias: alias.or(previous.alias),
            panic: panic || previous.panic,
        };
    }
    pub(super) fn check(
        &mut self,
        f: &anvl_ssa::Function,
        edge: &anvl_ssa::Edge,
        call_inout: &[Option<u32>],
        fuel: &mut Fuel,
    ) -> Result<(), Error> {
        self.epoch = self
            .epoch
            .checked_add(1)
            .ok_or(Error::Limit("panic paths"))?;
        let target = &f.blocks_ref()[edge.target().get() as usize];
        for (p, a) in target.parameters().iter().zip(edge.arguments()) {
            match a {
                A::CheckedPanic(_) | A::CheckedPanicAt { index: 0, .. } => {
                    self.mark(p.id().get(), None, true)
                }
                A::CheckedPanicAt { index, .. } => self.mark(
                    p.id().get(),
                    call_inout.get(*index as usize - 1).copied().flatten(),
                    false,
                ),
                _ => {}
            }
        }
        let mut id = edge.target().get();
        loop {
            fuel.charge(1)?;
            let seen = &mut self.seen[id as usize];
            if *seen == self.epoch {
                return Err(Error::Invalid("cyclic discarded panic path"));
            }
            *seen = self.epoch;
            let block = &f.blocks_ref()[id as usize];
            for ins in block.instructions() {
                fuel.charge(1)?;
                match ins.operation() {
                    S::Copy { value } => {
                        let m = self.get(value.get());
                        self.mark(ins.results()[0].id().get(), m.alias, m.panic);
                    }
                    S::Drop { .. } | S::EndAccess { .. } | S::Pure { .. } | S::Constant(_) => {}
                    // This only publishes the call's already write-through value.
                    S::CommitEntryInout { ordinal, value }
                        if self.get(value.get()).alias == Some(*ordinal) => {}
                    _ => return Err(Error::Invalid("effect on discarded panic path")),
                }
            }
            match block.terminator() {
                T::Panic(v) | T::PanicWithInout { info: v, .. } if self.get(v.get()).panic => {
                    return Ok(());
                }
                T::Jump(e) => {
                    let to = &f.blocks_ref()[e.target().get() as usize];
                    self.forward.clear();
                    for (p, a) in to.parameters().iter().zip(e.arguments()) {
                        if let A::Value(v) = a {
                            let m = self.get(v.get());
                            self.forward.push((p.id().get(), m.alias, m.panic));
                        }
                    }
                    for i in 0..self.forward.len() {
                        let (id, alias, panic) = self.forward[i];
                        self.mark(id, alias, panic);
                    }
                    id = e.target().get();
                }
                _ => return Err(Error::Invalid("panic cleanup changes outcome")),
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum HeapFact {
    Function(Reg, DigestDescriptor),
    FunctionView(Reg, Reg),
    IndirectCall(Reg, Reg),
    Literal(Reg, Box<str>),
    PatternTexts(Vec<Box<str>>),
    Allocate(anvl_runtime::AllocationOperation, Box<[Reg]>, Repr),
    Query(Reg, anvl_runtime::TextQuery, Ids),
    Unbox(Reg, Reg),
    Contents(Reg, Reg),
}
fn pattern_texts(
    pattern: &anvl_ssa::PatternShape,
    fuel: &mut Fuel,
) -> Result<Vec<Box<str>>, Error> {
    enum Part<'a> {
        Shape(&'a anvl_ssa::PatternShape),
        Value(&'a anvl_ssa::PatternValue),
    }
    let mut todo = vec![Part::Shape(pattern)];
    let mut texts = Vec::new();
    while let Some(part) = todo.pop() {
        fuel.charge(1)?;
        match part {
            Part::Shape(p) => match p {
                anvl_ssa::PatternShape::Literal(v) => todo.push(Part::Value(v)),
                anvl_ssa::PatternShape::Tuple(v) => todo.extend(v.iter().map(Part::Shape)),
                anvl_ssa::PatternShape::Record { fields, .. } => {
                    todo.extend(fields.iter().map(|(_, p)| Part::Shape(p)))
                }
                anvl_ssa::PatternShape::Variant {
                    payload: Some(p), ..
                } => todo.push(Part::Shape(p)),
                _ => {}
            },
            Part::Value(v) => match v {
                anvl_ssa::PatternValue::Text(text) => texts.push(text.clone()),
                anvl_ssa::PatternValue::Tuple(v)
                | anvl_ssa::PatternValue::Array(v)
                | anvl_ssa::PatternValue::Record { fields: v, .. } => {
                    todo.extend(v.iter().map(Part::Value))
                }
                anvl_ssa::PatternValue::Variant {
                    payload: Some(p), ..
                } => todo.push(Part::Value(p)),
                _ => {}
            },
        }
    }
    Ok(texts)
}
/// Native exits publish the caller's storage. Prove it matches each SSA exit.
/// Check every path back to the last write, translating block parameters
/// separately on each edge (including loop backedges and panic cleanup).
fn check_inout_exits(
    f: &anvl_ssa::Function,
    active: &[bool],
    places: &[Option<u32>],
    aliases: &[Option<(Reg, u32)>],
    fuel: &mut Fuel,
) -> Result<(), Error> {
    if places.is_empty() {
        return Ok(());
    }
    let blocks = f.blocks_ref();
    let mut incoming = vec![Vec::new(); blocks.len()];
    let mut impossible = rustc_hash::FxHashSet::default();
    let mut last = HashMap::default();
    let mut pending = Vec::new();
    let mut seen = rustc_hash::FxHashSet::default();
    let mismatch = || Error::Unsupported("uncommitted inout exit");
    // No write yet leaves an obligation at the block entrance. A call
    // without a subsequent commit instead leaves an unknown value.
    let mut require = |write: Option<Option<Reg>>,
                       need: (usize, u32, Reg),
                       pending: &mut Vec<(usize, u32, Reg)>| {
        match write {
            Some(id) if id != Some(need.2) => return Err(mismatch()),
            None if seen.insert(need) => pending.push(need),
            _ => {}
        }
        Ok(())
    };
    let mut entry_slot = 0;
    for (param, mode) in blocks[0]
        .parameters()
        .iter()
        .zip(f.signature().parameter_modes())
    {
        if *mode == ParameterMode::Inout {
            last.insert((0, entry_slot), Some(param.id().get()));
            entry_slot += 1;
        }
    }
    for (b, block) in blocks.iter().enumerate() {
        fuel.charge(1)?;
        for edge in block.terminator().edges() {
            fuel.charge(1)?;
            incoming[edge.target().get() as usize].push((b, edge));
        }
        for ins in block.instructions() {
            fuel.charge(1)?;
            match ins.operation() {
                // After a consuming match, SSA fills missing inouts on
                // the impossible fallback with MatchFailure results. These
                // definitions halt in SSA and lower to unconditional traps.
                // Discarded checked-panic cleanup emits no such trap.
                S::Pure {
                    operation: P::MatchFailure,
                    ..
                } if active[b] => {
                    impossible.insert((b, ins.results()[0].id().get()));
                }
                S::CommitEntryInout { ordinal, value } => {
                    last.insert((b, *ordinal), Some(value.get()));
                }
                S::Call {
                    arguments,
                    access_tokens,
                    ..
                }
                | S::IndirectCall {
                    arguments,
                    access_tokens,
                    ..
                }
                | S::Checked {
                    arguments,
                    access_tokens,
                    ..
                } => {
                    for (arg, token) in arguments.iter().zip(access_tokens) {
                        fuel.charge(1)?;
                        let Some(token) = token else { continue };
                        let (root, _) = aliases
                            .get(token.get() as usize)
                            .copied()
                            .flatten()
                            .ok_or_else(mismatch)?;
                        if let Some(slot) = places[root as usize] {
                            // The callee reads through this address, then may
                            // overwrite it. A pre-call commit cannot cover its exit.
                            require(
                                last.insert((b, slot), None),
                                (b, slot, arg.get()),
                                &mut pending,
                            )?;
                        }
                    }
                }
                _ => {}
            }
        }
        let (values, empty): (&[anvl_ssa::ValueId], &[u32]) = match block.terminator() {
            T::ReturnWithInout { inout, .. } => (inout, &[]),
            T::PanicWithInout { inout, empty, .. } => (inout, empty),
            _ => continue,
        };
        let mut slot = 0;
        let mut holes = empty.iter().copied().peekable();
        for value in values {
            fuel.charge(1)?;
            while holes.next_if_eq(&slot).is_some() {
                slot += 1;
            }
            if !impossible.contains(&(b, value.get())) {
                require(
                    last.get(&(b, slot)).copied(),
                    (b, slot, value.get()),
                    &mut pending,
                )?;
            }
            slot += 1;
        }
    }
    while let Some((b, slot, wanted)) = pending.pop() {
        fuel.charge(1)?;

        let params = blocks[b].parameters();
        fuel.charge(params.len())?;
        let pos = params.iter().position(|p| p.id().get() == wanted);
        if incoming[b].is_empty() {
            return Err(mismatch());
        }
        for &(pred, edge) in &incoming[b] {
            fuel.charge(1)?;
            let id = match pos {
                None => wanted,
                Some(i) => match &edge.arguments()[i] {
                    A::Value(v) => v.get(),
                    _ => return Err(mismatch()),
                },
            };
            // A shared return finalizer receives the placeholder on
            // this edge only. Still prove every other predecessor.
            if !impossible.contains(&(pred, id)) {
                require(
                    last.get(&(pred, slot)).copied(),
                    (pred, slot, id),
                    &mut pending,
                )?;
            }
        }
    }
    Ok(())
}

pub(super) type DropFact = (u32, Reg, Box<[Box<[anvl_ssa::PatternStep]>]>);
#[derive(Default)]
pub(super) struct Scratch {
    kinds: Vec<Option<Repr>>,
    origins: Vec<Origin>,
    call_targets: Vec<Option<DigestDescriptor>>,
    match_failures: Vec<bool>,
    offsets: Vec<u32>,
    required: Vec<(u32, PanicPayload, Option<Predicate>)>,
    panic_paths: PanicPaths,
    heap: HashMap<u32, HeapFact>,
    drops: Vec<DropFact>,
    panic_text: HashMap<u32, Reg>,
    call_access: HashMap<u32, Vec<Option<u32>>>,
    exclusive_roots: HashMap<u32, (Reg, Option<u32>)>,
    indexed_accesses: HashMap<u32, (u32, Reg, u32)>,
}
pub(super) struct Facts<'a> {
    pub heap: &'a HashMap<u32, HeapFact>,
    pub drops: &'a [DropFact],
    pub panic_text: &'a HashMap<u32, Reg>,
    pub call_access: &'a HashMap<u32, Vec<Option<u32>>>,
    pub exclusive_roots: &'a HashMap<u32, (Reg, Option<u32>)>,
    pub indexed_accesses: &'a HashMap<u32, (u32, Reg, u32)>,
    pub origins: &'a [Origin],
    pub call_targets: &'a [Option<DigestDescriptor>],
    pub match_failures: &'a [bool],
    pub value_types: &'a [Option<Repr>],
    pub checks: &'a [(u32, PanicPayload, Option<Predicate>)],
}

pub(super) fn facts<'a>(
    verified: &anvl_ssa::VerifiedFunction,
    representations: &Representations,
    limits: Limits,
    fuel: &mut Fuel,
    scratch: &'a mut Scratch,
) -> Result<Facts<'a>, Error> {
    let f = verified.function();
    let active = reachable(f, fuel)?;
    let count = verified.instruction_count();
    if verified.value_count() > limits.values {
        return Err(Error::Limit("values"));
    }
    let Scratch {
        kinds,
        origins,
        call_targets,
        match_failures,
        offsets,
        required,
        panic_paths,
        heap,
        drops,
        panic_text,
        call_access,
        exclusive_roots,
        indexed_accesses,
    } = scratch;
    kinds.clear();
    kinds.extend(verified.primitive_value_types().iter().map(|p| {
        p.and_then(|p| ScalarType::primitive(p).ok())
            .map(Repr::scalar)
    }));
    fuel.charge(kinds.len())?;
    origins.clear();
    origins.reserve(count + 1);
    origins.push(Origin::default());
    match_failures.clear();
    match_failures.push(false);
    call_targets.clear();
    if !verified.referenced_definitions().is_empty() {
        call_targets.resize(count + 1, None);
    }
    offsets.clear();
    required.clear();
    call_access.clear();
    exclusive_roots.clear();
    let mut needs_access = false;
    heap.clear();
    drops.clear();
    panic_text.clear();
    let mut owned = vec![false; kinds.len()];
    for block in f.blocks_ref() {
        offsets.push(origins.len() as u32);
        if !verified.layout_types().is_empty() {
            for d in block
                .parameters()
                .iter()
                .chain(block.instructions().iter().flat_map(|i| i.results()))
            {
                let i = d.id().get() as usize;
                owned[i] = d.ownership() == anvl_ssa::Ownership::Affine;
                if kinds[i].is_none() {
                    kinds[i] = representations.get(d.ty()).ok();
                }
            }
        }
        for ins in block.instructions() {
            fuel.charge(1)?;
            // VerifiedFunction already proves each instruction's owner (SSA-SUBJECT).
            // Shared verification binds that owner once and checks local ordinals here.
            origins.push(Origin::instruction(ins));
            match_failures.push(matches!(
                ins.operation(),
                S::Pure {
                    operation: P::MatchFailure,
                    ..
                }
            ));
            match ins.operation() {
                S::Call {
                    callee,
                    argument_modes,
                    ..
                }
                | S::Checked {
                    operation: C::Call { callee, .. },
                    argument_modes,
                    ..
                } => {
                    needs_access |= argument_modes.contains(&ParameterMode::Inout);
                    call_targets[origins.len() - 1] = Some(callee.clone());
                }
                S::IndirectCall { argument_modes, .. }
                | S::Checked {
                    operation: C::IndirectCall { .. },
                    argument_modes,
                    ..
                } => needs_access |= argument_modes.contains(&ParameterMode::Inout),

                _ => {}
            }
        }
    }
    let max = kinds.len();
    let places = parameter_places(f, &active, &mut owned, fuel)?;
    let aliases = if needs_access {
        exclusive_accesses(f, &active, max, fuel)?
    } else {
        Vec::new()
    };
    panic_paths.values.resize(max, PanicMark::default());
    panic_paths.seen.resize(f.blocks_ref().len(), 0);
    let projected = projected::plan(f, &active, &aliases, offsets, fuel)?;
    *indexed_accesses = projected.indexed;
    // Even the failure edges of redundant bounds checks must not hide effects.
    for b in projected.dead {
        let T::CheckedSwitch { panic, .. } = f.blocks_ref()[b].terminator() else {
            return Err(Error::Invalid("indexed cleanup"));
        };
        panic_paths.check(f, panic, &[], fuel)?;
    }
    let mut calls = HashMap::default();
    let mut indexed_calls = rustc_hash::FxHashSet::default();
    for block in f
        .blocks_ref()
        .iter()
        .filter(|b| active[b.id().get() as usize])
    {
        let mut panic_cleanup = false;
        for (index, ins) in block.instructions().iter().enumerate() {
            let source_origin = offsets[block.id().get() as usize] + index as u32;
            fuel.charge(1)?;
            let first = || {
                ins.results()
                    .first()
                    .map(|d| d.id().get())
                    .ok_or(Error::Invalid("heap source result"))
            };
            let drop_needed =
                |v: u32| kinds[v as usize].is_some_and(|t| t.needs_drop(&representations.layouts));
            match ins.operation() {
                S::Call {
                    argument_modes,
                    access_tokens,
                    ..
                }
                | S::IndirectCall {
                    argument_modes,
                    access_tokens,
                    ..
                }
                | S::Checked {
                    argument_modes,
                    access_tokens,
                    ..
                } if argument_modes.contains(&ParameterMode::Inout) => {
                    let offset = usize::from(matches!(
                        ins.operation(),
                        S::IndirectCall { .. }
                            | S::Checked {
                                operation: C::IndirectCall { .. },
                                ..
                            }
                    ));
                    let origins = argument_modes
                        .iter()
                        .zip(access_tokens)
                        .skip(offset)
                        .map(|(mode, token)| {
                            if *mode != ParameterMode::Inout {
                                return Ok(None);
                            }
                            let token = token.ok_or(Error::Invalid("call access token"))?.get();
                            aliases
                                .get(token as usize)
                                .copied()
                                .flatten()
                                .map(|(_, origin)| Some(origin))
                                .ok_or(Error::Unsupported("unresolved call access"))
                        })
                        .collect::<Result<Vec<_>, Error>>()?;
                    // An element address is justified only for the one checked
                    // call whose success and failure projections were proved.
                    if !indexed_accesses.is_empty() {
                        for origin in origins.iter().flatten() {
                            fuel.charge(1)?;
                            if indexed_accesses.contains_key(origin)
                                && !indexed_calls.insert(*origin)
                            {
                                return Err(Error::Invalid("reused indexed access"));
                            }
                        }
                    }
                    call_access.insert(source_origin, origins);
                }
                S::BeginAccess {
                    root,
                    mode: anvl_ssa::AccessMode::Inout,
                } => {
                    exclusive_roots.insert(
                        source_origin,
                        (
                            root.get(),
                            places.get(root.get() as usize).copied().flatten(),
                        ),
                    );
                }
                _ => {}
            }
            match ins.operation() {
                S::Constant(Constant::Function { definition, .. }) => {
                    heap.insert(
                        source_origin,
                        HeapFact::Function(first()?, definition.clone()),
                    );
                }
                S::Pure {
                    operation: P::FunctionView { .. },
                    arguments,
                    ..
                } => {
                    heap.insert(
                        source_origin,
                        HeapFact::FunctionView(first()?, arguments[0].get()),
                    );
                }
                S::IndirectCall { arguments, .. }
                | S::Checked {
                    operation: C::IndirectCall { .. },
                    arguments,
                    ..
                } => {
                    heap.insert(
                        source_origin,
                        HeapFact::IndirectCall(first()?, arguments[0].get()),
                    );
                }
                S::Constant(Constant::Text(text)) => {
                    heap.insert(source_origin, HeapFact::Literal(first()?, text.clone()));
                }
                S::Allocate {
                    operation,
                    arguments,
                    ..
                } => {
                    let args = arguments.iter().map(|v| v.get()).collect::<Box<[Reg]>>();
                    if *operation == anvl_runtime::AllocationOperation::TryBox
                        && drop_needed(args[0])
                    {
                        drops.push((source_origin, args[0], Box::new([])));
                    }
                    heap.insert(
                        source_origin,
                        HeapFact::Allocate(
                            *operation,
                            args,
                            kinds[first()? as usize].ok_or(Error::Invalid("allocation type"))?,
                        ),
                    );
                }
                S::Pure {
                    operation:
                        P::TextQuery {
                            operation: query, ..
                        },
                    arguments,
                    ..
                } => {
                    heap.insert(
                        source_origin,
                        HeapFact::Query(
                            first()?,
                            query.clone(),
                            Ids::new(arguments.iter().map(|v| v.get()))?,
                        ),
                    );
                }
                S::Pure {
                    operation: P::PatternTest { pattern },
                    ..
                } => {
                    let texts = pattern_texts(pattern, fuel)?;
                    if !texts.is_empty() {
                        heap.insert(source_origin, HeapFact::PatternTexts(texts));
                    }
                }
                S::Pure {
                    operation: P::Contents,
                    arguments,
                    ..
                } => {
                    let fact = HeapFact::Contents(first()?, arguments[0].get());
                    heap.insert(source_origin, fact);
                }
                S::Pure {
                    operation: P::Unbox,
                    arguments,
                    ..
                } => {
                    heap.insert(source_origin, HeapFact::Unbox(first()?, arguments[0].get()));
                }
                S::Drop { value }
                    if !panic_cleanup
                        && owned[value.get() as usize]
                        && drop_needed(value.get()) =>
                {
                    drops.push((source_origin, value.get(), Box::new([])))
                }
                S::UnpackPattern { value, paths }
                    if owned[value.get() as usize]
                        && drop_needed(value.get())
                        && !paths.iter().any(|p| p.is_empty()) =>
                {
                    drops.push((source_origin, value.get(), paths.clone()))
                }
                _ => {}
            }
            let (primitive, args) = match ins.operation() {
                S::Pure {
                    operation: P::Binary(op),
                    arguments,
                    ..
                }
                | S::Checked {
                    operation: C::Binary(op),
                    arguments,
                    ..
                } => (Some(Primitive::Binary(*op)), arguments.as_ref()),
                S::Pure {
                    operation: P::Unary(op),
                    arguments,
                    ..
                }
                | S::Checked {
                    operation: C::Unary(op),
                    arguments,
                    ..
                } => (Some(Primitive::Unary(*op)), arguments.as_ref()),
                S::Pure {
                    operation: P::Convert(c),
                    arguments,
                    ..
                }
                | S::Checked {
                    operation: C::Convert(c),
                    arguments,
                    ..
                } => (
                    Some(Primitive::Convert {
                        source: ScalarType::primitive(c.source)?,
                        target: ScalarType::primitive(c.target)?,
                        policy: c.policy,
                    }),
                    arguments.as_ref(),
                ),
                S::Checked {
                    operation: C::Call { .. } | C::IndirectCall { .. },
                    arguments,
                    argument_modes,
                    ..
                } => {
                    if argument_modes.contains(&ParameterMode::Inout) {
                        calls.insert(
                            ins.results()[0].id().get(),
                            arguments
                                .iter()
                                .zip(argument_modes)
                                .filter(|(_, m)| **m == ParameterMode::Inout)
                                .map(|(v, _)| places.get(v.get() as usize).copied().flatten())
                                .collect::<Vec<_>>(),
                        );
                    }
                    (None, &[][..])
                }
                S::Checked {
                    operation: C::Assert,
                    arguments,
                    ..
                } => {
                    required.push((
                        source_origin,
                        PanicPayload::AssertionFailed,
                        Some(Predicate::True(arguments[0].get())),
                    ));
                    (None, &[][..])
                }
                S::Checked {
                    operation: C::Contract { phase, ordinal },
                    arguments,
                    ..
                } => {
                    required.push((
                        source_origin,
                        PanicPayload::ContractViolation {
                            phase: *phase,
                            ordinal: *ordinal,
                        },
                        Some(Predicate::True(arguments[0].get())),
                    ));
                    (None, &[][..])
                }
                S::Checked {
                    operation: C::Bounds | C::ArrayUpdate,
                    arguments,
                    ..
                } => {
                    let repr = kinds[arguments[0].get() as usize]
                        .ok_or(Error::Invalid("array source type"))?;
                    let array = repr
                        .aggregate_id()
                        .and_then(|id| representations.layouts[id as usize].array)
                        .ok_or(Error::Invalid("array source type"))?;
                    required.push((
                        source_origin,
                        PanicPayload::Bounds,
                        Some(Predicate::InBounds {
                            index: arguments[1].get(),
                            length: array.count as u64,
                        }),
                    ));
                    (None, &[][..])
                }
                S::Checked {
                    operation: C::PlaceBounds { path } | C::PlaceUpdate { path },
                    arguments,
                    ..
                } => {
                    let mut repr = kinds[arguments[0].get() as usize]
                        .ok_or(Error::Invalid("place source type"))?;
                    let mut indices = arguments[1..].iter();
                    for step in path {
                        fuel.charge(1)?;
                        let id = repr
                            .aggregate_id()
                            .ok_or(Error::Invalid("place source layout"))?;
                        let layout = &representations.layouts[id as usize];
                        repr = match step {
                            anvl_ssa::ProjectionKind::Field(i) => {
                                layout
                                    .component(*i as usize)
                                    .ok_or(Error::Invalid("place source field"))?
                                    .repr
                            }
                            anvl_ssa::ProjectionKind::Index => {
                                let a = layout.array.ok_or(Error::Invalid("place source array"))?;
                                let index = indices
                                    .next()
                                    .ok_or(Error::Invalid("place source index"))?
                                    .get();
                                required.push((
                                    source_origin,
                                    PanicPayload::Bounds,
                                    Some(Predicate::InBounds {
                                        index,
                                        length: a.count as u64,
                                    }),
                                ));
                                a.element
                            }
                        };
                    }
                    (None, &[][..])
                }
                S::MakePanic { payload, message } => {
                    // Explicit text travels in a message register. The tag
                    // alone can represent only the empty explicit message.
                    if matches!(payload, Some(PanicPayload::Explicit(text)) if !text.is_empty()) {
                        return Err(Error::Unsupported("static explicit panic text"));
                    }
                    panic_cleanup = true;
                    let p = payload
                        .clone()
                        .unwrap_or_else(|| PanicPayload::Explicit("".into()));
                    if payload.is_none() {
                        panic_text.insert(
                            source_origin,
                            message.ok_or(Error::Invalid("panic text"))?.get(),
                        );
                    }
                    required.push((source_origin, p, None));
                    (None, &[][..])
                }
                _ => (None, &[][..]),
            };
            if let Some(p) = primitive {
                let k = kinds
                    .get(
                        args.first()
                            .ok_or(Error::Invalid("source primitive"))?
                            .get() as usize,
                    )
                    .copied()
                    .flatten()
                    .ok_or(Error::Invalid("source operand type"))?;
                let Some(k) = k.scalar_kind() else {
                    if matches!(
                        p,
                        Primitive::Binary(
                            anvl_runtime::BinaryOperator::Equal
                                | anvl_runtime::BinaryOperator::NotEqual
                        )
                    ) {
                        continue;
                    }
                    return Err(Error::Invalid("aggregate scalar primitive"));
                };
                for (predicate, payload) in
                    verify::requirements(&p, &Ids::new(args.iter().map(|v| v.get()))?, k)?
                        .into_iter()
                        .flatten()
                {
                    required.push((source_origin, payload, Some(predicate)));
                }
            }
        }
        if let T::CheckedSwitch { outcome, panic, .. } = block.terminator()
            && !projected.proven.contains(&outcome.get())
        {
            panic_paths.check(
                f,
                panic,
                calls.get(&outcome.get()).map(Vec::as_slice).unwrap_or(&[]),
                fuel,
            )?;
        }
    }
    check_inout_exits(f, &active, &places, &aliases, fuel)?;
    Ok(Facts {
        call_access,
        exclusive_roots,
        indexed_accesses,
        heap,
        drops,
        panic_text,
        origins,
        call_targets,
        match_failures,
        value_types: kinds,
        checks: required,
    })
}
