use super::*;
use ::object::{Object, ObjectSection, ObjectSymbol, RelocationTarget};

fn lowered(source: &str) -> VerifiedLoweredProgram {
    let mut budget = anvl_semantic::AdmissionBudget::new(
        anvl_semantic::AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap(),
    );
    let source = anvl_elaborate::compile_source_with_admission(
        source.as_bytes(),
        anvl_runtime::TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap();
    let target = if cfg!(windows) {
        Target::WindowsX64V2
    } else {
        Target::LinuxX64V2
    };
    lower_and_verify(
        &source.program,
        target,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap()
}

fn helper_calls(p: &VerifiedLoweredProgram, optimization: Optimization) -> usize {
    let artifact = compile(
        p,
        &Options {
            optimization,
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap();
    let file = ::object::File::parse(artifact.object_bytes()).unwrap();
    file.section_by_name(".text")
        .unwrap()
        .relocations()
        .filter(|(_, r)| {
            let RelocationTarget::Symbol(id) = r.target() else {
                return false;
            };
            file.symbol_by_index(id).unwrap().name().unwrap() == "anvl_owned"
        })
        .count()
}

const LOOP: &str = "module main; fn main()->bool !{panic} {
            var a=[7_u32;128];
            var i=0_usize;
            while i<128_usize {
                a[i]=a[i]+1_u32;
                i=i+1_usize;
            };
            a[0_usize]==8_u32 && a[127_usize]==8_u32
        }";

#[test]
fn array_loop_keeps_one_buffer() {
    let p = lowered(LOOP);
    // For this scalar result, only initialization and whole-array copies
    // call the owned helper. Only initialization should survive.
    assert!(helper_calls(&p, Optimization::None) > 1);
    assert_eq!(helper_calls(&p, Optimization::Speed), 1);
}

// Inspect the generated entry body before backend optimization. In these
// read-only examples the only store is the one inside the repeat-fill loop.
fn fill_stores(seed: &str, optimization: Optimization) -> usize {
    let lowered = lowered(&format!(
        "module main; fn main()->bool !{{panic}} {{
            let a=[{seed};64]; a[15_usize]=={seed}
        }}"
    ));
    let p = &lowered.program;
    let options = Options {
        optimization,
        ..Options::default()
    };
    let target = isa(p.target, &options).unwrap();
    let meta = Metadata {
        layouts: layout::collect(p).unwrap(),
        signatures: p
            .functions
            .iter()
            .map(|f| signature(&f.signature, p.target))
            .collect(),
        site_starts: artifact_identity(p).unwrap().1,
        literal_starts: vec![],
        helper_cc: target.default_call_conv(),
    };
    let mut body = ir::Function::new();
    build_function(
        p,
        p.entry as usize,
        &meta,
        &options,
        &mut body,
        &mut FunctionBuilderContext::new(),
        target.frontend_config(),
    )
    .unwrap();
    body.layout
        .blocks()
        .flat_map(|b| body.layout.block_insts(b))
        .filter(|i| body.dfg.insts[*i].opcode() == ir::Opcode::Store)
        .count()
}

#[test]
fn only_bitwise_zero_seeds_need_no_second_fill() {
    assert_eq!(fill_stores("0_u32", Optimization::None), 1);
    for seed in ["7_u32", "-0.0_f64", "true"] {
        assert_eq!(fill_stores(seed, Optimization::Speed), 1, "{seed}");
    }
    for seed in ["0_u32", "0.0_f64", "false"] {
        assert_eq!(fill_stores(seed, Optimization::Speed), 0, "{seed}");
    }
}

#[cfg(anvl_native_sdk)]
mod execution {
    use super::*;
    use anvl_runtime::{IntegerWidth, MachineInput, MachineLimits, Outcome, RuntimeValue};

    fn check(source: &str, index: Option<u64>, bounds_panic: bool) {
        let p = lowered(source);
        let args = index.map(|i| RuntimeValue::Unsigned {
            width: IntegerWidth::Pointer64,
            value: u128::from(i),
        });
        let input = MachineInput::new(args, [], [], MachineLimits::generous())
            .unwrap()
            .with_sufficient_resources();
        let reference = interpret_with_input(&p, &input, ExecutionLimits::default()).unwrap();
        if bounds_panic {
            assert!(
                matches!(reference.outcome(), Some(Outcome::Panic(info)) if info.payload() == &PanicPayload::Bounds)
            );
        } else {
            assert_eq!(
                reference.outcome(),
                Some(&Outcome::Return(RuntimeValue::Bool(true)))
            );
        }
        for optimization in [Optimization::None, Optimization::Speed] {
            let result = compile(
                &p,
                &Options {
                    optimization,
                    ..Options::default()
                },
            )
            .unwrap()
            .link(NonZeroUsize::MIN)
            .unwrap()
            .execute(&input)
            .unwrap();
            assert_eq!(result.observation, reference, "{optimization:?}, {index:?}");
        }
    }

    #[test]
    fn repeated_seeds_preserve_negative_zero_and_nonzero_members() {
        check(
            "module main; fn main()->bool !{panic} {
            let negative=[-0.0_f64;16];
            let positive=[0.0_f64;16];
            let nonzero=[7_u32;16];
            let zero=[0_u32;16];
            1.0_f64/negative[15_usize]<0.0_f64 && 1.0_f64/positive[15_usize]>0.0_f64 &&
            nonzero[15_usize]==7_u32 && zero[15_usize]==0_u32
        }",
            None,
            false,
        );
    }

    #[test]
    fn private_array_updates_keep_dynamic_checks() {
        check(LOOP, None, false);
        let source = "module main; fn main(i:usize)->bool !{panic} {
            var a=[3_u32;16];
            a[i]=5_u32;
            a[15_usize]==5_u32 && a[0_usize]==3_u32
        }";
        check(source, Some(15), false);
        check(source, Some(16), true);
        check(source, Some(u64::MAX), true);
    }

    #[test]
    fn saved_values_and_loop_swaps_preserve_snapshots() {
        check(
            "module main; fn main()->bool !{panic} {
            var a=[3_u32;16];
            let original=a;
            a[0_usize]=5_u32;
            let middle=a;
            a[0_usize]=9_u32;
            original[0_usize]==3_u32 && middle[0_usize]==5_u32 && a[0_usize]==9_u32
        }",
            None,
            false,
        );
        check(
            "module main; fn main()->bool !{panic} {
            var a=[3_u32;16];
            var b=[7_u32;16];
            var i=0_usize;
            while i<3_usize {
                a[0_usize]=a[0_usize]+1_u32;
                let saved=a;
                a=b;
                b=saved;
                i=i+1_usize;
            };
            a[0_usize]==8_u32 && b[0_usize]==5_u32 &&
            a[15_usize]==7_u32 && b[15_usize]==3_u32
        }",
            None,
            false,
        );
    }

    #[test]
    fn backedge_and_aggregate_aliases_remain_independent() {
        check(
            "module main; fn main()->bool !{panic} {
            var a=[2_u32;8];
            let saved=a;
            var i=0_usize;
            while i<3_usize {
                a[0_usize]=saved[0_usize]+1_u32;
                i=i+1_usize;
            };
            a[0_usize]==3_u32
        }",
            None,
            false,
        );
        check(
            "module main; struct R { data:[u32;8], }
        fn main()->bool !{panic} {
            var a=[2_u32;8];
            let saved=R{data:a};
            a[0_usize]=9_u32;
            saved.data[0_usize]==2_u32 && a[0_usize]==9_u32
        }",
            None,
            false,
        );
    }
}
