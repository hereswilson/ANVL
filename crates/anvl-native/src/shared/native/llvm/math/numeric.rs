//! Floating-point instructions and the anvl-native-runtime/1 numeric helper.
use super::*;

impl Emitter<'_> {
    // Pass raw bits, including the sign bit of narrow negative integers. The
    // runtime interprets them using the explicit source type, never the host ABI.
    fn numeric_words(&mut self, r: Reg) -> Result<[String; 2], NativeError> {
        let n = width(self.math_kind(r)?)?;
        let addr = reg(r);
        if n == 128 {
            let high = self.offset(&addr, 8);
            return Ok([self.load("i64", &addr), self.load("i64", &high)]);
        }
        let v = self.load(&format!("i{n}"), &addr);
        let lo = if n == 64 {
            v
        } else {
            self.inst(format_args!("zext i{n} {v} to i64"))
        };
        Ok([lo, "0".into()])
    }

    pub(super) fn numeric(
        &mut self,
        slot: &str,
        operation: u64,
        left: Reg,
        right: Option<Reg>,
        target: ScalarType,
        policy: C,
    ) -> Result<(), NativeError> {
        let source = scalar_code(self.math_kind(left)?);
        let target = scalar_code(target);
        let policy = codegen::policy_code(policy);
        let [lo, hi] = self.numeric_words(left)?;
        let [b, c] = match right {
            Some(r) => self.numeric_words(r)?,
            None => ["0".into(), "0".into()],
        };
        // Words 0 and 1 are the result, word 2 is validity. Each check gets a
        // distinct slot so its successful continuation can reuse the result.
        self.allocate(slot, 24, 8);
        writeln!(self.out, "  call void @anvl_numeric(i64 {operation}, i64 {source}, i64 {target}, i64 {policy}, i64 {lo}, i64 {hi}, i64 {b}, i64 {c}, ptr {slot})").unwrap();
        Ok(())
    }

    pub(super) fn numeric_valid(&mut self, slot: &str) -> String {
        let addr = self.offset(slot, 16);
        let valid = self.load("i64", &addr);
        self.inst(format_args!("icmp ne i64 {valid}, 0"))
    }

    pub(super) fn math_float(
        &mut self,
        k: ScalarType,
        primitive: &Primitive,
        args: &[Reg],
    ) -> Result<String, NativeError> {
        let ty = if k == ScalarType::F32 {
            "float"
        } else {
            "double"
        };
        let a = self.load(ty, &reg(args[0]));
        let v = match *primitive {
            Primitive::Unary(U::Negate) => self.inst(format_args!("fneg {ty} {a}")),
            Primitive::Binary(op) => {
                let name = match op {
                    B::Add => "fadd",
                    B::Subtract => "fsub",
                    B::Multiply => "fmul",
                    B::Divide => "fdiv",
                    B::Remainder => "frem",
                    B::Equal => "fcmp oeq",
                    B::NotEqual => "fcmp une",
                    B::Less => "fcmp olt",
                    B::LessEqual => "fcmp ole",
                    B::Greater => "fcmp ogt",
                    B::GreaterEqual => "fcmp oge",
                    _ => return Err(NativeError::Invalid("LLVM float operation")),
                };
                let b = self.load(ty, &reg(args[1]));
                let v = self.inst(format_args!("{name} {ty} {a}, {b}"));
                if scalar::comparison(op) {
                    return Ok(self.inst(format_args!("zext i1 {v} to i8")));
                }
                v
            }
            _ => return Err(NativeError::Invalid("LLVM float primitive")),
        };
        Ok(self.inst(format_args!("bitcast {ty} {v} to i{}", k.bits())))
    }

    pub(super) fn math_canonical_nan(&mut self, source: Reg) -> Result<String, NativeError> {
        let (kind, bits) = self.math_load(source)?;
        let (infinity, canonical) = match kind {
            ScalarType::F32 => (0x7f80_0000u64, 0x7fc0_0000u64),
            ScalarType::F64 => (0x7ff0_0000_0000_0000, 0x7ff8_0000_0000_0000),
            _ => return Err(NativeError::Invalid("LLVM NaN operand")),
        };
        let n = kind.bits();
        // Only NaNs have a magnitude bit pattern greater than +infinity.
        let mask = (1u64 << (n - 1)) - 1;
        let magnitude = self.inst(format_args!("and i{n} {bits}, {mask}"));
        let nan = self.inst(format_args!("icmp ugt i{n} {magnitude}, {infinity}"));
        Ok(self.inst(format_args!(
            "select i1 {nan}, i{n} {canonical}, i{n} {bits}"
        )))
    }
}
