//! SSA blocks become branches of a Wasm loop. Every value lives in local
//! cells, including across recursive calls. A callee writes the shared return
//! area only on exit and its caller copies it immediately, including inout.
//! Each instruction pushes its whole result before writing any cell, because
//! the result may take over cells of an operand that it reads last.
use super::*;
use anvl_runtime::{BinaryOperator as B, TextQuery};
use anvl_semantic::DigestDescriptor;
use anvl_ssa::{
    CheckedOperation as C, Constant, Edge, EdgeArgument as Arg, Operation as Op,
    PatternShape as Pattern, PatternStep, PatternValue, ProjectionKind as Step, PureOperation as P,
    Terminator as Term, ValueId,
};
use cells::Plan;
use layout::Shape;
use wasm_encoder::{InstructionSink, MemArg};

const MAX_BLOCKS: usize = 512;
const FRAME_CELLS: u32 = 16;

struct Slot {
    cells: Box<[u32]>,
    shape: Shape,
    ownership: anvl_ssa::Ownership,
}
impl Slot {
    fn get(&self, c: &mut InstructionSink<'_>) {
        for n in &self.cells {
            c.local_get(*n);
        }
    }
}
struct Frame<'a> {
    fun: &'a anvl_ssa::Function,
    symbols: &'a Symbols<'a>,
    verified: &'a anvl_ssa::VerifiedFunction,
    slots: BTreeMap<ValueId, Slot>,
    // Where each emitted block sits in the dispatch table.
    places: BTreeMap<u32, i32>,
    // Cells that one call takes from the shared budget.
    cost: i32,
    // What `where` reports when a limit stops this function.
    number: i32,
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

fn test(
    c: &mut InstructionSink<'_>,
    cells: &[u32],
    shape: &Shape,
    pattern: &Pattern,
) -> Result<()> {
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
            for (i, (cell, n)) in cells.iter().zip(numeric::cells(value)).enumerate() {
                c.local_get(*cell).i64_const(n).i64_eq();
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
            c.local_get(cells[0])
                .i64_const((*variant_ordinal).into())
                .i64_eq();
            if let Some(inner) = payload {
                let shape = shape.payload(*variant_ordinal)?;
                test(c, shape.at(cells, 1)?, shape, inner)?;
                c.i32_and();
            }
        }
        Pattern::Record { fields, .. } => {
            c.i32_const(1);
            for (i, inner) in fields {
                let field = shape.field(*i)?;
                test(c, field.at(cells, shape.offset(*i)?)?, field, inner)?;
                c.i32_and();
            }
        }
        Pattern::Tuple(parts) => {
            c.i32_const(1);
            for (i, inner) in (0..).zip(parts) {
                let field = shape.field(i)?;
                test(c, field.at(cells, shape.offset(i)?)?, field, inner)?;
                c.i32_and();
            }
        }
    }
    Ok(())
}

