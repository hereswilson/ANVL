//! SSA blocks become branches of a Wasm loop. Every value lives in local
//! cells, including across recursive calls. A callee writes the shared return
//! area only on exit and its caller copies it immediately, including inout.
use super::*;
use anvl_runtime::{BinaryOperator as B, TextQuery};
use anvl_semantic::DigestDescriptor;
use anvl_ssa::{
    CheckedOperation as C, Constant, Edge, EdgeArgument as Arg, Operation as Op,
    PatternShape as Pattern, PatternStep, PatternValue, PureOperation as P, Terminator as Term,
    ValueId,
};
use layout::Shape;
use wasm_encoder::{InstructionSink, MemArg};

type Calls<'a> = BTreeMap<&'a DigestDescriptor, u32>;
struct Slot {
    first: u32,
    shape: Shape,
}
impl Slot {
    fn cells(&self) -> std::ops::Range<u32> {
        self.first..self.first + self.shape.words()
    }
    fn get(&self, c: &mut InstructionSink<'_>) {
        for n in self.cells() {
            c.local_get(n);
        }
    }
    fn set(&self, c: &mut InstructionSink<'_>) {
        for n in self.cells().rev() {
            c.local_set(n);
        }
    }
}
struct Frame<'a> {
    fun: &'a anvl_ssa::Function,
    calls: &'a Calls<'a>,
    slots: BTreeMap<ValueId, Slot>,
    pc: u32,
    scratch: u32,
}

fn returned(index: u32) -> MemArg {
    MemArg {
        offset: u64::from(RESULT + index * 8),
        align: 3,
        memory_index: 0,
    }
}

fn test(c: &mut InstructionSink<'_>, local: u32, pattern: &Pattern) -> Result<()> {
    match pattern {
        Pattern::Wildcard => {
            c.i32_const(1);
        }
        Pattern::Literal(value) => {
            let n = match value {
                PatternValue::Character(v) => *v as i64,
                PatternValue::Bool(v) => i64::from(*v),
                PatternValue::Signed { value, .. } => *value as i64,
                PatternValue::Unsigned { value, .. } => *value as i64,
                _ => return Err("unsupported literal pattern".into()),
            };
            c.local_get(local).i64_const(n).i64_eq();
        }
        Pattern::Variant {
            variant_ordinal,
            payload,
            ..
        } => {
            c.local_get(local)
                .i64_const((*variant_ordinal).into())
                .i64_eq();
            if let Some(inner) = payload {
                test(c, local + 1, inner)?;
                c.i32_and();
            }
        }
        _ => return Err("unsupported pattern".into()),
    }
    Ok(())
}

fn constant(value: &Constant) -> Result<i64> {
    Ok(match value {
        Constant::Unit => 0,
        Constant::Bool(v) => i64::from(*v),
        Constant::Character(v) => *v as i64,
        Constant::Signed { value, .. } => *value as i64,
        Constant::Unsigned { value, .. } | Constant::Usize { value, .. } => *value as i64,
        _ => return Err("only scalar constants are supported".into()),
    })
}

