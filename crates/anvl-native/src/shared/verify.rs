use super::*;
use anvl_runtime::{BinaryOperator as B, UnaryOperator as U};
use anvl_ssa::VerifiedProgram;
use rustc_hash::FxHashSet as HashSet;
use std::num::NonZeroUsize;

mod indexed;
#[cfg(test)]
mod indexed_tests;

#[derive(Default)]
pub(super) struct Scratch {
    owned: Vec<bool>,
    heads: Vec<u32>,
    next: Vec<u32>,
    consumed: Vec<bool>,
    definitions: Vec<Option<(std::num::NonZeroU32, u32)>>,
    places: Vec<Option<(bool, u32)>>,
    raw_float: Vec<bool>,
    canonicalized: Vec<bool>,
    guarded: Vec<Option<std::num::NonZeroU32>>,
    panic_is_guard: Vec<bool>,
    source: source::Scratch,
    dominance: DominanceScratch,
}

pub(super) fn requirements(
    primitive: &Primitive,
    args: &[Reg],
    kind: ScalarType,
) -> Result<[Option<(Predicate, PanicPayload)>; 2], Error> {
    let a = *args.first().ok_or(Error::Invalid("primitive arity"))?;
    let mut result = [None, None];
    result[0] = match primitive {
        Primitive::Binary(op) if kind.integer() => {
            let b = *args.get(1).ok_or(Error::Invalid("binary arity"))?;
            match op {
                B::Add | B::Subtract | B::Multiply => Some((
                    Predicate::BinaryFits {
                        operation: *op,
                        left: a,
                        right: b,
                    },
                    PanicPayload::Overflow,
                )),
                B::Divide | B::Remainder => {
                    if kind.signed() {
                        result[1] = Some((
                            Predicate::DivisionFits { left: a, right: b },
                            PanicPayload::Overflow,
                        ));
                    }
                    Some((Predicate::Nonzero(b), PanicPayload::DivideByZero))
                }
                B::ShiftLeft | B::ShiftRight => Some((
                    Predicate::ShiftFits { value: a, count: b },
                    PanicPayload::InvalidShift,
                )),
                _ => None,
            }
        }
        Primitive::Unary(U::Negate) if kind.signed() => {
            Some((Predicate::NegationFits(a), PanicPayload::Overflow))
        }
        Primitive::Convert { target, policy, .. }
            if target.integer()
                && !matches!(
                    policy,
                    ConversionPolicy::Wrapping
                        | ConversionPolicy::Saturating
                        | ConversionPolicy::Checked
                ) =>
        {
            Some((
                Predicate::ConversionFits {
                    source: a,
                    target: *target,
                    policy: *policy,
                },
                PanicPayload::Overflow,
            ))
        }
        _ => None,
    };
    Ok(result)
}

/// Bind the independently verified result to the same verified SSA source.
pub fn verify(
    source: &VerifiedProgram,
    program: LoweredProgram,
    limits: Limits,
    workers: NonZeroUsize,
) -> Result<VerifiedLoweredProgram, Error> {
    if program.stream {
        return Err(Error::Unsupported("private stream route"));
    }
    verify_inner(source, program, limits, workers, None)
}

pub(super) fn verify_stream(
    source: &VerifiedProgram,
    program: LoweredProgram,
    limits: Limits,
    workers: NonZeroUsize,
) -> Result<VerifiedLoweredProgram, Error> {
    let charges = source
        .stream_charges()
        .ok_or(Error::Invalid("stream charges"))?;
    verify_inner(source, program, limits, workers, Some(charges))
}

fn verify_inner(
    source: &VerifiedProgram,
    program: LoweredProgram,
    limits: Limits,
    workers: NonZeroUsize,
    charges: Option<&anvl_ssa::csv_meter::ProgramCharges>,
) -> Result<VerifiedLoweredProgram, Error> {
    if program.functions.len() > limits.functions {
        return Err(Error::Limit("functions"));
    }
    let representations = if program.layouts.is_empty() {
        Representations::empty()
    } else {
        Representations::collect(source, limits)?
    };
    if representations.layouts != program.layouts {
        return Err(Error::Invalid("layout binding"));
    }
    if source.target_pointer_width() != program.target.pointer_width()
        || program
            .functions
            .get(program.entry as usize)
            .is_none_or(|f| &f.subject != source.entry())
    {
        return Err(Error::Invalid("entry binding"));
    }
    let targets = program
        .functions
        .iter()
        .map(|f| CallTarget {
            effects: f.effects,
            subject: f.subject.clone(),
            signature: f.signature.clone(),
        })
        .collect::<Vec<_>>();
    let mut fuel = Fuel(limits.work);
    fuel.charge(representations.work)?;
    anvl_type::parallel::for_each_ordered_with_state(
        &program.functions,
        workers,
        Scratch::default,
        |_, f, scratch| {
            let s = source
                .functions()
                .get(f.source_index as usize)
                .filter(|s| s.function().subject() == &f.subject)
                .ok_or(Error::Invalid("source binding"))?;
            if !lower::signature_matches(s, &representations, &f.signature)? {
                return Err(Error::Invalid("signature binding"));
            }
            verify_function(s, f, &targets, &representations, limits, scratch, charges)
        },
        |_, result| fuel.charge(result?),
    )?;
    keys::verify_all(
        source,
        program.target,
        &program.functions,
        &representations,
        &mut fuel,
    )?;
    if charges.is_some() {
        stream::verify_locations(source, &program, &mut fuel)?;
    }
    admit(program)
}

/// Pipeline the same independent passes per definition to retain source locality.
/// Global budgets and diagnostic selection still merge in definition order.
pub fn lower_and_verify(
    source: &VerifiedProgram,
    target: Target,
    limits: Limits,
    workers: NonZeroUsize,
) -> Result<VerifiedLoweredProgram, Error> {
    verify_ordered(source, target, limits, workers, false)
}

/// A source-rechecking development package must reconstruct the same slots
/// on fresh builds, resident builds and embedded admission.
pub fn lower_and_verify_dev(
    source: &VerifiedProgram,
    target: Target,
    limits: Limits,
    workers: NonZeroUsize,
) -> Result<VerifiedLoweredProgram, Error> {
    verify_ordered(source, target, limits, workers, true)
}

fn verify_ordered(
    source: &VerifiedProgram,
    target: Target,
    limits: Limits,
    workers: NonZeroUsize,
    visit_order: bool,
) -> Result<VerifiedLoweredProgram, Error> {
    let representations = Representations::collect(source, limits)?;
    let program = lower::lower_ordered(
        source,
        target,
        lower::Profile {
            limits,
            stream: false,
        },
        workers,
        (representations.work, visit_order),
        |source, f, targets, _, scratch| {
            if source.function().subject() != &f.subject
                || !lower::signature_matches(source, &representations, &f.signature)?
            {
                return Err(Error::Invalid("signature binding"));
            }
            verify_function(source, f, targets, &representations, limits, scratch, None)
        },
        |functions, fuel| keys::verify_all(source, target, functions, &representations, fuel),
    )?;
    if program.layouts != representations.layouts
        || program
            .functions
            .get(program.entry as usize)
            .is_none_or(|f| &f.subject != source.entry())
    {
        return Err(Error::Invalid("program binding"));
    }
    admit(program)
}

fn admit(program: LoweredProgram) -> Result<VerifiedLoweredProgram, Error> {
    if matches!(program.target, Target::Freestanding(_)) {
        llvm::check_profile(&program)?;
    }
    Ok(VerifiedLoweredProgram { program })
}

pub(super) fn edges(end: &End) -> impl DoubleEndedIterator<Item = &Edge> + Clone {
    let pair = match end {
        End::Jump(e) => [Some(e), None],
        End::Branch { yes, no, .. } | End::Guard { yes, no, .. } => [Some(yes), Some(no)],
        _ => [None, None],
    };
    pair.into_iter().flatten()
}

