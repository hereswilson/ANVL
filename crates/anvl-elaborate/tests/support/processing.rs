//! Whole-line composition; fixed three-line fixtures are not a streaming driver.
use super::*;

type Options<'a> = (usize, usize, usize, usize, &'a [u8], u8, u64, bool);
type ExpectedRow<'a> = (&'a [u8], [u64; 3]);
type Expected<'a> = (u8, u8, usize, &'a [ExpectedRow<'a>], &'a [u64], &'a [u8]);
const DEFAULTS: Options<'static> = (65536, 32, 256, 4096, b"", 0, u64::MAX, false);

fn source() -> String {
    inline_source()
}

fn compile_composition(source: &str, target: TargetPointerWidth) -> Compilation {
    // The current kernel plus this caller needs4160 graph nodes/provenance
    // records and4104 child edges. Test-only headroom; shared/defaults unchanged.
    compile_source_with_admission_and_compilation_limits(
        source.as_bytes(),
        target,
        &mut budget(),
        framing::composed_limits(8192, 8192, 8192),
    )
    .unwrap()
}

#[test]
fn compiler_capacity_boundary() {
    let source = source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compile = |capacity: [usize; 3]| {
            compile_source_with_admission_and_compilation_limits(
                source.as_bytes(),
                target,
                &mut budget(),
                framing::composed_limits(capacity[0], capacity[1], capacity[2]),
            )
        };
        assert!(matches!(compile([4096; 3]),
            Err(CheckedCompilationError::Source(ref message))
            if message == "LimitExceeded(ProvenanceRecords)"));
        let candidate = compile([8192; 3]).unwrap();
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
        println!("processing compiler {target:?}: nodes/child-edges/provenance={required:?}");
        assert_eq!(
            required,
            [4160, 4104, 4160],
            "October10 current composed source capacity"
        );
        assert!(required[2] > 4096 && required.iter().all(|&n| n > 0 && n <= 8192));
        assert!(compile(required).is_ok(), "exact measured capacity");
        for (index, name) in ["Nodes", "ChildEdges", "ProvenanceRecords"]
            .into_iter()
            .enumerate()
        {
            let mut below = required;
            below[index] -= 1;
            assert!(
                matches!(compile(below),
                Err(CheckedCompilationError::Source(ref message))
                if message == &format!("LimitExceeded({name})")),
                "one below {name}"
            );
        }
    }
}