impl Frame<'_> {
    fn edge(&self, c: &mut InstructionSink<'_>, edge: &Edge) -> Result<()> {
        let params = self.fun.blocks_ref()[edge.target().get() as usize].parameters();
        // Parallel assignment. Loading all sources first preserves swaps on back edges.
        for (arg, p) in edge.arguments().iter().zip(params) {
            let (id, offset) = match arg {
                Arg::Value(v) | Arg::CheckedSuccess(v) => (v, 0),
                Arg::CheckedSuccessAt { outcome, index } => {
                    (outcome, self.slots[outcome].shape.offset(*index)?)
                }
                _ => return Err("unexpected panic projection".into()),
            };
            let src = &self.slots[id];
            let n = self.slots[&p.id()].shape.words();
            if offset + n > src.shape.words() {
                return Err("bad edge layout".into());
            }
            for i in 0..n {
                c.local_get(src.first + offset + i);
            }
        }
        for p in params.iter().rev() {
            self.slots[&p.id()].set(c);
        }
        c.i32_const(edge.target().get() as i32).local_set(self.pc);
        Ok(())
    }

    fn finish(&self, c: &mut InstructionSink<'_>, term: &Term, loop_depth: u32) -> Result<()> {
        match term {
            Term::Jump(e) => self.edge(c, e)?,
            // Checked operations trap with an explicit status on failure. No
            // handler or effect is allowed to observe the unwind in this subset.
            Term::CheckedSwitch { success, .. } => self.edge(c, success)?,
            Term::Branch {
                condition,
                then_edge,
                else_edge,
            } => {
                c.local_get(self.slots[condition].first)
                    .i32_wrap_i64()
                    .if_(Empty);
                self.edge(c, then_edge)?;
                c.else_();
                self.edge(c, else_edge)?;
                c.end();
            }
            Term::Return(result) | Term::ReturnWithInout { result, .. } => {
                let updates = if let Term::ReturnWithInout { inout, .. } = term {
                    inout.as_ref()
                } else {
                    &[]
                };
                let words = std::iter::once(result)
                    .chain(updates)
                    .flat_map(|v| self.slots[v].cells());
                for (i, cell) in words.enumerate() {
                    c.i32_const(0).local_get(cell).i64_store(returned(i as u32));
                }
                c.global_get(DEPTH)
                    .i32_const(1)
                    .i32_sub()
                    .global_set(DEPTH)
                    .return_();
                return Ok(());
            }
            Term::Panic(_) | Term::PanicWithInout { .. } => {
                c.unreachable();
                return Ok(());
            }
            _ => return Err("unsupported text control flow".into()),
        }
        c.br(loop_depth);
        Ok(())
    }

    fn call(
        &self,
        c: &mut InstructionSink<'_>,
        callee: &DigestDescriptor,
        args: &[ValueId],
        out: &Slot,
    ) {
        for arg in args {
            self.slots[arg].get(c);
        }
        c.call(self.calls[callee]);
        for i in 0..out.shape.words() {
            c.i32_const(0).i64_load(returned(i));
        }
    }

    fn binary(&self, f: &mut Function, op: B, args: &[ValueId]) -> Result<()> {
        let [a, b] = args else {
            return Err("binary arity".into());
        };
        let (a, b) = (&self.slots[a], &self.slots[b]);
        if matches!(op, B::Equal | B::NotEqual) {
            // Inactive variant cells are always zero, including on loop re-entry.
            let mut c = f.instructions();
            for (i, (x, y)) in a.cells().zip(b.cells()).enumerate() {
                c.local_get(x).local_get(y).i64_eq();
                if i > 0 {
                    c.i32_and();
                }
            }
            if op == B::NotEqual {
                c.i32_eqz();
            }
            c.i64_extend_i32_u();
            Ok(())
        } else if let Shape::Scalar(ty) = &a.shape {
            numeric::binary(f, op, ty, a.first, b.first, self.scratch)
        } else {
            Err("expected numeric operands".into())
        }
    }

    fn instruction(&self, f: &mut Function, ins: &anvl_ssa::Instruction) -> Result<()> {
        let op = ins.operation();
        // There is no guest heap. All accesses are verified and inout updates
        // leave a function only through ReturnWithInout.
        if matches!(
            op,
            Op::Drop { .. }
                | Op::BeginAccess { .. }
                | Op::EndAccess { .. }
                | Op::CommitEntryInout { .. }
        ) {
            return Ok(());
        }
        let [result] = ins.results() else {
            return Err("expected a single SSA result".into());
        };
        let out = &self.slots[&result.id()];
        let mut c = f.instructions();
        match op {
            Op::Constant(k) => {
                c.i64_const(constant(k)?);
            }
            Op::Move { value } | Op::Copy { value } => self.slots[value].get(&mut c),
            Op::Checked {
                operation: C::Call { callee, .. },
                arguments,
                ..
            }
            | Op::Call {
                callee, arguments, ..
            } => {
                self.call(&mut c, callee, arguments, out);
            }
            Op::Pure {
                operation: P::Binary(op),
                arguments,
                ..
            }
            | Op::Checked {
                operation: C::Binary(op),
                arguments,
                ..
            } => {
                self.binary(f, *op, arguments)?;
            }
            Op::Pure {
                operation: P::Unary(op),
                arguments,
                ..
            }
            | Op::Checked {
                operation: C::Unary(op),
                arguments,
                ..
            } => {
                let arg = &self.slots[&arguments[0]];
                let Shape::Scalar(ty) = &arg.shape else {
                    return Err("expected scalar operand".into());
                };
                numeric::unary(f, *op, ty, arg.first)?;
            }
            Op::Pure {
                operation,
                arguments,
                ..
            } => self.pure(&mut c, operation, arguments, out)?,
            _ => return Err("unsupported instruction in text program".into()),
        }
        out.set(&mut f.instructions());
        Ok(())
    }

    fn pure(
        &self,
        c: &mut InstructionSink<'_>,
        op: &P,
        args: &[ValueId],
        out: &Slot,
    ) -> Result<()> {
        let arg = |i: usize| &self.slots[&args[i]];
        match op {
            P::ConstructRecord { field_ordinals, .. } => {
                let mut fields = field_ordinals.iter().zip(args).collect::<Vec<_>>();
                fields.sort_unstable_by_key(|(ordinal, _)| **ordinal);
                for (_, v) in fields {
                    self.slots[v].get(c);
                }
            }
            P::ConstructVariant {
                variant_ordinal, ..
            } => {
                c.i64_const((*variant_ordinal).into());
                let mut used = 1;
                for id in args {
                    self.slots[id].get(c);
                    used += self.slots[id].shape.words();
                }
                for _ in used..out.shape.words() {
                    c.i64_const(0);
                }
            }
            P::ProjectField { field_ordinal } => {
                let start = arg(0).first + arg(0).shape.offset(*field_ordinal)?;
                for i in 0..out.shape.words() {
                    c.local_get(start + i);
                }
            }
            P::PatternTest { pattern } => {
                test(c, arg(0).first, pattern)?;
                c.i64_extend_i32_u();
            }
            P::PatternProject { path } if path.as_ref() == [PatternStep::VariantPayload] => {
                for i in 0..out.shape.words() {
                    c.local_get(arg(0).first + 1 + i);
                }
            }
            P::MatchFailure => {
                c.unreachable();
            }
            // The only source of text is the immutable entry argument. Its cell
            // holds the byte count. Scalar storage is shared across all calls.
            P::TextQuery { operation, .. } => match operation {
                TextQuery::ByteLen => arg(0).get(c),
                TextQuery::ScalarCount => {
                    c.global_get(SCALARS).i64_extend_i32_u();
                }
                TextQuery::ScalarAt { .. } => {
                    let index = arg(1).first;
                    let Shape::Enum(_, variants) = &out.shape else {
                        return Err("expected Option".into());
                    };
                    let some = variants
                        .iter()
                        .position(|(name, _)| name == "Some")
                        .ok_or("missing Some")? as i64;
                    c.local_get(index)
                        .i32_wrap_i64()
                        .global_get(SCALARS)
                        .i32_lt_u()
                        .i64_extend_i32_u()
                        .local_tee(self.scratch);
                    if some == 0 {
                        c.i64_eqz().i64_extend_i32_u();
                    }
                    c.local_get(self.scratch)
                        .i32_wrap_i64()
                        .if_(wasm_encoder::BlockType::Result(I64))
                        .local_get(index)
                        .i32_wrap_i64()
                        .i32_const(2)
                        .i32_shl()
                        .i32_load(MemArg {
                            offset: 65536,
                            align: 2,
                            memory_index: 0,
                        })
                        .i64_extend_i32_u()
                        .else_()
                        .i64_const(0)
                        .end();
                }
            },
            _ => return Err("unsupported pure operation in text program".into()),
        }
        Ok(())
    }
}

