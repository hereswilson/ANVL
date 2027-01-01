use super::*;

// Follow inline storage only. A Box edge ends the search, including for
// recursive enums. Cache the result for shared sublayouts.
pub(super) fn tagged_layouts(p: &LoweredProgram) -> Vec<bool> {
    fn visit(p: &LoweredProgram, r: Repr, seen: &mut [Option<bool>]) -> bool {
        let Some(id) = r.aggregate_id().map(|id| id as usize) else {
            return false;
        };
        if let Some(result) = seen[id] {
            return result;
        }
        let l = &p.layouts[id];
        let result = l.enum_schema.is_some()
            || l.array
                .is_some_and(|a| a.count != 0 && visit(p, a.element, seen))
            || l.fields.iter().any(|f| visit(p, f.repr, seen));
        seen[id] = Some(result);
        result
    }
    let mut seen = vec![None; p.layouts.len()];
    (0..p.layouts.len())
        .map(|id| visit(p, Repr::aggregate(id as u32), &mut seen))
        .collect()
}

impl<'a> Emitter<'a> {
    pub(super) fn tagged_id(&self, repr: Repr) -> Option<u32> {
        repr.aggregate_id().filter(|id| self.tagged[*id as usize])
    }

    pub(super) fn copy(&mut self, to: &str, from: &str, repr: Repr) {
        if let Some(id) = self.tagged_id(repr) {
            let stride = self.p.layouts[id as usize].array.map_or(0, |a| a.stride);
            writeln!(
                self.out,
                "  call void @copy{id}(ptr {to}, ptr {from}, i64 {stride})"
            )
            .unwrap();
        } else {
            self.copy_bytes(to, from, self.size(repr));
        }
    }

    fn copy_field(&mut self, offset: usize, repr: Repr) {
        let to = self.offset("%to", offset);
        let from = self.offset("%from", offset);
        self.copy(&to, &from, repr);
    }

    // One routine per affected layout keeps the generated IR linear in the
    // layout graph. Array repeats use a zero source stride.
    pub(super) fn copy_functions(mut self, ir: &mut String) {
        for (id, l) in self.p.layouts.iter().enumerate() {
            if !self.tagged[id] {
                continue;
            }
            writeln!(
                self.out,
                "define internal void @copy{id}(ptr %to, ptr %from, i64 %step) {{\nentry:"
            )
            .unwrap();
            if let Some(schema) = &l.enum_schema {
                let tag = self.load("i32", "%from");
                self.store("i32", &tag, "%to");
                writeln!(self.out, "  switch i32 {tag}, label %invalid [").unwrap();
                for i in 0..schema.variants.len() {
                    writeln!(self.out, "    i32 {i}, label %case{i}").unwrap();
                }
                self.out
                    .push_str("  ]\ninvalid:\n  call void @llvm.trap()\n  unreachable\n");
                for (i, v) in schema.variants.iter().enumerate() {
                    writeln!(self.out, "case{i}:").unwrap();
                    if let Some(payload) = v.payload {
                        self.copy_field(schema.payload_offset, payload);
                    }
                    self.out.push_str("  ret void\n");
                }
            } else if let Some(a) = l.array {
                self.out.push_str(
                    "  br label %loop\nloop:\n  %i = phi i64 [ 0, %entry ], [ %next, %loop ]\n",
                );
                let src = self.inst("mul i64 %i, %step");
                let dst = self.inst(format!("mul i64 %i, {}", a.stride));
                let from = self.inst(format!("getelementptr i8, ptr %from, i64 {src}"));
                let to = self.inst(format!("getelementptr i8, ptr %to, i64 {dst}"));
                self.copy(&to, &from, a.element);
                writeln!(self.out,"  %next = add i64 %i, 1\n  %more = icmp ult i64 %next, {}\n  br i1 %more, label %loop, label %done\ndone:\n  ret void",a.count).unwrap();
            } else {
                for field in &l.fields {
                    self.copy_field(field.offset, field.repr);
                }
                self.out.push_str("  ret void\n");
            }
            self.out.push_str("}\n");
        }
        ir.push_str(&self.out);
    }

