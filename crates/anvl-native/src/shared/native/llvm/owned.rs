//! Hosted text and Box operations use the same allocation and drop protocol as Cranelift.
use super::*;
use anvl_runtime::AllocationOperation as A;
use anvl_ssa::PatternStep;
use rustc_hash::FxHashMap;

impl Emitter<'_> {
    fn owned(&mut self, op: OwnedPrimitive, args: &[&str]) -> String {
        let mut words = ["0"; 5];
        words[..args.len()].copy_from_slice(args);
        self.inst(format!(
            "call i64 @anvl_owned(i64 {}, i64 {})",
            op as u64,
            words.join(", i64 ")
        ))
    }

    fn text_parts(&mut self, r: Reg) -> (String, String) {
        let len = self.offset(&reg(r), 8);
        (self.load("i64", &reg(r)), self.load("i64", &len))
    }

    // Query a scalar's UTF-8 width before the request. Encode it only on success.
    fn text_source(&mut self, r: Reg, encode: bool) -> (String, String) {
        if self.repr(r).scalar_kind() != Some(ScalarType::Char) {
            return self.text_parts(r);
        }
        let scalar = self.load("i32", &reg(r));
        let scalar = self.inst(format!("zext i32 {scalar} to i64"));
        let bytes = if encode {
            let buffer = self.slot(4, 1);
            self.inst(format!("ptrtoint ptr {buffer} to i64"))
        } else {
            "0".to_owned()
        };
        let len = self.owned(OwnedPrimitive::EncodeChar, &[&scalar, &bytes]);
        (bytes, len)
    }

    fn store_text(&mut self, r: Reg, bytes: &str, len: &str, heap: bool) {
        let base = reg(r);
        let length = self.offset(&base, 8);
        let kind = self.offset(&base, 16);
        self.store("i64", bytes, &base);
        self.store("i64", len, &length);
        self.store("i64", if heap { "1" } else { "0" }, &kind);
    }

    pub(super) fn owned_op(&mut self, op: &Op) -> Result<(), NativeError> {
        match *op {
            Op::TextLiteral { result, literal } => {
                let bytes = self.inst(format!("ptrtoint ptr @lit{}_{literal} to i64", self.id));
                let len = self.f.literals[literal as usize].len();
                self.store_text(result, &bytes, &len.to_string(), false);
            }
            Op::TextEqual {
                result,
                left,
                right,
            } => {
                let (a, n) = self.text_parts(left);
                let (b, m) = self.text_parts(right);
                let equal = self.owned(OwnedPrimitive::TextEqual, &[&a, &n, &b, &m]);
                let equal = self.inst(format!("trunc i64 {equal} to i8"));
                self.store("i8", &equal, &reg(result));
            }
            Op::TextLength {
                result,
                source,
                scalars,
            } => {
                let (bytes, len) = self.text_parts(source);
                let count = if scalars {
                    self.owned(OwnedPrimitive::TextScalarCount, &[&bytes, &len])
                } else {
                    len
                };
                self.store("i64", &count, &reg(result));
            }
            Op::TextScalar {
                result,
                source,
                index,
            } => {
                let (bytes, len) = self.text_parts(source);
                let index = self.load("i64", &reg(index));
                let scalar = self.owned(OwnedPrimitive::TextScalarAt, &[&bytes, &len, &index]);
                let scalar = self.inst(format!("trunc i64 {scalar} to i32"));
                self.store("i32", &scalar, &reg(result));
            }
            Op::TextExtent {
                result,
                left,
                right,
            } => {
                // The shared capacity check needs the full sum, including any carry.
                let (_, len) = self.text_source(left, false);
                let mut size = self.inst(format!("zext i64 {len} to i128"));
                if let Some(right) = right {
                    let (_, extra) = self.text_parts(right);
                    let extra = self.inst(format!("zext i64 {extra} to i128"));
                    size = self.inst(format!("add i128 {size}, {extra}"));
                }
                self.store("i128", &size, &reg(result));
            }
            Op::SliceExtent {
                result,
                source,
                start,
                end,
            } => {
                let (bytes, len) = self.text_parts(source);
                // The end first, so that the start is still at hand for the copy.
                let end = self.load("i64", &reg(end));
                let end = self.owned(OwnedPrimitive::TextOffset, &[&bytes, &len, &end]);
                let start = self.load("i64", &reg(start));
                let start = self.owned(OwnedPrimitive::TextOffset, &[&bytes, &len, &start]);
                let missing = self.inst(format!("icmp eq i64 {end}, -1"));
                let reversed = self.inst(format!("icmp ugt i64 {start}, {end}"));
                let absent = self.inst(format!("or i1 {missing}, {reversed}"));
                let size = self.inst(format!("sub i64 {end}, {start}"));
                let size = self.inst(format!("zext i64 {size} to i128"));
                let size = self.inst(format!("select i1 {absent}, i128 -1, i128 {size}"));
                self.store("i128", &size, &reg(result));
            }
            Op::Request {
                result,
                operation,
                extent,
            } => {
                let code = match operation {
                    A::Box => "0",
                    A::TryBox => "1",
                    A::TextClone => "2",
                    A::TryTextClone => "3",
                    A::TextConcat => "4",
                    A::TryTextConcat => "5",
                    A::TextFromChar => "6",
                    A::TextSlice => "8",
                };
                let extent = self.load("i64", &reg(extent));
                let receipt = self.owned(OwnedPrimitive::Request, &[code, &extent]);
                let receipt = self.inst(format!("zext i64 {receipt} to i128"));
                self.store("i128", &receipt, &reg(result));
            }
            Op::Succeeded { result, receipt } => {
                let receipt = self.load("i8", &reg(receipt));
                let success = self.inst(format!("and i8 {receipt}, 1"));
                self.store("i8", &success, &reg(result));
            }
            Op::NewBox {
                result,
                initial,
                receipt,
                ..
            } => {
                let code = layout::type_id(self.repr(result)).to_string();
                let initial = self.inst(format!("ptrtoint ptr {} to i64", reg(initial)));
                let receipt = self.load("i64", &reg(receipt));
                let pointer = self.owned(OwnedPrimitive::NewBox, &[&code, &initial, &receipt]);
                self.store("i64", &pointer, &reg(result));
            }
            Op::NewText {
                result,
                left,
                right,
                receipt,
                ..
            } => {
                let (a, n) = self.text_source(left, true);
                let (b, m) = right.map_or_else(|| ("0".into(), "0".into()), |r| self.text_parts(r));
                let receipt = self.load("i64", &reg(receipt));
                let bytes = self.owned(OwnedPrimitive::NewText, &[&a, &n, &b, &m, &receipt]);
                let len = self.inst(format!("add i64 {n}, {m}"));
                self.store_text(result, &bytes, &len, true);
            }
            Op::NewSlice {
                result,
                source,
                start,
                extent,
                receipt,
                ..
            } => {
                let (bytes, len) = self.text_parts(source);
                let start = self.load("i64", &reg(start));
                let start = self.owned(OwnedPrimitive::TextOffset, &[&bytes, &len, &start]);
                let bytes = self.inst(format!("add i64 {bytes}, {start}"));
                let len = self.load("i64", &reg(extent));
                let receipt = self.load("i64", &reg(receipt));
                let bytes =
                    self.owned(OwnedPrimitive::NewText, &[&bytes, &len, "0", "0", &receipt]);
                self.store_text(result, &bytes, &len, true);
            }
            Op::Contents { result, boxed } => {
                let code = layout::type_id(self.repr(boxed)).to_string();
                let pointer = self.load("i64", &reg(boxed));
                let address = self.owned(OwnedPrimitive::BoxAddress, &[&pointer, &code]);
                let source = self.inst(format!("inttoptr i64 {address} to ptr"));
                self.copy(&reg(result), &source, self.repr(result));
            }
            Op::Unbox { result, boxed } => {
                let code = layout::type_id(self.repr(boxed)).to_string();
                let pointer = self.load("i64", &reg(boxed));
                let address = self.owned(OwnedPrimitive::BoxAddress, &[&pointer, &code]);
                let source = self.inst(format!("inttoptr i64 {address} to ptr"));
                self.copy(&reg(result), &source, self.repr(result));
                self.owned(OwnedPrimitive::Free, &[&address, &code]);
            }
            Op::Drop { value, keep } => {
                let mask = &self.f.drop_masks[keep as usize];
                let paths = mask.iter().map(AsRef::as_ref).collect::<Vec<_>>();
                self.drop_owned(self.repr(value), &reg(value), &paths)?;
            }
            _ => return Err(NativeError::Unsupported("LLVM owned operation")),
        }
        Ok(())
    }

    // A path ending here transferred this whole value. Descend only through
    // partially moved values. The runtime handles every intact subtree.
    fn drop_owned(
        &mut self,
        repr: Repr,
        address: &str,
        keep: &[&[PatternStep]],
    ) -> Result<(), NativeError> {
        if keep.iter().any(|path| path.is_empty()) || !repr.needs_drop(&self.p.layouts) {
            return Ok(());
        }
        let id = repr
            .aggregate_id()
            .ok_or(NativeError::Invalid("drop layout"))?;
        let layout = &self.p.layouts[id as usize];
        if keep.is_empty()
            || layout.box_element.is_some()
            || layout.is_text
            || layout.array.is_some()
        {
            let code = layout::type_id(repr).to_string();
            let ptr = self.inst(format!("ptrtoint ptr {address} to i64"));
            self.owned(OwnedPrimitive::Drop, &[&code, &ptr]);
        } else if let Some(schema) = &layout.enum_schema {
            // Repeated payload types can otherwise multiply partial-drop
            // branches at every nesting level.
            self.drop_budget = self
                .drop_budget
                .checked_sub(schema.variants.len())
                .ok_or(NativeError::Unsupported("LLVM partial drop block budget"))?;
            let paths = keep
                .iter()
                .filter_map(|path| match *path {
                    [PatternStep::VariantPayload, rest @ ..] => Some(rest),
                    _ => None,
                })
                .collect::<Vec<_>>();
            let tag = self.load("i32", address);
            let label = self.fresh().replace('%', "drop.");
            writeln!(self.out, "  switch i32 {tag}, label %{label}.invalid [").unwrap();
            for i in 0..schema.variants.len() {
                writeln!(self.out, "    i32 {i}, label %{label}.{i}").unwrap();
            }
            writeln!(
                self.out,
                "  ]\n{label}.invalid:\n  call void @llvm.trap()\n  unreachable"
            )
            .unwrap();
            for (i, variant) in schema.variants.iter().enumerate() {
                writeln!(self.out, "{label}.{i}:").unwrap();
                if let Some(payload) = variant.payload {
                    let child = self.offset(address, schema.payload_offset);
                    self.drop_owned(payload, &child, &paths)?;
                }
                writeln!(self.out, "  br label %{label}.done").unwrap();
            }
            writeln!(self.out, "{label}.done:").unwrap();
        } else {
            let mut paths = FxHashMap::<u32, Vec<&[PatternStep]>>::default();
            for path in keep {
                if let [PatternStep::Tuple(n) | PatternStep::Field(n), rest @ ..] = *path {
                    paths.entry(*n).or_default().push(rest);
                }
            }
            for (i, field) in layout.fields.iter().enumerate() {
                let child = self.offset(address, field.offset);
                let retained = paths
                    .get(&(i as u32))
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                self.drop_owned(field.repr, &child, retained)?;
            }
        }
        Ok(())
    }
}
