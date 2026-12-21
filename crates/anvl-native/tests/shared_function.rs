use anvl_elaborate::compile_source_with_admission;
use anvl_native::shared::{self, ExecutionLimits, Limits, Target};
use anvl_runtime::{MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;
fn compile(source: &str) -> anvl_ssa::VerifiedProgram {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut budget)
        .unwrap()
        .program
}
fn compare(source: &str) -> anvl_runtime::SemanticObservation {
    compare_with_arguments(source, &[])
}
fn compare_with_arguments(
    source: &str,
    arguments: &[RuntimeValue],
) -> anvl_runtime::SemanticObservation {
    let program = compile(source);
    let input = MachineInput::new(arguments.iter().cloned(), [], [], MachineLimits::generous())
        .unwrap()
        .with_sufficient_resources();
    let reference = anvl_ssa::SsaInterpreter::new(&program, input.clone()).run();
    for target in [Target::WindowsX64V2, Target::LinuxX64V2] {
        let mut first = None;
        for n in [1, 2, 3, 7, 22] {
            let workers = NonZeroUsize::new(n).unwrap();
            let raw = shared::lower(&program, target, Limits::default(), workers).unwrap();
            let verified = shared::verify(&program, raw, Limits::default(), workers).unwrap();
            assert_eq!(
                verified,
                shared::lower_and_verify(&program, target, Limits::default(), workers).unwrap()
            );
            if let Some(first) = &first {
                assert_eq!(first, &verified);
            } else {
                first = Some(verified.clone());
            }
            assert_eq!(
                shared::interpret_with_input(&verified, &input, ExecutionLimits::default())
                    .unwrap(),
                reference
            );
            #[cfg(all(feature = "native-dev", anvl_native_sdk))]
            if n == 1
                && arguments.is_empty()
                && target
                    == if cfg!(windows) {
                        Target::WindowsX64V2
                    } else {
                        Target::LinuxX64V2
                    }
            {
                use shared::native::{self, Optimization, Options};
                for optimization in [Optimization::None, Optimization::Speed] {
                    let artifact = native::compile(
                        &verified,
                        &Options {
                            optimization,
                            verifier: true,
                            ..Options::default()
                        },
                    )
                    .unwrap();
                    assert_eq!(
                        artifact
                            .link(NonZeroUsize::MIN)
                            .unwrap()
                            .execute(&input)
                            .unwrap()
                            .observation,
                        reference
                    );
                }
            }
        }
    }
    reference
}
#[test]
fn generated_indirect_signatures_preserve_narrow_wide_float_and_aggregate_lanes() {
    for (ty, value) in [
        ("u8", "255_u8"),
        ("i8", "~127_i8"),
        ("u16", "65535_u16"),
        ("i16", "~32767_i16"),
        ("u32", "4294967295_u32"),
        ("i32", "~2147483647_i32"),
        ("u64", "18446744073709551615_u64"),
        ("i64", "~9223372036854775807_i64"),
        ("u128", "340282366920938463463374607431768211455_u128"),
        ("i128", "~170141183460469231731687303715884105727_i128"),
        ("f32", "-0.0_f32"),
        ("f64", "1.5_f64"),
        ("char", "'🦀'"),
        ("bool", "true"),
        ("unit", "()"),
        ("text", "\"é🦀\""),
        ("(u8,u64)", "(255_u8,18446744073709551615_u64)"),
        (
            "[u128;2]",
            "[1_u128,340282366920938463463374607431768211455_u128]",
        ),
        ("Option<u64>", "Option::Some(18446744073709551615_u64)"),
        ("Result<u32,u32>", "Result::Err(4294967295_u32)"),
    ] {
        let source = format!(
            "module main; fn echo(take x:{ty})->{ty} {{take x}} fn apply(f:fn(take {ty})->{ty},take x:{ty})->{ty} {{f(take x)}} fn main()->bool {{apply(echo,{value})=={value}}} "
        );
        assert_eq!(
            compare(&source).outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true))),
            "{ty}"
        );
    }
    assert_eq!(compare("module main; fn mix(z:unit,a:i8,b:u128,c:f32,d:(u32,u32),e:Option<u64>)->(u64,f64) {if a==~127_i8 && b==340282366920938463463374607431768211455_u128 && c==1.5_f32 && d==(4294967295_u32,7_u32) && e==Option::Some(18446744073709551615_u64) {(7_u64,-0.0_f64)} else {(0_u64,3.0_f64)}} fn main()->bool {let f=mix;f((),~127_i8,340282366920938463463374607431768211455_u128,1.5_f32,(4294967295_u32,7_u32),Option::Some(18446744073709551615_u64))==(7_u64,0.0_f64)}").outcome(),Some(&Outcome::Return(RuntimeValue::Bool(true))));
}
#[test]
fn function_pointers_round_trip_arrays_records_boxes_and_return_values() {
    let observation = compare(
        "module main; struct R {op:fn(u8)->u8 !{panic},} fn first(x:u8)->u8 !{panic} {x+1_u8} fn second(x:u8)->u8 !{panic} {x+7_u8} fn choose(flag:bool)->fn(u8)->u8 !{panic} {if flag {first} else {second}} fn main()->(u8,u8,u8,u8) !{alloc,panic} {let ops=[first,second];let r=R {op:choose(false)};let boxed=box(choose(true));let f=unbox(take boxed);(ops[0](1_u8),ops[1](2_u8),r.op(3_u8),f(4_u8))}",
    );
    assert_eq!(
        observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Tuple(
            [2, 9, 10, 5]
                .into_iter()
                .map(|value| RuntimeValue::Unsigned {
                    width: anvl_runtime::IntegerWidth::W8,
                    value,
                })
                .collect()
        )))
    );
    let observation = compare(
        "module main; fn next(x:u8)->u8 !{panic} {x+1_u8} fn main()->fn(u8)->u8 !{panic} {next}",
    );
    assert!(matches!(
        observation.outcome(),
        Some(Outcome::Return(RuntimeValue::Function {
            target: TargetPointerWidth::W64,
            ..
        }))
    ));
}
#[test]
fn indirect_inout_is_write_through_across_argument_checks_and_d1_panic() {
    let observation = compare_with_arguments(
        "module main; fn stop(inout n:u8,value:u8) !{panic} {n=value;panic(\"stop\");} fn invoke(f:fn(inout u8,u8)->unit !{panic},inout n:u8) !{panic} {f(inout n,[7_u8][0]);} fn main(inout n:u8)->u8 !{panic} {invoke(stop,inout n);n}",
        &[RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W8,
            value: 1,
        }],
    );
    assert!(
        matches!(observation.outcome(),Some(Outcome::Panic(info)) if info.payload()==&anvl_runtime::PanicPayload::Explicit("stop".into()))
    );
    assert_eq!(
        observation.inout_outputs(),
        [RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W8,
            value: 7,
        }]
    );
}
#[test]
fn concrete_generic_callbacks_keep_per_instance_panic_subjects() {
    let observation = compare(
        "module main; fn id<T>(take x:T)->T {take x} fn plus(x:u8)->u8 !{panic} {x+1_u8} fn apply<T>(f:fn(T)->T !{panic},take x:T)->T !{panic} {f(take x)} fn main()->u8 !{panic} {apply(plus,id(255_u8))}",
    );
    assert!(
        matches!(observation.outcome(),Some(Outcome::Panic(info)) if info.payload()==&anvl_runtime::PanicPayload::Overflow)
    );
}