    fn aggregate_layout(&self, r: Reg) -> Result<&'a Layout, NativeError> {
        let id = self
            .repr(r)
            .aggregate_id()
            .ok_or(NativeError::Invalid("aggregate layout"))?;
        Ok(&self.p.layouts[id as usize])
    }

    pub(super) fn aggregate(&mut self, op: &Op) -> Result<(), NativeError> {
        match *op {
            Op::Repeat { result, seed } => {
                let layout = self.aggregate_layout(result)?;
                let array = layout.array.ok_or(NativeError::Invalid("repeat type"))?;
                if layout.size == 0 {
                    return Ok(());
                }
                if let Some(id) = self.tagged_id(self.repr(result)) {
                    writeln!(
                        self.out,
                        "  call void @copy{id}(ptr {}, ptr {}, i64 0)",
                        reg(result),
                        reg(seed)
                    )
                    .unwrap();
                    return Ok(());
                }
                // A byte fills the entire stride. Read the evaluated seed
                // once, before writing any part of the destination.
                if array.element == Repr::scalar(ScalarType::Unsigned(8))
                    && array.stride == 1
                    && layout.size == array.count
                {
                    let value = self.load("i8", &reg(seed));
                    writeln!(
                        self.out,
                        "  call void @llvm.memset.p0.i64(ptr {}, i8 {value}, i64 {}, i1 false)",
                        reg(result),
                        layout.size
                    )
                    .unwrap();
                    return Ok(());
                }
                // Only Copy elements reach Repeat. Double the initialized
                // prefix, including stride padding, then fill the final tail.
                let dst = reg(result);
                self.zero(&dst, array.stride);
                self.copy(&dst, &reg(seed), array.element);
                let mut filled = array.stride;
                while filled < layout.size {
                    let bytes = filled.min(layout.size - filled);
                    let next = self.offset(&dst, filled);
                    self.copy_bytes(&next, &dst, bytes);
                    filled += bytes;
                }
            }
            Op::Index {
                result,
                base,
                index,
                ..
            }
            | Op::IndexAddress {
                result,
                base,
                index,
                ..
            }
            | Op::ArraySet {
                result,
                base,
                index,
                ..
            } => {
                let address = matches!(op, Op::IndexAddress { .. });
                let layout = if address {
                    let id = self
                        .repr(base)
                        .pointee()
                        .and_then(Repr::aggregate_id)
                        .ok_or(NativeError::Invalid("indexed array address"))?;
                    &self.p.layouts[id as usize]
                } else {
                    self.aggregate_layout(base)?
                };
                let array = layout.array.ok_or(NativeError::Invalid("array type"))?;
                // The shared verifier requires a usize index and a dominating
                // bounds guard for this exact index and array length.
                let i = self.load("i64", &reg(index));
                let offset = self.inst(format!("mul i64 {i}, {}", array.stride));
                if address {
                    if self.repr(result).pointee() != Some(array.element) {
                        return Err(NativeError::Invalid("indexed element address"));
                    }
                    // Use the caller's storage even when the callee never returns.
                    let ptr = self.load("ptr", &reg(base));
                    let element = self.inst(format!("getelementptr i8, ptr {ptr}, i64 {offset}"));
                    self.store("ptr", &element, &reg(result));
                } else if let Op::ArraySet { value, .. } = *op {
                    let dst = if let Some((_, field_offset)) =
                        self.storage.update.filter(|&(r, _)| r == result)
                    {
                        let dst = self.offset("%return", field_offset);
                        self.copy(&dst, &reg(base), self.repr(base));
                        dst
                    } else {
                        let dst = reg(result);
                        if self.slots.root(result) != self.slots.root(base) {
                            self.copy(&dst, &reg(base), self.repr(base));
                        }
                        dst
                    };
                    let element = self.inst(format!("getelementptr i8, ptr {dst}, i64 {offset}"));
                    self.copy(&element, &reg(value), array.element);
                } else {
                    let element =
                        self.inst(format!("getelementptr i8, ptr {}, i64 {offset}", reg(base)));
                    self.copy(&reg(result), &element, array.element);
                }
            }
            Op::Compose { result, fields } => {
                let layout = self.aggregate_layout(result)?;
                let values = self
                    .f
                    .operands(fields)
                    .map_err(|_| NativeError::Invalid("compose fields"))?;
                let dst = reg(result);
                let direct = self.storage.result == Some(result);
                if !direct {
                    self.zero(&dst, layout.size);
                }
                let mut end = 0;
                for (field, &value) in layout.components().zip(values) {
                    if direct {
                        // Plain fields supply their complete representation.
                        // Zero only the gaps, never the forwarded field.
                        if field.offset > end {
                            let gap = self.offset(&dst, end);
                            self.zero(&gap, field.offset - end);
                        }
                        end = field.offset + self.size(field.repr);
                        if self.storage.field == Some((self.slots.root(value), field.offset))
                            || self
                                .storage
                                .update
                                .is_some_and(|(_, offset)| offset == field.offset)
                        {
                            continue;
                        }
                    }
                    let address = self.offset(&dst, field.offset);
                    self.copy(&address, &reg(value), field.repr);
                }
                if direct && end < layout.size {
                    let gap = self.offset(&dst, end);
                    self.zero(&gap, layout.size - end);
                }
            }
            Op::Project {
                result,
                base,
                field,
            } => {
                let component = self
                    .aggregate_layout(base)?
                    .component(field as usize)
                    .ok_or(NativeError::Invalid("project field"))?;
                let source = self.offset(&reg(base), component.offset);
                self.copy(&reg(result), &source, component.repr);
            }
            Op::Variant {
                result,
                ordinal,
                payload,
            } => {
                let layout = self.aggregate_layout(result)?;
                let dst = reg(result);
                self.zero(&dst, layout.size);
                self.store("i32", &ordinal.to_string(), &dst);
                if let Some(value) = payload {
                    let schema = layout
                        .enum_schema
                        .as_ref()
                        .ok_or(NativeError::Invalid("variant layout"))?;
                    let address = self.offset(&dst, schema.payload_offset);
                    self.copy(&address, &reg(value), self.repr(value));
                }
            }
            Op::ReadTag { result, base } => {
                let tag = self.load("i32", &reg(base));
                self.store("i32", &tag, &reg(result));
            }
            Op::Payload { result, base, .. } => {
                // The verified tag comparison dominates this active payload read.
                let schema = self
                    .aggregate_layout(base)?
                    .enum_schema
                    .as_ref()
                    .ok_or(NativeError::Invalid("payload layout"))?;
                let source = self.offset(&reg(base), schema.payload_offset);
                self.copy(&reg(result), &source, self.repr(result));
            }
            _ => return Err(NativeError::Unsupported("LLVM aggregate operation")),
        }
        Ok(())
    }
}
