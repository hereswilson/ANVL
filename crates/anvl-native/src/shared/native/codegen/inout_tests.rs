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

// The call gets the old array and the new one, which can only share a buffer until it
// changes one of them.
const READ_WHILE_CHANGED: &str = "module main;
    fn mix(old:[u64;16], inout new:[u64;16]) ->u64 !{panic} {
        new[0_usize]=9_u64;
        old[0_usize]+new[1_usize]
    }
    fn lent(inout x:[u64;16]) ->u64 !{panic} {
        let before=x;
        mix(before,inout x)
    }
    fn main()->bool !{panic} {
        var x=[3_u64;16];
        let first=lent(inout x);
        var y=[4_u64;16];
        let before=y;
        let second=mix(before,inout y);
        first==6_u64 && x[0_usize]==9_u64 && second==8_u64 && y[0_usize]==9_u64
    }";

// Only the last function changes the array. The others pass it on, read it, and look at
// it again, with other work between lending it and the call.
const LENT_ON: &str = "module main;
    enum Kind { Leaf, Pair(u32), }
    struct Node { kind:Kind, size:u32, }
    fn size_of(nodes:[Node;16], at:usize) ->u32 !{panic} { nodes[at].size }
    fn total(nodes:[Node;16]) ->u32 !{panic} {
        var sum=0_u32;
        for i in 0..16_usize { sum=sum+size_of(nodes,i); };
        sum
    }
    fn add(inout nodes:[Node;16], inout count:usize, kind:Kind, size:u32) !{panic} {
        nodes[count]=Node { kind:kind, size:size };
        count=count+1_usize;
    }
    fn pair(inout nodes:[Node;16], inout count:usize) !{panic} {
        add(inout nodes,inout count,Kind::Leaf,1_u32);
        add(inout nodes,inout count,Kind::Leaf,1_u32);
        let both=size_of(nodes,count-1_usize)+size_of(nodes,count-2_usize);
        add(inout nodes,inout count,Kind::Pair(both),both+1_u32);
    }
    fn main()->bool !{panic} {
        var nodes=[Node { kind:Kind::Leaf, size:0_u32 };16];
        var count=0_usize;
        while count<12_usize {
            pair(inout nodes,inout count);
            if count==6_usize { nodes[0_usize].size=7_u32; };
        };
        let last=match nodes[11_usize].kind { Kind::Pair(both)=>both, Kind::Leaf=>0_u32, };
        count==12_usize && last==2_u32 && total(nodes)==26_u32 && nodes[0_usize].size==7_u32 &&
        nodes[2_usize].size==3_u32 && nodes[12_usize].size==0_u32
    }";

#[test]
fn an_array_that_is_only_lent_is_never_copied() {
    let p = lowered(LENT_ON);
    for mode in [Optimization::None, Optimization::Speed] {
        assert_eq!(helper_calls(&p, mode), 1, "{mode:?}");
    }
    let p = lowered(READ_WHILE_CHANGED);
    for mode in [Optimization::None, Optimization::Speed] {
        assert!(helper_calls(&p, mode) > 2, "{mode:?}");
    }
}

// The table takes 2 MB, and a function may use 16 MB. The nine updates each stand in a
// block of their own, next to a text that has to be released there.
fn updates_among_texts() -> String {
    let updates = (0..9).map(|i| {
        format!(
            "for i_{i} in 0..2_usize {{
                let word_{i}=text::concat(\"a\", \"b\");
                let length_{i}=text::byte_len(word_{i});
                if length_{i}>i_{i} {{ nodes[i_{i}+{i}_usize].size=length_{i}; }};
            }};"
        )
    });
    format!(
        "module main;
        struct Node {{ first:usize, size:usize, }}
        fn update(inout nodes:[Node;131072]) !{{alloc, panic}} {{ {} }}
        fn main()->bool !{{alloc, panic}} {{
            var nodes=[Node {{ first:0_usize, size:0_usize }};131072];
            update(inout nodes);
            nodes[0_usize].size==2_usize && nodes[9_usize].size==2_usize && nodes[10_usize].size==0_usize
        }}",
        updates.collect::<String>()
    )
}

#[test]
fn a_large_lent_table_needs_no_stack_of_its_own() {
    let p = lowered(&updates_among_texts());
    for optimization in [Optimization::None, Optimization::Speed] {
        let options = Options {
            optimization,
            ..Options::default()
        };
        assert_eq!(compile(&p, &options).err(), None, "{optimization:?}");
    }
}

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
    execution::check(READ_WHILE_CHANGED, None, false);
    execution::check(LENT_ON, None, false);
    execution::check(&updates_among_texts(), None, false);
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
