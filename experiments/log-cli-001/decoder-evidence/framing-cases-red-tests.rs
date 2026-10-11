//! Frozen LOG-001 byte framing. Rust supplies bytes, never frames the input.
use super::*;

fn source() -> String {
    source_entry(
        "struct FrameObservation { phase:u8, used:usize, cr:bool, cursor:usize, }
         fn main(inout line:[u8;65536],chunk:[u8;4096],start:usize,end:usize,maximum:usize,phase:u8,used:usize,cr:bool,eof:bool)->FrameObservation !{panic} {
            var state = FrameState{phase:phase,used:used,cr:cr};
            var next = start;
            if eof { frame_end(inout line,inout state,maximum); }
            else { next = frame_chunk(inout line,inout state,chunk,start,end,maximum); };
            FrameObservation{phase:state.phase,used:state.used,cr:state.cr,cursor:next}
         }",
    )
}

fn pointer(target: TargetPointerWidth) -> IntegerWidth {
    match target {
        TargetPointerWidth::W32 => IntegerWidth::Pointer32,
        TargetPointerWidth::W64 => IntegerWidth::Pointer64,
    }
}

fn buffer(length: usize, prefix: &[u8], fill: u8) -> RuntimeValue {
    let mut values = vec![unsigned(IntegerWidth::W8, fill.into()); length];
    for (slot, byte) in values.iter_mut().zip(prefix) {
        *slot = unsigned(IntegerWidth::W8, (*byte).into());
    }
    RuntimeValue::Array(values.into_boxed_slice())
}

type State = (u8, usize, bool);
type Expected = (State, usize);

#[allow(clippy::too_many_arguments)]
fn step(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    prefix: &[u8],
    state: State,
    chunk: &[u8],
    range: (usize, usize),
    maximum: usize,
    eof: bool,
    expected: Expected,
    edits: &[(usize, u8)],
) {
    let ptr = pointer(target);
    let original = buffer(65536, prefix, 165);
    let mut expected_buffer = match original.clone() {
        RuntimeValue::Array(values) => values,
        _ => unreachable!(),
    };
    for &(offset, byte) in edits {
        expected_buffer[offset] = unsigned(IntegerWidth::W8, byte.into());
    }
    let result = observe(
        source.as_bytes(),
        compiled,
        target,
        vec![
            original,
            buffer(4096, chunk, 255),
            unsigned(ptr, range.0 as u128),
            unsigned(ptr, range.1 as u128),
            unsigned(ptr, maximum as u128),
            unsigned(IntegerWidth::W8, state.0.into()),
            unsigned(ptr, state.1 as u128),
            RuntimeValue::Bool(state.2),
            RuntimeValue::Bool(eof),
        ],
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = result.outcome() else {
        panic!("FrameObservation: {result:?}")
    };
    assert_eq!(
        fields.as_ref(),
        [
            unsigned(IntegerWidth::W8, expected.0.0.into()),
            unsigned(ptr, expected.0.1 as u128),
            RuntimeValue::Bool(expected.0.2),
            unsigned(ptr, expected.1 as u128),
        ],
        "frame state/cursor: {target:?} {state:?} {chunk:?} eof={eof}"
    );
    let [RuntimeValue::Array(actual)] = result.inout_outputs() else {
        panic!("line buffer")
    };
    assert!(
        actual == &expected_buffer,
        "frame complete buffer including untouched tail; first difference {:?}",
        actual
            .iter()
            .zip(&expected_buffer)
            .position(|(a, b)| a != b)
    );
}

#[test]
fn first_line_stops_before_later_bytes() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = source();
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, false),
            b"A\nB",
            (0, 3),
            65536,
            false,
            ((1, 1, false), 2),
            &[(0, b'A')],
        );
    }
}

