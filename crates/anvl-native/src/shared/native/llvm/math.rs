//! Integer and scalar operations on the shared verifier's established paths.
use super::*;
use anvl_runtime::{BinaryOperator as B, UnaryOperator as U};
use anvl_type::ConversionPolicy as C;

pub(super) fn declarations(out: &mut String) {
    for n in [8, 16, 32, 64] {
        for op in ["sadd", "uadd", "ssub", "usub", "smul", "umul"] {
            writeln!(
                out,
                "declare {{ i{n}, i1 }} @llvm.{op}.with.overflow.i{n}(i{n}, i{n})"
            )
            .unwrap();
        }
    }
}

fn width(k: ScalarType) -> Result<u16, NativeError> {
    if k.float() || !matches!(k.bits(), 8 | 16 | 32 | 64) {
        return Err(NativeError::Unsupported("LLVM scalar type"));
    }
    Ok(k.bits())
}

fn binary_name(op: B, signed: bool) -> &'static str {
    match op {
        B::Add => "add",
        B::Subtract => "sub",
        B::Multiply => "mul",
        B::Divide if signed => "sdiv",
        B::Divide => "udiv",
        B::Remainder if signed => "srem",
        B::Remainder => "urem",
        B::BitAnd => "and",
        B::BitOr => "or",
        B::BitXor => "xor",
        B::ShiftLeft => "shl",
        B::ShiftRight if signed => "ashr",
        B::ShiftRight => "lshr",
        B::Equal => "icmp eq",
        B::NotEqual => "icmp ne",
        B::Less if signed => "icmp slt",
        B::Less => "icmp ult",
        B::LessEqual if signed => "icmp sle",
        B::LessEqual => "icmp ule",
        B::Greater if signed => "icmp sgt",
        B::Greater => "icmp ugt",
        B::GreaterEqual if signed => "icmp sge",
        B::GreaterEqual => "icmp uge",
    }
}

