use super::*;
use anvl_runtime::{BinaryOperator as B, UnaryOperator as U};
use anvl_ssa::VerifiedProgram;
use std::{
    collections::{HashMap, HashSet},
    num::NonZeroUsize,
};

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
                    ConversionPolicy::Wrapping | ConversionPolicy::Saturating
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
    if program.functions.len() > limits.functions {
        return Err(Error::Limit("functions"));
    }
    let original = source
        .functions()
        .iter()
        .map(|f| (f.function().subject(), f.function()))
        .collect::<HashMap<_, _>>();
    if source.target_pointer_width() != anvl_runtime::TargetPointerWidth::W64
        || program
            .functions
            .get(program.entry as usize)
            .is_none_or(|f| &f.subject != source.entry())
    {
        return Err(Error::Invalid("entry binding"));
    }
    let mut fuel = Fuel(limits.work);
    anvl_type::parallel::for_each_ordered(
        &program.functions,
        workers,
        |_, f| {
            let s = original
                .get(&f.subject)
                .ok_or(Error::Invalid("source binding"))?;
            if lower::signature(s)? != f.signature {
                return Err(Error::Invalid("signature binding"));
            }
            verify_function(s, f, &program.functions, limits)
        },
        |_, result| fuel.charge(result?),
    )?;
    Ok(VerifiedLoweredProgram { program })
}

fn edges(end: &End) -> impl DoubleEndedIterator<Item = &Edge> {
    let pair = match end {
        End::Jump(e) => [Some(e), None],
        End::Branch { yes, no, .. } | End::Guard { yes, no, .. } => [Some(yes), Some(no)],
        _ => [None, None],
    };
    pair.into_iter().flatten()
}

struct Dominance {
    enter: Vec<usize>,
    exit: Vec<usize>,
    predecessors: Vec<Vec<usize>>,
}
impl Dominance {
    fn dominates(&self, a: usize, b: usize) -> bool {
        self.enter[a] <= self.enter[b] && self.exit[b] <= self.exit[a]
    }
}

