//! An indexed argument is a value in SSA. Recover a reference only when both
//! checked continuations restore the same elements of the very same array.
use super::*;
use anvl_ssa::{Block, Edge, Instruction, PatternStep, ProjectionKind, ValueId};
use rustc_hash::FxHashSet as Set;

const BAD: Error = Error::Invalid("effect on discarded panic path");

#[derive(Default)]
pub(in crate::shared) struct Plan {
    pub(in crate::shared) indexed: HashMap<u32, (u32, Reg, u32)>,
    pub(super) proven: Set<Reg>,
    pub(super) dead: Vec<usize>,
}

// Only direct single-predecessor projections have an unambiguous source.
// Keep definitions and edge arguments separate: the latter are not instructions.
struct Trace<'a> {
    blocks: &'a [Block],
    pred: Vec<Option<usize>>,
    inputs: HashMap<Reg, &'a A>,
    defs: HashMap<Reg, (&'a Instruction, usize, u32)>,
    entries: HashMap<Reg, u32>,
}

fn checked(block: &Block) -> Option<(&C, &[ValueId], &Edge, &Edge)> {
    let T::CheckedSwitch {
        outcome,
        success,
        panic,
    } = block.terminator()
    else {
        return None;
    };
    let ins = block.instructions().last()?;
    let S::Checked {
        operation,
        arguments,
        ..
    } = ins.operation()
    else {
        return None;
    };
    (ins.results().first()?.id() == *outcome).then_some((operation, arguments, success, panic))
}

fn update(op: &C) -> bool {
    matches!(op, C::ArrayUpdate)
        || matches!(op, C::PlaceUpdate {path} if **path == [ProjectionKind::Index])
}

pub(in crate::shared) fn plan(
    f: &anvl_ssa::Function,
    active: &[bool],
    aliases: &[Option<(Reg, u32)>],
    offsets: &[u32],
    fuel: &mut Fuel,
) -> Result<Plan, Error> {
    let mut plan = Plan::default();
    if aliases.is_empty() {
        return Ok(plan);
    }
    let blocks = f.blocks_ref();
    let mut trace = None;
    for (i, block) in blocks.iter().enumerate() {
        if !active[i] {
            continue;
        }
        let Some((C::Call { .. }, _, success, panic)) = checked(block) else {
            continue;
        };
        if !checked(&blocks[panic.target().get() as usize]).is_some_and(|(op, ..)| update(op)) {
            continue;
        }
        if trace.is_none() {
            trace = Some(Trace::new(f, offsets, fuel)?);
        }
        let trace = trace.as_ref().ok_or(BAD)?;
        trace.call(i, success, panic, aliases, &mut plan, fuel)?;
    }
    Ok(plan)
}

type Root = (Reg, Option<u32>);

#[derive(Clone, Copy)]
struct Loan {
    root: Root,
    index: Reg,
    ordinal: Option<u32>,
}

impl<'a> Trace<'a> {
    fn new(f: &'a anvl_ssa::Function, offsets: &[u32], fuel: &mut Fuel) -> Result<Self, Error> {
        let blocks = f.blocks_ref();
        let entries = blocks[0]
            .parameters()
            .iter()
            .zip(f.signature().parameter_modes())
            .filter(|(_, m)| **m == ParameterMode::Inout)
            .enumerate()
            .map(|(i, (p, _))| (p.id().get(), i as u32))
            .collect();
        let mut defs = HashMap::default();
        let mut inputs = HashMap::default();
        let mut pred = vec![None; blocks.len()];
        for (b, block) in blocks.iter().enumerate() {
            fuel.charge(1 + block.instructions().len())?;
            for (k, ins) in block.instructions().iter().enumerate() {
                fuel.charge(ins.results().len())?;
                for (j, r) in ins.results().iter().enumerate() {
                    defs.insert(r.id().get(), (ins, j, offsets[b] + k as u32));
                }
            }
            for edge in block.terminator().edges() {
                let t = edge.target().get() as usize;
                fuel.charge(1 + edge.arguments().len())?;
                if pred[t].replace(b).is_some() {
                    pred[t] = Some(usize::MAX);
                }
                for (p, a) in blocks[t].parameters().iter().zip(edge.arguments()) {
                    if pred[t] == Some(usize::MAX) {
                        inputs.remove(&p.id().get());
                    } else {
                        inputs.insert(p.id().get(), a);
                    }
                }
            }
        }
        Ok(Self {
            blocks,
            pred,
            inputs,
            defs,
            entries,
        })
    }

