use super::*;

pub(super) struct InputText {
    pub copies: Vec<bool>,
    pub scalars: Value,
}

// In a verified function with one read-only text input, every text register
// originates either at that input or at an operation producing another text.
// Propagate the latter through copies and *every* incoming edge, including
// loop backedges. A join is usable only if no other origin can reach it.
fn copies(f: &Function) -> Result<Vec<bool>, NativeError> {
    let text = Some(f.signature.parameters[0].0);
    let mut copies = vec![false; f.types.len()];
    let mut users = FxHashMap::<Reg, SmallVec<[Reg; 2]>>::default();
    let operands = |list| {
        f.operands(list)
            .map_err(|_| NativeError::Invalid("text operands"))
    };
    for block in &f.blocks {
        for &r in operands(block.parameters)? {
            copies[r as usize] = f.types[r as usize] == text;
        }
        for edge in verify::edges(&block.end) {
            let params = operands(f.blocks[edge.target as usize].parameters)?;
            for (&from, &to) in operands(edge.arguments)?.iter().zip(params) {
                if f.types[to as usize] == text {
                    users.entry(from).or_default().push(to);
                }
            }
        }
    }
    for op in &f.operations {
        if let Op::Copy { result, source } = *op
            && f.types[result as usize] == text
        {
            copies[result as usize] = true;
            users.entry(source).or_default().push(result);
        }
    }
    let mut pending: Vec<_> = users
        .keys()
        .copied()
        .filter(|&r| !copies[r as usize])
        .collect();
    while let Some(source) = pending.pop() {
        if let Some(uses) = users.get(&source) {
            for &r in uses {
                if std::mem::take(&mut copies[r as usize]) {
                    pending.push(r);
                }
            }
        }
    }
    Ok(copies)
}

impl Builder<'_, '_> {
    pub(super) fn prepare_text(&mut self) -> Result<(), NativeError> {
        let copies = copies(self.f)?;
        if !self
            .f
            .operations
            .iter()
            .any(|op| matches!(op, Op::TextScalar { source, .. } if copies[*source as usize]))
        {
            return Ok(());
        }
        let &[pointer, bytes, _] = self.b.block_params(self.blocks[0]) else {
            return Err(NativeError::Invalid("text input layout"));
        };
        let scalars = self.owned(OwnedPrimitive::TextScalarCount, &[pointer, bytes]);
        self.input_text = Some(InputText { copies, scalars });
        Ok(())
    }
    pub(super) fn input_scalars(&self, source: Reg) -> Option<Value> {
        let input = self.input_text.as_ref()?;
        input.copies[source as usize].then_some(input.scalars)
    }
    pub(super) fn text_scalar(
        &mut self,
        source: Reg,
        pointer: Value,
        bytes: Value,
        index: Value,
    ) -> Value {
        let Some(scalars) = self.input_scalars(source) else {
            let v = self.owned(OwnedPrimitive::TextScalarAt, &[pointer, bytes, index]);
            return self.b.ins().ireduce(types::I32, v);
        };
        let present = self.b.create_block();
        let ascii = self.b.create_block();
        let unicode = self.b.create_block();
        let end = self.b.create_block();
        let result = self.b.append_block_param(end, types::I32);
        let none = self.b.ins().iconst(types::I32, -1);
        let in_bounds = self.b.ins().icmp(IntCC::UnsignedLessThan, index, scalars);
        self.b
            .ins()
            .brif(in_bounds, present, &[], end, &[none.into()]);
        self.b.switch_to_block(present);
        let direct = self.b.ins().icmp(IntCC::Equal, bytes, scalars);
        self.b.ins().brif(direct, ascii, &[], unicode, &[]);
        self.b.switch_to_block(ascii);
        let address = self.b.ins().iadd(pointer, index);
        let byte = self
            .b
            .ins()
            .load(types::I8, MemFlagsData::new(), address, 0);
        let scalar = self.b.ins().uextend(types::I32, byte);
        self.b.ins().jump(end, &[scalar.into()]);
        self.b.switch_to_block(unicode);
        let v = self.owned(OwnedPrimitive::TextScalarAt, &[pointer, bytes, index]);
        let scalar = self.b.ins().ireduce(types::I32, v);
        self.b.ins().jump(end, &[scalar.into()]);
        self.b.switch_to_block(end);
        result
    }
}
