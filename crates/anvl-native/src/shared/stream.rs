//! Fixed, authenticated W64 stream inputs only. No dispatch or host authority.
use super::*;
use anvl_ssa::{Operation as S, SsaType, Terminator as T, VerifiedProgram};
use anvl_type::{CanonicalType as C, Effect, PrimitiveType as P};
use sha2::{Digest, Sha256};
use std::num::NonZeroUsize;

#[cfg(test)]
#[path = "stream_tests.rs"]
pub(super) mod tests;

const GRANT: &str = "log-stream-0.1";

fn require(ok: bool, reason: &'static str) -> Result<(), Error> {
    if ok {
        Ok(())
    } else {
        Err(Error::Invalid(reason))
    }
}

/// Admit only the private supplied trace and fixed worker programs.
pub fn lower_and_verify(
    source: &VerifiedProgram,
    grant: &str,
    target: Target,
    limits: Limits,
    workers: NonZeroUsize,
) -> Result<VerifiedLoweredProgram, Error> {
    require(grant == GRANT, "stream grant")?;
    if target != Target::WindowsX64V2 {
        return Err(Error::Unsupported("stream target"));
    }
    if source.functions().len() > limits.functions {
        return Err(Error::Limit("functions"));
    }
    // Reject unknown programs before traversing their bodies.
    profile(source)?;
    source
        .stream_charges()
        .ok_or(Error::Invalid("stream charges"))?;
    let program = lower::lower_with(
        source,
        target,
        lower::Profile {
            limits,
            stream: true,
        },
        workers,
        0,
        |_, _, _, _, _| Ok(0),
        |_, _| Ok(()),
    )?;
    verify::verify_stream(source, program, limits, workers)
}

// Reviewed F411 inventories, in verified SSA source order, before pruning.
// Each site is (function, block, position, semantic ordinal, op, arguments, result).
type SiteKey = (u32, u32, u32, u32, u32, &'static [Reg], Reg);
const CSV: &[SiteKey] = &[
    (3, 4, 0, 9, 2, &[12, 7, 21], 22),
    (11, 31, 1, 33, 3, &[66], 67),
    (14, 15, 1, 67, 1, &[110], 111),
    (14, 234, 1, 619, 3, &[629], 630),
    (15, 9, 0, 17, 2, &[11, 14, 16], 22),
];
const LOG: &[SiteKey] = &[
    (13, 4, 1, 42, 1, &[98], 99),
    (13, 175, 1, 470, 3, &[606], 607),
    (34, 45, 1, 52, 3, &[101], 102),
    (45, 9, 0, 17, 2, &[11, 14, 16], 22),
];

fn profile(source: &VerifiedProgram) -> Result<&'static [SiteKey], Error> {
    let fs = source.functions();
    let (entry, pin, sites) = match fs.len() {
        16 => (
            14,
            "465dec738663862251bd5ea56dbc415b2b83875a6b711d89037866526429181a",
            CSV,
        ),
        47 => (
            27,
            "272da7424c10f848aedaacfeeb18bcec59fc217c773c0a81094c6a57cf1b01b4",
            LOG,
        ),
        _ => return Err(Error::Invalid("stream program")),
    };
    require(
        source.target_pointer_width() == anvl_runtime::TargetPointerWidth::W64
            && fs[entry].function().subject() == source.entry(),
        "stream entry",
    )?;
    let mut h = Sha256::new();
    for v in fs {
        let subject = v.function().subject();
        require(subject.domain() == "definition-v2", "stream subject")?;
        h.update(subject.digest().as_bytes());
    }
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for byte in h.finalize().iter() {
        write!(hex, "{byte:02x}").unwrap();
    }
    require(hex == pin, "stream program")?;
    Ok(sites)
}

