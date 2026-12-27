use super::*;
use ::object::{Object, ObjectSection, ObjectSymbol, RelocationTarget};

use super::test_support::{entry_body, lowered};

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
    assert_eq!(helper_calls(&p, Optimization::None), 1);
    assert_eq!(helper_calls(&p, Optimization::Speed), 1);
}

#[test]
fn saved_array_keeps_its_snapshot_without_optimization() {
    // One repeat initialization. Reading both versions requires a separate copy.
    let p = lowered(
        "module main; fn main()->bool !{panic} {
            var a=[7_u32;128];
            let saved=a;
            a[0_usize]=9_u32;
            saved[0_usize]<a[0_usize]
        }",
    );
    assert!(helper_calls(&p, Optimization::None) > 1);
}

const PARTICLES: &str = "module main;
    struct Particle { x:i64, y:i64, vx:i64, vy:i64, }
    fn main()->bool !{panic} {
        var ps=[Particle{x:7_i64,y:5_i64,vx:2_i64,vy:-1_i64};32];
        var i=0_usize;
        while i<32_usize {
            var p=ps[i];
            p.x=p.x+p.vx;
            p.y=p.y+p.vy;
            ps[i]=p;
            i=i+1_usize;
        };
        ps[0_usize].x==9_i64 && ps[31_usize].y==4_i64 && ps[2_usize].vy == -1_i64
    }";

#[test]
fn record_array_loop_keeps_one_buffer() {
    let p = lowered(PARTICLES);
    assert_eq!(helper_calls(&p, Optimization::None), 1);
    assert_eq!(helper_calls(&p, Optimization::Speed), 1);
}

// Inspect the generated entry body before backend optimization. In these
// read-only examples the only store is the one inside the repeat-fill loop.
fn fill_stores(seed: &str, optimization: Optimization) -> usize {
    let check = if seed.starts_with("Pair") {
        "a[15_usize].x==0_u64".into()
    } else {
        format!("a[15_usize]=={seed}")
    };
    let lowered = lowered(&format!(
        "module main;
        struct Pair {{ x:u64, y:f64, }}
        fn main()->bool !{{panic}} {{
            let a=[{seed};64]; {check}
        }}"
    ));
    let body = entry_body(&lowered, optimization);
    body.layout
        .blocks()
        .flat_map(|b| body.layout.block_insts(b))
        .filter(|i| body.dfg.insts[*i].opcode() == ir::Opcode::Store)
        .count()
}