#[derive(Default)]
struct Adjacency {
    offsets: Vec<usize>,
    items: Vec<usize>,
}
impl Adjacency {
    fn get(&self, node: usize) -> &[usize] {
        &self.items[self.offsets[node]..self.offsets[node + 1]]
    }
}
fn adjacency(
    n: usize,
    edges: impl Iterator<Item = (usize, usize)> + Clone,
    fuel: &mut Fuel,
    table: &mut Adjacency,
    cursors: &mut Vec<usize>,
) -> Result<(), Error> {
    let Adjacency { offsets, items } = table;
    offsets.clear();
    offsets.resize(n + 1, 0);
    for (node, _) in edges.clone() {
        fuel.charge(1)?;
        *offsets
            .get_mut(node.checked_add(1).ok_or(Error::Invalid("edge target"))?)
            .ok_or(Error::Invalid("edge target"))? += 1;
    }
    for i in 1..=n {
        offsets[i] += offsets[i - 1];
    }
    cursors.clear();
    cursors.extend_from_slice(&offsets[..n]);
    items.clear();
    items.resize(offsets[n], 0);
    for (node, item) in edges {
        items[cursors[node]] = item;
        cursors[node] += 1;
    }
    Ok(())
}

#[derive(Default)]
struct DominanceScratch {
    predecessors: Adjacency,
    children: Adjacency,
    cursors: Vec<usize>,
    visited: Vec<bool>,
    post: Vec<usize>,
    stack: Vec<(usize, bool)>,
    rank: Vec<usize>,
    idom: Vec<Option<usize>>,
    enter: Vec<usize>,
    exit: Vec<usize>,
}
struct Dominance<'a> {
    enter: &'a [usize],
    exit: &'a [usize],
    predecessors: &'a Adjacency,
}
impl Dominance<'_> {
    fn dominates(&self, a: usize, b: usize) -> bool {
        self.enter[a] <= self.enter[b] && self.exit[b] <= self.exit[a]
    }
}

fn dominance<'a>(
    f: &Function,
    fuel: &mut Fuel,
    scratch: &'a mut DominanceScratch,
) -> Result<Dominance<'a>, Error> {
    let DominanceScratch {
        predecessors,
        children,
        cursors,
        visited,
        post,
        stack,
        rank,
        idom,
        enter,
        exit,
    } = scratch;
    let n = f.blocks.len();
    if n == 0 {
        return Err(Error::Invalid("empty function"));
    }
    adjacency(
        n,
        f.blocks
            .iter()
            .enumerate()
            .flat_map(|(i, b)| edges(&b.end).map(move |e| (e.target as usize, i))),
        fuel,
        predecessors,
        cursors,
    )?;
    if !predecessors.get(0).is_empty() {
        return Err(Error::Invalid("entry predecessor"));
    }
    visited.clear();
    visited.resize(n, false);
    post.clear();
    stack.clear();
    stack.push((0, false));
    while let Some((i, exit)) = stack.pop() {
        fuel.charge(1)?;
        if exit {
            post.push(i);
            continue;
        }
        if visited[i] {
            continue;
        }
        visited[i] = true;
        stack.push((i, true));
        for e in edges(&f.blocks[i].end).rev() {
            stack.push((e.target as usize, false));
        }
    }
    if post.len() != n {
        return Err(Error::Invalid("unreachable block"));
    }
    post.reverse();
    rank.clear();
    rank.resize(n, 0);
    for (i, b) in post.iter().enumerate() {
        rank[*b] = i;
    }
    idom.clear();
    idom.resize(n, None);
    idom[0] = Some(0);
    loop {
        let mut changed = false;
        for b in post.iter().copied().skip(1) {
            let mut known = predecessors
                .get(b)
                .iter()
                .copied()
                .filter(|p| idom[*p].is_some());
            let Some(mut parent) = known.next() else {
                continue;
            };
            for mut other in known {
                fuel.charge(1)?;
                while parent != other {
                    fuel.charge(1)?;
                    if rank[parent] > rank[other] {
                        parent = idom[parent].ok_or(Error::Invalid("dominator"))?;
                    } else {
                        other = idom[other].ok_or(Error::Invalid("dominator"))?;
                    }
                }
            }
            if idom[b] != Some(parent) {
                idom[b] = Some(parent);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    if idom.iter().any(Option::is_none) {
        return Err(Error::Invalid("dominator closure"));
    }
    adjacency(
        n,
        idom.iter()
            .enumerate()
            .skip(1)
            .map(|(b, parent)| (parent.unwrap(), b)),
        fuel,
        children,
        cursors,
    )?;
    enter.clear();
    enter.resize(n, 0);
    exit.clear();
    exit.resize(n, 0);
    let mut clock = 0;
    stack.clear();
    stack.push((0, false));
    while let Some((i, done)) = stack.pop() {
        fuel.charge(1)?;
        if done {
            exit[i] = clock;
            clock += 1;
        } else {
            enter[i] = clock;
            clock += 1;
            stack.push((i, true));
            for c in children.get(i).iter().rev() {
                stack.push((*c, false));
            }
        }
    }
    Ok(Dominance {
        enter,
        exit,
        predecessors,
    })
}

pub(super) fn result(op: &Op) -> Option<Reg> {
    match op {
        Op::Function { result, .. }
        | Op::Stream { result, .. }
        | Op::FunctionView { result, .. }
        | Op::Repeat { result, .. }
        | Op::Index { result, .. }
        | Op::IndexAddress { result, .. }
        | Op::ArraySet { result, .. }
        | Op::TextLiteral { result, .. }
        | Op::TextEqual { result, .. }
        | Op::TextLength { result, .. }
        | Op::TextScalar { result, .. }
        | Op::TextExtent { result, .. }
        | Op::SliceExtent { result, .. }
        | Op::Request { result, .. }
        | Op::Succeeded { result, .. }
        | Op::NewBox { result, .. }
        | Op::NewText { result, .. }
        | Op::NewSlice { result, .. }
        | Op::Unbox { result, .. }
        | Op::Contents { result, .. }
        | Op::FitsConversion { result, .. }
        | Op::CheckedCast { result, .. }
        | Op::Variant { result, .. }
        | Op::ReadTag { result, .. }
        | Op::Payload { result, .. }
        | Op::Impossible { result, .. }
        | Op::Compose { result, .. }
        | Op::Project { result, .. }
        | Op::Constant { result, .. }
        | Op::Copy { result, .. }
        | Op::Primitive { result, .. }
        | Op::CanonicalNaN { result, .. }
        | Op::Call { result, .. }
        | Op::LocalAddress { result, .. }
        | Op::ParameterAddress { result, .. }
        | Op::Load { result, .. } => Some(*result),
        _ => None,
    }
}

fn predicate_arguments(p: &Predicate) -> Ids {
    match p {
        Predicate::BinaryFits { left, right, .. } | Predicate::DivisionFits { left, right } => {
            Ids::two(*left, *right)
        }
        Predicate::ShiftFits { value, count } => Ids::two(*value, *count),
        Predicate::InBounds { index, .. } => Ids::one(*index),
        Predicate::Nonzero(r) | Predicate::NegationFits(r) | Predicate::True(r) => Ids::one(*r),
        Predicate::ConversionFits { source, .. } => Ids::one(*source),
    }
}

fn scalar(f: &Function, r: Reg) -> Result<ScalarType, Error> {
    f.types
        .get(r as usize)
        .copied()
        .flatten()
        .and_then(Repr::scalar_kind)
        .ok_or(Error::Invalid("scalar type"))
}
fn value_type(f: &Function, r: Reg) -> Result<Repr, Error> {
    f.types
        .get(r as usize)
        .copied()
        .flatten()
        .and_then(Ty::value)
        .ok_or(Error::Invalid("value type"))
}
fn address(f: &Function, r: Reg) -> Result<Repr, Error> {
    f.types
        .get(r as usize)
        .copied()
        .flatten()
        .and_then(Repr::pointee)
        .ok_or(Error::Invalid("address type"))
}

fn enum_schema(
    repr: Repr,
    representations: &Representations,
) -> Result<&representation::EnumLayout, Error> {
    repr.aggregate_id()
        .and_then(|id| representations.layouts.get(id as usize))
        .and_then(|l| l.enum_schema.as_ref())
        .ok_or(Error::Invalid("enum type"))
}
fn definition_instruction<'a>(
    f: &'a Function,
    definitions: &[Option<(std::num::NonZeroU32, u32)>],
    mut value: Reg,
    fuel: &mut Fuel,
) -> Result<(&'a Op, u32), Error> {
    for _ in 0..f.types.len() {
        fuel.charge(1)?;
        let (block, position) = definitions
            .get(value as usize)
            .copied()
            .flatten()
            .ok_or(Error::Invalid("guard definition"))?;
        if position == 0 {
            return Err(Error::Invalid("guard parameter"));
        }
        let index = f.blocks[(block.get() - 1) as usize].operations.start + position as usize - 1;
        let op = &f.operations[index];
        if let Op::Copy { source, .. } = op {
            value = *source;
        } else {
            return Ok((op, f.origins[index]));
        }
    }
    Err(Error::Invalid("cyclic guard value"))
}
fn definition_op<'a>(
    f: &'a Function,
    definitions: &[Option<(std::num::NonZeroU32, u32)>],
    value: Reg,
    fuel: &mut Fuel,
) -> Result<&'a Op, Error> {
    definition_instruction(f, definitions, value, fuel).map(|(op, _)| op)
}

