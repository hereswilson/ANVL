use super::source::normal_edges;
use super::*;
use anvl_runtime::BinaryOperator as B;
use anvl_ssa::{
    CheckedOperation as C, Constant, EdgeArgument, Operation as S, PureOperation as P,
    Terminator as T, ValueId, VerifiedFunction, VerifiedProgram,
};
use rustc_hash::FxHashMap as HashMap;
use std::{collections::VecDeque, num::NonZeroUsize};

pub(super) fn signature(
    verified: &VerifiedFunction,
    representations: &Representations,
) -> Result<Signature, Error> {
    let s = verified.function().signature();
    let parameters = verified
        .primitive_parameter_types()
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let repr = if let Some(p) = p {
                ScalarType::primitive(*p)
                    .map(Repr::scalar)
                    .or_else(|_| representations.get(&s.parameters()[i]))?
            } else {
                representations.get(&s.parameters()[i])?
            };
            let mode = verified.parameter_mode(i);
            Ok((repr, mode, repr.wire_value(&representations.layouts, mode)))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let result = if let Some(p) = verified.result_primitive_type() {
        ScalarType::primitive(p)
            .map(Repr::scalar)
            .or_else(|_| representations.get(s.result()))?
    } else {
        representations.get(s.result())?
    };
    Ok(Signature {
        parameters,
        result,
        result_wire: result.wire_value(&representations.layouts, ParameterMode::Read),
    })
}

pub(super) fn signature_matches(
    source: &VerifiedFunction,
    representations: &Representations,
    signature: &Signature,
) -> Result<bool, Error> {
    let original = source.function().signature();
    if original.parameters().len() != signature.parameters.len() {
        return Ok(false);
    }
    for (i, (actual, mode, wire)) in signature.parameters.iter().enumerate() {
        let expected = if let Some(p) = source.primitive_parameter_types()[i] {
            ScalarType::primitive(p)
                .map(Repr::scalar)
                .or_else(|_| representations.get(&original.parameters()[i]))?
        } else {
            representations.get(&original.parameters()[i])?
        };
        let expected_mode = source.parameter_mode(i);
        if *actual != expected
            || *mode != expected_mode
            || *wire != expected.wire_value(&representations.layouts, expected_mode)
        {
            return Ok(false);
        }
    }
    let expected = if let Some(p) = source.result_primitive_type() {
        ScalarType::primitive(p)
            .map(Repr::scalar)
            .or_else(|_| representations.get(original.result()))?
    } else {
        representations.get(original.result())?
    };
    Ok(signature.result == expected
        && signature.result_wire
            == expected.wire_value(&representations.layouts, ParameterMode::Read))
}

/// Only verified SSA and a closed target descriptor enter this pass.
pub fn lower(
    source: &VerifiedProgram,
    target: Target,
    limits: Limits,
    workers: NonZeroUsize,
) -> Result<LoweredProgram, Error> {
    lower_with(
        source,
        target,
        Profile {
            limits,
            stream: false,
        },
        workers,
        0,
        |_, _, _, _, _| Ok(0),
        |_, _| Ok(()),
    )
}

#[derive(Clone, Copy)]
pub(super) struct Profile {
    pub limits: Limits,
    pub stream: bool,
}

// Unfused lowering and the fixed stream route retain source order.
pub(super) fn lower_with(
    source: &VerifiedProgram,
    target: Target,
    profile: Profile,
    workers: NonZeroUsize,
    verification_work: usize,
    check: impl Fn(
        &VerifiedFunction,
        &Function,
        &[CallTarget],
        &Representations,
        &mut verify::Scratch,
    ) -> Result<usize, Error>
    + Sync,
    final_check: impl Fn(&[Function], &mut Fuel) -> Result<(), Error>,
) -> Result<LoweredProgram, Error> {
    lower_ordered(
        source,
        target,
        profile,
        workers,
        (verification_work, false),
        check,
        final_check,
    )
}