#[test]
fn only_bitwise_zero_seeds_need_no_second_fill() {
    for (seed, stores) in [
        ("Pair{x:0_u64,y:0.0_f64}", 0),
        ("Pair{x:1_u64,y:0.0_f64}", 2),
        ("Pair{x:0_u64,y:-0.0_f64}", 2),
    ] {
        assert_eq!(fill_stores(seed, Optimization::Speed), stores, "{seed}");
    }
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

    pub(super) fn check(source: &str, index: Option<u64>, bounds_panic: bool) {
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
    fn saved_records_are_values_and_saved_arrays_are_snapshots() {
        check(PARTICLES, None, false);
        let source = "module main; struct R { b:bool, x:u64, y:i32, }
            fn main(i:usize)->bool !{panic} {
                var a=[R{b:true,x:7_u64,y:-3_i32};32];
                let saved=a[i];
                a[i]=R{b:false,x:9_u64,y:2_i32};
                saved.b && saved.x==7_u64 && saved.y == -3_i32 &&
                !a[i].b && a[i].x==9_u64 && a[0_usize].x==7_u64
            }";
        check(source, Some(31), false);
        check(source, Some(32), true);
        check(
            "module main; struct R { x:i64, y:i64, }
            fn main()->bool !{panic} {
                var a=[R{x:7_i64,y:8_i64};32];
                let saved=a;
                a[0_usize]=R{x:9_i64,y:10_i64};
                saved[0_usize].x==7_i64 && a[0_usize].x==9_i64
            }",
            None,
            false,
        );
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

#[path = "inout_tests.rs"]
mod inout_tests;

fn nested_rows_source(snapshot: bool) -> String {
    let (save, check) = if snapshot {
        (
            "let saved=rows;",
            "saved[1024_usize]==11_u32 && saved[2049_usize]==7_u32 &&",
        )
    } else {
        ("", "")
    };
    format!(
        "module main; fn main(last:usize)->bool !{{panic}} {{
            var rows=[7_u32;2050];
            rows[last]=11_u32;
            {save}
            var prev=0_usize;
            var next=1025_usize;
            var row=0_usize;
            while row<2_usize {{
                var col=1023_usize;
                while col<=last {{
                    rows[next+col]=rows[prev+col]+1_u32;
                    col=col+1_usize;
                }};
                let tmp=prev;
                prev=next;
                next=tmp;
                row=row+1_usize;
            }};
            {check}
            rows[2048_usize]==8_u32 && rows[2049_usize]==12_u32 &&
            rows[1023_usize]==9_u32 && rows[1024_usize]==13_u32
        }}"
    )
}

#[test]
fn nested_rows_keep_one_private_buffer() {
    let p = lowered(&nested_rows_source(false));
    // One initialization site. No whole-array copies for stores or loop edges.
    for mode in [Optimization::Speed, Optimization::None] {
        assert_eq!(helper_calls(&p, mode), 1, "{mode:?}");
    }
}

#[cfg(anvl_native_sdk)]
#[test]
fn nested_rows_preserve_snapshots_and_first_bounds_failure() {
    for snapshot in [false, true] {
        let source = nested_rows_source(snapshot);
        // (7, 11) -> (8, 12) in the second row -> (9, 13) in the first.
        execution::check(&source, Some(1024), false);
        // First row, col 1025: valid source 1025, invalid destination 2050.
        execution::check(&source, Some(1025), true);
    }
}

fn check_large_repeat(source: &str, expected_bytes: Option<u64>) {
    use ::object::{BinaryFormat, SectionKind};
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};

    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let unit = anvl_elaborate::compile_source_with_admission(
        source.as_bytes(),
        anvl_runtime::TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap();
    for (target, format) in [
        (Target::LinuxX64V2, BinaryFormat::Elf),
        (Target::WindowsX64V2, BinaryFormat::Coff),
    ] {
        let p =
            lower_and_verify(&unit.program, target, Limits::default(), NonZeroUsize::MIN).unwrap();
        for optimization in [Optimization::None, Optimization::Speed] {
            let case = format!("{target:?} {optimization:?} {source}");
            let options = Options {
                optimization,
                verifier: true,
                ..Options::default()
            };
            let result = compile(&p, &options);
            let Some(size) = expected_bytes else {
                assert_eq!(
                    result.err(),
                    Some(NativeError::Unsupported("native stack storage budget")),
                    "{case}"
                );
                continue;
            };
            assert_eq!(
                compile_minimal(&p, &options).err(),
                Some(NativeError::Unsupported("native stack storage budget")),
                "minimal {case}"
            );
            let artifact = result.unwrap_or_else(|e| panic!("{case}: {e:?}"));
            let bytes = artifact.object_bytes();
            assert!(bytes.len() < 16 * 1024 * 1024, "{case}");
            let file = ::object::File::parse(bytes).unwrap();
            assert_eq!(file.format(), format);
            let mut regions = file
                .sections()
                .filter(|s| s.kind() == SectionKind::UninitializedData && s.size() != 0);
            let bss = regions.next().expect("missing zero-fill storage");
            assert!(regions.next().is_none(), "{case}");
            assert_eq!(bss.size(), size, "{case}");
            assert!(
                bss.align() >= 16 && bss.data().unwrap().is_empty(),
                "{case}"
            );

            // COFF data symbols need not carry a size. Check the section extent above.
            let mut symbols = file
                .symbols()
                .filter(|s| s.section_index() == Some(bss.index()))
                .peekable();
            assert!(symbols.peek().is_some(), "{case}");
            assert!(symbols.all(|s| s.is_local() && s.address() == 0), "{case}");
            let text = file.section_by_name(".text").unwrap();
            let used = text.relocations().any(|(offset, r)| {
                let section = match r.target() {
                    RelocationTarget::Symbol(i) => file.symbol_by_index(i).unwrap().section_index(),
                    RelocationTarget::Section(i) => Some(i),
                    _ => None,
                };
                offset < text.size() && section == Some(bss.index())
            });
            assert!(used, "missing code reference: {case}");
        }
    }
}

#[test]
fn large_repeat_uses_one_private_zero_fill_region() {
    // First eligible byte and last eligible byte, with a wider scalar at the upper bound.
    check_large_repeat(
        "module main; fn main(i:usize)->u8 !{panic} {
            var a=[7_u8;16777217]; a[i]=42_u8; a[0_usize]+a[i] }",
        Some(16_777_217),
    );
    check_large_repeat(
        "module main; fn main(i:usize)->u32 !{panic} {
            var a=[7_u32;16777216]; a[i]=42_u32; a[0_usize]+a[i] }",
        Some(67_108_864),
    );
}

#[test]
fn large_repeat_keeps_stack_rejections() {
    for source in [
        "module main; fn main(i:usize)->u8 !{panic} {
            var a=[7_u8;67108865]; a[i]=42_u8; a[i] }",
        "module main; fn main(i:usize)->u8 !{panic} {
            var a=[7_u8;16777217]; a[i]=42_u8;
            if i==0_usize { a[i] } else { main(0_usize)+a[i] } }",
        "module main; fn fill(i:usize)->u8 !{panic} {
            var a=[7_u8;16777217]; a[i]=42_u8; a[0_usize]+a[i] }
            fn main(i:usize)->u8 !{panic} { fill(i) }",
        "module main; fn next(i:usize)->usize !{panic} { i+1_usize }
            fn main(i:usize)->u8 !{panic} {
            var a=[7_u8;16777217]; a[i]=42_u8; a[next(i)] }",
        "module main; fn main(i:usize)->u8 !{panic} {
            var a=[7_u8;16777217]; let saved=a; a[i]=42_u8; saved[i]+a[i] }",
        "module main; fn main(i:usize)->u8 !{panic} {
            var a=[7_u8;16777217]; var b=[9_u8;16777217];
            a[i]=42_u8; b[i]=13_u8; a[i]+b[i] }",
        // Neither local qualifies individually. Their combined stack exceeds 16 MiB.
        "module main; fn main(i:usize)->u8 !{panic} {
            var a=[7_u8;8388608]; var b=[9_u8;8388609];
            a[i]=42_u8; b[i]=13_u8; a[i]+b[i] }",
    ] {
        check_large_repeat(source, None);
    }
}

