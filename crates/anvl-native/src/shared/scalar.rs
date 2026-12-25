//! Independent bit-level primitive contracts; no SSA/reference evaluators.
use super::{Error, Extension, Primitive, WireClass};
use anvl_runtime::{BinaryOperator as B, IntegerWidth, RuntimeValue, UnaryOperator as U};
use anvl_type::{ConversionPolicy as C, PrimitiveType};

#[cfg(test)]
std::thread_local! { static ROUND_EVEN_MUTATION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

#[cfg(test)]
pub(super) fn round_even_mutation(enabled: bool) {
    ROUND_EVEN_MUTATION.set(enabled);
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScalarType {
    Unit,
    Never,
    Bool,
    Char,
    Signed(u8),
    Unsigned(u8),
    Usize,
    F32,
    F64,
}

impl ScalarType {
    pub(super) fn primitive(ty: PrimitiveType) -> Result<Self, Error> {
        use PrimitiveType::*;
        Ok(match ty {
            Unit => Self::Unit,
            Never => Self::Never,
            Bool => Self::Bool,
            Char => Self::Char,
            I8 => Self::Signed(8),
            I16 => Self::Signed(16),
            I32 => Self::Signed(32),
            I64 => Self::Signed(64),
            I128 => Self::Signed(128),
            U8 => Self::Unsigned(8),
            U16 => Self::Unsigned(16),
            U32 => Self::Unsigned(32),
            U64 => Self::Unsigned(64),
            U128 => Self::Unsigned(128),
            Usize => Self::Usize,
            F32 => Self::F32,
            F64 => Self::F64,
            _ => return Err(Error::Unsupported("non-scalar type")),
        })
    }
    pub const fn wire_class(self) -> WireClass {
        match self {
            Self::Unit | Self::Never => WireClass::Erased,
            Self::F32 => WireClass::Float32,
            Self::F64 => WireClass::Float64,
            Self::Signed(128) | Self::Unsigned(128) => WireClass::IntegerPair,
            _ => WireClass::Integer,
        }
    }
    pub(super) fn extension(self) -> Extension {
        match self {
            Self::Signed(n) if n < 64 => Extension::Sign,
            Self::Unsigned(n) if n < 64 => Extension::Zero,
            Self::Bool | Self::Char => Extension::Zero,
            _ => Extension::None,
        }
    }
    pub(super) fn bits(self) -> u16 {
        match self {
            Self::Unit | Self::Never => 0,
            Self::Bool => 8,
            Self::Char | Self::F32 => 32,
            Self::F64 | Self::Usize => 64,
            Self::Signed(n) | Self::Unsigned(n) => u16::from(n),
        }
    }
    pub(super) fn bytes(self) -> usize {
        usize::from(self.bits()).div_ceil(8)
    }
    pub(super) fn integer(self) -> bool {
        matches!(self, Self::Signed(_) | Self::Unsigned(_) | Self::Usize)
    }
    pub(super) fn signed(self) -> bool {
        matches!(self, Self::Signed(_))
    }
    pub(super) fn float(self) -> bool {
        matches!(self, Self::F32 | Self::F64)
    }
    pub(super) fn mask(self) -> u128 {
        match self.bits() {
            0 => 0,
            128 => u128::MAX,
            n => (1u128 << n) - 1,
        }
    }
    pub(super) fn signed_value(self, bits: u128) -> i128 {
        let shift = 128 - self.bits();
        ((bits << shift) as i128) >> shift
    }
    fn bounds(self) -> (i128, i128) {
        if self.bits() == 128 {
            (i128::MIN, i128::MAX)
        } else {
            let end = 1i128 << (self.bits() - 1);
            (-end, end - 1)
        }
    }
    pub(super) fn valid(self, bits: u128) -> bool {
        match self {
            Self::Never => false,
            Self::Bool => bits <= 1,
            Self::Char => u32::try_from(bits).ok().and_then(char::from_u32).is_some(),
            _ => bits & !self.mask() == 0,
        }
    }
    pub(super) fn encode(self, value: &RuntimeValue) -> Option<u128> {
        let width = |w: IntegerWidth| w.bits() == self.bits();
        let bits = match (self, value) {
            (Self::Unit, RuntimeValue::Unit) => 0,
            (Self::Bool, RuntimeValue::Bool(v)) => u128::from(*v),
            (Self::Char, RuntimeValue::Character(v)) => u128::from(u32::from(*v)),
            (Self::Signed(_), RuntimeValue::Signed { width: w, value })
                if width(*w) && !matches!(w, IntegerWidth::Pointer32 | IntegerWidth::Pointer64) =>
            {
                let (min, max) = self.bounds();
                if !(min..=max).contains(value) {
                    return None;
                }
                *value as u128 & self.mask()
            }
            (Self::Unsigned(_), RuntimeValue::Unsigned { width: w, value })
                if width(*w) && !matches!(w, IntegerWidth::Pointer32 | IntegerWidth::Pointer64) =>
            {
                *value
            }
            (
                Self::Usize,
                RuntimeValue::Unsigned {
                    width: IntegerWidth::Pointer64,
                    value,
                },
            ) => *value,
            (Self::F32, RuntimeValue::Float32(v)) => u128::from(*v),
            (Self::F64, RuntimeValue::Float64(v)) => u128::from(*v),
            _ => return None,
        };
        self.valid(bits).then_some(bits)
    }
    pub(super) fn decode(self, bits: u128) -> Option<RuntimeValue> {
        if !self.valid(bits) {
            return None;
        }
        let width = match self.bits() {
            8 => IntegerWidth::W8,
            16 => IntegerWidth::W16,
            32 => IntegerWidth::W32,
            64 => IntegerWidth::W64,
            _ => IntegerWidth::W128,
        };
        Some(match self {
            Self::Unit => RuntimeValue::Unit,
            Self::Never => return None,
            Self::Bool => RuntimeValue::Bool(bits == 1),
            Self::Char => RuntimeValue::Character(char::from_u32(bits as u32)?),
            Self::Signed(_) => RuntimeValue::Signed {
                width,
                value: self.signed_value(bits),
            },
            Self::Unsigned(_) => RuntimeValue::Unsigned { width, value: bits },
            Self::Usize => RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value: bits,
            },
            Self::F32 => RuntimeValue::Float32(bits as u32),
            Self::F64 => RuntimeValue::Float64(bits as u64),
        })
    }
}

pub(super) fn comparison(op: B) -> bool {
    matches!(
        op,
        B::Equal | B::NotEqual | B::Less | B::LessEqual | B::Greater | B::GreaterEqual
    )
}

pub(super) fn binary_fits(op: B, kind: ScalarType, a: u128, b: u128) -> bool {
    if kind.signed() {
        let (a, b) = (kind.signed_value(a), kind.signed_value(b));
        let n = match op {
            B::Add => a.checked_add(b),
            B::Subtract => a.checked_sub(b),
            B::Multiply => a.checked_mul(b),
            _ => return false,
        };
        let (min, max) = kind.bounds();
        n.is_some_and(|v| (min..=max).contains(&v))
    } else {
        let n = match op {
            B::Add => a.checked_add(b),
            B::Subtract => a.checked_sub(b),
            B::Multiply => a.checked_mul(b),
            _ => return false,
        };
        n.is_some_and(|v| v <= kind.mask())
    }
}

pub(super) fn division_fits(kind: ScalarType, a: u128, b: u128) -> bool {
    !kind.signed() || !(kind.signed_value(a) == kind.bounds().0 && kind.signed_value(b) == -1)
}

pub(super) fn negation_fits(kind: ScalarType, a: u128) -> bool {
    kind.float() || (kind.signed() && kind.signed_value(a) != kind.bounds().0)
}

pub(super) fn canonical_nan(kind: ScalarType, bits: u128) -> u128 {
    match kind {
        ScalarType::F32 if f32::from_bits(bits as u32).is_nan() => 0x7fc0_0000,
        ScalarType::F64 if f64::from_bits(bits as u64).is_nan() => 0x7ff8_0000_0000_0000,
        _ => bits,
    }
}

macro_rules! float_binary {
    ($op:expr,$a:expr,$b:expr,$t:ty) => {{
        let (a, b) = ($a, $b);
        match $op {
            B::Add => (a + b).to_bits() as u128,
            B::Subtract => (a - b).to_bits() as u128,
            B::Multiply => (a * b).to_bits() as u128,
            B::Divide => (a / b).to_bits() as u128,
            B::Remainder => (a % b).to_bits() as u128,
            B::Equal => u128::from(a == b),
            B::NotEqual => u128::from(a != b),
            B::Less => u128::from(a < b),
            B::LessEqual => u128::from(a <= b),
            B::Greater => u128::from(a > b),
            B::GreaterEqual => u128::from(a >= b),
            _ => return None,
        }
    }};
}

pub(super) fn binary(op: B, kind: ScalarType, a: u128, b: u128) -> Option<u128> {
    if kind == ScalarType::F32 {
        return Some(float_binary!(
            op,
            f32::from_bits(a as u32),
            f32::from_bits(b as u32),
            f32
        ));
    }
    if kind == ScalarType::F64 {
        return Some(float_binary!(
            op,
            f64::from_bits(a as u64),
            f64::from_bits(b as u64),
            f64
        ));
    }
    let less = if kind.signed() {
        kind.signed_value(a) < kind.signed_value(b)
    } else {
        a < b
    };
    if comparison(op) {
        return Some(u128::from(match op {
            B::Equal => a == b,
            B::NotEqual => a != b,
            B::Less => less,
            B::LessEqual => less || a == b,
            B::Greater => !less && a != b,
            B::GreaterEqual => !less,
            _ => unreachable!(),
        }));
    }
    if !kind.integer() {
        return None;
    }
    Some(match op {
        B::Add | B::Subtract | B::Multiply => {
            if !binary_fits(op, kind, a, b) {
                return None;
            }
            (match op {
                B::Add => a.wrapping_add(b),
                B::Subtract => a.wrapping_sub(b),
                _ => a.wrapping_mul(b),
            }) & kind.mask()
        }
        B::Divide | B::Remainder => {
            if b == 0 || !division_fits(kind, a, b) {
                return None;
            }
            if kind.signed() {
                let (a, b) = (kind.signed_value(a), kind.signed_value(b));
                (if op == B::Divide { a / b } else { a % b }) as u128 & kind.mask()
            } else if op == B::Divide {
                a / b
            } else {
                a % b
            }
        }
        B::ShiftLeft if b < u128::from(kind.bits()) => a.wrapping_shl(b as u32) & kind.mask(),
        B::ShiftRight if b < u128::from(kind.bits()) => {
            if kind.signed() {
                (kind.signed_value(a) >> (b as u32)) as u128 & kind.mask()
            } else {
                a >> (b as u32)
            }
        }
        B::BitAnd => a & b,
        B::BitOr => a | b,
        B::BitXor => a ^ b,
        _ => return None,
    })
}

pub(super) fn unary(op: U, kind: ScalarType, a: u128) -> Option<u128> {
    Some(match op {
        U::LogicalNot if kind == ScalarType::Bool => u128::from(a == 0),
        U::BitwiseNot if kind.integer() => !a & kind.mask(),
        U::Negate if kind == ScalarType::F32 => (-f32::from_bits(a as u32)).to_bits() as u128,
        U::Negate if kind == ScalarType::F64 => (-f64::from_bits(a as u64)).to_bits() as u128,
        U::Negate if negation_fits(kind, a) => (-kind.signed_value(a)) as u128 & kind.mask(),
        _ => return None,
    })
}

fn rounded_float(source: ScalarType, a: u128, policy: C) -> f64 {
    let x = if source == ScalarType::F32 {
        f64::from(f32::from_bits(a as u32))
    } else {
        f64::from_bits(a as u64)
    };
    match policy {
        C::Trunc | C::Saturating => x.trunc(),
        C::Round => {
            #[cfg(test)]
            if ROUND_EVEN_MUTATION.get() {
                return x.round_ties_even();
            }
            x.round()
        }
        C::Floor => x.floor(),
        C::Ceil => x.ceil(),
        _ => x,
    }
}

// Decode IEEE magnitude before casting: f64::from(u128::MAX) rounds to 2^128.
fn float_magnitude(x: f64) -> Option<(bool, u128)> {
    if !x.is_finite() || x.fract() != 0.0 {
        return None;
    }
    if x == 0.0 {
        return Some((false, 0));
    }
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32 - 1023;
    if !(0..=127).contains(&exponent) {
        return None;
    }
    let significand = u128::from((bits & ((1u64 << 52) - 1)) | (1u64 << 52));
    let magnitude = if exponent >= 52 {
        significand.checked_shl((exponent - 52) as u32)?
    } else {
        significand >> ((52 - exponent) as u32)
    };
    Some((x.is_sign_negative(), magnitude))
}

fn fits_magnitude(target: ScalarType, negative: bool, magnitude: u128) -> bool {
    if target.signed() {
        let max = target.bounds().1 as u128;
        magnitude <= max + u128::from(negative)
    } else {
        (!negative || magnitude == 0) && magnitude <= target.mask()
    }
}

pub(super) fn conversion_valid(source: ScalarType, target: ScalarType, policy: C) -> bool {
    if target.float() {
        return policy == C::Exact && (source.integer() || source.float());
    }
    target.integer()
        && match policy {
            C::Exact => source.integer() || source == ScalarType::Char,
            C::Saturating => source.integer() || source.float(),
            C::Wrapping => source.integer(),
            C::Trunc | C::Round | C::Floor | C::Ceil => source.float(),
            C::Checked => false,
        }
}

pub(super) fn convert(source: ScalarType, target: ScalarType, policy: C, a: u128) -> Option<u128> {
    if !conversion_valid(source, target, policy) {
        return None;
    }
    if target.float() {
        macro_rules! cast {
            ($t:ty) => {{
                if source == ScalarType::F32 {
                    f32::from_bits(a as u32) as $t
                } else if source == ScalarType::F64 {
                    f64::from_bits(a as u64) as $t
                } else if source.signed() {
                    source.signed_value(a) as $t
                } else {
                    a as $t
                }
            }};
        }
        return Some(if target == ScalarType::F32 {
            cast!(f32).to_bits() as u128
        } else {
            cast!(f64).to_bits() as u128
        });
    }
    if !target.integer() {
        return None;
    }
    if policy == C::Wrapping {
        return Some(
            if source.signed() {
                source.signed_value(a) as u128
            } else {
                a
            } & target.mask(),
        );
    }
    let magnitude = if source.float() {
        float_magnitude(rounded_float(source, a, policy))
    } else if source.signed() {
        let n = source.signed_value(a);
        Some((n < 0, n.unsigned_abs()))
    } else {
        Some((false, a))
    };
    if let Some((negative, n)) = magnitude.filter(|(neg, n)| fits_magnitude(target, *neg, *n)) {
        return Some(if negative {
            0u128.wrapping_sub(n) & target.mask()
        } else {
            n
        });
    }
    if policy != C::Saturating {
        return None;
    }
    let (nan, negative) = if source.float() {
        let f = rounded_float(source, a, policy);
        (f.is_nan(), f.is_sign_negative())
    } else {
        (false, magnitude.is_some_and(|(negative, _)| negative))
    };
    Some(if nan {
        0
    } else if target.signed() {
        let (lo, hi) = target.bounds();
        (if negative { lo } else { hi }) as u128 & target.mask()
    } else if negative {
        0
    } else {
        target.mask()
    })
}

pub(super) fn checked_valid(source: ScalarType, target: ScalarType) -> bool {
    (target == ScalarType::Char && source.integer())
        || (target.integer() && (source.integer() || source.float()))
}
/// Exact, non-panicking conversion. No float cast precedes its range proof.
pub(super) fn checked(source: ScalarType, target: ScalarType, a: u128) -> Option<u128> {
    if !checked_valid(source, target) {
        return None;
    }
    if target == ScalarType::Char {
        if source.signed() && source.signed_value(a) < 0 {
            return None;
        }
        return char::from_u32(u32::try_from(a).ok()?).map(|_| a);
    }
    if !source.float() {
        return convert(source, target, C::Exact, a);
    }
    let (negative, n) = float_magnitude(rounded_float(source, a, C::Exact))?;
    if !fits_magnitude(target, negative, n) {
        return None;
    }
    Some(if negative {
        0u128.wrapping_sub(n) & target.mask()
    } else {
        n
    })
}

pub(super) fn evaluate(primitive: &Primitive, kinds: &[ScalarType], args: &[u128]) -> Option<u128> {
    match primitive {
        Primitive::Binary(op) => binary(*op, *kinds.first()?, *args.first()?, *args.get(1)?),
        Primitive::Unary(op) => unary(*op, *kinds.first()?, *args.first()?),
        Primitive::Next => {
            let kind = kinds.first().filter(|kind| kind.integer())?;
            Some(args.first()?.wrapping_add(1) & kind.mask())
        }
        Primitive::Convert {
            source,
            target,
            policy,
        } => convert(*source, *target, *policy, *args.first()?),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_checked_small_integer_and_unicode_domains() {
        for word in 0..=u16::MAX {
            let unsigned = u128::from(word);
            let signed = i128::from(word as i16);
            assert_eq!(
                checked(ScalarType::Unsigned(16), ScalarType::Unsigned(8), unsigned),
                u8::try_from(word).ok().map(u128::from)
            );
            assert_eq!(
                checked(ScalarType::Signed(16), ScalarType::Signed(8), unsigned),
                i8::try_from(signed).ok().map(|n| n as u8 as u128)
            );
            assert_eq!(
                checked(ScalarType::Signed(16), ScalarType::Unsigned(8), unsigned),
                u8::try_from(signed).ok().map(u128::from)
            );
            assert_eq!(
                checked(ScalarType::Unsigned(32), ScalarType::Char, unsigned),
                (!(0xd800..=0xdfff).contains(&word)).then_some(unsigned)
            );
        }
        for (n, valid) in [
            (0x10000, true),
            (0x10ffff, true),
            (0x110000, false),
            (u32::MAX, false),
        ] {
            assert_eq!(
                checked(ScalarType::Unsigned(32), ScalarType::Char, u128::from(n)),
                valid.then_some(u128::from(n))
            );
        }
        for (f, expected) in [
            (0.0, Some(0)),
            (-0.0, Some(0)),
            (255.0, Some(255)),
            (255.9, None),
            (-0.9, None),
            (f64::NAN, None),
            (f64::INFINITY, None),
        ] {
            assert_eq!(
                checked(
                    ScalarType::F64,
                    ScalarType::Unsigned(8),
                    u128::from(f.to_bits())
                ),
                expected
            );
        }
    }

    #[test]
    fn exhaustive_small_integer_contracts_use_wider_arithmetic_as_the_oracle() {
        for a in 0..=255u128 {
            for b in 0..=255u128 {
                for op in [B::Add, B::Subtract, B::Multiply, B::Divide, B::Remainder] {
                    let unsigned = match op {
                        B::Add => Some(a as i32 + b as i32),
                        B::Subtract => Some(a as i32 - b as i32),
                        B::Multiply => Some(a as i32 * b as i32),
                        B::Divide if b != 0 => Some((a / b) as i32),
                        B::Remainder if b != 0 => Some((a % b) as i32),
                        _ => None,
                    };
                    assert_eq!(
                        binary(op, ScalarType::Unsigned(8), a, b),
                        unsigned
                            .filter(|n| (0..=255).contains(n))
                            .map(|n| n as u128)
                    );
                    let (x, y) = (a as u8 as i8 as i32, b as u8 as i8 as i32);
                    let signed = match op {
                        B::Add => Some(x + y),
                        B::Subtract => Some(x - y),
                        B::Multiply => Some(x * y),
                        B::Divide if y != 0 && !(x == -128 && y == -1) => Some(x / y),
                        B::Remainder if y != 0 && !(x == -128 && y == -1) => Some(x % y),
                        _ => None,
                    };
                    assert_eq!(
                        binary(op, ScalarType::Signed(8), a, b),
                        signed
                            .filter(|n| (-128..=127).contains(n))
                            .map(|n| n as u128 & 255)
                    );
                }
            }
        }
        for bits in 0..=65535u128 {
            let signed = bits as u16 as i16 as i32;
            assert_eq!(
                unary(U::Negate, ScalarType::Signed(16), bits),
                (-signed <= 32767).then_some((-signed) as u128 & 65535)
            );
            assert_eq!(
                unary(U::BitwiseNot, ScalarType::Unsigned(16), bits),
                Some(65535 - bits)
            );
            assert_eq!(
                convert(
                    ScalarType::Signed(16),
                    ScalarType::Unsigned(8),
                    C::Saturating,
                    bits
                ),
                Some(signed.clamp(0, 255) as u128)
            );
            assert_eq!(
                convert(
                    ScalarType::Unsigned(16),
                    ScalarType::Signed(8),
                    C::Exact,
                    bits
                ),
                (bits <= 127).then_some(bits)
            );
        }
    }

    #[test]
    fn float_integer_boundaries_do_not_round_the_integer_limit() {
        let unsigned = ScalarType::Unsigned(128);
        let signed = ScalarType::Signed(128);
        for (value, target, expected) in [
            (f64::INFINITY, unsigned, None),
            (f64::NAN, unsigned, None),
            (-0.0, unsigned, Some(0)),
            (2f64.powi(128), unsigned, None),
            (-2f64.powi(127), signed, Some(1u128 << 127)),
            (2f64.powi(127), signed, None),
            (-1.0, unsigned, None),
        ] {
            assert_eq!(
                convert(ScalarType::F64, target, C::Trunc, value.to_bits() as u128),
                expected
            );
        }
        for (kind, bits, canonical) in [
            (ScalarType::F32, 0xff80_0001, 0x7fc0_0000),
            (
                ScalarType::F64,
                0xfff0_0000_0000_0001,
                0x7ff8_0000_0000_0000,
            ),
        ] {
            assert_eq!(canonical_nan(kind, bits), canonical);
        }
        assert!(!conversion_valid(
            ScalarType::F64,
            ScalarType::Unsigned(8),
            C::Wrapping
        ));
        assert!(!conversion_valid(
            ScalarType::Bool,
            ScalarType::F64,
            C::Exact
        ));
        assert_eq!(
            convert(ScalarType::Char, ScalarType::Unsigned(8), C::Exact, 0x1f600),
            None
        );
    }
}