struct Binding {
    name: &'static str,
    definition: &'static str,
    symbol: &'static str,
    inputs: Vec<C>,
}
fn binding(op: u32) -> Result<Binding, Error> {
    let byte = C::Primitive(P::U8);
    let n = C::Primitive(P::U32);
    let (name, definition, symbol, inputs) = match op {
        1 => (
            "read_chunk",
            "a3ac5e54da67200595b049ba91bd9b7458dbf64e52dbef817afb8fe45a0a0d90",
            "s:sha256:115f66f807963d2adce405020a9017cd0329b6ea588cd5931c2e76b2677fa70f",
            vec![n],
        ),
        2 => (
            "write_chunk",
            "d6f35b8883d37409569fc4dab958bf147892d5b9a2c02e7d5d6c1d8f8dc289f6",
            "s:sha256:a452805b95bc6ebbe4c27d5420d29defc0d57821ed31aef27ae5ea712ddd63ee",
            vec![
                byte.clone(),
                C::Array {
                    element: Box::new(byte),
                    length: 4096,
                },
                n,
            ],
        ),
        3 => (
            "flush",
            "112cc57fe61b07e5292795cc75cdb2f865f8a9e7fd7eaaf4d5a059cd9a15d91c",
            "s:sha256:ed7bd79fc16ae38b50b0d0cd051b1d009f05ac6797e8a850ac37509e820efeee",
            vec![byte],
        ),
        _ => return Err(Error::Invalid("stream operation")),
    };
    Ok(Binding {
        name,
        definition,
        symbol,
        inputs,
    })
}

fn authenticate(src: &VerifiedProgram, sites: &[SiteKey], fuel: &mut Fuel) -> Result<(), Error> {
    let ctx = src
        .nominal_context()
        .ok_or(Error::Invalid("stream context"))?;
    let mut expected = sites.iter();
    for (index, v) in src.functions().iter().enumerate() {
        let f = v.function();
        fuel.charge(v.block_count())?;
        fuel.charge(v.instruction_count())?;
        fuel.charge(v.value_count())?;
        let mut defs = vec![None; v.value_count()];
        for b in f.blocks_ref() {
            for d in b
                .parameters()
                .iter()
                .chain(b.instructions().iter().flat_map(|i| i.results()))
            {
                *defs
                    .get_mut(d.id().get() as usize)
                    .ok_or(Error::Invalid("stream value"))? = Some(d.ty());
            }
        }
        for b in f.blocks_ref() {
            for (pos, i) in b.instructions().iter().enumerate() {
                let S::HostCall {
                    capability,
                    operation,
                    arguments,
                    result_type,
                    effect,
                } = i.operation()
                else {
                    continue;
                };
                let &(fi, bi, pi, node, op, regs, result) =
                    expected.next().ok_or(Error::Invalid("stream extra host"))?;
                require(
                    (fi as usize, bi, pi as usize) == (index, b.id().get(), pos)
                        && arguments.iter().map(|r| r.get()).eq(regs.iter().copied()),
                    "stream source site",
                )?;
                let Binding {
                    name,
                    definition,
                    symbol,
                    inputs,
                } = binding(op)?;
                let key =
                    DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", definition)
                        .map_err(|_| Error::Invalid("stream binding"))?;
                let action = ctx
                    .log_stream_operation(&key)
                    .ok_or(Error::Invalid("stream authority"))?;
                let Some((
                    actual,
                    C::Function {
                        parameters,
                        result: ty,
                        effects,
                    },
                )) = ctx.log_stream_function(action)
                else {
                    return Err(Error::Invalid("stream signature"));
                };
                require(
                    &key == actual
                        && action.name() == name
                        && capability.as_ref() == GRANT
                        && operation.as_ref() == name
                        && *effect == Effect::Io
                        && effects.as_ref() == [Effect::Io]
                        && f.declared_effects().contains(&Effect::Io),
                    "stream action",
                )?;
                require(
                    i.semantic_subject().is_some_and(|s| {
                        s.owner() == f.subject() && s.structural_ordinal() == node
                    }) && i.report_provenance() == Some(node),
                    "stream semantic site",
                )?;
                require(
                    parameters.len() == inputs.len() && arguments.len() == inputs.len(),
                    "stream arity",
                )?;
                for ((p, arg), expect) in parameters.iter().zip(arguments).zip(inputs) {
                    require(
                        p.mode == anvl_type::ParameterMode::Read
                            && p.ty == expect
                            && defs.get(arg.get() as usize)
                                == Some(&Some(&SsaType::Language(expect))),
                        "stream argument type",
                    )?;
                }
                require(
                    ctx.is_log_stream_type(symbol)
                        && ty.as_ref()
                            == &C::Nominal {
                                symbol: symbol.into(),
                                arguments: Box::new([]),
                            }
                        && result_type == &SsaType::Language(ty.as_ref().clone())
                        && matches!(i.results(),[d] if d.ty()==result_type && d.id().get()==result && d.ownership()==anvl_ssa::Ownership::Copy),
                    "stream nominal result",
                )?;
            }
        }
    }
    require(expected.next().is_none(), "stream missing host")
}

