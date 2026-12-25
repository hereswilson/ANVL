//! Scalar operations on canonical i64 cells in the W32 text emitter. Signed
//! integers are sign-extended. Unsigned integers and chars are zero-extended.
//! A float is its bits. A 128-bit integer takes two cells, the low half first.
use anvl_runtime::{BinaryOperator as B, NumericConversion, UnaryOperator as U};
use anvl_type::{ConversionPolicy as Policy, PrimitiveType as T};
use wasm_encoder::{BlockType, Function, Instruction as W, InstructionSink};

const OVERFLOW: i32 = 1;
const DIVIDE_BY_ZERO: i32 = 2;

fn panic_if(f: &mut Function, code: i32) {
    f.instruction(&W::If(BlockType::Empty))
        .instruction(&W::I32Const(code))
        .instruction(&W::GlobalSet(0))
        .instruction(&W::Unreachable)
        .instruction(&W::End);
}

/// Whether an integer type is signed, and its width. A char counts as an
/// unsigned integer of 21 bits. Checked conversions to char test the rest.
#[derive(Clone, Copy)]
struct Integer {
    signed: bool,
    bits: u32,
}

impl Integer {
    fn new(ty: T) -> Option<Self> {
        let (signed, bits) = match ty {
            T::I8 => (true, 8),
            T::I16 => (true, 16),
            T::I32 => (true, 32),
            T::I64 => (true, 64),
            T::I128 => (true, 128),
            T::U8 => (false, 8),
            T::U16 => (false, 16),
            T::U32 | T::Usize => (false, 32),
            T::U64 => (false, 64),
            T::U128 => (false, 128),
            T::Char => (false, 21),
            _ => return None,
        };
        Some(Self { signed, bits })
    }

    /// The least and greatest value, sign-extended to 128 bits. The greatest
    /// u128 wraps to -1, which has the right cells.
    fn bounds(self) -> (i128, i128) {
        let unused = 128 - self.bits;
        if self.signed {
            (i128::MIN >> unused, i128::MAX >> unused)
        } else {
            (0, (u128::MAX >> unused) as i128)
        }
    }

    fn holds_every(self, other: Self) -> bool {
        match (self.signed, other.signed) {
            (true, false) => other.bits < self.bits,
            (false, true) => false,
            _ => other.bits <= self.bits,
        }
    }
}

pub(super) fn cells(value: i128) -> [i64; 2] {
    [value as i64, (value >> 64) as i64]
}

fn guard_division(f: &mut Function, dividend: u32, divisor: u32, min: i64) {
    // Wasm div_s traps on MIN / -1 and rem_s returns zero. Both are ANVL overflow.
    f.instruction(&W::LocalGet(dividend))
        .instruction(&W::I64Const(min))
        .instruction(&W::I64Eq)
        .instruction(&W::LocalGet(divisor))
        .instruction(&W::I64Const(-1))
        .instruction(&W::I64Eq)
        .instruction(&W::I32And);
    panic_if(f, OVERFLOW);
}

pub(super) fn unary(f: &mut Function, op: U, ty: &T, operand: &[u32]) -> Result<(), String> {
    let unsupported = || format!("unsupported unary {op:?} on {ty:?}");
    match (op, ty) {
        (U::LogicalNot, T::Bool) => {
            f.instructions()
                .local_get(operand[0])
                .i64_eqz()
                .i64_extend_i32_u();
        }
        (U::Negate, T::F32 | T::F64) => {
            // Flipping the sign bit negates every float, including zero.
            let sign = if *ty == T::F32 { 1 << 31 } else { i64::MIN };
            f.instructions()
                .local_get(operand[0])
                .i64_const(sign)
                .i64_xor();
        }
        (U::BitwiseNot, _) => {
            let int = Integer::new(*ty).ok_or_else(unsupported)?;
            let mask = if int.signed { -1 } else { int.bounds().1 };
            for (n, mask) in operand.iter().zip(cells(mask)) {
                f.instructions().local_get(*n).i64_const(mask).i64_xor();
            }
        }
        (U::Negate, _) => {
            let int = Integer::new(*ty)
                .filter(|int| int.signed)
                .ok_or_else(unsupported)?;
            let min = cells(int.bounds().0);
            f.instructions().i32_const(1);
            for (n, min) in operand.iter().zip(min) {
                f.instructions()
                    .local_get(*n)
                    .i64_const(min)
                    .i64_eq()
                    .i32_and();
            }
            panic_if(f, OVERFLOW);
            let mut c = f.instructions();
            for (i, n) in operand.iter().enumerate() {
                c.i64_const(0).local_get(*n).i64_sub();
                if i == 1 {
                    // Negating a nonzero low half borrows from the high half.
                    c.local_get(operand[0])
                        .i64_const(0)
                        .i64_ne()
                        .i64_extend_i32_u()
                        .i64_sub();
                }
            }
        }
        _ => return Err(unsupported()),
    }
    Ok(())
}

