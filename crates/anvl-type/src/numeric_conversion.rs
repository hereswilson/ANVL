use super::PrimitiveType;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConversionPolicy {
    Exact,
    Checked,
    Wrapping,
    Saturating,
    Trunc,
    Round,
    Floor,
    Ceil,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NumericValue {
    Signed(i128),
    Unsigned(u128),
    F32(u32),
    F64(u64),
    Character(char),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConversionResult {
    Value(NumericValue),
    None,
    Overflow,
}

pub fn conversion_is_valid(
    source: PrimitiveType,
    target: PrimitiveType,
    policy: ConversionPolicy,
) -> bool {
    use ConversionPolicy::*;
    use PrimitiveType::*;
    let source_integer = integer_shape(source, 64).is_some();
    let target_integer = integer_shape(target, 64).is_some();
    let source_float = matches!(source, F32 | F64);
    if target == Char {
        return policy == Checked && source_integer;
    }
    if matches!(target, F32 | F64) {
        return policy == Exact && (source_integer || source_float);
    }
    target_integer
        && match policy {
            Exact => source_integer || source == Char,
            Checked | Saturating => source_integer || source_float,
            Wrapping => source_integer,
            Trunc | Round | Floor | Ceil => source_float,
        }
}

/// Effects are portable across both supported pointer widths.
pub fn conversion_can_fail(
    source: PrimitiveType,
    target: PrimitiveType,
    policy: ConversionPolicy,
) -> bool {
    use ConversionPolicy::*;
    if matches!(policy, Checked | Wrapping | Saturating) {
        return false;
    }
    if matches!(policy, Trunc | Round | Floor | Ceil) {
        return true;
    }
    if matches!(target, PrimitiveType::F32 | PrimitiveType::F64) {
        return false;
    }
    [32, 64].into_iter().any(|width| {
        let Some((target_signed, target_bits)) = integer_shape(target, width) else {
            return true;
        };
        if source == PrimitiveType::Char {
            return target_bits < if target_signed { 22 } else { 21 };
        }
        let Some((source_signed, source_bits)) = integer_shape(source, width) else {
            return true;
        };
        match (source_signed, target_signed) {
            (true, false) => true,
            (false, true) => source_bits >= target_bits,
            _ => source_bits > target_bits,
        }
    })
}

pub fn convert_numeric(
    value: NumericValue,
    target: PrimitiveType,
    policy: ConversionPolicy,
    pointer_width: u16,
) -> Option<ConversionResult> {
    use ConversionPolicy::*;
    let source = match value {
        NumericValue::Signed(_) => PrimitiveType::I128,
        NumericValue::Unsigned(_) => PrimitiveType::U128,
        NumericValue::F32(_) => PrimitiveType::F32,
        NumericValue::F64(_) => PrimitiveType::F64,
        NumericValue::Character(_) => PrimitiveType::Char,
    };
    if !conversion_is_valid(source, target, policy) || !matches!(pointer_width, 32 | 64) {
        return None;
    }
    if matches!(target, PrimitiveType::F32 | PrimitiveType::F64) {
        let converted = match target {
            PrimitiveType::F32 => {
                let float = match value {
                    NumericValue::Signed(n) => n as f32,
                    NumericValue::Unsigned(n) => n as f32,
                    NumericValue::F32(bits) => f32::from_bits(bits),
                    NumericValue::F64(bits) => f64::from_bits(bits) as f32,
                    _ => return None,
                };
                NumericValue::F32(if float.is_nan() {
                    0x7fc0_0000
                } else {
                    float.to_bits()
                })
            }
            PrimitiveType::F64 => {
                let float = match value {
                    NumericValue::Signed(n) => n as f64,
                    NumericValue::Unsigned(n) => n as f64,
                    NumericValue::F32(bits) => f32::from_bits(bits) as f64,
                    NumericValue::F64(bits) => f64::from_bits(bits),
                    _ => return None,
                };
                NumericValue::F64(if float.is_nan() {
                    0x7ff8_0000_0000_0000
                } else {
                    float.to_bits()
                })
            }
            _ => return None,
        };
        return Some(ConversionResult::Value(converted));
    }
    if target == PrimitiveType::Char {
        let ordinal = match value {
            NumericValue::Signed(n) => u32::try_from(n).ok(),
            NumericValue::Unsigned(n) => u32::try_from(n).ok(),
            _ => return None,
        };
        return Some(
            ordinal
                .and_then(char::from_u32)
                .map_or(ConversionResult::None, |c| {
                    ConversionResult::Value(NumericValue::Character(c))
                }),
        );
    }
    let (signed, bits) = integer_shape(target, pointer_width)?;
    let float = match value {
        NumericValue::F32(bits) => Some(f64::from(f32::from_bits(bits))),
        NumericValue::F64(bits) => Some(f64::from_bits(bits)),
        _ => None,
    };
    let exact = if let Some(float) = float {
        let rounded = match policy {
            Trunc | Saturating => float.trunc(),
            Round => float.round(),
            Floor => float.floor(),
            Ceil => float.ceil(),
            _ => float,
        };
        let exact = float_integer(rounded, signed, bits);
        if policy == Saturating {
            Some(exact.unwrap_or_else(|| {
                if float.is_nan() {
                    integer_zero(signed)
                } else {
                    integer_bound(signed, bits, float.is_sign_negative())
                }
            }))
        } else {
            exact
        }
    } else {
        let exact = exact_integer(value, signed, bits);
        match policy {
            Wrapping => {
                let raw = match value {
                    NumericValue::Signed(n) => n as u128,
                    NumericValue::Unsigned(n) => n,
                    _ => return None,
                };
                let mask = u128::MAX >> (128 - bits);
                let raw = raw & mask;
                Some(if signed {
                    NumericValue::Signed(((raw << (128 - bits)) as i128) >> (128 - bits))
                } else {
                    NumericValue::Unsigned(raw)
                })
            }
            Saturating => Some(exact.unwrap_or_else(|| {
                integer_bound(signed, bits, matches!(value,NumericValue::Signed(n) if n<0))
            })),
            _ => exact,
        }
    };
    Some(exact.map_or(
        if policy == Checked {
            ConversionResult::None
        } else {
            ConversionResult::Overflow
        },
        ConversionResult::Value,
    ))
}

fn integer_shape(ty: PrimitiveType, pointer_width: u16) -> Option<(bool, u32)> {
    use PrimitiveType::*;
    Some(match ty {
        I8 => (true, 8),
        I16 => (true, 16),
        I32 => (true, 32),
        I64 => (true, 64),
        I128 => (true, 128),
        U8 => (false, 8),
        U16 => (false, 16),
        U32 => (false, 32),
        U64 => (false, 64),
        U128 => (false, 128),
        Usize if matches!(pointer_width, 32 | 64) => (false, u32::from(pointer_width)),
        _ => return None,
    })
}

fn integer_zero(signed: bool) -> NumericValue {
    if signed {
        NumericValue::Signed(0)
    } else {
        NumericValue::Unsigned(0)
    }
}

fn integer_bound(signed: bool, bits: u32, negative: bool) -> NumericValue {
    if signed {
        let max = if bits == 128 {
            i128::MAX
        } else {
            (1_i128 << (bits - 1)) - 1
        };
        NumericValue::Signed(if negative { -max - 1 } else { max })
    } else {
        NumericValue::Unsigned(if negative {
            0
        } else {
            u128::MAX >> (128 - bits)
        })
    }
}

fn exact_integer(value: NumericValue, signed: bool, bits: u32) -> Option<NumericValue> {
    match value {
        NumericValue::Character(c) => {
            exact_integer(NumericValue::Unsigned(u128::from(c)), signed, bits)
        }
        NumericValue::Signed(n) if signed => {
            let NumericValue::Signed(min) = integer_bound(true, bits, true) else {
                return None;
            };
            let NumericValue::Signed(max) = integer_bound(true, bits, false) else {
                return None;
            };
            (min <= n && n <= max).then_some(NumericValue::Signed(n))
        }
        NumericValue::Signed(n) => {
            exact_integer(NumericValue::Unsigned(u128::try_from(n).ok()?), false, bits)
        }
        NumericValue::Unsigned(n) if signed => {
            let NumericValue::Signed(max) = integer_bound(true, bits, false) else {
                return None;
            };
            (n <= max as u128).then_some(NumericValue::Signed(n as i128))
        }
        NumericValue::Unsigned(n) => {
            let NumericValue::Unsigned(max) = integer_bound(false, bits, false) else {
                return None;
            };
            (n <= max).then_some(NumericValue::Unsigned(n))
        }
        _ => None,
    }
}

fn float_integer(value: f64, signed: bool, bits: u32) -> Option<NumericValue> {
    if !value.is_finite() || value.trunc() != value {
        return None;
    }
    let upper = 2.0_f64.powi(if signed { bits - 1 } else { bits } as i32);
    if signed {
        (-upper <= value && value < upper).then_some(NumericValue::Signed(value as i128))
    } else {
        (0.0 <= value && value < upper).then_some(NumericValue::Unsigned(value as u128))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ConversionPolicy::*;
    use ConversionResult::*;
    use PrimitiveType::*;

    #[test]
    fn integer_policies_keep_exact_bounds_and_low_bits() {
        for width in [32, 64] {
            assert_eq!(
                convert_numeric(NumericValue::Unsigned(u128::MAX), I128, Checked, width),
                Some(None)
            );
            assert_eq!(
                convert_numeric(NumericValue::Unsigned(u128::MAX), I128, Wrapping, width),
                Some(Value(NumericValue::Signed(-1)))
            );
            assert_eq!(
                convert_numeric(NumericValue::Signed(i128::MIN), U128, Wrapping, width),
                Some(Value(NumericValue::Unsigned(1_u128 << 127)))
            );
            assert_eq!(
                convert_numeric(NumericValue::Signed(-1), U8, Saturating, width),
                Some(Value(NumericValue::Unsigned(0)))
            );
            assert_eq!(
                convert_numeric(NumericValue::Unsigned(256), U8, Exact, width),
                Some(Overflow)
            );
            assert_eq!(
                convert_numeric(NumericValue::Unsigned(255), U8, Exact, width),
                Some(Value(NumericValue::Unsigned(255)))
            );
        }
    }

    #[test]
    fn float_rounding_and_exact_checks_are_distinct() {
        let f = |x: f64| NumericValue::F64(x.to_bits());
        assert_eq!(
            convert_numeric(f(2.5), I8, Round, 64),
            Some(Value(NumericValue::Signed(3)))
        );
        assert_eq!(
            convert_numeric(f(-2.5), I8, Round, 64),
            Some(Value(NumericValue::Signed(-3)))
        );
        assert_eq!(
            convert_numeric(f(-0.0), U128, Checked, 64),
            Some(Value(NumericValue::Unsigned(0)))
        );
        assert_eq!(convert_numeric(f(1.5), I8, Checked, 64), Some(None));
        assert_eq!(
            convert_numeric(f(f64::NAN), I8, Saturating, 64),
            Some(Value(NumericValue::Signed(0)))
        );
        assert_eq!(
            convert_numeric(f(f64::INFINITY), I8, Trunc, 64),
            Some(Overflow)
        );
        assert_eq!(
            convert_numeric(f(2_f64.powi(128)), U128, Checked, 64),
            Some(None)
        );
        assert_eq!(
            convert_numeric(f(-2_f64.powi(127)), I128, Checked, 64),
            Some(Value(NumericValue::Signed(i128::MIN)))
        );
    }

    #[test]
    fn portable_effects_cover_both_usize_widths() {
        assert!(conversion_can_fail(U64, Usize, Exact));
        assert!(conversion_can_fail(Usize, U32, Exact));
        assert!(!conversion_can_fail(Usize, U64, Exact));
        assert!(!conversion_can_fail(U32, Usize, Exact));
        assert!(!conversion_can_fail(Char, U32, Exact));
        assert!(conversion_can_fail(Char, U16, Exact));
    }

    #[test]
    fn rounded_bounds_and_unicode_scalar_boundaries_are_exact() {
        let f = |x: f64| NumericValue::F64(x.to_bits());
        assert_eq!(convert_numeric(f(127.5), I8, Round, 64), Some(Overflow));
        assert_eq!(
            convert_numeric(f(-128.5), I8, Ceil, 64),
            Some(Value(NumericValue::Signed(-128)))
        );
        assert_eq!(convert_numeric(f(-128.5), I8, Floor, 64), Some(Overflow));
        assert_eq!(
            convert_numeric(f(-0.5), U8, Trunc, 64),
            Some(Value(NumericValue::Unsigned(0)))
        );
        assert_eq!(convert_numeric(f(-0.5), U8, Round, 64), Some(Overflow));
        assert_eq!(
            convert_numeric(NumericValue::Unsigned(0xd800), Char, Checked, 64),
            Some(None)
        );
        assert_eq!(
            convert_numeric(NumericValue::Unsigned(0x10ffff), Char, Checked, 64),
            Some(Value(NumericValue::Character('\u{10ffff}')))
        );
        assert_eq!(
            convert_numeric(NumericValue::Unsigned(0x110000), Char, Checked, 64),
            Some(None)
        );
        assert_eq!(
            convert_numeric(NumericValue::Signed(-1), Char, Checked, 64),
            Some(None)
        );
    }

    #[test]
    fn float_targets_round_and_canonicalize_without_panicking() {
        assert_eq!(
            convert_numeric(NumericValue::Unsigned(16777217), F32, Exact, 64),
            Some(Value(NumericValue::F32(16777216_f32.to_bits())))
        );
        assert_eq!(
            convert_numeric(NumericValue::Unsigned(u128::MAX), F32, Exact, 64),
            Some(Value(NumericValue::F32(f32::INFINITY.to_bits())))
        );
        assert_eq!(
            convert_numeric(NumericValue::F64(0xfff8_0000_0000_0000), F32, Exact, 64),
            Some(Value(NumericValue::F32(0x7fc0_0000)))
        );
        assert_eq!(
            convert_numeric(NumericValue::F32((-0.0_f32).to_bits()), F64, Exact, 64),
            Some(Value(NumericValue::F64((-0.0_f64).to_bits())))
        );
        assert!(!conversion_is_valid(Bool, U8, Exact));
        assert!(!conversion_is_valid(F64, I32, Exact));
        assert!(!conversion_is_valid(F64, I32, Wrapping));
    }
}