fn layout(ls: &[Layout], repr: Repr) -> Result<&Layout, Error> {
    repr.aggregate_id()
        .and_then(|id| ls.get(id as usize))
        .ok_or(Error::Invalid("stream layout"))
}
fn buffer(ls: &[Layout], r: Repr) -> Result<(), Error> {
    let l = layout(ls, r)?;
    require(
        l.size == 4096
            && l.alignment == 1
            && l.array.is_some_and(|a| {
                a.element == Repr::scalar(ScalarType::Unsigned(8))
                    && a.count == 4096
                    && a.stride == 1
            }),
        "stream buffer",
    )
}
fn check_layout(ls: &[Layout], kind: u32, out: Repr) -> Result<(), Error> {
    let l = layout(ls, out)?;
    let symbol = binding(kind)?.symbol;
    require(
        l.source
            == C::Nominal {
                symbol: symbol.into(),
                arguments: Box::new([]),
            }
            && l.size == if kind == 1 { 4104 } else { 8 }
            && l.alignment == 4,
        "stream result layout",
    )?;
    let en = l
        .enum_schema
        .as_ref()
        .ok_or(Error::Invalid("stream enum"))?;
    let names: &[&str] = match kind {
        1 => &["Data", "End", "Failed"],
        2 => &["Accepted", "Failed"],
        _ => &["Done", "Failed"],
    };
    require(
        en.payload_offset == 4
            && en
                .variants
                .iter()
                .map(|v| v.name.as_ref())
                .eq(names.iter().copied()),
        "stream tags",
    )?;
    let err = layout(
        ls,
        en.variants
            .last()
            .and_then(|v| v.payload)
            .ok_or(Error::Invalid("stream failure"))?,
    )?;
    require(
        err.size == 4
            && err.alignment == 4
            && err.enum_schema.as_ref().is_some_and(|e| {
                e.variants.iter().all(|v| v.payload.is_none())
                    && e.variants.iter().map(|v| v.name.as_ref()).eq([
                        "Interrupted",
                        "Unavailable",
                        "Failed",
                    ])
            }),
        "stream failure layout",
    )?;
    let count = Repr::scalar(ScalarType::Unsigned(32));
    match kind {
        1 => {
            let data = layout(
                ls,
                en.variants[0]
                    .payload
                    .ok_or(Error::Invalid("stream Data"))?,
            )?;
            require(
                en.variants[1].payload.is_none()
                    && data.size == 4100
                    && data.alignment == 4
                    && data.fields.len() == 2
                    && data.fields[0].repr == count
                    && data.fields[0].offset == 0
                    && data.fields[1].offset == 4,
                "stream Data offsets",
            )?;
            buffer(ls, data.fields[1].repr)
        }
        2 => require(en.variants[0].payload == Some(count), "stream Accepted"),
        _ => require(en.variants[0].payload.is_none(), "stream Done"),
    }
}

