//! Optional range proof for a product of two unsigned array reads.
use super::*;

pub(super) fn prove(g: &Graph<'_>, plan: &mut Plan) {
    for block in &g.f.blocks {
        let End::Guard { check, .. } = block.end else {
            continue;
        };
        let Predicate::BinaryFits {
            operation: B::Multiply,
            left,
            right,
        } = g.f.checks[check as usize].predicate
        else {
            continue;
        };
        let Some(kind @ ScalarType::Unsigned(8 | 16 | 32 | 64)) =
            g.f.types[left as usize].and_then(Ty::scalar_kind)
        else {
            continue;
        };
        // Verified operands have the same type. Two u64 maxima fit in u128.
        let mut fuel = 256;
        if let Some(a) = maximum(g, left, &mut fuel)
            && let Some(b) = maximum(g, right, &mut fuel)
            && u128::from(a) * u128::from(b) <= kind.mask()
        {
            plan.0[check as usize] = true;
        }
    }
}

fn maximum(g: &Graph<'_>, mut r: Reg, fuel: &mut usize) -> Option<u64> {
    while let Def::Operation(_, Op::Copy { source, .. }) = g.defs[r as usize] {
        *fuel = fuel.checked_sub(1)?;
        r = *source;
    }
    let Def::Operation(_, Op::Index { base, .. }) = g.defs[r as usize] else {
        return None;
    };

    // All elements come from a seed or a write. Follow immutable SSA versions,
    // including every incoming argument, never storage identity or a reload.
    // Revisiting the same value adds no new possible source to this union.
    let mut pending = vec![*base];
    let mut seen = std::collections::BTreeSet::new();
    let mut seeded = false;
    let mut max = 0;
    while let Some(v) = pending.pop() {
        *fuel = fuel.checked_sub(1)?;
        if !seen.insert(v) {
            continue;
        }
        match g.defs[v as usize] {
            Def::Parameter(b, _) if b != 0 && !g.incoming[b].is_empty() => {
                if g.incoming[b].len() > fuel.saturating_sub(pending.len()) {
                    return None;
                }
                for &(_, _, edge) in &g.incoming[b] {
                    pending.push(g.before(b, v, edge)?);
                }
            }
            Def::Operation(_, Op::Copy { source, .. }) => pending.push(*source),
            Def::Operation(_, Op::Repeat { seed, .. }) => {
                seeded = true;
                pending.push(*seed);
            }
            Def::Operation(_, Op::ArraySet { base, value, .. }) => {
                pending.extend([*base, *value]);
            }
            Def::Operation(_, Op::Constant { .. }) => max = max.max(g.constant(v)?),
            Def::Operation(
                _,
                Op::Primitive {
                    primitive: Primitive::Binary(B::Remainder),
                    arguments,
                    ..
                },
            ) => max = max.max(g.constant(arguments[1])?.checked_sub(1)?),
            _ => return None,
        }
    }
    seeded.then_some(max)
}

#[cfg(test)]
mod tests {
    use super::super::{tests::lower_case, *};
    use anvl_runtime::{IntegerWidth, Outcome, RuntimeValue};

    fn products(source: &str) -> Vec<bool> {
        let p = lower_case(source);
        let f = &p.program.functions[p.program.entry as usize];
        let plan = Plan::new(f, p.program.target.pointer_width());
        f.checks
            .iter()
            .enumerate()
            .filter_map(|(i, c)| match c.predicate {
                Predicate::BinaryFits {
                    operation: B::Multiply,
                    left,
                    ..
                } if f.types[left as usize].and_then(Ty::scalar_kind)
                    != Some(ScalarType::Usize) =>
                {
                    Some(plan.proven(i as CheckId))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn only_the_indexed_product_in_the_real_loop_is_bounded() {
        let source =
            include_str!("../../../../../examples/basics/bench/kernels/matmul/matmul.anvl")
                .replace("{{NN}}", "144");
        // The two seed multiplications stay checked. Each array element is 0..=9.
        assert_eq!(products(&source), [false, false, true]);
        // Both inputs can now be u64::MAX, even though the seeds still fit.
        assert_eq!(
            products(&source.replace("seed % 10_u64", "18446744073709551615_u64")),
            [false; 3]
        );
    }

    const PAIR: &str = "module main;
        fn main(x:u8,y:u8,i:usize)->u8 !{panic} {
            var a=[0_u8;4]; var b=[0_u8;4];
            a[0_usize]=x%16_u8; b[0_usize]=y%18_u8;
            a[i]*b[i]
        }";

    #[test]
    fn exact_product_limit_and_first_fault() {
        let wide = PAIR.replace("16_u8", "17_u8").replace("18_u8", "17_u8");
        // 15*17 fits exactly. 16*16 overflows by one.
        assert_eq!(products(PAIR), [true]);
        assert_eq!(products(&wide), [false]);
        let byte = |value| RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        };
        let run = |src: &str, x, y, i| {
            let index = RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value: i,
            };
            interpret(
                &lower_case(src),
                &[byte(x), byte(y), index],
                ExecutionLimits::default(),
            )
            .unwrap()
        };
        assert_eq!(
            run(PAIR, 15, 17, 0).outcome(),
            Some(&Outcome::Return(byte(255)))
        );
        for (i, expected) in [(0, PanicPayload::Overflow), (4, PanicPayload::Bounds)] {
            assert!(
                matches!(run(&wide,16,16,i).outcome(), Some(Outcome::Panic(p)) if p.payload()==&expected)
            );
        }
        #[cfg(feature = "native-dev")]
        {
            let checked = |src: &str| {
                native::emit_hosted_llvm(&lower_case(src))
                    .unwrap()
                    .contains("call { i8, i1 } @llvm.umul.with.overflow.i8")
            };
            assert!(!checked(PAIR));
            assert!(checked(&wide));
        }
    }

    #[test]
    fn every_seed_write_and_inout_reload_matters() {
        for bad in [
            PAIR.replace("a=[0_u8", "a=[255_u8")
                .replace("b=[0_u8", "b=[2_u8"),
            PAIR.replace("x%16_u8", "x"),
            PAIR.replace("y%18_u8", "y%x"),
            PAIR.replace("a[i]*", "if x==2_u8 { b[0_usize]=255_u8; }; a[i]*"),
        ] {
            assert_eq!(products(&bad), [false], "{bad}");
        }
        let call = "module main;
            fn change(inout a:[u8;4]) !{panic} { a[0_usize]=255_u8; }
            fn main(i:usize)->u8 !{panic} {
                var a=[3_u8;4]; let b=[2_u8;4]; let old=a;
                change(inout a);
                old[i]*b[i]+a[i]*b[i]
            }";
        assert_eq!(products(call), [true, false]);
    }
}
