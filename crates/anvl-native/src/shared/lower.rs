use super::source::normal_edges;
use super::*;
use anvl_runtime::{BinaryOperator as B, TargetPointerWidth};
use anvl_ssa::{
    CheckedOperation as C, Constant, EdgeArgument, Operation as S, PureOperation as P, SsaType,
    Terminator as T, ValueId, VerifiedFunction, VerifiedProgram,
};
use anvl_type::CanonicalType;
use std::{
    collections::{HashMap, VecDeque},
    num::NonZeroUsize,
};

fn scalar_type(ty: &SsaType) -> Result<ScalarType, Error> {
    match ty {
        SsaType::Language(CanonicalType::Primitive(p)) => ScalarType::primitive(*p),
        SsaType::Checked(inner) => scalar_type(inner),
        SsaType::CheckedCall { result, .. } => scalar_type(result),
        _ => Err(Error::Unsupported("non-scalar type")),
    }
}

pub(super) fn signature(f: &anvl_ssa::Function) -> Result<Signature, Error> {
    let s = f.signature();
    Ok(Signature {
        parameters: s
            .parameters()
            .iter()
            .enumerate()
            .map(|(i, t)| {
                Ok((
                    scalar_type(t)?,
                    s.parameter_modes()
                        .get(i)
                        .copied()
                        .unwrap_or(ParameterMode::Read),
                ))
            })
            .collect::<Result<_, Error>>()?,
        result: scalar_type(s.result())?,
    })
}

/// Only verified SSA and a closed target descriptor enter this pass.
pub fn lower(
    source: &VerifiedProgram,
    target: Target,
    limits: Limits,
    workers: NonZeroUsize,
) -> Result<LoweredProgram, Error> {
    if source.target_pointer_width() != TargetPointerWidth::W64 {
        return Err(Error::Unsupported("target width"));
    }
    if source.functions().len() > limits.functions {
        return Err(Error::Limit("functions"));
    }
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
    let mut pending = vec![entry];
    let mut fuel = Fuel(limits.work);
    while let Some(index) = pending.pop() {
        if active[index] {
            continue;
        }
        active[index] = true;
        for block in source.functions()[index].function().blocks_ref() {
            fuel.charge(1 + block.instructions().len())?;
            for instruction in block.instructions() {
                let callee = match instruction.operation() {
                    S::Call { callee, .. }
                    | S::Checked {
                        operation: C::Call { callee, .. },
                        ..
                    } => Some(callee),
                    _ => None,
                };
                if let Some(callee) = callee {
                    pending.push(*by_subject.get(callee).ok_or(Error::Invalid("callee"))?);
                }
            }
        }
    }
    let jobs = source
        .functions()
        .iter()
        .enumerate()
        .filter(|(i, _)| active[*i])
        .map(|(_, f)| f)
        .collect::<Vec<_>>();
    let ids = jobs
        .iter()
        .enumerate()
        .map(|(i, f)| (f.function().subject(), i as u32))
        .collect::<HashMap<_, _>>();
    let mut functions = Vec::with_capacity(jobs.len());
    anvl_type::parallel::for_each_ordered(
        &jobs,
        workers,
        |_, f| lower_function(f, &ids, limits),
        |_, result| {
            let (function, work) = result?;
            fuel.charge(work)?;
            functions.push(function);
            Ok::<_, Error>(())
        },
    )?;
    Ok(LoweredProgram {
        target,
        entry: *ids.get(source.entry()).ok_or(Error::Invalid("entry"))?,
        functions,
    })
}

struct Builder<'a> {
    source: &'a anvl_ssa::Function,
    ids: &'a HashMap<&'a DigestDescriptor, u32>,
    output: Function,
    blocks: Vec<Option<Block>>,
    outcomes: HashMap<u32, Vec<Reg>>,
    text: HashMap<u32, Box<str>>,
    panics: HashMap<u32, u32>,
    accesses: HashMap<u32, Reg>,
    parameter_places: Vec<Option<u32>>,
    parameter_addresses: Vec<Reg>,
    limits: Limits,
    fuel: Fuel,
    emitted: usize,
}