// Rebuild the chain of source blocks folded into each native head. Only
// normal edges participate; the separate verifier binds panic successors.
type PointKey = (u32, u32, u32, usize);
fn points(
    v: &anvl_ssa::VerifiedFunction,
    f: &Function,
    fuel: &mut Fuel,
) -> Result<Vec<PointKey>, Error> {
    let vf = v.function();
    let bs = vf.blocks_ref();
    let active = source::reachable(vf, fuel)?;
    let mut predecessors = vec![0usize; bs.len()];
    let mut offsets = Vec::with_capacity(bs.len());
    let mut offset = 1u32;
    for (i, b) in bs.iter().enumerate() {
        offsets.push(offset);
        let len =
            u32::try_from(b.instructions().len()).map_err(|_| Error::Limit("instructions"))?;
        offset = offset
            .checked_add(len)
            .ok_or(Error::Limit("instructions"))?;
        if active[i] {
            for e in source::normal_edges(b.terminator()) {
                fuel.charge(1)?;
                predecessors[e.target().get() as usize] += 1;
            }
        }
    }
    let mut folded = vec![false; bs.len()];
    let mut heads = 0;
    let mut order = Vec::new();
    for start in 0..bs.len() {
        if !active[start] || folded[start] {
            continue;
        }
        let mut i = start;
        loop {
            let block = &bs[i];
            let len = block.instructions().len() as u32;
            for pos in 0..=len {
                fuel.charge(1)?;
                order.push((
                    i as u32,
                    pos,
                    if pos == len { 0 } else { offsets[i] + pos },
                    heads,
                ));
            }
            let (T::Jump(edge) | T::CheckedSwitch { success: edge, .. }) = block.terminator()
            else {
                break;
            };
            let j = edge.target().get() as usize;
            if j <= i || predecessors[j] != 1 {
                break;
            }
            folded[j] = true;
            i = j;
        }
        heads += 1;
    }
    require(heads <= f.blocks.len(), "stream block count")?;
    Ok(order)
}

