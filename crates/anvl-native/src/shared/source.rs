//! Source-bound obligations checked independently of the lowered instructions.
use super::*;
use anvl_ssa::{
    CheckedOperation as C, Constant, EdgeArgument as A, Operation as S, PureOperation as P,
    SsaType, Terminator as T,
};
use anvl_type::CanonicalType;
use std::collections::{HashMap, HashSet};

pub(super) fn kind(ty: &SsaType) -> Result<ScalarType, Error> {
    match ty {
        SsaType::Language(CanonicalType::Primitive(p)) => ScalarType::primitive(*p),
        SsaType::Checked(t) => kind(t),
        SsaType::CheckedCall { result, .. } => kind(result),
        _ => Err(Error::Unsupported("non-scalar type")),
    }
}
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Origin {
    Unknown,
    Value,
    Parameter(u32),
}

/// Assignment commits identify current inout values; copies are snapshots,
/// not aliases. Phi origins use a bounded monotone conflict fixpoint.
pub(super) fn parameter_places(
    f: &anvl_ssa::Function,
    active: &[bool],
    count: usize,
    fuel: &mut Fuel,
) -> Result<Vec<Option<u32>>, Error> {
    if !f
        .signature()
        .parameter_modes()
        .contains(&ParameterMode::Inout)
    {
        return Ok(Vec::new());
    }
    let mut state = vec![Origin::Value; count];
    let mut pinned = vec![false; count];
    let mut ordinal = 0;
    for (i, p) in f.blocks_ref()[0].parameters().iter().enumerate() {
        if f.signature().parameter_modes().get(i) == Some(&ParameterMode::Inout) {
            state[p.id().get() as usize] = Origin::Parameter(ordinal);
            pinned[p.id().get() as usize] = true;
            ordinal += 1;
        }
    }
    if ordinal == 0 {
        return Ok(Vec::new());
    }
    for block in f
        .blocks_ref()
        .iter()
        .filter(|b| active[b.id().get() as usize])
    {
        if block.id().get() != 0 {
            for p in block.parameters() {
                state[p.id().get() as usize] = Origin::Unknown;
            }
        }
        for ins in block.instructions() {
            fuel.charge(1)?;
            if let S::CommitEntryInout { ordinal, value } = ins.operation() {
                let i = value.get() as usize;
                if pinned[i] && state[i] != Origin::Parameter(*ordinal) {
                    return Err(Error::Unsupported("ambiguous inout snapshot"));
                }
                state[i] = Origin::Parameter(*ordinal);
                pinned[i] = true;
            }
        }
    }
    loop {
        fuel.charge(count)?;
        let mut incoming = vec![Origin::Unknown; count];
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
                        _ => Origin::Value,
                    };
                    incoming[i] = match (incoming[i], candidate) {
                        (Origin::Unknown, x) => x,
                        (x, Origin::Unknown) => x,
                        (a, b) if a == b => a,
                        _ => Origin::Value,
                    };
                }
            }
        }
        let mut changed = false;
        for (i, value) in incoming.into_iter().enumerate() {
            if !pinned[i] && value != Origin::Unknown {
                let next = if state[i] == Origin::Value {
                    Origin::Value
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
    Ok(state
        .into_iter()
        .map(|s| {
            if let Origin::Parameter(i) = s {
                Some(i)
            } else {
                None
            }
        })
        .collect())
}

pub(super) fn static_text(
    f: &anvl_ssa::Function,
    fuel: &mut Fuel,
) -> Result<HashMap<u32, Box<str>>, Error> {
    let mut result = HashMap::new();
    for block in f.blocks_ref() {
        for ins in block.instructions() {
            fuel.charge(1)?;
            if let S::Constant(Constant::Text(t)) = ins.operation() {
                result.insert(ins.results()[0].id().get(), t.clone());
            }
        }
    }
    if result.is_empty() {
        return Ok(result);
    }
    let copies = f
        .blocks_ref()
        .iter()
        .flat_map(|b| b.instructions())
        .filter_map(|ins| match ins.operation() {
            S::Copy { value } | S::Move { value } if !ins.results().is_empty() => {
                Some((ins.results()[0].id().get(), value.get()))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    loop {
        let before = result.len();
        for (to, from) in &copies {
            fuel.charge(1)?;
            if !result.contains_key(to)
                && let Some(t) = result.get(from).cloned()
            {
                result.insert(*to, t);
            }
        }
        if before == result.len() {
            break;
        }
    }
    Ok(result)
}

pub(super) fn panic_path(
    f: &anvl_ssa::Function,
    edge: &anvl_ssa::Edge,
    call_inout: &[Option<u32>],
    fuel: &mut Fuel,
) -> Result<(), Error> {
    let mut aliases = HashMap::new();
    let mut panic_values = HashSet::new();
    let target = &f.blocks_ref()[edge.target().get() as usize];
    for (p, a) in target.parameters().iter().zip(edge.arguments()) {
        match a {
            A::CheckedPanic(_) | A::CheckedPanicAt { index: 0, .. } => {
                panic_values.insert(p.id().get());
            }
            A::CheckedPanicAt { index, .. } => {
                if let Some(Some(i)) = call_inout.get(*index as usize - 1) {
                    aliases.insert(p.id().get(), *i);
                }
            }
            _ => {}
        }
    }
    let mut id = edge.target().get();
    let mut seen = HashSet::new();
    loop {
        fuel.charge(1)?;
        if !seen.insert(id) {
            return Err(Error::Invalid("cyclic discarded panic path"));
        }
        let block = &f.blocks_ref()[id as usize];
        for ins in block.instructions() {
            fuel.charge(1)?;
            match ins.operation() {
                S::Copy { value } => {
                    let r = ins.results()[0].id().get();
                    if let Some(i) = aliases.get(&value.get()).copied() {
                        aliases.insert(r, i);
                    }
                    if panic_values.contains(&value.get()) {
                        panic_values.insert(r);
                    }
                }
                S::Drop { .. } | S::EndAccess { .. } | S::Pure { .. } | S::Constant(_) => {}
                // Erase only a proven identity publication of a call's already
                // write-through inout result. It is not an additional store.
                S::CommitEntryInout { ordinal, value }
                    if aliases.get(&value.get()) == Some(ordinal) => {}
                _ => return Err(Error::Invalid("effect on discarded panic path")),
            }
        }
        match block.terminator() {
            T::Panic(v) | T::PanicWithInout { info: v, .. } if panic_values.contains(&v.get()) => {
                return Ok(());
            }
            T::Jump(e) => {
                let to = &f.blocks_ref()[e.target().get() as usize];
                let (mut next_aliases, mut next_panics) = (HashMap::new(), HashSet::new());
                for (p, a) in to.parameters().iter().zip(e.arguments()) {
                    if let A::Value(v) = a {
                        if let Some(i) = aliases.get(&v.get()).copied() {
                            next_aliases.insert(p.id().get(), i);
                        }
                        if panic_values.contains(&v.get()) {
                            next_panics.insert(p.id().get());
                        }
                    }
                }
                aliases.extend(next_aliases);
                panic_values.extend(next_panics);
                id = e.target().get();
            }
            _ => return Err(Error::Invalid("panic cleanup changes outcome")),
        }
    }
}

pub(super) struct Facts {
    pub value_types: Vec<Option<ScalarType>>,
    pub checks: Vec<(u32, PanicPayload, Option<Predicate>)>,
}

pub(super) fn facts(
    f: &anvl_ssa::Function,
    limits: Limits,
    fuel: &mut Fuel,
) -> Result<Facts, Error> {
    let active = reachable(f, fuel)?;
    let max = f
        .blocks_ref()
        .iter()
        .flat_map(|b| {
            b.parameters()
                .iter()
                .chain(b.instructions().iter().flat_map(|i| i.results()))
        })
        .map(|d| d.id().get() as usize + 1)
        .max()
        .unwrap_or(0);
    if max > limits.values {
        return Err(Error::Limit("values"));
    }
    let mut kinds = vec![None; max];
    for block in f.blocks_ref() {
        for d in block
            .parameters()
            .iter()
            .chain(block.instructions().iter().flat_map(|i| i.results()))
        {
            fuel.charge(1)?;
            if let Ok(k) = kind(d.ty()) {
                kinds[d.id().get() as usize] = Some(k);
            }
        }
    }
    let places = parameter_places(f, &active, max, fuel)?;
    let texts = static_text(f, fuel)?;
    let mut required = Vec::new();
    let mut calls = HashMap::new();
    for block in f
        .blocks_ref()
        .iter()
        .filter(|b| active[b.id().get() as usize])
    {
        for ins in block.instructions() {
            fuel.charge(1)?;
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
                    operation: C::Call { .. },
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
                        ins.semantic_subject()
                            .ok_or(Error::Invalid("assert source"))?
                            .structural_ordinal(),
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
                        ins.semantic_subject()
                            .ok_or(Error::Invalid("contract source"))?
                            .structural_ordinal(),
                        PanicPayload::ContractViolation {
                            phase: *phase,
                            ordinal: *ordinal,
                        },
                        Some(Predicate::True(arguments[0].get())),
                    ));
                    (None, &[][..])
                }
                S::MakePanic { payload, message } => {
                    let p = if let Some(p) = payload {
                        p.clone()
                    } else {
                        PanicPayload::Explicit(
                            texts
                                .get(&message.ok_or(Error::Invalid("panic text"))?.get())
                                .cloned()
                                .ok_or(Error::Unsupported("dynamic panic text"))?,
                        )
                    };
                    required.push((
                        ins.semantic_subject()
                            .ok_or(Error::Invalid("panic source"))?
                            .structural_ordinal(),
                        p,
                        None,
                    ));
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
                for (predicate, payload) in
                    verify::requirements(&p, &Ids::new(args.iter().map(|v| v.get()))?, k)?
                        .into_iter()
                        .flatten()
                {
                    required.push((
                        ins.semantic_subject()
                            .ok_or(Error::Invalid("check source"))?
                            .structural_ordinal(),
                        payload,
                        Some(predicate),
                    ));
                }
            }
        }
        if let T::CheckedSwitch { outcome, panic, .. } = block.terminator() {
            panic_path(
                f,
                panic,
                calls.get(&outcome.get()).map(Vec::as_slice).unwrap_or(&[]),
                fuel,
            )?;
        }
    }
    Ok(Facts {
        value_types: kinds,
        checks: required,
    })
}
