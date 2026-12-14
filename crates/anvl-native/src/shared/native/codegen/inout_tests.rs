use super::*;

#[test]
fn heapsort_only_initializes_its_array_once() {
    let source =
        include_str!("../../../../../../examples/basics/bench/kernels/heapsort/heapsort.anvl")
            .replace("{{N}}", "128");
    let p = lowered(&source);
    // Only the initial zero fill needs the owned helper. The sift loop,
    // its swaps and both calls must all use the original buffer.
    assert!(helper_calls(&p, Optimization::None) > 1);
    assert_eq!(helper_calls(&p, Optimization::Speed), 1);
}

const UPDATE: &str = "module main;
    fn write(inout x:[u64;16], i:usize) !{panic} {
        x[0_usize]=11_u64;
        x[i]=x[0_usize]+1_u64;
    }
    fn main(i:usize)->bool !{panic} {
        var x=[3_u64;16];
        write(inout x,i);
        x[0_usize]==11_u64 && x[15_usize]==12_u64 && x[1_usize]==3_u64
    }";

const SAVED: &str = "module main;
    fn change(inout x:[u64;16]) !{panic} {
        let original=x;
        x[0_usize]=9_u64;
        x[1_usize]=original[0_usize]+1_u64;
    }
    fn main()->bool !{panic} {
        var x=[3_u64;16];
        let before=x;
        change(inout x);
        let middle=x;
        change(inout x);
        before[0_usize]==3_u64 && middle[0_usize]==9_u64 &&
        middle[1_usize]==4_u64 && x[1_usize]==10_u64
    }";

const LOCAL_COPY: &str = "module main;
    fn copy(inout x:[u64;16]) ->u64 !{panic} {
        var other=x;
        other[0_usize]=9_u64;
        other[0_usize]
    }
    fn main()->bool !{panic} {
        var x=[3_u64;16];
        let first=copy(inout x);
        first==9_u64 && x[0_usize]==3_u64
    }";

#[test]
fn only_exclusive_committed_writes_elide_snapshots() {
    assert_eq!(helper_calls(&lowered(UPDATE), Optimization::Speed), 1);
    for source in [SAVED, LOCAL_COPY] {
        assert!(helper_calls(&lowered(source), Optimization::Speed) > 1);
    }
}

#[cfg(anvl_native_sdk)]
#[test]
fn inout_updates_preserve_bounds_and_copy_semantics() {
    execution::check(UPDATE, Some(15), false);
    execution::check(UPDATE, Some(16), true);
    execution::check(UPDATE, Some(u64::MAX), true);
    execution::check(SAVED, None, false);
    execution::check(LOCAL_COPY, None, false);
}
