use anvl_elaborate::{compile_source, compile_source_with_admission};
use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, IntegerWidth, Interpreter,
    MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn run_with_transcript(source: &str, transcript: &[AllocationTranscriptEntry], expected: u32) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget)
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
        let input = MachineInput::from_typed(
            vec![],
            transcript.iter().cloned(),
            [],
            MachineLimits::generous(),
            compiled.program.nominal_context().unwrap(),
            compiled.program.entry(),
            target,
            &mut budget,
        )
        .unwrap();
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(reference, ssa, "{source}");
        assert!(reference.complete(), "{source}: {reference:?}");
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: u128::from(expected),
            })),
            "{source}"
        );
    }
}

#[test]
fn try_box_try_clone_and_try_concat_match_alloc_error_on_success_and_failure() {
    use AllocationOperation::{TryBox, TryTextClone, TryTextConcat};
    use AllocationResponse::{Failure, Success};

    let source = r#"module main;
    fn error_code(e: AllocError) -> u32 !{} {
        match e {
            AllocError::OutOfMemory => 10_u32,
            AllocError::CapacityOverflow => 20_u32,
        }
    }
    fn box_step(take label: text) -> u32 !{alloc} {
        match try_box(take label) {
            Result::Ok(b) => u32::saturating_from(text::byte_len(unbox(b))),
            Result::Err(err) => error_code(err),
        }
    }
    fn clone_step(s: text) -> u32 !{alloc} {
        match text::try_clone(s) {
            Result::Ok(copy) => u32::saturating_from(text::byte_len(copy)),
            Result::Err(err) => error_code(err),
        }
    }
    fn concat_step(a: text, b: text) -> u32 !{alloc} {
        match text::try_concat(a, b) {
            Result::Ok(joined) => u32::saturating_from(text::byte_len(joined)),
            Result::Err(err) => error_code(err),
        }
    }
    fn main() -> u32 !{alloc, panic} {
        let a = box_step("abcd");
        let b = clone_step("xyz");
        let c = concat_step("he", "llo");
        a * 1000_u32 + b * 100_u32 + c
    }"#;

    // All succeed: a=4, b=3, c=5 -> 4305
    run_with_transcript(
        source,
        &[
            AllocationTranscriptEntry::new(0, TryBox, 1, Success),
            AllocationTranscriptEntry::new(1, TryTextClone, 3, Success),
            AllocationTranscriptEntry::new(2, TryTextConcat, 5, Success),
        ],
        4305,
    );

    // Box fails (10, dropping moved text cleanly), clone succeeds (3), concat fails (10) -> 10310
    run_with_transcript(
        source,
        &[
            AllocationTranscriptEntry::new(0, TryBox, 1, Failure),
            AllocationTranscriptEntry::new(1, TryTextClone, 3, Success),
            AllocationTranscriptEntry::new(2, TryTextConcat, 5, Failure),
        ],
        10310,
    );

    // All fail -> a=10, b=10, c=10 -> 11010
    run_with_transcript(
        source,
        &[
            AllocationTranscriptEntry::new(0, TryBox, 1, Failure),
            AllocationTranscriptEntry::new(1, TryTextClone, 3, Failure),
            AllocationTranscriptEntry::new(2, TryTextConcat, 5, Failure),
        ],
        11010,
    );
}

#[test]
fn try_allocations_propagate_with_question_mark_and_reject_missing_take_or_effect() {
    use AllocationOperation::{TryBox, TryTextConcat};
    use AllocationResponse::{Failure, Success};

    let source = r#"module main;
    fn build(a: text, b: text) -> Result<Box<text>, AllocError> !{alloc} {
        let joined = text::try_concat(a, b)?;
        let boxed = try_box(take joined)?;
        Result::Ok(take boxed)
    }
    fn main() -> u32 !{alloc} {
        match build("ab", "cde") {
            Result::Ok(b) => u32::saturating_from(text::byte_len(unbox(b))),
            Result::Err(AllocError::OutOfMemory) => 99_u32,
            Result::Err(AllocError::CapacityOverflow) => 88_u32,
        }
    }"#;

    run_with_transcript(
        source,
        &[
            AllocationTranscriptEntry::new(0, TryTextConcat, 5, Success),
            AllocationTranscriptEntry::new(1, TryBox, 1, Success),
        ],
        5,
    );
    // Early `?` on concat failure must not issue the try_box allocation request.
    run_with_transcript(
        source,
        &[AllocationTranscriptEntry::new(0, TryTextConcat, 5, Failure)],
        99,
    );
    // Concat succeeds, try_box fails and drops `joined` cleanly.
    run_with_transcript(
        source,
        &[
            AllocationTranscriptEntry::new(0, TryTextConcat, 5, Success),
            AllocationTranscriptEntry::new(1, TryBox, 1, Failure),
        ],
        99,
    );

    // Missing `take` on affine argument to `try_box` is O4002.
    let missing_take = r#"module main;
    fn main() -> Result<Box<text>, AllocError> !{alloc} {
        let s = "hi";
        try_box(s)
    }"#;
    let err = compile_source(missing_take.as_bytes(), TargetPointerWidth::W64)
        .err()
        .unwrap();
    assert!(err.contains("O4002"), "{err}");

    // Missing `alloc` effect on `text::try_clone` is E5001.
    let missing_effect = r#"module main;
    fn main() -> Result<text, AllocError> !{} {
        text::try_clone("hi")
    }"#;
    let err = compile_source(missing_effect.as_bytes(), TargetPointerWidth::W64)
        .err()
        .unwrap();
    assert!(err.contains("E5001"), "{err}");
}