// Comparing addresses would make clones unequal. Recurse only into the active
// payload of matching tags: another variant can store numbers in the same cells.
fn equal(c: &mut InstructionSink<'_>, a: &[u32], b: &[u32], shape: &Shape) -> Result<()> {
    match shape {
        Shape::Scalar(PrimitiveType::Text) => {
            c.local_get(a[0]).local_get(b[0]).call(EQUAL);
        }
        Shape::Scalar(ty @ (PrimitiveType::F32 | PrimitiveType::F64)) => {
            numeric::float_equal(c, *ty == PrimitiveType::F32, a[0], b[0]);
        }
        Shape::Scalar(_) => {
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                c.local_get(*a).local_get(*b).i64_eq();
                if i > 0 {
                    c.i32_and();
                }
            }
        }
        Shape::Tuple(parts) | Shape::Arguments(parts) => equal_fields(c, a, b, parts.iter())?,
        Shape::Array(element, length) => {
            equal_fields(c, a, b, std::iter::repeat_n(&**element, *length as usize))?;
        }
        Shape::Record(_, fields) => equal_fields(c, a, b, fields.iter().map(|(_, field)| field))?,
        Shape::Enum(_, cases) => {
            c.local_get(a[0])
                .local_get(b[0])
                .i64_eq()
                .if_(wasm_encoder::BlockType::Result(I32))
                .i32_const(1);
            for (ordinal, (_, payload)) in cases.iter().enumerate() {
                if let Some(inner) = payload {
                    c.local_get(a[0])
                        .i64_const(ordinal as i64)
                        .i64_eq()
                        .if_(wasm_encoder::BlockType::Result(I32));
                    equal(c, inner.at(a, 1)?, inner.at(b, 1)?, inner)?;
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
    a: &[u32],
    b: &[u32],
    fields: impl Iterator<Item = &'a Shape>,
) -> Result<()> {
    let mut offset = 0;
    c.i32_const(1);
    for field in fields {
        equal(c, field.at(a, offset)?, field.at(b, offset)?, field)?;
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
        let mut copies = Vec::new();
        for (arg, p) in edge.arguments().iter().zip(params) {
            // Nothing reads a parameter without a slot.
            let Some(to) = self.slots.get(&p.id()) else {
                continue;
            };
            let (id, offset) = match arg {
                Arg::Value(v) | Arg::CheckedSuccess(v) => (v, 0),
                Arg::CheckedSuccessAt { outcome, index } => {
                    (outcome, self.slots[outcome].shape.offset(*index)?)
                }
                _ => return Err("unexpected panic projection".into()),
            };
            let from = to.shape.at(&self.slots[id].cells, offset)?;
            copies.extend(from.iter().zip(&to.cells).filter(|(a, b)| a != b));
        }
        // Parallel assignment. Loading all sources first preserves swaps on back edges.
        for (from, _) in &copies {
            c.local_get(**from);
        }
        for (_, to) in copies.iter().rev() {
            c.local_set(**to);
        }
        c.i32_const(self.places[&edge.target().get()])
            .local_set(self.pc);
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
                c.local_get(self.slots[condition].cells[0])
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
                    .flat_map(|v| &self.slots[v].cells);
                for (i, cell) in (0..).zip(words) {
                    c.i32_const(0).local_get(*cell).i64_store(returned(i));
                }
                c.global_get(CELLS)
                    .i32_const(self.cost)
                    .i32_add()
                    .global_set(CELLS)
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
        for cell in shape.at(&slot.cells, offset)? {
            c.local_get(*cell);
        }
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
            c.local_get(self.slots[&args[0]].cells[0])
                .i32_wrap_i64()
                .call_indirect(0, *signature);
        }
        let words = results.iter().map(|r| self.slots[&r.id()].shape.words());
        for i in 0..words.sum() {
            c.i32_const(0).i64_load(returned(i));
        }
        Ok(())
    }

    fn allocate(
        &self,
        c: &mut InstructionSink<'_>,
        op: anvl_runtime::AllocationOperation,
        args: &[ValueId],
        result: &Shape,
    ) -> Result<()> {
        use anvl_runtime::AllocationOperation as A;
        // An allocation can use up the arena.
        c.i32_const(self.number).global_set(WHERE);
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
                for (i, n) in (0..).zip(&first.cells) {
                    c.local_get(self.scratch)
                        .i32_wrap_i64()
                        .local_get(*n)
                        .i64_store(word(i * 8));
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
            A::TextSlice => {
                for arg in args {
                    self.slots[arg].get(c);
                }
                c.call(SLICE)
                    .local_tee(self.scratch)
                    .i64_eqz()
                    .i64_extend_i32_u();
                if some_ordinal(result)? == 1 {
                    c.i64_eqz().i64_extend_i32_u();
                }
                c.local_get(self.scratch);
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
            if !matches!(&a.shape, Shape::Scalar(ty) if *ty != PrimitiveType::Text) {
                // Comparing texts can use up the work limit.
                c.i32_const(self.number).global_set(WHERE);
            }
            equal(&mut c, &a.cells, &b.cells, &a.shape)?;
            if op == B::NotEqual {
                c.i32_eqz();
            }
            c.i64_extend_i32_u();
            Ok(())
        } else if let Shape::Scalar(ty) = &a.shape {
            numeric::binary(f, op, ty, &a.cells, &b.cells, self.scratch)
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
        // Dropped values stay in the arena until the next invocation.
        // Only an explicit consuming unbox recycles a payload slot.
        if cells::silent(ins.operation()) {
            return Ok(());
        }
        self.push(f, ins, block, budget)?;
        let results = ins.results().iter();
        for cell in results.flat_map(|r| &self.slots[&r.id()].cells).rev() {
            f.instructions().local_set(*cell);
        }
        Ok(())
    }

    /// Leave the cells of every result on the stack.
    fn push(
        &self,
        f: &mut Function,
        ins: &anvl_ssa::Instruction,
        block: anvl_ssa::BlockId,
        budget: &mut AdmissionBudget,
    ) -> Result<()> {
        let op = ins.operation();
        let mut c = f.instructions();
        match op {
            Op::MakePanic { .. } => {
                c.i32_const(6).global_set(STATUS).unreachable();
                return Ok(());
            }
            Op::UnpackPattern { value, paths } => {
                for path in paths {
                    self.project(&mut c, *value, path, block, budget)?;
                }
                return Ok(());
            }
            Op::Pure {
                operation: P::PatternProject { path } | P::PatternBorrow { path },
                arguments,
                ..
            } => return self.project(&mut c, arguments[0], path, block, budget),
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
                for (_, n) in out.cells.iter().zip(constant(k)?) {
                    c.i64_const(n);
                }
            }
            Op::Move { value } | Op::Copy { value } => self.slots[value].get(&mut c),
            Op::Allocate {
                operation,
                arguments,
                ..
            } => self.allocate(&mut c, *operation, arguments, &out.shape)?,
            Op::Checked {
                operation: C::Bounds,
                arguments,
                ..
            } => {
                let base = &self.slots[&arguments[0]];
                let (at, element) = self.locate(&mut c, base, &[Step::Index], &arguments[1..])?;
                spill(&mut c, base);
                for i in 0..element.words() {
                    self.address(&mut c).i64_load(word((at + i) * 8));
                }
            }
            Op::Checked {
                operation: C::PlaceBounds { path },
                arguments,
                ..
            } => {
                let base = &self.slots[&arguments[0]];
                self.locate(&mut c, base, path, &arguments[1..])?;
                c.i64_const(0);
            }
            Op::Checked {
                operation: C::ArrayUpdate,
                arguments,
                ..
            } => self.update(&mut c, &[Step::Index], arguments)?,
            Op::Checked {
                operation: C::PlaceUpdate { path },
                arguments,
                ..
            } => self.update(&mut c, path, arguments)?,
            Op::Checked {
                operation: operation @ (C::Assert | C::Contract { .. }),
                arguments,
                ..
            } => {
                let status = if *operation == C::Assert { 7 } else { 10 };
                c.local_get(self.slots[&arguments[0]].cells[0])
                    .i64_eqz()
                    .if_(Empty)
                    .i32_const(status)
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
                let some = match conv.policy {
                    anvl_type::ConversionPolicy::Checked => some_ordinal(&out.shape)?,
                    _ => 0,
                };
                let value = &self.slots[&arguments[0]].cells;
                numeric::convert(f, conv, value, some, self.scratch)?;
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
                numeric::unary(f, *op, ty, &arg.cells)?;
            }
            Op::Pure {
                operation: P::Next,
                arguments,
                ..
            } => {
                let arg = &self.slots[&arguments[0]];
                let Shape::Scalar(ty) = &arg.shape else {
                    return Err("expected scalar operand".into());
                };
                numeric::next(f, ty, &arg.cells)?;
            }
            Op::Pure {
                operation,
                arguments,
                ..
            } => self.pure(&mut c, operation, arguments, out)?,
            _ => return Err("unsupported instruction in text program".into()),
        }
        Ok(())
    }

    /// Leave in the scratch cell how many cells the indexes in a path skip.
    /// Return the cells that its fields skip and the shape it leads to.
    fn locate<'s>(
        &self,
        c: &mut InstructionSink<'_>,
        base: &'s Slot,
        path: &[Step],
        indexes: &[ValueId],
    ) -> Result<(u32, &'s Shape)> {
        let (mut fixed, mut shape) = (0, &base.shape);
        let mut indexes = indexes.iter();
        c.i64_const(0).local_set(self.scratch);
        for step in path {
            match step {
                Step::Field(field) => {
                    fixed += shape.offset(*field)?;
                    shape = shape.field(*field)?;
                }
                Step::Index => {
                    let Shape::Array(element, length) = shape else {
                        return Err("expected an array".into());
                    };
                    let index = self.slots[indexes.next().ok_or("missing index")?].cells[0];
                    c.local_get(index)
                        .i64_const((*length).into())
                        .i64_ge_u()
                        .if_(Empty)
                        .i32_const(9)
                        .global_set(STATUS)
                        .unreachable()
                        .end()
                        .local_get(index)
                        .i64_const(element.words().into())
                        .i64_mul()
                        .local_get(self.scratch)
                        .i64_add()
                        .local_set(self.scratch);
                    shape = element;
                }
            }
        }
        Ok((fixed, shape))
    }

    /// Push the scratch address of the cell that `locate` found.
    fn address<'c, 'b>(&self, c: &'c mut InstructionSink<'b>) -> &'c mut InstructionSink<'b> {
        c.local_get(self.scratch)
            .i32_wrap_i64()
            .i32_const(3)
            .i32_shl()
    }

    /// Replace one part of a value and leave the whole value on the stack.
    fn update(&self, c: &mut InstructionSink<'_>, path: &[Step], args: &[ValueId]) -> Result<()> {
        let [base, indexes @ .., value] = args else {
            return Err("update arity".into());
        };
        let (base, value) = (&self.slots[base], &self.slots[value]);
        let (at, part) = self.locate(c, base, path, indexes)?;
        if part.words() != value.shape.words() {
            return Err("invalid update width".into());
        }
        spill(c, base);
        for (i, cell) in (0..).zip(&value.cells) {
            self.address(c)
                .local_get(*cell)
                .i64_store(word((at + i) * 8));
        }
        for i in 0..base.shape.words() {
            c.i32_const(0).i64_load(word(i * 8));
        }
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
            P::Tuple | P::Array => {
                for arg in args {
                    self.slots[arg].get(c);
                }
            }
            P::FunctionView { .. } | P::ArraySnapshot => arg(0).get(c),
            P::ArrayRepeat { length } => {
                // Elements without cells need no code, whatever their count.
                for _ in 0..(*length).min(out.shape.words().into()) {
                    arg(0).get(c);
                }
            }
            P::Contents => {
                let address = arg(0).cells[0];
                for i in 0..out.shape.words() {
                    c.local_get(address).i32_wrap_i64().i64_load(word(i * 8));
                }
            }
            P::Unbox => {
                let address = arg(0).cells[0];
                for i in 0..out.shape.words() {
                    c.local_get(address).i32_wrap_i64().i64_load(word(i * 8));
                }
                // SSA rejects borrowed operands and consumes the affine box.
                // With its payload now on the stack, the first cell is free
                // to hold the next link. Nested boxes keep their own slots.
                if arg(0).ownership == anvl_ssa::Ownership::Affine
                    && let Some(&head) = self.symbols.box_heads.get(&out.shape.words())
                {
                    c.local_get(address)
                        .i32_wrap_i64()
                        .global_get(head)
                        .i32_store(word(0))
                        .local_get(address)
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
                let start = arg(0).shape.offset(*field_ordinal)?;
                for cell in out.shape.at(&arg(0).cells, start)? {
                    c.local_get(*cell);
                }
            }
            P::PatternTest { pattern } => {
                test(c, &arg(0).cells, &arg(0).shape, pattern)?;
                c.i64_extend_i32_u();
            }
            P::MatchFailure => {
                c.unreachable();
            }
            P::TextQuery { operation, .. } => {
                let ptr = arg(0).cells[0];
                c.local_get(ptr)
                    .i32_wrap_i64()
                    .i32_load(word(if matches!(operation, TextQuery::ByteLen) {
                        0
                    } else {
                        4
                    }))
                    .i64_extend_i32_u();
                if let TextQuery::ScalarAt { .. } = operation {
                    let index = arg(1).cells[0];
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

/// Write a value's cells to page 0, where an index can choose between them.
/// The page is free once the input has been decoded.
fn spill(c: &mut InstructionSink<'_>, value: &Slot) {
    for (i, cell) in (0..).zip(&value.cells) {
        c.i32_const(0).local_get(*cell).i64_store(word(i * 8));
    }
}

/// How many cells one call takes from the budget that active calls share. An
/// engine's frame holds the locals, whatever is on the operand stack, the
/// arguments pushed for the call and some bookkeeping of its own.
fn cost(fun: &anvl_ssa::Function, plan: &Plan, words: impl Fn(ValueId) -> u32) -> u32 {
    let sum = |ids: &mut dyn Iterator<Item = ValueId>| ids.map(&words).sum::<u32>();
    let ids = |defs: &[anvl_ssa::ResultDef]| sum(&mut defs.iter().map(|def| def.id()));
    let blocks = fun.blocks_ref();
    let mut pushed = 0;
    for block in plan.order.iter().map(|&b| &blocks[b]) {
        for ins in block.instructions() {
            pushed = pushed
                .max(sum(&mut ins.operation().operands().into_iter()))
                .max(ids(ins.results()));
        }
        for edge in cells::edges(block.terminator()) {
            pushed = pushed.max(ids(blocks[edge.target().get() as usize].parameters()));
        }
    }
    FRAME_CELLS + plan.count + pushed + ids(blocks[0].parameters())
}

pub fn function(
    verified: &anvl_ssa::VerifiedFunction,
    number: i32,
    symbols: &Symbols<'_>,
    layouts: &mut Layouts<'_>,
) -> Result<Function> {
    let fun = verified.function();
    let blocks = fun.blocks_ref();
    let effects = fun.declared_effects();
    if effects
        .iter()
        .any(|e| !matches!(e, anvl_type::Effect::Panic | anvl_type::Effect::Alloc))
    {
        return Err("only panic and alloc effects are supported".into());
    }
    let mut shapes = BTreeMap::new();
    for def in blocks.iter().flat_map(|b| {
        b.parameters()
            .iter()
            .chain(b.instructions().iter().flat_map(|i| i.results()))
    }) {
        shapes.insert(def.id(), (layouts.layout(def.ty())?, def.ownership()));
    }
    let words = |id| shapes[&id].0.words();
    let plan = cells::plan(fun, words);
    if plan.order.len() > MAX_BLOCKS {
        return Err(format!(
            "it has {} blocks of code and at most {MAX_BLOCKS} are supported. Split it",
            plan.order.len()
        ));
    }
    let cost = cost(fun, &plan, words);
    if cost > CALL_CELLS {
        return Err(format!(
            "one call needs {cost} storage cells and all active calls share {CALL_CELLS}. \
             Split it or keep fewer values at once"
        ));
    }
    let params: u32 = blocks[0].parameters().iter().map(|p| words(p.id())).sum();
    let frame = Frame {
        fun,
        symbols,
        verified,
        places: (0..)
            .zip(&plan.order)
            .map(|(place, block)| (*block as u32, place))
            .collect(),
        cost: cost as i32,
        number,
        slots: plan
            .cells
            .into_iter()
            .map(|(id, cells)| {
                let (shape, ownership) = shapes.remove(&id).expect("every value has a shape");
                let slot = Slot {
                    cells,
                    shape,
                    ownership,
                };
                (id, slot)
            })
            .collect(),
        scratch: plan.count,
        pc: plan.count + 2,
    };
    let mut f = Function::new([(frame.pc - params, I64), (1, I32)]);
    let mut c = f.instructions();
    c.global_get(CELLS)
        .i32_const(frame.cost)
        .i32_lt_u()
        .if_(Empty)
        .i32_const(8)
        .global_set(STATUS)
        .i32_const(number)
        .global_set(WHERE)
        .unreachable()
        .end()
        .global_get(CELLS)
        .i32_const(frame.cost)
        .i32_sub()
        .global_set(CELLS);
    c.loop_(Empty)
        .global_get(FUEL)
        .i32_eqz()
        .if_(Empty)
        .i32_const(4)
        .global_set(STATUS)
        .i32_const(number)
        .global_set(WHERE)
        .unreachable()
        .end()
        .global_get(FUEL)
        .i32_const(1)
        .i32_sub()
        .global_set(FUEL);
    // One dispatch per block, including backward edges. The outer default
    // block traps on a PC outside the verified CFG.
    let n = plan.order.len() as u32;
    for _ in 0..=n {
        c.block(Empty);
    }
    c.local_get(frame.pc).br_table(0..n, n);
    for (place, &block) in (0..n).zip(&plan.order) {
        let b = &blocks[block];
        if b.id().get() != block as u32 {
            return Err("expected dense block ids".into());
        }
        f.instructions().end();
        for ins in b.instructions() {
            frame.instruction(&mut f, ins, b.id(), layouts.budget)?;
        }
        frame.finish(&mut f.instructions(), b.terminator(), n - place)?;
        if f.byte_len() > anvl_wasm::MAX_MODULE_BYTES {
            return Err("its code is too large".into());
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