    // Projecting a Copy field before an owned record is opened and unpacking
    // it afterwards identify the same array. Follow only explicit forwarding.
    fn root(&self, mut id: Reg, fuel: &mut Fuel) -> Result<Root, Error> {
        let mut field = None;
        loop {
            fuel.charge(1)?;
            if let Some(A::Value(v)) = self.inputs.get(&id) {
                id = v.get();
                continue;
            }
            let Some(&(ins, n, _)) = self.defs.get(&id) else {
                break;
            };
            match ins.operation() {
                S::Pure {
                    operation: P::ArraySnapshot,
                    arguments,
                    ..
                } if field.is_none() => id = arguments[0].get(),
                S::Pure {
                    operation: P::ProjectField { field_ordinal },
                    arguments,
                    ..
                } if field.is_none() => {
                    field = Some(*field_ordinal);
                    id = arguments[0].get();
                }
                S::Pure {
                    operation: P::PatternProject { path },
                    arguments,
                    ..
                } if field.is_none() => {
                    let [PatternStep::Field(k)] = path.as_ref() else {
                        return Err(BAD);
                    };
                    field = Some(*k);
                    id = arguments[0].get();
                }
                S::UnpackPattern { value, paths } if field.is_none() => {
                    let [PatternStep::Field(k)] = paths.get(n).ok_or(BAD)?.as_ref() else {
                        return Err(BAD);
                    };
                    field = Some(*k);
                    id = value.get();
                }
                S::Pure {
                    operation: P::ConstructRecord { field_ordinals, .. },
                    arguments,
                    ..
                } if field.is_some() => {
                    fuel.charge(field_ordinals.len())?;
                    let pos = field_ordinals
                        .iter()
                        .position(|i| Some(*i) == field)
                        .ok_or(BAD)?;
                    id = arguments.get(pos).ok_or(BAD)?.get();
                    field = None;
                }
                _ => break,
            }
        }
        Ok((id, field))
    }

    // An entry address must still hold its input when the call starts. Do
    // not infer this from a value's type or an arbitrary previous commit.
    fn pristine(&self, mut b: usize, mut accesses: usize, fuel: &mut Fuel) -> Result<(), Error> {
        let mut first = true;
        loop {
            let block = self.blocks.get(b).ok_or(BAD)?;
            let (last, rest) = block.instructions().split_last().ok_or(BAD)?;
            fuel.charge(1 + rest.len())?;
            if !first
                && !matches!(
                    last.operation(),
                    S::Checked {
                        operation: C::Bounds,
                        ..
                    }
                )
            {
                return Err(BAD);
            }
            for ins in rest {
                match ins.operation() {
                    S::Constant(_)
                    | S::Copy { .. }
                    | S::Pure {
                        operation: P::ArraySnapshot,
                        ..
                    } => {}
                    S::BeginAccess {
                        mode: anvl_ssa::AccessMode::Inout,
                        ..
                    } => accesses = accesses.checked_sub(1).ok_or(BAD)?,
                    _ => return Err(BAD),
                }
            }
            if b == 0 {
                return if accesses == 0 && self.pred[0].is_none() {
                    Ok(())
                } else {
                    Err(BAD)
                };
            }
            let prev = self.pred[b].ok_or(BAD)?;
            if prev >= b
                || !checked(&self.blocks[prev])
                    .is_some_and(|(_, _, ok, _)| ok.target().get() as usize == b)
            {
                return Err(BAD);
            }
            b = prev;
            first = false;
        }
    }

