#![cfg(feature = "native-dev")]
use anvl_native::shared::{self, native};
use anvl_runtime::{
    IntegerWidth, MachineInput, MachineLimits, Outcome, PanicPayload, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use object::{Object, ObjectSection};
use std::num::NonZeroUsize;

fn execute(source: &str, args: &[RuntimeValue]) -> anvl_runtime::SemanticObservation {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let compiled = anvl_elaborate::compile_source_with_profile(
        source.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget,
        // Exercise framing beyond the ordinary CLI's 4 MiB source ceiling.
        anvl_elaborate::CompilationLimits {
            max_source_bytes: 8 * 1024 * 1024,
            ..anvl_elaborate::CompilationLimits::ordinary_programs()
        },
        &mut None,
    )
    .unwrap_or_else(|error| panic!("{source:.180}: {error:?}"));
    let target = if cfg!(windows) {
        shared::Target::WindowsX64V2
    } else {
        shared::Target::LinuxX64V2
    };
    let input = MachineInput::new(args.iter().cloned(), [], [], MachineLimits::generous())
        .unwrap()
        .with_sufficient_resources();
    let reference = anvl_ssa::SsaInterpreter::new(&compiled.program, input.clone()).run();
    let lowered = shared::lower_and_verify(
        &compiled.program,
        target,
        shared::Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    for optimization in [native::Optimization::None, native::Optimization::Speed] {
        let artifact = native::compile(
            &lowered,
            &native::Options {
                optimization,
                verifier: true,
                ..native::Options::default()
            },
        )
        .unwrap();
        let linked = artifact.link(NonZeroUsize::MIN).unwrap();
        let result = linked.execute(&input).unwrap();
        assert_eq!(result.observation, reference);
    }
    reference
}
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn scalar_calls_and_write_through_inout_run_in_a_child() {
    let result = execute(
        "module main; fn bump(inout x:u64,v:u64)->unit !{panic} {x=x+v;} fn main(x:u64)->u64 !{panic} {var y=x;bump(inout y,1_u64);y}",
        &[RuntimeValue::Unsigned {
            width: IntegerWidth::W64,
            value: 42,
        }],
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W64,
            value: 43
        }))
    );
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn interleaved_read_and_inout_parameters_use_dense_access_ordinals() {
    let result = execute(
        "module main;fn put(x:u32,inout a:u32,y:u32,inout b:u32) !{panic} {a=a+x;b=b+y;} fn main()->(u32,u32) !{panic} {var a=1_u32;var b=2_u32;put(10_u32,inout a,20_u32,inout b);(a,b)}",
        &[],
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Tuple(
            vec![11, 22]
                .into_iter()
                .map(|value| RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value
                })
                .collect()
        )))
    );
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn indirect_calls_keep_mixed_access_ordinals_and_d1_panic_subjects() {
    let result = execute(
        "module main;fn put(x:u32,inout a:u32,y:u32,inout b:u32) !{panic} {a=a+x;b=b+y;} fn main()->(u32,u32) !{panic} {let f=put;var a=1_u32;var b=2_u32;f(10_u32,inout a,20_u32,inout b);(a,b)}",
        &[],
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Tuple(
            vec![11, 22]
                .into_iter()
                .map(|value| RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value
                })
                .collect()
        )))
    );
    let result = execute(
        "module main;fn stop(x:u8,inout n:u8) !{panic} {n=x;panic(\"stop\");} fn invoke(f:fn(u8,inout u8)->unit !{panic},inout n:u8) !{panic} {f([7_u8][0],inout n);} fn main()->u8 !{panic} {var n=1_u8;invoke(stop,inout n);n}",
        &[],
    );
    assert!(
        matches!(result.outcome(),Some(Outcome::Panic(info)) if info.payload()==&PanicPayload::Explicit("stop".into()))
    );
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn aggregate_padding_address_returns_and_write_through_are_preserved() {
    let source = "module main;
        struct Small { a:i8,b:f32, }
        struct Large { a:u8,b:u128,c:Small, }
        fn small(x:Small)->Small {x}
        fn large(x:Large)->Large {x}
        fn bump(inout x:Large)->unit {x=Large {a:9_u8,b:27_u128,c:Small {a:-7_i8,b:1.5_f32}};}
        fn main()->u128 !{panic} {
          let s=small(Small {a:-7_i8,b:1.5_f32});
          var x=large(Large {a:3_u8,b:99_u128,c:s});
          bump(inout x);
          if x.a==9_u8 && x.c.a==(-7_i8) && x.c.b==1.5_f32 {x.b} else {0_u128}
        }";
    let result = execute(source, &[]);
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W128,
            value: 27
        }))
    );
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn enum_payloads_keep_partial_words_nested_tags_and_loop_values() {
    for (count, expected) in [(3, 123), (5, 12345), (7, 1234567), (9, 123456789)] {
        let tuple_types = std::iter::repeat_n("u8", count)
            .collect::<Vec<_>>()
            .join(",");
        let tuple_values = (1..=count)
            .map(|n| format!("{n}_u8"))
            .collect::<Vec<_>>()
            .join(",");
        let names = (0..count).map(|n| format!("v{n}")).collect::<Vec<_>>();
        let digits = names
            .iter()
            .map(|name| format!("u128({name})"))
            .reduce(|prefix, digit| format!("({prefix}*10_u128+{digit})"))
            .unwrap();
        let source = format!(
            "module main;enum E {{A(({tuple_types})),B,}} fn id(x:E)->E {{x}} fn main()->u128 !{{panic}}{{let x=id(E::A(({tuple_values})));match x {{E::A(({}))=>{digits},E::B=>0_u128,}}}}",
            names.join(",")
        );
        let result = execute(&source, &[]);
        assert_eq!(
            result.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W128,
                value: expected
            })),
            "{count}-byte enum payload"
        );
    }
    for (source, expected) in [
        (
            "module main;enum E {A((u8,u8,u8)),B(u128),C,} fn id(e:E)->E {e} fn main()->u128 !{panic}{let a=id(E::A((1_u8,2_u8,3_u8)));let b=id(E::B(18446744073709551619_u128));let n=match a {E::A((x,y,z))=>u128(x)+u128(y)+u128(z),E::B(v)=>v,E::C=>0_u128,};let m=match b {E::B(v)=>v,E::A(_)=>0_u128,E::C=>0_u128,};n+m}",
            18446744073709551625_u128,
        ),
        (
            "module main;fn id(x:Option<Result<(u8,u16),u128>>)->Option<Result<(u8,u16),u128>>{x} fn main()->u128 !{panic}{let x=id(Option::Some(Result::Ok((7_u8,1000_u16))));match x {Option::Some(Result::Ok((a,b)))=>u128(a)+u128(b),Option::Some(Result::Err(e))=>e,Option::None=>0_u128,}}",
            1007,
        ),
        (
            "module main;fn id(x:Option<u64>)->Option<u64>{x} fn main()->u128 !{panic}{var x=Option::Some(3_u64);var i=0_u64;var n=0_u128;while i<9_u64 {let saved=x;x=id(Option::Some(i));let add=match saved {Option::Some(v)=>u128(v),Option::None=>0_u128,};n=n+add;i=i+1_u64;};n}",
            31,
        ),
    ] {
        let result = execute(source, &[]);
        assert_eq!(
            result.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W128,
                value: expected
            }))
        );
    }
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn usize_literal_patterns_select_arms_in_machine_code() {
    for (value, expected) in [
        (0_u128, 1),
        (3, 2),
        (18_446_744_073_709_551_615, 4),
        // A 32-bit compare would take these for 3 and 0.
        (4_294_967_299, 3),
        (4_294_967_296, 5),
    ] {
        let result = execute(
            "module main; fn pick(n:Option<usize>)->u32 {match n {Option::Some(0_usize)=>1_u32,Option::Some(3_usize)=>2_u32,Option::Some(4294967299_usize)=>3_u32,Option::Some(18446744073709551615_usize)=>4_u32,_=>5_u32,}} fn main(n:usize)->u32 {pick(Option::Some(n))}",
            &[RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value,
            }],
        );
        assert_eq!(
            result.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: expected
            })),
            "{value}"
        );
    }
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn framed_aggregate_results_preserve_nominal_identity_and_scalar_bits() {
    let result = execute(
        "module main;struct R {a:u8,b:(u16,f64),} enum E {A(R),B,} fn main()->E {E::A(R {a:255_u8,b:(513_u16,-0.0_f64)})}",
        &[],
    );
    let Some(Outcome::Return(RuntimeValue::Variant {
        variant_ordinal: 0,
        payload: Some(payload),
        ..
    })) = result.outcome()
    else {
        panic!("enum result")
    };
    let RuntimeValue::Record { fields, .. } = payload.as_ref() else {
        panic!("record result")
    };
    assert_eq!(
        fields.as_ref(),
        &[
            RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 255
            },
            RuntimeValue::Tuple(
                vec![
                    RuntimeValue::Unsigned {
                        width: IntegerWidth::W16,
                        value: 513
                    },
                    RuntimeValue::Float64(1 << 63)
                ]
                .into()
            )
        ]
    );
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn record_and_variant_partial_moves_drop_only_discarded_payloads() {
    for source in [
        r#"module main;struct R {a:text,b:Box<text>,} fn main()->usize !{alloc} {let r=R {a:text::concat("ab","cd"),b:box(text::concat("x","y"))};match take r {R {a:t,b:_}=>text::byte_len(t),}}"#,
        r#"module main;enum E {A(text,Box<text>),B,} fn main()->usize !{alloc} {let e=E::A(text::concat("ab","cd"),box(text::concat("x","y")));match take e {E::A(t,_)=>text::byte_len(t),E::B=>0_usize,}}"#,
    ] {
        let result = execute(source, &[]);
        assert_eq!(
            result.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::Pointer64,
                value: 4
            }))
        );
        assert_eq!(result.allocation_events().len(), 3);
    }
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn a_twenty_thousand_element_literal_reaches_the_last_element() {
    let middle = std::iter::repeat_n("0_u8", 19_998)
        .collect::<Vec<_>>()
        .join(",");
    let source = format!(
        "module main;fn main()->(u8,u8) !{{panic}}{{let a=[1_u8,{middle},2_u8];(a[0_usize],a[19999_usize])}}"
    );
    let result = execute(&source, &[]);
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Tuple(
            [1, 2]
                .map(|value| RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value
                })
                .into()
        )))
    );
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn large_array_snapshots_survive_loop_reuse_parallel_phi_swaps_and_branches() {
    for (source, expected) in [
        (
            "module main;fn main()->(u32,u32,u32,u32) !{panic} {var a=[1_u32;8];var b=[2_u32;8];let fixed=a;var saved=[0_u32;8];var i=0_u32;while i<5_u32 {saved=a;a=b;b=[i;8];i=i+1_u32;};(a[7_usize],b[7_usize],saved[7_usize],fixed[7_usize])}",
            [3, 4, 2, 1],
        ),
        (
            "module main;fn main()->(u32,u32,u32,u32) !{panic} {var a=[1_u32;8];var b=[2_u32;8];let fixed=a;var i=0_u32;while i<7_u32 {let old=a;a=b;b=old;i=i+1_u32;};(a[7_usize],b[7_usize],fixed[7_usize],i)}",
            [2, 1, 1, 7],
        ),
        (
            "module main;struct S {a:[u32;8],tag:u8,} fn main()->(u32,u32,u32,u32) !{panic} {var a=S {a:[1_u32;8],tag:1_u8};var b=S {a:[2_u32;8],tag:2_u8};let fixed=a;var i=0_u32;while i<6_u32 {if i%2_u32==0_u32 {a=S {a:[i;8],tag:3_u8};}else{b=S {a:[i;8],tag:4_u8};};i=i+1_u32;};(a.a[7_usize],b.a[7_usize],fixed.a[7_usize],u32(a.tag)+u32(b.tag))}",
            [4, 5, 1, 7],
        ),
    ] {
        let result = execute(source, &[]);
        let expected = RuntimeValue::Tuple(
            expected
                .into_iter()
                .map(|n| RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: n,
                })
                .collect(),
        );
        assert_eq!(result.outcome(), Some(&Outcome::Return(expected)));
    }
}
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn panic_frames_bind_assertion_explicit_and_overflow_subjects() {
    for (source, payload) in [
        (
            "module main;fn main()->unit !{panic}{assert(false);}",
            PanicPayload::AssertionFailed,
        ),
        (
            "module main;fn main()->never !{panic}{panic(\"stop\")}",
            PanicPayload::Explicit("stop".into()),
        ),
        (
            "module main;fn main()->u8 !{panic}{255_u8+1_u8}",
            PanicPayload::Overflow,
        ),
        (
            "module main;fn main()->u128 !{panic}{340282366920938463463374607431768211455_u128+1_u128}",
            PanicPayload::Overflow,
        ),
        (
            "module main;fn main()->i128 !{panic}{let n=i128::MIN;n%(-1_i128)}",
            PanicPayload::Overflow,
        ),
        (
            "module main;fn main()->u128 !{panic}{1_u128/0_u128}",
            PanicPayload::DivideByZero,
        ),
        (
            "module main;fn main()->u128 !{panic}{1_u128<<128_u128}",
            PanicPayload::InvalidShift,
        ),
    ] {
        let result = execute(source, &[]);
        let Some(Outcome::Panic(info)) = result.outcome() else {
            panic!("expected panic");
        };
        assert_eq!(info.payload(), &payload);
    }
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn arithmetic_nan_canonicalization_is_explicit() {
    let result = execute(
        "module main;fn main(x:f64)->f64{x+0.0_f64}",
        &[RuntimeValue::Float64(0xfff8123456789abc)],
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Float64(0x7ff8000000000000)))
    );
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn an_unused_host_transcript_is_invalid_input() {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let compiled = anvl_elaborate::compile_source_with_admission(
        b"module main;fn main()->u64{42_u64}",
        TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap();
    let target = if cfg!(windows) {
        shared::Target::WindowsX64V2
    } else {
        shared::Target::LinuxX64V2
    };
    let program = shared::lower_and_verify(
        &compiled.program,
        target,
        shared::Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let input = MachineInput::new(
        [],
        [],
        [anvl_runtime::HostTranscriptEntry::new(
            0,
            "unused",
            "unused",
            [],
            anvl_runtime::HostResponse::Value(RuntimeValue::Unit),
        )],
        MachineLimits::generous(),
    )
    .unwrap();
    let artifact = native::compile(
        &program,
        &native::Options {
            verifier: true,
            ..native::Options::default()
        },
    )
    .unwrap();
    let linked = artifact.link(NonZeroUsize::MIN).unwrap();
    assert!(matches!(
        linked.execute(&input),
        Err(native::NativeError::InvalidInput(
            anvl_runtime::InvalidInput::ExtraHostResponse
        ))
    ));
}

#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn panic_text_crosses_frame_and_utf8_boundaries_without_post_panic_effects() {
    let text = "a".repeat(4 * 1024 * 1024 - 1) + "🦀";
    let source = format!("module main;fn main()->never !{{panic}}{{panic(\"{text}\")}}");
    let result = execute(&source, &[]);
    let Some(Outcome::Panic(info)) = result.outcome() else {
        panic!("missing panic")
    };
    assert_eq!(info.payload(), &PanicPayload::Explicit(text.into()));
    assert!(result.allocation_events().is_empty());
}

#[test]
fn object_unwind_lines_and_worker_order_are_preserved() {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let mut source = String::from("module main;");
    for i in 0..32 {
        source.push_str(&format!("fn helper{i}(x:u64)->u64{{x}}"));
    }
    source.push_str(
        "fn twice(x:u64)->u64 !{panic}{x+x} fn main(x:u64)->u64 !{panic}{var total=twice(x);",
    );
    for i in 0..32 {
        source.push_str(&format!("total=total+helper{i}(x);"));
    }
    source.push_str("total}");
    let compiled = anvl_elaborate::compile_source_with_admission(
        source.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap();
    let target = if cfg!(windows) {
        shared::Target::WindowsX64V2
    } else {
        shared::Target::LinuxX64V2
    };
    let program = shared::lower_and_verify(
        &compiled.program,
        target,
        shared::Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    assert!(program.function_count() >= 32);
    for optimization in [native::Optimization::None, native::Optimization::Speed] {
        let options = native::Options {
            optimization,
            verifier: true,
            debug: native::DebugLines {
                file: "scalar.anvl".into(),
                by_function: vec![vec![7; 1024]; compiled.program.functions().len()],
            },
            ..native::Options::default()
        };
        let serial = native::compile(&program, &options).unwrap();
        for workers in [2, 3, 7, 22] {
            let parallel = native::compile(
                &program,
                &native::Options {
                    workers: NonZeroUsize::new(workers).unwrap(),
                    ..options.clone()
                },
            )
            .unwrap();
            assert_eq!(
                serial.object_bytes(),
                parallel.object_bytes(),
                "workers {workers}"
            );
        }
        let object = object::File::parse(serial.object_bytes()).unwrap();
        let unwind = if cfg!(windows) { ".pdata" } else { ".eh_frame" };
        assert!(
            !object
                .section_by_name(unwind)
                .unwrap()
                .data()
                .unwrap()
                .is_empty()
        );
        let lines = object
            .section_by_name(".debug_line")
            .unwrap()
            .data()
            .unwrap();
        let line = gimli::DebugLine::new(lines, gimli::LittleEndian);
        let mut rows = line
            .program(gimli::DebugLineOffset(0), 8, None, None)
            .unwrap()
            .rows();
        let mut found = false;
        while let Some((_, row)) = rows.next_row().unwrap() {
            if !row.end_sequence() {
                assert_eq!(row.line().unwrap().get(), 7);
                found = true;
            }
        }
        assert!(found, "missing source line rows");
    }
}

#[test]
fn cold_panic_calls_keep_their_own_source_lines() {
    let source =
        b"module main;\nfn main(x:u64)->u64 !{panic}{\nlet a=x+1_u64;\nlet b=x+2_u64;\na+b\n}";
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let compiled = anvl_elaborate::compile_source_for_native_with_workers(
        source,
        TargetPointerWidth::W64,
        &mut budget,
        &mut None,
        NonZeroUsize::MIN,
    )
    .unwrap();
    for workers in [1, 22] {
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
        let plain = anvl_elaborate::compile_source_for_process_exit_with_workers(
            source,
            TargetPointerWidth::W64,
            &mut budget,
            &mut None,
            NonZeroUsize::new(workers).unwrap(),
        )
        .unwrap();
        assert_eq!(plain.program.entry(), compiled.program.entry());
        assert_eq!(
            plain.program.functions().len(),
            compiled.program.functions().len()
        );
        for (plain, reported) in plain
            .program
            .functions()
            .iter()
            .zip(compiled.program.functions())
        {
            assert_eq!(
                plain.function(),
                reported.function(),
                "reporting changed SSA or its identities"
            );
        }
    }
    let lines = compiled.source_locations[0]
        .1
        .iter()
        .map(|offset| {
            offset.map_or(0, |n| {
                let n = n + source[n..]
                    .iter()
                    .take_while(|b| b.is_ascii_whitespace())
                    .count();
                1 + source[..n].iter().filter(|c| **c == b'\n').count() as u32
            })
        })
        .collect();
    let target = if cfg!(windows) {
        shared::Target::WindowsX64V2
    } else {
        shared::Target::LinuxX64V2
    };
    let program = shared::lower_and_verify(
        &compiled.program,
        target,
        shared::Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let artifact = native::compile(
        &program,
        &native::Options {
            optimization: native::Optimization::None,
            verifier: true,
            debug: native::DebugLines {
                file: "panic-lines.anvl".into(),
                by_function: vec![lines],
            },
            ..native::Options::default()
        },
    )
    .unwrap();
    let object = object::File::parse(artifact.object_bytes()).unwrap();
    let text = object.section_by_name(".text").unwrap();
    use object::ObjectSymbol;
    let calls = text
        .relocations()
        .filter_map(|(offset, r)| {
            let object::RelocationTarget::Symbol(symbol) = r.target() else {
                return None;
            };
            (object.symbol_by_index(symbol).unwrap().name().unwrap() == "anvl_panic_bridge")
                .then_some(offset)
        })
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 3);
    let data = object
        .section_by_name(".debug_line")
        .unwrap()
        .data()
        .unwrap();
    let mut rows = gimli::DebugLine::new(data, gimli::LittleEndian)
        .program(gimli::DebugLineOffset(0), 8, None, None)
        .unwrap()
        .rows();
    let mut locations = Vec::new();
    while let Some((_, row)) = rows.next_row().unwrap() {
        if row.end_sequence() {
            break;
        }
        locations.push((row.address(), row.line().unwrap().get()));
    }
    let mut actual = calls
        .into_iter()
        .map(|pc| {
            locations
                .iter()
                .rev()
                .find(|(address, _)| *address <= pc)
                .unwrap()
                .1
        })
        .collect::<Vec<_>>();
    actual.sort();
    assert_eq!(actual, [3, 4, 5]);
}
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host, so this test cannot link and run real native objects"
)]
fn wide_integer_helpers_and_rounding_use_independent_boundary_answers() {
    let source = r#"module main;
fn main(x:u128,y:i128,f:f64)->bool !{panic} {
    assert(x+1_u128==1267650600228229401496703205380_u128);
    assert(x-1_u128==1267650600228229401496703205378_u128);
    assert(x*3_u128==3802951800684688204490109616137_u128);
    assert(x/7_u128==181092942889747057356671886482_u128);
    assert(x%7_u128==5_u128);
    // limb is 2^64. The largest u128 equals (limb-1)*(limb+1).
    let limb=x>>36_u128;
    let below=limb-1_u128;
    let above=limb+1_u128;
    let largest=340282366920938463463374607431768211455_u128;
    assert(below/3_u128==6148914691236517205_u128);
    assert(below%3_u128==0_u128);
    assert(below/above==0_u128 && below%above==below);
    assert(largest/above==below && largest%above==0_u128);
    assert(largest/limb==below && largest%limb==below);
    assert(largest/1_u128==largest && largest%1_u128==0_u128);
    assert((x-x)/above==0_u128);
    assert((x>>100_u128)==1_u128);
    assert((1_u128<<100_u128)==1267650600228229401496703205376_u128);
    assert(y/3_i128== -33_i128);
    assert(y%3_i128== -1_i128);
    assert((y>>2_i128)== -25_i128);
    assert(-y==100_i128);
    assert(y<0_i128);
    assert(i64::round_from(f)== -3_i64);
    assert(i64::trunc_from(f)== -2_i64);
    assert(i64::ceil_from(f)== -2_i64);
    assert(i64::floor_from(f)== -3_i64);
    assert(u8::wrapping_from(y)==156_u8);
    assert(u8::saturating_from(y)==0_u8);
    assert(f64(x)==1267650600228229401496703205376.0_f64);
    assert(f64(x-x)==0.0_f64);
    assert(f64(below)==18446744073709551616.0_f64);
    assert(f64(above)==18446744073709551616.0_f64);
    let tie=limb>>40_u128;
    assert(f32(tie+1_u128)==16777216.0_f32);
    assert(f32(tie+3_u128)==16777220.0_f32);
    true
}"#;
    let result = execute(
        source,
        &[
            RuntimeValue::Unsigned {
                width: IntegerWidth::W128,
                value: (1u128 << 100) + 3,
            },
            RuntimeValue::Signed {
                width: IntegerWidth::W128,
                value: -100,
            },
            RuntimeValue::Float64((-2.5f64).to_bits()),
        ],
    );
    assert_eq!(
        result.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}