const PAGE_PACKING: &str = r#"
module main;
struct Page { tag:u8, data:[u8;257], stamp:u64, }
struct Header { stamp:u64, tag:u8, }
struct Envelope { head:Header, data:[u8;257], trailer:u64, }

fn pack(p:Page)->Envelope {
    Envelope { head:Header { stamp:p.stamp, tag:p.tag }, data:p.data, trailer:12345678901_u64 }
}
fn revise(inout p:Page) !{panic} {
    p.tag=23_u8;
    p.data[256]=99_u8;
    p.stamp=42_u64;
}
fn main()->bool !{panic} {
    var page=Page { tag:7_u8, data:[31_u8;257], stamp:4294967297_u64 };
    page.data[0]=11_u8;
    page.data[256]=53_u8;
    let first=pack(page);
    let saved=page;
    revise(inout page);
    let second=pack(page);
    saved.tag==7_u8 && saved.stamp==4294967297_u64 && saved.data[256]==53_u8 &&
    first.head.tag==7_u8 && first.head.stamp==4294967297_u64 &&
    first.data[0]==11_u8 && first.data[128]==31_u8 && first.data[256]==53_u8 &&
    first.trailer==12345678901_u64 && second.head.tag==23_u8 &&
    second.head.stamp==42_u64 && second.data[0]==11_u8 && second.data[256]==99_u8 &&
    page.tag==23_u8 && page.data[256]==99_u8
}
"#;