    fn call(
        &self,
        b: usize,
        success: &Edge,
        panic: &Edge,
        aliases: &[Option<(Reg, u32)>],
        plan: &mut Plan,
        fuel: &mut Fuel,
    ) -> Result<(), Error> {
        let call = self.blocks[b].instructions().last().ok_or(BAD)?;
        let S::Checked {
            arguments,
            argument_modes,
            access_tokens,
            ..
        } = call.operation()
        else {
            return Err(BAD);
        };
        let outcome = call.results()[0].id();
        let mut loans = Vec::new();
        let mut occupied = Set::default();
        let mut single = Set::default();
        let mut seen = Set::default();
        fuel.charge(arguments.len())?;
        for ((arg, mode), token) in arguments.iter().zip(argument_modes).zip(access_tokens) {
            if *mode != ParameterMode::Inout {
                continue;
            }
            let token = token.ok_or(BAD)?;
            let (root, origin) = aliases
                .get(token.get() as usize)
                .copied()
                .flatten()
                .ok_or(BAD)?;
            if root != arg.get() {
                return Err(BAD);
            }
            let position = loans.len() + 1;
            for (edge, failed) in [(success, false), (panic, true)] {
                let index = position as u32;
                let expected = if failed {
                    A::CheckedPanicAt { outcome, index }
                } else {
                    A::CheckedSuccessAt { outcome, index }
                };
                if edge.arguments().get(position) != Some(&expected) {
                    return Err(BAD);
                }
            }
            let Some(A::CheckedSuccess(read)) = self.inputs.get(&root) else {
                // An opened sibling of a local record is already a private
                // slot. It may be returned and repacked, never projected here.
                if !self.entries.is_empty()
                    || !matches!(
                        self.defs.get(&root).map(|(i, ..)| i.operation()),
                        Some(S::UnpackPattern { .. })
                    )
                {
                    return Err(BAD);
                }
                loans.push(None);
                continue;
            };
            let &(ins, _, bound) = self.defs.get(&read.get()).ok_or(BAD)?;
            let S::Checked {
                operation: C::Bounds,
                arguments: args,
                result_type: anvl_ssa::SsaType::Language(anvl_type::CanonicalType::Primitive(kind)),
                result_ownership: anvl_ssa::Ownership::Copy,
                ..
            } = ins.operation()
            else {
                return Err(BAD);
            };
            if matches!(
                kind,
                anvl_type::PrimitiveType::Text
                    | anvl_type::PrimitiveType::Unit
                    | anvl_type::PrimitiveType::Never
            ) {
                return Err(BAD);
            }
            let [base, index] = args.as_ref() else {
                return Err(BAD);
            };
            let base = self.root(base.get(), fuel)?;
            let ordinal = self.entries.get(&base.0).copied();
            if !self.entries.is_empty() {
                let ord = ordinal.ok_or(BAD)?;
                if base.1.is_some()
                    || plan
                        .indexed
                        .insert(origin, (ord, index.get(), bound))
                        .is_some()
                {
                    return Err(BAD);
                }
            }
            // Distinct SSA numbers alone do not imply distinct indices.
            if let Some(S::Constant(Constant::Usize { value, .. })) =
                self.defs.get(&index.get()).map(|(i, ..)| i.operation())
            {
                if single.contains(&base) || !occupied.insert((base, *value)) {
                    return Err(BAD);
                }
            } else if seen.contains(&base) {
                return Err(BAD);
            } else {
                single.insert(base);
            }
            seen.insert(base);
            loans.push(Some(Loan {
                root: base,
                index: index.get(),
                ordinal,
            }));
        }
        if !self.entries.is_empty() {
            self.pristine(b, loans.len(), fuel)?;
        }
        if loans.iter().all(Option::is_none)
            || panic.arguments().first() != Some(&A::CheckedPanicAt { outcome, index: 0 })
        {
            return Err(BAD);
        }
        self.path(success, &loans, false, plan, fuel)?;
        self.path(panic, &loans, true, plan, fuel)?;
        plan.proven.insert(outcome.get());
        Ok(())
    }