/// The integer after `operand`, for a count that stops before the top.
pub(super) fn next(f: &mut Function, ty: &T, operand: &[u32]) -> Result<(), String> {
    Integer::new(*ty).ok_or("only an integer has a next number")?;
    let mut c = f.instructions();
    c.local_get(operand[0]).i64_const(1).i64_add();
    if let Some(high) = operand.get(1) {
        // The low half wraps to zero exactly when it was all ones.
        c.local_get(*high)
            .local_get(operand[0])
            .i64_const(-1)
            .i64_eq()
            .i64_extend_i32_u()
            .i64_add();
    }
    Ok(())
}

pub(super) fn binary(
    f: &mut Function,
    op: B,
    ty: &T,
    left: &[u32],
    right: &[u32],
    scratch: u32,
) -> Result<(), String> {
    let unsupported = || format!("unsupported binary {op:?} on {ty:?}");
    if matches!(ty, T::F32 | T::F64) {
        return float_binary(&mut f.instructions(), op, *ty == T::F32, left[0], right[0])
            .ok_or_else(unsupported);
    }
    let int = Integer::new(*ty).ok_or_else(unsupported)?;
    let (&[left], &[right]) = (left, right) else {
        return wide_binary(f, op, int, left, right, scratch).ok_or_else(unsupported);
    };
    let (min, max) = int.bounds();
    // Smaller values are exact in 64 bits. U64 uses unsigned Wasm operations.
    let (small, wide) = (int.bits < 64, int.bits == 64 && !int.signed);
    let instruction = match op {
        B::BitAnd => W::I64And,
        B::BitOr => W::I64Or,
        B::BitXor => W::I64Xor,
        B::Less if wide => W::I64LtU,
        B::LessEqual if wide => W::I64LeU,
        B::Greater if wide => W::I64GtU,
        B::GreaterEqual if wide => W::I64GeU,
        B::Less => W::I64LtS,
        B::LessEqual => W::I64LeS,
        B::Greater => W::I64GtS,
        B::GreaterEqual => W::I64GeS,
        _ if *ty == T::Char => return Err(unsupported()),
        B::Add => W::I64Add,
        B::Subtract => W::I64Sub,
        B::Multiply => W::I64Mul,
        B::Divide | B::Remainder => {
            f.instruction(&W::LocalGet(right)).instruction(&W::I64Eqz);
            panic_if(f, DIVIDE_BY_ZERO);
            if int.signed {
                guard_division(f, left, right, min as i64);
            }
            if wide && op == B::Divide {
                W::I64DivU
            } else if wide {
                W::I64RemU
            } else if op == B::Divide {
                W::I64DivS
            } else {
                W::I64RemS
            }
        }
        _ => return Err(unsupported()),
    };
    f.instruction(&W::LocalGet(left))
        .instruction(&W::LocalGet(right))
        .instruction(&instruction);
    match op {
        B::Divide | B::Remainder | B::BitAnd | B::BitOr | B::BitXor => return Ok(()),
        B::Add | B::Subtract if wide => {
            f.instruction(&W::LocalTee(scratch))
                .instruction(&W::LocalGet(left))
                .instruction(&if op == B::Add { W::I64LtU } else { W::I64GtU });
            panic_if(f, OVERFLOW);
        }
        B::Add | B::Subtract | B::Multiply if small => {
            // Counting from the least value, one bound catches both directions.
            f.instruction(&W::LocalTee(scratch));
            if int.signed {
                f.instruction(&W::I64Const(min as i64))
                    .instruction(&W::I64Sub);
            }
            f.instruction(&W::I64Const((max - min) as i64))
                .instruction(&W::I64GtU);
            panic_if(f, OVERFLOW);
        }
        B::Add | B::Subtract => {
            // Adding a negative must decrease the left operand. Subtracting
            // a negative must increase it. A wrap reverses that comparison.
            f.instruction(&W::LocalTee(scratch))
                .instruction(&W::LocalGet(left))
                .instruction(&if op == B::Add { W::I64LtS } else { W::I64GtS })
                .instruction(&W::LocalGet(right))
                .instruction(&W::I64Const(0))
                .instruction(&W::I64LtS)
                .instruction(&W::I32Ne);
            panic_if(f, OVERFLOW);
        }
        B::Multiply => {
            // A nonzero factor must divide the product back to the other
            // factor. Guard the check itself so it cannot trap unclassified.
            f.instruction(&W::LocalSet(scratch))
                .instruction(&W::LocalGet(right))
                .instruction(&W::I64Const(0))
                .instruction(&W::I64Ne)
                .instruction(&W::If(BlockType::Empty));
            if !wide {
                guard_division(f, scratch, right, i64::MIN);
            }
            f.instruction(&W::LocalGet(scratch))
                .instruction(&W::LocalGet(right))
                .instruction(&if wide { W::I64DivU } else { W::I64DivS })
                .instruction(&W::LocalGet(left))
                .instruction(&W::I64Ne);
            panic_if(f, OVERFLOW);
            f.instruction(&W::End);
        }
        _ => {
            f.instruction(&W::I64ExtendI32U);
            return Ok(());
        }
    }
    f.instruction(&W::LocalGet(scratch));
    Ok(())
}

