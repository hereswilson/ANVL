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

struct Slot {
    first: u32,
    shape: Shape,
    ownership: anvl_ssa::Ownership,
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
    symbols: &'a Symbols<'a>,
    verified: &'a anvl_ssa::VerifiedFunction,
    slots: BTreeMap<ValueId, Slot>,
    pc: u32,
    // The first of two cells that hold a value within one instruction.
    scratch: u32,
}

fn returned(index: u32) -> MemArg {
    MemArg {
        offset: u64::from(RESULT + index * 8),
        align: 3,
        memory_index: 0,
    }
}

fn test(c: &mut InstructionSink<'_>, local: u32, shape: &Shape, pattern: &Pattern) -> Result<()> {
    match pattern {
        Pattern::Wildcard => {
            c.i32_const(1);
        }
        Pattern::Literal(value) => {
            let value = match value {
                PatternValue::Character(v) => *v as i128,
                PatternValue::Bool(v) => i128::from(*v),
                PatternValue::Signed { value, .. } => *value,
                PatternValue::Unsigned { value, .. } | PatternValue::Usize { value, .. } => {
                    *value as i128
                }
                _ => return Err("unsupported literal pattern".into()),
            };
            for (i, n) in (0..shape.words()).zip(numeric::cells(value)) {
                c.local_get(local + i).i64_const(n).i64_eq();
                if i > 0 {
                    c.i32_and();
                }
            }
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
                test(c, local + 1, shape.payload(*variant_ordinal)?, inner)?;
                c.i32_and();
            }
        }
        Pattern::Record { fields, .. } => {
            c.i32_const(1);
            for (i, inner) in fields {
                test(c, local + shape.offset(*i)?, shape.field(*i)?, inner)?;
                c.i32_and();
            }
        }
        Pattern::Tuple(parts) => {
            c.i32_const(1);
            for (i, inner) in parts.iter().enumerate() {
                test(
                    c,
                    local + shape.offset(i as u32)?,
                    shape.field(i as u32)?,
                    inner,
                )?;
                c.i32_and();
            }
        }
    }
    Ok(())
}

// Comparing addresses would make clones unequal. Recurse only into the active
// payload of matching tags: another variant can store numbers in the same cells.
fn equal(c: &mut InstructionSink<'_>, a: u32, b: u32, shape: &Shape) -> Result<()> {
    match shape {
        Shape::Scalar(PrimitiveType::Text) => {
            c.local_get(a).local_get(b).call(EQUAL);
        }
        Shape::Scalar(ty @ (PrimitiveType::F32 | PrimitiveType::F64)) => {
            numeric::float_equal(c, *ty == PrimitiveType::F32, a, b);
        }
        Shape::Scalar(_) => {
            for i in 0..shape.words() {
                c.local_get(a + i).local_get(b + i).i64_eq();
                if i > 0 {
                    c.i32_and();
                }
            }
        }
        Shape::Tuple(parts) | Shape::Arguments(parts) => equal_fields(c, a, b, parts.iter())?,
        Shape::Record(_, fields) => equal_fields(c, a, b, fields.iter().map(|(_, field)| field))?,
        Shape::Enum(_, cases) => {
            c.local_get(a)
                .local_get(b)
                .i64_eq()
                .if_(wasm_encoder::BlockType::Result(I32))
                .i32_const(1);
            for (ordinal, (_, payload)) in cases.iter().enumerate() {
                if let Some(inner) = payload {
                    c.local_get(a)
                        .i64_const(ordinal as i64)
                        .i64_eq()
                        .if_(wasm_encoder::BlockType::Result(I32));
                    equal(c, a + 1, b + 1, inner)?;
                    c.else_().i32_const(1).end().i32_and();
                }
            }
            c.else_().i32_const(0).end();
        }
        _ => return Err("unsupported equality operand".into()),
    }
    Ok(())
}

fn equal_fields<'a>(
    c: &mut InstructionSink<'_>,
    a: u32,
    b: u32,
    fields: impl Iterator<Item = &'a Shape>,
) -> Result<()> {
    let mut offset = 0;
    c.i32_const(1);
    for field in fields {
        equal(c, a + offset, b + offset, field)?;
        c.i32_and();
        offset += field.words();
    }
    Ok(())
}

