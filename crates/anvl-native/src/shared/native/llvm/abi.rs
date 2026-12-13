//! Private SysV calls on both x64 hosts. The runtime bridge and helpers
//! use the platform C ABI. Address results are written into caller storage.
use super::*;

const PAIR: &str = "{ i64, i64 }";

fn result_type(wire: &WireValue) -> &'static str {
    match wire.lanes {
        [Some(_), Some(_)] => PAIR,
        [Some(_), None] => "i64",
        _ => "void",
    }
}

fn supported(r: Repr) -> Result<(), NativeError> {
    if r.scalar_kind().is_some_and(|k| k.float() || k.bits() > 64) {
        Err(NativeError::Unsupported("LLVM scalar type"))
    } else {
        Ok(())
    }
}

impl Emitter<'_> {
    // A small union carries a tag and zero-padded payload. Read only the
    // payload bytes present in the layout, even for odd-sized payloads.
    fn cells(&self, repr: Repr, wire: &WireValue) -> Result<Vec<layout::Cell>, NativeError> {
        let cells = layout::cells(repr, self.layouts);
        if cells.len() != wire.lanes.iter().flatten().count()
            || cells.iter().any(|c| {
                c.indirect.is_some()
                    || !(1..=8).contains(&c.bytes)
                    || c.offset + c.bytes > self.size(repr)
                    || c.ty.is_float()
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
            scratch = self.slot(self.size(repr));
            self.zero(&scratch, self.size(repr));
            self.copy(&scratch, src, repr);
            &scratch
        } else {
            src
        };
        let mut words = Vec::new();
        for (cell, (_, ext)) in self
            .cells(repr, wire)?
            .iter()
            .zip(wire.lanes.iter().flatten())
        {
            let ptr = self.offset(src, cell.offset);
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
        for (cell, word) in cells.iter().zip(words) {
            let ptr = self.offset(dst, cell.offset);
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
        supported(sig.result)?;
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
            supported(repr)?;
            if wire.class == WireClass::Address {
                let name = if mode == ParameterMode::Inout {
                    let v = format!("%inout{inout}");
                    inout += 1;
                    v
                } else {
                    self.fresh()
                };
                args.push(format!("ptr {name}"));
                self.copy(&reg(r), &name, repr);
            } else {
                let mut words = Vec::new();
                for _ in wire.lanes.iter().flatten() {
                    let v = self.fresh();
                    args.push(format!("i64 {v}"));
                    words.push(v);
                }
                self.decode(repr, wire, &reg(r), &words)?;
            }
        }
        writeln!(
            ir,
            "define internal x86_64_sysvcc {} @f{}({}) {{\nentry:",
            result_type(&sig.result_wire),
            self.id,
            args.join(", ")
        )
        .unwrap();
        Ok(())
    }

    pub(super) fn return_value(&mut self, r: Reg) -> Result<(), NativeError> {
        let sig = &self.f.signature;
        if sig.result_wire.class == WireClass::Address {
            self.copy("%return", &reg(r), sig.result);
            self.out.push_str("  ret void\n");
        } else {
            let words = self.encode(sig.result, &sig.result_wire, &reg(r))?;
            match words.as_slice() {
                [] => self.out.push_str("  ret void\n"),
                [v] => writeln!(self.out, "  ret i64 {v}").unwrap(),
                [lo, hi] => {
                    let a = self.inst(format!("insertvalue {PAIR} zeroinitializer, i64 {lo}, 0"));
                    let b = self.inst(format!("insertvalue {PAIR} {a}, i64 {hi}, 1"));
                    writeln!(self.out, "  ret {PAIR} {b}").unwrap();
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
                for word in self.encode(*repr, wire, &value)? {
                    args.push(format!("i64 {word}"));
                }
            }
        }
        self.invoke(&name, &sig, args, &reg(r))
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
        let call = format!("call x86_64_sysvcc {ty} {name}({})", args.join(", "));
        if ty == "void" {
            writeln!(self.out, "  {call}").unwrap();
            if wire.class != WireClass::Address {
                self.zero(dst, self.size(sig.result));
            }
            return Ok(());
        }
        let value = self.inst(call);
        let words = if ty == PAIR {
            vec![
                self.inst(format!("extractvalue {PAIR} {value}, 0")),
                self.inst(format!("extractvalue {PAIR} {value}, 1")),
            ]
        } else {
            vec![value]
        };
        self.decode(sig.result, wire, dst, &words)
    }

    pub(super) fn entry(mut self, ir: &mut String) -> Result<(), NativeError> {
        ir.push_str("define void @anvl_entry() {\nentry:\n");
        let sig = &self.f.signature;
        let mut args = Vec::new();
        for (i, (repr, mode, wire)) in sig.parameters.iter().enumerate() {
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
                let word = self.slot(8);
                self.store("i64", &raw, &word);
                for v in self.encode(*repr, wire, &word)? {
                    args.push(format!("i64 {v}"));
                }
            }
        }
        let result = self.slot(self.size(sig.result));
        self.invoke(&format!("@f{}", self.id), sig, args, &result)?;
        if let Some(k) = sig.result.scalar_kind() {
            let low = match k.bits() {
                0 => "0".to_owned(),
                64 => self.load("i64", &result),
                n => {
                    let value = self.load(&format!("i{n}"), &result);
                    self.inst(format!("zext i{n} {value} to i64"))
                }
            };
            writeln!(
                self.out,
                "  call void @anvl_return_scalar(i64 {}, i64 {low}, i64 0)",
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
        self.finish(ir)
    }
}