/// Read a float cell as an f64. Every f32 is exact there.
fn float(c: &mut InstructionSink<'_>, single: bool, cell: u32) {
    c.local_get(cell);
    if single {
        c.i32_wrap_i64().f32_reinterpret_i32().f64_promote_f32();
    } else {
        c.f64_reinterpret_i64();
    }
}

/// Compare floats as numbers. A NaN equals nothing and -0.0 equals 0.0.
pub(super) fn float_equal(c: &mut InstructionSink<'_>, single: bool, left: u32, right: u32) {
    float(c, single, left);
    float(c, single, right);
    c.f64_eq();
}

fn float_binary(
    c: &mut InstructionSink<'_>,
    op: B,
    single: bool,
    left: u32,
    right: u32,
) -> Option<()> {
    if !matches!(op, B::Add | B::Subtract | B::Multiply | B::Divide) {
        float(c, single, left);
        float(c, single, right);
        match op {
            B::Less => c.f64_lt(),
            B::LessEqual => c.f64_le(),
            B::Greater => c.f64_gt(),
            B::GreaterEqual => c.f64_ge(),
            _ => return None,
        }
        .i64_extend_i32_u();
        return Some(());
    }
    // Rounding once more from f64 can change an f32 result, so stay in f32.
    for cell in [left, right] {
        c.local_get(cell);
        if single {
            c.i32_wrap_i64().f32_reinterpret_i32();
        } else {
            c.f64_reinterpret_i64();
        }
    }
    match (op, single) {
        (B::Add, true) => c.f32_add(),
        (B::Subtract, true) => c.f32_sub(),
        (B::Multiply, true) => c.f32_mul(),
        (_, true) => c.f32_div(),
        (B::Add, false) => c.f64_add(),
        (B::Subtract, false) => c.f64_sub(),
        (B::Multiply, false) => c.f64_mul(),
        (_, false) => c.f64_div(),
    };
    if single {
        c.i32_reinterpret_f32().i64_extend_i32_u();
    } else {
        c.i64_reinterpret_f64();
    }
    Some(())
}