const TABLE_CALL: &str =
    include_str!("../../../../../../examples/basics/app_feedback/reports/table_from_call.anvl");
const TABLE_RECORD: &str =
    include_str!("../../../../../../examples/basics/app_feedback/reports/table_in_record.anvl");

fn check_table_storage(source: &str, bytes: u64) {
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let unit = anvl_elaborate::compile_source_with_admission(
        source.as_bytes(),
        anvl_runtime::TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap();
    for target in [Target::WindowsX64V2, Target::LinuxX64V2] {
        let p =
            lower_and_verify(&unit.program, target, Limits::default(), NonZeroUsize::MIN).unwrap();
        for mode in [Optimization::None, Optimization::Speed] {
            let body = entry_body(&p, mode);
            let total: u64 = body
                .sized_stack_slots
                .values()
                .map(|s| u64::from(s.size))
                .sum();
            assert_eq!(total, bytes, "{target:?} {mode:?}");
            // Call: one fill and one transfer into the ABI result. Record:
            // two fills and no table transfer in either caller or reader.
            assert_eq!(helper_calls(&p, mode), 2, "{target:?} {mode:?}");
        }
    }
}

#[test]
fn table_return_uses_one_caller_buffer() {
    check_table_storage(TABLE_CALL, 8_800_000);
}

#[test]
fn table_record_reads_use_only_the_two_tables() {
    check_table_storage(TABLE_RECORD, 6_400_000);
}

#[test]
fn table_snapshot_still_exceeds_stack_budget() {
    check_large_repeat(
        "module main; fn table()->[u64;1100000] { [3_u64;1100000] }
        fn main(i:usize)->bool !{panic} {
            var a=table(); let old=a; a[i]=8_u64;
            old[i]==3_u64 && a[i]==8_u64
        }",
        None,
    );
}

#[cfg(anvl_native_sdk)]
#[test]
fn table_reports_return_expected_integers() {
    use anvl_runtime::{IntegerWidth, MachineInput, MachineLimits, Outcome, RuntimeValue};
    let input = MachineInput::new([], [], [], MachineLimits::generous())
        .unwrap()
        .with_sufficient_resources();
    for (source, width, value) in [
        (TABLE_CALL, IntegerWidth::W32, 7),
        (TABLE_RECORD, IntegerWidth::W64, 3000),
    ] {
        let p = lowered(source);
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
            assert_eq!(
                result.observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned { width, value }))
            );
        }
    }
}

#[cfg(anvl_native_sdk)]
#[test]
fn table_calls_keep_live_versions_and_first_bounds_fault() {
    let source = "module main;
        struct T { a:[u64;16], b:[u64;16], }
        fn table(x:u64)->[u64;16] { [x;16] }
        fn read_at(t:T,i:usize)->u64 !{panic} { t.a[i]+t.b[i] }
        fn main(i:usize)->bool !{panic} {
            var a=table(3_u64);
            a[i]=7_u64;
            let b=table(11_u64);
            let t=T{a:a,b:b};
            a[i]=13_u64;
            read_at(t,i)==18_u64 && a[i]==13_u64 && b[i]==11_u64
        }";
    execution::check(source, Some(15), false);
    execution::check(source, Some(16), true);
}

#[cfg(anvl_native_sdk)]
#[test]
fn table_second_call_cannot_overwrite_an_updated_result() {
    execution::check(
        "module main;
        fn table(x:u64)->[u64;16] { [x;16] }
        fn main()->bool !{panic} {
            var a=table(2_u64); a[0_usize]=9_u64;
            let b=table(5_u64);
            a[0_usize]==9_u64 && a[1_usize]==2_u64 && b[0_usize]==5_u64
        }",
        None,
        false,
    );
}

#[cfg(anvl_native_sdk)]
#[test]
fn table_swaps_and_repeated_fields_keep_their_values() {
    let source = "module main;
        struct T { a:[u64;16], b:[u64;16], }
        fn at(t:T,i:usize)->u64 !{panic} { t.a[i]*10_u64+t.b[i] }
        fn main(i:usize)->bool !{panic} {
            var x=T{b:[2_u64;16],a:[1_u64;16]};
            let a=[7_u64;16];
            var y=T{a:a,b:a};
            var j=0_usize;
            while j<3_usize {
                let saved=x; x=y; y=saved;
                j=j+1_usize;
            };
            at(x,i)==77_u64 && at(y,i)==12_u64
        }";
    execution::check(source, Some(15), false);
    execution::check(source, Some(16), true);
}