fn verify_sites(
    v: &anvl_ssa::VerifiedFunction,
    f: &Function,
    ls: &[Layout],
    fuel: &mut Fuel,
) -> Result<usize, Error> {
    let vf = v.function();
    let mut expected = points(v, f, fuel)?.into_iter();
    let mut origin = 0;
    let mut count = 0;
    let mut last = None;
    fuel.charge(f.blocks.len())?;
    let mut visited = vec![usize::MAX; f.blocks.len()];
    let mut cursor = 0;
    let mut pending = None;
    // Validate actual block ownership too. Guard success continues the same
    // source instruction, and panic blocks must contain no stream operations.
    for (i, o) in f.operations.iter().enumerate() {
        fuel.charge(1)?;
        let actual = f.origins[i];
        if let Op::Point { block, pos } = *o {
            let Some((bi, pi, oi, head)) = expected.next() else {
                return Err(Error::Invalid("stream extra point"));
            };
            require((block, pos, actual) == (bi, pi, oi), "stream point")?;
            if last != Some(head) {
                require(f.blocks[head].operations.contains(&i), "stream head")?;
                cursor = head;
                last = Some(head);
            } else if !f.blocks[cursor].operations.contains(&i) {
                // Lowering splits guards, payload extraction and pattern tests
                // into synthetic blocks. All normal paths must rejoin at this
                // point. Operation order, unlike synthetic block IDs, is forward.
                let mut pending_blocks = vec![cursor];
                let mut found = None;
                while let Some(id) = pending_blocks.pop() {
                    fuel.charge(1)?;
                    let from = &f.blocks[id];
                    let mut edge = |e: &Edge| -> Result<(), Error> {
                        let to = e.target as usize;
                        let b = f.blocks.get(to).ok_or(Error::Invalid("stream edge"))?;
                        if matches!(b.end, End::Unreachable) && b.operations.is_empty() {
                            return Ok(());
                        }
                        require(
                            !b.operations.is_empty()
                                && b.operations.start >= from.operations.end
                                && b.operations.start <= i,
                            "stream point order",
                        )?;
                        if b.operations.contains(&i) {
                            require(found.is_none_or(|last| last == to), "stream join")?;
                            found = Some(to);
                        } else if visited[to] != i {
                            visited[to] = i;
                            pending_blocks.push(to);
                        }
                        Ok(())
                    };
                    match &from.end {
                        End::Guard { yes, .. } | End::Jump(yes) => edge(yes)?,
                        End::Branch { yes, no, .. } => {
                            edge(yes)?;
                            edge(no)?;
                        }
                        _ => return Err(Error::Invalid("stream point block")),
                    }
                }
                cursor = found.ok_or(Error::Invalid("stream point block"))?;
            }
            origin = oi;
            let b = &vf.blocks_ref()[bi as usize];
            if let Some(ins) = b.instructions().get(pi as usize)
                && let S::HostCall {
                    operation,
                    arguments,
                    ..
                } = ins.operation()
            {
                require(
                    matches!(f.operations.get(i + 1), Some(Op::Stream { .. }))
                        && f.blocks[cursor].operations.contains(&(i + 1)),
                    "stream missing operation",
                )?;
                pending = Some((block, ins, operation, arguments));
            }
            continue;
        }
        require(actual == origin, "stream instruction origin")?;
        if let Op::Stream {
            site,
            op,
            args,
            result,
        } = *o
        {
            let (block, ins, operation, arguments) = pending
                .take()
                .ok_or(Error::Invalid("stream extra operation"))?;
            require(
                site == ((u64::from(f.source_index) << 32) | u64::from(block)),
                "stream site",
            )?;
            require(
                f.source_origins.get(origin as usize) == Some(&Origin::instruction(ins)),
                "stream origin",
            )?;
            let spec = binding(op)?;
            require(operation.as_ref() == spec.name, "stream operation")?;
            let inputs = f.operands(args)?;
            require(
                result == ins.results()[0].id().get()
                    && inputs.iter().copied().eq(arguments.iter().map(|v| v.get())),
                "stream registers",
            )?;
            let ty = |r: u32| {
                f.types
                    .get(r as usize)
                    .copied()
                    .flatten()
                    .and_then(Repr::value)
                    .ok_or(Error::Invalid("stream register"))
            };
            require(
                ty(inputs[0])? == Repr::scalar(ScalarType::Unsigned(if op == 1 { 32 } else { 8 })),
                "stream scalar width",
            )?;
            if op == 2 {
                buffer(ls, ty(inputs[1])?)?;
                require(
                    ty(inputs[2])? == Repr::scalar(ScalarType::Unsigned(32)),
                    "stream write count",
                )?;
            }
            check_layout(ls, op, ty(result)?)?;
            count += 1;
        }
    }
    require(
        expected.next().is_none() && pending.is_none(),
        "stream point coverage",
    )?;
    Ok(count)
}

pub(super) fn verify_locations(
    src: &VerifiedProgram,
    p: &LoweredProgram,
    fuel: &mut Fuel,
) -> Result<(), Error> {
    require(
        p.stream && p.target == Target::WindowsX64V2,
        "stream target",
    )?;
    let sites = profile(src)?;
    authenticate(src, sites, fuel)?;
    let mut previous = None;
    let mut covered = 0;
    for f in &p.functions {
        fuel.charge(1)?;
        require(
            previous.is_none_or(|i| i < f.source_index),
            "stream function order",
        )?;
        previous = Some(f.source_index);
        let v = src
            .functions()
            .get(f.source_index as usize)
            .ok_or(Error::Invalid("stream function"))?;
        require(v.function().subject() == &f.subject, "stream function")?;
        covered += verify_sites(v, f, &p.layouts, fuel)?;
    }
    require(covered == sites.len(), "stream host coverage")
}