/// Push whether left < right for two-cell integers.
fn wide_less(c: &mut InstructionSink<'_>, signed: bool, left: &[u32], right: &[u32]) {
    c.local_get(left[1]).local_get(right[1]);
    if signed { c.i64_lt_s() } else { c.i64_lt_u() }
        .local_get(left[1])
        .local_get(right[1])
        .i64_eq()
        .local_get(left[0])
        .local_get(right[0])
        .i64_lt_u()
        .i32_and()
        .i32_or();
}

/// 128-bit integers compare, combine bits, add and subtract. Multiplication
/// and division are not needed for conversions and stay unsupported.
fn wide_binary(
    f: &mut Function,
    op: B,
    int: Integer,
    left: &[u32],
    right: &[u32],
    high: u32,
) -> Option<()> {
    let mut c = f.instructions();
    let (a, b) = (left, right);
    match op {
        B::BitAnd | B::BitOr | B::BitXor => {
            for (a, b) in a.iter().zip(b) {
                c.local_get(*a).local_get(*b);
                match op {
                    B::BitAnd => c.i64_and(),
                    B::BitOr => c.i64_or(),
                    _ => c.i64_xor(),
                };
            }
            return Some(());
        }
        B::Less | B::GreaterEqual => wide_less(&mut c, int.signed, a, b),
        B::Greater | B::LessEqual => wide_less(&mut c, int.signed, b, a),
        B::Add | B::Subtract => {
            let add = op == B::Add;
            let low = |c: &mut InstructionSink<'_>| {
                c.local_get(a[0]).local_get(b[0]);
                if add {
                    c.i64_add()
                } else {
                    c.i64_sub()
                };
            };
            // The low halves carry when the sum wraps below an operand and
            // borrow when the left one is smaller.
            let carry = |c: &mut InstructionSink<'_>| {
                if add {
                    low(c);
                    c.local_get(a[0])
                } else {
                    c.local_get(a[0]).local_get(b[0])
                }
                .i64_lt_u();
            };
            c.local_get(a[1]).local_get(b[1]);
            if add {
                c.i64_add()
            } else {
                c.i64_sub()
            };
            carry(&mut c);
            c.i64_extend_i32_u();
            if add { c.i64_add() } else { c.i64_sub() }.local_tee(high);
            if int.signed {
                // A sum differs in sign from both operands. A difference
                // differs from the left one, and the operands from each other.
                c.local_get(a[1]).i64_xor();
                if add {
                    c.local_get(high).local_get(b[1])
                } else {
                    c.local_get(a[1]).local_get(b[1])
                }
                .i64_xor()
                .i64_and()
                .i64_const(0)
                .i64_lt_s();
            } else {
                // A wrapped sum is below the left operand. A wrapped
                // difference is above it.
                c.local_get(a[1]);
                if add { c.i64_lt_u() } else { c.i64_gt_u() }
                    .local_get(high)
                    .local_get(a[1])
                    .i64_eq();
                carry(&mut c);
                c.i32_and().i32_or();
            }
            panic_if(f, OVERFLOW);
            let mut c = f.instructions();
            low(&mut c);
            c.local_get(high);
            return Some(());
        }
        _ => return None,
    }
    if matches!(op, B::GreaterEqual | B::LessEqual) {
        c.i32_eqz();
    }
    c.i64_extend_i32_u();
    Some(())
}

/// Push one i32 that says whether a cell lies in an inclusive range.
fn within(c: &mut InstructionSink<'_>, cell: u32, least: i64, greatest: i64) {
    c.local_get(cell)
        .i64_const(least)
        .i64_sub()
        .i64_const(greatest.wrapping_sub(least))
        .i64_le_u();
}

