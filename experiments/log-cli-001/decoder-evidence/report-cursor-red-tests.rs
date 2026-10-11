//! Stateful report traversal over the producer's sorted index; literal outputs.
use super::*;

type StepInput = (u64, u64, u8, bool, bool); // used, next, latched status, human, repeat
type StepExpected<'a> = (u8, u64, &'a [u8]); // status, next, emitted bytes

fn source() -> String {
    source_entry(
        "struct ChunkObservation { status:u8, used:usize, next:usize, latched:u8, }
         fn main(groups:[Group;4096],order:[usize;4096],used:usize,inout out:[u8;4096],next:usize,status:u8,human:bool,again:bool)->ChunkObservation !{panic} {
            var cursor = ReportCursor{status:status,next:next};
            var part = render_next(groups,order,used,inout out,inout cursor,human);
            if again { part = render_next(groups,order,used,inout out,inout cursor,human); };
            ChunkObservation{status:part.status,used:part.used,next:cursor.next,latched:cursor.status}
         }",
    )
}

fn pointer(target: TargetPointerWidth) -> IntegerWidth {
    if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    }
}

fn order(target: TargetPointerWidth, prefix: &[u64]) -> RuntimeValue {
    let mut values = vec![unsigned(pointer(target), 9999); 4096];
    for (slot, value) in values.iter_mut().zip(prefix) {
        *slot = unsigned(pointer(target), (*value).into());
    }
    RuntimeValue::Array(values.into())
}

fn reverse_rows(compiled: &Compilation, target: TargetPointerWidth) -> Vec<RuntimeValue> {
    let mut rows = initial_groups(compiled, target);
    rows[0] = group_value(compiled, target, b"z", 165, [1, 7, 7]);
    rows[1] = group_value(compiled, target, b"a", 165, [2, 12, 7]);
    rows
}

fn assert_step(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    state: (Vec<RuntimeValue>, RuntimeValue),
    input: StepInput,
    expected: StepExpected<'_>,
) {
    let (used, next, status, human, again) = input;
    let (expected_status, expected_next, bytes) = expected;
    let original = vec![unsigned(IntegerWidth::W8, 165); 4096];
    let mut expected_buffer = original.clone();
    for (slot, byte) in expected_buffer.iter_mut().zip(bytes) {
        *slot = unsigned(IntegerWidth::W8, (*byte).into());
    }
    let output = observe_with_admission_limits(
        source.as_bytes(),
        compiled,
        target,
        vec![
            RuntimeValue::Array(state.0.into()),
            state.1,
            unsigned(pointer(target), used.into()),
            RuntimeValue::Array(original.into()),
            unsigned(pointer(target), next.into()),
            unsigned(IntegerWidth::W8, status.into()),
            RuntimeValue::Bool(human),
            RuntimeValue::Bool(again),
        ],
        json_reference_limits(),
        AdmissionLimits::new(8_000_000, 32_000, 128).unwrap(),
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("ChunkObservation")
    };
    assert_eq!(
        fields.as_ref(),
        [
            unsigned(IntegerWidth::W8, expected_status.into()),
            unsigned(pointer(target), bytes.len() as u128),
            unsigned(pointer(target), expected_next.into()),
            unsigned(IntegerWidth::W8, expected_status.into()),
        ],
        "report result/cursor"
    );
    let [RuntimeValue::Array(actual)] = output.inout_outputs() else {
        panic!("report buffer")
    };
    assert!(
        actual.as_ref() == expected_buffer.as_slice(),
        "report whole-buffer oracle"
    );
}

fn sequences(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (human, prefix, suffix, first, second) in [
        (
            false,
            br#"{"groups":["#.as_slice(),
            b"]}\n".as_slice(),
            br#"{"service":"a","count":2,"duration_sum_ms":12,"duration_max_ms":7}"#.as_slice(),
            br#",{"service":"z","count":1,"duration_sum_ms":7,"duration_max_ms":7}"#.as_slice(),
        ),
        (
            true,
            b"service\tcount\tduration_sum_ms\tduration_max_ms\n",
            b"",
            b"\"a\"\t2\t12\t7\n",
            b"\"z\"\t1\t7\t7\n",
        ),
    ] {
        for (used, next, advanced, expected) in [
            (0, 0, 1, prefix),
            (0, 1, 2, suffix),
            (0, 2, 2, b"".as_slice()),
            (2, 0, 1, prefix),
            (2, 1, 2, first),
            (2, 2, 3, second),
            (2, 3, 4, suffix),
            (2, 4, 4, b""),
        ] {
            assert_step(
                &source,
                &compiled,
                target,
                (reverse_rows(&compiled, target), order(target, &[1, 0])),
                (used, next, 0, human, false),
                (0, advanced, expected),
            );
        }
        // A second terminal call is also inert.
        assert_step(
            &source,
            &compiled,
            target,
            (reverse_rows(&compiled, target), order(target, &[1, 0])),
            (2, 4, 0, human, true),
            (0, 4, b""),
        );
    }
}