fn scoped_source() -> String {
    source_entry(
        "struct ProcessingObservation { stage:u8, status:u8, used:usize, lines:usize, rendered:usize, }
         fn reuse_line(inout buffer:[u8;65536],start:usize,end:usize)->usize !{panic} {
            var cursor = start;
            var length = 0_usize;
            while cursor < end {
                buffer[length] = buffer[cursor];
                length = length + 1_usize; cursor = cursor + 1_usize;
            };
            length
         }
         fn capture_piece(inout out:[u8;4096],total:usize,scratch:[u8;4096],used:usize)->usize !{panic} {
            var next = total;
            var byte = 0_usize;
            while byte < used {
                out[next] = scratch[byte];
                next = next + 1_usize; byte = byte + 1_usize;
            };
            next
         }
         fn main(inout groups:[Group;4096],inout order:[usize;4096],input:[u8;65536],ends:[usize;3],lines:usize,maximum_line:usize,maximum_depth:usize,maximum_service:usize,maximum_groups:usize,storage:[u8;256],filter:[u8;256],filter_length:usize,enabled:bool,minimum:u8,counter_max:u64,inout out:[u8;4096],human:bool)->ProcessingObservation !{panic} {
            var buffer = input;
            var state = LineResult{stage:0_u8,status:0_u8,used:0_usize};
            var line = 0_usize;
            var start = 0_usize;
            while line < lines && state.status == 0_u8 {
                let end = ends[line];
                let length = reuse_line(inout buffer,start,end);
                state = process_line(inout groups,inout order,state.used,buffer,0_usize,length,maximum_line,maximum_depth,maximum_service,storage,filter,filter_length,enabled,minimum,maximum_groups,counter_max);
                start = end;
                line = line + 1_usize;
            };
            buffer[0_usize] = 255_u8;
            var total = 0_usize;
            if state.status == 0_u8 {
                var scratch = out;
                var report = ReportCursor{status:0_u8,next:0_usize};
                while report.status == 0_u8 && report.next <= state.used + 1_usize {
                    let part = render_next(groups,order,state.used,inout scratch,inout report,human);
                    total = capture_piece(inout out,total,scratch,part.used);
                };
            };
            ProcessingObservation{stage:state.stage,status:state.status,used:state.used,lines:line,rendered:total}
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

fn arguments(
    compiled: &Compilation,
    target: TargetPointerWidth,
    lines: &[&[u8]],
    options: Options<'_>,
) -> Vec<RuntimeValue> {
    assert!(lines.len() <= 3, "bounded source fixture");
    let (
        maximum_line,
        maximum_depth,
        maximum_service,
        maximum_groups,
        filter,
        minimum,
        counter,
        human,
    ) = options;
    let mut input = vec![unsigned(IntegerWidth::W8, 255); 65536];
    let mut ends = vec![unsigned(pointer(target), 0); 3];
    let mut used = 0;
    for (line, raw) in lines.iter().enumerate() {
        for byte in *raw {
            input[used] = unsigned(IntegerWidth::W8, (*byte).into());
            used += 1;
        }
        ends[line] = unsigned(pointer(target), used as u128);
    }
    vec![
        RuntimeValue::Array(initial_groups(compiled, target).into()),
        RuntimeValue::Array(vec![unsigned(pointer(target), 9999); 4096].into()),
        RuntimeValue::Array(input.into()),
        RuntimeValue::Array(ends.into()),
        unsigned(pointer(target), lines.len() as u128),
        unsigned(pointer(target), maximum_line as u128),
        unsigned(pointer(target), maximum_depth as u128),
        unsigned(pointer(target), maximum_service as u128),
        unsigned(pointer(target), maximum_groups as u128),
        byte_storage(b"", 90),
        byte_storage(filter, 90),
        unsigned(pointer(target), filter.len() as u128),
        RuntimeValue::Bool(!filter.is_empty()),
        unsigned(IntegerWidth::W8, minimum.into()),
        unsigned(IntegerWidth::W64, counter.into()),
        RuntimeValue::Array(vec![unsigned(IntegerWidth::W8, 165); 4096].into()),
        RuntimeValue::Bool(human),
    ]
}

fn check(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    lines: &[&[u8]],
    options: Options<'_>,
    expected: Expected<'_>,
) {
    let (stage, status, processed, rows, indices, bytes) = expected;
    let output = observe_with_engine_and_compilation_limits(
        source.as_bytes(),
        compiled,
        target,
        arguments(compiled, target, lines, options),
        // Three-line parse+report measured128282969 elements;128M stops.
        // Composition-only diagnostic headroom, no shared/product limit change.
        json_reference_limits().with_value_elements(256_000_000),
        // Measured inline/scoped complete at32M, both stop at16M; composition only.
        diagnostic_limits().with_value_elements(32_000_000),
        AdmissionLimits::new(8_000_000, 32_000, 128).unwrap(),
        framing::composed_limits(8192, 8192, 8192),
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("ProcessingObservation")
    };
    assert_eq!(
        fields.as_ref(),
        [
            unsigned(IntegerWidth::W8, stage.into()),
            unsigned(IntegerWidth::W8, status.into()),
            unsigned(pointer(target), rows.len() as u128),
            unsigned(pointer(target), processed as u128),
            unsigned(pointer(target), bytes.len() as u128),
        ],
        "processing stage/status/progress"
    );
    let [
        RuntimeValue::Array(actual_rows),
        RuntimeValue::Array(actual_order),
        RuntimeValue::Array(actual_bytes),
    ] = output.inout_outputs()
    else {
        panic!("processing copyback")
    };
    let mut expected_rows = initial_groups(compiled, target);
    for (slot, (key, counters)) in expected_rows.iter_mut().zip(rows) {
        *slot = group_value(compiled, target, key, 90, *counters);
    }
    assert!(
        actual_rows.as_ref() == expected_rows.as_slice(),
        "processing complete groups"
    );
    let mut expected_order = vec![unsigned(pointer(target), 9999); 4096];
    for (slot, index) in expected_order.iter_mut().zip(indices) {
        *slot = unsigned(pointer(target), (*index).into());
    }
    assert!(
        actual_order.as_ref() == expected_order.as_slice(),
        "processing complete order"
    );
    let mut expected_bytes = vec![unsigned(IntegerWidth::W8, 165); 4096];
    for (slot, byte) in expected_bytes.iter_mut().zip(bytes) {
        *slot = unsigned(IntegerWidth::W8, (*byte).into());
    }
    assert!(
        actual_bytes.as_ref() == expected_bytes.as_slice(),
        "processing complete output"
    );
}

const Z: &[u8] = br#"{"service":"z","level":"info","duration_ms":7}"#;
const A: &[u8] = br#"{"service":"a","level":"info","duration_ms":2}"#;
const ESCAPED_Z: &[u8] = br#"{"service":"\u007a","level":"info","duration_ms":5}"#;
const API: &[u8] = br#"{"service":"api","level":"warn","duration_ms":7}"#;
const INVALID_HIDDEN: &[u8] = br#"{"service":"hidden","level":"debug","duration_ms":true}"#;

fn success(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_composition(&source, target);
    for (human,bytes) in [
        (false,b"{\"groups\":[{\"service\":\"a\",\"count\":1,\"duration_sum_ms\":2,\"duration_max_ms\":2},{\"service\":\"z\",\"count\":2,\"duration_sum_ms\":12,\"duration_max_ms\":7}]}\n".as_slice()),
        (true,b"service\tcount\tduration_sum_ms\tduration_max_ms\n\"a\"\t1\t2\t2\n\"z\"\t2\t12\t7\n"),
    ] {
        let mut options=DEFAULTS; options.7=human;
        check(&source,&compiled,target,&[Z,A,ESCAPED_Z],options,
            (0,0,3,&[(b"z",[2,12,7]),(b"a",[1,2,2])],&[1,0],bytes));
    }
}

fn empty_and_filtered(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_composition(&source, target);
    for lines in [&[][..], &[Z][..]] {
        let mut options = DEFAULTS;
        options.4 = b"api";
        check(
            &source,
            &compiled,
            target,
            lines,
            options,
            (0, 0, lines.len(), &[], &[], b"{\"groups\":[]}\n"),
        );
    }
    check(
        &source,
        &compiled,
        target,
        &[b""],
        DEFAULTS,
        (2, 2, 1, &[], &[], b""),
    );
    let mut options = DEFAULTS;
    options.4 = b"api";
    options.5 = 2;
    check(&source,&compiled,target,&[API,Z,API],options,
        (0,0,3,&[(b"api",[2,14,7])],&[0],b"{\"groups\":[{\"service\":\"api\",\"count\":2,\"duration_sum_ms\":14,\"duration_max_ms\":7}]}\n"));
}

fn precedence(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_composition(&source, target);
    for (raw, stage, status, maximum_line, maximum_service) in [
        (b"\r\xff".as_slice(), 1, 3, 65536, 256),
        (b"\r\xff", 1, 2, 1, 256),
        (br#"{"x":"\ud800","x":0}"#, 2, 2, 65536, 256),
        (
            br#"{"service":"api","level":"info","duration_ms":true}"#,
            2,
            4,
            65536,
            1,
        ),
        (b"\r", 1, 4, 65536, 256),
    ] {
        let mut options = DEFAULTS;
        options.0 = maximum_line;
        options.2 = maximum_service;
        check(
            &source,
            &compiled,
            target,
            &[raw],
            options,
            (stage, status, 1, &[], &[], b""),
        );
    }
}

fn first_failure(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_composition(&source, target);
    let mut options = DEFAULTS;
    options.4 = b"api";
    options.5 = 2;
    check(
        &source,
        &compiled,
        target,
        &[API, INVALID_HIDDEN, API],
        options,
        (2, 4, 2, &[(b"api", [1, 7, 7])], &[0], b""),
    );
    let first = br#"{"service":"a","level":"info","duration_ms":1}"#.as_slice();
    options = DEFAULTS;
    options.3 = 1;
    options.6 = 1;
    for (second, status) in [
        (
            br#"{"service":"b","level":"info","duration_ms":2}"#.as_slice(),
            7,
        ),
        (br#"{"service":"a","level":"info","duration_ms":0}"#, 8),
    ] {
        check(
            &source,
            &compiled,
            target,
            &[first, second, first],
            options,
            (3, status, 2, &[(b"a", [1, 1, 1])], &[0], b""),
        );
    }
}

#[test]
fn success_w32() {
    success(TargetPointerWidth::W32);
}
#[test]
fn success_w64() {
    success(TargetPointerWidth::W64);
}
#[test]
fn empty_and_filtered_w32() {
    empty_and_filtered(TargetPointerWidth::W32);
}
#[test]
fn empty_and_filtered_w64() {
    empty_and_filtered(TargetPointerWidth::W64);
}
#[test]
fn precedence_w32() {
    precedence(TargetPointerWidth::W32);
}
#[test]
fn precedence_w64() {
    precedence(TargetPointerWidth::W64);
}
#[test]
fn first_failure_w32() {
    first_failure(TargetPointerWidth::W32);
}
#[test]
fn first_failure_w64() {
    first_failure(TargetPointerWidth::W64);
}

#[test]
#[ignore = "bounded reference work diagnosis; not application resource qualification"]
fn reference_work_probe() {
    for render in [false, true] {
        let original = inline_source();
        assert_eq!(original.matches("if state.status == 0_u8 {").count(), 1);
        let source = if render {
            original
        } else {
            original.replace("if state.status == 0_u8 {", "if false {")
        };
        let target = TargetPointerWidth::W32;
        let compiled = compile_composition(&source, target);
        let context = compiled.program.nominal_context().unwrap();
        let CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("function")
        };
        for count in 1..=3 {
            for elements in [128_000_000, 512_000_000] {
                let limits = json_reference_limits().with_value_elements(elements);
                let mut admission =
                    AdmissionBudget::new(AdmissionLimits::new(8_000_000, 32_000, 128).unwrap());
                let values = arguments(&compiled, target, &[Z, A, ESCAPED_Z][..count], DEFAULTS)
                    .into_iter()
                    .zip(parameters)
                    .map(|(v, p)| {
                        ValidatedValue::from_untyped(
                            v,
                            p.ty.clone(),
                            context.clone(),
                            target,
                            &mut admission,
                        )
                        .unwrap()
                    })
                    .collect::<Vec<_>>();
                let input = MachineInput::from_typed(
                    values,
                    [],
                    [],
                    limits,
                    context.clone(),
                    compiled.program.entry(),
                    target,
                    &mut admission,
                )
                .unwrap();
                let result = Interpreter::new_with_admitted_input(&compiled.graph, input)
                    .unwrap()
                    .run();
                let audit = result.audit();
                println!(
                    "processing reference render={render} lines={count} allowance={elements} complete={} limit={:?} transitions={} elements={} bytes={}",
                    result.complete(),
                    result.limit(),
                    audit.transitions(),
                    audit.value_elements(),
                    audit.value_bytes()
                );
            }
        }
    }
}

// Frozen alternative to the group-free fixture loops; identical workload/oracles.
fn inline_source() -> String {
    let mut text = scoped_source();
    let first = text.find("         fn reuse_line(").unwrap();
    let last = text.find("         fn main(inout groups:").unwrap();
    text.replace_range(first..last, "");
    for (from,to) in [
        ("let length = reuse_line(inout buffer,start,end);",
         "var cursor = start; var length = 0_usize;
          while cursor < end { buffer[length] = buffer[cursor]; length = length + 1_usize; cursor = cursor + 1_usize; };"),
        ("total = capture_piece(inout out,total,scratch,part.used);",
         "var byte = 0_usize;
          while byte < part.used { out[total] = scratch[byte]; total = total + 1_usize; byte = byte + 1_usize; };"),
    ] {
        assert_eq!(text.matches(from).count(),1);text=text.replace(from,to);
    }
    text
}

fn probe_input(
    compiled: &Compilation,
    target: TargetPointerWidth,
    count: usize,
    limits: MachineLimits,
) -> MachineInput {
    let context = compiled.program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(compiled.program.entry()).unwrap()
    else {
        panic!("function")
    };
    let mut admission = AdmissionBudget::new(AdmissionLimits::new(8_000_000, 32_000, 128).unwrap());
    let values = arguments(compiled, target, &[Z, A, ESCAPED_Z][..count], DEFAULTS)
        .into_iter()
        .zip(parameters)
        .map(|(v, p)| {
            ValidatedValue::from_untyped(v, p.ty.clone(), context.clone(), target, &mut admission)
                .unwrap()
        })
        .collect::<Vec<_>>();
    MachineInput::from_typed(
        values,
        [],
        [],
        limits,
        context.clone(),
        compiled.program.entry(),
        target,
        &mut admission,
    )
    .unwrap()
}

#[test]
#[ignore = "bounded per-engine/fixture comparison, not a production profile"]
fn engine_capacity_probe() {
    let target = TargetPointerWidth::W32;
    for (label, source) in [("inline", inline_source()), ("scoped", scoped_source())] {
        let compiled = compile_composition(&source, target);
        let reference = Interpreter::new_with_admitted_input(
            &compiled.graph,
            probe_input(
                &compiled,
                target,
                3,
                json_reference_limits().with_value_elements(256_000_000),
            ),
        )
        .unwrap()
        .run();
        println!(
            "processing {label} reference complete={} limit={:?} elements={} bytes={}",
            reference.complete(),
            reference.limit(),
            reference.audit().value_elements(),
            reference.audit().value_bytes()
        );
        assert!(reference.complete());
        let expected = reference.into_semantic_observation();
        for elements in [16_000_000, 32_000_000, 64_000_000] {
            let result = SsaInterpreter::new_with_admitted_input(
                &compiled.program,
                probe_input(
                    &compiled,
                    target,
                    3,
                    diagnostic_limits().with_value_elements(elements),
                ),
            )
            .unwrap()
            .run();
            println!(
                "processing {label} ssa allowance={elements} complete={} limit={:?}",
                result.complete(),
                result.limit()
            );
            if result.complete() {
                assert_eq!(
                    result, expected,
                    "complete reference/SSA fixture observations"
                );
            } else {
                assert_eq!(result.limit(), Some(EvaluationLimit::ValueElements));
            }
        }
    }
}

fn nonzero_span(target: TargetPointerWidth) {
    let source=source_entry("fn main(inout groups:[Group;4096],inout order:[usize;4096],input:[u8;65536],storage:[u8;256],start:usize,end:usize)->LineResult !{panic} {
        process_line(inout groups,inout order,0_usize,input,start,end,65536_usize,32_usize,256_usize,storage,storage,0_usize,false,0_u8,4096_usize,18446744073709551615_u64)
    }");
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let mut input = vec![unsigned(IntegerWidth::W8, 255); 65536];
    for (slot, byte) in input[7..].iter_mut().zip(Z) {
        *slot = unsigned(IntegerWidth::W8, (*byte).into());
    }
    let output = observe_with_engine_limits(
        source.as_bytes(),
        &compiled,
        target,
        vec![
            RuntimeValue::Array(initial_groups(&compiled, target).into()),
            RuntimeValue::Array(vec![unsigned(pointer(target), 9999); 4096].into()),
            RuntimeValue::Array(input.into()),
            byte_storage(b"", 90),
            unsigned(pointer(target), 7),
            unsigned(pointer(target), (7 + Z.len()) as u128),
        ],
        json_reference_limits().with_value_elements(256_000_000),
        diagnostic_limits().with_value_elements(32_000_000),
        AdmissionLimits::new(8_000_000, 32_000, 128).unwrap(),
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("LineResult")
    };
    assert_eq!(
        fields.as_ref(),
        [
            unsigned(IntegerWidth::W8, 0),
            unsigned(IntegerWidth::W8, 0),
            unsigned(pointer(target), 1)
        ],
        "processing span result"
    );
    let [RuntimeValue::Array(rows), RuntimeValue::Array(order)] = output.inout_outputs() else {
        panic!("copyback")
    };
    let mut expected = initial_groups(&compiled, target);
    expected[0] = group_value(&compiled, target, b"z", 90, [1, 7, 7]);
    assert!(
        rows.as_ref() == expected.as_slice(),
        "processing span groups"
    );
    let mut indices = vec![unsigned(pointer(target), 9999); 4096];
    indices[0] = unsigned(pointer(target), 0);
    assert!(
        order.as_ref() == indices.as_slice(),
        "processing span order"
    );
}
#[test]
fn nonzero_span_w32() {
    nonzero_span(TargetPointerWidth::W32);
}
#[test]
fn nonzero_span_w64() {
    nonzero_span(TargetPointerWidth::W64);
}

fn fault_controls(target: TargetPointerWidth) {
    let original = source();
    for (kind, before, after) in [
        (
            "stage",
            "LineResult { stage: 1_u8, status: checked, used: used }",
            "LineResult { stage: 2_u8, status: checked, used: used }",
        ),
        (
            "continue",
            "while line < lines && state.status == 0_u8 {",
            "while line < lines {",
        ),
        ("render", "if state.status == 0_u8 {", "if true {"),
    ] {
        assert_eq!(original.matches(before).count(), 1);
        let mutant = original.replace(before, after);
        for (source, fault) in [(&original, false), (&mutant, true), (&original, false)] {
            let compiled = compile_composition(source, target);
            let check_fault = || {
                if kind == "stage" {
                    check(
                        source,
                        &compiled,
                        target,
                        &[b"\r"],
                        DEFAULTS,
                        (1, 4, 1, &[], &[], b""),
                    );
                } else {
                    let mut options = DEFAULTS;
                    options.4 = b"api";
                    options.5 = 2;
                    check(
                        source,
                        &compiled,
                        target,
                        &[API, INVALID_HIDDEN, API],
                        options,
                        (2, 4, 2, &[(b"api", [1, 7, 7])], &[0], b""),
                    );
                }
            };
            if fault {
                let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(check_fault))
                    .expect_err("fault must reach unchanged processing oracle");
                let message = error
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| error.downcast_ref::<&str>().copied())
                    .unwrap_or("");
                assert!(
                    message.contains("processing stage/status/progress"),
                    "unrelated failure: {message}"
                );
            } else {
                check_fault();
            }
        }
    }
}
#[test]
fn fault_controls_w32() {
    fault_controls(TargetPointerWidth::W32);
}
#[test]
fn fault_controls_w64() {
    fault_controls(TargetPointerWidth::W64);
}

fn resource_boundaries(target: TargetPointerWidth) {
    let source = source();
    let compiled = compile_composition(&source, target);
    let reference = Interpreter::new_with_admitted_input(
        &compiled.graph,
        probe_input(
            &compiled,
            target,
            3,
            json_reference_limits().with_value_elements(256_000_000),
        ),
    )
    .unwrap()
    .run();
    assert!(reference.complete());
    let exact = reference.audit().value_elements();
    println!(
        "processing reference {target:?} measured elements={exact} bytes={} transitions={}",
        reference.audit().value_bytes(),
        reference.audit().transitions()
    );
    let expected = reference.into_semantic_observation();
    for (elements, accepted) in [(exact, true), (exact - 1, false)] {
        let result = Interpreter::new_with_admitted_input(
            &compiled.graph,
            probe_input(
                &compiled,
                target,
                3,
                json_reference_limits().with_value_elements(elements),
            ),
        )
        .unwrap()
        .run()
        .into_semantic_observation();
        assert_eq!(result.complete(), accepted);
        if accepted {
            assert_eq!(result, expected);
        } else {
            assert_eq!(result.limit(), Some(EvaluationLimit::ValueElements));
        }
    }
    // Bounded binary search locates this fixture's live-value peak, not a stable
    // threshold or an independent proof of the accounting formula.
    let run = |elements| {
        SsaInterpreter::new_with_admitted_input(
            &compiled.program,
            probe_input(
                &compiled,
                target,
                3,
                diagnostic_limits().with_value_elements(elements),
            ),
        )
        .unwrap()
        .run()
    };
    assert_eq!(
        run(16_000_000).limit(),
        Some(EvaluationLimit::ValueElements)
    );
    assert_eq!(run(32_000_000), expected);
    let mut low = 16_000_000;
    let mut high = 32_000_000;
    while low + 1 < high {
        let mid = low + (high - low) / 2;
        let result = run(mid);
        if result.complete() {
            assert_eq!(result, expected);
            high = mid;
        } else {
            assert_eq!(result.limit(), Some(EvaluationLimit::ValueElements));
            low = mid;
        }
    }
    assert_eq!(run(high), expected);
    assert_eq!(run(high - 1).limit(), Some(EvaluationLimit::ValueElements));
    println!("processing SSA {target:?} exact elements={high}; one below rejects");
}
#[test]
#[ignore = "bounded exact/one-below resource characterization, not production qualification"]
fn resource_boundaries_w32() {
    resource_boundaries(TargetPointerWidth::W32);
}
#[test]
#[ignore = "bounded exact/one-below resource characterization, not production qualification"]
fn resource_boundaries_w64() {
    resource_boundaries(TargetPointerWidth::W64);
}