impl Emitter<'_> {
    fn math_kind(&self, r: Reg) -> Result<ScalarType, NativeError> {
        self.repr(r)
            .scalar_kind()
            .ok_or(NativeError::Unsupported("LLVM scalar operand"))
    }

    fn math_load(&mut self, r: Reg) -> Result<(ScalarType, String), NativeError> {
        let k = self.math_kind(r)?;
        let n = width(k)?;
        Ok((k, self.load(&format!("i{n}"), &reg(r))))
    }

    fn math_resize(&mut self, k: ScalarType, v: String, to: u16) -> String {
        let n = k.bits();
        if n == to {
            return v;
        }
        let op = if n > to {
            "trunc"
        } else if k.signed() {
            "sext"
        } else {
            "zext"
        };
        self.inst(format_args!("{op} i{n} {v} to i{to}"))
    }

    pub(super) fn predicate(&mut self, check: CheckId) -> Result<String, NativeError> {
        Ok(match self.f.checks[check as usize].predicate {
            Predicate::True(r) => {
                let (_, v) = self.math_load(r)?;
                self.inst(format_args!("icmp eq i8 {v}, 1"))
            }
            Predicate::InBounds { index, length } => {
                let (_, v) = self.math_load(index)?;
                self.inst(format_args!("icmp ult i64 {v}, {length}"))
            }
            Predicate::Nonzero(r) => {
                let (k, v) = self.math_load(r)?;
                self.inst(format_args!("icmp ne i{} {v}, 0", k.bits()))
            }
            Predicate::BinaryFits {
                operation,
                left,
                right,
            } => {
                let (k, a) = self.math_load(left)?;
                let (_, b) = self.math_load(right)?;
                let n = k.bits();
                let sign = if k.signed() { "s" } else { "u" };
                let op = binary_name(operation, k.signed());
                writeln!(self.out, "  %checked{check} = call {{ i{n}, i1 }} @llvm.{sign}{op}.with.overflow.i{n}(i{n} {a}, i{n} {b})").unwrap();
                let overflow = self.inst(format_args!(
                    "extractvalue {{ i{n}, i1 }} %checked{check}, 1"
                ));
                self.inst(format_args!("xor i1 {overflow}, true"))
            }
            Predicate::DivisionFits { left, right } => {
                let fits = self.math_negation_fits(left)?;
                let (k, b) = self.math_load(right)?;
                let other = self.inst(format_args!("icmp ne i{} {b}, -1", k.bits()));
                self.inst(format_args!("or i1 {fits}, {other}"))
            }
            Predicate::NegationFits(r) => self.math_negation_fits(r)?,
            Predicate::ShiftFits { value, count } => {
                // Compare the full count, including negative bit patterns, before resizing.
                let limit = width(self.math_kind(value)?)?;
                let (k, b) = self.math_load(count)?;
                self.inst(format_args!("icmp ult i{} {b}, {limit}", k.bits()))
            }
            Predicate::ConversionFits {
                source,
                target,
                policy: C::Exact,
            } => self.math_fits(source, target)?,
            Predicate::ConversionFits { .. } => {
                return Err(NativeError::Unsupported("LLVM conversion policy"));
            }
        })
    }

    fn math_negation_fits(&mut self, r: Reg) -> Result<String, NativeError> {
        let (k, v) = self.math_load(r)?;
        let n = k.bits();
        let min = -(1i128 << (n - 1));
        Ok(self.inst(format_args!("icmp ne i{n} {v}, {min}")))
    }

    // A signed intermediate wide enough for every admitted input, including u64::MAX.
    // Only comparisons and selects use this width. The wire representation is unchanged.
    fn math_range(&mut self, k: ScalarType, v: String, target: ScalarType) -> (String, i128, i128) {
        let (lo, hi) = if target == ScalarType::Char {
            (0, 0x10ffff)
        } else if target.signed() {
            let limit = 1i128 << (target.bits() - 1);
            (-limit, limit - 1)
        } else {
            (0, target.mask() as i128)
        };
        (self.math_resize(k, v, 128), lo, hi)
    }

    fn math_fits(&mut self, source: Reg, target: ScalarType) -> Result<String, NativeError> {
        width(target)?;
        let (k, v) = self.math_load(source)?;
        let (x, lo, hi) = self.math_range(k, v, target);
        let lower = self.inst(format_args!("icmp sge i128 {x}, {lo}"));
        let upper = self.inst(format_args!("icmp sle i128 {x}, {hi}"));
        let fits = self.inst(format_args!("and i1 {lower}, {upper}"));
        if target != ScalarType::Char {
            return Ok(fits);
        }
        let before = self.inst(format_args!("icmp slt i128 {x}, {}", 0xd800));
        let after = self.inst(format_args!("icmp sgt i128 {x}, {}", 0xdfff));
        let valid = self.inst(format_args!("or i1 {before}, {after}"));
        Ok(self.inst(format_args!("and i1 {fits}, {valid}")))
    }

    fn math_cast(
        &mut self,
        source: Reg,
        target: ScalarType,
        policy: C,
    ) -> Result<String, NativeError> {
        let n = width(target)?;
        let (k, v) = self.math_load(source)?;
        Ok(match policy {
            C::Exact | C::Checked | C::Wrapping => self.math_resize(k, v, n),
            C::Saturating => {
                let (x, lo, hi) = self.math_range(k, v, target);
                let below = self.inst(format_args!("icmp slt i128 {x}, {lo}"));
                let above = self.inst(format_args!("icmp sgt i128 {x}, {hi}"));
                let clamped = self.inst(format_args!("select i1 {below}, i128 {lo}, i128 {x}"));
                let clamped =
                    self.inst(format_args!("select i1 {above}, i128 {hi}, i128 {clamped}"));
                self.inst(format_args!("trunc i128 {clamped} to i{n}"))
            }
            _ => return Err(NativeError::Unsupported("LLVM conversion policy")),
        })
    }

    fn math_binary(&mut self, op: B, left: Reg, right: Reg) -> Result<String, NativeError> {
        if self.math_kind(left)? == ScalarType::Unit {
            return Ok(u8::from(op == B::Equal).to_string());
        }
        let (k, a) = self.math_load(left)?;
        let (other, b) = self.math_load(right)?;
        let n = k.bits();
        // The shared verifier requires the guards to dominate this instruction.
        let b = self.math_resize(other, b, n);
        let name = binary_name(op, k.signed());
        let v = self.inst(format_args!("{name} i{n} {a}, {b}"));
        Ok(if scalar::comparison(op) {
            self.inst(format_args!("zext i1 {v} to i8"))
        } else {
            v
        })
    }

    // TextExtent carries an extra word so the capacity check can see any carry.
    // Only the verified success path may narrow that value to usize.
    fn math_extent(&mut self, r: Reg, target: ScalarType) -> Result<Option<String>, NativeError> {
        Ok(
            (target == ScalarType::Usize && self.math_kind(r)? == ScalarType::Unsigned(128))
                .then(|| self.load("i128", &reg(r))),
        )
    }

    pub(super) fn math(&mut self, op: &Op) -> Result<(), NativeError> {
        let (result, v) = match *op {
            Op::FitsConversion {
                result,
                source,
                target,
            } => {
                let fits = if let Some(size) = self.math_extent(source, target)? {
                    self.inst(format_args!("icmp ule i128 {size}, {}", target.mask()))
                } else {
                    self.math_fits(source, target)?
                };
                (result, self.inst(format_args!("zext i1 {fits} to i8")))
            }
            Op::CheckedCast {
                result,
                source,
                target,
                ..
            } => {
                let cast = if let Some(size) = self.math_extent(source, target)? {
                    self.inst(format_args!("trunc i128 {size} to i64"))
                } else {
                    self.math_cast(source, target, C::Checked)?
                };
                (result, cast)
            }
            Op::Primitive {
                result,
                ref primitive,
                ref arguments,
                ref guards,
            } => {
                let left = arguments[0];
                let v = match *primitive {
                    Primitive::Convert { target, policy, .. } => {
                        self.math_cast(left, target, policy)?
                    }
                    // Each check has one definition and its success edge dominates this use.
                    Primitive::Binary(B::Add | B::Subtract | B::Multiply) => {
                        let n = width(self.math_kind(left)?)?;
                        let check = guards[0];
                        self.inst(format_args!(
                            "extractvalue {{ i{n}, i1 }} %checked{check}, 0"
                        ))
                    }
                    Primitive::Binary(op) => self.math_binary(op, left, arguments[1])?,
                    Primitive::Unary(op) => {
                        let (k, a) = self.math_load(left)?;
                        let n = k.bits();
                        match op {
                            U::LogicalNot => self.inst(format_args!("xor i8 {a}, 1")),
                            U::BitwiseNot => self.inst(format_args!("xor i{n} {a}, -1")),
                            U::Negate => self.inst(format_args!("sub i{n} 0, {a}")),
                        }
                    }
                };
                (result, v)
            }
            _ => return Err(NativeError::Unsupported("LLVM scalar operation")),
        };
        let n = width(self.math_kind(result)?)?;
        self.store(&format!("i{n}"), &v, &reg(result));
        Ok(())
    }
}
