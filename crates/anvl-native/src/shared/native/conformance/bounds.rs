use super::*;
use ::object::{Object, ObjectSection, ObjectSymbol, RelocationTarget};
use anvl_runtime::{IntegerWidth, Outcome, RuntimeValue};

// Check the actual object. Executing an in-range access alone cannot tell
// whether the compiler removed its branch to the cold panic block.
fn panic_calls(artifact: &Artifact<'_>) -> usize {
    let file = ::object::File::parse(artifact.object_bytes()).unwrap();
    file.section_by_name(".text")
        .unwrap()
        .relocations()
        .filter(|(_, r)| {
            let RelocationTarget::Symbol(id) = r.target() else {
                return false;
            };
            file.symbol_by_index(id).unwrap().name().unwrap() == "anvl_panic_bridge"
        })
        .count()
}

fn index(x: u64) -> anvl_runtime::MachineInput {
    input([RuntimeValue::Unsigned {
        width: IntegerWidth::Pointer64,
        value: x.into(),
    }])
}

#[test]
fn an_unsigned_branch_proves_only_its_own_index_on_the_bounded_path() {
    for (body, calls) in [
        ("if x < 4_usize { xs[x] } else { 0_u32 }", 0),
        ("if x >= 4_usize { 0_u32 } else { xs[x] }", 0),
        ("if x <= 3_usize { xs[x] } else { 0_u32 }", 0),
        ("if x <= 4_usize { xs[x] } else { 0_u32 }", 1),
        ("if x < 4_usize { 0_u32 } else { xs[x] }", 1),
        (
            "if x <= 18446744073709551615_usize { xs[x] } else { 0_u32 }",
            1,
        ),
        ("let i = if x < 4_usize { x } else { 4_usize }; xs[i]", 1),
        ("if x < 4_usize { xs[x | 4_usize] } else { 0_u32 }", 1),
    ] {
        let p = lowered(&format!(
            "module main; fn main(x:usize)->u32 !{{panic}} {{
                let xs = [11_u32,13_u32,17_u32,19_u32]; {body}
            }}"
        ));
        let artifact = compile(&p, &Options::default()).unwrap();
        assert_eq!(panic_calls(&artifact), calls, "{body}");
        let linked = artifact.link(NonZeroUsize::MIN).unwrap();
        for x in [0, 3, 4, u64::MAX] {
            let input = index(x);
            assert_eq!(
                linked.execute(&input).unwrap().observation,
                interpret_with_input(&p, &input, ExecutionLimits::default()).unwrap(),
                "{body} at {x}"
            );
        }
    }
}

#[test]
fn a_guard_does_not_prove_a_changed_or_rebound_index() {
    for (body, panics) in [
        ("var i = x; if i < 4_usize { xs[i] } else { 0_u32 }", false),
        (
            "var i = x; if i < 4_usize { i = 4_usize; xs[i] } else { 0_u32 }",
            true,
        ),
        (
            "var i = x; if i < 4_usize { replace(inout i); xs[i] } else { 0_u32 }",
            true,
        ),
        (
            "var i = x;
             if i < 4_usize {
                 loop {
                     let value = xs[i];
                     if i == 4_usize { break value; };
                     i = 4_usize;
                 }
             } else { 0_u32 }",
            true,
        ),
        // NAM-005 forbids active-path shadowing. These scopes do not overlap.
        (
            "if { let i = x; i < 4_usize } { let i = 4_usize; xs[i] } else { 0_u32 }",
            true,
        ),
    ] {
        let p = lowered(&format!(
            "module main;
             fn replace(inout i:usize) {{ i = 4_usize; }}
             fn main(x:usize)->u32 !{{panic}} {{
                 let xs = [11_u32,13_u32,17_u32,19_u32]; {body}
             }}"
        ));
        let artifact = compile(&p, &Options::default()).unwrap();
        assert_eq!(panic_calls(&artifact), usize::from(panics), "{body}");
        let linked = artifact.link(NonZeroUsize::MIN).unwrap();
        let machine = index(3);
        let result = linked.execute(&machine).unwrap();
        if panics {
            assert!(
                matches!(result.observation.outcome(),
                    Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::Bounds),
                "{body}"
            );
        } else {
            assert_eq!(
                result.observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: 19,
                })),
                "{body}"
            );
        }
        assert_eq!(
            result.observation,
            interpret_with_input(&p, &machine, ExecutionLimits::default()).unwrap(),
            "{body}"
        );
    }
}

#[test]
fn proven_constant_and_masked_indices_need_no_panic_branch() {
    let p = lowered(
        "module main; fn main(x:usize)->u32 !{panic} {
            var xs = [11_u32,13_u32,17_u32,19_u32];
            xs[3_usize & x] = xs[2_usize];
            xs[x & 1_usize]
        }",
    );
    for optimization in [Optimization::None, Optimization::Speed] {
        let artifact = compile(
            &p,
            &Options {
                optimization,
                verifier: true,
                ..Options::default()
            },
        )
        .unwrap();
        assert_eq!(panic_calls(&artifact), 0, "{optimization:?}");
        let linked = artifact.link(NonZeroUsize::MIN).unwrap();
        for (x, value) in [(0, 17), (1, 17), (2, 11), (3, 13), (u64::MAX, 13)] {
            let result = linked.execute(&index(x)).unwrap();
            assert_eq!(
                result.observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value,
                })),
                "{optimization:?} x={x}"
            );
        }
    }
}

#[test]
fn unproven_indices_keep_their_bounds_panic_site() {
    for expression in [
        "4_usize",
        "18446744073709551615_usize",
        "x & 4_usize",
        "x % 5_usize",
        "x",
    ] {
        let p = lowered(&format!(
            "module main; fn main(x:usize)->u32 !{{panic}} {{
                var xs = [11_u32,13_u32,17_u32,19_u32];
                xs[x % 4_usize] = 23_u32;
                xs[{expression}]
            }}"
        ));
        let artifact = compile(&p, &Options::default()).unwrap();
        assert_eq!(panic_calls(&artifact), 1, "{expression}");
        let machine = index(4);
        let result = artifact
            .link(NonZeroUsize::MIN)
            .unwrap()
            .execute(&machine)
            .unwrap();
        assert!(matches!(result.observation.outcome(),
            Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::Bounds));
        // The complete observation compares definition and node, too. The
        // earlier safe update must not shift which source site gets reported.
        assert_eq!(
            result.observation,
            interpret_with_input(&p, &machine, ExecutionLimits::default()).unwrap(),
            "{expression}"
        );
    }
}
