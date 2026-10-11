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

#[test]
fn resumed_cursor_last_slot_and_eof_bounds() {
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
            b"A\nB\n",
            (2, 4),
            65536,
            false,
            ((1, 1, false), 4),
            &[(0, b'B')],
        );
        let mut full = vec![255; 4096];
        full[4094] = b'A';
        full[4095] = b'\n';
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 0, false),
            &full,
            (4094, 4096),
            65536,
            false,
            ((1, 1, false), 4096),
            &[(0, b'A')],
        );
        step(
            &source,
            &compiled,
            target,
            b"",
            (0, 65535, true),
            b"X",
            (0, 1),
            65536,
            false,
            ((4, 65536, false), 1),
            &[(65535, 13)],
        );
        for (maximum, used) in [(0, 0), (65537, 0), (1, 2)] {
            step(
                &source,
                &compiled,
                target,
                b"",
                (0, used, true),
                b"",
                (0, 0),
                maximum,
                true,
                ((5, used, true), 0),
                &[],
            );
        }
    }
}

fn composition_source() -> String {
    // A bounded source-owned witness, not a live driver: two raw chunk prefixes,
    // actual returned state/buffer reuse, preflight then record validation.
    source_entry(
        "struct FramedRecords { stage:u8, status:u8, lines:usize, cursor:usize, phase:u8, total:u64, }
         fn main(inout line:[u8;65536],chunk:[u8;4096],cut:usize,end:usize,maximum:usize)->FramedRecords !{panic} {
            var frame = FrameState{phase:0_u8,used:0_usize,cr:false};
            var cursor = 0_usize; var supplied = cut; var second = false;
            var stage = 0_u8; var status = 0_u8; var lines = 0_usize;
            var total = 0_u64; var steps = 0_usize;
            while frame.phase != 3_u8 && status == 0_u8 && steps < 32_usize {
                if cursor < supplied { cursor = frame_chunk(inout line,inout frame,chunk,cursor,supplied,maximum); }
                else {
                    if second { frame_end(inout line,inout frame,maximum); }
                    else { second = true; supplied = end; };
                };
                if frame.phase == 4_u8 { stage = 1_u8; status = 2_u8; lines = lines + 1_usize; };
                if frame.phase == 5_u8 { stage = 1_u8; status = 1_u8; };
                if frame.phase == 1_u8 || frame.phase == 2_u8 {
                    lines = lines + 1_usize;
                    status = preflight(line,0_usize,frame.used,maximum,32_usize);
                    if status != 0_u8 { stage = 1_u8; }
                    else {
                        let record = parse_record(line,0_usize,frame.used,256_usize);
                        status = record.status;
                        if status != 0_u8 { stage = 2_u8; }
                        else { total = total + record.duration_ms; };
                    };
                    if status == 0_u8 {
                        var phase = 0_u8;
                        if frame.phase == 2_u8 { phase = 3_u8; };
                        frame = FrameState{phase:phase,used:0_usize,cr:false};
                    };
                };
                steps = steps + 1_usize;
            };
            FramedRecords{stage:stage,status:status,lines:lines,cursor:cursor,phase:frame.phase,total:total}
         }",
    )
}

fn composition(target: TargetPointerWidth) {
    const GOOD: &[u8] = br#"{"service":"a","level":"info","duration_ms":7}"#;
    let mut crlf = GOOD.to_vec();
    crlf.extend_from_slice(b"\r\n");
    let mut blank = GOOD.to_vec();
    blank.extend_from_slice(b"\n\n");
    let mut pair = GOOD.to_vec();
    pair.push(b'\n');
    pair.extend_from_slice(GOOD);
    pair.push(b'\n');
    let unicode = b"{\"service\":\"\xc3\xa9\",\"level\":\"info\",\"duration_ms\":0}\n";
    let source = composition_source();
    let compiled = compile_source_with_admission_and_compilation_limits(
        source.as_bytes(),
        target,
        &mut budget(),
        composed_limits(8192, 8192, 8192),
    )
    .unwrap();
    let cases = [
        (b"".as_slice(), 0, 65536, (0, 0, 0, 0, 3, 0)),
        (GOOD, 1, 65536, (0, 0, 1, GOOD.len(), 3, 7)),
        (
            crlf.as_slice(),
            crlf.len() - 1,
            65536,
            (0, 0, 1, crlf.len(), 3, 7),
        ),
        (
            unicode.as_slice(),
            13,
            65536,
            (0, 0, 1, unicode.len(), 3, 0),
        ),
        (
            pair.as_slice(),
            pair.len(),
            65536,
            (0, 0, 2, pair.len(), 3, 14),
        ),
        (
            blank.as_slice(),
            blank.len(),
            65536,
            // Frozen decoder plan and processing.rs: syntax2, not invalid-span1.
            // Public behavior remains JSON error on physical line2.
            (2, 2, 2, blank.len(), 1, 7),
        ),
        (b"{}\nXXXXXXXXX", 12, 2, (2, 4, 1, 3, 1, 0)),
        (b"\r\xff\n", 1, 65536, (1, 3, 1, 3, 1, 0)),
        (b"\xef\xbb\xbf\n", 1, 65536, (1, 3, 1, 4, 1, 0)),
    ];
    assert_eq!(cases.len(), 9);
    for (bytes, cut, maximum, (stage, status, lines, cursor, phase, total)) in cases {
        let ptr = pointer(target);
        let output = observe_with_engine_and_compilation_limits(
            source.as_bytes(),
            &compiled,
            target,
            vec![
                buffer(65536, b"", 165),
                buffer(4096, bytes, 255),
                unsigned(ptr, cut as u128),
                unsigned(ptr, bytes.len() as u128),
                unsigned(ptr, maximum as u128),
            ],
            // Reuse the existing line-composition diagnostic profile; not defaults.
            json_reference_limits().with_value_elements(256_000_000),
            diagnostic_limits().with_value_elements(32_000_000),
            AdmissionLimits::new(8_000_000, 32_000, 128).unwrap(),
            composed_limits(8192, 8192, 8192),
        );
        let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
            panic!("FramedRecords: {output:?}")
        };
        assert_eq!(
            fields.as_ref(),
            [
                unsigned(IntegerWidth::W8, stage),
                unsigned(IntegerWidth::W8, status),
                unsigned(ptr, lines),
                unsigned(ptr, cursor as u128),
                unsigned(IntegerWidth::W8, phase),
                unsigned(IntegerWidth::W64, total)
            ],
            "framing composition {bytes:?} split={cut}"
        );
    }
}