fn integer_fits(c: &mut InstructionSink<'_>, from: Integer, to: Integer, value: &[u32]) {
    let (least, greatest) = to.bounds();
    match *value {
        [_, high] if to.bits == 128 => {
            c.local_get(high).i64_const(0).i64_ge_s();
        }
        [low, high] => {
            // The high half may only extend the low half.
            let signed = from.signed && to.signed;
            c.local_get(high);
            if signed {
                c.local_get(low).i64_const(63).i64_shr_s();
            } else {
                c.i64_const(0);
            }
            c.i64_eq();
            within(
                c,
                low,
                if signed { least as i64 } else { 0 },
                greatest as i64,
            );
            c.i32_and();
        }
        _ if from.signed => {
            let greatest = if to.bits < 64 {
                greatest as i64
            } else {
                i64::MAX
            };
            within(c, value[0], least as i64, greatest);
        }
        _ => within(c, value[0], 0, greatest as i64),
    }
}

/// Push a target cell from the low bits of an integer.
fn low_bits(c: &mut InstructionSink<'_>, from: Integer, to: Integer, value: &[u32], cell: usize) {
    if cell == 1 {
        match *value {
            [_, high] => c.local_get(high),
            _ if from.signed => c.local_get(value[0]).i64_const(63).i64_shr_s(),
            _ => c.i64_const(0),
        };
        return;
    }
    c.local_get(value[0]);
    if to.bits < 64 && !to.holds_every(from) {
        let unused = i64::from(64 - to.bits);
        c.i64_const(unused).i64_shl().i64_const(unused);
        if to.signed {
            c.i64_shr_s();
        } else {
            c.i64_shr_u();
        }
    }
}

/// Push one half of a 128-bit integer from an integral f64 in range. Convert
/// the magnitude, then complement it because small negatives need all 128 bits.
fn float_bits(c: &mut InstructionSink<'_>, value: u32, to: Integer, cell: usize) {
    if to.bits < 128 {
        float(c, false, value);
        if to.signed {
            c.i64_trunc_f64_s();
        } else {
            c.i64_trunc_f64_u();
        }
        return;
    }
    let high = |c: &mut InstructionSink<'_>| {
        float(c, false, value);
        c.f64_abs()
            .f64_const((0.5_f64.powi(64)).into())
            .f64_mul()
            .i64_trunc_f64_u();
    };
    let low = |c: &mut InstructionSink<'_>| {
        float(c, false, value);
        c.f64_abs();
        high(c);
        c.f64_convert_i64_u()
            .f64_const((2_f64.powi(64)).into())
            .f64_mul()
            .f64_sub()
            .i64_trunc_f64_u();
    };
    let negative = |c: &mut InstructionSink<'_>| {
        float(c, false, value);
        c.f64_const(0_f64.into()).f64_lt();
    };
    if cell == 0 {
        c.i64_const(0);
        low(c);
        c.i64_sub();
        low(c);
    } else {
        high(c);
        c.i64_const(-1).i64_xor();
        low(c);
        c.i64_eqz().i64_extend_i32_u().i64_add();
        high(c);
    }
    negative(c);
    c.select();
}