#[test]
fn endings_preserve_content_and_do_not_decode_chunks() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = source();
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, false),
            b"A\r\nZ",
            (0, 4),
            65536,
            false,
            ((1, 1, false), 3),
            &[(0, b'A')],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, false),
            b"A\rB\nZ",
            (0, 5),
            65536,
            false,
            ((1, 3, false), 4),
            &[(0, b'A'), (1, 13), (2, b'B')],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, false),
            b"\r\r\n",
            (0, 3),
            65536,
            false,
            ((1, 1, false), 3),
            &[(0, 13)],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, false),
            b"A\r",
            (0, 2),
            65536,
            false,
            ((0, 1, true), 2),
            &[(0, b'A')],
        );
        step(
            &source,
            &compiled,
            target,
            b"A",
            (0, 1, true),
            b"\nZ",
            (0, 2),
            65536,
            false,
            ((1, 1, false), 1),
            &[],
        );
        step(
            &source,
            &compiled,
            target,
            b"A",
            (0, 1, true),
            b"BZ",
            (0, 2),
            65536,
            false,
            ((0, 4, false), 2),
            &[(1, 13), (2, b'B'), (3, b'Z')],
        );
        step(
            &source,
            &compiled,
            target,
            b"\xc3",
            (0, 1, false),
            b"\xa9\n",
            (0, 2),
            65536,
            false,
            ((1, 2, false), 2),
            &[(1, 0xa9)],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, false),
            b"\n",
            (0, 1),
            65536,
            false,
            ((1, 0, false), 1),
            &[],
        );
    }
}

#[test]
fn eof_distinguishes_empty_final_content_and_bare_cr() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = source();
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, false),
            b"",
            (0, 0),
            65536,
            true,
            ((3, 0, false), 0),
            &[],
        );
        step(
            &source,
            &compiled,
            target,
            b"A",
            (0, 1, false),
            b"",
            (0, 0),
            65536,
            true,
            ((2, 1, false), 0),
            &[],
        );
        step(
            &source,
            &compiled,
            target,
            b"A",
            (0, 1, true),
            b"",
            (0, 0),
            65536,
            true,
            ((2, 2, false), 0),
            &[(1, 13)],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, true),
            b"",
            (0, 0),
            65536,
            true,
            ((2, 1, false), 0),
            &[(0, 13)],
        );
    }
}

#[test]
fn exact_capacity_excludes_only_an_actual_crlf_terminator() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = source();
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        // Seeded near-capacity states use actual65536 storage, not a full-stream claim.
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 65536, false),
            b"\n",
            (0, 1),
            65536,
            false,
            ((1, 65536, false), 1),
            &[],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 65536, false),
            b"\r\n",
            (0, 2),
            65536,
            false,
            ((1, 65536, false), 2),
            &[],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 65536, true),
            b"\n",
            (0, 1),
            65536,
            false,
            ((1, 65536, false), 1),
            &[],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 65535, false),
            b"X\r\n",
            (0, 3),
            65536,
            false,
            ((1, 65536, false), 3),
            &[(65535, b'X')],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 65536, false),
            b"X\n",
            (0, 2),
            65536,
            false,
            ((4, 65536, false), 1),
            &[],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 65536, true),
            b"X\n",
            (0, 2),
            65536,
            false,
            ((4, 65536, true), 1),
            &[],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 65536, true),
            b"",
            (0, 0),
            65536,
            true,
            ((4, 65536, true), 0),
            &[],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, false),
            b"AB\n",
            (0, 3),
            1,
            false,
            ((4, 1, false), 2),
            &[(0, b'A')],
        );
    }
}

#[test]
fn invalid_bounds_fail_before_access_and_stopped_states_are_sticky() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = source();
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        for (range, maximum, buffered) in [
            ((0, 1), 0, 0),
            ((0, 1), 65537, 0),
            ((0, 0), 65536, 0),
            ((0, 4097), 65536, 0),
            ((2, 1), 65536, 0),
            ((0, 1), 1, 2),
        ] {
            step(
                &source,
                &compiled,
                target,
                b"",
                (0, buffered, false),
                b"X",
                range,
                maximum,
                false,
                ((5, buffered, false), range.0),
                &[],
            );
        }
        for phase in 1..=5 {
            for eof in [false, true] {
                step(
                    &source,
                    &compiled,
                    target,
                    b"A",
                    (phase, 1, false),
                    b"X\n",
                    (0, 2),
                    65536,
                    eof,
                    ((phase, 1, false), 0),
                    &[],
                );
            }
        }
    }
}