pub(super) fn lower_ordered(
    source: &VerifiedProgram,
    target: Target,
    profile: Profile,
    workers: NonZeroUsize,
    (verification_work, visit_order): (usize, bool),
    check: impl Fn(
        &VerifiedFunction,
        &Function,
        &[CallTarget],
        &Representations,
        &mut verify::Scratch,
    ) -> Result<usize, Error>
    + Sync,
    final_check: impl Fn(&[Function], &mut Fuel) -> Result<(), Error>,
) -> Result<LoweredProgram, Error> {
    let limits = profile.limits;
    if source.target_pointer_width() != target.pointer_width() {
        return Err(Error::Unsupported("target width"));
    }
    if source.functions().len() > limits.functions {
        return Err(Error::Limit("functions"));
    }
    let representations = Representations::collect(source, limits)?;
    let by_subject = source
        .functions()
        .iter()
        .enumerate()
        .map(|(i, f)| (f.function().subject(), i))
        .collect::<HashMap<_, _>>();
    let entry = *by_subject
        .get(source.entry())
        .ok_or(Error::Invalid("entry"))?;
    let mut active = vec![false; source.functions().len()];
    let mut destination = if visit_order {
        vec![0; active.len()]
    } else {
        Vec::new()
    };
    let mut next = 0;
    let mut pending = vec![entry];
    let mut fuel = Fuel(limits.work);
    fuel.charge(representations.work)?;
    while let Some(index) = pending.pop() {
        if active[index] {
            continue;
        }
        active[index] = true;
        if visit_order {
            destination[index] = next;
            next += 1;
        }
        let function = &source.functions()[index];
        fuel.charge(function.block_count() + function.instruction_count())?;
        for callee in function.referenced_definitions() {
            pending.push(*by_subject.get(callee).ok_or(Error::Invalid("callee"))?);
        }
    }
    let jobs = source
        .functions()
        .iter()
        .enumerate()
        .filter(|(i, _)| active[*i])
        .collect::<Vec<_>>();
    // The existing reachability stack visits the last instruction reference
    // first. Assign development slots there, but retain source order for
    // signatures, lowering, verification, error selection and fuel charges.
    let mut targets = jobs
        .iter()
        .map(|(_, f)| {
            Ok(CallTarget {
                effects: effect_mask(f.function().declared_effects()),
                subject: f.function().subject().clone(),
                signature: std::sync::Arc::new(signature(f, &representations)?),
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let mut swaps = Vec::new();
    if visit_order {
        for (i, &(index, _)) in jobs.iter().enumerate() {
            while destination[index] != i {
                let j = destination[index];
                destination.swap(index, jobs[j].0);
                targets.swap(i, j);
                swaps.push((i, j));
            }
        }
    }
    let ids = targets
        .iter()
        .enumerate()
        .map(|(i, t)| (&t.subject, i as u32))
        .collect::<HashMap<_, _>>();
    let mut verification_fuel = Fuel(limits.work);
    verification_fuel.charge(verification_work)?;
    let mut functions = Vec::with_capacity(jobs.len());
    #[derive(Default)]
    struct Worker {
        lower: Scratch,
        verify: verify::Scratch,
    }
    anvl_type::parallel::for_each_ordered_with_state(
        &jobs,
        workers,
        Worker::default,
        |ordinal, (index, f), scratch| {
            let slot = if visit_order {
                ids[f.function().subject()] as usize
            } else {
                ordinal
            };
            let (function, work) = lower_function(
                f,
                *index as u32,
                &ids,
                &representations,
                &targets[slot],
                profile,
                &mut scratch.lower,
            )?;
            let verified_work = check(
                f,
                &function,
                &targets,
                &representations,
                &mut scratch.verify,
            )?;
            Ok::<_, Error>((function, work, verified_work))
        },
        |_, result| {
            let (function, work, verified_work) = result?;
            fuel.charge(work)?;
            verification_fuel.charge(verified_work)?;
            functions.push(function);
            Ok::<_, Error>(())
        },
    )?;
    keys::attach(source, target, &mut functions, &representations, &mut fuel)?;
    final_check(&functions, &mut verification_fuel)?;
    // Apply exactly the same permutation as the verified call target table.
    for (i, j) in swaps {
        functions.swap(i, j);
    }
    Ok(LoweredProgram {
        stream: profile.stream,
        target,
        entry: *ids.get(source.entry()).ok_or(Error::Invalid("entry"))?,
        functions,
        layouts: representations.layouts,
    })
}

struct Builder<'a> {
    stream: bool,
    source: &'a VerifiedFunction,
    source_block: u32,
    admission: anvl_semantic::AdmissionBudget,
    block_parameters: Vec<std::ops::Range<Reg>>,
    representations: &'a Representations,
    ids: &'a HashMap<&'a DigestDescriptor, u32>,
    output: Function,
    blocks: Vec<Option<Block>>,
    outcomes: HashMap<u32, Vec<Reg>>,
    panics: HashMap<u32, (u32, Option<Reg>)>,
    owned: Vec<bool>,
    discarded_drops: bool,
    accesses: HashMap<u32, Reg>,
    parameter_places: Vec<Option<u32>>,
    parameter_addresses: Vec<Reg>,
    indexed: HashMap<u32, (u32, Reg, u32)>,
    index_guards: HashMap<u32, CheckId>,
    limits: Limits,
    fuel: Fuel,
    emitted: usize,
    current_origin: u32,
}

#[derive(Default)]
struct Code {
    operations: Vec<Op>,
    origins: Vec<u32>,
    current: u32,
}
impl Code {
    fn push(&mut self, op: Op) {
        self.operations.push(op);
        self.origins.push(self.current);
    }
}

#[derive(Default)]
struct Scratch {
    reachable: Vec<bool>,
    pending: VecDeque<u32>,
    block_parameters: Vec<std::ops::Range<Reg>>,
    offsets: Vec<u32>,
    blocks: Vec<Option<Block>>,
    code: Code,
    remap: Vec<Option<u32>>,
    predecessors: Vec<u32>,
    inline: Vec<bool>,
}

fn lower_function<'a>(
    verified: &'a VerifiedFunction,
    source_index: u32,
    ids: &'a HashMap<&'a DigestDescriptor, u32>,
    representations: &'a Representations,
    binding: &CallTarget,
    profile: Profile,
    scratch: &mut Scratch,
) -> Result<(Function, usize), Error> {
    let Profile { limits, stream } = profile;
    let source = verified.function();
    if source.blocks_ref().len() > limits.blocks {
        return Err(Error::Limit("blocks"));
    }
    let reachable = &mut scratch.reachable;
    reachable.clear();
    reachable.resize(source.blocks_ref().len(), false);
    let pending = &mut scratch.pending;
    pending.clear();
    pending.push_back(0);
    while let Some(id) = pending.pop_front() {
        let seen = reachable
            .get_mut(id as usize)
            .ok_or(Error::Invalid("block"))?;
        if *seen {
            continue;
        }
        *seen = true;
        let block = &source.blocks_ref()[id as usize];
        for edge in normal_edges(block.terminator()) {
            pending.push_back(edge.target().get());
        }
    }
    let source_count = verified.instruction_count();
    if verified.value_count() > limits.values {
        return Err(Error::Limit("values"));
    }
    let mut owned = vec![false; verified.value_count()];
    let mut types = verified
        .primitive_value_types()
        .iter()
        .map(|p| {
            p.and_then(|p| ScalarType::primitive(p).ok())
                .map(Ty::scalar)
        })
        .collect::<Vec<_>>();
    let mut source_origins = Vec::with_capacity(source_count + 1);
    source_origins.push(Origin::default());
    let origin_offsets = &mut scratch.offsets;
    origin_offsets.clear();
    let mut projection_calls = Vec::new();
    let mut site_capacity = 0;
    let mut block_parameters = std::mem::take(&mut scratch.block_parameters);
    block_parameters.clear();
    let mut next_value = 0u32;
    let compound = !verified.layout_types().is_empty();
    let scan_calls = compound || !verified.referenced_definitions().is_empty();
    for block in source.blocks_ref() {
        let active = reachable[block.id().get() as usize];
        let mut define = |d: &anvl_ssa::ResultDef| -> Result<(), Error> {
            let index = d.id().get() as usize;
            owned[index] = d.ownership() == anvl_ssa::Ownership::Affine;
            if index >= limits.values {
                return Err(Error::Limit("values"));
            }
            if active && types[index].is_none() {
                types[index] = representations.get(d.ty()).ok().map(Repr::ty);
            }
            Ok(())
        };
        let first = next_value;
        next_value = next_value
            .checked_add(
                u32::try_from(block.parameters().len()).map_err(|_| Error::Limit("values"))?,
            )
            .ok_or(Error::Limit("values"))?;
        block_parameters.push(first..next_value);
        if compound {
            for d in block.parameters() {
                define(d)?;
            }
        }
        origin_offsets.push(source_origins.len() as u32);
        for ins in block.instructions() {
            source_origins.push(Origin::instruction(ins));
            if active && matches!(ins.operation(), S::Checked { .. } | S::MakePanic { .. }) {
                site_capacity += 1;
            }
            next_value = next_value
                .checked_add(
                    u32::try_from(ins.results().len()).map_err(|_| Error::Limit("values"))?,
                )
                .ok_or(Error::Limit("values"))?;
            if compound {
                for d in ins.results() {
                    define(d)?;
                }
            }
            if active && scan_calls {
                match ins.operation() {
                    S::Checked {
                        operation: C::Call { .. } | C::IndirectCall { .. },
                        argument_modes,
                        ..
                    } if argument_modes.contains(&ParameterMode::Inout) => {
                        projection_calls.push(ins)
                    }
                    S::Call { .. } | S::IndirectCall { .. } if ins.results().len() > 1 => {
                        projection_calls.push(ins)
                    }
                    _ => {}
                }
            }
        }
    }
    debug_assert_eq!(next_value as usize, verified.value_count());
    let max = types.len();
    let sig = binding.signature.clone();
    let output = Function {
        instance_key: None,
        effects: effect_mask(source.declared_effects()),
        source_index,
        source_origins,
        subject: source.subject().clone(),
        signature: sig,
        types,
        blocks: Vec::new(),
        operations: Vec::with_capacity(source_count),
        origins: Vec::with_capacity(source_count),
        checks: Vec::new(),
        // Reserve from the existing scan, avoiding repeated copies in large callers.
        sites: Vec::with_capacity(site_capacity),
        locals: Vec::new(),
        operand_data: Vec::new(),
        call_argument_data: Vec::new(),
        literals: Vec::new(),
        drop_masks: vec![Box::new([])],
    };
    let mut blocks = std::mem::take(&mut scratch.blocks);
    blocks.clear();
    blocks.resize(source.blocks_ref().len(), None);
    let mut b = Builder {
        stream,
        source: verified,
        source_block: 0,
        admission: anvl_semantic::AdmissionBudget::new(
            anvl_semantic::AdmissionLimits::new(limits.work.max(1), limits.work.max(1), 64)
                .unwrap(),
        ),
        block_parameters,
        representations,
        ids,
        output,
        blocks,
        outcomes: HashMap::default(),
        panics: HashMap::default(),
        owned,
        discarded_drops: false,
        accesses: HashMap::default(),
        parameter_places: Vec::new(),
        parameter_addresses: Vec::new(),
        indexed: HashMap::default(),
        index_guards: HashMap::default(),
        limits,
        fuel: Fuel(limits.work),
        emitted: 0,
        current_origin: 0,
    };
    b.fuel.charge(max)?;
    // Create physical references for inout parameters; their SSA snapshots
    // remain ordinary values. CommitEntryInout becomes a write-through store.
    for i in 0..b.output.signature.parameters.len() {
        if b.output.signature.parameters[i].1 == ParameterMode::Inout {
            let kind = b.repr(i as u32)?;
            let address = b.reg(Ty::address(kind))?;
            b.parameter_addresses.push(address);
        }
    }
    b.parameter_places = source::parameter_places(source, reachable, &mut b.owned, &mut b.fuel)?;
    if !projection_calls.is_empty() {
        let aliases = source::exclusive_accesses(source, reachable, max, &mut b.fuel)?;
        b.indexed =
            source::projected::plan(source, reachable, &aliases, origin_offsets, &mut b.fuel)?
                .indexed;
        if stream && !b.indexed.is_empty() {
            return Err(Error::Unsupported("indexed stream access"));
        }
        let mut addresses = HashMap::default();
        for (token, binding) in aliases.into_iter().enumerate() {
            if let Some((root, origin)) = binding {
                let address = if let Some(address) = addresses.get(&origin) {
                    *address
                } else {
                    let address = b.reg(Ty::address(b.repr(root)?))?;
                    addresses.insert(origin, address);
                    address
                };
                b.accesses.insert(token as u32, address);
            }
        }
    }
    // Only calls with inout results need projections before CFG traversal.
    for ins in projection_calls {
        if let S::Checked {
            arguments,
            argument_modes,
            ..
        } = ins.operation()
        {
            let r = ins.results()[0].id().get();
            let mut values = Vec::new();
            for (arg, mode) in arguments.iter().zip(argument_modes) {
                if *mode == ParameterMode::Inout {
                    let kind = b.repr(arg.get())?;
                    values.push(b.reg(kind.ty())?);
                }
            }
            if !values.is_empty() {
                b.outcomes.insert(r, values);
            }
        } else {
            b.outcomes.insert(
                ins.results()[0].id().get(),
                ins.results().iter().skip(1).map(|r| r.id().get()).collect(),
            );
        }
    }
    let predecessors = &mut scratch.predecessors;
    predecessors.clear();
    predecessors.resize(source.blocks_ref().len(), 0);
    for block in source
        .blocks_ref()
        .iter()
        .filter(|block| reachable[block.id().get() as usize])
    {
        for edge in normal_edges(block.terminator()) {
            b.fuel.charge(1)?;
            predecessors[edge.target().get() as usize] += 1;
        }
    }
    let inline = &mut scratch.inline;
    inline.clear();
    inline.resize(source.blocks_ref().len(), false);
    for block in source
        .blocks_ref()
        .iter()
        .filter(|block| reachable[block.id().get() as usize])
    {
        if let T::Jump(edge) | T::CheckedSwitch { success: edge, .. } = block.terminator()
            && edge.target().get() > block.id().get()
            && predecessors[edge.target().get() as usize] == 1
        {
            inline[edge.target().get() as usize] = true;
        }
    }
    let mut ops = std::mem::take(&mut scratch.code);
    ops.current = 0;
    for head in source
        .blocks_ref()
        .iter()
        .filter(|block| reachable[block.id().get() as usize] && !inline[block.id().get() as usize])
    {
        let id = head.id().get();
        let mut current = id;
        let parameters = b.block_parameters[id as usize]
            .clone()
            .filter(|p| b.output.types[*p as usize].is_some())
            .collect::<Regs>();
        let parameters = b.operands(parameters)?;
        b.blocks[id as usize] = Some(Block {
            parameters,
            operations: 0..0,
            end: End::Return(0),
        });
        if id == 0 {
            for (ordinal, address) in b.parameter_addresses.iter().enumerate() {
                ops.push(Op::ParameterAddress {
                    result: *address,
                    ordinal: ordinal as u32,
                });
            }
        }
        let mut block = head;
        loop {
            let id = block.id().get();
            b.source_block = id;
            b.discarded_drops = false;
            let mut result_start = b.block_parameters[id as usize].end;
            for (i, ins) in block.instructions().iter().enumerate() {
                b.current_origin = origin_offsets[id as usize] + i as u32;
                if stream {
                    ops.current = b.current_origin;
                    ops.push(Op::Point {
                        block: id,
                        pos: i as u32,
                    });
                }
                b.instruction(ins, result_start, &mut current, &mut ops)?;
                result_start += ins.results().len() as u32;
            }
            if stream {
                ops.current = 0;
                ops.push(Op::Point {
                    block: id,
                    pos: block.instructions().len() as u32,
                });
            }
            if let T::Jump(edge) | T::CheckedSwitch { success: edge, .. } = block.terminator()
                && inline[edge.target().get() as usize]
            {
                let target = &source.blocks_ref()[edge.target().get() as usize];
                let values = b.edge_values(edge)?;
                ops.current = 0;
                for (result, value) in b.block_parameters[target.id().get() as usize]
                    .clone()
                    .filter(|p| b.output.types[*p as usize].is_some())
                    .zip(values)
                {
                    ops.push(Op::Copy {
                        result,
                        source: value,
                    });
                }
                block = target;
            } else {
                let end = b.terminator(block.terminator(), &mut current, &mut ops)?;
                b.finish(current, &mut ops, end)?;
                break;
            }
        }
    }
    // Each normal return reaches its explicit storage epilogue. Panic exits do not.
    if !b.output.locals.is_empty() {
        let returns = b
            .blocks
            .iter()
            .enumerate()
            .filter_map(|(i, block)| match block.as_ref()?.end {
                End::Return(value) => Some((i, value)),
                _ => None,
            })
            .collect::<Vec<_>>();
        for (index, value) in returns {
            let epilogue = b.block()?;
            b.blocks[index].as_mut().unwrap().end = End::Jump(Edge {
                target: epilogue,
                arguments: Operands::default(),
            });
            ops.current = 0;
            for slot in (0..b.output.locals.len()).rev() {
                ops.push(Op::Release { slot: slot as u32 });
            }
            b.finish(epilogue, &mut ops, End::Return(value))?;
        }
    }
    let remap = &mut scratch.remap;
    remap.clear();
    remap.resize(b.blocks.len(), None);
    let mut next = 0;
    for (i, block) in b.blocks.iter().enumerate() {
        if block.is_some() {
            remap[i] = Some(next);
            next += 1;
        }
    }
    b.output.blocks.reserve_exact(next as usize);
    for mut block in b.blocks.drain(..).flatten() {
        let rewrite = |e: &mut Edge| -> Result<(), Error> {
            e.target = remap
                .get(e.target as usize)
                .and_then(|v| *v)
                .ok_or(Error::Invalid("discarded target"))?;
            Ok(())
        };
        match &mut block.end {
            End::Jump(e) => rewrite(e)?,
            End::Branch { yes, no, .. } | End::Guard { yes, no, .. } => {
                rewrite(yes)?;
                rewrite(no)?;
            }
            _ => {}
        }
        b.output.blocks.push(block);
    }
    scratch.block_parameters = b.block_parameters;
    scratch.blocks = b.blocks;
    scratch.code = ops;
    Ok((b.output, limits.work - b.fuel.0))
}

impl Builder<'_> {
    fn repr(&self, r: Reg) -> Result<Repr, Error> {
        self.output
            .types
            .get(r as usize)
            .copied()
            .flatten()
            .and_then(Ty::value)
            .ok_or(Error::Unsupported("non-value representation"))
    }

    fn operands(&mut self, values: impl IntoIterator<Item = Reg>) -> Result<Operands, Error> {
        let start =
            u32::try_from(self.output.operand_data.len()).map_err(|_| Error::Limit("operands"))?;
        for value in values {
            self.fuel.charge(1)?;
            self.output.operand_data.push(value);
        }
        let end =
            u32::try_from(self.output.operand_data.len()).map_err(|_| Error::Limit("operands"))?;
        Ok(Operands {
            start,
            count: end - start,
        })
    }
    fn kind(&self, r: Reg) -> Result<ScalarType, Error> {
        self.repr(r)?
            .scalar_kind()
            .ok_or(Error::Unsupported("non-scalar value"))
    }
    fn reg(&mut self, ty: Ty) -> Result<Reg, Error> {
        self.fuel.charge(1)?;
        if self.output.types.len() >= self.limits.values {
            return Err(Error::Limit("values"));
        }
        let r = self.output.types.len() as u32;
        self.output.types.push(Some(ty));
        Ok(r)
    }
    fn block(&mut self) -> Result<BlockId, Error> {
        self.fuel.charge(1)?;
        if self.blocks.len() >= self.limits.blocks {
            return Err(Error::Limit("blocks"));
        }
        let id = self.blocks.len() as u32;
        self.blocks.push(Some(Block {
            parameters: Operands::default(),
            operations: 0..0,
            end: End::Return(0),
        }));
        Ok(id)
    }
    fn finish(&mut self, id: u32, code: &mut Code, end: End) -> Result<(), Error> {
        self.fuel.charge(code.operations.len() + 1)?;
        self.emitted = self
            .emitted
            .checked_add(code.operations.len() + 1)
            .ok_or(Error::Limit("instructions"))?;
        if self.emitted > self.limits.instructions {
            return Err(Error::Limit("instructions"));
        }
        let b = self
            .blocks
            .get_mut(id as usize)
            .and_then(Option::as_mut)
            .ok_or(Error::Invalid("block"))?;
        let start = self.output.operations.len();
        self.output.operations.append(&mut code.operations);
        self.output.origins.append(&mut code.origins);
        b.operations = start..self.output.operations.len();
        b.end = end;
        Ok(())
    }
    fn site(
        &mut self,
        ins: &anvl_ssa::Instruction,
        payload: Option<PanicPayload>,
    ) -> Result<u32, Error> {
        let node = ins
            .semantic_subject()
            .ok_or(Error::Invalid("missing source subject"))?;
        if node.owner() != &self.output.subject {
            return Err(Error::Invalid("source subject owner"));
        }
        let id = self.output.sites.len() as u32;
        self.output.sites.push(Site {
            origin: self.current_origin,
            node: node.structural_ordinal(),
            payload,
            provenance: ins.report_provenance(),
        });
        Ok(id)
    }
    fn guard(
        &mut self,
        predicate: Predicate,
        payload: PanicPayload,
        ins: &anvl_ssa::Instruction,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<CheckId, Error> {
        let site = self.site(ins, Some(payload.clone()))?;
        let check = self.output.checks.len() as u32;
        self.output.checks.push(Check { predicate, site });
        let yes = self.block()?;
        let no = self.block()?;
        self.finish(no, &mut Code::default(), End::Panic { site, text: None })?;
        self.finish(
            *current,
            ops,
            End::Guard {
                check,
                yes: Edge {
                    target: yes,
                    arguments: Operands::default(),
                },
                no: Edge {
                    target: no,
                    arguments: Operands::default(),
                },
            },
        )?;
        *current = yes;
        Ok(check)
    }
    fn primitive(
        &mut self,
        r: Reg,
        primitive: Primitive,
        args: Ids,
        ins: &anvl_ssa::Instruction,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        let mut guards = Ids::default();
        let kind = args
            .first()
            .map(|r| self.kind(*r))
            .transpose()?
            .unwrap_or(ScalarType::Unit);
        let mut add = |this: &mut Self, predicate, payload| -> Result<(), Error> {
            guards.push(this.guard(predicate, payload, ins, current, ops)?)?;
            Ok(())
        };
        match &primitive {
            Primitive::Binary(op) if kind.integer() => match op {
                B::Add | B::Subtract | B::Multiply => add(
                    self,
                    Predicate::BinaryFits {
                        operation: *op,
                        left: args[0],
                        right: args[1],
                    },
                    PanicPayload::Overflow,
                )?,
                B::Divide | B::Remainder => {
                    add(
                        self,
                        Predicate::Nonzero(args[1]),
                        PanicPayload::DivideByZero,
                    )?;
                    if kind.signed() {
                        add(
                            self,
                            Predicate::DivisionFits {
                                left: args[0],
                                right: args[1],
                            },
                            PanicPayload::Overflow,
                        )?;
                    }
                }
                B::ShiftLeft | B::ShiftRight => add(
                    self,
                    Predicate::ShiftFits {
                        value: args[0],
                        count: args[1],
                    },
                    PanicPayload::InvalidShift,
                )?,
                _ => {}
            },
            Primitive::Unary(anvl_runtime::UnaryOperator::Negate) if kind.signed() => add(
                self,
                Predicate::NegationFits(args[0]),
                PanicPayload::Overflow,
            )?,
            Primitive::Convert { target, policy, .. }
                if target.integer()
                    && !matches!(
                        policy,
                        ConversionPolicy::Wrapping | ConversionPolicy::Saturating
                    ) =>
            {
                add(
                    self,
                    Predicate::ConversionFits {
                        source: args[0],
                        target: *target,
                        policy: *policy,
                    },
                    PanicPayload::Overflow,
                )?
            }
            _ => {}
        }
        let float = self.kind(r)?.float();
        let out = if float {
            self.reg(Ty::scalar(self.kind(r)?))?
        } else {
            r
        };
        ops.push(Op::Primitive {
            result: out,
            primitive,
            arguments: args,
            guards,
        });
        if float {
            ops.push(Op::CanonicalNaN {
                result: r,
                source: out,
            });
        }
        Ok(())
    }
    fn edge_values(&mut self, e: &anvl_ssa::Edge) -> Result<Regs, Error> {
        e.arguments()
            .iter()
            .zip(self.block_parameters[e.target().get() as usize].clone())
            .filter(|(_, p)| self.output.types[*p as usize].is_some())
            .map(|(a, _)| match a {
                EdgeArgument::Value(v) => Ok(v.get()),
                EdgeArgument::CheckedSuccess(v) => Ok(v.get()),
                EdgeArgument::CheckedSuccessAt { outcome, index: 0 } => Ok(outcome.get()),
                EdgeArgument::CheckedSuccessAt { outcome, index } => self
                    .outcomes
                    .get(&outcome.get())
                    .and_then(|v| v.get(*index as usize - 1))
                    .copied()
                    .ok_or(Error::Invalid("call projection")),
                _ => Err(Error::Invalid("panic result in normal edge")),
            })
            .collect::<Result<Regs, _>>()
    }
    fn edge(&mut self, e: &anvl_ssa::Edge) -> Result<Edge, Error> {
        let args = self.edge_values(e)?;
        Ok(Edge {
            target: e.target().get(),
            arguments: self.operands(args)?,
        })
    }
    fn instruction(
        &mut self,
        ins: &anvl_ssa::Instruction,
        result_start: Reg,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        self.fuel.charge(1)?;
        ops.current = self.current_origin;
        let r = (!ins.results().is_empty()).then_some(result_start);
        match ins.operation() {
            S::Constant(c) => {
                let r = r.ok_or(Error::Invalid("constant"))?;
                let bits = match c {
                    Constant::Unit => 0,
                    Constant::Bool(v) => u128::from(*v),
                    Constant::Signed { value, .. } => *value as u128 & self.kind(r)?.mask(),
                    Constant::Unsigned { value, .. } | Constant::Usize { value, .. } => *value,
                    Constant::Float32(v) => u128::from(*v),
                    Constant::Float64(v) => u128::from(*v),
                    Constant::Character(v) => u128::from(u32::from(*v)),
                    Constant::Text(text) => {
                        let literal = u32::try_from(self.output.literals.len())
                            .map_err(|_| Error::Limit("text literals"))?;
                        self.output.literals.push(text.clone());
                        ops.push(Op::TextLiteral { result: r, literal });
                        return Ok(());
                    }
                    Constant::Function { definition, .. } => {
                        let function = *self
                            .ids
                            .get(definition)
                            .ok_or(Error::Invalid("function value target"))?;
                        ops.push(Op::Function {
                            result: r,
                            function,
                        });
                        return Ok(());
                    }
                };
                ops.push(Op::constant(r, bits));
            }
            S::Copy { value } | S::Move { value } if self.accesses.contains_key(&value.get()) => {}
            S::Copy { value } | S::Move { value } => {
                let r = r.ok_or(Error::Invalid("copy"))?;
                let _ = self.repr(value.get())?;
                ops.push(Op::Copy {
                    result: r,
                    source: value.get(),
                });
            }
            S::Drop { value } if !self.discarded_drops && self.owned[value.get() as usize] => {
                self.drop_value(value.get(), &[], ops)?
            }
            S::Drop { .. } => {}
            S::EndAccess { .. } => {}
            S::BeginAccess { root, mode } => {
                if *mode == anvl_ssa::AccessMode::Read {
                    return Ok(());
                }
                let kind = self.repr(root.get())?;
                let token = r.ok_or(Error::Invalid("access token"))?;
                let address = if let Some(address) = self.accesses.get(&token) {
                    *address
                } else {
                    self.reg(Ty::address(kind))?
                };
                if let Some(&(ordinal, index, origin)) = self.indexed.get(&self.current_origin) {
                    let base = *self
                        .parameter_addresses
                        .get(ordinal as usize)
                        .ok_or(Error::Invalid("inout ordinal"))?;
                    let guard = *self
                        .index_guards
                        .get(&origin)
                        .ok_or(Error::Unsupported("indexed loan before guard"))?;
                    ops.push(Op::IndexAddress {
                        result: address,
                        base,
                        index,
                        guard,
                    });
                } else if let Some(ordinal) = self
                    .parameter_places
                    .get(root.get() as usize)
                    .copied()
                    .flatten()
                {
                    ops.push(Op::ParameterAddress {
                        result: address,
                        ordinal,
                    });
                } else {
                    let slot = self.output.locals.len() as u32;
                    self.output.locals.push(kind);
                    ops.push(Op::LocalAddress {
                        result: address,
                        slot,
                        initial: root.get(),
                    });
                }
                self.accesses
                    .insert(r.ok_or(Error::Invalid("access token"))?, address);
            }
            S::CommitEntryInout { ordinal, value } => {
                let address = *self
                    .parameter_addresses
                    .get(*ordinal as usize)
                    .ok_or(Error::Invalid("inout ordinal"))?;
                ops.push(Op::Store {
                    address,
                    value: value.get(),
                });
            }
            S::MakePanic { payload, message } => {
                // D1 terminates before SSA cleanup; retain the explicit message.
                self.discarded_drops = true;
                let text = if payload.is_none() {
                    Some(message.ok_or(Error::Invalid("panic message"))?.get())
                } else {
                    None
                };
                let payload = payload
                    .clone()
                    .unwrap_or_else(|| PanicPayload::Explicit("".into()));
                let site = self.site(ins, Some(payload))?;
                self.panics
                    .insert(r.ok_or(Error::Invalid("panic result"))?, (site, text));
            }
            S::Allocate {
                operation,
                arguments,
                ..
            } => self.allocate(
                r.ok_or(Error::Invalid("allocation result"))?,
                *operation,
                arguments,
                current,
                ops,
            )?,
            S::Pure {
                operation,
                arguments,
                ..
            } => self.pure(
                r.ok_or(Error::Invalid("pure result"))?,
                operation,
                arguments,
                ins,
                current,
                ops,
            )?,
            S::Checked {
                operation,
                arguments,
                argument_modes,
                access_tokens,
                ..
            } => {
                let r = r.ok_or(Error::Invalid("checked result"))?;
                match operation {
                    C::Binary(op) => self.binary(r, *op, arguments, ins, current, ops)?,
                    C::Unary(op) => self.primitive(
                        r,
                        Primitive::Unary(*op),
                        Ids::new(arguments.iter().map(|v| v.get()))?,
                        ins,
                        current,
                        ops,
                    )?,
                    C::Convert(c) => self.conversion(r, c, arguments, ins, current, ops)?,
                    C::Assert | C::Contract { .. } => {
                        let payload = match operation {
                            C::Assert => PanicPayload::AssertionFailed,
                            C::Contract { phase, ordinal } => PanicPayload::ContractViolation {
                                phase: *phase,
                                ordinal: *ordinal,
                            },
                            _ => unreachable!(),
                        };
                        self.guard(
                            Predicate::True(arguments[0].get()),
                            payload,
                            ins,
                            current,
                            ops,
                        )?;
                        ops.push(Op::constant(r, 0));
                    }
                    C::Call { callee, .. } => self.call(
                        r,
                        Callee::Direct(*self.ids.get(callee).ok_or(Error::Invalid("call target"))?),
                        arguments,
                        argument_modes,
                        access_tokens,
                        ins,
                        ops,
                    )?,
                    C::IndirectCall { .. } => self.call(
                        r,
                        Callee::Indirect(arguments[0].get()),
                        &arguments[1..],
                        &argument_modes[1..],
                        &access_tokens[1..],
                        ins,
                        ops,
                    )?,
                    C::Bounds | C::ArrayUpdate => {
                        let path = [anvl_ssa::ProjectionKind::Index];
                        self.place(
                            r,
                            arguments[0].get(),
                            &arguments[1..],
                            &path,
                            matches!(operation, C::ArrayUpdate),
                            ins,
                            current,
                            ops,
                        )?;
                    }
                    C::PlaceBounds { path } | C::PlaceUpdate { path } => self.place(
                        r,
                        arguments[0].get(),
                        &arguments[1..],
                        path,
                        matches!(operation, C::PlaceUpdate { .. }),
                        ins,
                        current,
                        ops,
                    )?,
                }
            }
            S::Call {
                callee,
                arguments,
                argument_modes,
                access_tokens,
                ..
            } => self.call(
                r.ok_or(Error::Invalid("call result"))?,
                Callee::Direct(*self.ids.get(callee).ok_or(Error::Invalid("call target"))?),
                arguments,
                argument_modes,
                access_tokens,
                ins,
                ops,
            )?,
            S::IndirectCall {
                arguments,
                argument_modes,
                access_tokens,
                ..
            } => self.call(
                r.ok_or(Error::Invalid("indirect result"))?,
                Callee::Indirect(arguments[0].get()),
                &arguments[1..],
                &argument_modes[1..],
                &access_tokens[1..],
                ins,
                ops,
            )?,
            S::UnpackPattern { value, paths } => {
                for (index, path) in paths.iter().enumerate() {
                    self.project_path(
                        result_start + index as u32,
                        value.get(),
                        path,
                        current,
                        ops,
                    )?;
                }
                if self.owned[value.get() as usize] && !paths.iter().any(|p| p.is_empty()) {
                    self.drop_value(value.get(), paths, ops)?;
                }
            }
            S::HostCall {
                capability,
                operation,
                arguments,
                effect: anvl_type::Effect::Io,
                ..
            } if self.stream && capability.as_ref() == "log-stream-0.1" => {
                let op = match operation.as_ref() {
                    "read_chunk" => 1,
                    "write_chunk" => 2,
                    "flush" => 3,
                    _ => return Err(Error::Unsupported("stream operation")),
                };
                let args = self.operands(arguments.iter().map(|v| v.get()))?;
                let site =
                    (u64::from(self.output.source_index) << 32) | u64::from(self.source_block);
                ops.push(Op::Stream {
                    site,
                    op,
                    args,
                    result: r.ok_or(Error::Invalid("stream result"))?,
                });
            }
            _ => return Err(Error::Unsupported("representation family")),
        }
        Ok(())
    }
    fn allocation_error(&mut self, ty: Repr, name: &str, ops: &mut Code) -> Result<Reg, Error> {
        let id = ty
            .aggregate_id()
            .ok_or(Error::Invalid("allocation Result"))?;
        let schema = self.representations.layouts[id as usize]
            .enum_schema
            .as_ref()
            .ok_or(Error::Invalid("allocation Result"))?;
        let error_tag = schema
            .variants
            .iter()
            .position(|v| v.name.as_ref() == "Err")
            .ok_or(Error::Invalid("allocation Err"))? as u32;
        let error_ty = schema.variants[error_tag as usize]
            .payload
            .ok_or(Error::Invalid("allocation error type"))?;
        let error_id = error_ty
            .aggregate_id()
            .ok_or(Error::Invalid("AllocError"))?;
        let error_schema = self.representations.layouts[error_id as usize]
            .enum_schema
            .as_ref()
            .ok_or(Error::Invalid("AllocError"))?;
        let ordinal = error_schema
            .variants
            .iter()
            .position(|v| v.name.as_ref() == name && v.payload.is_none())
            .ok_or(Error::Invalid("AllocError tag"))? as u32;
        let error = self.reg(error_ty)?;
        ops.push(Op::Variant {
            result: error,
            ordinal,
            payload: None,
        });
        let result = self.reg(ty)?;
        ops.push(Op::Variant {
            result,
            ordinal: error_tag,
            payload: Some(error),
        });
        Ok(result)
    }
    fn allocate(
        &mut self,
        r: Reg,
        operation: anvl_runtime::AllocationOperation,
        args: &[ValueId],
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        use anvl_runtime::AllocationOperation as A;
        let ty = self.repr(r)?;
        let slice = operation == A::TextSlice;
        // The case that holds the value, and the one of a slice without a range.
        let (heap_ty, success, absent) = if operation.is_fallible() || slice {
            let id = ty
                .aggregate_id()
                .ok_or(Error::Invalid("allocation Result"))?;
            let schema = self.representations.layouts[id as usize]
                .enum_schema
                .as_ref()
                .ok_or(Error::Invalid("allocation Result"))?;
            let tag = |name| {
                let mut cases = schema.variants.iter();
                let tag = cases.position(|v| v.name.as_ref() == name);
                tag.ok_or(Error::Invalid("allocation result"))
            };
            let success = tag(if slice { "Some" } else { "Ok" })?;
            let absent = if slice {
                Some(tag("None")? as u32)
            } else {
                None
            };
            (
                schema.variants[success]
                    .payload
                    .ok_or(Error::Invalid("allocation Ok payload"))?,
                Some(success as u32),
                absent,
            )
        } else {
            (ty, None, None)
        };
        let join = self.block()?;
        let parameters = self.operands([r])?;
        self.blocks[join as usize].as_mut().unwrap().parameters = parameters;
        let is_box = matches!(operation, A::Box | A::TryBox);
        let right = if matches!(operation, A::TextConcat | A::TryTextConcat) {
            Some(args[1].get())
        } else {
            None
        };
        let extent = if is_box {
            self.scalar_literal(ScalarType::Usize, 1, ops)?
        } else {
            let wide = self.reg(Ty::scalar(ScalarType::Unsigned(128)))?;
            ops.push(if slice {
                Op::SliceExtent {
                    result: wide,
                    source: args[0].get(),
                    start: args[1].get(),
                    end: args[2].get(),
                }
            } else {
                Op::TextExtent {
                    result: wide,
                    left: args[0].get(),
                    right,
                }
            });
            let fits = self.reg(Ty::scalar(ScalarType::Bool))?;
            ops.push(Op::FitsConversion {
                result: fits,
                source: wide,
                target: ScalarType::Usize,
            });
            let yes = self.block()?;
            let no = self.block()?;
            self.finish(
                *current,
                ops,
                End::Branch {
                    condition: fits,
                    yes: Edge {
                        target: yes,
                        arguments: Operands::default(),
                    },
                    no: Edge {
                        target: no,
                        arguments: Operands::default(),
                    },
                },
            )?;
            if operation.is_fallible() || slice {
                let error = if let Some(ordinal) = absent {
                    // There is no such range, so nothing is requested.
                    let result = self.reg(ty)?;
                    ops.push(Op::Variant {
                        result,
                        ordinal,
                        payload: None,
                    });
                    result
                } else {
                    self.allocation_error(ty, "CapacityOverflow", ops)?
                };
                let arguments = self.operands([error])?;
                self.finish(
                    no,
                    ops,
                    End::Jump(Edge {
                        target: join,
                        arguments,
                    }),
                )?;
            } else {
                self.finish(no, ops, End::Abort)?;
            }
            *current = yes;
            let extent = self.reg(Ty::scalar(ScalarType::Usize))?;
            ops.push(Op::CheckedCast {
                result: extent,
                source: wide,
                target: ScalarType::Usize,
                guard: fits,
            });
            extent
        };
        let receipt = self.reg(Ty::scalar(ScalarType::Unsigned(128)))?;
        ops.push(Op::Request {
            result: receipt,
            operation,
            extent,
        });
        let guard = self.reg(Ty::scalar(ScalarType::Bool))?;
        ops.push(Op::Succeeded {
            result: guard,
            receipt,
        });
        let yes = self.block()?;
        let no = self.block()?;
        self.finish(
            *current,
            ops,
            End::Branch {
                condition: guard,
                yes: Edge {
                    target: yes,
                    arguments: Operands::default(),
                },
                no: Edge {
                    target: no,
                    arguments: Operands::default(),
                },
            },
        )?;
        if operation.is_fallible() {
            if is_box {
                self.drop_value(args[0].get(), &[], ops)?;
            }
            let error = self.allocation_error(ty, "OutOfMemory", ops)?;
            let arguments = self.operands([error])?;
            self.finish(
                no,
                ops,
                End::Jump(Edge {
                    target: join,
                    arguments,
                }),
            )?;
        } else {
            self.finish(no, ops, End::Abort)?;
        }
        *current = yes;
        let value = self.reg(heap_ty)?;
        if is_box {
            ops.push(Op::NewBox {
                result: value,
                initial: args[0].get(),
                receipt,
                guard,
            });
        } else if slice {
            ops.push(Op::NewSlice {
                result: value,
                source: args[0].get(),
                start: args[1].get(),
                extent,
                receipt,
                guard,
            });
        } else {
            ops.push(Op::NewText {
                result: value,
                left: args[0].get(),
                right,
                receipt,
                guard,
            });
        }
        let value = if let Some(ordinal) = success {
            let result = self.reg(ty)?;
            ops.push(Op::Variant {
                result,
                ordinal,
                payload: Some(value),
            });
            result
        } else {
            value
        };
        let arguments = self.operands([value])?;
        self.finish(
            *current,
            ops,
            End::Jump(Edge {
                target: join,
                arguments,
            }),
        )?;
        *current = join;
        Ok(())
    }
    fn drop_value(
        &mut self,
        value: Reg,
        keep: &[Box<[anvl_ssa::PatternStep]>],
        ops: &mut Code,
    ) -> Result<(), Error> {
        if !self.repr(value)?.needs_drop(&self.representations.layouts) {
            return Ok(());
        }
        let mask = if keep.is_empty() {
            0
        } else {
            let index = u32::try_from(self.output.drop_masks.len())
                .map_err(|_| Error::Limit("drop masks"))?;
            self.output
                .drop_masks
                .push(keep.to_vec().into_boxed_slice());
            index
        };
        ops.push(Op::Drop { value, keep: mask });
        Ok(())
    }
    fn scalar_literal(
        &mut self,
        kind: ScalarType,
        bits: u128,
        ops: &mut Code,
    ) -> Result<Reg, Error> {
        let result = self.reg(Ty::scalar(kind))?;
        ops.push(Op::constant(result, bits));
        Ok(result)
    }
    fn project(&mut self, base: Reg, field: u32, ops: &mut Code) -> Result<Reg, Error> {
        let Some(id) = self.repr(base)?.aggregate_id() else {
            return Err(Error::Unsupported("projection family"));
        };
        let ty = self.representations.layouts[id as usize]
            .component(field as usize)
            .ok_or(Error::Invalid("field ordinal"))?
            .repr
            .ty();
        let result = self.reg(ty)?;
        ops.push(Op::Project {
            result,
            base,
            field,
        });
        Ok(result)
    }
    fn project_path(
        &mut self,
        result: Reg,
        mut base: Reg,
        path: &[anvl_ssa::PatternStep],
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        let original = base;
        for (index, step) in path.iter().enumerate() {
            if matches!(step, anvl_ssa::PatternStep::VariantPayload) {
                let before = self.admission.nodes_used();
                let (_, ordinal) = self
                    .source
                    .guarded_variant(
                        ValueId::new(original),
                        anvl_ssa::BlockId::new(self.source_block),
                        &path[..index],
                        &mut self.admission,
                    )
                    .map_err(|_| Error::Limit("payload proof"))?
                    .ok_or(Error::Invalid("source payload proof"))?;
                self.fuel.charge(self.admission.nodes_used() - before)?;
                base = self.payload(base, ordinal, current, ops)?;
                continue;
            }
            let field = match step {
                anvl_ssa::PatternStep::Tuple(i) | anvl_ssa::PatternStep::Field(i) => *i,
                _ => return Err(Error::Unsupported("enum pattern payload")),
            };
            base = self.project(base, field, ops)?;
        }
        ops.push(Op::Copy {
            result,
            source: base,
        });
        Ok(())
    }

    fn tag(&mut self, base: Reg, ops: &mut Code) -> Result<Reg, Error> {
        let result = self.reg(Ty::scalar(ScalarType::Unsigned(32)))?;
        ops.push(Op::ReadTag { result, base });
        Ok(result)
    }
    fn tag_is(&mut self, base: Reg, ordinal: u32, ops: &mut Code) -> Result<Reg, Error> {
        let tag = self.tag(base, ops)?;
        let literal = self.reg(Ty::scalar(ScalarType::Unsigned(32)))?;
        ops.push(Op::constant(literal, u128::from(ordinal)));
        let result = self.reg(Ty::scalar(ScalarType::Bool))?;
        ops.push(Op::Primitive {
            result,
            primitive: Primitive::Binary(B::Equal),
            arguments: Ids::two(tag, literal),
            guards: Ids::default(),
        });
        Ok(result)
    }
    fn payload(
        &mut self,
        base: Reg,
        ordinal: u32,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<Reg, Error> {
        let id = self
            .repr(base)?
            .aggregate_id()
            .ok_or(Error::Invalid("payload base"))?;
        let ty = self.representations.layouts[id as usize]
            .enum_schema
            .as_ref()
            .and_then(|s| s.variants.get(ordinal as usize))
            .and_then(|v| v.payload)
            .ok_or(Error::Invalid("payload ordinal"))?;
        let guard = self.tag_is(base, ordinal, ops)?;
        let yes = self.block()?;
        let no = self.block()?;
        self.finish(no, &mut Code::default(), End::Unreachable)?;
        self.finish(
            *current,
            ops,
            End::Branch {
                condition: guard,
                yes: Edge {
                    target: yes,
                    arguments: Operands::default(),
                },
                no: Edge {
                    target: no,
                    arguments: Operands::default(),
                },
            },
        )?;
        *current = yes;
        let result = self.reg(ty)?;
        ops.push(Op::Payload {
            result,
            base,
            ordinal,
            guard,
        });
        Ok(result)
    }
    fn and_then(
        &mut self,
        condition: Reg,
        current: &mut u32,
        ops: &mut Code,
        body: impl FnOnce(&mut Self, &mut u32, &mut Code) -> Result<Reg, Error>,
    ) -> Result<Reg, Error> {
        let result = self.reg(Ty::scalar(ScalarType::Bool))?;
        let join = self.block()?;
        let yes = self.block()?;
        let parameters = self.operands([result])?;
        self.blocks[join as usize].as_mut().unwrap().parameters = parameters;
        let no = self.reg(Ty::scalar(ScalarType::Bool))?;
        ops.push(Op::constant(no, 0));
        let arguments = self.operands([no])?;
        self.finish(
            *current,
            ops,
            End::Branch {
                condition,
                yes: Edge {
                    target: yes,
                    arguments: Operands::default(),
                },
                no: Edge {
                    target: join,
                    arguments,
                },
            },
        )?;
        *current = yes;
        let value = body(self, current, ops)?;
        let arguments = self.operands([value])?;
        self.finish(
            *current,
            ops,
            End::Jump(Edge {
                target: join,
                arguments,
            }),
        )?;
        *current = join;
        Ok(result)
    }
    fn pattern(
        &mut self,
        pattern: &anvl_ssa::PatternShape,
        base: Reg,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<Reg, Error> {
        use anvl_ssa::PatternShape as Pat;
        self.fuel.charge(1)?;
        if irrefutable(pattern) {
            let result = self.reg(Ty::scalar(ScalarType::Bool))?;
            ops.push(Op::constant(result, 1));
            return Ok(result);
        }
        match pattern {
            Pat::Wildcard => unreachable!(),
            Pat::Literal(value) => {
                let literal = self.pattern_literal(value, self.repr(base)?, ops)?;
                self.equal(base, literal, current, ops)
            }
            Pat::Variant {
                variant_ordinal,
                payload,
                ..
            } => {
                let condition = self.tag_is(base, *variant_ordinal, ops)?;
                if let Some(pattern) = payload {
                    self.and_then(condition, current, ops, |b, current, ops| {
                        let payload = b.payload(base, *variant_ordinal, current, ops)?;
                        b.pattern(pattern, payload, current, ops)
                    })
                } else {
                    Ok(condition)
                }
            }
            Pat::Tuple(fields) => {
                let mut condition = self.reg(Ty::scalar(ScalarType::Bool))?;
                ops.push(Op::constant(condition, 1));
                for (i, field) in fields.iter().enumerate() {
                    condition = self.and_then(condition, current, ops, |b, current, ops| {
                        let value = b.project(base, i as u32, ops)?;
                        b.pattern(field, value, current, ops)
                    })?;
                }
                Ok(condition)
            }
            Pat::Record { fields, .. } => {
                let mut condition = self.reg(Ty::scalar(ScalarType::Bool))?;
                ops.push(Op::constant(condition, 1));
                for (ordinal, field) in fields {
                    condition = self.and_then(condition, current, ops, |b, current, ops| {
                        let value = b.project(base, *ordinal, ops)?;
                        b.pattern(field, value, current, ops)
                    })?;
                }
                Ok(condition)
            }
        }
    }
    fn pattern_literal(
        &mut self,
        value: &anvl_ssa::PatternValue,
        ty: Repr,
        ops: &mut Code,
    ) -> Result<Reg, Error> {
        use anvl_ssa::PatternValue as V;
        self.fuel.charge(1)?;
        let result = self.reg(ty)?;
        let bits = match value {
            V::Text(text) => {
                let literal = u32::try_from(self.output.literals.len())
                    .map_err(|_| Error::Limit("text literals"))?;
                self.output.literals.push(text.clone());
                ops.push(Op::TextLiteral { result, literal });
                return Ok(result);
            }
            V::Unit => 0,
            V::Bool(b) => u128::from(*b),
            V::Character(c) => u128::from(u32::from(*c)),
            V::Signed { value, .. } => *value as u128 & self.kind(result)?.mask(),
            V::Unsigned { value, .. } | V::Usize { value, .. } => *value,
            V::Float32(b) => u128::from(*b),
            V::Float64(b) => u128::from(*b),
            V::Tuple(values) | V::Array(values) | V::Record { fields: values, .. } => {
                let id = ty
                    .aggregate_id()
                    .ok_or(Error::Invalid("pattern aggregate"))?;
                let fields = self.representations.layouts[id as usize]
                    .components()
                    .collect::<Vec<_>>();
                let values = values
                    .iter()
                    .zip(fields)
                    .map(|(v, f)| self.pattern_literal(v, f.repr, ops))
                    .collect::<Result<Regs, _>>()?;
                ops.push(Op::Compose {
                    result,
                    fields: self.operands(values)?,
                });
                return Ok(result);
            }
            V::Variant {
                variant_ordinal,
                payload,
                ..
            } => {
                let id = ty.aggregate_id().ok_or(Error::Invalid("pattern enum"))?;
                let payload_ty = self.representations.layouts[id as usize]
                    .enum_schema
                    .as_ref()
                    .and_then(|s| s.variants.get(*variant_ordinal as usize))
                    .and_then(|v| v.payload);
                let payload = match (payload_ty, payload.as_deref()) {
                    (None, None) => None,
                    (Some(ty), Some(v)) => Some(self.pattern_literal(v, ty, ops)?),
                    _ => return Err(Error::Invalid("pattern payload")),
                };
                ops.push(Op::Variant {
                    result,
                    ordinal: *variant_ordinal,
                    payload,
                });
                return Ok(result);
            }
        };
        ops.push(Op::constant(result, bits));
        Ok(result)
    }
    fn equal_enum(
        &mut self,
        left: Reg,
        right: Reg,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<Reg, Error> {
        let id = self
            .repr(left)?
            .aggregate_id()
            .ok_or(Error::Invalid("enum equality"))?;
        let schema = self.representations.layouts[id as usize]
            .enum_schema
            .as_ref()
            .ok_or(Error::Invalid("enum equality"))?
            .clone();
        let a = self.tag(left, ops)?;
        let b = self.tag(right, ops)?;
        let same = self.reg(Ty::scalar(ScalarType::Bool))?;
        ops.push(Op::Primitive {
            result: same,
            primitive: Primitive::Binary(B::Equal),
            arguments: Ids::two(a, b),
            guards: Ids::default(),
        });
        self.and_then(same, current, ops, |b, current, ops| {
            let result = b.reg(Ty::scalar(ScalarType::Bool))?;
            let join = b.block()?;
            let parameters = b.operands([result])?;
            b.blocks[join as usize].as_mut().unwrap().parameters = parameters;
            for (ordinal, variant) in schema.variants.iter().enumerate() {
                let condition = b.tag_is(left, ordinal as u32, ops)?;
                let yes = b.block()?;
                let no = b.block()?;
                b.finish(
                    *current,
                    ops,
                    End::Branch {
                        condition,
                        yes: Edge {
                            target: yes,
                            arguments: Operands::default(),
                        },
                        no: Edge {
                            target: no,
                            arguments: Operands::default(),
                        },
                    },
                )?;
                *current = yes;
                let value = if variant.payload.is_some() {
                    let a = b.payload(left, ordinal as u32, current, ops)?;
                    let c = b.payload(right, ordinal as u32, current, ops)?;
                    b.equal(a, c, current, ops)?
                } else {
                    let r = b.reg(Ty::scalar(ScalarType::Bool))?;
                    ops.push(Op::constant(r, 1));
                    r
                };
                let arguments = b.operands([value])?;
                b.finish(
                    *current,
                    ops,
                    End::Jump(Edge {
                        target: join,
                        arguments,
                    }),
                )?;
                *current = no;
            }
            b.finish(*current, ops, End::Unreachable)?;
            *current = join;
            Ok(result)
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn place(
        &mut self,
        result: Reg,
        mut base: Reg,
        args: &[ValueId],
        path: &[anvl_ssa::ProjectionKind],
        update: bool,
        ins: &anvl_ssa::Instruction,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        let mut indices = args.iter();
        let mut parents = Vec::new();
        for step in path {
            self.fuel.charge(1)?;
            match step {
                anvl_ssa::ProjectionKind::Field(field) => {
                    let child = self.project(base, *field, ops)?;
                    parents.push((base, Some(*field), 0, 0));
                    base = child;
                }
                anvl_ssa::ProjectionKind::Index => {
                    let index = indices.next().ok_or(Error::Invalid("place index"))?.get();
                    let id = self
                        .repr(base)?
                        .aggregate_id()
                        .ok_or(Error::Invalid("array base"))?;
                    let array = self.representations.layouts[id as usize]
                        .array
                        .ok_or(Error::Invalid("array type"))?;
                    let guard = self.guard(
                        Predicate::InBounds {
                            index,
                            length: array.count as u64,
                        },
                        PanicPayload::Bounds,
                        ins,
                        current,
                        ops,
                    )?;
                    if !self.indexed.is_empty()
                        && matches!(
                            ins.operation(),
                            S::Checked {
                                operation: C::Bounds,
                                ..
                            }
                        )
                    {
                        self.index_guards.insert(self.current_origin, guard);
                    }
                    let child = self.reg(array.element)?;
                    ops.push(Op::Index {
                        result: child,
                        base,
                        index,
                        guard,
                    });
                    parents.push((base, None, index, guard));
                    base = child;
                }
            }
        }
        if update {
            let mut value = indices.next().ok_or(Error::Invalid("place RHS"))?.get();
            for (parent, field, index, guard) in parents.into_iter().rev() {
                let next = self.reg(self.repr(parent)?)?;
                if let Some(field) = field {
                    self.update(next, parent, value, &[field], ops)?;
                } else {
                    ops.push(Op::ArraySet {
                        result: next,
                        base: parent,
                        index,
                        value,
                        guard,
                    });
                }
                value = next;
            }
            ops.push(Op::Copy {
                result,
                source: value,
            });
        } else if self.repr(result)? == Repr::scalar(ScalarType::Unit) {
            ops.push(Op::constant(result, 0));
        } else {
            ops.push(Op::Copy {
                result,
                source: base,
            });
        }
        if indices.next().is_some() {
            return Err(Error::Invalid("place argument count"));
        }
        Ok(())
    }
    fn update(
        &mut self,
        result: Reg,
        base: Reg,
        rhs: Reg,
        path: &[u32],
        ops: &mut Code,
    ) -> Result<(), Error> {
        self.fuel.charge(1)?;
        let Some((field, tail)) = path.split_first() else {
            ops.push(Op::Copy {
                result,
                source: rhs,
            });
            return Ok(());
        };
        let Some(id) = self.repr(base)?.aggregate_id() else {
            return Err(Error::Invalid("update base"));
        };
        let count = self.representations.layouts[id as usize].component_count();
        let mut fields = Vec::with_capacity(count);
        for i in 0..count {
            let value = self.project(base, i as u32, ops)?;
            fields.push(if i == *field as usize {
                let updated = self.reg(self.repr(value)?.ty())?;
                self.update(updated, value, rhs, tail, ops)?;
                updated
            } else {
                value
            });
        }
        if *field as usize >= count {
            return Err(Error::Invalid("update field"));
        }
        let fields = self.operands(fields)?;
        ops.push(Op::Compose { result, fields });
        Ok(())
    }
    fn binary(
        &mut self,
        result: Reg,
        operation: B,
        args: &[ValueId],
        ins: &anvl_ssa::Instruction,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        if self.repr(args[0].get())?.scalar_kind().is_some() {
            return self.primitive(
                result,
                Primitive::Binary(operation),
                Ids::new(args.iter().map(|v| v.get()))?,
                ins,
                current,
                ops,
            );
        }
        if !matches!(operation, B::Equal | B::NotEqual) {
            return Err(Error::Unsupported("aggregate binary"));
        }
        let equal = self.equal(args[0].get(), args[1].get(), current, ops)?;
        ops.push(if operation == B::Equal {
            Op::Copy {
                result,
                source: equal,
            }
        } else {
            Op::Primitive {
                result,
                primitive: Primitive::Unary(anvl_runtime::UnaryOperator::LogicalNot),
                arguments: Ids::one(equal),
                guards: Ids::default(),
            }
        });
        Ok(())
    }
    fn equal(
        &mut self,
        left: Reg,
        right: Reg,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<Reg, Error> {
        self.fuel.charge(1)?;
        let result = self.reg(Ty::scalar(ScalarType::Bool))?;
        let Some(id) = self.repr(left)?.aggregate_id() else {
            ops.push(Op::Primitive {
                result,
                primitive: Primitive::Binary(B::Equal),
                arguments: Ids::two(left, right),
                guards: Ids::default(),
            });
            return Ok(result);
        };
        if self.representations.layouts[id as usize].callable.is_some() {
            return Err(Error::Invalid("function equality"));
        }
        if self.representations.layouts[id as usize]
            .box_element
            .is_some()
        {
            return Err(Error::Invalid("Box equality"));
        }
        if self.representations.layouts[id as usize].is_text {
            let result = self.reg(Ty::scalar(ScalarType::Bool))?;
            ops.push(Op::TextEqual {
                result,
                left,
                right,
            });
            return Ok(result);
        }
        if self.representations.layouts[id as usize]
            .enum_schema
            .is_some()
        {
            return self.equal_enum(left, right, current, ops);
        }
        let join = self.block()?;
        let parameters = self.operands([result])?;
        self.blocks[join as usize].as_mut().unwrap().parameters = parameters;
        let count = self.representations.layouts[id as usize].component_count();
        let false_value = self.reg(Ty::scalar(ScalarType::Bool))?;
        ops.push(Op::constant(false_value, 0));
        for i in 0..count {
            let a = self.project(left, i as u32, ops)?;
            let b = self.project(right, i as u32, ops)?;
            let condition = self.equal(a, b, current, ops)?;
            let next = self.block()?;
            let false_arguments = self.operands([false_value])?;
            self.finish(
                *current,
                ops,
                End::Branch {
                    condition,
                    yes: Edge {
                        target: next,
                        arguments: Operands::default(),
                    },
                    no: Edge {
                        target: join,
                        arguments: false_arguments,
                    },
                },
            )?;
            *current = next;
        }
        let yes = self.reg(Ty::scalar(ScalarType::Bool))?;
        ops.push(Op::constant(yes, 1));
        let arguments = self.operands([yes])?;
        self.finish(
            *current,
            ops,
            End::Jump(Edge {
                target: join,
                arguments,
            }),
        )?;
        *current = join;
        Ok(result)
    }
    fn conversion(
        &mut self,
        r: Reg,
        c: &anvl_runtime::NumericConversion,
        args: &[ValueId],
        ins: &anvl_ssa::Instruction,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        if c.policy == ConversionPolicy::Checked {
            return self.checked_option(
                r,
                args[0].get(),
                ScalarType::primitive(c.target)?,
                current,
                ops,
            );
        }
        self.primitive(
            r,
            Primitive::Convert {
                source: ScalarType::primitive(c.source)?,
                target: ScalarType::primitive(c.target)?,
                policy: c.policy,
            },
            Ids::new(args.iter().map(|v| v.get()))?,
            ins,
            current,
            ops,
        )
    }
    fn checked_option(
        &mut self,
        r: Reg,
        source: Reg,
        target: ScalarType,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        let id = self
            .repr(r)?
            .aggregate_id()
            .ok_or(Error::Invalid("checked result"))?;
        let schema = self.representations.layouts[id as usize]
            .enum_schema
            .as_ref()
            .ok_or(Error::Invalid("checked Option"))?;
        let some = schema
            .variants
            .iter()
            .position(|v| v.name.as_ref() == "Some" && v.payload == Some(Repr::scalar(target)))
            .ok_or(Error::Invalid("checked Some"))? as u32;
        let none = schema
            .variants
            .iter()
            .position(|v| v.name.as_ref() == "None" && v.payload.is_none())
            .ok_or(Error::Invalid("checked None"))? as u32;
        let condition = self.reg(Ty::scalar(ScalarType::Bool))?;
        ops.push(Op::FitsConversion {
            result: condition,
            source,
            target,
        });
        let yes = self.block()?;
        let no = self.block()?;
        let join = self.block()?;
        let parameters = self.operands([r])?;
        self.blocks[join as usize].as_mut().unwrap().parameters = parameters;
        self.finish(
            *current,
            ops,
            End::Branch {
                condition,
                yes: Edge {
                    target: yes,
                    arguments: Operands::default(),
                },
                no: Edge {
                    target: no,
                    arguments: Operands::default(),
                },
            },
        )?;
        let absent = self.reg(self.repr(r)?)?;
        ops.push(Op::Variant {
            result: absent,
            ordinal: none,
            payload: None,
        });
        let arguments = self.operands([absent])?;
        self.finish(
            no,
            ops,
            End::Jump(Edge {
                target: join,
                arguments,
            }),
        )?;
        let value = self.reg(Ty::scalar(target))?;
        ops.push(Op::CheckedCast {
            result: value,
            source,
            target,
            guard: condition,
        });
        let present = self.reg(self.repr(r)?)?;
        ops.push(Op::Variant {
            result: present,
            ordinal: some,
            payload: Some(value),
        });
        let arguments = self.operands([present])?;
        self.finish(
            yes,
            ops,
            End::Jump(Edge {
                target: join,
                arguments,
            }),
        )?;
        *current = join;
        Ok(())
    }
    fn pure(
        &mut self,
        r: Reg,
        p: &P,
        args: &[ValueId],
        ins: &anvl_ssa::Instruction,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        match p {
            P::FunctionView { .. } => {
                ops.push(Op::FunctionView {
                    result: r,
                    source: args[0].get(),
                });
                Ok(())
            }
            P::ArraySnapshot => {
                ops.push(Op::Copy {
                    result: r,
                    source: args[0].get(),
                });
                Ok(())
            }
            P::ArrayRepeat { .. } => {
                ops.push(Op::Repeat {
                    result: r,
                    seed: args[0].get(),
                });
                Ok(())
            }
            P::Contents => {
                ops.push(Op::Contents {
                    result: r,
                    boxed: args[0].get(),
                });
                Ok(())
            }
            P::Unbox => {
                ops.push(Op::Unbox {
                    result: r,
                    boxed: args[0].get(),
                });
                Ok(())
            }
            P::TextQuery { operation, .. } => match operation {
                anvl_runtime::TextQuery::ByteLen => {
                    ops.push(Op::TextLength {
                        result: r,
                        source: args[0].get(),
                        scalars: false,
                    });
                    Ok(())
                }
                anvl_runtime::TextQuery::ScalarCount => {
                    ops.push(Op::TextLength {
                        result: r,
                        source: args[0].get(),
                        scalars: true,
                    });
                    Ok(())
                }
                anvl_runtime::TextQuery::ScalarAt { .. } => {
                    let scalar = self.reg(Ty::scalar(ScalarType::Unsigned(32)))?;
                    ops.push(Op::TextScalar {
                        result: scalar,
                        source: args[0].get(),
                        index: args[1].get(),
                    });
                    self.checked_option(r, scalar, ScalarType::Char, current, ops)
                }
            },
            P::Binary(op) => self.binary(r, *op, args, ins, current, ops),
            P::Unary(op) => self.primitive(
                r,
                Primitive::Unary(*op),
                Ids::new(args.iter().map(|v| v.get()))?,
                ins,
                current,
                ops,
            ),
            P::Next => self.primitive(
                r,
                Primitive::Next,
                Ids::new([args[0].get()])?,
                ins,
                current,
                ops,
            ),
            P::Convert(c) => self.conversion(r, c, args, ins, current, ops),
            P::Tuple | P::Array => {
                self.fuel.charge(args.len())?;
                ops.push(Op::Compose {
                    result: r,
                    fields: self.operands(args.iter().map(|v| v.get()))?,
                });
                Ok(())
            }
            P::ConstructRecord { field_ordinals, .. } => {
                let Some(id) = self.repr(r)?.aggregate_id() else {
                    return Err(Error::Invalid("record result"));
                };
                let mut fields =
                    vec![None; self.representations.layouts[id as usize].component_count()];
                for (arg, ordinal) in args.iter().zip(field_ordinals) {
                    let slot = fields
                        .get_mut(*ordinal as usize)
                        .ok_or(Error::Invalid("record ordinal"))?;
                    if slot.replace(arg.get()).is_some() {
                        return Err(Error::Invalid("duplicate record field"));
                    }
                }
                let fields = fields
                    .into_iter()
                    .map(|r| r.ok_or(Error::Invalid("missing record field")))
                    .collect::<Result<Regs, _>>()?;
                let fields = self.operands(fields)?;
                ops.push(Op::Compose { result: r, fields });
                Ok(())
            }
            P::ProjectField { field_ordinal } => {
                ops.push(Op::Project {
                    result: r,
                    base: args[0].get(),
                    field: *field_ordinal,
                });
                Ok(())
            }
            P::PatternProject { path } | P::PatternBorrow { path } => {
                self.project_path(r, args[0].get(), path, current, ops)
            }
            P::ConstructVariant {
                variant_ordinal, ..
            } => {
                ops.push(Op::Variant {
                    result: r,
                    ordinal: *variant_ordinal,
                    payload: args.first().map(|v| v.get()),
                });
                Ok(())
            }
            P::PatternTest { pattern } => {
                let value = self.pattern(pattern, args[0].get(), current, ops)?;
                ops.push(Op::Copy {
                    result: r,
                    source: value,
                });
                Ok(())
            }
            P::MatchFailure => {
                ops.push(Op::Impossible { result: r });
                Ok(())
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn call(
        &mut self,
        r: Reg,
        function: Callee,
        args: &[ValueId],
        modes: &[ParameterMode],
        tokens: &[Option<ValueId>],
        ins: &anvl_ssa::Instruction,
        ops: &mut Code,
    ) -> Result<(), Error> {
        let mut arguments = SmallVec::<[Argument; 2]>::new();
        let mut inout = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            let kind = self.repr(arg.get())?;
            if modes.get(i) == Some(&ParameterMode::Inout) {
                let token = tokens
                    .get(i)
                    .and_then(|t| *t)
                    .ok_or(Error::Invalid("missing inout access"))?;
                let address = *self
                    .accesses
                    .get(&token.get())
                    .ok_or(Error::Invalid("inout address"))?;
                arguments.push(Argument {
                    value: address,
                    extension: Extension::None,
                });
                inout.push(address);
            } else {
                let value = if kind.wire(&self.representations.layouts) == WireClass::Address {
                    let address = self.reg(Ty::address(kind))?;
                    let slot = self.output.locals.len() as u32;
                    self.output.locals.push(kind);
                    ops.push(Op::LocalAddress {
                        result: address,
                        slot,
                        initial: arg.get(),
                    });
                    address
                } else {
                    arg.get()
                };
                arguments.push(Argument {
                    value,
                    extension: if value == arg.get() {
                        kind.extension()
                    } else {
                        Extension::None
                    },
                });
            }
        }
        let site = self.site(ins, None)?;
        let result_repr = self.repr(r)?;
        let return_slot = if result_repr.wire(&self.representations.layouts) == WireClass::Address {
            let slot = self.output.locals.len() as u32;
            self.output.locals.push(result_repr);
            std::num::NonZeroU32::new(slot + 1)
        } else {
            None
        };
        let start = u32::try_from(self.output.call_argument_data.len())
            .map_err(|_| Error::Limit("call arguments"))?;
        let count = u32::try_from(arguments.len()).map_err(|_| Error::Limit("call arguments"))?;
        self.fuel.charge(arguments.len())?;
        self.output.call_argument_data.extend(arguments);
        let arguments = Operands { start, count };
        ops.push(Op::Call {
            result: r,
            function,
            arguments,
            site,
            return_slot,
        });
        if !inout.is_empty() {
            let results = self
                .outcomes
                .get(&r)
                .ok_or(Error::Unsupported("infallible inout call"))?
                .clone();
            for (result, address) in results.into_iter().zip(inout) {
                ops.push(Op::Load { result, address });
            }
        }
        Ok(())
    }
    fn terminator(&mut self, t: &T, current: &mut u32, ops: &mut Code) -> Result<End, Error> {
        Ok(match t {
            T::Return(r) | T::ReturnWithInout { result: r, .. } => End::Return(r.get()),
            T::Jump(e) => End::Jump(self.edge(e)?),
            T::Branch {
                condition,
                then_edge,
                else_edge,
            } => End::Branch {
                condition: condition.get(),
                yes: self.edge(then_edge)?,
                no: self.edge(else_edge)?,
            },
            T::CheckedSwitch { success, .. } => End::Jump(self.edge(success)?),
            T::Panic(v) | T::PanicWithInout { info: v, .. } => {
                let (site, text) = *self
                    .panics
                    .get(&v.get())
                    .ok_or(Error::Invalid("panic metadata"))?;
                End::Panic { site, text }
            }
            T::Switch {
                scrutinee,
                cases,
                default,
            } => {
                for case in cases {
                    let k = self.kind(scrutinee.get())?;
                    let literal = self.reg(Ty::scalar(k))?;
                    let condition = self.reg(Ty::scalar(ScalarType::Bool))?;
                    ops.push(Op::constant(literal, case.value));
                    ops.push(Op::Primitive {
                        result: condition,
                        primitive: Primitive::Binary(B::Equal),
                        arguments: Ids::two(scrutinee.get(), literal),
                        guards: Ids::default(),
                    });
                    let next = self.block()?;
                    let yes = self.edge(&case.edge)?;
                    self.finish(
                        *current,
                        ops,
                        End::Branch {
                            condition,
                            yes,
                            no: Edge {
                                target: next,
                                arguments: Operands::default(),
                            },
                        },
                    )?;
                    *current = next;
                }
                End::Jump(self.edge(default)?)
            }
        })
    }
}

fn irrefutable(pattern: &anvl_ssa::PatternShape) -> bool {
    use anvl_ssa::PatternShape;
    match pattern {
        PatternShape::Wildcard => true,
        PatternShape::Tuple(fields) => fields.iter().all(irrefutable),
        PatternShape::Record { fields, .. } => fields.iter().all(|(_, p)| irrefutable(p)),
        _ => false,
    }
}