    // Each update repeats a dominating check on the same array and index.
    // Both arms thread the last array through successive updates, using the
    // matching call result exactly once. Only the success arm runs natively.
    fn path(
        &self,
        edge: &Edge,
        loans: &[Option<Loan>],
        failed: bool,
        plan: &mut Plan,
        fuel: &mut Fuel,
    ) -> Result<(), Error> {
        let mut b = edge.target().get() as usize;
        let params = self.blocks[b].parameters();
        let mut latest = HashMap::default();
        let mut skip = 0;
        let local = self.entries.is_empty();
        for (i, loan) in loans.iter().enumerate() {
            let Some(loan) = loan else { continue };
            if !matches!(self.pred[b],Some(p) if p!=usize::MAX) {
                return Err(BAD);
            }
            let block = &self.blocks[b];
            let (op, args, ok, _) = checked(block).ok_or(BAD)?;
            let [array, index, changed] = args else {
                return Err(BAD);
            };
            if !update(op)
                || index.get() != loan.index
                || *changed != params.get(i + 1).ok_or(BAD)?.id()
            {
                return Err(BAD);
            }
            let (ins, prior) = block.instructions().split_last().ok_or(BAD)?;
            Self::cleanup(prior.get(skip..).ok_or(BAD)?, local, fuel)?;
            if let Some(previous) = latest.get(&loan.root) {
                if previous != array {
                    return Err(BAD);
                }
            } else if self.root(array.get(), fuel)? != loan.root {
                return Err(BAD);
            }
            if failed {
                plan.dead.push(b);
            }
            if ok.arguments().first() != Some(&A::CheckedSuccess(ins.results()[0].id())) {
                return Err(BAD);
            }
            b = ok.target().get() as usize;
            let next = &self.blocks[b];
            let updated = next.parameters().first().ok_or(BAD)?.id();
            latest.insert(loan.root, updated);
            if let Some(slot) = loan.ordinal {
                if !matches!(next.instructions().first().map(Instruction::operation),
                    Some(S::CommitEntryInout{ordinal,value}) if *ordinal==slot && *value==updated)
                {
                    return Err(BAD);
                }
                skip = 1;
            }
        }
        if failed {
            let end = &self.blocks[b];
            Self::cleanup(end.instructions().get(skip..).ok_or(BAD)?, local, fuel)?;
            let reason = params.first().ok_or(BAD)?.id();
            match end.terminator() {
                T::Panic(info) if local && *info == reason => {}
                T::PanicWithInout { info, inout, empty }
                    if !local && *info == reason && empty.is_empty() =>
                {
                    for ((root, _), value) in latest {
                        let slot = *self.entries.get(&root).ok_or(BAD)? as usize;
                        if inout.get(slot) != Some(&value) {
                            return Err(BAD);
                        }
                    }
                }
                _ => return Err(BAD),
            }
        }
        Ok(())
    }

    fn cleanup(instructions: &[Instruction], local: bool, fuel: &mut Fuel) -> Result<(), Error> {
        fuel.charge(1 + instructions.len())?;
        for ins in instructions {
            match ins.operation() {
                S::EndAccess { .. } | S::Drop { .. } => {}
                S::Pure {
                    operation: P::ConstructRecord { .. },
                    ..
                } if local => {}
                S::UnpackPattern { paths, .. } if local => {
                    // Field projections and non-observable drops only.
                    fuel.charge(paths.len())?;
                    if paths
                        .iter()
                        .any(|path| !matches!(path.as_ref(), [PatternStep::Field(_)]))
                    {
                        return Err(BAD);
                    }
                }
                _ => return Err(BAD),
            }
        }
        Ok(())
    }
}
