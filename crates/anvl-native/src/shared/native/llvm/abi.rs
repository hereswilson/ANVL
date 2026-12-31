//! Private SysV calls on x64 and native register conventions on ARM64. The runtime bridge and helpers
//! use the platform C ABI. Address results are written into caller storage.
use super::*;

fn lane_type(k: ScalarType) -> &'static str {
    match k {
        ScalarType::F32 => "float",
        ScalarType::F64 => "double",
        _ => "i64",
    }
}

fn result_type(wire: &WireValue) -> String {
    match wire.lanes {
        [Some((a, _)), Some((b, _))] => format!("{{ {}, {} }}", lane_type(a), lane_type(b)),
        [Some((k, _)), None] => lane_type(k).into(),
        _ => "void".into(),
    }
}

impl Emitter<'_> {
    fn convention(&self) -> &'static str {
        match self.p.target.register_convention() {
            RegisterConvention::SysV64 => "x86_64_sysvcc",
            _ => "ccc",
        }
    }

    // A small union carries a tag and zero-padded payload. Read only the
    // payload bytes present in the layout, even for odd-sized payloads.
    fn cells(&self, repr: Repr, wire: &WireValue) -> Result<Vec<layout::Cell>, NativeError> {
        let cells = layout::cells(repr, self.layouts);
        if cells.len() != wire.lanes.iter().flatten().count()
            || cells.iter().any(|c| {
                c.indirect.is_some()
                    || !(1..=8).contains(&c.bytes)
                    || c.offset + c.bytes > self.size(repr)
            })
        {
            return Err(NativeError::Unsupported("LLVM register layout"));
        }
        Ok(cells)
    }

    fn encode(
        &mut self,
        repr: Repr,
        wire: &WireValue,
        src: &str,
    ) -> Result<Vec<String>, NativeError> {
        // Form wire words in zeroed scratch storage. Inactive payload
        // bytes in the source must never be loaded, even to mask them off.
        let scratch;
        let src = if self.tagged_id(repr).is_some() {
            scratch = self.slot(self.size(repr), self.alignment(repr));
            self.zero(&scratch, self.size(repr));
            self.copy(&scratch, src, repr);
            &scratch
        } else {
            src
        };
        let mut words = Vec::new();
        for (cell, (kind, ext)) in self
            .cells(repr, wire)?
            .iter()
            .zip(wire.lanes.iter().flatten())
        {
            let ptr = self.offset(src, cell.offset);
            if kind.float() {
                words.push(self.load(lane_type(*kind), &ptr));
                continue;
            }
            let ty = format!("i{}", cell.bytes * 8);
            let value = self.load(&ty, &ptr);
            words.push(if cell.bytes == 8 {
                value
            } else {
                let op = if *ext == Extension::Sign {
                    "sext"
                } else {
                    "zext"
                };
                self.inst(format!("{op} {ty} {value} to i64"))
            });
        }
        Ok(words)
    }

    fn decode(
        &mut self,
        repr: Repr,
        wire: &WireValue,
        dst: &str,
        words: &[String],
    ) -> Result<(), NativeError> {
        let cells = self.cells(repr, wire)?;
        if cells.len() != words.len() {
            return Err(NativeError::Invalid("LLVM word count"));
        }
        if repr.aggregate_id().is_some() {
            self.zero(dst, self.size(repr));
        }
        for ((cell, word), (kind, _)) in cells.iter().zip(words).zip(wire.lanes.iter().flatten()) {
            let ptr = self.offset(dst, cell.offset);
            if kind.float() {
                self.store(lane_type(*kind), word, &ptr);
                continue;
            }
            let ty = format!("i{}", cell.bytes * 8);
            let value = if cell.bytes == 8 {
                word.clone()
            } else {
                self.inst(format!("trunc i64 {word} to {ty}"))
            };
            self.store(&ty, &value, &ptr);
        }
        Ok(())
    }

    pub(super) fn parameters(&mut self, ir: &mut String) -> Result<(), NativeError> {
        let sig = &self.f.signature;
        let mut args = Vec::new();
        if sig.result_wire.class == WireClass::Address {
            args.push("ptr %return".to_owned());
        }
        let mut inout = 0;
        let params = self
            .f
            .operands(self.f.blocks[0].parameters)
            .map_err(|_| NativeError::Invalid("entry parameters"))?;
        for (&r, &(repr, mode, ref wire)) in params.iter().zip(&sig.parameters) {
            if wire.class == WireClass::Address {
                if self.storage.borrows(r) {
                    args.push(format!("ptr {}", reg(r)));
                    continue;
                }
                let name = if mode == ParameterMode::Inout {
                    let v = format!("%inout{inout}");
                    inout += 1;
                    v
                } else {
                    self.fresh()
                };
                args.push(format!("ptr {name}"));
                if self.arrays.ordinal(self.slots.root(r)).is_none() {
                    self.copy(&reg(r), &name, repr);
                }
            } else {
                let mut words = Vec::new();
                for (kind, _) in wire.lanes.iter().flatten() {
                    let v = self.fresh();
                    args.push(format!("{} {v}", lane_type(*kind)));
                    words.push(v);
                }
                self.decode(repr, wire, &reg(r), &words)?;
            }
        }
        writeln!(
            ir,
            "define internal {} {} @f{}({}){} {{\nentry:",
            self.convention(),
            result_type(&sig.result_wire),
            self.id,
            args.join(", "),
            if self.p.stream { " noinline" } else { "" }
        )
        .unwrap();
        Ok(())
    }

    pub(super) fn return_value(&mut self, r: Reg) -> Result<(), NativeError> {
        let sig = &self.f.signature;
        if sig.result_wire.class == WireClass::Address {
            if self.storage.result != Some(r) {
                self.copy("%return", &reg(r), sig.result);
            }
            self.out.push_str("  ret void\n");
        } else {
            let words = self.encode(sig.result, &sig.result_wire, &reg(r))?;
            let ty = result_type(&sig.result_wire);
            match words.as_slice() {
                [] => self.out.push_str("  ret void\n"),
                [v] => writeln!(self.out, "  ret {ty} {v}").unwrap(),
                [lo, hi] => {
                    let [a, b] = sig
                        .result_wire
                        .lanes
                        .map(|lane| lane_type(lane.expect("verified pair").0));
                    let first = self.inst(format!("insertvalue {ty} zeroinitializer, {a} {lo}, 0"));
                    let pair = self.inst(format!("insertvalue {ty} {first}, {b} {hi}, 1"));
                    writeln!(self.out, "  ret {ty} {pair}").unwrap();
                }
                _ => return Err(NativeError::Invalid("LLVM result words")),
            }
        }
        Ok(())
    }

    pub(super) fn call(
        &mut self,
        r: Reg,
        function: Callee,
        arguments: Operands,
    ) -> Result<(), NativeError> {
        let (name, sig) = match function {
            Callee::Direct(id) => (
                format!("@f{id}"),
                self.p.functions[id as usize].signature.clone(),
            ),
            Callee::Indirect(a) => {
                let id = self
                    .repr(a)
                    .aggregate_id()
                    .ok_or(NativeError::Invalid("callee type"))?;
                let sig = self.p.layouts[id as usize]
                    .callable
                    .clone()
                    .ok_or(NativeError::Invalid("callee signature"))?;
                (self.load("ptr", &reg(a)), sig)
            }
        };
        let mut args = Vec::new();
        let inputs = self
            .f
            .call_arguments(arguments)
            .map_err(|_| NativeError::Invalid("call arguments"))?;
        for (arg, (repr, _, wire)) in inputs.iter().zip(&sig.parameters) {
            let value = reg(arg.value);
            // Shared lowering materializes address arguments in a local,
            // including read and take. The register holds its address.
            if wire.class == WireClass::Address {
                args.push(format!("ptr {}", self.load("ptr", &value)));
            } else {
                for (word, (kind, _)) in self
                    .encode(*repr, wire, &value)?
                    .into_iter()
                    .zip(wire.lanes.iter().flatten())
                {
                    args.push(format!("{} {word}", lane_type(*kind)));
                }
            }
        }
        // The checked stream graph permits just one direct self-edge.
        if self.p.stream && function == Callee::Direct(self.id as u32) {
            let depth = self.load("i32", "@stream_depth");
            let ok = self.inst(format!("icmp ult i32 {depth}, 32"));
            let label = self.fresh();
            let label = &label[1..];
            writeln!(self.out, "  br i1 {ok}, label %{label}_call, label %{label}_stop\n{label}_stop:\n  call void @llvm.trap()\n  unreachable\n{label}_call:").unwrap();
            let next = self.inst(format!("add i32 {depth}, 1"));
            self.store("i32", &next, "@stream_depth");
            self.invoke(&name, &sig, args, &reg(r))?;
            self.store("i32", &depth, "@stream_depth");
            Ok(())
        } else {
            self.invoke(&name, &sig, args, &reg(r))
        }
    }

    fn invoke(
        &mut self,
        name: &str,
        sig: &Signature,
        mut args: Vec<String>,
        dst: &str,
    ) -> Result<(), NativeError> {
        let wire = &sig.result_wire;
        if wire.class == WireClass::Address {
            args.insert(0, format!("ptr {dst}"));
        }
        let ty = result_type(wire);
        let call = format!(
            "call {} {ty} {name}({})",
            self.convention(),
            args.join(", ")
        );
        if ty == "void" {
            writeln!(self.out, "  {call}").unwrap();
            if wire.class != WireClass::Address {
                self.zero(dst, self.size(sig.result));
            }
            return Ok(());
        }
        let value = self.inst(call);
        let words = if wire.lanes[1].is_some() {
            vec![
                self.inst(format!("extractvalue {ty} {value}, 0")),
                self.inst(format!("extractvalue {ty} {value}, 1")),
            ]
        } else {
            vec![value]
        };
        self.decode(sig.result, wire, dst, &words)
    }

    pub(super) fn entry(mut self, ir: &mut String) -> Result<usize, NativeError> {
        ir.push_str("define void @anvl_entry() {\nentry:\n");
        let sig = &self.f.signature;
        let mut args = Vec::new();
        for (i, (repr, mode, wire)) in sig.parameters.iter().enumerate() {
            if self.p.stream {
                args.push(self.stream_argument(i)?);
                continue;
            }
            if text_entry(self.p) {
                let raw = self.inst("call i64 @anvl_argument_text()");
                let ptr = self.inst(format!("inttoptr i64 {raw} to ptr"));
                args.push(format!("ptr {ptr}"));
                continue;
            }
            if *mode != ParameterMode::Read || repr.scalar_kind().is_none() {
                return Err(NativeError::Unsupported(
                    "native entry requires read-only scalars or text",
                ));
            }
            if wire.class != WireClass::Erased {
                let raw = self.inst(format!("call i64 @anvl_argument_low(i64 {i})"));
                let word = self.slot(self.size(*repr).max(8), self.alignment(*repr));
                self.store("i64", &raw, &word);
                if wire.lanes[1].is_some() {
                    let high = self.inst(format!("call i64 @anvl_argument_high(i64 {i})"));
                    let ptr = self.offset(&word, 8);
                    self.store("i64", &high, &ptr);
                }
                for (v, (kind, _)) in self
                    .encode(*repr, wire, &word)?
                    .into_iter()
                    .zip(wire.lanes.iter().flatten())
                {
                    args.push(format!("{} {v}", lane_type(*kind)));
                }
            }
        }
        let result = self.slot(self.size(sig.result), self.alignment(sig.result));
        self.invoke(&format!("@f{}", self.id), sig, args, &result)?;
        if let Some(k) = sig.result.scalar_kind() {
            let low = match k.bits() {
                0 => "0".to_owned(),
                64 | 128 => self.load("i64", &result),
                n => {
                    let value = self.load(&format!("i{n}"), &result);
                    self.inst(format!("zext i{n} {value} to i64"))
                }
            };
            let high = if k.bits() == 128 {
                let ptr = self.offset(&result, 8);
                self.load("i64", &ptr)
            } else {
                "0".to_owned()
            };
            writeln!(
                self.out,
                "  call void @anvl_return_scalar(i64 {}, i64 {low}, i64 {high})",
                scalar_code(k)
            )
            .unwrap();
        } else {
            writeln!(
                self.out,
                "  call void @anvl_return_value(i64 {}, ptr {result})",
                layout::type_id(sig.result)
            )
            .unwrap();
        }
        self.out.push_str("  unreachable\n");
        self.finish(ir, true)
    }
}