#[derive(Default)]
struct Code {
    operations: Vec<Op>,
    origins: Vec<Origin>,
    current: Origin,
}
impl Code {
    fn push(&mut self, op: Op) {
        self.operations.push(op);
        self.origins.push(self.current);
    }
}

fn lower_function<'a>(
    verified: &'a VerifiedFunction,
    ids: &'a HashMap<&'a DigestDescriptor, u32>,
    limits: Limits,
) -> Result<(Function, usize), Error> {
    let source = verified.function();
    if source.blocks_ref().len() > limits.blocks {
        return Err(Error::Limit("blocks"));
    }
    let mut reachable = vec![false; source.blocks_ref().len()];
    let mut pending = VecDeque::from([0u32]);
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
    let max = source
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
    let sig = signature(source)?;
    let output = Function {
        subject: source.subject().clone(),
        signature: sig,
        types: vec![None; max],
        blocks: Vec::new(),
        operations: Vec::new(),
        origins: Vec::new(),
        checks: Vec::new(),
        sites: Vec::new(),
        locals: Vec::new(),
    };
    let mut b = Builder {
        source,
        ids,
        output,
        blocks: vec![None; source.blocks_ref().len()],
        outcomes: HashMap::new(),
        text: HashMap::new(),
        panics: HashMap::new(),
        accesses: HashMap::new(),
        parameter_places: Vec::new(),
        parameter_addresses: Vec::new(),
        limits,
        fuel: Fuel(limits.work),
        emitted: 0,
    };
    b.fuel.charge(max)?;
    for block in source
        .blocks_ref()
        .iter()
        .filter(|block| reachable[block.id().get() as usize])
    {
        for d in block
            .parameters()
            .iter()
            .chain(block.instructions().iter().flat_map(|i| i.results()))
        {
            if let Ok(kind) = scalar_type(d.ty()) {
                b.output.types[d.id().get() as usize] = Some(Ty::Scalar(kind));
            }
        }
    }
    b.text = source::static_text(source, &mut b.fuel)?;
    // Create physical references for inout parameters; their SSA snapshots
    // remain ordinary values. CommitEntryInout becomes a write-through store.
    let entry_parameters = &source.blocks_ref()[0].parameters();
    for (i, (_, mode)) in b.output.signature.parameters.clone().iter().enumerate() {
        if *mode == ParameterMode::Inout {
            let kind = b.kind(entry_parameters[i].id().get())?;
            let address = b.reg(Ty::Address(kind))?;
            b.parameter_addresses.push(address);
        }
    }
    b.parameter_places = source::parameter_places(source, &reachable, max, &mut b.fuel)?;
    // Predeclare multi-result call projections before visiting CFG blocks.
    for block in source
        .blocks_ref()
        .iter()
        .filter(|block| reachable[block.id().get() as usize])
    {
        for ins in block.instructions() {
            if let S::Checked {
                result_type,
                arguments,
                argument_modes,
                operation,
                ..
            } = ins.operation()
            {
                let r = ins.results()[0].id().get();
                let mut values = Vec::new();
                if matches!(operation, C::Call { .. }) {
                    for (arg, mode) in arguments.iter().zip(argument_modes) {
                        if *mode == ParameterMode::Inout {
                            let kind = b.kind(arg.get())?;
                            values.push(b.reg(Ty::Scalar(kind))?);
                        }
                    }
                } else {
                    let _ = scalar_type(result_type)?;
                }
                if !values.is_empty() {
                    b.outcomes.insert(r, values);
                }
            } else if matches!(ins.operation(), S::Call { .. }) && ins.results().len() > 1 {
                b.outcomes.insert(
                    ins.results()[0].id().get(),
                    ins.results().iter().skip(1).map(|r| r.id().get()).collect(),
                );
            }
        }
    }
    let mut ops = Code::default();
    for block in source
        .blocks_ref()
        .iter()
        .filter(|block| reachable[block.id().get() as usize])
    {
        let id = block.id().get();
        let mut current = id;
        let parameters = block
            .parameters()
            .iter()
            .filter(|p| b.output.types[p.id().get() as usize].is_some())
            .map(|p| p.id().get())
            .collect();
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
        for ins in block.instructions() {
            b.instruction(ins, &mut current, &mut ops)?;
        }
        let end = b.terminator(block.terminator(), &mut current, &mut ops)?;
        b.finish(current, &mut ops, end)?;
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
                arguments: vec![],
            });
            ops.current = Origin::default();
            for slot in (0..b.output.locals.len()).rev() {
                ops.push(Op::Release { slot: slot as u32 });
            }
            b.finish(epilogue, &mut ops, End::Return(value))?;
        }
    }
    let mut remap = vec![None; b.blocks.len()];
    let mut next = 0;
    for (i, block) in b.blocks.iter().enumerate() {
        if block.is_some() {
            remap[i] = Some(next);
            next += 1;
        }
    }
    b.output.blocks.reserve_exact(next as usize);
    for mut block in b.blocks.into_iter().flatten() {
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
    b.output.operations.shrink_to_fit();
    b.output.origins.shrink_to_fit();
    Ok((b.output, limits.work - b.fuel.0))
}