fn dominance(f: &Function, fuel: &mut Fuel) -> Result<Dominance, Error> {
    let n = f.blocks.len();
    if n == 0 {
        return Err(Error::Invalid("empty function"));
    }
    let mut predecessors = vec![Vec::new(); n];
    for (i, b) in f.blocks.iter().enumerate() {
        for e in edges(&b.end) {
            fuel.charge(1)?;
            let p = predecessors
                .get_mut(e.target as usize)
                .ok_or(Error::Invalid("edge target"))?;
            p.push(i);
        }
    }
    if !predecessors[0].is_empty() {
        return Err(Error::Invalid("entry predecessor"));
    }
    let mut visited = vec![false; n];
    let mut post = Vec::with_capacity(n);
    let mut stack = vec![(0, false)];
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
    let mut rank = vec![0; n];
    for (i, b) in post.iter().enumerate() {
        rank[*b] = i;
    }
    let mut idom = vec![None; n];
    idom[0] = Some(0);
    loop {
        let mut changed = false;
        for b in post.iter().copied().skip(1) {
            let mut known = predecessors[b]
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
    let mut children = vec![Vec::new(); n];
    for (b, parent) in idom.iter().enumerate().skip(1) {
        children[parent.ok_or(Error::Invalid("dominator closure"))?].push(b);
    }
    let (mut enter, mut exit) = (vec![0; n], vec![0; n]);
    let (mut clock, mut stack) = (0, vec![(0, false)]);
    while let Some((i, done)) = stack.pop() {
        fuel.charge(1)?;
        if done {
            exit[i] = clock;
            clock += 1;
        } else {
            enter[i] = clock;
            clock += 1;
            stack.push((i, true));
            for c in children[i].iter().rev() {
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

fn result(op: &Op) -> Option<Reg> {
    match op {
        Op::Constant { result, .. }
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
        Predicate::Nonzero(r) | Predicate::NegationFits(r) | Predicate::True(r) => Ids::one(*r),
        Predicate::ConversionFits { source, .. } => Ids::one(*source),
    }
}

fn scalar(f: &Function, r: Reg) -> Result<ScalarType, Error> {
    match f.types.get(r as usize).copied().flatten() {
        Some(Ty::Scalar(k)) => Ok(k),
        _ => Err(Error::Invalid("scalar type")),
    }
}
fn address(f: &Function, r: Reg) -> Result<ScalarType, Error> {
    match f.types.get(r as usize).copied().flatten() {
        Some(Ty::Address(k)) => Ok(k),
        _ => Err(Error::Invalid("address type")),
    }
}

fn payload_tag(p: &PanicPayload) -> u8 {
    match p {
        PanicPayload::Explicit(_) => 0,
        PanicPayload::Overflow => 1,
        PanicPayload::DivideByZero => 2,
        PanicPayload::InvalidShift => 3,
        PanicPayload::Bounds => 4,
        PanicPayload::AssertionFailed => 5,
        PanicPayload::ContractViolation { .. } => 6,
    }
}

fn verify_function(
    source: &anvl_ssa::Function,
    f: &Function,
    functions: &[Function],
    limits: Limits,
) -> Result<usize, Error> {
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
    fuel.charge(count)?;
    if f.operations.len() != f.origins.len() {
        return Err(Error::Invalid("operation provenance"));
    }
    let mut owned = vec![false; f.operations.len()];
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
        let k = match ty {
            Ty::Scalar(k) | Ty::Address(k) => *k,
        };
        if matches!(k,ScalarType::Signed(n)|ScalarType::Unsigned(n) if !matches!(n,8|16|32|64|128))
        {
            return Err(Error::Invalid("scalar width"));
        }
    }
    let mut required = HashMap::<(u32, u8), (PanicPayload, Option<Predicate>, usize)>::new();
    let facts = source::facts(source, limits, &mut fuel)?;
    for (i, expected) in facts.value_types.into_iter().enumerate() {
        fuel.charge(1)?;
        if let Some(actual) = f.types.get(i).copied().flatten()
            && Some(actual) != expected.map(Ty::Scalar)
        {
            return Err(Error::Invalid("source value type binding"));
        }
    }
    for (node, payload, predicate) in facts.checks {
        let key = (node, payload_tag(&payload));
        let entry = required
            .entry(key)
            .or_insert((payload.clone(), predicate.clone(), 0));
        if entry.0 != payload || entry.1 != predicate {
            return Err(Error::Invalid("source payload binding"));
        }
        entry.2 += 1;
    }
    let mut call_targets = HashMap::new();
    let mut source_origins = HashSet::from([Origin::default()]);
    for block in source.blocks_ref() {
        for ins in block.instructions() {
            fuel.charge(1)?;
            if ins
                .semantic_subject()
                .is_some_and(|node| node.owner() != &f.subject)
            {
                return Err(Error::Invalid("instruction subject owner"));
            }
            source_origins.insert(Origin::instruction(ins));
            let target = match ins.operation() {
                anvl_ssa::Operation::Call { callee, .. }
                | anvl_ssa::Operation::Checked {
                    operation: anvl_ssa::CheckedOperation::Call { callee, .. },
                    ..
                } => Some(callee),
                _ => None,
            };
            if let Some(target) = target {
                call_targets.insert(
                    ins.semantic_subject()
                        .ok_or(Error::Invalid("call source"))?
                        .structural_ordinal(),
                    target,
                );
            }
        }
    }
    let dom = dominance(f, &mut fuel)?;
    let mut definitions = vec![None; f.types.len()];
    let mut places = vec![None; f.types.len()];
    let mut raw_float = vec![false; f.types.len()];
    let mut canonicalized = vec![false; f.types.len()];
    let mut guarded = vec![None; f.checks.len()];
    let mut panic_is_guard = vec![false; f.sites.len()];
    for (bi, b) in f.blocks.iter().enumerate() {
        if f.origins[b.operations.clone()]
            .iter()
            .any(|o| !source_origins.contains(o))
        {
            return Err(Error::Invalid("operation provenance"));
        }
        for (r, pos) in b.parameters.iter().map(|r| (*r, 0)).chain(
            f.operations[b.operations.clone()]
                .iter()
                .enumerate()
                .filter_map(|(i, op)| result(op).map(|r| (r, i + 1))),
        ) {
            let d = definitions
                .get_mut(r as usize)
                .ok_or(Error::Invalid("definition range"))?;
            if d.replace((bi, pos)).is_some() || f.types[r as usize].is_none() {
                return Err(Error::Invalid("duplicate or untyped definition"));
            }
        }
        if let End::Guard { check, yes, no } = &b.end {
            let c = f
                .checks
                .get(*check as usize)
                .ok_or(Error::Invalid("check range"))?;
            if guarded[*check as usize]
                .replace(yes.target as usize)
                .is_some()
            {
                return Err(Error::Invalid("duplicate guard"));
            }
            if dom.predecessors[yes.target as usize] != [bi] {
                return Err(Error::Invalid("guard edge bypass"));
            }
            let failure = &f.blocks[no.target as usize];
            if !failure.operations.is_empty()
                || !matches!(failure.end,End::Panic{site} if site==c.site)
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
    let check_use = |r: Reg, bi: usize, pos: usize, allow_raw: bool| -> Result<(), Error> {
        let (block, definition) = definitions
            .get(r as usize)
            .copied()
            .flatten()
            .ok_or(Error::Invalid("undefined value"))?;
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
    for (reg, (kind, _)) in f.blocks[0].parameters.iter().zip(&f.signature.parameters) {
        if scalar(f, *reg)? != *kind {
            return Err(Error::Invalid("entry parameter type"));
        }
    }
    let mut consume = |site: &Site, predicate: Option<&Predicate>| -> Result<(), Error> {
        let payload = site
            .payload
            .as_ref()
            .ok_or(Error::Invalid("panic payload"))?;
        let entry = required
            .get_mut(&(site.node, payload_tag(payload)))
            .ok_or(Error::Invalid("source check coverage"))?;
        if entry.0 != *payload || entry.1.as_ref() != predicate || entry.2 == 0 {
            return Err(Error::Invalid("source check coverage"));
        }
        entry.2 -= 1;
        Ok(())
    };
    for (bi, b) in f.blocks.iter().enumerate() {
        for (oi, op) in f.operations[b.operations.clone()].iter().enumerate() {
            let pos = oi + 1;
            let read = |r| check_use(r, bi, pos, false);
            match op {
                Op::Constant { result, bits } => {
                    if !scalar(f, *result)?.valid(*bits) {
                        return Err(Error::Invalid("constant bits"));
                    }
                }
                Op::Copy { result, source } => {
                    read(*source)?;
                    if scalar(f, *result)? != scalar(f, *source)? {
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
                            || !dom.dominates(success, bi)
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
                } => {
                    let callee = functions
                        .get(*function as usize)
                        .ok_or(Error::Invalid("call target"))?;
                    if arguments.len() != callee.signature.parameters.len()
                        || scalar(f, *result)? != callee.signature.result
                    {
                        return Err(Error::Invalid("call signature"));
                    }
                    let site = f
                        .sites
                        .get(*site as usize)
                        .filter(|s| s.payload.is_none())
                        .ok_or(Error::Invalid("call site"))?;
                    if call_targets.get(&site.node).copied() != Some(&callee.subject) {
                        return Err(Error::Invalid("call source binding"));
                    }
                    let mut borrowed = HashSet::new();
                    for (a, (kind, mode)) in arguments.iter().zip(&callee.signature.parameters) {
                        read(a.value)?;
                        if *mode == ParameterMode::Inout {
                            if address(f, a.value)? != *kind || a.extension != Extension::None {
                                return Err(Error::Invalid("inout call"));
                            }
                            let place =
                                places[a.value as usize].ok_or(Error::Invalid("inout place"))?;
                            if !borrowed.insert(place) {
                                return Err(Error::Invalid("overlapping inout arguments"));
                            }
                        } else if scalar(f, a.value)? != *kind || a.extension != kind.extension() {
                            return Err(Error::Invalid("call lane extension"));
                        }
                    }
                }
                Op::ParameterAddress { result, ordinal } => {
                    let ty = f
                        .signature
                        .parameters
                        .iter()
                        .filter(|(_, m)| *m == ParameterMode::Inout)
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
                    let kind = *f
                        .locals
                        .get(*slot as usize)
                        .ok_or(Error::Invalid("local slot"))?;
                    if address(f, *result)? != kind || scalar(f, *initial)? != kind {
                        return Err(Error::Invalid("local address type"));
                    }
                }
                Op::Load { result, address: a } => {
                    read(*a)?;
                    if address(f, *a)? != scalar(f, *result)? {
                        return Err(Error::Invalid("load type"));
                    }
                }
                Op::Store { address: a, value } => {
                    read(*a)?;
                    read(*value)?;
                    if address(f, *a)? != scalar(f, *value)? {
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
            for (a, p) in e.arguments.iter().zip(&target.parameters) {
                check_use(*a, bi, pos, false)?;
                if scalar(f, *a)? != scalar(f, *p)? {
                    return Err(Error::Invalid("edge type"));
                }
            }
        }
        match &b.end {
            End::Return(r) => {
                check_use(*r, bi, pos, false)?;
                if scalar(f, *r)? != f.signature.result && scalar(f, *r)? != ScalarType::Never {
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
            End::Panic { site } => {
                let s = f
                    .sites
                    .get(*site as usize)
                    .ok_or(Error::Invalid("panic site"))?;
                if s.payload.is_none() {
                    return Err(Error::Invalid("panic payload"));
                }
                if !panic_is_guard[*site as usize] {
                    consume(s, None)?;
                }
            }
            End::Jump(_) => {}
        }
    }
    for (raw, canon) in raw_float.iter().zip(canonicalized) {
        if *raw && !canon {
            return Err(Error::Invalid("missing NaN canonicalization"));
        }
    }
    for s in &f.sites {
        if !source_origins.contains(&Origin {
            node: Some(s.node),
            provenance: s.provenance,
        }) {
            return Err(Error::Invalid("source subject binding"));
        }
    }
    if required.values().any(|(_, _, count)| *count != 0) {
        return Err(Error::Invalid("source check coverage"));
    }
    Ok(limits.work - fuel.0)
}