#[cfg(feature = "cli")]
#[test]
fn try_allocations_match_shared_lowered_and_memory_oracle() {
    use AllocationOperation::{TryBox, TryTextClone, TryTextConcat};
    use AllocationResponse::{Failure, Success};
    use anvl_native::shared;

    let source = r#"module main;
    fn build(a: text, b: text) -> Result<Box<text>, AllocError> !{alloc} {
        let copy = text::try_clone(a)?;
        let joined = text::try_concat(copy, b)?;
        try_box(take joined)
    }
    fn main() -> u32 !{alloc} {
        match build("hi", "!") {
            Result::Ok(b) => u32::saturating_from(text::byte_len(unbox(b))),
            Result::Err(AllocError::OutOfMemory) => 77_u32,
            Result::Err(AllocError::CapacityOverflow) => 88_u32,
        }
    }"#;
    let target = TargetPointerWidth::W64;
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget).unwrap();
    let lowered = shared::lower_and_verify(
        &compiled.program,
        shared::Target::LinuxX64V2,
        shared::Limits::default(),
        std::num::NonZeroUsize::MIN,
    )
    .unwrap();

    for (transcript, expected) in [
        (
            vec![
                AllocationTranscriptEntry::new(0, TryTextClone, 2, Success),
                AllocationTranscriptEntry::new(1, TryTextConcat, 3, Success),
                AllocationTranscriptEntry::new(2, TryBox, 1, Success),
            ],
            3_u32,
        ),
        (
            vec![AllocationTranscriptEntry::new(0, TryTextClone, 2, Failure)],
            77_u32,
        ),
        (
            vec![
                AllocationTranscriptEntry::new(0, TryTextClone, 2, Success),
                AllocationTranscriptEntry::new(1, TryTextConcat, 3, Failure),
            ],
            77_u32,
        ),
        (
            vec![
                AllocationTranscriptEntry::new(0, TryTextClone, 2, Success),
                AllocationTranscriptEntry::new(1, TryTextConcat, 3, Success),
                AllocationTranscriptEntry::new(2, TryBox, 1, Failure),
            ],
            77_u32,
        ),
    ] {
        let input = MachineInput::from_typed(
            vec![],
            transcript,
            [],
            MachineLimits::generous(),
            compiled.program.nominal_context().unwrap(),
            compiled.program.entry(),
            target,
            &mut budget,
        )
        .unwrap();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input.clone())
            .unwrap()
            .run();
        let lowered_obs =
            shared::interpret_with_input(&lowered, &input, shared::ExecutionLimits::default())
                .unwrap();
        assert_eq!(ssa, lowered_obs);
        #[cfg(anvl_native_sdk)]
        {
            let cranelift = shared::native::run_verified(
                &compiled.program,
                &input,
                shared::native::Backend::Cranelift,
                shared::Limits::default(),
                &shared::native::Options::default(),
            )
            .unwrap();
            assert_eq!(ssa, cranelift.observation);
        }
        #[cfg(all(anvl_native_sdk, anvl_llvm_sdk))]
        {
            let llvm = shared::native::run_verified(
                &compiled.program,
                &input,
                shared::native::Backend::Llvm,
                shared::Limits::default(),
                &shared::native::Options::default(),
            )
            .unwrap();
            assert_eq!(ssa, llvm.observation);
        }
        assert_eq!(
            lowered_obs.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: u128::from(expected),
            }))
        );
    }
}