pub(super) fn composed_limits(nodes: usize, edges: usize, provenance: usize) -> CompilationLimits {
    let mut limits = compilation_limits();
    let old = limits.semantic;
    limits.semantic = SemanticLimits::new(
        old.max_definitions(),
        nodes,
        edges,
        old.max_property_bytes(),
        provenance,
        old.max_provenance_edges(),
        old.max_scc_members(),
        old.max_scc_edges(),
        old.max_transcript_bytes(),
        old.max_decoder_bytes(),
        old.max_decoder_depth(),
        old.max_diagnostics(),
        old.max_projection_nodes(),
        old.max_explanation_bytes(),
    )
    .unwrap();
    limits
}

#[test]
fn composition_compiler_capacity_boundary() {
    let source = composition_source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let old = compile_source_with_admission(source.as_bytes(), target, &mut budget())
            .err()
            .unwrap();
        assert!(matches!(old, CheckedCompilationError::Source(ref message)
            if message == "LimitExceeded(ProvenanceRecords)"));
        let candidate = compile_source_with_admission_and_compilation_limits(
            source.as_bytes(),
            target,
            &mut budget(),
            composed_limits(8192, 8192, 8192),
        )
        .unwrap();
        let required = [
            candidate.semantic.nodes().len(),
            candidate
                .semantic
                .nodes()
                .iter()
                .map(|node| node.children().len())
                .sum(),
            candidate.semantic.provenance().len(),
        ];
        println!("framing compiler {target:?}: nodes/child-edges/provenance={required:?}");
        assert_eq!(
            required,
            [4170, 4114, 4170],
            "October10 current composed source capacity"
        );
        assert!(required[2] > 4096 && required.iter().all(|&n| n > 0 && n <= 8192));
        for (index, name) in ["Nodes", "ChildEdges", "ProvenanceRecords"]
            .into_iter()
            .enumerate()
        {
            for accepted in [true, false] {
                let mut capacity = required;
                if !accepted {
                    capacity[index] -= 1;
                }
                let result = compile_source_with_admission_and_compilation_limits(
                    source.as_bytes(),
                    target,
                    &mut budget(),
                    composed_limits(capacity[0], capacity[1], capacity[2]),
                );
                assert_eq!(
                    result.is_ok(),
                    accepted,
                    "compiler exact boundary {target:?} {name} {capacity:?}"
                );
                if !accepted {
                    assert!(
                        matches!(result.err().unwrap(), CheckedCompilationError::Source(ref message)
                    if message == &format!("LimitExceeded({name})"))
                    );
                }
            }
        }
    }
}

#[test]
fn composition_w32() {
    composition(TargetPointerWidth::W32);
}
#[test]
fn composition_w64() {
    composition(TargetPointerWidth::W64);
}

#[test]
fn wrong_framing_is_detected_by_unchanged_literal_oracles() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let original = source();
        for (before, after, eof, marker) in [
            (
                "phase = 1_u8;",
                "phase = 0_u8;",
                false,
                "frame state/cursor",
            ),
            (
                "line[length] = 13_u8;",
                "line[length] = 0_u8;",
                true,
                "frame complete buffer",
            ),
        ] {
            assert_eq!(
                original.matches(before).count(),
                if eof { 2 } else { 1 },
                "exact fault sites"
            );
            let changed = original.replace(before, after);
            assert_ne!(changed, original);
            let compiled =
                compile_source_with_admission(changed.as_bytes(), target, &mut budget()).unwrap();
            let failure = std::panic::catch_unwind(|| {
                if eof {
                    step(
                        &changed,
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
                } else {
                    step(
                        &changed,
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
            })
            .expect_err("framing fault survived unchanged oracle");
            let text = failure
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| failure.downcast_ref::<&str>().copied())
                .unwrap_or("");
            assert!(text.contains(marker), "unrelated failure: {text}");
            println!("intended framing assertion kill {target:?}: {marker}");
        }
        let compiled =
            compile_source_with_admission(original.as_bytes(), target, &mut budget()).unwrap();
        step(
            &original,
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
            &original,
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
