use super::*;
use anvl_runtime::{Outcome, RuntimeValue};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

// Measure actual explicit slots for the entry body's ABI locals, separately
// from its live SSA snapshots and any spills chosen by the register allocator.
fn check_storage(source: &str, original: usize, optimized: usize) {
    let program = lowered(source);
    let p = &program.program;
    let f = &p.functions[p.entry as usize];
    let layouts = layout::collect(p).unwrap();
    for (optimization, expected) in [
        (Optimization::None, original),
        (Optimization::Speed, optimized),
    ] {
        let mut function = ir::Function::new();
        let mut context = FunctionBuilderContext::new();
        let mut bytes = 0;
        codegen::storage::allocate(
            &mut FunctionBuilder::new(&mut function, &mut context),
            p,
            f,
            &layouts,
            optimization,
            &codegen::arrays::private_arrays(p, f, &layouts),
            &codegen::arrays::borrowed(f, &layouts),
            &mut bytes,
        )
        .unwrap();
        assert_eq!(bytes, expected, "{optimization:?}");
        let result = compile(
            &program,
            &Options {
                optimization,
                ..Options::default()
            },
        )
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap()
        .execute(&input([]))
        .unwrap();
        assert_eq!(
            result.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true))),
            "{optimization:?}"
        );
    }
}

#[test]
fn read_arrays_forward_but_live_results_survive_slot_reuse() {
    check_storage(
        r#"module main;
        fn echo(a:[u32;8])->[u32;8] { a }
        fn main()->bool !{panic} {
            let x=echo([7_u32;8]);
            let y=echo([13_u32;8]);
            x[0_usize]==7_u32 && y[7_usize]==13_u32
        }"#,
        2 * 32,
        32,
    );
}

#[test]
fn simultaneous_record_arguments_and_return_are_disjoint() {
    check_storage(
        r#"module main;
        struct R { a:u64,b:u64,c:u64, }
        fn mix(x:R,y:R)->R { R {a:x.c,b:y.a,c:x.b} }
        fn main()->bool {
            let a=R {a:1_u64,b:2_u64,c:3_u64};
            let b=R {a:4_u64,b:5_u64,c:6_u64};
            let x=mix(a,b);
            let y=mix(b,a);
            x.a==3_u64 && x.b==4_u64 && x.c==2_u64 &&
            y.a==6_u64 && y.b==1_u64 && y.c==5_u64
        }"#,
        6 * 24,
        3 * 24,
    );
}

#[test]
fn private_array_inout_can_borrow_the_original_buffer() {
    check_storage(
        r#"module main;
        fn update(inout x:[u32;8]) !{panic} { x[7_usize]=23_u32; }
        fn main()->bool !{panic} {
            var x=[3_u32;8];
            update(inout x);
            x[0_usize]==3_u32 && x[7_usize]==23_u32
        }"#,
        0,
        0,
    );
}

#[test]
fn inout_writeback_never_mutates_a_read_snapshot() {
    check_storage(
        r#"module main;
        fn replace(inout x:[u32;8],v:[u32;8]) { x=v; }
        fn main()->bool !{panic} {
            var x=[1_u32;8];
            let before=x;
            replace(inout x,[2_u32;8]);
            let middle=x;
            replace(inout x,[3_u32;8]);
            before[0_usize]==1_u32 && middle[0_usize]==2_u32 && x[0_usize]==3_u32
        }"#,
        2 * 32,
        2 * 32,
    );
}

#[test]
fn owned_arguments_and_returns_retain_private_storage() {
    check_storage(
        r#"module main;
        fn pass(take x:text)->text { take x }
        fn main()->bool !{alloc} {
            let a=pass(text::clone("first"));
            let b=pass(text::clone("second"));
            a=="first" && b=="second"
        }"#,
        4 * 24,
        4 * 24,
    );
}