/// Leave the converted cells on the stack. A checked conversion pushes the
/// Option's tag first. An exact value outside the target's range panics.
pub(super) fn convert(
    f: &mut Function,
    conv: &NumericConversion,
    value: &[u32],
    some: i64,
    scratch: u32,
) -> Result<(), String> {
    let unsupported = || format!("unsupported conversion {conv:?}");
    let single = |ty| match ty {
        T::F32 => Some(true),
        T::F64 => Some(false),
        _ => None,
    };
    let from = Integer::new(conv.source);
    if let Some(to) = single(conv.target) {
        let mut c = f.instructions();
        match (from, value) {
            (Some(int), &[low, high]) => {
                c.local_get(low)
                    .local_get(high)
                    .i32_const(int.signed.into())
                    .i32_const(to.into())
                    .call(super::WIDE_TO_FLOAT);
                return Ok(());
            }
            (Some(int), _) => {
                c.local_get(value[0]);
                match (to, int.bits == 64 && !int.signed) {
                    (true, true) => c.f32_convert_i64_u(),
                    (true, false) => c.f32_convert_i64_s(),
                    (false, true) => c.f64_convert_i64_u(),
                    (false, false) => c.f64_convert_i64_s(),
                };
            }
            _ => {
                float(
                    &mut c,
                    single(conv.source).ok_or_else(unsupported)?,
                    value[0],
                );
                if to {
                    c.f32_demote_f64();
                }
            }
        }
        if to {
            c.i32_reinterpret_f32().i64_extend_i32_u();
        } else {
            c.i64_reinterpret_f64();
        }
        return Ok(());
    }

    let to = Integer::new(conv.target).ok_or_else(unsupported)?;
    let words = if to.bits == 128 { 2 } else { 1 };
    let (least, greatest) = to.bounds();
    // A float is rounded once into the next scratch cell, where zero later
    // replaces a value out of range so that converting it cannot trap.
    let rounded = scratch + 1;
    let always = if let Some(from) = from {
        to.holds_every(from) && conv.target != T::Char
    } else {
        let mut c = f.instructions();
        let single = single(conv.source).ok_or_else(unsupported)?;
        float(&mut c, single, value[0]);
        match conv.policy {
            Policy::Floor => c.f64_floor(),
            Policy::Ceil => c.f64_ceil(),
            Policy::Round => {
                // The largest f64 below a half rounds ties away from zero
                // without carrying values just under a tie to the next integer.
                c.f64_const(0.5_f64.next_down().into());
                float(&mut c, single, value[0]);
                c.f64_copysign().f64_add().f64_trunc()
            }
            _ => c.f64_trunc(),
        }
        .i64_reinterpret_f64()
        .local_set(rounded);
        false
    };
    let fits = |c: &mut InstructionSink<'_>| {
        if let Some(from) = from {
            if conv.target == T::Char {
                // Exclude the surrogates between two ranges of scalar values.
                within(c, value[0], 0, 0x10ffff);
                within(c, value[0], 0xd800, 0xdfff);
                c.i32_eqz().i32_and();
                if let [_, high] = value {
                    c.local_get(*high).i64_eqz().i32_and();
                }
            } else {
                integer_fits(c, from, to, value);
            }
            return;
        }
        // Every bound is a power of two, so it is exact. NaN fails both tests.
        let power = to.bits - u32::from(to.signed);
        float(c, false, rounded);
        c.f64_const((least as f64).into())
            .f64_ge()
            .local_get(rounded)
            .f64_reinterpret_i64()
            .f64_const(2_f64.powi(power as i32).into())
            .f64_lt()
            .i32_and();
        if conv.policy == Policy::Checked {
            // An exact conversion also rejects a fractional part.
            float(c, false, rounded);
            float(c, conv.source == T::F32, value[0]);
            c.f64_eq().i32_and();
        }
    };
    let converted = |c: &mut InstructionSink<'_>, cell| match from {
        Some(from) => low_bits(c, from, to, value, cell),
        None => float_bits(c, rounded, to, cell),
    };
    match conv.policy {
        Policy::Checked | Policy::Saturating if !always => {
            let mut c = f.instructions();
            fits(&mut c);
            c.i64_extend_i32_u().local_set(scratch);
            if from.is_none() {
                c.local_get(rounded)
                    .i64_const(0)
                    .local_get(scratch)
                    .i32_wrap_i64()
                    .select()
                    .local_set(rounded);
            }
            if conv.policy == Policy::Checked {
                c.i64_const(some)
                    .i64_const(1 - some)
                    .local_get(scratch)
                    .i32_wrap_i64()
                    .select();
            }
            for cell in 0..words {
                converted(&mut c, cell);
                let bound = [least, greatest].map(|bound| cells(bound)[cell]);
                match (conv.policy, from) {
                    (Policy::Checked, _) => {
                        c.i64_const(0);
                    }
                    (_, Some(from)) if !from.signed => {
                        c.i64_const(bound[1]);
                    }
                    (_, Some(_)) => {
                        c.i64_const(bound[0])
                            .i64_const(bound[1])
                            .local_get(value[value.len() - 1])
                            .i64_const(0)
                            .i64_lt_s()
                            .select();
                    }
                    (_, None) => {
                        let single = conv.source == T::F32;
                        c.i64_const(bound[0]).i64_const(bound[1]);
                        float(&mut c, single, value[0]);
                        c.f64_const(0_f64.into()).f64_lt().select().i64_const(0);
                        float_equal(&mut c, single, value[0], value[0]);
                        c.select();
                    }
                }
                c.local_get(scratch).i32_wrap_i64().select();
            }
        }
        Policy::Wrapping | Policy::Saturating => {
            for cell in 0..words {
                converted(&mut f.instructions(), cell);
            }
        }
        policy => {
            if policy == Policy::Checked {
                f.instructions().i64_const(some);
            } else if !always {
                fits(&mut f.instructions());
                f.instructions().i32_eqz();
                panic_if(f, OVERFLOW);
            }
            for cell in 0..words {
                converted(&mut f.instructions(), cell);
            }
        }
    }
    Ok(())
}