#[test]
fn aggregate_forwarding_preserves_snapshots_across_inout_and_repeated_calls() {
    assert_eq!(
        compare(PAGE_PACKING).outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}

#[cfg(feature = "native-dev")]
#[test]
fn aggregate_forwarding_avoids_whole_input_and_result_copies() {
    // The public hosted export is unlinked. Only pack has two address arguments.
    let program = compile(PAGE_PACKING);
    let lowered = shared::lower_and_verify(
        &program,
        Target::DarwinX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let ir = shared::native::emit_hosted_llvm(&lowered).unwrap();
    let pack = ir
        .split("\ndefine ")
        .find(|body| body.lines().next().unwrap().contains("(ptr %return, ptr "))
        .expect("missing address-passed pack");
    // Page has six bytes of padding before stamp. Envelope has seven before trailer.
    for width in [272, 288] {
        let size = format!(", i64 {width}, i1 false)");
        assert!(
            !pack.lines().any(|line| {
                (line.contains("@llvm.memmove.") || line.contains("@llvm.memcpy."))
                    && line.contains(&size)
            }),
            "pack still copies {width} bytes:\n{pack}"
        );
    }
}

#[cfg(feature = "native-dev")]
#[test]
fn reborrow_of_array_preserves_old_snapshots_and_traps() {
    let fresh = r#"module main;
fn bump(x:u8)->u8 !{panic} { x+1_u8 }
fn stamp(inout data:[u8;64],at:usize)->usize !{panic} {
    data[at]=41_u8;
    at+1_usize
}
fn fill(inout data:[u8;64],at:usize)->u8 !{panic} {
    data[0]=bump(6_u8);
    let next=stamp(inout data,at);
    let n=bump(data[at]); data[next]=n;
    data[0]
}
fn main()->bool !{panic} {
    var data=[9_u8;64];
    let x=fill(inout data,61_usize);
    x==7_u8 && data[60]==9_u8 && data[61]==41_u8 && data[62]==42_u8 && data[63]==9_u8
}
"#;
    let saved = r#"module main;
fn bump(x:u8)->u8 !{panic} { x+1_u8 }
fn stamp(inout data:[u8;64],at:usize)->usize !{panic} {
    data[at]=41_u8;
    at+1_usize
}
fn fill(inout data:[u8;64],at:usize)->u8 !{panic} {
    data[0]=bump(6_u8);
    let old=data;
    let next=stamp(inout data,at);
    let n=bump(old[at]); data[next]=n;
    old[at]
}
fn main()->bool !{panic} {
    var data=[9_u8;64];
    let x=fill(inout data,61_usize);
    x==9_u8 && data[0]==7_u8 && data[61]==41_u8 && data[62]==10_u8 && data[63]==9_u8
}
"#;
    let state = r#"module main;
struct State { valid:bool, seen:bool, value:u64, }
fn step(s:State, digit:u8)->State !{panic} {
    State { valid:s.valid, seen:true, value:s.value*10_u64+u64(digit) }
}
fn fill(inout data:[u8;64],n:usize)->u64 !{panic} {
    var s=State { valid:true, seen:false, value:0_u64 };
    var i=0_usize;
    while i<n {
        s=step(s,3_u8);
        data[i]=u8(s.value);
        i=i+1_usize;
    };
    s.value
}
fn main()->bool !{panic} {
    var data=[9_u8;64];
    let x=fill(inout data,2_usize);
    x==33_u64 && data[0]==3_u8 && data[1]==33_u8 && data[2]==9_u8
}
"#;
    for (source, needs_snapshot) in [(fresh, false), (saved, true), (state, false)] {
        assert_eq!(
            compare(source).outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
        let lowered = shared::lower_and_verify(
            &compile(source),
            Target::DarwinX64V2,
            Limits::default(),
            NonZeroUsize::MIN,
        )
        .unwrap();
        let ir = shared::native::emit_hosted_llvm(&lowered).unwrap();
        // Only the outer writer both receives an inout and calls another function.
        let mut writers = ir.split("\ndefine ").filter(|body| {
            body.lines().next().unwrap().contains("ptr %inout0")
                && body
                    .lines()
                    .any(|l| l.contains("call ") && l.contains(" @f"))
        });
        let writer = writers.next().expect("outer writer");
        assert!(writers.next().is_none());
        assert_eq!(
            writer
                .lines()
                .any(|l| l.contains("@llvm.memmove.") && l.contains(", i64 64, i1 false)")),
            needs_snapshot,
            "{writer}"
        );
    }
    let bad = fresh.replace("61_usize", "64_usize");
    assert!(
        matches!(compare(&bad).outcome(),Some(Outcome::Panic(info)) if info.payload()==&anvl_runtime::PanicPayload::Bounds)
    );
}

#[cfg(feature = "native-dev")]
#[test]
fn array_writeback_with_record_result_respects_snapshots() {
    let start = r#"module main;
struct State { count:usize, before:u8, observed:u8, }
fn stamp(s:State, inout out:[u8;64], block:[u8;32], at:usize)->State !{panic} {
    let prior=out[at];
    out[at]=42_u8;
    State { count:s.count+1_usize, before:prior, observed:block[at] }
}
fn main()->bool !{panic} {
    let s=State { count:8_usize, before:0_u8, observed:0_u8 };
    var data=[11_u8;64];
"#;
    let call = r#"    let result=stamp(s,inout data,block,17_usize);
    result.count==9_usize && result.before==11_u8 && data[16]==11_u8 && data[17]==42_u8 && data[18]==11_u8"#;
    let fresh = format!("{start}    let block=[23_u8;32];\n{call} && result.observed==23_u8\n}}\n");
    let saved = format!(
        "{start}    let old=data;\n    let block=[23_u8;32];\n{call} && result.observed==23_u8 && old[17]==11_u8\n}}\n"
    );
    let alias = format!(
        "{}    let block=data;\n{call} && result.observed==11_u8\n}}\n",
        start.replace("[u8;32]", "[u8;64]")
    );
    for (source, needs_copy) in [(&fresh, false), (&saved, true), (&alias, true)] {
        assert_eq!(
            compare(source).outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
        let lowered = shared::lower_and_verify(
            &compile(source),
            Target::DarwinX64V2,
            Limits::default(),
            NonZeroUsize::MIN,
        )
        .unwrap();
        let ir = shared::native::emit_hosted_llvm(&lowered).unwrap();
        let caller = ir
            .split("\ndefine ")
            .find(|body| {
                body.lines().any(|line| {
                    line.contains("call ") && line.contains(" @f") && line.contains("(ptr ")
                })
            })
            .expect("record call");
        let copies_array = caller
            .lines()
            .any(|line| line.contains("@llvm.memmove.") && line.contains(", i64 64, i1 false)"));
        assert_eq!(copies_array, needs_copy, "{caller}");
    }
    let post = format!(
        r#"{start}    let block=[23_u8;32];
    let result=stamp(s,inout data,block,17_usize);
    if data[17]==42_u8 && result.before==11_u8 {{ panic("updated"); }};
    false
}}
"#
    );
    assert!(
        matches!(compare(&post).outcome(),Some(Outcome::Panic(info)) if info.payload()==&anvl_runtime::PanicPayload::Explicit("updated".into()))
    );
    // out[32] is writable, but the callee must still trap on block[32].
    let bounds = post.replace("block,17_usize", "block,32_usize");
    assert!(
        matches!(compare(&bounds).outcome(),Some(Outcome::Panic(info)) if info.payload()==&anvl_runtime::PanicPayload::Bounds)
    );
}
