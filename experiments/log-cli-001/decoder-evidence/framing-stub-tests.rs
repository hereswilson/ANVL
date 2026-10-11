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
        actual.iter().zip(&expected_buffer).position(|(a, b)| a != b)
    );
}

#[test]
fn first_line_stops_before_later_bytes() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = source();
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        step(&source, &compiled, target, b"", (0, 0, false), b"A\nB", (0, 3), 65536,
            false, ((1, 1, false), 2), &[(0, b'A')]);
    }
}