pub fn function(
    fun: &anvl_ssa::Function,
    calls: &Calls<'_>,
    layouts: &mut Layouts<'_>,
) -> Result<(u32, Function)> {
    let blocks = fun.blocks_ref();
    if blocks.len() > 512
        || blocks.is_empty()
        || fun
            .declared_effects()
            .iter()
            .any(|e| *e != anvl_type::Effect::Panic)
    {
        return Err("text program requires bounded functions with only panic effects".into());
    }
    let mut slots = BTreeMap::new();
    let mut next = 0;
    // The first block's parameters occupy Wasm parameter locals directly.
    for def in blocks.iter().flat_map(|b| {
        b.parameters()
            .iter()
            .chain(b.instructions().iter().flat_map(|i| i.results()))
    }) {
        let shape = layouts.layout(def.ty())?;
        let first = next;
        next += shape.words();
        if next > 4096 {
            return Err("text function exceeds local budget".into());
        }
        slots.insert(def.id(), Slot { first, shape });
    }
    let params = blocks[0]
        .parameters()
        .iter()
        .map(|p| slots[&p.id()].shape.words())
        .sum();
    let frame = Frame {
        fun,
        calls,
        slots,
        pc: next + 1,
        scratch: next,
    };
    let mut f = Function::new([(next + 1 - params, I64), (1, I32)]);
    let mut c = f.instructions();
    c.global_get(DEPTH)
        .i32_const(64)
        .i32_ge_u()
        .if_(Empty)
        .i32_const(4)
        .global_set(STATUS)
        .unreachable()
        .end()
        .global_get(DEPTH)
        .i32_const(1)
        .i32_add()
        .global_set(DEPTH);
    c.loop_(Empty)
        .global_get(FUEL)
        .i32_eqz()
        .if_(Empty)
        .i32_const(4)
        .global_set(STATUS)
        .unreachable()
        .end()
        .global_get(FUEL)
        .i32_const(1)
        .i32_sub()
        .global_set(FUEL);
    // One dispatch per block, including backward edges. The outer default
    // block traps on a PC outside the verified CFG.
    let n = blocks.len() as u32;
    for _ in 0..=n {
        c.block(Empty);
    }
    c.local_get(frame.pc).br_table(0..n, n);
    for (i, b) in blocks.iter().enumerate() {
        if b.id().get() != i as u32 {
            return Err("expected dense block ids".into());
        }
        f.instructions().end();
        for ins in b.instructions() {
            frame.instruction(&mut f, ins)?;
        }
        frame.finish(&mut f.instructions(), b.terminator(), n - i as u32)?;
        if f.byte_len() > anvl_wasm::MAX_MODULE_BYTES {
            return Err("text function too large".into());
        }
    }
    f.instructions()
        .end()
        .unreachable()
        .end()
        .unreachable()
        .end();
    Ok((params, f))
}