fn constant(value: &Constant) -> Result<[i64; 2]> {
    Ok(numeric::cells(match value {
        Constant::Unit => 0,
        Constant::Bool(v) => i128::from(*v),
        Constant::Character(v) => *v as i128,
        Constant::Signed { value, .. } => *value,
        Constant::Unsigned { value, .. } | Constant::Usize { value, .. } => *value as i128,
        Constant::Float32(bits) => i128::from(*bits),
        Constant::Float64(bits) => i128::from(*bits),
        _ => return Err("only scalar constants are supported".into()),
    }))
}

/// Which case of an Option holds a value.
fn some_ordinal(shape: &Shape) -> Result<i64> {
    let Shape::Enum(_, variants) = shape else {
        return Err("expected Option".into());
    };
    let ordinal = variants.iter().position(|(name, _)| name == "Some");
    Ok(ordinal.ok_or("missing Some")? as i64)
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

    fn project(
        &self,
        c: &mut InstructionSink<'_>,
        value: ValueId,
        path: &[PatternStep],
        out: &Slot,
        block: anvl_ssa::BlockId,
        budget: &mut AdmissionBudget,
    ) -> Result<()> {
        let slot = &self.slots[&value];
        let mut shape = &slot.shape;
        let mut offset = 0;
        for (i, step) in path.iter().enumerate() {
            match step {
                PatternStep::Field(n) | PatternStep::Tuple(n) => {
                    offset += shape.offset(*n)?;
                    shape = shape.field(*n)?;
                }
                PatternStep::VariantPayload => {
                    let (_, ordinal) = self
                        .verified
                        .guarded_variant(value, block, &path[..i], budget)
                        .map_err(|e| format!("payload proof: {e:?}"))?
                        .ok_or("missing payload guard")?;
                    offset += 1;
                    shape = shape.payload(ordinal)?;
                }
            }
        }
        if shape.words() != out.shape.words() || offset + shape.words() > slot.shape.words() {
            return Err("invalid projection width".into());
        }
        for i in 0..shape.words() {
            c.local_get(slot.first + offset + i);
        }
        out.set(c);
        Ok(())
    }

    fn call(
        &self,
        c: &mut InstructionSink<'_>,
        callee: Option<&DigestDescriptor>,
        args: &[ValueId],
        results: &[anvl_ssa::ResultDef],
    ) -> Result<()> {
        let inputs = args
            .get(usize::from(callee.is_none())..)
            .ok_or("missing function value")?;
        let mut cells = 0;
        for arg in inputs {
            self.slots[arg].get(c);
            cells += self.slots[arg].shape.words();
        }
        if let Some(target) = callee {
            c.call(self.symbols.functions[target]);
        } else {
            let signature = self
                .symbols
                .signatures
                .get(&cells)
                .ok_or("missing callback signature")?;
            c.local_get(self.slots[&args[0]].first)
                .i32_wrap_i64()
                .call_indirect(0, *signature);
        }
        let mut i = 0;
        for result in results {
            for cell in self.slots[&result.id()].cells() {
                c.i32_const(0).i64_load(returned(i)).local_set(cell);
                i += 1;
            }
        }
        Ok(())
    }

    fn allocate(
        &self,
        c: &mut InstructionSink<'_>,
        op: anvl_runtime::AllocationOperation,
        args: &[ValueId],
    ) -> Result<()> {
        use anvl_runtime::AllocationOperation as A;
        let first = &self.slots[&args[0]];
        match op {
            A::Box => {
                let head = self.symbols.box_heads.get(&first.shape.words());
                if let Some(&head) = head {
                    // Pop only an exact-size slot. The stores below overwrite
                    // the link and every other cell before exposing this box.
                    c.global_get(head)
                        .if_(Empty)
                        .global_get(head)
                        .i64_extend_i32_u()
                        .local_set(self.scratch)
                        .global_get(head)
                        .i32_load(word(0))
                        .global_set(head)
                        .else_();
                }
                c.i32_const((first.shape.words() * 8) as i32)
                    .call(ALLOC)
                    .i64_extend_i32_u()
                    .local_set(self.scratch);
                if head.is_some() {
                    c.end();
                }
                for (i, n) in first.cells().enumerate() {
                    c.local_get(self.scratch)
                        .i32_wrap_i64()
                        .local_get(n)
                        .i64_store(word(i as u32 * 8));
                }
                c.local_get(self.scratch);
            }
            A::TextClone => {
                first.get(c);
                c.i64_const(self.symbols.literals[""].into()).call(CONCAT);
            }
            A::TextConcat => {
                first.get(c);
                self.slots[&args[1]].get(c);
                c.call(CONCAT);
            }
            A::TextFromChar => {
                first.get(c);
                c.call(FROM_CHAR);
            }
            _ => return Err("fallible allocation unsupported in text program".into()),
        }
        Ok(())
    }

    fn binary(&self, f: &mut Function, op: B, args: &[ValueId]) -> Result<()> {
        let [a, b] = args else {
            return Err("binary arity".into());
        };
        let (a, b) = (&self.slots[a], &self.slots[b]);
        if matches!(op, B::Equal | B::NotEqual) {
            let mut c = f.instructions();
            equal(&mut c, a.first, b.first, &a.shape)?;
            if op == B::NotEqual {
                c.i32_eqz();
            }
            c.i64_extend_i32_u();
            Ok(())
        } else if let Shape::Scalar(ty) = &a.shape {
            let [a, b] = [a, b].map(|slot| slot.cells().collect::<Vec<_>>());
            numeric::binary(f, op, ty, &a, &b, self.scratch)
        } else {
            Err("expected numeric operands".into())
        }
    }

    fn instruction(
        &self,
        f: &mut Function,
        ins: &anvl_ssa::Instruction,
        block: anvl_ssa::BlockId,
        budget: &mut AdmissionBudget,
    ) -> Result<()> {
        let op = ins.operation();
        let mut c = f.instructions();
        match op {
            // Dropped values stay in the arena until the next invocation.
            // Only an explicit consuming unbox recycles a payload slot.
            Op::Drop { .. }
            | Op::BeginAccess { .. }
            | Op::EndAccess { .. }
            | Op::CommitEntryInout { .. } => return Ok(()),
            Op::MakePanic { .. } => {
                c.i32_const(6).global_set(STATUS).unreachable();
                return Ok(());
            }
            Op::UnpackPattern { value, paths } => {
                for (path, result) in paths.iter().zip(ins.results()) {
                    self.project(
                        &mut c,
                        *value,
                        path,
                        &self.slots[&result.id()],
                        block,
                        budget,
                    )?;
                }
                return Ok(());
            }
            Op::Pure {
                operation: P::PatternProject { path } | P::PatternBorrow { path },
                arguments,
                ..
            } => {
                return self.project(
                    &mut c,
                    arguments[0],
                    path,
                    &self.slots[&ins.results()[0].id()],
                    block,
                    budget,
                );
            }
            Op::Checked {
                operation: C::Call { callee, .. },
                arguments,
                ..
            }
            | Op::Call {
                callee, arguments, ..
            } => return self.call(&mut c, Some(callee), arguments, ins.results()),
            Op::Checked {
                operation: C::IndirectCall { .. },
                arguments,
                ..
            }
            | Op::IndirectCall { arguments, .. } => {
                return self.call(&mut c, None, arguments, ins.results());
            }
            _ => {}
        }
        let [result] = ins.results() else {
            return Err("expected a single SSA result".into());
        };
        let out = &self.slots[&result.id()];
        match op {
            Op::Constant(Constant::Function { definition, .. }) => {
                c.i64_const(i64::from(self.symbols.functions[definition] - FIRST_USER));
            }
            Op::Constant(Constant::Text(value)) => {
                c.i64_const(self.symbols.literals[value.as_ref()].into());
            }
            Op::Constant(k) => {
                for (_, n) in out.cells().zip(constant(k)?) {
                    c.i64_const(n);
                }
            }
            Op::Move { value } | Op::Copy { value } => self.slots[value].get(&mut c),
            Op::Allocate {
                operation,
                arguments,
                ..
            } => self.allocate(&mut c, *operation, arguments)?,
            Op::Checked {
                operation: C::Assert,
                arguments,
                ..
            } => {
                c.local_get(self.slots[&arguments[0]].first)
                    .i64_eqz()
                    .if_(Empty)
                    .i32_const(7)
                    .global_set(STATUS)
                    .unreachable()
                    .end()
                    .i64_const(0);
            }
            Op::Pure {
                operation: P::Convert(conv),
                arguments,
                ..
            }
            | Op::Checked {
                operation: C::Convert(conv),
                arguments,
                ..
            } => {
                let value = self.slots[&arguments[0]].cells().collect::<Vec<_>>();
                let some = match conv.policy {
                    anvl_type::ConversionPolicy::Checked => some_ordinal(&out.shape)?,
                    _ => 0,
                };
                numeric::convert(f, conv, &value, some, self.scratch)?;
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
                numeric::unary(f, *op, ty, &arg.cells().collect::<Vec<_>>())?;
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
            P::Tuple => {
                for arg in args {
                    self.slots[arg].get(c);
                }
            }
            P::FunctionView { .. } => arg(0).get(c),
            P::Unbox => {
                for i in 0..out.shape.words() {
                    c.local_get(arg(0).first)
                        .i32_wrap_i64()
                        .i64_load(word(i * 8));
                }
                // SSA rejects borrowed operands and consumes the affine box.
                // With its payload now on the stack, the first cell is free
                // to hold the next link. Nested boxes keep their own slots.
                if arg(0).ownership == anvl_ssa::Ownership::Affine
                    && let Some(&head) = self.symbols.box_heads.get(&out.shape.words())
                {
                    c.local_get(arg(0).first)
                        .i32_wrap_i64()
                        .global_get(head)
                        .i32_store(word(0))
                        .local_get(arg(0).first)
                        .i32_wrap_i64()
                        .global_set(head);
                }
            }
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
                test(c, arg(0).first, &arg(0).shape, pattern)?;
                c.i64_extend_i32_u();
            }
            P::MatchFailure => {
                c.unreachable();
            }
            P::TextQuery { operation, .. } => {
                let ptr = arg(0).first;
                c.local_get(ptr)
                    .i32_wrap_i64()
                    .i32_load(word(if matches!(operation, TextQuery::ByteLen) {
                        0
                    } else {
                        4
                    }))
                    .i64_extend_i32_u();
                if let TextQuery::ScalarAt { .. } = operation {
                    let index = arg(1).first;
                    c.local_get(index)
                        .i64_gt_u()
                        .i64_extend_i32_u()
                        .local_tee(self.scratch);
                    if some_ordinal(&out.shape)? == 0 {
                        c.i64_eqz().i64_extend_i32_u();
                    }
                    c.local_get(self.scratch)
                        .i32_wrap_i64()
                        .if_(wasm_encoder::BlockType::Result(I64))
                        .local_get(ptr)
                        .i32_wrap_i64()
                        .local_get(index)
                        .i32_wrap_i64()
                        .i32_const(2)
                        .i32_shl()
                        .i32_add()
                        .i32_load(word(8))
                        .i64_extend_i32_u()
                        .else_()
                        .i64_const(0)
                        .end();
                }
            }
            _ => return Err("unsupported pure operation in text program".into()),
        }
        Ok(())
    }
}

pub fn function(
    verified: &anvl_ssa::VerifiedFunction,
    symbols: &Symbols<'_>,
    layouts: &mut Layouts<'_>,
) -> Result<Function> {
    let fun = verified.function();
    let blocks = fun.blocks_ref();
    if blocks.len() > 512
        || blocks.is_empty()
        || fun
            .declared_effects()
            .iter()
            .any(|e| !matches!(e, anvl_type::Effect::Panic | anvl_type::Effect::Alloc))
    {
        return Err(
            "text program requires bounded functions with only panic and alloc effects".into(),
        );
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
        slots.insert(
            def.id(),
            Slot {
                first,
                shape,
                ownership: def.ownership(),
            },
        );
    }
    let params: u32 = blocks[0]
        .parameters()
        .iter()
        .map(|p| slots[&p.id()].shape.words())
        .sum();
    let frame = Frame {
        fun,
        symbols,
        verified,
        slots,
        pc: next + 2,
        scratch: next,
    };
    let mut f = Function::new([(next + 2 - params, I64), (1, I32)]);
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
            frame.instruction(&mut f, ins, b.id(), layouts.budget)?;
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
    Ok(f)
}