fn tag_predicate(
    f: &Function,
    definitions: &[Option<(std::num::NonZeroU32, u32)>],
    condition: Reg,
    base: Reg,
    ordinal: u32,
    fuel: &mut Fuel,
) -> Result<bool, Error> {
    let Op::Primitive {
        primitive: Primitive::Binary(B::Equal),
        arguments,
        ..
    } = definition_op(f, definitions, condition, fuel)?
    else {
        return Ok(false);
    };
    if arguments.len() != 2 {
        return Ok(false);
    }
    for (tag, literal) in [(arguments[0], arguments[1]), (arguments[1], arguments[0])] {
        if matches!(definition_op(f,definitions,tag,fuel)?,Op::ReadTag {base:actual,..} if *actual==base)
            && matches!(definition_op(f,definitions,literal,fuel)?,Op::Constant {bits,..} if constant_bits(bits)==u128::from(ordinal))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn verify_function(
    verified: &anvl_ssa::VerifiedFunction,
    f: &Function,
    functions: &[CallTarget],
    representations: &Representations,
    limits: Limits,
    scratch: &mut Scratch,
    charges: Option<&anvl_ssa::csv_meter::ProgramCharges>,
) -> Result<usize, Error> {
    let Scratch {
        owned,
        heads,
        next,
        consumed,
        definitions,
        places,
        raw_float,
        canonicalized,
        guarded,
        panic_is_guard,
        source,
        dominance: dominance_scratch,
    } = scratch;
    if f.blocks.len() > limits.blocks {
        return Err(Error::Limit("blocks"));
    }
    if f.types.len() > limits.values {
        return Err(Error::Limit("values"));
    }
    let count = f.operations.len() + f.blocks.len();
    if count > limits.instructions {
        return Err(Error::Limit("instructions"));
    }
    let mut fuel = Fuel(limits.work);
    if f.effects != effect_mask(verified.function().declared_effects()) {
        return Err(Error::Invalid("function effects binding"));
    }
    fuel.charge(count)?;
    if f.operations.len() != f.origins.len() {
        return Err(Error::Invalid("operation provenance"));
    }
    owned.clear();
    owned.resize(f.operations.len(), false);
    for b in &f.blocks {
        let range = owned
            .get_mut(b.operations.clone())
            .ok_or(Error::Invalid("operation range"))?;
        for slot in range {
            if std::mem::replace(slot, true) {
                return Err(Error::Invalid("overlapping operation ranges"));
            }
        }
    }
    if owned.contains(&false) {
        return Err(Error::Invalid("unowned operation"));
    }

    for ty in f.types.iter().flatten() {
        let repr = ty
            .value()
            .or_else(|| ty.pointee())
            .ok_or(Error::Invalid("type encoding"))?;
        if let Some(k) = repr.scalar_kind() {
            if matches!(k, ScalarType::Signed(n) | ScalarType::Unsigned(n) if !matches!(n,8|16|32|64|128))
            {
                return Err(Error::Invalid("scalar width"));
            }
        } else if repr
            .aggregate_id()
            .is_none_or(|id| id as usize >= representations.layouts.len())
        {
            return Err(Error::Invalid("layout range"));
        }
    }
    let facts = source::facts(verified, representations, limits, &mut fuel, source)?;
    for (i, expected) in facts.value_types.iter().enumerate() {
        fuel.charge(1)?;
        if let Some(actual) = f.types.get(i).copied().flatten()
            && Some(actual) != expected.map(Repr::ty)
        {
            return Err(Error::Invalid("source value type binding"));
        }
    }
    let required = facts.checks;
    heads.clear();
    heads.resize(facts.origins.len(), u32::MAX);
    next.clear();
    next.resize(required.len(), u32::MAX);
    for (index, (origin, _, _)) in required.iter().enumerate().rev() {
        let head = heads
            .get_mut(*origin as usize)
            .ok_or(Error::Invalid("source check origin"))?;
        next[index] = *head;
        *head = index as u32;
    }
    consumed.clear();
    consumed.resize(required.len(), false);
    let call_targets = facts.call_targets;
    let source_origins = facts.origins;
    if source_origins != f.source_origins.as_slice() {
        return Err(Error::Invalid("source origin table"));
    }
    let dom = dominance(f, &mut fuel, dominance_scratch)?;
    definitions.clear();
    definitions.resize(f.types.len(), None);
    places.clear();
    places.resize(f.types.len(), None);
    raw_float.clear();
    raw_float.resize(f.types.len(), false);
    canonicalized.clear();
    canonicalized.resize(f.types.len(), false);
    guarded.clear();
    guarded.resize(f.checks.len(), None);
    panic_is_guard.clear();
    panic_is_guard.resize(f.sites.len(), false);
    for (bi, b) in f.blocks.iter().enumerate() {
        if f.origins[b.operations.clone()]
            .iter()
            .any(|o| *o as usize >= source_origins.len())
        {
            return Err(Error::Invalid("operation provenance"));
        }
        for (r, pos) in f.operands(b.parameters)?.iter().map(|r| (*r, 0)).chain(
            f.operations[b.operations.clone()]
                .iter()
                .enumerate()
                .filter_map(|(i, op)| result(op).map(|r| (r, i + 1))),
        ) {
            let d = definitions
                .get_mut(r as usize)
                .ok_or(Error::Invalid("definition range"))?;
            let block = std::num::NonZeroU32::new(
                u32::try_from(bi + 1).map_err(|_| Error::Limit("blocks"))?,
            )
            .ok_or(Error::Limit("blocks"))?;
            let position = u32::try_from(pos).map_err(|_| Error::Limit("instructions"))?;
            if d.replace((block, position)).is_some() || f.types[r as usize].is_none() {
                return Err(Error::Invalid("duplicate or untyped definition"));
            }
        }
        if let End::Guard { check, yes, no } = &b.end {
            let c = f
                .checks
                .get(*check as usize)
                .ok_or(Error::Invalid("check range"))?;
            if guarded[*check as usize]
                .replace(
                    std::num::NonZeroU32::new(
                        yes.target.checked_add(1).ok_or(Error::Limit("blocks"))?,
                    )
                    .ok_or(Error::Invalid("guard target"))?,
                )
                .is_some()
            {
                return Err(Error::Invalid("duplicate guard"));
            }
            if dom.predecessors.get(yes.target as usize) != [bi] {
                return Err(Error::Invalid("guard edge bypass"));
            }
            let failure = &f.blocks[no.target as usize];
            if !failure.operations.is_empty()
                || !matches!(failure.end,End::Panic{site,text:None} if site==c.site)
            {
                return Err(Error::Invalid("guard panic path"));
            }
            *panic_is_guard
                .get_mut(c.site as usize)
                .ok_or(Error::Invalid("panic site"))? = true;
        }
        for op in &f.operations[b.operations.clone()] {
            if let Op::Primitive { result, .. } = op
                && scalar(f, *result)?.float()
            {
                raw_float[*result as usize] = true;
            }
        }
        for op in &f.operations[b.operations.clone()] {
            match op {
                Op::LocalAddress { result, slot, .. } => {
                    places[*result as usize] = Some((false, *slot))
                }
                Op::ParameterAddress { result, ordinal } => {
                    places[*result as usize] = Some((true, *ordinal))
                }
                _ => {}
            }
        }
    }
    if guarded.iter().any(Option::is_none) {
        return Err(Error::Invalid("missing guard"));
    }
    let mut established = Vec::new();
    if f.operations.iter().any(|op| {
        matches!(
            op,
            Op::Payload { .. }
                | Op::CheckedCast { .. }
                | Op::NewBox { .. }
                | Op::NewText { .. }
                | Op::NewSlice { .. }
        )
    }) {
        established.resize(f.types.len(), None);
        let mut requested = vec![false; f.types.len()];
        for op in &f.operations {
            if let Op::Payload { guard, .. }
            | Op::CheckedCast { guard, .. }
            | Op::NewBox { guard, .. }
            | Op::NewText { guard, .. }
            | Op::NewSlice { guard, .. } = op
            {
                *requested
                    .get_mut(*guard as usize)
                    .ok_or(Error::Invalid("guard range"))? = true;
            }
        }
        for (bi, b) in f.blocks.iter().enumerate() {
            if let End::Branch { condition, yes, no } = &b.end
                && requested.get(*condition as usize) == Some(&true)
            {
                if dom.predecessors.get(yes.target as usize) != [bi] {
                    return Err(Error::Invalid("value guard bypass"));
                }
                if established[*condition as usize]
                    .replace((yes.target as usize, no.target as usize))
                    .is_some()
                {
                    return Err(Error::Invalid("duplicate value guard"));
                }
            }
        }
    }
    let check_use = |r: Reg, bi: usize, pos: usize, allow_raw: bool| -> Result<(), Error> {
        let (block, definition) = definitions
            .get(r as usize)
            .copied()
            .flatten()
            .ok_or(Error::Invalid("undefined value"))?;
        let block = (block.get() - 1) as usize;
        let definition = definition as usize;
        if (block == bi && definition >= pos) || (block != bi && !dom.dominates(block, bi)) {
            return Err(Error::Invalid("definition does not dominate use"));
        }
        if raw_float[r as usize] && !allow_raw {
            return Err(Error::Invalid("uncanonicalized arithmetic NaN"));
        }
        Ok(())
    };
    if f.blocks[0].parameters.len() != f.signature.parameters.len() {
        return Err(Error::Invalid("entry parameter count"));
    }
    for (reg, (kind, _, _)) in f
        .operands(f.blocks[0].parameters)?
        .iter()
        .zip(&f.signature.parameters)
    {
        if value_type(f, *reg)? != *kind {
            return Err(Error::Invalid("entry parameter type"));
        }
    }
    let mut consume = |site: &Site, predicate: Option<&Predicate>| -> Result<(), Error> {
        let payload = site
            .payload
            .as_ref()
            .ok_or(Error::Invalid("panic payload"))?;
        let mut index = *heads
            .get(site.origin as usize)
            .ok_or(Error::Invalid("source check coverage"))?;
        loop {
            if index == u32::MAX {
                return Err(Error::Invalid("source check coverage"));
            }
            let i = index as usize;
            if !consumed[i] && required[i].1 == *payload && required[i].2.as_ref() == predicate {
                break;
            }
            index = next[i];
        }
        let index = index as usize;
        consumed[index] = true;
        Ok(())
    };
    let mut heap_consumed = HashSet::default();
    let mut drops_consumed = vec![false; facts.drops.len()];
    let drop_indices = facts
        .drops
        .iter()
        .enumerate()
        .map(|(i, (origin, _, _))| (*origin, i))
        .collect::<rustc_hash::FxHashMap<_, _>>();
    let layout = |r| {
        value_type(f, r)?
            .aggregate_id()
            .and_then(|id| representations.layouts.get(id as usize))
            .ok_or(Error::Invalid("heap value type"))
    };
    let text_source = |op, r| {
        use anvl_runtime::AllocationOperation as A;
        match op {
            A::TextFromChar => Ok(scalar(f, r)? == ScalarType::Char),
            A::TextClone | A::TryTextClone | A::TextConcat | A::TryTextConcat | A::TextSlice => {
                Ok(layout(r)?.is_text)
            }
            A::Box | A::TryBox => Ok(false),
        }
    };
    for (bi, b) in f.blocks.iter().enumerate() {
        for (oi, op) in f.operations[b.operations.clone()].iter().enumerate() {
            let pos = oi + 1;
            let read = |r| check_use(r, bi, pos, false);
            let origin = f.origins[b.operations.start + oi];
            let heap = facts.heap.get(&origin);
            match op {
                Op::Point { block, pos } => {
                    let charges = charges.ok_or(Error::Unsupported("private stream route"))?;
                    if verified
                        .function()
                        .blocks_ref()
                        .get(*block as usize)
                        .is_none_or(|b| *pos as usize > b.instructions().len())
                    {
                        return Err(Error::Invalid("stream point"));
                    }
                    let events = charges.ordered(&f.subject, *block, *pos);
                    fuel.charge(events.len())?;
                    for event in events {
                        if let anvl_ssa::csv_meter::Event::Shape { value, .. } = event {
                            read(value.get())?;
                            value_type(f, value.get())?;
                        }
                    }
                }
                Op::Stream { args, .. } => {
                    if charges.is_none() {
                        return Err(Error::Unsupported("private stream route"));
                    }
                    for &r in f.operands(*args)? {
                        read(r)?;
                    }
                }
                Op::Function { result, function } => {
                    let target = functions
                        .get(*function as usize)
                        .ok_or(Error::Invalid("function value target"))?;
                    let repr = value_type(f, *result)?;
                    if callable_signature(repr, &representations.layouts)?
                        != target.signature.as_ref()
                        || target.effects & !callable_effects(repr, &representations.layouts)? != 0
                        || !matches!(heap,Some(source::HeapFact::Function(r,definition)) if r==result && definition==&target.subject)
                        || !heap_consumed.insert((origin, 0))
                    {
                        return Err(Error::Invalid("function value binding"));
                    }
                }
                Op::FunctionView { result, source } => {
                    read(*source)?;
                    let actual = value_type(f, *source)?;
                    let view = value_type(f, *result)?;
                    if callable_signature(actual, &representations.layouts)?
                        != callable_signature(view, &representations.layouts)?
                        || callable_effects(actual, &representations.layouts)?
                            & !callable_effects(view, &representations.layouts)?
                            != 0
                        || !matches!(heap,Some(source::HeapFact::FunctionView(r,s)) if r==result && s==source)
                        || !heap_consumed.insert((origin, 0))
                    {
                        return Err(Error::Invalid("function view binding"));
                    }
                }
                Op::Repeat { result, seed } => {
                    read(*seed)?;
                    let a = layout(*result)?
                        .array
                        .ok_or(Error::Invalid("repeat type"))?;
                    if a.element != value_type(f, *seed)?
                        || a.element.needs_drop(&representations.layouts)
                    {
                        return Err(Error::Invalid("repeat element type"));
                    }
                }
                Op::Index {
                    result,
                    base,
                    index,
                    guard,
                }
                | Op::IndexAddress {
                    result,
                    base,
                    index,
                    guard,
                }
                | Op::ArraySet {
                    result,
                    base,
                    index,
                    guard,
                    ..
                } => {
                    read(*base)?;
                    read(*index)?;
                    let array = if matches!(op, Op::IndexAddress { .. }) {
                        address(f, *base)?
                            .aggregate_id()
                            .and_then(|id| representations.layouts.get(id as usize))
                            .ok_or(Error::Invalid("indexed array address"))?
                    } else {
                        layout(*base)?
                    };
                    let a = array.array.ok_or(Error::Invalid("array type"))?;
                    let check = f
                        .checks
                        .get(*guard as usize)
                        .ok_or(Error::Invalid("bounds guard"))?;
                    let success = guarded
                        .get(*guard as usize)
                        .copied()
                        .flatten()
                        .ok_or(Error::Invalid("missing bounds guard"))?
                        .get()
                        - 1;
                    if scalar(f, *index)? != ScalarType::Usize
                        || check.predicate
                            != (Predicate::InBounds {
                                index: *index,
                                length: a.count as u64,
                            })
                        || !dom.dominates(success as usize, bi)
                    {
                        return Err(Error::Invalid("bounds guard premises"));
                    }
                    if let Op::ArraySet { value, .. } = op {
                        read(*value)?;
                        if value_type(f, *result)? != value_type(f, *base)?
                            || value_type(f, *value)? != a.element
                        {
                            return Err(Error::Invalid("array update types"));
                        }
                    } else if matches!(op, Op::IndexAddress { .. }) {
                        if !facts.indexed_accesses.contains_key(&origin)
                            || address(f, *result)? != a.element
                            || a.stride == 0
                            || a.stride < a.element.size(&representations.layouts)
                            || a.stride.checked_mul(a.count) != Some(array.size)
                        {
                            return Err(Error::Invalid("indexed address type or origin"));
                        }
                    } else if value_type(f, *result)? != a.element {
                        return Err(Error::Invalid("array index type"));
                    }
                }
                Op::TextLiteral { result, literal } => {
                    if !layout(*result)?.is_text {
                        return Err(Error::Invalid("literal type"));
                    }
                    let text = f
                        .literals
                        .get(*literal as usize)
                        .ok_or(Error::Invalid("literal index"))?;
                    let index = match heap {
                        Some(source::HeapFact::Literal(expected, t))
                            if expected == result && text == t =>
                        {
                            0
                        }
                        Some(source::HeapFact::PatternTexts(texts)) => texts
                            .iter()
                            .enumerate()
                            .position(|(i, t)| text == t && !heap_consumed.contains(&(origin, i)))
                            .ok_or(Error::Invalid("pattern literal binding"))?,
                        _ => return Err(Error::Invalid("literal binding")),
                    };
                    if !heap_consumed.insert((origin, index)) {
                        return Err(Error::Invalid("duplicate literal"));
                    }
                }
                Op::TextEqual {
                    result,
                    left,
                    right,
                } => {
                    read(*left)?;
                    read(*right)?;
                    if scalar(f, *result)? != ScalarType::Bool
                        || !layout(*left)?.is_text
                        || value_type(f, *left)? != value_type(f, *right)?
                    {
                        return Err(Error::Invalid("text equality types"));
                    }
                }
                Op::TextLength {
                    result,
                    source,
                    scalars,
                } => {
                    read(*source)?;
                    let query = if *scalars {
                        anvl_runtime::TextQuery::ScalarCount
                    } else {
                        anvl_runtime::TextQuery::ByteLen
                    };
                    if !layout(*source)?.is_text
                        || scalar(f, *result)? != ScalarType::Usize
                        || !matches!(heap,Some(source::HeapFact::Query(r,q,args)) if r==result && *q==query && args.as_ref()==[*source])
                        || !heap_consumed.insert((origin, 0))
                    {
                        return Err(Error::Invalid("text query binding"));
                    }
                }
                Op::TextScalar {
                    result,
                    source,
                    index,
                } => {
                    read(*source)?;
                    read(*index)?;
                    if !layout(*source)?.is_text
                        || scalar(f, *result)? != ScalarType::Unsigned(32)
                        || scalar(f, *index)? != ScalarType::Usize
                        || !matches!(heap,Some(source::HeapFact::Query(_,anvl_runtime::TextQuery::ScalarAt {..},args)) if args.as_ref()==[*source,*index])
                        || !heap_consumed.insert((origin, 0))
                    {
                        return Err(Error::Invalid("text scalar binding"));
                    }
                }
                Op::TextExtent {
                    result,
                    left,
                    right,
                } => {
                    read(*left)?;
                    if let Some(right) = right {
                        read(*right)?;
                        if !layout(*right)?.is_text {
                            return Err(Error::Invalid("extent type"));
                        }
                    }
                    let Some(source::HeapFact::Allocate(operation, args, _)) = heap else {
                        return Err(Error::Invalid("extent binding"));
                    };
                    if !text_source(*operation, *left)?
                        || scalar(f, *result)? != ScalarType::Unsigned(128)
                    {
                        return Err(Error::Invalid("extent types"));
                    }
                    let concat = matches!(
                        operation,
                        anvl_runtime::AllocationOperation::TextConcat
                            | anvl_runtime::AllocationOperation::TryTextConcat
                    );
                    if args[0] != *left || *right != concat.then(|| args[1]) {
                        return Err(Error::Invalid("extent source"));
                    }
                }
                Op::SliceExtent {
                    result,
                    source,
                    start,
                    end,
                } => {
                    read(*source)?;
                    read(*start)?;
                    read(*end)?;
                    if !layout(*source)?.is_text
                        || scalar(f, *start)? != ScalarType::Usize
                        || scalar(f, *end)? != ScalarType::Usize
                        || scalar(f, *result)? != ScalarType::Unsigned(128)
                        || !matches!(heap,Some(source::HeapFact::Allocate(anvl_runtime::AllocationOperation::TextSlice,args,_)) if args.as_ref()==[*source,*start,*end])
                    {
                        return Err(Error::Invalid("slice extent binding"));
                    }
                }
                Op::Request {
                    result,
                    operation,
                    extent,
                } => {
                    read(*extent)?;
                    if scalar(f, *result)? != ScalarType::Unsigned(128)
                        || scalar(f, *extent)? != ScalarType::Usize
                        || !matches!(heap,Some(source::HeapFact::Allocate(expected,_,_)) if expected==operation)
                        || !heap_consumed.insert((origin, 0))
                    {
                        return Err(Error::Invalid("allocation request binding"));
                    }
                    let extent = definition_op(f, definitions, *extent, &mut fuel)?;
                    if matches!(
                        operation,
                        anvl_runtime::AllocationOperation::Box
                            | anvl_runtime::AllocationOperation::TryBox
                    ) {
                        if !matches!(extent,Op::Constant {bits,..} if constant_bits(bits)==1) {
                            return Err(Error::Invalid("Box extent"));
                        }
                    } else {
                        let Op::CheckedCast {
                            source,
                            target: ScalarType::Usize,
                            ..
                        } = extent
                        else {
                            return Err(Error::Invalid("request before capacity check"));
                        };
                        if !matches!(
                            definition_op(f, definitions, *source, &mut fuel)?,
                            Op::TextExtent { .. } | Op::SliceExtent { .. }
                        ) {
                            return Err(Error::Invalid("allocation extent producer"));
                        }
                    }
                }
                Op::Succeeded { result, receipt } => {
                    read(*receipt)?;
                    if scalar(f, *result)? != ScalarType::Bool
                        || !matches!(
                            definition_op(f, definitions, *receipt, &mut fuel)?,
                            Op::Request { .. }
                        )
                    {
                        return Err(Error::Invalid("allocation receipt"));
                    }
                }
                Op::NewBox {
                    result,
                    initial,
                    receipt,
                    guard,
                }
                | Op::NewText {
                    result,
                    left: initial,
                    receipt,
                    guard,
                    ..
                }
                | Op::NewSlice {
                    result,
                    source: initial,
                    receipt,
                    guard,
                    ..
                } => {
                    read(*initial)?;
                    read(*receipt)?;
                    read(*guard)?;
                    let (success, _) = established
                        .get(*guard as usize)
                        .copied()
                        .flatten()
                        .ok_or(Error::Invalid("unguarded allocation"))?;
                    if !dom.dominates(success, bi)
                        || !matches!(definition_op(f,definitions,*guard,&mut fuel)?,Op::Succeeded {receipt:actual,..} if actual==receipt)
                    {
                        return Err(Error::Invalid("allocation guard premises"));
                    }
                    let Op::Request {
                        operation,
                        extent: requested,
                        ..
                    } = definition_op(f, definitions, *receipt, &mut fuel)?
                    else {
                        return Err(Error::Invalid("allocation receipt producer"));
                    };
                    let Some(source::HeapFact::Allocate(expected, args, source_type)) = heap else {
                        return Err(Error::Invalid("allocation construction binding"));
                    };
                    if operation != expected
                        || *initial != args[0]
                        || !heap_consumed.insert((origin, 1))
                    {
                        return Err(Error::Invalid("allocation construction source"));
                    }
                    let slice = *operation == anvl_runtime::AllocationOperation::TextSlice;
                    let expected_type = if operation.is_fallible() || slice {
                        let case = if slice { "Some" } else { "Ok" };
                        enum_schema(*source_type, representations)?
                            .variants
                            .iter()
                            .find(|v| v.name.as_ref() == case)
                            .and_then(|v| v.payload)
                            .ok_or(Error::Invalid("allocation success type"))?
                    } else {
                        *source_type
                    };
                    if value_type(f, *result)? != expected_type {
                        return Err(Error::Invalid("allocation result type"));
                    }
                    if let Op::NewBox { .. } = op {
                        if !matches!(
                            operation,
                            anvl_runtime::AllocationOperation::Box
                                | anvl_runtime::AllocationOperation::TryBox
                        ) || layout(*result)?.box_element != Some(value_type(f, *initial)?)
                        {
                            return Err(Error::Invalid("Box construction type"));
                        }
                    } else if let Op::NewSlice { start, extent, .. } = op {
                        read(*start)?;
                        read(*extent)?;
                        if !slice || *start != args[1] || extent != requested {
                            return Err(Error::Invalid("slice construction source"));
                        }
                    } else if let Op::NewText { right, .. } = op {
                        let concat = matches!(
                            operation,
                            anvl_runtime::AllocationOperation::TextConcat
                                | anvl_runtime::AllocationOperation::TryTextConcat
                        );
                        if let Some(right) = right {
                            read(*right)?;
                        }
                        if slice
                            || !layout(*result)?.is_text
                            || *right != concat.then(|| args[1])
                            || !text_source(*operation, *initial)?
                        {
                            return Err(Error::Invalid("text construction type"));
                        }
                    }
                }
                Op::Contents { result, boxed } => {
                    read(*boxed)?;
                    if layout(*boxed)?.box_element != Some(value_type(f, *result)?)
                        || !matches!(heap,Some(source::HeapFact::Contents(r,b)) if r==result && b==boxed)
                        || !heap_consumed.insert((origin, 0))
                    {
                        return Err(Error::Invalid("box contents binding"));
                    }
                }
                Op::Unbox { result, boxed } => {
                    read(*boxed)?;
                    if layout(*boxed)?.box_element != Some(value_type(f, *result)?)
                        || !matches!(heap,Some(source::HeapFact::Unbox(r,b)) if r==result && b==boxed)
                        || !heap_consumed.insert((origin, 0))
                    {
                        return Err(Error::Invalid("unbox binding"));
                    }
                }
                Op::Drop { value, keep } => {
                    read(*value)?;
                    let mask = f
                        .drop_masks
                        .get(*keep as usize)
                        .ok_or(Error::Invalid("drop mask"))?;
                    let index = *drop_indices
                        .get(&origin)
                        .ok_or(Error::Invalid("drop source coverage"))?;
                    let (_, expected, expected_mask) = &facts.drops[index];
                    if drops_consumed[index] || expected != value || expected_mask != mask {
                        return Err(Error::Invalid("drop source coverage"));
                    }
                    drops_consumed[index] = true;
                }
                Op::FitsConversion {
                    result,
                    source,
                    target,
                } => {
                    read(*source)?;
                    if scalar(f, *result)? != ScalarType::Bool
                        || !scalar::checked_valid(scalar(f, *source)?, *target)
                    {
                        return Err(Error::Invalid("checked conversion types"));
                    }
                }
                Op::CheckedCast {
                    result,
                    source,
                    target,
                    guard,
                } => {
                    read(*source)?;
                    read(*guard)?;
                    if scalar(f, *result)? != *target
                        || !scalar::checked_valid(scalar(f, *source)?, *target)
                    {
                        return Err(Error::Invalid("checked cast types"));
                    }
                    let (success, _) = established
                        .get(*guard as usize)
                        .copied()
                        .flatten()
                        .ok_or(Error::Invalid("unguarded cast"))?;
                    if !dom.dominates(success, bi)
                        || !matches!(definition_op(f,definitions,*guard,&mut fuel)?,Op::FitsConversion {source:actual,target:t,..} if actual==source && t==target)
                    {
                        return Err(Error::Invalid("checked cast guard premises"));
                    }
                }
                Op::Impossible { .. } => {
                    let origin = f.origins[b.operations.start + oi] as usize;
                    if facts.match_failures.get(origin) != Some(&true) {
                        return Err(Error::Invalid("match failure binding"));
                    }
                }
                Op::Variant {
                    result,
                    ordinal,
                    payload,
                } => {
                    let schema = enum_schema(value_type(f, *result)?, representations)?;
                    let variant = schema
                        .variants
                        .get(*ordinal as usize)
                        .ok_or(Error::Invalid("variant ordinal"))?;
                    match (variant.payload, payload) {
                        (None, None) => {}
                        (Some(expected), Some(value)) => {
                            read(*value)?;
                            if value_type(f, *value)? != expected {
                                return Err(Error::Invalid("variant payload type"));
                            }
                        }
                        _ => return Err(Error::Invalid("variant payload arity")),
                    }
                }
                Op::ReadTag { result, base } => {
                    read(*base)?;
                    enum_schema(value_type(f, *base)?, representations)?;
                    if scalar(f, *result)? != ScalarType::Unsigned(32) {
                        return Err(Error::Invalid("tag type"));
                    }
                }
                Op::Payload {
                    result,
                    base,
                    ordinal,
                    guard,
                } => {
                    read(*base)?;
                    read(*guard)?;
                    let schema = enum_schema(value_type(f, *base)?, representations)?;
                    let expected = schema
                        .variants
                        .get(*ordinal as usize)
                        .and_then(|v| v.payload)
                        .ok_or(Error::Invalid("payload ordinal"))?;
                    if value_type(f, *result)? != expected {
                        return Err(Error::Invalid("payload type"));
                    }
                    let (success, failure) = established
                        .get(*guard as usize)
                        .copied()
                        .flatten()
                        .ok_or(Error::Invalid("unguarded payload"))?;
                    if !f.blocks[failure].operations.is_empty()
                        || !matches!(f.blocks[failure].end, End::Unreachable)
                        || !dom.dominates(success, bi)
                        || !tag_predicate(f, definitions, *guard, *base, *ordinal, &mut fuel)?
                    {
                        return Err(Error::Invalid("payload guard premises"));
                    }
                }
                Op::Compose { result, fields } => {
                    let Some(id) = value_type(f, *result)?.aggregate_id() else {
                        return Err(Error::Invalid("bundle result"));
                    };
                    let layout = &representations.layouts[id as usize];
                    if layout.enum_schema.is_some()
                        || layout.is_text
                        || layout.box_element.is_some()
                    {
                        return Err(Error::Invalid("enum bundle"));
                    }
                    if fields.len() != layout.component_count() {
                        return Err(Error::Invalid("bundle arity"));
                    }
                    for (r, field) in f.operands(*fields)?.iter().zip(layout.components()) {
                        read(*r)?;
                        if value_type(f, *r)? != field.repr {
                            return Err(Error::Invalid("bundle component type"));
                        }
                    }
                }
                Op::Project {
                    result,
                    base,
                    field,
                } => {
                    read(*base)?;
                    let Some(id) = value_type(f, *base)?.aggregate_id() else {
                        return Err(Error::Invalid("projection base"));
                    };
                    if representations.layouts[id as usize]
                        .component(*field as usize)
                        .map(|f| f.repr)
                        != Some(value_type(f, *result)?)
                    {
                        return Err(Error::Invalid("projection type"));
                    }
                }
                Op::Constant { result, bits } => {
                    if !scalar(f, *result)?.valid(constant_bits(bits)) {
                        return Err(Error::Invalid("constant bits"));
                    }
                }
                Op::Copy { result, source } => {
                    read(*source)?;
                    if value_type(f, *result)? != value_type(f, *source)? {
                        return Err(Error::Invalid("copy type"));
                    }
                }
                Op::CanonicalNaN { result, source } => {
                    check_use(*source, bi, pos, true)?;
                    if !raw_float[*source as usize] || scalar(f, *source)? != scalar(f, *result)? {
                        return Err(Error::Invalid("NaN primitive"));
                    }
                    canonicalized[*source as usize] = true;
                }
                Op::Primitive {
                    result,
                    primitive,
                    arguments,
                    guards,
                } => {
                    for a in arguments {
                        read(*a)?;
                    }
                    let first = scalar(
                        f,
                        *arguments
                            .first()
                            .ok_or(Error::Invalid("primitive operands"))?,
                    )?;
                    let out = scalar(f, *result)?;
                    match primitive {
                        Primitive::Binary(op) => {
                            if arguments.len() != 2 {
                                return Err(Error::Invalid("binary arity"));
                            }
                            let second = scalar(f, arguments[1])?;
                            if matches!(op, B::ShiftLeft | B::ShiftRight) {
                                if !first.integer() || !second.integer() {
                                    return Err(Error::Invalid("shift types"));
                                }
                            } else if first != second {
                                return Err(Error::Invalid("binary types"));
                            }
                            let expected = if scalar::comparison(*op) {
                                ScalarType::Bool
                            } else {
                                first
                            };
                            if out != expected
                                || (!first.integer() && !first.float() && !scalar::comparison(*op))
                            {
                                return Err(Error::Invalid("binary result"));
                            }
                            if matches!(first, ScalarType::Unit | ScalarType::Bool)
                                && !matches!(op, B::Equal | B::NotEqual)
                            {
                                return Err(Error::Invalid("scalar comparison"));
                            }
                            if matches!(op, B::BitAnd | B::BitOr | B::BitXor) && !first.integer() {
                                return Err(Error::Invalid("bitwise type"));
                            }
                        }
                        Primitive::Unary(op) => {
                            if arguments.len() != 1
                                || out != first
                                || match op {
                                    U::LogicalNot => first != ScalarType::Bool,
                                    U::BitwiseNot => !first.integer(),
                                    U::Negate => !first.signed() && !first.float(),
                                }
                            {
                                return Err(Error::Invalid("unary types"));
                            }
                        }
                        Primitive::Next => {
                            if arguments.len() != 1 || out != first || !first.integer() {
                                return Err(Error::Invalid("next number"));
                            }
                        }
                        Primitive::Convert {
                            source,
                            target,
                            policy,
                        } => {
                            if arguments.len() != 1
                                || first != *source
                                || out != *target
                                || !scalar::conversion_valid(*source, *target, *policy)
                            {
                                return Err(Error::Invalid("conversion types"));
                            }
                        }
                    }
                    let expected = requirements(primitive, arguments, first)?;
                    if guards.len() != expected.iter().flatten().count() {
                        return Err(Error::Invalid("missing primitive guard"));
                    }
                    for (id, (predicate, payload)) in
                        guards.iter().zip(expected.into_iter().flatten())
                    {
                        let c = f
                            .checks
                            .get(*id as usize)
                            .ok_or(Error::Invalid("guard index"))?;
                        let success =
                            guarded[*id as usize].ok_or(Error::Invalid("guard binding"))?;
                        let site = f
                            .sites
                            .get(c.site as usize)
                            .ok_or(Error::Invalid("guard site"))?;
                        if c.predicate != predicate
                            || site.payload.as_ref() != Some(&payload)
                            || !dom.dominates((success.get() - 1) as usize, bi)
                        {
                            return Err(Error::Invalid("primitive guard premises"));
                        }
                    }
                }
                Op::Call {
                    result,
                    function,
                    arguments,
                    site,
                    return_slot,
                } => {
                    let arguments = f.call_arguments(*arguments)?;
                    let site = f
                        .sites
                        .get(*site as usize)
                        .filter(|s| s.payload.is_none())
                        .ok_or(Error::Invalid("call site"))?;
                    let signature = match function {
                        Callee::Direct(id) => {
                            let callee = functions
                                .get(*id as usize)
                                .ok_or(Error::Invalid("call target"))?;
                            if call_targets
                                .get(site.origin as usize)
                                .and_then(Option::as_ref)
                                != Some(&callee.subject)
                            {
                                return Err(Error::Invalid("call source binding"));
                            }
                            callee.signature.as_ref()
                        }
                        Callee::Indirect(value) => {
                            read(*value)?;
                            if !matches!(heap,Some(source::HeapFact::IndirectCall(r,callee)) if r==result && callee==value)
                                || !heap_consumed.insert((origin, 0))
                            {
                                return Err(Error::Invalid("indirect call binding"));
                            }
                            callable_signature(value_type(f, *value)?, &representations.layouts)?
                        }
                    };
                    if arguments.len() != signature.parameters.len()
                        || value_type(f, *result)? != signature.result
                    {
                        return Err(Error::Invalid("call signature"));
                    }
                    let expected_address =
                        signature.result.wire(&representations.layouts) == WireClass::Address;
                    if expected_address != return_slot.is_some()
                        || return_slot.is_some_and(|slot| {
                            f.locals.get((slot.get() - 1) as usize) != Some(&signature.result)
                        })
                    {
                        return Err(Error::Invalid("return storage"));
                    }
                    let mut borrowed = HashSet::default();
                    for (ordinal, (a, (kind, mode, _))) in
                        arguments.iter().zip(&signature.parameters).enumerate()
                    {
                        read(a.value)?;
                        if *mode == ParameterMode::Inout {
                            if address(f, a.value)? != *kind || a.extension != Extension::None {
                                return Err(Error::Invalid("inout call"));
                            }
                            // Indexed places are checked together against the whole
                            // parameters and each other in indexed::verify.
                            let place = places[a.value as usize];
                            if place.is_some_and(|p| !borrowed.insert(p)) {
                                return Err(Error::Invalid("overlapping inout arguments"));
                            }
                            let expected = facts
                                .call_access
                                .get(&site.origin)
                                .and_then(|tokens| tokens.get(ordinal))
                                .copied()
                                .flatten()
                                .ok_or(Error::Invalid("call access binding"))?;
                            if place.is_none() != facts.indexed_accesses.contains_key(&expected)
                                || definition_instruction(f, definitions, a.value, &mut fuel)?.1
                                    != expected
                            {
                                return Err(Error::Invalid("call access source binding"));
                            }
                        } else if kind.wire(&representations.layouts) == WireClass::Address {
                            if address(f, a.value)? != *kind || a.extension != Extension::None {
                                return Err(Error::Invalid("indirect argument"));
                            }
                        } else if value_type(f, a.value)? != *kind
                            || a.extension != kind.extension()
                        {
                            return Err(Error::Invalid("call lane extension"));
                        }
                    }
                }
                Op::ParameterAddress { result, ordinal } => {
                    if let Some((_, expected)) = facts.exclusive_roots.get(&origin)
                        && *expected != Some(*ordinal)
                    {
                        return Err(Error::Invalid("parameter access binding"));
                    }
                    let ty = f
                        .signature
                        .parameters
                        .iter()
                        .filter(|(_, m, _)| *m == ParameterMode::Inout)
                        .nth(*ordinal as usize)
                        .ok_or(Error::Invalid("inout parameter"))?
                        .0;
                    if address(f, *result)? != ty {
                        return Err(Error::Invalid("parameter address type"));
                    }
                }
                Op::LocalAddress {
                    result,
                    slot,
                    initial,
                } => {
                    read(*initial)?;
                    if let Some((root, parameter)) = facts.exclusive_roots.get(&origin)
                        && (root != initial || parameter.is_some())
                    {
                        return Err(Error::Invalid("local access binding"));
                    }
                    let kind = *f
                        .locals
                        .get(*slot as usize)
                        .ok_or(Error::Invalid("local slot"))?;
                    if address(f, *result)? != kind || value_type(f, *initial)? != kind {
                        return Err(Error::Invalid("local address type"));
                    }
                }
                Op::Load { result, address: a } => {
                    read(*a)?;
                    if address(f, *a)? != value_type(f, *result)? {
                        return Err(Error::Invalid("load type"));
                    }
                }
                Op::Store { address: a, value } => {
                    read(*a)?;
                    read(*value)?;
                    if address(f, *a)? != value_type(f, *value)? {
                        return Err(Error::Invalid("store type"));
                    }
                }
                Op::Release { slot } => {
                    if !matches!(b.end, End::Return(_))
                        || oi < b.operations.len().saturating_sub(f.locals.len())
                        || *slot as usize >= f.locals.len()
                    {
                        return Err(Error::Invalid("release outside epilogue"));
                    }
                }
            }
        }
        let pos = b.operations.len() + 1;
        for e in edges(&b.end) {
            let target = &f.blocks[e.target as usize];
            if target.parameters.len() != e.arguments.len() {
                return Err(Error::Invalid("edge arity"));
            }
            for (a, p) in f
                .operands(e.arguments)?
                .iter()
                .zip(f.operands(target.parameters)?)
            {
                check_use(*a, bi, pos, false)?;
                if value_type(f, *a)? != value_type(f, *p)? {
                    return Err(Error::Invalid("edge type"));
                }
            }
        }
        match &b.end {
            End::Return(r) => {
                check_use(*r, bi, pos, false)?;
                if value_type(f, *r)? != f.signature.result
                    && value_type(f, *r)? != Repr::scalar(ScalarType::Never)
                {
                    return Err(Error::Invalid("return type"));
                }
                let tail = f.operations[b.operations.clone()]
                    .get(b.operations.len().saturating_sub(f.locals.len())..)
                    .ok_or(Error::Invalid("epilogue"))?;
                if tail.len() != f.locals.len()
                    || !tail
                        .iter()
                        .zip((0..f.locals.len()).rev())
                        .all(|(op, i)| matches!(op,Op::Release{slot} if *slot as usize==i))
                {
                    return Err(Error::Invalid("missing or duplicate release"));
                }
            }
            End::Branch { condition, .. } => {
                check_use(*condition, bi, pos, false)?;
                if scalar(f, *condition)? != ScalarType::Bool {
                    return Err(Error::Invalid("branch type"));
                }
            }
            End::Guard { check, .. } => {
                let c = &f.checks[*check as usize];
                for r in &predicate_arguments(&c.predicate) {
                    check_use(*r, bi, pos, false)?;
                }
                let site = f
                    .sites
                    .get(c.site as usize)
                    .ok_or(Error::Invalid("panic site"))?;
                consume(site, Some(&c.predicate))?;
            }
            End::Panic { site, text } => {
                if let Some(text) = text {
                    check_use(*text, bi, pos, false)?;
                    if !layout(*text)?.is_text {
                        return Err(Error::Invalid("panic text type"));
                    }
                }
                let s = f
                    .sites
                    .get(*site as usize)
                    .ok_or(Error::Invalid("panic site"))?;
                if s.payload.is_none() {
                    return Err(Error::Invalid("panic payload"));
                }
                if !panic_is_guard[*site as usize] {
                    if facts.panic_text.get(&s.origin).copied() != *text {
                        return Err(Error::Invalid("panic text binding"));
                    }
                    consume(s, None)?;
                }
            }
            End::Abort => {
                let incoming = dom.predecessors.get(bi);
                if incoming.is_empty() {
                    return Err(Error::Invalid("abort without allocation"));
                }
                for &predecessor in incoming {
                    let End::Branch { condition, no, .. } = &f.blocks[predecessor].end else {
                        return Err(Error::Invalid("abort path"));
                    };
                    if no.target as usize != bi {
                        return Err(Error::Invalid("abort on success"));
                    }
                    let producer = definition_op(f, definitions, *condition, &mut fuel)?;
                    let receipt = match producer {
                        Op::Succeeded { receipt, .. } => {
                            definition_op(f, definitions, *receipt, &mut fuel)?
                        }
                        Op::FitsConversion {
                            source,
                            target: ScalarType::Usize,
                            ..
                        } => definition_op(f, definitions, *source, &mut fuel)?,
                        _ => return Err(Error::Invalid("abort predicate")),
                    };
                    if !matches!(receipt,Op::Request {operation,..} if !operation.is_fallible())
                        && !matches!(receipt, Op::TextExtent { .. })
                    {
                        return Err(Error::Invalid("abort binding"));
                    }
                }
            }
            End::Unreachable | End::Jump(_) => {}
        }
    }
    for (raw, canon) in raw_float.iter().zip(canonicalized.iter()) {
        if *raw && !*canon {
            return Err(Error::Invalid("missing NaN canonicalization"));
        }
    }
    for s in &f.sites {
        if source_origins.get(s.origin as usize) != Some(&Origin::new(Some(s.node), s.provenance)) {
            return Err(Error::Invalid("source subject binding"));
        }
    }
    if drops_consumed.contains(&false) {
        return Err(Error::Invalid("missing drop"));
    }
    for (&origin, fact) in facts.heap {
        fuel.charge(1)?;
        if let source::HeapFact::PatternTexts(texts) = fact {
            for i in 0..texts.len() {
                fuel.charge(1)?;
                if !heap_consumed.contains(&(origin, i)) {
                    return Err(Error::Invalid("pattern literal coverage"));
                }
            }
        }
        if !heap_consumed.contains(&(origin, 0))
            || (matches!(fact, source::HeapFact::Allocate(..))
                && !heap_consumed.contains(&(origin, 1)))
        {
            return Err(Error::Invalid("heap source coverage"));
        }
    }
    if consumed.contains(&false) {
        return Err(Error::Invalid("source check coverage"));
    }
    if !facts.indexed_accesses.is_empty() {
        indexed::verify(verified, f, &facts, guarded, places, &mut fuel)?;
    }
    Ok(limits.work - fuel.0)
}