/// (low: i64, high: i64, signed: i32, single: i32) -> float cell. Shift the
/// magnitude until its top bit leads a 64-bit word, folding every bit below
/// into the last one. That word rounds once, exactly as all 128 bits would.
pub(super) fn wide_to_float() -> Function {
    const LOW: u32 = 0;
    const HIGH: u32 = 1;
    const SIGNED: u32 = 2;
    const SINGLE: u32 = 3;
    const NEGATIVE: u32 = 4;
    const SHIFT: u32 = 5;
    let mut body = Function::new([(2, wasm_encoder::ValType::I64)]);
    let mut c = body.instructions();
    // All ones for a negative value, which complements and then adds one.
    c.local_get(HIGH)
        .i64_const(63)
        .i64_shr_s()
        .i64_const(0)
        .local_get(SIGNED)
        .select()
        .local_set(NEGATIVE)
        .local_get(HIGH)
        .local_get(NEGATIVE)
        .i64_xor()
        .local_get(NEGATIVE)
        .local_get(LOW)
        .i64_eqz()
        .i64_extend_i32_u()
        .i64_and()
        .i64_add()
        .local_set(HIGH)
        .local_get(LOW)
        .local_get(NEGATIVE)
        .i64_xor()
        .local_get(NEGATIVE)
        .i64_sub()
        .local_set(LOW);
    c.local_get(HIGH)
        .i64_const(0)
        .i64_ne()
        .if_(BlockType::Empty)
        .local_get(HIGH)
        .i64_clz()
        .local_set(SHIFT)
        .local_get(HIGH)
        .local_get(SHIFT)
        .i64_shl()
        // Two shifts because a single shift by 64 would do nothing.
        .local_get(LOW)
        .i64_const(1)
        .i64_shr_u()
        .i64_const(63)
        .local_get(SHIFT)
        .i64_sub()
        .i64_shr_u()
        .i64_or()
        .local_get(LOW)
        .local_get(SHIFT)
        .i64_shl()
        .i64_const(0)
        .i64_ne()
        .i64_extend_i32_u()
        .i64_or()
        .local_set(LOW)
        .i64_const(64)
        .local_get(SHIFT)
        .i64_sub()
        .local_set(SHIFT)
        .end();
    // Scale by adding to the exponent of 1.0. SHIFT is zero for a small value.
    for (single, bias, fraction) in [(true, 127, 23), (false, 1023, 52)] {
        if single {
            c.local_get(SINGLE).if_(BlockType::Empty);
        }
        c.local_get(LOW);
        if single {
            c.f32_convert_i64_u();
        } else {
            c.f64_convert_i64_u();
        }
        c.local_get(SHIFT)
            .i64_const(bias)
            .i64_add()
            .i64_const(fraction)
            .i64_shl();
        if single {
            c.i32_wrap_i64()
                .f32_reinterpret_i32()
                .f32_mul()
                .i32_reinterpret_f32()
                .i64_extend_i32_u();
        } else {
            c.f64_reinterpret_i64().f64_mul().i64_reinterpret_f64();
        }
        c.local_get(NEGATIVE)
            .i64_const(if single { 1 << 31 } else { i64::MIN })
            .i64_and()
            .i64_or();
        if single {
            c.return_().end();
        }
    }
    c.end();
    body
}