impl Builder<'_> {
    fn kind(&self, r: Reg) -> Result<ScalarType, Error> {
        match self.output.types.get(r as usize).copied().flatten() {
            Some(Ty::Scalar(k)) => Ok(k),
            _ => Err(Error::Unsupported("non-scalar value")),
        }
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
            parameters: vec![],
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
        self.finish(no, &mut Code::default(), End::Panic { site })?;
        self.finish(
            *current,
            ops,
            End::Guard {
                check,
                yes: Edge {
                    target: yes,
                    arguments: vec![],
                },
                no: Edge {
                    target: no,
                    arguments: vec![],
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
            self.reg(Ty::Scalar(self.kind(r)?))?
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
    fn edge(&self, e: &anvl_ssa::Edge) -> Result<Edge, Error> {
        let destination = &self.source.blocks_ref()[e.target().get() as usize];
        let args = e
            .arguments()
            .iter()
            .zip(destination.parameters())
            .filter(|(_, p)| self.output.types[p.id().get() as usize].is_some())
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
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Edge {
            target: e.target().get(),
            arguments: args,
        })
    }
    fn instruction(
        &mut self,
        ins: &anvl_ssa::Instruction,
        current: &mut u32,
        ops: &mut Code,
    ) -> Result<(), Error> {
        self.fuel.charge(1)?;
        ops.current = Origin::instruction(ins);
        let r = ins.results().first().map(|d| d.id().get());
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
                    Constant::Text(_) => return Ok(()),
                    Constant::Function { .. } => return Err(Error::Unsupported("function values")),
                };
                ops.push(Op::Constant { result: r, bits });
            }
            S::Copy { value } | S::Move { value } => {
                let r = r.ok_or(Error::Invalid("copy"))?;
                if !self.text.contains_key(&r) {
                    let _ = self.kind(value.get())?;
                    ops.push(Op::Copy {
                        result: r,
                        source: value.get(),
                    });
                }
            }
            S::Drop { value } => {
                if !self.text.contains_key(&value.get()) {
                    let _ = self.kind(value.get())?;
                }
            }
            S::EndAccess { .. } => {}
            S::BeginAccess { root, mode } => {
                if *mode == anvl_ssa::AccessMode::Read {
                    return Ok(());
                }
                let kind = self.kind(root.get())?;
                let address = self.reg(Ty::Address(kind))?;
                if let Some(ordinal) = self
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
                let payload = if let Some(p) = payload {
                    p.clone()
                } else {
                    PanicPayload::Explicit(
                        self.text
                            .get(&message.ok_or(Error::Invalid("panic message"))?.get())
                            .cloned()
                            .ok_or(Error::Unsupported("dynamic panic text"))?,
                    )
                };
                let site = self.site(ins, Some(payload.clone()))?;
                self.panics
                    .insert(r.ok_or(Error::Invalid("panic result"))?, site);
            }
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
                    C::Binary(op) => self.primitive(
                        r,
                        Primitive::Binary(*op),
                        Ids::new(arguments.iter().map(|v| v.get()))?,
                        ins,
                        current,
                        ops,
                    )?,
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
                        ops.push(Op::Constant { result: r, bits: 0 });
                    }
                    C::Call { callee, .. } => self.call(
                        r,
                        callee,
                        arguments,
                        argument_modes,
                        access_tokens,
                        ins,
                        ops,
                    )?,
                    _ => return Err(Error::Unsupported("checked aggregate operation")),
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
                callee,
                arguments,
                argument_modes,
                access_tokens,
                ins,
                ops,
            )?,
            S::UnpackPattern { value, paths } if paths.iter().all(|p| p.is_empty()) => {
                for result in ins.results() {
                    ops.push(Op::Copy {
                        result: result.id().get(),
                        source: value.get(),
                    });
                }
            }
            _ => return Err(Error::Unsupported("representation family")),
        }
        Ok(())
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
            return Err(Error::Unsupported("Option conversion"));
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
            P::Binary(op) => self.primitive(
                r,
                Primitive::Binary(*op),
                Ids::new(args.iter().map(|v| v.get()))?,
                ins,
                current,
                ops,
            ),
            P::Unary(op) => self.primitive(
                r,
                Primitive::Unary(*op),
                Ids::new(args.iter().map(|v| v.get()))?,
                ins,
                current,
                ops,
            ),
            P::Convert(c) => self.conversion(r, c, args, ins, current, ops),
            P::PatternProject { path } | P::PatternBorrow { path } if path.is_empty() => {
                ops.push(Op::Copy {
                    result: r,
                    source: args[0].get(),
                });
                Ok(())
            }
            P::PatternTest {
                pattern: anvl_ssa::PatternShape::Wildcard,
            } => {
                ops.push(Op::Constant { result: r, bits: 1 });
                Ok(())
            }
            _ => Err(Error::Unsupported("aggregate or pattern operation")),
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn call(
        &mut self,
        r: Reg,
        callee: &DigestDescriptor,
        args: &[ValueId],
        modes: &[ParameterMode],
        tokens: &[Option<ValueId>],
        ins: &anvl_ssa::Instruction,
        ops: &mut Code,
    ) -> Result<(), Error> {
        let function = *self.ids.get(callee).ok_or(Error::Invalid("call target"))?;
        let mut arguments = Vec::new();
        let mut inout = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            let kind = self.kind(arg.get())?;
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
                arguments.push(Argument {
                    value: arg.get(),
                    extension: kind.extension(),
                });
            }
        }
        let site = self.site(ins, None)?;
        ops.push(Op::Call {
            result: r,
            function,
            arguments,
            site,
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
            T::Panic(v) | T::PanicWithInout { info: v, .. } => End::Panic {
                site: *self
                    .panics
                    .get(&v.get())
                    .ok_or(Error::Invalid("panic metadata"))?,
            },
            T::Switch {
                scrutinee,
                cases,
                default,
            } => {
                for case in cases {
                    let k = self.kind(scrutinee.get())?;
                    let literal = self.reg(Ty::Scalar(k))?;
                    let condition = self.reg(Ty::Scalar(ScalarType::Bool))?;
                    ops.push(Op::Constant {
                        result: literal,
                        bits: case.value,
                    });
                    ops.push(Op::Primitive {
                        result: condition,
                        primitive: Primitive::Binary(B::Equal),
                        arguments: Ids::two(scrutinee.get(), literal),
                        guards: Ids::default(),
                    });
                    let next = self.block()?;
                    self.finish(
                        *current,
                        ops,
                        End::Branch {
                            condition,
                            yes: self.edge(&case.edge)?,
                            no: Edge {
                                target: next,
                                arguments: vec![],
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
