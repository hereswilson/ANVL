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
    for optimization in [native::Optimization::None, native::Optimization::Speed] {
        let lowered = shared::lower_and_verify(
            &compiled.program,
            target,
            shared::Limits::default(),
            NonZeroUsize::MIN,
        )
        .unwrap();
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
            (object.symbol_by_index(symbol).unwrap().name().unwrap() == "anvl_panic")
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
fn wide_integer_helpers_and_rounding_use_independent_boundary_answers() {
    let source = r#"module main;
fn main(x:u128,y:i128,f:f64)->bool !{panic} {
    assert(x+1_u128==1267650600228229401496703205380_u128);
    assert(x-1_u128==1267650600228229401496703205378_u128);
    assert(x*3_u128==3802951800684688204490109616137_u128);
    assert(x/7_u128==181092942889747057356671886482_u128);
    assert(x%7_u128==5_u128);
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
