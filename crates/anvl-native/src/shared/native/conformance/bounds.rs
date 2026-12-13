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