fn rejections(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let max = if target == TargetPointerWidth::W32 {
        u32::MAX.into()
    } else {
        u64::MAX
    };
    for (used, next, status, index, expected) in [
        (4097, 0, 0, 1, 9),
        (max, 0, 0, 1, 9),
        (2, 5, 0, 1, 9),
        (2, max, 0, 1, 9),
        (2, 1, 0, 2, 9),
        (2, 1, 0, max, 9),
        (max, max, 7, max, 7), // existing failure wins before all malformed metadata
        (2, 1, 9, 1, 9),       // valid corrected state must not clear a prior failure
    ] {
        assert_step(
            &source,
            &compiled,
            target,
            (reverse_rows(&compiled, target), order(target, &[index, 0])),
            (used, next, status, false, true),
            (expected, next, b""),
        );
    }
    for human in [false, true] {
        let mut rows = reverse_rows(&compiled, target);
        rows[1] = group_value(&compiled, target, b"a\xff", 165, [2, 12, 7]);
        assert_step(
            &source,
            &compiled,
            target,
            (rows, order(target, &[1, 0])),
            (2, 1, 0, human, true),
            (9, 1, b""),
        );
    }
}

fn full_boundary(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let rows: Vec<_> = (0..4096)
        .map(|i| {
            group_value(
                &compiled,
                target,
                format!("g{i:04}").as_bytes(),
                165,
                [1, 7, 7],
            )
        })
        .collect();
    let indices: Vec<_> = (0..4096).collect();
    for (human, last, suffix) in [
        (
            false,
            br#",{"service":"g4095","count":1,"duration_sum_ms":7,"duration_max_ms":7}"#.as_slice(),
            b"]}\n".as_slice(),
        ),
        (true, b"\"g4095\"\t1\t7\t7\n", b""),
    ] {
        for (next, advanced, status, bytes) in [
            (4096, 4097, 0, last),
            (4097, 4098, 0, suffix),
            (4098, 4098, 0, b"".as_slice()),
            (4099, 4099, 9, b""),
        ] {
            assert_step(
                &source,
                &compiled,
                target,
                (rows.clone(), order(target, &indices)),
                (4096, next, 0, human, false),
                (status, advanced, bytes),
            );
        }
    }
}

fn composition(target: TargetPointerWidth) {
    // Small test-only capture, not a production whole-report allocation.
    let source=source_entry(
        "fn main(groups:[Group;4096],order:[usize;4096],used:usize,inout out:[u8;4096],human:bool)->RenderResult !{panic} {
            var scratch = out;
            var cursor = ReportCursor{status:0_u8,next:0_usize};
            var total = 0_usize;
            while cursor.status == 0_u8 && cursor.next <= used + 1_usize {
                let part = render_next(groups,order,used,inout scratch,inout cursor,human);
                var byte = 0_usize;
                while byte < part.used {
                    out[total] = scratch[byte];
                    total = total + 1_usize; byte = byte + 1_usize;
                };
            };
            RenderResult{status:cursor.status,used:total}
        }");
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (human,expected) in [
        (false,b"{\"groups\":[{\"service\":\"a\",\"count\":2,\"duration_sum_ms\":12,\"duration_max_ms\":7},{\"service\":\"z\",\"count\":1,\"duration_sum_ms\":7,\"duration_max_ms\":7}]}\n".as_slice()),
        (true,b"service\tcount\tduration_sum_ms\tduration_max_ms\n\"a\"\t2\t12\t7\n\"z\"\t1\t7\t7\n"),
    ] {
        let original=vec![unsigned(IntegerWidth::W8,165);4096];
        let mut expected_buffer=original.clone();
        for (slot,byte) in expected_buffer.iter_mut().zip(expected) {*slot=unsigned(IntegerWidth::W8,(*byte).into());}
        let output=observe_with_admission_limits(source.as_bytes(),&compiled,target,
            vec![RuntimeValue::Array(reverse_rows(&compiled,target).into()),order(target,&[1,0]),
                unsigned(pointer(target),2),RuntimeValue::Array(original.into()),RuntimeValue::Bool(human)],
            json_reference_limits(),AdmissionLimits::new(8_000_000,32_000,128).unwrap());
        let Some(Outcome::Return(RuntimeValue::Record{fields,..}))=output.outcome() else {panic!("RenderResult")};
        assert_eq!(fields.as_ref(),[unsigned(IntegerWidth::W8,0),unsigned(pointer(target),expected.len() as u128)]);
        let [RuntimeValue::Array(actual)]=output.inout_outputs() else {panic!("buffer")};
        assert!(actual.as_ref()==expected_buffer.as_slice(),"report whole-buffer oracle");
    }
}

#[test]
fn sorted_sequences_w32() {
    sequences(TargetPointerWidth::W32);
}
#[test]
fn sorted_sequences_w64() {
    sequences(TargetPointerWidth::W64);
}
#[test]
fn sticky_rejections_w32() {
    rejections(TargetPointerWidth::W32);
}
#[test]
fn sticky_rejections_w64() {
    rejections(TargetPointerWidth::W64);
}
#[test]
fn full_table_boundary_w32() {
    full_boundary(TargetPointerWidth::W32);
}
#[test]
fn full_table_boundary_w64() {
    full_boundary(TargetPointerWidth::W64);
}
#[test]
fn source_loop_composition_w32() {
    composition(TargetPointerWidth::W32);
}
#[test]
fn source_loop_composition_w64() {
    composition(TargetPointerWidth::W64);
}
