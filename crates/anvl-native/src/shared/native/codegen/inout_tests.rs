use super::*;

#[test]
fn heapsort_only_initializes_its_array_once() {
    let source =
        include_str!("../../../../../../examples/basics/bench/kernels/heapsort/heapsort.anvl")
            .replace("{{N}}", "128");
    let p = lowered(&source);
    // Only the initial zero fill needs the owned helper. The sift loop,
    // its swaps and both calls must all use the original buffer.
    assert_eq!(helper_calls(&p, Optimization::None), 1);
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
    let update = lowered(UPDATE);
    let saved = lowered(SAVED);
    let local_copy = lowered(LOCAL_COPY);
    for mode in [Optimization::None, Optimization::Speed] {
        assert_eq!(helper_calls(&update, mode), 1, "{mode:?}");
        assert!(helper_calls(&saved, mode) > 1, "saved snapshot, {mode:?}");
        assert!(helper_calls(&local_copy, mode) > 1, "local copy, {mode:?}");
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

fn repeated_inout_source(snapshot: bool) -> String {
    let (save, check) = if snapshot {
        (
            "let saved=bins;",
            "saved[0_usize]==3_u64 && saved[1_usize]==5_u64 && saved[127_usize]==2_u64 &&",
        )
    } else {
        ("", "")
    };
    format!(
        "module main;
        fn hit(inout bins:[u64;128], i:usize) !{{panic}} {{
            bins[0_usize]=bins[0_usize]+1_u64;
            bins[i]=bins[0_usize]+bins[1_usize];
        }}
        fn main(i:usize)->bool !{{panic}} {{
            var bins=[2_u64;128];
            hit(inout bins,1_usize);
            {save}
            var n=0_usize;
            while n<3_usize {{
                hit(inout bins,i);
                n=n+1_usize;
            }};
            let remaining=127_usize - i;
            remaining==0_usize && {check}
            bins[0_usize]==6_u64 && bins[1_usize]==5_u64 &&
            bins[126_usize]==2_u64 && bins[127_usize]==11_u64
        }}"
    )
}

#[test]
fn repeated_inout_elides_only_private_copies() {
    let private = lowered(&repeated_inout_source(false));
    let saved = lowered(&repeated_inout_source(true));
    for mode in [Optimization::Speed, Optimization::None] {
        assert!(helper_calls(&saved, mode) > 1, "{mode:?} saved");
        assert_eq!(helper_calls(&private, mode), 1, "{mode:?}");
    }
}

#[cfg(anvl_native_sdk)]
#[test]
fn repeated_inout_preserves_history_and_first_panic() {
    for snapshot in [false, true] {
        let source = repeated_inout_source(snapshot);
        // First hit leaves (3, 5, 2) at 0, 1, 127. Later hits write 9, 10, 11 at 127.
        execution::check(&source, Some(127), false);
        // The store at 128 must fail Bounds before the later unsigned subtraction.
        execution::check(&source, Some(128), true);
    }
}
