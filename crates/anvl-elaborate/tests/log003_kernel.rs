//! Raw bytes and hand-calculated expectations only; application logic is ANVL.
use anvl_elaborate::{
    CheckedCompilationError, Compilation, CompilationLimits, ElaborationLimits,
    PreparedSourceReference, compile_source_with_admission_and_compilation_limits,
    execute_source_reference_with_compilation_limits,
};
use anvl_runtime::{
    EvaluationLimit, IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    SemanticObservation, StructurallyValidatedOutput, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use anvl_ssa::SsaInterpreter;
use anvl_type::CanonicalType;

const SOURCE: &[u8] = include_bytes!("../../../examples/log-analysis/kernel.anvl");

#[path = "support/group_indexed.rs"]
mod group_indexed;

#[path = "support/render.rs"]
mod render;

#[path = "support/report.rs"]
mod report;

#[path = "support/processing.rs"]
mod processing;

#[path = "support/framing.rs"]
mod framing;

fn grouping_source() -> String {
    // Frozen linear comparator, not an alternate production implementation.
    let original =
        include_str!("../../../experiments/log-cli-001/decoder-evidence/group-linear.anvl");
    format!(
        "{}\n{}",
        original.replace("fn main(", "fn decimal_entry("),
        "fn main(inout groups:[Group;4096],used:usize,bytes:[u8;256],length:usize,selected:bool,status:u8,duration:u64,maximum_groups:usize,counter_max:u64)->FoldResult !{panic} { fold_record(inout groups,used,SelectedRecord{status:status,selected:selected,length:length,bytes:bytes,level:1_u8,duration_ms:duration},maximum_groups,counter_max) }",
    )
}

#[test]
#[ignore = "bounded grouping compiler diagnosis; not production qualification"]
fn grouping_compilation_capacity_probe() {
    let source = grouping_source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let old_limits = CompilationLimits {
            semantic: SemanticLimits::new(
                64, 4096, 4096, 65_536, 4096, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512,
                524_288,
            )
            .unwrap(),
            ..compilation_limits()
        };
        let old = compile_source_with_admission_and_compilation_limits(
            source.as_bytes(),
            target,
            &mut budget(),
            old_limits,
        )
        .err()
        .expect("original semantic property limit must reject");
        assert!(
            matches!(old, CheckedCompilationError::Source(ref error) if error == "LimitExceeded(PropertyBytes)")
        );
        println!("group compiler {target:?}: original property65536 => {old:?}");
        let mut accepted = false;
        for executable_limit in [4096, 8192] {
            let limits = CompilationLimits {
                semantic: SemanticLimits::new(
                    64, 4096, 4096, 131_072, 4096, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512,
                    524_288,
                )
                .unwrap(),
                elaboration: ElaborationLimits::new(64, executable_limit, 128),
                ..compilation_limits()
            };
            match compile_source_with_admission_and_compilation_limits(
                source.as_bytes(),
                target,
                &mut budget(),
                limits,
            ) {
                Ok(compiled) => {
                    println!(
                        "group compiler {target:?} executable_limit={executable_limit}: nodes={}, edges={}, provenance={}, executable={}, functions={}, SSA instructions={}",
                        compiled.semantic.nodes().len(),
                        compiled
                            .semantic
                            .nodes()
                            .iter()
                            .map(|node| node.children().len())
                            .sum::<usize>(),
                        compiled.semantic.provenance().len(),
                        compiled.graph.nodes().len(),
                        compiled.program.functions().len(),
                        compiled
                            .program
                            .functions()
                            .iter()
                            .flat_map(|function| function.function().blocks_ref())
                            .map(|block| block.instructions().len())
                            .sum::<usize>()
                    );
                    accepted = true;
                    break;
                }
                Err(error) => println!(
                    "group compiler {target:?} executable_limit={executable_limit}: {error:?}"
                ),
            }
        }
        assert!(accepted, "bounded candidate profiles did not compile");
    }
}

fn group_value(
    compiled: &Compilation,
    target: TargetPointerWidth,
    key: &[u8],
    poison: u8,
    counters: [u64; 3],
) -> RuntimeValue {
    let context = compiled.program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(compiled.program.entry()).unwrap()
    else {
        panic!("function")
    };
    let CanonicalType::Array { element, .. } = &parameters[0].ty else {
        panic!("group array")
    };
    let CanonicalType::Nominal { symbol, .. } = element.as_ref() else {
        panic!("group nominal")
    };
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    RuntimeValue::Record {
        definition: compiled.semantic.subject(symbol).unwrap().clone(),
        fields: Box::new([
            unsigned(pointer, key.len() as u128),
            byte_storage(key, poison),
            unsigned(IntegerWidth::W64, counters[0].into()),
            unsigned(IntegerWidth::W64, counters[1].into()),
            unsigned(IntegerWidth::W64, counters[2].into()),
        ]),
    }
}

#[test]
fn grouping_inserts_into_actual_4096_row_storage_w32() {
    grouping_inserts_into_actual_4096_row_storage(TargetPointerWidth::W32);
}

#[test]
fn grouping_inserts_into_actual_4096_row_storage_w64() {
    grouping_inserts_into_actual_4096_row_storage(TargetPointerWidth::W64);
}

fn grouping_inserts_into_actual_4096_row_storage(target: TargetPointerWidth) {
    let source = grouping_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let empty = group_value(&compiled, target, b"", 165, [0, 0, 0]);
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let output = observe_with_admission_limits(
        source.as_bytes(),
        &compiled,
        target,
        vec![
            RuntimeValue::Array(vec![empty.clone(); 4096].into()),
            unsigned(pointer, 0),
            byte_storage(b"api", 90),
            unsigned(pointer, 3),
            RuntimeValue::Bool(true),
            unsigned(IntegerWidth::W8, 0),
            unsigned(IntegerWidth::W64, 7),
            unsigned(pointer, 4096),
            unsigned(IntegerWidth::W64, u64::MAX.into()),
        ],
        json_reference_limits(),
        AdmissionLimits::new(8_000_000, 32_000, 128).unwrap(),
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("expected completed fold result");
    };
    assert_eq!(
        fields.as_ref(),
        &[unsigned(IntegerWidth::W8, 0), unsigned(pointer, 1)]
    );
    let [RuntimeValue::Array(rows)] = output.inout_outputs() else {
        panic!("expected group array copyback");
    };
    assert_eq!(rows.len(), 4096);
    assert_eq!(
        rows[0],
        group_value(&compiled, target, b"api", 90, [1, 7, 7])
    );
    for (index, row) in rows.iter().enumerate().skip(1) {
        assert_eq!(row, &empty, "unexpected mutation at group{index}");
    }
}

fn owned_key_source() -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input:[u8;65536],start:usize,end:usize,storage:[u8;256])->ServiceKey !{{panic}} {{ own_service(input,start,end,storage) }}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

// used, group limit, counter limit, key, selected, record status, duration
type FoldInput<'a> = (usize, usize, u64, &'a [u8], bool, u8, u64);
type FoldExpected = (u8, usize, Option<(usize, RuntimeValue)>);

fn group_arguments(
    target: TargetPointerWidth,
    rows: Vec<RuntimeValue>,
    input: FoldInput<'_>,
) -> Vec<RuntimeValue> {
    let (used, maximum, counter, key, selected, status, duration) = input;
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    vec![
        RuntimeValue::Array(rows.into()),
        unsigned(pointer, used as u128),
        byte_storage(&key[..key.len().min(256)], 90),
        unsigned(pointer, key.len() as u128),
        RuntimeValue::Bool(selected),
        unsigned(IntegerWidth::W8, status.into()),
        unsigned(IntegerWidth::W64, duration.into()),
        unsigned(pointer, maximum as u128),
        unsigned(IntegerWidth::W64, counter.into()),
    ]
}

fn full_group_reference_limits() -> MachineLimits {
    json_reference_limits()
        .with_value_elements(usize::try_from(8_000_000_000_u64).expect("64-bit measurement host"))
        .with_value_bytes(usize::try_from(8_589_934_592_u64).expect("64-bit measurement host"))
}

fn initial_groups(compiled: &Compilation, target: TargetPointerWidth) -> Vec<RuntimeValue> {
    vec![group_value(compiled, target, b"", 165, [0, 0, 0]); 4096]
}

fn assert_group_fold(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    rows: Vec<RuntimeValue>,
    input: FoldInput<'_>,
    expected: FoldExpected,
) -> SemanticObservation {
    assert_group_fold_with_reference_limits(
        source,
        compiled,
        target,
        rows,
        input,
        expected,
        json_reference_limits(),
    )
}

fn assert_group_fold_with_reference_limits(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    rows: Vec<RuntimeValue>,
    input: FoldInput<'_>,
    expected: FoldExpected,
    reference_limits: MachineLimits,
) -> SemanticObservation {
    let (used, maximum, counter, key, selected, status, duration) = input;
    eprintln!(
        "group {target:?}: used={used} max={maximum} counter={counter} key={key:?} selected={selected} status={status} duration={duration}"
    );
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let mut expected_rows = rows.clone();
    if let Some((index, value)) = expected.2 {
        expected_rows[index] = value;
    }
    let output = observe_with_admission_limits(
        source.as_bytes(),
        compiled,
        target,
        group_arguments(target, rows, input),
        reference_limits,
        AdmissionLimits::new(8_000_000, 32_000, 128).unwrap(),
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("expected completed group fold");
    };
    assert_eq!(
        fields.as_ref(),
        &[
            unsigned(IntegerWidth::W8, expected.0.into()),
            unsigned(pointer, expected.1 as u128)
        ]
    );
    let [RuntimeValue::Array(actual)] = output.inout_outputs() else {
        panic!("expected whole group copyback");
    };
    assert_eq!(actual.len(), 4096);
    for (index, (actual, expected)) in actual.iter().zip(&expected_rows).enumerate() {
        assert_eq!(actual, expected, "unexpected row{index}");
    }
    output
}

#[test]
fn grouping_updates_and_capacity_w32() {
    grouping_updates_and_capacity(TargetPointerWidth::W32);
}
#[test]
fn grouping_updates_and_capacity_w64() {
    grouping_updates_and_capacity(TargetPointerWidth::W64);
}
fn grouping_updates_and_capacity(target: TargetPointerWidth) {
    let source = grouping_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (before, amount, after) in [
        ([1, 7, 7], 3, [2, 10, 7]),
        ([1, 2, 2], 9, [2, 11, 9]),
        ([1, 0, 0], 0, [2, 0, 0]),
        ([1, 7, 7], 7, [2, 14, 7]),
        ([1, 0, 0], 4294967295, [2, 4294967295, 4294967295]),
    ] {
        let mut rows = initial_groups(&compiled, target);
        rows[0] = group_value(&compiled, target, b"z", 165, before);
        assert_group_fold(
            &source,
            &compiled,
            target,
            rows,
            (1, 1, u64::MAX, b"z", true, 0, amount),
            (
                0,
                1,
                Some((0, group_value(&compiled, target, b"z", 165, after))),
            ),
        );
    }
    let mut rows = initial_groups(&compiled, target);
    rows[0] = group_value(&compiled, target, b"z", 165, [1, 7, 7]);
    assert_group_fold(
        &source,
        &compiled,
        target,
        rows.clone(),
        (1, 2, u64::MAX, b"a", true, 0, 2),
        (
            0,
            2,
            Some((1, group_value(&compiled, target, b"a", 90, [1, 2, 2]))),
        ),
    );
    assert_group_fold(
        &source,
        &compiled,
        target,
        rows.clone(),
        (1, 1, u64::MAX, b"a", true, 0, 2),
        (7, 1, None),
    );
    assert_group_fold(
        &source,
        &compiled,
        target,
        rows,
        (1, 1, u64::MAX, b"a", false, 0, 2),
        (0, 1, None),
    );
}

#[test]
fn grouping_overflow_and_record_failures_w32() {
    grouping_overflow_and_record_failures(TargetPointerWidth::W32);
}
#[test]
fn grouping_overflow_and_record_failures_w64() {
    grouping_overflow_and_record_failures(TargetPointerWidth::W64);
}
fn grouping_overflow_and_record_failures(target: TargetPointerWidth) {
    let source = grouping_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (before, limit, amount, after) in [
        ([7, 0, 0], 7, 0, None),
        ([1, 7, 7], 7, 1, None),
        ([1, 8, 7], 7, 0, None),
        ([1, 6, 6], 7, 1, Some([2, 7, 6])),
        ([u64::MAX, 0, 0], u64::MAX, 0, None),
        ([1, u64::MAX, 7], u64::MAX, 1, None),
        (
            [u64::MAX - 1, u64::MAX - 1, 7],
            u64::MAX,
            1,
            Some([u64::MAX, u64::MAX, 7]),
        ),
    ] {
        let mut rows = initial_groups(&compiled, target);
        rows[0] = group_value(&compiled, target, b"api", 165, before);
        let expected = if let Some(counters) = after {
            (
                0,
                1,
                Some((0, group_value(&compiled, target, b"api", 165, counters))),
            )
        } else {
            (8, 1, None)
        };
        assert_group_fold(
            &source,
            &compiled,
            target,
            rows,
            (1, 1, limit, b"api", true, 0, amount),
            expected,
        );
    }
    // Missing group at capacity precedes the lowered-counter overflow.
    let mut rows = initial_groups(&compiled, target);
    rows[0] = group_value(&compiled, target, b"other", 165, [1, 0, 0]);
    assert_group_fold(
        &source,
        &compiled,
        target,
        rows,
        (1, 1, 5, b"api", true, 0, 7),
        (7, 1, None),
    );
    assert_group_fold(
        &source,
        &compiled,
        target,
        initial_groups(&compiled, target),
        (0, 1, 5, b"api", true, 0, 7),
        (8, 0, None),
    );
    for status in [2, 3, 4, 5, 6] {
        assert_group_fold(
            &source,
            &compiled,
            target,
            initial_groups(&compiled, target),
            (0, 1, u64::MAX, b"ignored", false, status, 7),
            (status, 0, None),
        );
    }
}

#[test]
fn grouping_identity_and_invalid_state_w32() {
    grouping_identity_and_invalid_state(TargetPointerWidth::W32);
}
#[test]
fn grouping_identity_and_invalid_state_w64() {
    grouping_identity_and_invalid_state(TargetPointerWidth::W64);
}
fn grouping_identity_and_invalid_state(target: TargetPointerWidth) {
    let source = grouping_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (left, right) in [
        (b"a".as_slice(), b"a\0".as_slice()),
        (b"api", b"API"),
        (b"\xc3\xa9", b"e\xcc\x81"),
    ] {
        let mut rows = initial_groups(&compiled, target);
        rows[0] = group_value(&compiled, target, left, 165, [1, 7, 7]);
        assert_group_fold(
            &source,
            &compiled,
            target,
            rows,
            (1, 2, u64::MAX, right, true, 0, 2),
            (
                0,
                2,
                Some((1, group_value(&compiled, target, right, 90, [1, 2, 2]))),
            ),
        );
    }
    // A poisoned inactive prefix must not be searched; insertion overwrites it.
    let mut rows = initial_groups(&compiled, target);
    rows[0] = group_value(&compiled, target, b"api", 165, [99, 99, 99]);
    assert_group_fold(
        &source,
        &compiled,
        target,
        rows,
        (0, 1, u64::MAX, b"api", true, 0, 2),
        (
            0,
            1,
            Some((0, group_value(&compiled, target, b"api", 90, [1, 2, 2]))),
        ),
    );
    // Isolate used > maximum_groups: valid rows cannot mask a missing guard.
    let mut rows = initial_groups(&compiled, target);
    rows[0] = group_value(&compiled, target, b"api", 165, [1, 7, 7]);
    rows[1] = group_value(&compiled, target, b"other", 165, [1, 2, 2]);
    assert_group_fold(
        &source,
        &compiled,
        target,
        rows,
        (2, 1, u64::MAX, b"api", true, 0, 7),
        (9, 2, None),
    );
    for input in [
        (4097, 4096, u64::MAX, b"api".as_slice(), true, 0, 7),
        (0, 0, u64::MAX, b"api", true, 0, 7),
        (0, 4097, u64::MAX, b"api", true, 0, 7),
        (0, 1, 0, b"api", true, 0, 7),
        (0, 1, u64::MAX, b"", true, 0, 7),
        (0, 1, u64::MAX, b"api", true, 0, 4294967296),
        (1, 1, u64::MAX, b"api", true, 0, 7), // invalid active empty key
    ] {
        assert_group_fold(
            &source,
            &compiled,
            target,
            initial_groups(&compiled, target),
            input,
            (9, input.0, None),
        );
    }
    let oversized = vec![b'a'; 257];
    assert_group_fold(
        &source,
        &compiled,
        target,
        initial_groups(&compiled, target),
        (0, 1, u64::MAX, &oversized, true, 0, 7),
        (9, 0, None),
    );
}

#[test]
fn grouping_state_survives_record_sequence_w32() {
    grouping_state_survives_record_sequence(TargetPointerWidth::W32);
}
#[test]
fn grouping_state_survives_record_sequence_w64() {
    grouping_state_survives_record_sequence(TargetPointerWidth::W64);
}
fn grouping_state_survives_record_sequence(target: TargetPointerWidth) {
    let source = grouping_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let mut rows = initial_groups(&compiled, target);
    for (used, key, amount, next_used, index, counters) in [
        (0, b"z".as_slice(), 7, 1, 0, [1, 7, 7]),
        (1, b"a".as_slice(), 2, 2, 1, [1, 2, 2]),
        (2, b"a".as_slice(), 3, 2, 1, [2, 5, 3]),
    ] {
        let output = assert_group_fold(
            &source,
            &compiled,
            target,
            rows,
            (used, 2, u64::MAX, key, true, 0, amount),
            (
                0,
                next_used,
                Some((index, group_value(&compiled, target, key, 90, counters))),
            ),
        );
        let [RuntimeValue::Array(next)] = output.inout_outputs() else {
            panic!("copyback");
        };
        // Only carry actual ANVL state; no host implementation computes totals.
        rows = next.to_vec();
    }
}

#[test]
fn grouping_full_active_update_w32() {
    grouping_full_active_boundary(TargetPointerWidth::W32, true);
}
#[test]
fn grouping_full_active_update_w64() {
    grouping_full_active_boundary(TargetPointerWidth::W64, true);
}
#[test]
fn grouping_full_active_rejects_new_key_w32() {
    grouping_full_active_boundary(TargetPointerWidth::W32, false);
}
#[test]
fn grouping_full_active_rejects_new_key_w64() {
    grouping_full_active_boundary(TargetPointerWidth::W64, false);
}
fn grouping_full_active_boundary(target: TargetPointerWidth, existing: bool) {
    let source = grouping_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let rows = (0..4096)
        .map(|index| {
            group_value(
                &compiled,
                target,
                format!("g{index:04}").as_bytes(),
                165,
                [1, 7, 7],
            )
        })
        .collect();
    let key = if existing {
        b"g4095".as_slice()
    } else {
        b"z".as_slice()
    };
    let expected = if existing {
        (
            0,
            4096,
            Some((4095, group_value(&compiled, target, key, 165, [2, 10, 7]))),
        )
    } else {
        (7, 4096, None)
    };
    // Diagnostic only after a retained128M stop: pure indexed reads avoid
    // physical base copies but preserve FULL-base cumulative logical charges.
    //4096 *1,073,153 =4,395,634,688 elements before helper/call overhead.
    //8B elements/8GiB logical bytes are not RSS or a production streaming profile.
    let reference_limits = full_group_reference_limits();
    assert_group_fold_with_reference_limits(
        &source,
        &compiled,
        target,
        rows,
        (4096, 4096, u64::MAX, key, true, 0, 3),
        expected,
        reference_limits,
    );
}

#[test]
fn grouping_wrong_result_controls_w32() {
    grouping_wrong_result_controls(TargetPointerWidth::W32);
}

#[test]
#[ignore = "explicit cumulative-charge characterization; not RSS or a stable profile"]
fn grouping_reference_charge_probe() {
    let source = grouping_source();
    println!("width,profile,complete,limit,transitions,elements,logical_bytes");
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("function");
        };
        for (label, limits, expected_limit) in [
            (
                "reference128M",
                json_reference_limits(),
                Some(EvaluationLimit::ValueElements),
            ),
            ("reference_full_table", full_group_reference_limits(), None),
        ] {
            let rows: Vec<_> = (0..4096)
                .map(|index| {
                    group_value(
                        &compiled,
                        target,
                        format!("g{index:04}").as_bytes(),
                        165,
                        [1, 7, 7],
                    )
                })
                .collect();
            let mut expected_rows = rows.clone();
            if expected_limit.is_none() {
                expected_rows[4095] = group_value(&compiled, target, b"g4095", 165, [2, 10, 7]);
            }
            let arguments =
                group_arguments(target, rows, (4096, 4096, u64::MAX, b"g4095", true, 0, 3));
            let mut admission =
                AdmissionBudget::new(AdmissionLimits::new(8_000_000, 32_000, 128).unwrap());
            let typed = arguments
                .into_iter()
                .zip(parameters)
                .map(|(value, parameter)| {
                    ValidatedValue::from_untyped(
                        value,
                        parameter.ty.clone(),
                        context.clone(),
                        target,
                        &mut admission,
                    )
                    .unwrap()
                })
                .collect::<Vec<_>>();
            let input = MachineInput::from_typed(
                typed,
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
                "{},{label},{},{:?},{},{},{}",
                target.bits(),
                result.complete(),
                result.limit(),
                audit.transitions(),
                audit.value_elements(),
                audit.value_bytes()
            );
            assert_eq!(result.limit(), expected_limit);
            let output = result
                .into_semantic_observation()
                .validate_structure(
                    context.clone(),
                    compiled.program.entry(),
                    target,
                    &mut AdmissionBudget::new(
                        AdmissionLimits::new(8_000_000, 32_000, 128).unwrap(),
                    ),
                )
                .unwrap();
            let observation = match output {
                StructurallyValidatedOutput::Complete(value) => {
                    assert!(expected_limit.is_none());
                    let value = value.into_observation();
                    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) =
                        value.outcome()
                    else {
                        panic!("expected completed FoldResult");
                    };
                    let pointer = if target == TargetPointerWidth::W32 {
                        IntegerWidth::Pointer32
                    } else {
                        IntegerWidth::Pointer64
                    };
                    assert_eq!(
                        fields.as_ref(),
                        [unsigned(IntegerWidth::W8, 0), unsigned(pointer, 4096)]
                    );
                    value
                }
                StructurallyValidatedOutput::Stopped(value) => {
                    assert_eq!(expected_limit, Some(EvaluationLimit::ValueElements));
                    assert!(value.outcome().is_none() && value.invalid().is_none());
                    value
                }
            };
            let [RuntimeValue::Array(actual)] = observation.inout_outputs() else {
                panic!("copyback");
            };
            assert_eq!(actual.len(), 4096);
            for (index, (actual, expected)) in actual.iter().zip(&expected_rows).enumerate() {
                assert_eq!(actual, expected, "charge probe row{index}");
            }
        }
    }
}
#[test]
fn grouping_wrong_result_controls_w64() {
    grouping_wrong_result_controls(TargetPointerWidth::W64);
}
fn grouping_wrong_result_controls(target: TargetPointerWidth) {
    let original = grouping_source();
    for (needle, replacement, before, amount, limit, correct, faulty) in [
        (
            "slot == used && used == maximum_groups",
            "used == maximum_groups",
            [1, 7, 7],
            3,
            u64::MAX,
            (0, Some([2, 10, 7])),
            (7, None),
        ),
        (
            "record.duration_ms > counter_max - sum",
            "record.duration_ms >= counter_max - sum",
            [1, 6, 6],
            1,
            7,
            (0, Some([2, 7, 6])),
            (8, None),
        ),
        (
            "if record.duration_ms > maximum { maximum = record.duration_ms; };",
            "maximum = record.duration_ms;",
            [1, 7, 7],
            3,
            u64::MAX,
            (0, Some([2, 10, 7])),
            (0, Some([2, 10, 3])),
        ),
    ] {
        assert_eq!(original.matches(needle).count(), 1);
        let mutant = original.replacen(needle, replacement, 1);
        for (source, expected) in [
            (&original, correct),
            (&mutant, faulty),
            (&original, correct),
        ] {
            let compiled =
                compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
            let mut rows = initial_groups(&compiled, target);
            rows[0] = group_value(&compiled, target, b"api", 165, before);
            let change = expected
                .1
                .map(|counters| (0, group_value(&compiled, target, b"api", 165, counters)));
            assert_group_fold(
                source,
                &compiled,
                target,
                rows,
                (1, 1, limit, b"api", true, 0, amount),
                (expected.0, 1, change),
            );
        }
    }
}

fn source_entry(entry: &str) -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\n{entry}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

fn key_comparison_source() -> String {
    source_entry(
        "fn main(left:[u8;256],left_length:usize,left_status:u8,right:[u8;256],right_length:usize,right_status:u8)->u8 !{panic} { compare_service(ServiceKey{status:left_status,length:left_length,bytes:left},ServiceKey{status:right_status,length:right_length,bytes:right}) }",
    )
}

fn byte_storage(prefix: &[u8], poison: u8) -> RuntimeValue {
    let mut bytes = vec![unsigned(IntegerWidth::W8, poison.into()); 256];
    for (index, byte) in prefix.iter().enumerate() {
        bytes[index] = unsigned(IntegerWidth::W8, (*byte).into());
    }
    RuntimeValue::Array(bytes.into())
}

fn assert_key_comparison(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    left: (&[u8], usize, u8),
    right: (&[u8], usize, u8),
    expected: u8,
) {
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let output = observe(
        source.as_bytes(),
        compiled,
        target,
        vec![
            byte_storage(left.0, 165),
            unsigned(pointer, left.1 as u128),
            unsigned(IntegerWidth::W8, left.2.into()),
            byte_storage(right.0, 90),
            unsigned(pointer, right.1 as u128),
            unsigned(IntegerWidth::W8, right.2.into()),
        ],
    );
    assert_eq!(
        output.outcome(),
        Some(&Outcome::Return(unsigned(
            IntegerWidth::W8,
            expected.into()
        ))),
        "key order {target:?}: {left:?} {right:?}"
    );
}

#[test]
fn owned_service_key_order_ignores_tail_and_preserves_prefixes() {
    let source = key_comparison_source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        for (left, right, expected) in [
            (&b"a"[..], &b"a"[..], 1),
            (b"a", b"a\0", 0),
            (b"a\0", b"aa", 0),
            (b"aa", b"a", 2),
            (b"api", b"API", 2),
            (b"\xee\x80\x80", b"\xf0\x90\x80\x80", 0),
            (b"e\xcc\x81", b"\xc3\xa9", 0),
            (b"\0", b"\0a", 0),
        ] {
            assert_key_comparison(
                &source,
                &compiled,
                target,
                (left, left.len(), 0),
                (right, right.len(), 0),
                expected,
            );
        }
        for invalid in [(b"".as_slice(), 0, 0), (b"a", 257, 0), (b"a", 1, 2)] {
            assert_key_comparison(&source, &compiled, target, invalid, (b"a", 1, 0), 3);
            assert_key_comparison(&source, &compiled, target, (b"a", 1, 0), invalid, 3);
        }
    }
}

fn selected_record_source() -> String {
    source_entry(
        "fn main(input:[u8;65536],end:usize,maximum:usize,storage:[u8;256],filter:[u8;256],filter_length:usize,enabled:bool,minimum:u8)->SelectedRecord !{panic} { prepare_record(input,0_usize,end,maximum,storage,filter,filter_length,enabled,minimum) }",
    )
}

type SelectionExpected<'a> = (u8, bool, &'a [u8], u8, u64);
type SelectionCase<'a> = (
    &'a [u8],
    usize,
    &'a [u8],
    usize,
    bool,
    u8,
    SelectionExpected<'a>,
);

#[test]
fn record_selection_validates_before_filtering_w32() {
    record_selection_validates_before_filtering(TargetPointerWidth::W32);
}

#[test]
fn record_selection_validates_before_filtering_w64() {
    record_selection_validates_before_filtering(TargetPointerWidth::W64);
}

fn record_selection_validates_before_filtering(target: TargetPointerWidth) {
    let source = selected_record_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let valid = br#"{"service":"a\u0070i","level":"info","duration_ms":7}"#;
    let cases: &[SelectionCase<'_>] = &[
        (valid, 256, b"", 0, false, 0, (0, true, b"api", 1, 7)),
        (valid, 256, b"api", 3, true, 1, (0, true, b"api", 1, 7)),
        (valid, 256, b"api", 3, true, 2, (0, false, b"api", 1, 7)),
        (valid, 256, b"ap", 2, true, 0, (0, false, b"api", 1, 7)),
        (valid, 256, b"api\0", 4, true, 0, (0, false, b"api", 1, 7)),
        (valid, 256, b"API", 3, true, 0, (0, false, b"api", 1, 7)),
        (valid, 256, b"api", 257, true, 0, (0, false, b"api", 1, 7)),
        (valid, 256, b"api", 257, false, 0, (0, true, b"api", 1, 7)),
        (
            br#"{"service":"\u00e9","level":"info","duration_ms":7}"#,
            256,
            &[195, 169],
            2,
            true,
            0,
            (0, true, &[195, 169], 1, 7),
        ),
        (
            br#"{"service":"e\u0301","level":"info","duration_ms":7}"#,
            256,
            &[195, 169],
            2,
            true,
            0,
            (0, false, &[101, 204, 129], 1, 7),
        ),
        (
            br#"{"service":"\u0000","level":"error","duration_ms":0}"#,
            256,
            b"\0",
            1,
            true,
            3,
            (0, true, b"\0", 3, 0),
        ),
        (
            br#"{"service":"api","level":"debug","duration_ms":0}"#,
            256,
            b"api",
            3,
            true,
            0,
            (0, true, b"api", 0, 0),
        ),
        (
            br#"{"service":"api","level":"warn","duration_ms":4294967295}"#,
            256,
            b"api",
            3,
            true,
            2,
            (0, true, b"api", 2, 4294967295),
        ),
        (b"{", 256, b"never", 5, true, 3, (2, false, b"", 0, 0)),
        (
            br#"{"service":"\uD800","level":"debug","duration_ms":0}"#,
            256,
            b"never",
            5,
            true,
            3,
            (3, false, b"", 0, 0),
        ),
        (
            br#"{"service":"api","level":"debug","duration_ms":-0}"#,
            256,
            b"never",
            5,
            true,
            3,
            (4, false, b"", 0, 0),
        ),
        (valid, 2, b"never", 5, true, 3, (5, false, b"", 0, 0)),
        (
            br#"{"service":"api","level":"debug","duration_ms":0,"x":0,"x":1}"#,
            256,
            b"never",
            5,
            true,
            3,
            (2, false, b"", 0, 0),
        ),
    ];
    for &(raw, maximum, filter, filter_length, enabled, minimum, expected) in cases {
        let mut input = vec![unsigned(IntegerWidth::W8, 255); 65536];
        for (index, byte) in raw.iter().enumerate() {
            input[index] = unsigned(IntegerWidth::W8, (*byte).into());
        }
        let output = observe_with_reference_limits(
            source.as_bytes(),
            &compiled,
            target,
            vec![
                RuntimeValue::Array(input.into()),
                unsigned(pointer, raw.len() as u128),
                unsigned(pointer, maximum as u128),
                byte_storage(b"", 165),
                byte_storage(filter, 90),
                unsigned(pointer, filter_length as u128),
                RuntimeValue::Bool(enabled),
                unsigned(IntegerWidth::W8, minimum.into()),
            ],
            json_reference_limits(),
        );
        let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
            panic!("selected record: {output:?}")
        };
        assert_eq!(
            fields.as_ref(),
            &[
                unsigned(IntegerWidth::W8, expected.0.into()),
                RuntimeValue::Bool(expected.1),
                unsigned(pointer, expected.2.len() as u128),
                byte_storage(expected.2, 165),
                unsigned(IntegerWidth::W8, expected.3.into()),
                unsigned(IntegerWidth::W64, expected.4.into())
            ],
            "selection {target:?}: {raw:?} filter={filter:?}/{filter_length} minimum={minimum}"
        );
    }
}

#[test]
fn owned_service_keys_survive_input_scratch_and_group_replacement() {
    let source = owned_lifetime_source();
    check_owned_lifetime(&source);
}

fn owned_lifetime_source() -> String {
    source_entry(
        r#"fn main(input:[u8;65536],storage:[u8;256])->bool !{panic} {
        let first = own_service(input,0_usize,3_usize,storage);
        var reused = input; reused[0_usize] = 120_u8; reused[1_usize] = 121_u8; reused[2_usize] = 122_u8;
        let second = own_service(reused,0_usize,3_usize,first.bytes);
        var groups = [first,second]; let saved = groups[0_usize]; groups[0_usize] = second;
        let replaced = groups[0_usize];
        saved.status == 0_u8 && saved.length == 3_usize && saved.bytes[0_usize] == 97_u8 && saved.bytes[1_usize] == 112_u8 && saved.bytes[2_usize] == 105_u8 &&
        replaced.status == 0_u8 && replaced.bytes[0_usize] == 120_u8 && replaced.bytes[1_usize] == 121_u8 && replaced.bytes[2_usize] == 122_u8 && storage[0_usize] == 165_u8 && input[0_usize] == 97_u8
    }"#,
    )
}

// Starting from the ASCII witnesses (4116 framing, 4106 processing, 4079 lifetime):
// key filter +29, service count +13, raw copy +21, grouped span guard +11.
// Seven word/length pairs save 7 * 12 expressions. byte_len replaces a comparison
// (2 - 3), and the match adds 7 but replaces two indexed reads (2 * (4 - 1)).
// Net -10 expressions/edges. Option adds one root, so nodes/provenance fall by 9.
fn assert_graph_capacity(
    candidate: &Compilation,
    target: TargetPointerWidth,
    required: [usize; 3],
    compile: impl Fn([usize; 3]) -> Result<Compilation, CheckedCompilationError>,
) {
    let nodes = candidate.semantic.nodes();
    let edges = nodes.iter().map(|node| node.children().len()).sum();
    assert_eq!(
        [nodes.len(), edges, candidate.semantic.provenance().len()],
        required,
        "nodes, edges, provenance on {target:?}"
    );
    compile(required).expect("exact graph capacity");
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
            "one below {name} on {target:?}"
        );
    }
}

fn check_owned_lifetime(source: &str) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget())
            .expect("owned-key witness must fit the ordinary kernel test profile");
        let compile = |[nodes, edges, provenance]: [usize; 3]| {
            compile_source_with_admission_and_compilation_limits(
                source.as_bytes(),
                target,
                &mut budget(),
                framing::composed_limits(nodes, edges, provenance),
            )
        };
        assert_graph_capacity(&compiled, target, [4070, 4014, 4070], compile);
        let mut input = vec![unsigned(IntegerWidth::W8, 255); 65536];
        for (index, byte) in b"api".iter().enumerate() {
            input[index] = unsigned(IntegerWidth::W8, (*byte).into());
        }
        let output = observe_with_reference_limits(
            source.as_bytes(),
            &compiled,
            target,
            vec![RuntimeValue::Array(input.into()), byte_storage(b"", 165)],
            json_reference_limits(),
        );
        assert_eq!(
            output.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
    }
}

#[test]
#[ignore = "explicit promoted-kernel capacity diagnosis; not production tuning"]
fn promoted_kernel_compilation_capacity_probe() {
    let source = owned_lifetime_source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let old = CompilationLimits {
            elaboration: ElaborationLimits::new(64, 4096, 128),
            ..compilation_limits()
        };
        assert!(matches!(
            compile_source_with_admission_and_compilation_limits(
                source.as_bytes(), target, &mut budget(), old),
            Err(CheckedCompilationError::Source(error)) if error == "LimitExceeded(\"nodes\")"
        ));
        let wider = CompilationLimits {
            elaboration: ElaborationLimits::new(64, 8192, 128),
            ..old
        };
        let compiled = compile_source_with_admission_and_compilation_limits(
            source.as_bytes(),
            target,
            &mut budget(),
            wider,
        )
        .unwrap();
        let nodes = compiled.graph.nodes().len();
        println!("promoted lifetime {target:?}: executable_nodes={nodes}");
        for (cap, succeeds) in [(nodes, true), (nodes - 1, false)] {
            let limits = CompilationLimits {
                elaboration: ElaborationLimits::new(64, cap, 128),
                ..old
            };
            let result = compile_source_with_admission_and_compilation_limits(
                source.as_bytes(),
                target,
                &mut budget(),
                limits,
            );
            if succeeds {
                assert!(result.is_ok());
            } else {
                assert!(matches!(result, Err(CheckedCompilationError::Source(error))
                if error == "LimitExceeded(\"nodes\")"));
            }
        }
    }
}

fn assert_owned_key(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    raw: &[u8],
    span: [usize; 2],
    expected: (u8, &[u8]),
) {
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
    for (offset, byte) in raw.iter().enumerate() {
        padded[span[0] + offset] = unsigned(IntegerWidth::W8, (*byte).into());
    }
    let output = observe_with_reference_limits(
        source.as_bytes(),
        compiled,
        target,
        vec![
            RuntimeValue::Array(padded.into()),
            unsigned(pointer, span[0] as u128),
            unsigned(pointer, span[1] as u128),
            RuntimeValue::Array(vec![unsigned(IntegerWidth::W8, 165); 256].into()),
        ],
        json_reference_limits(),
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("completed owned key: {output:?}")
    };
    let mut bytes = vec![unsigned(IntegerWidth::W8, 165); 256];
    for (index, byte) in expected.1.iter().enumerate() {
        bytes[index] = unsigned(IntegerWidth::W8, (*byte).into());
    }
    assert_eq!(
        fields.as_ref(),
        &[
            unsigned(IntegerWidth::W8, expected.0.into()),
            unsigned(pointer, expected.1.len() as u128),
            RuntimeValue::Array(bytes.into())
        ],
        "owned key {target:?}: {raw:?} {span:?}"
    );
}

#[test]
fn owned_service_keys_preserve_decoded_bytes_w32() {
    owned_service_keys_preserve_decoded_bytes(TargetPointerWidth::W32);
}

#[test]
fn owned_service_keys_preserve_decoded_bytes_w64() {
    owned_service_keys_preserve_decoded_bytes(TargetPointerWidth::W64);
}

fn owned_service_keys_preserve_decoded_bytes(target: TargetPointerWidth) {
    // Literal RFC3629 encodings; neither a host decoder nor the implementation
    // generates expected bytes. Payloads have passed JSON/Unicode validation.
    let cases: &[(&[u8], &[u8])] = &[
        (b"api", b"api"),
        (br"a\u0070i", b"api"),
        (br"\u0000", &[0]),
        (br"a\u0000b", &[97, 0, 98]),
        (br#"\/\b\f\n\r\t\"\\"#, &[47, 8, 12, 10, 13, 9, 34, 92]),
        (br"\u005cu0061", br"\u0061"),
        (br"\u007F", &[127]),
        (br"\u0080", &[194, 128]),
        (br"\u07FF", &[223, 191]),
        (br"\u0800", &[224, 160, 128]),
        (br"\uD7FF", &[237, 159, 191]),
        (br"\uE000", &[238, 128, 128]),
        (br"\uFFFF", &[239, 191, 191]),
        (br"\uD800\uDC00", &[240, 144, 128, 128]),
        (br"\uDBFF\uDFFF", &[244, 143, 191, 191]),
        (br"\uD83D\uDE00", &[240, 159, 152, 128]),
        ("é😀".as_bytes(), &[195, 169, 240, 159, 152, 128]),
        (br"\u00e9", &[195, 169]),
        (br"e\u0301", &[101, 204, 129]),
    ];
    let source = owned_key_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for &(raw, expected) in cases {
        for start in [0, 65536 - raw.len()] {
            assert_owned_key(
                &source,
                &compiled,
                target,
                raw,
                [start, start + raw.len()],
                (0, expected),
            );
        }
    }
}

#[test]
fn owned_service_keys_enforce_bounds_and_capacity_w32() {
    owned_service_keys_enforce_bounds_and_capacity(TargetPointerWidth::W32);
}

#[test]
fn owned_service_keys_enforce_bounds_and_capacity_w64() {
    owned_service_keys_enforce_bounds_and_capacity(TargetPointerWidth::W64);
}

fn owned_service_keys_enforce_bounds_and_capacity(target: TargetPointerWidth) {
    let source = owned_key_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for span in [[0, 0], [2, 1], [65536, 65537], [65537, 65537]] {
        assert_owned_key(&source, &compiled, target, b"", span, (1, b""));
    }
    for raw in [br"\uD800".as_slice(), br"\uDC00", br"a\uD800", br"\u123"] {
        assert_owned_key(&source, &compiled, target, raw, [0, raw.len()], (2, b""));
    }
    assert_owned_key(&source, &compiled, target, br"\u0041", [0, 5], (2, b""));
    // The complete scalar is in storage, but its continuation is outside the span.
    assert_owned_key(&source, &compiled, target, &[0xc3, 0xa9], [0, 1], (2, b""));
    for (raw, expected) in [
        (vec![b'a'; 256], vec![b'a'; 256]),
        (br"\u0080".repeat(128), [194, 128].repeat(128)),
        (br"\uD83D\uDE00".repeat(64), [240, 159, 152, 128].repeat(64)),
    ] {
        assert_owned_key(
            &source,
            &compiled,
            target,
            &raw,
            [0, raw.len()],
            (0, &expected),
        );
        let over = [raw.as_slice(), b"a"].concat();
        assert_owned_key(&source, &compiled, target, &over, [0, over.len()], (3, b""));
    }
    let exact = [vec![b'a'; 253], br"\u0800".to_vec()].concat();
    let expected = [vec![b'a'; 253], vec![224, 160, 128]].concat();
    assert_owned_key(
        &source,
        &compiled,
        target,
        &exact,
        [0, exact.len()],
        (0, &expected),
    );
    let crossing = [vec![b'a'; 254], br"\u0800".to_vec()].concat();
    assert_owned_key(
        &source,
        &compiled,
        target,
        &crossing,
        [0, crossing.len()],
        (3, b""),
    );
}

#[test]
fn scalar_octet_preserves_every_byte_and_widens_exactly() {
    let source = source_entry(
        "fn main(storage:[u8;256])->[u8;256] !{panic} { var bytes = storage; var index = 0_usize; var value = 0_u32; while index < 256_usize { let byte = scalar_octet(value); if widen_byte(byte) != value { panic(\"incorrect widening\"); }; bytes[index] = byte; index = index + 1_usize; value = value + 1_u32; }; bytes }",
    );
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let output = observe(
            source.as_bytes(),
            &compiled,
            target,
            vec![byte_storage(b"", 165)],
        );
        let expected = (0_u16..=255)
            .map(|byte| unsigned(IntegerWidth::W8, byte.into()))
            .collect::<Vec<_>>();
        assert_eq!(
            output.outcome(),
            Some(&Outcome::Return(RuntimeValue::Array(expected.into())))
        );
    }
}

#[test]
fn scalar_octet_rejects_the_first_out_of_range_byte() {
    let source = source_entry("fn main(value:u32)->u8 !{panic} { scalar_octet(value) }");
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let output = observe(
            source.as_bytes(),
            &compiled,
            target,
            vec![unsigned(IntegerWidth::W32, 256)],
        );
        assert!(
            matches!(output.outcome(), Some(Outcome::Panic(info)) if info.payload() == &anvl_runtime::PanicPayload::Overflow),
            "{target:?}: {:?}",
            output.outcome()
        );
    }
}

#[test]
fn owned_key_wrong_result_controls_w32() {
    owned_key_wrong_result_controls(TargetPointerWidth::W32);
}

#[test]
fn owned_key_wrong_result_controls_w64() {
    owned_key_wrong_result_controls(TargetPointerWidth::W64);
}

fn owned_key_wrong_result_controls(target: TargetPointerWidth) {
    let original = owned_key_source();
    let before = "scalar_octet(128_u32 + value % 64_u32)";
    assert_eq!(original.matches(before).count(), 1);
    let faulty = original.replacen(before, "scalar_octet(129_u32 + value % 64_u32)", 1);
    for (source, expected) in [
        (&original, &[194, 128][..]),
        (&faulty, &[194, 129][..]),
        (&original, &[194, 128][..]),
    ] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        assert_owned_key(source, &compiled, target, br"\u0080", [0, 6], (0, expected));
    }

    let original = key_comparison_source();
    let before = "if left.length < right.length { order = 0_u8; };";
    assert_eq!(original.matches(before).count(), 1);
    let faulty = original.replacen(
        before,
        "if left.length < right.length { order = 1_u8; };",
        1,
    );
    for (source, expected) in [(&original, 0), (&faulty, 1), (&original, 0)] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        assert_key_comparison(
            source,
            &compiled,
            target,
            (b"a", 1, 0),
            (b"aa", 2, 0),
            expected,
        );
    }

    let original = source_entry(
        "fn main(bytes:[u8;256])->bool !{panic} { service_selected(ServiceKey{status:0_u8,length:3_usize,bytes:bytes},1_u8,bytes,3_usize,true,1_u8) }",
    );
    assert_eq!(original.matches("level >= minimum").count(), 1);
    let faulty = original.replacen("level >= minimum", "level > minimum", 1);
    for (source, expected) in [(&original, true), (&faulty, false), (&original, true)] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let output = observe(
            source.as_bytes(),
            &compiled,
            target,
            vec![byte_storage(b"api", 165)],
        );
        assert_eq!(
            output.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(expected)))
        );
    }
}

#[test]
fn prepared_record_rejects_forced_owned_key_failure() {
    let original = selected_record_source();
    let before = "own_service(input, record.service_start, record.service_end, storage)";
    assert_eq!(original.matches(before).count(), 1);
    let faulty = original.replacen(
        before,
        "own_service(input, record.service_start, record.service_start, storage)",
        1,
    );
    let raw = br#"{"service":"api","level":"info","duration_ms":7}"#;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let pointer = if target == TargetPointerWidth::W32 {
            IntegerWidth::Pointer32
        } else {
            IntegerWidth::Pointer64
        };
        for (source, status, selected, prefix, level, duration) in [
            (&original, 0, true, &b"api"[..], 1, 7),
            (&faulty, 6, false, &b""[..], 0, 0),
            (&original, 0, true, &b"api"[..], 1, 7),
        ] {
            let compiled =
                compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
            let mut input = vec![unsigned(IntegerWidth::W8, 255); 65536];
            for (index, byte) in raw.iter().enumerate() {
                input[index] = unsigned(IntegerWidth::W8, (*byte).into());
            }
            let output = observe_with_reference_limits(
                source.as_bytes(),
                &compiled,
                target,
                vec![
                    RuntimeValue::Array(input.into()),
                    unsigned(pointer, raw.len() as u128),
                    unsigned(pointer, 256),
                    byte_storage(b"", 165),
                    byte_storage(b"api", 90),
                    unsigned(pointer, 3),
                    RuntimeValue::Bool(true),
                    unsigned(IntegerWidth::W8, 0),
                ],
                json_reference_limits(),
            );
            let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome()
            else {
                panic!("forced key failure: {output:?}")
            };
            assert_eq!(
                fields.as_ref(),
                &[
                    unsigned(IntegerWidth::W8, status),
                    RuntimeValue::Bool(selected),
                    unsigned(pointer, prefix.len() as u128),
                    byte_storage(prefix, 165),
                    unsigned(IntegerWidth::W8, level),
                    unsigned(IntegerWidth::W64, duration)
                ]
            );
        }
    }
}

// status, original payload start/end, decoded UTF-8 bytes, level, duration.
type RecordExpected = (u8, usize, usize, usize, u8, u64);

fn record_source() -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input:[u8;65536],start:usize,end:usize,maximum_service:usize)->LogRecord !{{panic}} {{ parse_record(input,start,end,maximum_service) }}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

#[test]
#[ignore = "explicit compiler-capacity diagnostic; not production qualification"]
fn record_compilation_capacity_probe() {
    let source = record_source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        println!(
            "record compiler {target:?}: nodes={}, child_edges={}, provenance={}, executable={}, functions={}, SSA instructions={}",
            compiled.semantic.nodes().len(),
            compiled
                .semantic
                .nodes()
                .iter()
                .map(|node| node.children().len())
                .sum::<usize>(),
            compiled.semantic.provenance().len(),
            compiled.graph.nodes().len(),
            compiled.program.functions().len(),
            compiled
                .program
                .functions()
                .iter()
                .flat_map(|function| function.function().blocks_ref())
                .map(|block| block.instructions().len())
                .sum::<usize>()
        );
        for (nodes, edges, provenance, expected) in [
            (4096, 4096, 2048, "LimitExceeded(ProvenanceRecords)"),
            (2048, 4096, 4096, "LimitExceeded(Nodes)"),
            (4096, 2048, 4096, "LimitExceeded(ChildEdges)"),
        ] {
            let limits = CompilationLimits {
                semantic: SemanticLimits::new(
                    64, nodes, edges, 65_536, provenance, 2048, 64, 2048, 262_144, 262_144, 128,
                    128, 512, 524_288,
                )
                .unwrap(),
                ..compilation_limits()
            };
            assert!(matches!(
                compile_source_with_admission_and_compilation_limits(source.as_bytes(), target, &mut budget(), limits),
                Err(CheckedCompilationError::Source(error)) if error == expected
            ));
        }
    }
}

#[test]
fn records_fault_controls_w32() {
    records_fault_controls(TargetPointerWidth::W32);
}

#[test]
fn records_fault_controls_w64() {
    records_fault_controls(TargetPointerWidth::W64);
}

fn records_fault_controls(target: TargetPointerWidth) {
    let original = record_source();
    let compiled =
        compile_source_with_admission(original.as_bytes(), target, &mut budget()).unwrap();
    let faults = [
        (
            "duration maximum",
            "value.next, 4294967295_u64",
            "value.next, 4294967296_u64",
            br#"{"service":"api","level":"info","duration_ms":4294967296}"# as &[u8],
            256,
            (4, 0, 0, 0, 0, 0),
            (0, 12, 15, 3, 1, 4294967296),
        ),
        (
            "escaped scalar count",
            "service_bytes = service_bytes + width;",
            "service_bytes = service_bytes + 1_usize;",
            br#"{"service":"\u00e9","level":"info","duration_ms":7}"#,
            1,
            (5, 0, 0, 0, 0, 0),
            (0, 12, 18, 1, 1, 7),
        ),
        (
            "empty service",
            "if service_start == service_end { fields_valid = false; };",
            "if service_start == service_end { fields_valid = true; };",
            br#"{"service":"","level":"info","duration_ms":7}"#,
            256,
            (4, 0, 0, 0, 0, 0),
            (0, 12, 12, 0, 1, 7),
        ),
        (
            "premature capacity",
            "    if status == 0_u8 { LogRecord {",
            "    if service_bytes > maximum_service { status = 5_u8; };\n    if status == 0_u8 { LogRecord {",
            br#"{"service":"ab","level":"info","duration_ms":-0}"#,
            1,
            (4, 0, 0, 0, 0, 0),
            (5, 0, 0, 0, 0, 0),
        ),
    ];
    for (label, from, to, raw, cap, correct, wrong) in faults {
        eprintln!("record fault {target:?}: {label}");
        assert_ne!(correct, wrong);
        assert_eq!(original.matches(from).count(), 1);
        assert_record(
            &original,
            &compiled,
            target,
            raw,
            [0, raw.len()],
            cap,
            correct,
        );
        let changed = original.replacen(from, to, 1);
        let faulty =
            compile_source_with_admission(changed.as_bytes(), target, &mut budget()).unwrap();
        let span = [0, raw.len()];
        let rejected = check_record(&changed, &faulty, target, raw, span, cap, correct)
            .expect_err("record mutant passed the unchanged oracle");
        assert_eq!(rejected, record_fields(target, span, wrong), "{label}");
        assert_record(
            &original,
            &compiled,
            target,
            raw,
            [0, raw.len()],
            cap,
            correct,
        );
    }
}

fn assert_record(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    raw: &[u8],
    span: [usize; 2],
    cap: usize,
    expected: RecordExpected,
) {
    assert_eq!(
        check_record(source, compiled, target, raw, span, cap, expected),
        Ok(()),
        "{target:?} {raw:?} span={span:?} cap={cap} expected={expected:?}"
    );
}

// Only a completed, engine-agreed return can yield a field mismatch.
fn compare_fields(
    actual: &[RuntimeValue],
    expected: &[RuntimeValue],
) -> Result<(), Vec<RuntimeValue>> {
    if actual == expected {
        Ok(())
    } else {
        Err(actual.to_vec())
    }
}

fn field_pointer_width(target: TargetPointerWidth) -> IntegerWidth {
    if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    }
}

fn check_record(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    raw: &[u8],
    span: [usize; 2],
    maximum_service: usize,
    expected: RecordExpected,
) -> Result<(), Vec<RuntimeValue>> {
    eprintln!("record {target:?} span={span:?} cap={maximum_service} {raw:?}");
    let pointer = field_pointer_width(target);
    let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
    for (offset, byte) in raw.iter().enumerate() {
        padded[span[0] + offset] = unsigned(IntegerWidth::W8, (*byte).into());
    }
    let output = observe_with_reference_limits(
        source.as_bytes(),
        compiled,
        target,
        vec![
            RuntimeValue::Array(padded.into()),
            unsigned(pointer, span[0] as u128),
            unsigned(pointer, span[1] as u128),
            unsigned(pointer, maximum_service as u128),
        ],
        json_reference_limits(),
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("completed record: {output:?}")
    };
    compare_fields(fields.as_ref(), &record_fields(target, span, expected))
}

fn record_fields(
    target: TargetPointerWidth,
    span: [usize; 2],
    expected: RecordExpected,
) -> [RuntimeValue; 6] {
    let pointer = field_pointer_width(target);
    let offset = if expected.0 == 0 { span[0] } else { 0 };
    [
        unsigned(IntegerWidth::W8, expected.0.into()),
        unsigned(pointer, (expected.1 + offset) as u128),
        unsigned(pointer, (expected.2 + offset) as u128),
        unsigned(pointer, expected.3 as u128),
        unsigned(IntegerWidth::W8, expected.4.into()),
        unsigned(IntegerWidth::W64, expected.5.into()),
    ]
}

fn record_cases(target: TargetPointerWidth, cases: &[(&[u8], usize, RecordExpected)]) {
    let source = record_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for &(raw, cap, expected) in cases {
        for start in [0, 65536 - raw.len()] {
            assert_record(
                &source,
                &compiled,
                target,
                raw,
                [start, start + raw.len()],
                cap,
                expected,
            );
        }
    }
}

#[test]
fn records_extract_decoded_root_fields_w32() {
    records_extract_decoded_root_fields(TargetPointerWidth::W32);
}
#[test]
fn records_extract_decoded_root_fields_w64() {
    records_extract_decoded_root_fields(TargetPointerWidth::W64);
}
fn records_extract_decoded_root_fields(target: TargetPointerWidth) {
    record_cases(target, &[
        (br#"{"service":"api","level":"debug","duration_ms":0}"#, 256, (0,12,15,3,0,0)),
        (br#"{"duration\u005fms":0,"level":"\u0069nfo","servic\u0065":"a\u0070i"}"#, 256, (0,58,66,3,1,0)),
        (br#"{"service":"api","level":"warn","duration_ms":4294967295}"#, 256, (0,12,15,3,2,4294967295)),
        (br#"{"service":"api","level":"error","duration_ms":7,"u":{"service":"other","level":"debug","duration_ms":9}}"#, 256, (0,12,15,3,3,7)),
        (br#"{"service":"\u0000","level":"info","duration_ms":1}"#, 1, (0,12,18,1,1,1)),
        (br#"{"service":"\u005cu0061","level":"info","duration_ms":1}"#, 6, (0,12,23,6,1,1)),
        (br#"{"service":"\/\b\f\n\r\t\"\\","level":"info","duration_ms":1}"#, 8, (0,12,28,8,1,1)),
        (b" \t{ \"level\" : \"info\" , \"service\" : \"api\" , \"duration_ms\" : 7 }\t ", 256, (0,36,39,3,1,7)),
    ]);
    // Input construction fixes the service span; unknown key length is NOT a cap.
    let long_key = format!(
        "{{\"service\":\"api\",\"level\":\"info\",\"duration_ms\":7,\"{}\":null}}",
        "k".repeat(257)
    );
    record_cases(target, &[(long_key.as_bytes(), 256, (0, 12, 15, 3, 1, 7))]);
    for (level, ordinal) in [
        (r"de\u0062ug", 0),
        (r"in\u0066o", 1),
        (r"wa\u0072n", 2),
        (r"er\u0072or", 3),
    ] {
        let raw = format!("{{\"service\":\"api\",\"level\":\"{level}\",\"duration_ms\":2}}");
        record_cases(target, &[(raw.as_bytes(), 256, (0, 12, 15, 3, ordinal, 2))]);
    }
}

#[test]
fn records_reject_missing_fields_names_and_types_w32() {
    records_reject_missing_fields_names_and_types(TargetPointerWidth::W32);
}
#[test]
fn records_reject_missing_fields_names_and_types_w64() {
    records_reject_missing_fields_names_and_types(TargetPointerWidth::W64);
}
fn records_reject_missing_fields_names_and_types(target: TargetPointerWidth) {
    let cases: &[&[u8]] = &[
        // U+0166 has the low byte of 'f', but isn't the 'f' in "info".
        br#"{"service":"api","level":"in\u0166o","duration_ms":1}"#,
        b"{}",
        b"[]",
        b"null",
        b"true",
        b"7",
        br#""text""#,
        br#"{"level":"info","duration_ms":7}"#,
        br#"{"service":"api","duration_ms":7}"#,
        br#"{"service":"api","level":"info"}"#,
        br#"{"u":{"service":"api","level":"info","duration_ms":7}}"#,
        br#"{"service":"","level":"info","duration_ms":7}"#,
        br#"{"service":7,"level":"info","duration_ms":7}"#,
        br#"{"service":true,"level":"info","duration_ms":7}"#,
        br#"{"service":null,"level":"info","duration_ms":7}"#,
        br#"{"service":[],"level":"info","duration_ms":7}"#,
        br#"{"service":{},"level":"info","duration_ms":7}"#,
        br#"{"Service":"api","level":"info","duration_ms":7}"#,
        br#"{"servic":"api","level":"info","duration_ms":7}"#,
        br#"{"servicex":"api","level":"info","duration_ms":7}"#,
        br#"{"service\u0000":"api","level":"info","duration_ms":7}"#,
    ];
    record_cases(
        target,
        &cases
            .iter()
            .map(|raw| (*raw, 256, (4, 0, 0, 0, 0, 0)))
            .collect::<Vec<_>>(),
    );
}

#[test]
fn records_reject_enum_and_duration_coercions_w32() {
    records_reject_enum_and_duration_coercions(TargetPointerWidth::W32);
}
#[test]
fn records_reject_enum_and_duration_coercions_w64() {
    records_reject_enum_and_duration_coercions(TargetPointerWidth::W64);
}
fn records_reject_enum_and_duration_coercions(target: TargetPointerWidth) {
    let source = record_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (field, token, status) in [
        ("level", r#""INFO""#, 4),
        ("level", r#""infox""#, 4),
        ("level", r#""info\u0000""#, 4),
        ("level", r#""inf""#, 4),
        ("level", r#""""#, 4),
        ("level", "null", 4),
        ("level", "true", 4),
        ("level", "1", 4),
        ("duration_ms", "4294967296", 4),
        ("duration_ms", "18446744073709551616", 4),
        ("duration_ms", "-0", 4),
        ("duration_ms", "-1", 4),
        ("duration_ms", "1.0", 4),
        ("duration_ms", "1e0", 4),
        ("duration_ms", "true", 4),
        ("duration_ms", "null", 4),
        ("duration_ms", r#""7""#, 4),
        ("duration_ms", "00", 2),
        ("duration_ms", "+1", 2),
    ] {
        let raw = if field == "level" {
            format!("{{\"service\":\"api\",\"level\":{token},\"duration_ms\":7}}")
        } else {
            format!("{{\"service\":\"api\",\"level\":\"info\",\"duration_ms\":{token}}}")
        };
        assert_record(
            &source,
            &compiled,
            target,
            raw.as_bytes(),
            [0, raw.len()],
            256,
            (status, 0, 0, 0, 0, 0),
        );
    }
}

#[test]
fn records_count_decoded_utf8_before_service_capacity_w32() {
    records_count_decoded_utf8_before_service_capacity(TargetPointerWidth::W32);
}
#[test]
fn records_count_decoded_utf8_before_service_capacity_w64() {
    records_count_decoded_utf8_before_service_capacity(TargetPointerWidth::W64);
}
fn records_count_decoded_utf8_before_service_capacity(target: TargetPointerWidth) {
    let source = record_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    for (payload, bytes) in [
        ("é", 2),
        (r"\u00e9", 2),
        (r"\u07ff", 2),
        (r"\u0800", 3),
        (r"e\u0301", 3),
        ("😀", 4),
        (r"\ud83d\ude00", 4),
        ("\u{10ffff}", 4),
    ] {
        let raw = format!("{{\"service\":\"{payload}\",\"level\":\"info\",\"duration_ms\":7}}");
        for (cap, expected) in [
            (bytes, (0, 12, 12 + payload.len(), bytes, 1, 7)),
            (bytes - 1, (5, 0, 0, 0, 0, 0)),
        ] {
            assert_record(
                &source,
                &compiled,
                target,
                raw.as_bytes(),
                [0, raw.len()],
                cap,
                expected,
            );
        }
    }
    for payload in ["a".repeat(256), "é".repeat(128), "😀".repeat(64)] {
        for extra in ["", "x"] {
            let raw = format!(
                "{{\"service\":\"{payload}{extra}\",\"level\":\"info\",\"duration_ms\":0}}"
            );
            let expected = if extra.is_empty() {
                (0, 12, 268, 256, 1, 0)
            } else {
                (5, 0, 0, 0, 0, 0)
            };
            assert_record(
                &source,
                &compiled,
                target,
                raw.as_bytes(),
                [0, raw.len()],
                256,
                expected,
            );
        }
    }
}

#[test]
fn records_preserve_json_unicode_record_capacity_precedence_w32() {
    records_preserve_json_unicode_record_capacity_precedence(TargetPointerWidth::W32);
}
#[test]
fn records_preserve_json_unicode_record_capacity_precedence_w64() {
    records_preserve_json_unicode_record_capacity_precedence(TargetPointerWidth::W64);
}
fn records_preserve_json_unicode_record_capacity_precedence(target: TargetPointerWidth) {
    record_cases(
        target,
        &[
            (
                br#"{"service":"api","servic\u0065":"api","level":"info","duration_ms":7}"#,
                256,
                (2, 0, 0, 0, 0, 0),
            ),
            (br#"{"service":null,"u":"\ud800"}"#, 256, (3, 0, 0, 0, 0, 0)),
            (
                br#"{"service":null,"u":"\ud800","x":0,"x":1}"#,
                256,
                (2, 0, 0, 0, 0, 0),
            ),
            (
                br#"{"service":null,"u":"\ud800","x":]}"#,
                256,
                (2, 0, 0, 0, 0, 0),
            ),
            (br#"["\ud800"]"#, 256, (3, 0, 0, 0, 0, 0)),
            (
                br#"{"service":"ab","level":"info","duration_ms":-0}"#,
                1,
                (4, 0, 0, 0, 0, 0),
            ),
            (
                br#"{"duration_ms":-0,"level":"info","service":"ab"}"#,
                1,
                (4, 0, 0, 0, 0, 0),
            ),
            (
                br#"{"service":"ab","duration_ms":0}"#,
                1,
                (4, 0, 0, 0, 0, 0),
            ),
            (
                br#"{"service":"ab","level":"info","duration_ms":0,"u":"\ud800"}"#,
                1,
                (3, 0, 0, 0, 0, 0),
            ),
            (
                br#"{"service":"ab","level":"info","duration_ms":0,"u":{"x":0,"x":1}}"#,
                1,
                (2, 0, 0, 0, 0, 0),
            ),
            (
                br#"{"service":"ab","level":"info","duration_ms":0}"#,
                1,
                (5, 0, 0, 0, 0, 0),
            ),
        ],
    );
}

#[test]
fn records_validate_options_and_do_not_read_outside_span() {
    let raw = br#"{"service":"api","level":"info","duration_ms":7}"#;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let source = record_source();
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        for cap in [0, 257] {
            assert_record(
                &source,
                &compiled,
                target,
                raw,
                [0, raw.len()],
                cap,
                (1, 0, 0, 0, 0, 0),
            );
        }
        // Invalid options precede JSON syntax failure, not just valid input.
        assert_record(
            &source,
            &compiled,
            target,
            b"{",
            [0, 1],
            0,
            (1, 0, 0, 0, 0, 0),
        );
        for span in [[2, 1], [0, 65537], [65537, 65537]] {
            assert_record(
                &source,
                &compiled,
                target,
                &[],
                span,
                256,
                (1, 0, 0, 0, 0, 0),
            );
        }
        assert_record(
            &source,
            &compiled,
            target,
            raw,
            [0, raw.len() - 1],
            256,
            (2, 0, 0, 0, 0, 0),
        );
    }
}

fn json_source() -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input: [u8; 65536], start: usize, end: usize) -> JsonScan !{{panic}} {{ parse_json(input, start, end) }}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

fn json_reference_limits() -> MachineLimits {
    // Diagnostic headroom for longer keys and the unfiltered reference control.
    diagnostic_limits().with_value_elements(128_000_000)
}

fn assert_json(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    bytes: &[u8],
    span: [usize; 2],
    expected: (u8, u8),
) {
    assert_eq!(
        check_json(source, compiled, target, bytes, span, expected),
        Ok(()),
        "{target:?} {bytes:?} at {span:?} expected={expected:?}"
    );
}

fn check_json(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    bytes: &[u8],
    span: [usize; 2],
    expected: (u8, u8),
) -> Result<(), Vec<RuntimeValue>> {
    eprintln!("JSON {target:?} {bytes:?} at {span:?}");
    let pointer = field_pointer_width(target);
    let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
    for (offset, byte) in bytes.iter().enumerate() {
        padded[span[0] + offset] = unsigned(IntegerWidth::W8, (*byte).into());
    }
    let output = observe_with_reference_limits(
        source.as_bytes(),
        compiled,
        target,
        vec![
            RuntimeValue::Array(padded.into()),
            unsigned(pointer, span[0] as u128),
            unsigned(pointer, span[1] as u128),
        ],
        json_reference_limits(),
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("completed JSON result: {output:?}")
    };
    compare_fields(fields.as_ref(), &json_fields(target, span, expected))
}

fn json_fields(
    target: TargetPointerWidth,
    span: [usize; 2],
    expected: (u8, u8),
) -> [RuntimeValue; 4] {
    [
        unsigned(IntegerWidth::W8, expected.0.into()),
        unsigned(
            field_pointer_width(target),
            if expected.0 == 0 { span[1] } else { span[0] } as u128,
        ),
        RuntimeValue::Bool(expected.0 == 0),
        unsigned(IntegerWidth::W8, expected.1.into()),
    ]
}

fn json_cases(cases: &[(&[u8], u8, u8)]) {
    let source = json_source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        for &(bytes, status, kind) in cases {
            for start in [0, 65536 - bytes.len()] {
                assert_json(
                    &source,
                    &compiled,
                    target,
                    bytes,
                    [start, start + bytes.len()],
                    (status, kind),
                );
            }
        }
    }
}

#[test]
fn json_values_validate_nested_grammar_and_complete_input() {
    // Independent literals from LOG-001/RFC8259, not Python-decoded answers.
    json_cases(&[
        (b"{}", 0, 0),
        (b"[]", 0, 1),
        (b"true", 0, 4),
        (b"false", 0, 4),
        (b"null", 0, 5),
        (b"0", 0, 3),
        (b"-2.5e9999", 0, 3),
        (br#""hello""#, 0, 2),
        (br#"{"a":[true,false,null,{"x":-2.5e9999}],"b":"ok"}"#, 0, 0),
        (b" \t{ \"a\" : [ ] } \t", 0, 0),
        (b"", 2, 0),
        (b" \t", 2, 0),
        (b"True", 2, 0),
        (b"tru", 2, 0),
        (b"truex", 2, 0),
        (b"nul", 2, 0),
        (b"falsee", 2, 0),
        (b"[]{}", 2, 0),
        (b"true false", 2, 0),
        (b"[truefalse]", 2, 0),
        (b"\x0b{}", 2, 0),
        (b"{}\x0c", 2, 0),
        (br#"{"a" 0}"#, 2, 0),
        (br#"{"x":0 "y":1}"#, 2, 0),
        (br#"{"a":}"#, 2, 0),
        (b"{,}", 2, 0),
        (br#"{"a":1,}"#, 2, 0),
        (b"[1,]", 2, 0),
        (b"[,1]", 2, 0),
        (b"[1 2]", 2, 0),
        (b"[}", 2, 0),
        (b"]", 2, 0),
        (br#""unterminated"#, 2, 0),
        (br#"{"a":00}"#, 2, 0),
        (br#"{"a":[1}]}"#, 2, 0),
    ]);
}

#[test]
#[ignore = "bounded key-span experiment; candidate not retained, ordinary duplicate tests remain active"]
fn json_key_cache_boundaries_preserve_identity_scope_and_precedence() {
    // Eight is the experimental cache capacity, not a permitted-key limit.
    // Nine/ten members include duplicates before and after fallback begins.
    json_cases(&[
        (
            br#"{"a":0,"b":0,"c":0,"d":0,"e":0,"f":0,"g":0,"h":0}"#,
            0,
            0,
        ),
        (
            br#"{"a":0,"b":0,"c":0,"d":0,"e":0,"f":0,"g":0,"\u0061":0}"#,
            2,
            0,
        ),
        (
            br#"{"a":0,"b":0,"c":0,"d":0,"e":0,"f":0,"g":0,"h":0,"i":0}"#,
            0,
            0,
        ),
        (
            br#"{"a":0,"b":0,"c":0,"d":0,"e":0,"f":0,"g":0,"h":0,"\u0061":0}"#,
            2,
            0,
        ),
        (
            br#"{"a":0,"b":0,"c":0,"d":0,"e":0,"f":0,"g":0,"h":0,"i":0,"i":1}"#,
            2,
            0,
        ),
        (
            br#"{"a":0,"b":0,"c":0,"d":0,"e":0,"f":0,"g":0,"h":0,"child":{"a":0}}"#,
            0,
            0,
        ),
        (
            br#"{"a":"\ud800","b":0,"c":0,"d":0,"e":0,"f":0,"g":0,"h":0,"\u0061":0}"#,
            2,
            0,
        ),
        (
            br#"{"a":"\ud800","b":0,"c":0,"d":0,"e":0,"f":0,"g":0,"h":0,"i":0}"#,
            3,
            0,
        ),
    ]);
}

#[test]
fn json_duplicates_are_decoded_and_scoped_to_each_object() {
    json_cases(&[
        // A shared initial or a bit collision cannot establish equality.
        (br#"{"a":0,"ab":1,"A":2,"?":3,"_":4}"#, 0, 0),
        (br#"{"a":0,"ab":1,"A":2,"a":3}"#, 2, 0),
        (br#"{"\u0061":0,"b":1,"a":2}"#, 2, 0),
        (br#"{"\u0061":0,"b":1,"ab":2}"#, 0, 0),
        (br#"{"ab":0,"a\u0062":1}"#, 2, 0),
        (br#"{"a":0,"a":1}"#, 2, 0),
        (br#"{"a":{"a":1},"b":{"a":2}}"#, 0, 0),
        (br#"{"a":1,"b":{"a":2}}"#, 0, 0),
        (br#"{"a":{"x":1,"x":2}}"#, 2, 0),
        (br#"[{"a":0},{"a":1}]"#, 0, 1),
        (br#"[{"a":0,"a":1}]"#, 2, 0),
        (br#"{"a":0,"\u0061":1}"#, 2, 0),
        (br#"{"":0,"":1}"#, 2, 0),
        (br#"{"x":{"a":1},"a":2}"#, 0, 0),
        (br#"{"a":[{"x":"},]["},[0]],"b":1,"a":2}"#, 2, 0),
        (br#"{"a":[0,1],"b":2}"#, 0, 0),
        (br#"{"a":"},[\"x","b":2}"#, 0, 0),
        (br#"{"a":0,"\\u0061":1}"#, 0, 0),
        (br#"{"\u0000a":0,"\u0000b":1}"#, 0, 0),
        (br#"{"\u0000":0,"\u0000":1}"#, 2, 0),
        ("{\"é\":0,\"\\u00e9\":1}".as_bytes(), 2, 0),
        ("{\"é\":0,\"e\\u0301\":1}".as_bytes(), 0, 0),
        (
            br#"{"x":0,"child":{"x":1},"siblings":[{"x":2},{"x":3}]}"#,
            0,
            0,
        ),
        (br#"{"x":0,"child":{"x":1},"x":2}"#, 2, 0),
        (br#"{"a":["},]",{"q":"\"","b":"\\"}],"b":2}"#, 0, 0),
        (br#"{"a":["},]",{"q":"\"","b":"\\"}],"a":2}"#, 2, 0),
    ]);
}

#[test]
fn json_syntax_and_duplicates_precede_deferred_unicode_errors() {
    json_cases(&[
        (br#""\ud800""#, 3, 0),
        (br#"["\ud800"]"#, 3, 0),
        (br#"{"\ud800":0}"#, 3, 0),
        (br#"{"\ud800":0,"\uD800":1}"#, 2, 0),
        (br#"{"x":"\ud800","y":00}"#, 2, 0),
        (br#"{"x":"\ud800","y":0,}"#, 2, 0),
        (br#"{"x":"\ud800","y":{"a":0,"a":1}}"#, 2, 0),
        (br#"["\ud800",]"#, 2, 0),
        (br#""\ud800" true"#, 2, 0),
        (br#"{"unknown":[{"x":"\ud800"}]}"#, 3, 0),
        (br#"{"x":["\ud800"],"later":"ok"}"#, 3, 0),
        (br#"{"x":"\ud800","later":[1,]}"#, 2, 0),
        (br#"{"x":"\ud800\udc00"}"#, 0, 0),
    ]);
}

#[test]
fn json_spans_do_not_read_completing_bytes_outside_end() {
    let source = json_source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        for span in [[2, 1], [65536, 65537], [65537, 65537]] {
            assert_json(&source, &compiled, target, b"", span, (1, 0));
        }
        for (bytes, end) in [
            (&b"true"[..], 3),
            (&b"[]"[..], 1),
            (&br#"{"a":0}"#[..], 6),
            (&br#""ok""#[..], 3),
        ] {
            assert_json(&source, &compiled, target, bytes, [0, end], (2, 0));
        }
    }
}

#[test]
fn json_faults_expose_duplicate_scope_skip_and_error_precedence() {
    let original = json_source();
    for (before, after, bytes, correct, wrong) in [
        (
            "if lead == 92_u8 { 4294967295_u32 }",
            "if lead == 92_u8 { 0_u32 }",
            &br#"{"\u0061":1,"a":0}"#[..],
            (2, 0),
            (0, 0),
        ),
        (
            "if comparison.valid == false || comparison.equal { duplicate = true; }",
            "if comparison.valid == false { duplicate = true; }",
            &br#"{"a":0,"\u0061":1}"#[..],
            (2, 0),
            (0, 0),
        ),
        (
            "unicode_valid = unicode_valid && value.unicode_valid;",
            "unicode_valid = value.unicode_valid;",
            &br#"{"x":["\ud800"],"later":"ok"}"#[..],
            (3, 0),
            (0, 0),
        ),
        (
            "if skip_json_space(input, value.next, end) != end { status = 2_u8; }\n            else {\n                if value.unicode_valid == false { status = 3_u8; }",
            "if value.unicode_valid == false { status = 3_u8; }\n            else {\n                if skip_json_space(input, value.next, end) != end { status = 2_u8; }",
            &br#""\ud800" true"#[..],
            (2, 0),
            (3, 0),
        ),
        // Shared initials force the prefix scan past embedded commas.
        (
            "if prefix_quoted {",
            "if false {",
            &br#"{"a":",","ab":2}"#[..],
            (0, 0),
            (2, 0),
        ),
        (
            "if byte == 44_u8 && prefix_depth == 0_usize { separated = true; };",
            "if byte == 44_u8 { separated = true; };",
            &br#"{"a":[0,1],"ab":2}"#[..],
            (0, 0),
            (2, 0),
        ),
    ] {
        assert_eq!(original.matches(before).count(), 1);
        let mutated = original.replacen(before, after, 1);
        assert_ne!(correct, wrong);
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let span = [0, bytes.len()];
            let compile = |source: &str| {
                compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap()
            };
            assert_json(&original, &compile(&original), target, bytes, span, correct);
            let rejected = check_json(&mutated, &compile(&mutated), target, bytes, span, correct)
                .expect_err("JSON mutant passed the unchanged oracle");
            assert_eq!(rejected, json_fields(target, span, wrong), "{before}");
            assert_json(&original, &compile(&original), target, bytes, span, correct);
        }
    }
}

#[test]
fn json_container_depth_composes_with_preflight() {
    let arrays = format!("{}0{}", "[".repeat(32), "]".repeat(32));
    let mixed = format!("{}0{}", "{\"k\":[".repeat(16), "]}".repeat(16));
    let over = format!("{}0{}", "[".repeat(33), "]".repeat(33));
    let original = std::str::from_utf8(SOURCE).unwrap();
    let source = format!(
        "{}\nfn main(input: [u8; 65536], start: usize, end: usize) -> u8 !{{panic}} {{ let checked = preflight(input,start,end,65536_usize,32_usize); if checked != 0_u8 {{ checked }} else {{ let parsed = parse_json(input,start,end); if parsed.status == 0_u8 {{ 0_u8 }} else {{ 10_u8 + parsed.status }} }} }}",
        original.replace("fn main(", "fn decimal_entry(")
    );
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let pointer = if target == TargetPointerWidth::W32 {
            IntegerWidth::Pointer32
        } else {
            IntegerWidth::Pointer64
        };
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        for (bytes, expected) in [
            (arrays.as_bytes(), 0),
            (mixed.as_bytes(), 0),
            (over.as_bytes(), 5),
        ] {
            let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
            for (index, byte) in bytes.iter().enumerate() {
                padded[index] = unsigned(IntegerWidth::W8, (*byte).into());
            }
            let output = observe_with_reference_limits(
                source.as_bytes(),
                &compiled,
                target,
                vec![
                    RuntimeValue::Array(padded.into()),
                    unsigned(pointer, 0),
                    unsigned(pointer, bytes.len() as u128),
                ],
                json_reference_limits(),
            );
            assert_eq!(
                output.outcome(),
                Some(&Outcome::Return(unsigned(IntegerWidth::W8, expected)))
            );
        }
    }
}

#[test]
fn json_retains_prior_reference_stop_and_accepts_long_keys() {
    let source = json_source();
    let bytes = br#"{"x":0,"child":{"x":1},"siblings":[{"x":2},{"x":3}]}"#;
    assert_eq!(bytes.len(), 52);
    // Run the same nested objects with only the early key filter removed.
    let filter = "(initials & bits) != 0_u32 && ";
    assert_eq!(source.matches(filter).count(), 1);
    let unfiltered = source.replacen(filter, "", 1);
    let key = "a".repeat(257);
    let distinct = format!("{{\"{key}\":0,\"{}b\":1}}", "a".repeat(256));
    let duplicate = format!("{{\"{key}\":0,\"{key}\":1}}");
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let pointer = if target == TargetPointerWidth::W32 {
            IntegerWidth::Pointer32
        } else {
            IntegerWidth::Pointer64
        };
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
        for (index, byte) in bytes.iter().enumerate() {
            padded[index] = unsigned(IntegerWidth::W8, (*byte).into());
        }
        let arguments = vec![
            RuntimeValue::Array(padded.into()),
            unsigned(pointer, 0),
            unsigned(pointer, 52),
        ];
        let parsed = observe(source.as_bytes(), &compiled, target, arguments.clone());
        let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = parsed.outcome() else {
            panic!("expected a complete object at 16M on {target:?}")
        };
        assert_eq!(
            fields.as_ref(),
            &[
                unsigned(IntegerWidth::W8, 0),
                unsigned(pointer, 52),
                RuntimeValue::Bool(true),
                unsigned(IntegerWidth::W8, 0),
            ]
        );
        let output = execute_source_reference_with_compilation_limits(
            unfiltered.as_bytes(),
            target,
            arguments,
            diagnostic_limits(),
            &mut budget(),
            &mut budget(),
            compilation_limits(),
        )
        .unwrap()
        .into_output();
        let StructurallyValidatedOutput::Stopped(stopped) = output else {
            panic!("expected the unfiltered 16M reference stop on {target:?}")
        };
        assert_eq!(stopped.limit(), Some(EvaluationLimit::ValueElements));
        assert!(stopped.outcome().is_none() && stopped.invalid().is_none());
        assert_json(&source, &compiled, target, bytes, [0, 52], (0, 0));
        for (bytes, status) in [(distinct.as_bytes(), 0), (duplicate.as_bytes(), 2)] {
            assert_json(
                &source,
                &compiled,
                target,
                bytes,
                [0, bytes.len()],
                (status, 0),
            );
        }
    }
}

fn number_scan_source() -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input: [u8; 65536], start: usize, end: usize) -> NumberScan !{{panic}} {{ scan_number(input, start, end) }}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

fn assert_number_scan(
    source: &str,
    compiled: &Compilation,
    target: TargetPointerWidth,
    bytes: &[u8],
    span: [usize; 2],
    expected: (u8, usize),
) {
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
    for (offset, byte) in bytes.iter().enumerate() {
        padded[span[0] + offset] = unsigned(IntegerWidth::W8, (*byte).into());
    }
    let output = observe(
        source.as_bytes(),
        compiled,
        target,
        vec![
            RuntimeValue::Array(padded.into()),
            unsigned(pointer, span[0] as u128),
            unsigned(pointer, span[1] as u128),
        ],
    );
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("completed number result: {output:?}")
    };
    assert_eq!(
        fields.as_ref(),
        &[
            unsigned(IntegerWidth::W8, expected.0.into()),
            unsigned(pointer, (span[0] + expected.1) as u128),
        ],
        "{target:?} {bytes:?} at {span:?}"
    );
}

#[test]
fn json_numbers_validate_grammar_w32() {
    json_numbers_validate_grammar_without_converting_magnitude(TargetPointerWidth::W32);
}

#[test]
fn json_numbers_validate_grammar_w64() {
    json_numbers_validate_grammar_without_converting_magnitude(TargetPointerWidth::W64);
}

fn json_numbers_validate_grammar_without_converting_magnitude(target: TargetPointerWidth) {
    // RFC 8259 section 6 plus explicit token boundaries. Literal expected
    // cursors; no host numeric parser or implementation-generated oracle.
    let cases: &[(&[u8], u8, usize)] = &[
        (b"0", 0, 1),
        (b"-0", 0, 2),
        (b"9", 0, 1),
        (b"10", 0, 2),
        (b"-123", 0, 4),
        (b"0.0", 0, 3),
        (b"-0.125", 0, 6),
        (b"1e0", 0, 3),
        (b"0e0", 0, 3),
        (b"1E+9", 0, 4),
        (b"-2.5e-12", 0, 8),
        (b"-2.50E+03]", 0, 9),
        (b"1e9999", 0, 6),
        (b"18446744073709551616", 0, 20),
        (b"1 2", 0, 1), // Enclosing grammar must reject the second value.
        (b"", 2, 0),
        (b"-", 2, 0),
        (b"+1", 2, 0),
        (b".1", 2, 0),
        (b"1.", 2, 0),
        (b"1.,", 2, 0),
        (b"1e", 2, 0),
        (b"1e+", 2, 0),
        (b"1e+}", 2, 0),
        (b"1E-", 2, 0),
        (b"00", 2, 0),
        (b"-01", 2, 0),
        (b"0x10", 2, 0),
        (b"1_0", 2, 0),
        (b"NaN", 2, 0),
        (b"Infinity", 2, 0),
        (b"-Infinity", 2, 0),
        (b" 1", 2, 0),
        (b"1a", 2, 0),
        (b"1:", 2, 0),
        (b"1[", 2, 0),
        (b"1\"", 2, 0),
        (b"1\0", 2, 0),
        (b"1\x0b", 2, 0),
        (b"1\x0c", 2, 0),
        (b"1.2.3", 2, 0),
        (b"1e2e3", 2, 0),
        (b"1e+-2", 2, 0),
        ("١".as_bytes(), 2, 0),
        ("1é".as_bytes(), 2, 0),
    ];
    let source = number_scan_source();
    {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        for &(bytes, status, next) in cases {
            for start in [0, 1, 65536 - bytes.len()] {
                assert_number_scan(
                    &source,
                    &compiled,
                    target,
                    bytes,
                    [start, start + bytes.len()],
                    (status, next),
                );
            }
        }
        for delimiter in *b" \t\r\n,]}" {
            assert_number_scan(
                &source,
                &compiled,
                target,
                &[b'1', delimiter],
                [0, 2],
                (0, 1),
            );
        }
        for span in [[2, 1], [65536, 65537], [65537, 65537]] {
            assert_number_scan(&source, &compiled, target, b"", span, (1, 0));
        }
        // A real digit or exponent outside end cannot repair the token.
        for (bytes, end, expected) in [
            (&b"12"[..], 1, (0, 1)),
            (&b"1e2"[..], 1, (0, 1)),
            (&b"1e2"[..], 2, (2, 0)),
            (&b"1e+2"[..], 3, (2, 0)),
            (&b"1.2"[..], 2, (2, 0)),
            (&b"-1"[..], 1, (2, 0)),
        ] {
            assert_number_scan(&source, &compiled, target, bytes, [0, end], expected);
        }
    }
}

#[test]
fn number_grammar_faults_produce_specific_wrong_tokens() {
    let original = number_scan_source();
    for (before, after, bytes, faulty_next) in [
        (
            "if cursor == fraction_start { status = 2_u8; };",
            "if cursor == fraction_start { status = 0_u8; };",
            &b"1.,"[..],
            2,
        ),
        (
            "if cursor == exponent_start { status = 2_u8; };",
            "if cursor == exponent_start { status = 0_u8; };",
            &b"1e+}"[..],
            3,
        ),
        (
            "let delimiter = input[cursor];",
            "let delimiter = 44_u8;",
            &b"1a"[..],
            1,
        ),
    ] {
        assert_eq!(original.matches(before).count(), 1);
        let faulty = original.replacen(before, after, 1);
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            for (source, expected) in [
                (&original, (2, 0)),
                (&faulty, (0, faulty_next)),
                (&original, (2, 0)),
            ] {
                let compiled =
                    compile_source_with_admission(source.as_bytes(), target, &mut budget())
                        .unwrap();
                assert_number_scan(source, &compiled, target, bytes, [0, bytes.len()], expected);
            }
        }
    }
}

fn compilation_limits() -> CompilationLimits {
    // Frozen diagnostic profile: same entire source, no product default change.
    // Grouping exposed PropertyBytes65536; a retained probe accepts131072.
    // Executable nodes are a separate limit from semantic provenance.
    // The lifetime probe checks exact and one-below; 8192 is test-only.
    let semantic = SemanticLimits::new(
        64, 4096, 4096, 131_072, 4096, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512, 524_288,
    )
    .unwrap();
    CompilationLimits {
        // Diagnostic-only response allowance: cursor stub requires131146 bytes,
        // beyond131072; exact/one-below probe retained. No product default,
        // accounting or other type limit changes. Full-profile work is LOG005.
        type_check: anvl_type::TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 262_144)
            .unwrap(),
        semantic,
        elaboration: ElaborationLimits::new(64, 8192, 128),
        ..CompilationLimits::default()
    }
}

fn compile_source_with_admission(
    bytes: &[u8],
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
) -> Result<Compilation, CheckedCompilationError> {
    compile_source_with_admission_and_compilation_limits(
        bytes,
        target,
        budget,
        compilation_limits(),
    )
}

fn budget() -> AdmissionBudget {
    // Harness-only bounds for the approved 64KiB line, not new product defaults.
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}

fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

fn diagnostic_limits() -> MachineLimits {
    // Diagnostic only: the first real parser exceeded the unchanged default
    // cumulative value budget. This is not application resource qualification.
    MachineLimits::generous()
        .with_value_elements(16_000_000)
        .with_value_bytes(1_073_741_824)
}

fn complete(output: StructurallyValidatedOutput) -> SemanticObservation {
    match output {
        StructurallyValidatedOutput::Complete(value) => value.into_observation(),
        StructurallyValidatedOutput::Stopped(value) => panic!(
            "stopped: limit={:?}, invalid={:?}, inout_slots={}",
            value.limit(),
            value.invalid(),
            value.inout_outputs().len()
        ),
    }
}

fn utf8_source() -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input: [u8; 65536], start: usize, end: usize) -> bool !{{panic}} {{ valid_utf8(input, start, end) }}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

fn preflight_source() -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input: [u8; 65536], start: usize, end: usize, maximum_line: usize, maximum_depth: usize) -> u8 !{{panic}} {{ preflight(input, start, end, maximum_line, maximum_depth) }}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

fn string_scan_source() -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input: [u8; 65536], start: usize, end: usize) -> StringScan !{{panic}} {{ scan_string(input, start, end) }}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

fn decoded_unit_source() -> String {
    let original = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(original.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input: [u8; 65536], start: usize, end: usize) -> DecodedUnit !{{panic}} {{ decoded_unit(input, start, end) }}",
        original.replace("fn main(", "fn decimal_entry(")
    )
}

fn observe(
    source: &[u8],
    compiled: &Compilation,
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
) -> SemanticObservation {
    observe_with_reference_limits(source, compiled, target, arguments, diagnostic_limits())
}

fn observe_with_reference_limits(
    source: &[u8],
    compiled: &Compilation,
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    reference_limits: MachineLimits,
) -> SemanticObservation {
    observe_with_admission_limits(
        source,
        compiled,
        target,
        arguments,
        reference_limits,
        AdmissionLimits::new(2_000_000, 10_000, 128).unwrap(),
    )
}

fn observe_with_admission_limits(
    source: &[u8],
    compiled: &Compilation,
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    reference_limits: MachineLimits,
    admission_limits: AdmissionLimits,
) -> SemanticObservation {
    observe_with_engine_limits(
        source,
        compiled,
        target,
        arguments,
        reference_limits,
        diagnostic_limits(),
        admission_limits,
    )
}

fn observe_with_engine_limits(
    source: &[u8],
    compiled: &Compilation,
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    reference_limits: MachineLimits,
    ssa_limits: MachineLimits,
    admission_limits: AdmissionLimits,
) -> SemanticObservation {
    observe_with_engine_and_compilation_limits(
        source,
        compiled,
        target,
        arguments,
        reference_limits,
        ssa_limits,
        admission_limits,
        compilation_limits(),
    )
}

// Retain only the latest source on each test thread. Mutations, pointer widths
// and compiler-limit changes must all force a fresh, independent compilation.
struct ReferenceFixture {
    source: Box<[u8]>,
    target: TargetPointerWidth,
    limits: CompilationLimits,
    reference: PreparedSourceReference,
}

thread_local! {
    static REFERENCE: std::cell::RefCell<Option<ReferenceFixture>> = const { std::cell::RefCell::new(None) };
}

#[allow(clippy::too_many_arguments)]
fn observe_with_engine_and_compilation_limits(
    source: &[u8],
    compiled: &Compilation,
    target: TargetPointerWidth,
    arguments: Vec<RuntimeValue>,
    reference_limits: MachineLimits,
    ssa_limits: MachineLimits,
    admission_limits: AdmissionLimits,
    compiler_limits: CompilationLimits,
) -> SemanticObservation {
    let execution_budget = || AdmissionBudget::new(admission_limits);
    let context = compiled.program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(compiled.program.entry()).unwrap()
    else {
        panic!("function")
    };
    assert_eq!(arguments.len(), parameters.len());
    let direct = REFERENCE.with_borrow_mut(|slot| {
        let fixture = match slot {
            Some(f)
                if f.source.as_ref() == source
                    && f.target == target
                    && f.limits == compiler_limits =>
            {
                f
            }
            _ => slot.insert(ReferenceFixture {
                source: source.into(),
                target,
                limits: compiler_limits,
                reference: PreparedSourceReference::compile(source, target, compiler_limits)
                    .unwrap(),
            }),
        };
        complete(
            fixture
                .reference
                .execute(
                    arguments.clone(),
                    reference_limits,
                    &mut execution_budget(),
                    &mut execution_budget(),
                )
                .unwrap()
                .into_output(),
        )
    });
    let mut admission = execution_budget();
    let typed = arguments
        .into_iter()
        .zip(parameters)
        .map(|(value, parameter)| {
            ValidatedValue::from_untyped(
                value,
                parameter.ty.clone(),
                context.clone(),
                target,
                &mut admission,
            )
            .unwrap()
        })
        .collect();
    let input = MachineInput::from_typed(
        typed,
        [],
        [],
        ssa_limits,
        context.clone(),
        compiled.program.entry(),
        target,
        &mut admission,
    )
    .unwrap();
    let ssa = complete(
        SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run_with_typed_output(&mut admission)
            .unwrap()
            .into_output(),
    );
    assert_eq!(direct, ssa, "{target:?}");
    direct
}

#[test]
fn utf8_spans_validate_scalar_boundaries_and_reject_malformed_bytes_w32() {
    utf8_spans_validate_scalar_boundaries_and_reject_malformed_bytes(TargetPointerWidth::W32);
}

#[test]
fn utf8_spans_validate_scalar_boundaries_and_reject_malformed_bytes_w64() {
    utf8_spans_validate_scalar_boundaries_and_reject_malformed_bytes(TargetPointerWidth::W64);
}

fn utf8_spans_validate_scalar_boundaries_and_reject_malformed_bytes(target: TargetPointerWidth) {
    // RFC 3629 section 4 boundary literals; no host decoder generates answers.
    let cases: &[(&[u8], bool)] = &[
        (b"", true),
        (b"\0\x7f", true),
        (b"\xc2\x80", true),
        (b"\xdf\xbf", true),
        (b"\xe0\xa0\x80", true),
        (b"\xed\x9f\xbf", true),
        (b"\xee\x80\x80", true),
        (b"\xef\xbf\xbf", true),
        (b"\xf0\x90\x80\x80", true),
        (b"\xf4\x8f\xbf\xbf", true),
        ("aé€😀z".as_bytes(), true),
        (b"\xef\xbb\xbf", true), // UTF-8 validity, not the LOG BOM policy.
        (b"\x80", false),
        (b"\xbf", false),
        (b"\xc0\x80", false),
        (b"\xc1\xbf", false),
        (b"\xe0\x9f\xbf", false),
        (b"\xed\xa0\x80", false),
        (b"\xed\xbf\xbf", false),
        (b"\xf0\x8f\xbf\xbf", false),
        (b"\xf4\x90\x80\x80", false),
        (b"\xf5\x80\x80\x80", false),
        (b"\xf8\x88\x80\x80\x80", false),
        (b"\xff", false),
        (b"\xc2", false),
        (b"\xe0\xa0", false),
        (b"\xf0\x90\x80", false),
        (b"\xc2\x7f", false),
        (b"\xe1\x80\xc0", false),
        (b"\xf1\x80\x80\x7f", false),
        (b"a\xc2\x80\xff", false),
    ];
    let source = utf8_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let pointer = match target {
        TargetPointerWidth::W32 => IntegerWidth::Pointer32,
        TargetPointerWidth::W64 => IntegerWidth::Pointer64,
    };
    for &(bytes, expected) in cases {
        for start in [0, 1, 65536 - bytes.len()] {
            // Invalid sentinels outside the supplied span must not be read.
            let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
            for (offset, byte) in bytes.iter().enumerate() {
                padded[start + offset] = unsigned(IntegerWidth::W8, (*byte).into());
            }
            let output = observe(
                source.as_bytes(),
                &compiled,
                target,
                vec![
                    RuntimeValue::Array(padded.into()),
                    unsigned(pointer, start as u128),
                    unsigned(pointer, (start + bytes.len()) as u128),
                ],
            );
            assert_eq!(
                output.outcome(),
                Some(&Outcome::Return(RuntimeValue::Bool(expected))),
                "{target:?}: {bytes:?} at {start}"
            );
        }
    }
    for (start, end) in [(2, 1), (65536, 65537), (65537, 65537)] {
        let output = observe(
            source.as_bytes(),
            &compiled,
            target,
            vec![
                RuntimeValue::Array(vec![unsigned(IntegerWidth::W8, 0); 65536].into()),
                unsigned(pointer, start),
                unsigned(pointer, end),
            ],
        );
        assert_eq!(
            output.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(false)))
        );
    }
}

#[test]
fn line_preflight_preserves_error_precedence_and_lexical_depth_w32() {
    line_preflight_preserves_error_precedence_and_lexical_depth(TargetPointerWidth::W32);
}

#[test]
fn line_preflight_preserves_error_precedence_and_lexical_depth_w64() {
    line_preflight_preserves_error_precedence_and_lexical_depth(TargetPointerWidth::W64);
}

fn line_preflight_preserves_error_precedence_and_lexical_depth(target: TargetPointerWidth) {
    // Private kernel status: 0 ready for JSON, 1 invalid span/options,
    // 2 line limit, 3 encoding/BOM, 4 framing, 5 depth limit.
    // These literal expectations follow the LOG contract, not a host parser.
    // Passing preflight does NOT establish JSON grammar validity.
    let exact_depth = [vec![b'['; 32], vec![b']'; 32]].concat();
    let over_depth = [vec![b'['; 33], vec![b']'; 33]].concat();
    let cases: &[(&[u8], usize, usize, u8)] = &[
        (b"", 65536, 32, 0),
        (b"{}", 2, 1, 0),
        (b"{}", 1, 1, 2),
        (b"\xff\xff", 1, 1, 2),   // Length precedes encoding.
        (b"\r\xff", 65536, 1, 3), // Encoding precedes framing.
        (b"[[\r", 65536, 1, 4),   // Framing precedes depth, even later CR.
        (b"{}\r", 65536, 1, 4),
        (b"\"\r\"", 65536, 1, 4),
        (b"\"\\r\"", 65536, 1, 0),
        (b"\xef\xbb\xbf{}", 65536, 1, 3),
        (b"\xef\xbb\xbf", 65536, 1, 3),
        (b"\xef\xbb", 65536, 1, 3),
        (b"\"\xef\xbb\xbf\"", 65536, 1, 0), // Interior scalar, not BOM.
        (b" [] ", 65536, 1, 0),
        (b"[{}]", 65536, 1, 5),
        (b"[{}]", 65536, 2, 0),
        (b"{[]}", 65536, 2, 0),
        (b"\"[{}]\"", 65536, 1, 0),
        (&[34, 92, 34, 91, 91, 34], 65536, 1, 0),
        (&[34, 92, 92, 34, 91, 91], 65536, 1, 5), // Even slash parity closes quote.
        (&[34, 92, 92, 92, 34, 91, 91], 65536, 1, 0),
        (b"\"[[", 65536, 1, 0), // Unterminated quote belongs to JSON parsing.
        (b"}{", 65536, 1, 0),
        (b"}{{", 65536, 1, 0), // Signed lexical depth, not saturating arithmetic.
        (b"}{{{", 65536, 1, 5),
        (b"{]", 65536, 1, 0), // Matching container kind belongs to JSON parsing.
        (&exact_depth, 65536, 32, 0),
        (&over_depth, 65536, 32, 5),
        (b"{}", 0, 1, 1),
        (b"{}", 65537, 1, 1),
        (b"{}", 65536, 0, 1),
        (b"{}", 65536, 4294967295, 1),
        (b"{}", 65536, 33, 1),
    ];
    let source = preflight_source();
    let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
    let pointer = match target {
        TargetPointerWidth::W32 => IntegerWidth::Pointer32,
        TargetPointerWidth::W64 => IntegerWidth::Pointer64,
    };
    for &(bytes, maximum_line, maximum_depth, expected) in cases {
        for start in [0, 1, 65536 - bytes.len()] {
            let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
            for (offset, byte) in bytes.iter().enumerate() {
                padded[start + offset] = unsigned(IntegerWidth::W8, (*byte).into());
            }
            let output = observe(
                source.as_bytes(),
                &compiled,
                target,
                vec![
                    RuntimeValue::Array(padded.into()),
                    unsigned(pointer, start as u128),
                    unsigned(pointer, (start + bytes.len()) as u128),
                    unsigned(pointer, maximum_line as u128),
                    unsigned(pointer, maximum_depth as u128),
                ],
            );
            assert_eq!(
                output.outcome(),
                Some(&Outcome::Return(unsigned(
                    IntegerWidth::W8,
                    expected.into()
                ))),
                "{target:?}: {bytes:?} at {start}, line {maximum_line}, depth {maximum_depth}"
            );
        }
    }
    for (start, end) in [(2, 1), (65536, 65537), (65537, 65537)] {
        let output = observe(
            source.as_bytes(),
            &compiled,
            target,
            vec![
                RuntimeValue::Array(vec![unsigned(IntegerWidth::W8, 0); 65536].into()),
                unsigned(pointer, start),
                unsigned(pointer, end),
                unsigned(pointer, 65536),
                unsigned(pointer, 32),
            ],
        );
        assert_eq!(
            output.outcome(),
            Some(&Outcome::Return(unsigned(IntegerWidth::W8, 1)))
        );
    }
}

#[test]
fn json_string_scanning_preserves_spans_w32() {
    json_string_scanning_preserves_spans_syntax_and_deferred_unicode_errors(
        TargetPointerWidth::W32,
    );
}

#[test]
fn json_string_scanning_preserves_spans_w64() {
    json_string_scanning_preserves_spans_syntax_and_deferred_unicode_errors(
        TargetPointerWidth::W64,
    );
}

fn json_string_scanning_preserves_spans_syntax_and_deferred_unicode_errors(
    target: TargetPointerWidth,
) {
    // RFC 8259 string grammar and frozen LOG precedence. UTF-8 belongs to
    // preflight; these inputs are valid UTF-8. Literal cursors, not host parsing.
    // Private statuses: 0 string token, 1 invalid span, 2 string syntax.
    // Errors return the original start and false; a token may defer Unicode
    // invalidity until the enclosing JSON and duplicate-key checks finish.
    let cases: &[(&[u8], u8, usize, bool)] = &[
        (b"\"\"", 0, 2, true),
        (b"\"a\":0", 0, 3, true),
        ("\"é😀\"".as_bytes(), 0, 8, true),
        (b"\"\x7f\"", 0, 3, true),
        (b"\"a\\\"b\"", 0, 6, true),
        (br#""\\""#, 0, 4, true),
        (br#""\/""#, 0, 4, true),
        (br#""\b""#, 0, 4, true),
        (br#""\f""#, 0, 4, true),
        (br#""\n""#, 0, 4, true),
        (br#""\r""#, 0, 4, true),
        (br#""\t""#, 0, 4, true),
        (br#""\u0000""#, 0, 8, true),
        (br#""\u00aF""#, 0, 8, true),
        (br#""\uD7FF\uE000""#, 0, 14, true),
        (br#""\uD800\uDC00""#, 0, 14, true),
        (br#""\udbff\udfff""#, 0, 14, true),
        (br#""\ud83d\ude00""#, 0, 14, true),
        (br#""\uD800""#, 0, 8, false),
        (br#""\uDBFF""#, 0, 8, false),
        (br#""\uDC00""#, 0, 8, false),
        (br#""\uDFFF""#, 0, 8, false),
        (br#""\uDC00\uD800""#, 0, 14, false),
        (br#""\uD800\uD800\uDC00""#, 0, 20, false),
        (br#""\uD800a""#, 0, 9, false),
        (br#""\uD800a\uDC00""#, 0, 15, false), // Only adjacent escapes can pair.
        (br#""\uD800\n""#, 0, 10, false),
        (br#""\uD800\u0041""#, 0, 14, false),
        (br#""\u005CuD800""#, 0, 13, true), // No recursive decoding.
        (br#""\uD800\x""#, 2, 0, false),    // Later syntax wins.
        (br#""\uD800\u00G0""#, 2, 0, false),
        (b"\"\0\"", 2, 0, false),
        (b"\"\t\"", 2, 0, false),
        (b"\"\x1f\"", 2, 0, false),
        (br#""\x41""#, 2, 0, false),
        (br#""\U0041""#, 2, 0, false),
        (br#""\u12""#, 2, 0, false),
        (br#""\u12G4""#, 2, 0, false),
        (br#""\u12/4""#, 2, 0, false),
        (b"\"\\", 2, 0, false),
        (b"\"abc", 2, 0, false),
        (b"\"", 2, 0, false),
        (b"", 2, 0, false),
        (b"null", 2, 0, false),
        (b" \"x\"", 2, 0, false),
        (&[34, 92, 92, 34, 44], 0, 4, true),
        (&[34, 92, 92, 92, 34, 34], 0, 6, true),
    ];
    let source = string_scan_source();
    {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let pointer = match target {
            TargetPointerWidth::W32 => IntegerWidth::Pointer32,
            TargetPointerWidth::W64 => IntegerWidth::Pointer64,
        };
        let run = |bytes: &[u8], start: usize, end: usize, expected: (u8, usize, bool)| {
            let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
            for (offset, byte) in bytes.iter().enumerate() {
                padded[start + offset] = unsigned(IntegerWidth::W8, (*byte).into());
            }
            let output = observe(
                source.as_bytes(),
                &compiled,
                target,
                vec![
                    RuntimeValue::Array(padded.into()),
                    unsigned(pointer, start as u128),
                    unsigned(pointer, end as u128),
                ],
            );
            let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome()
            else {
                panic!("unexpected string scan: {output:?}")
            };
            assert_eq!(
                fields.as_ref(),
                &[
                    unsigned(IntegerWidth::W8, expected.0.into()),
                    unsigned(pointer, (start + expected.1) as u128),
                    RuntimeValue::Bool(expected.2),
                ],
                "{target:?}: {bytes:?} span {start}..{end}"
            );
        };
        for &(bytes, status, next, unicode_valid) in cases {
            for start in [0, 1, 65536 - bytes.len()] {
                run(
                    bytes,
                    start,
                    start + bytes.len(),
                    (status, next, unicode_valid),
                );
            }
        }
        for (start, end) in [(2, 1), (65536, 65537), (65537, 65537)] {
            run(b"", start, end, (1, 0, false));
        }
        // Valid-looking quotes outside end must never complete this token.
        run(b"\"a\"", 0, 2, (2, 0, false));
    }
}

#[test]
#[ignore = "explicit bounded resource survey; stops are findings, not profile qualification"]
fn utf8_capacity_probe() {
    capacity_probe(false);
}

#[test]
fn decoded_key_equality_uses_complete_codepoints_not_encoded_spelling() {
    let source = key_equality_source();
    let cases: &[(&[u8], &[u8], bool)] = &[
        (b"", b"", true),
        (b"", br"\u0000", false),
        (b"a", b"ab", false),
        (b"ab", b"ac", false),
        (b"service", br"servic\u0065", true),
        (b"\xc3\xa9", br"\u00E9", true),
        (b"\xf0\x9f\x98\x80", br"\uD83D\uDE00", true),
        (br"\ud800", br"\uD800", true),
        (br"\uD800", br"\uDBFF", false),
        (br"\uD800\uD800\uDC00", b"\\uD800\xf0\x90\x80\x80", true),
        (br"\u005Cu0061", br"\\u0061", true),
        (br"\u005Cu0061", br"\u0061", false),
        (b"e\xcc\x81", br"e\u0301", true),
        (b"\xc3\xa9", b"e\xcc\x81", false),
        (br"\u0000a", br"\u0000b", false),
        (br"\u0000a", br"\u0000", false),
        (br"\n", br"\u000a", true),
        (br"\/", b"/", true),
        (br"\uDC00", br"\udc00", true),
        (br"\uD800\\uDC00", br"\uD800\uDC00", false),
    ];
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        for &(left, right, equal) in cases {
            for (left, right) in [(left, right), (right, left)] {
                let mut raw = vec![255; 65536];
                raw[3..3 + left.len()].copy_from_slice(left);
                let right_start = 65536 - right.len();
                raw[right_start..].copy_from_slice(right);
                let output = observe(
                    source.as_bytes(),
                    &compiled,
                    target,
                    key_arguments(target, &raw, [3, 3 + left.len(), right_start, 65536]),
                );
                assert_key_equality(&output, (true, equal));
            }
        }
        let mut raw = vec![255; 65536];
        raw[100..104].copy_from_slice(b"aaaa");
        for (spans, expected) in [
            ([100, 103, 101, 104], (true, true)),
            ([100, 104, 100, 104], (true, true)),
            ([65536, 65536, 65536, 65536], (true, true)),
            ([2, 1, 0, 0], (false, false)),
            ([0, 0, 2, 1], (false, false)),
            ([0, 65537, 0, 0], (false, false)),
            ([0, 0, 0, 65537], (false, false)),
            ([65537, 65537, 0, 0], (false, false)),
            ([0, 0, 65537, 65537], (false, false)),
        ] {
            let output = observe(
                source.as_bytes(),
                &compiled,
                target,
                key_arguments(target, &raw, spans),
            );
            assert_key_equality(&output, expected);
        }
        // A syntactically complete escape in the buffer is truncated by the
        // supplied payload span; decoder failure must not become inequality.
        raw[0..6].copy_from_slice(br"\u0041");
        raw[10] = b'A';
        for spans in [[0, 5, 10, 11], [10, 11, 0, 5]] {
            let output = observe(
                source.as_bytes(),
                &compiled,
                target,
                key_arguments(target, &raw, spans),
            );
            assert_key_equality(&output, (false, false));
        }
    }
}

fn key_equality_source() -> String {
    let source = std::str::from_utf8(SOURCE).unwrap();
    assert_eq!(source.matches("fn main(").count(), 1);
    format!(
        "{}\nfn main(input: [u8; 65536], left_start: usize, left_end: usize, right_start: usize, right_end: usize) -> KeyEquality !{{panic}} {{ decoded_key_equal(input, left_start, left_end, right_start, right_end) }}",
        source.replace("fn main(", "fn decimal_entry(")
    )
}

#[test]
fn key_equality_faults_return_specific_wrong_results() {
    let original = key_equality_source();
    for (before, after, right) in [
        (
            "equal: valid && equal && left_cursor == left_end && right_cursor == right_end",
            "equal: valid && equal && (left_cursor == left_end || right_cursor == right_end)",
            &b"ab"[..],
        ),
        (
            "equal = left.value == right.value;",
            "equal = true;",
            &b"b"[..],
        ),
    ] {
        assert_eq!(original.matches(before).count(), 1);
        let mutated = original.replacen(before, after, 1);
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let mut raw = vec![255; 65536];
            raw[0] = b'a';
            raw[10..10 + right.len()].copy_from_slice(right);
            for (source, expected) in [(&original, false), (&mutated, true), (&original, false)] {
                let compiled =
                    compile_source_with_admission(source.as_bytes(), target, &mut budget())
                        .unwrap();
                let output = observe(
                    source.as_bytes(),
                    &compiled,
                    target,
                    key_arguments(target, &raw, [0, 1, 10, 10 + right.len()]),
                );
                assert_key_equality(&output, (true, expected));
            }
        }
    }
}

#[test]
fn arbitrary_keys_do_not_inherit_service_name_length_cap() {
    let source = key_equality_source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        for (suffix, expected) in [
            (&b"a"[..], true),
            (&b"b"[..], false),
            (&b""[..], false),
            (&br"\u0061"[..], true),
        ] {
            let mut raw = vec![255; 65536];
            raw[..257].fill(b'a');
            raw[1000..1256].fill(b'a');
            raw[1256..1256 + suffix.len()].copy_from_slice(suffix);
            let spans = [0, 257, 1000, 1256 + suffix.len()];
            let output = observe_with_reference_limits(
                source.as_bytes(),
                &compiled,
                target,
                key_arguments(target, &raw, spans),
                diagnostic_limits().with_value_elements(128_000_000),
            );
            assert_key_equality(&output, (true, expected));
            if suffix == b"a" {
                let stopped = execute_source_reference_with_compilation_limits(
                    source.as_bytes(),
                    target,
                    key_arguments(target, &raw, spans),
                    diagnostic_limits(),
                    &mut budget(),
                    &mut budget(),
                    compilation_limits(),
                )
                .unwrap()
                .into_output();
                let StructurallyValidatedOutput::Stopped(stopped) = stopped else {
                    panic!("expected retained16M diagnostic boundary")
                };
                assert_eq!(stopped.limit(), Some(EvaluationLimit::ValueElements));
                assert!(stopped.outcome().is_none() && stopped.invalid().is_none());
            }
        }
    }
}

fn key_arguments(target: TargetPointerWidth, raw: &[u8], spans: [usize; 4]) -> Vec<RuntimeValue> {
    let pointer = if target == TargetPointerWidth::W32 {
        IntegerWidth::Pointer32
    } else {
        IntegerWidth::Pointer64
    };
    let mut arguments = vec![RuntimeValue::Array(
        raw.iter()
            .map(|byte| unsigned(IntegerWidth::W8, u128::from(*byte)))
            .collect(),
    )];
    arguments.extend(spans.map(|value| unsigned(pointer, value as u128)));
    arguments
}

fn assert_key_equality(output: &SemanticObservation, expected: (bool, bool)) {
    let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = output.outcome() else {
        panic!("completed comparison: {output:?}")
    };
    assert_eq!(
        fields.as_ref(),
        &[
            RuntimeValue::Bool(expected.0),
            RuntimeValue::Bool(expected.1)
        ]
    );
}

#[test]
fn decoded_units_preserve_codepoints_and_cursors_w32() {
    decoded_units_preserve_codepoints_original_bytes_and_exact_cursors(TargetPointerWidth::W32);
}

#[test]
fn decoded_units_preserve_codepoints_and_cursors_w64() {
    decoded_units_preserve_codepoints_original_bytes_and_exact_cursors(TargetPointerWidth::W64);
}

fn decoded_units_preserve_codepoints_original_bytes_and_exact_cursors(target: TargetPointerWidth) {
    // Precondition: payload spans come from accepted scanner/preflight. Lone
    // surrogate code points are intentional until duplicate checking finishes.
    // Expected values/cursors are literal, not supplied by a host JSON decoder.
    let cases: &[(&[u8], u32, usize)] = &[
        (b"A", 0x41, 1),
        (b"\x7f", 0x7f, 1),
        (b"\xc2\x80", 0x80, 2),
        (b"\xc3\xa9", 0xe9, 2),
        (b"\xdf\xbf", 0x7ff, 2),
        (b"\xe0\xa0\x80", 0x800, 3),
        (b"\xed\x9f\xbf", 0xd7ff, 3),
        (b"\xee\x80\x80", 0xe000, 3),
        (b"\xef\xbf\xbf", 0xffff, 3),
        (b"\xf0\x90\x80\x80", 0x10000, 4),
        (b"\xf0\x9f\x98\x80", 0x1f600, 4),
        (b"\xf4\x8f\xbf\xbf", 0x10ffff, 4),
        (br#"\""#, 34, 2),
        (br"\\", 92, 2),
        (br"\/", 47, 2),
        (br"\b", 8, 2),
        (br"\f", 12, 2),
        (br"\n", 10, 2),
        (br"\r", 13, 2),
        (br"\t", 9, 2),
        (br"\u0000", 0, 6),
        (br"\u0041", 0x41, 6),
        (br"\u00e9", 0xe9, 6),
        (br"\uD7fF", 0xd7ff, 6),
        (br"\uE000", 0xe000, 6),
        (br"\uFFFF", 0xffff, 6),
        (br"\uD800\uDC00", 0x10000, 12),
        (br"\uDbFf\udFfF", 0x10ffff, 12),
        (br"\ud83d\ude00", 0x1f600, 12),
        (br"\uD800", 0xd800, 6),
        (br"\uDC00", 0xdc00, 6),
        (br"\uD800a", 0xd800, 6),
        (br"\uD800\n", 0xd800, 6),
        (br"\uD800\u0041", 0xd800, 6),
        (br"\uDC00\uD800", 0xdc00, 6),
        (br"\uD800\uD800\uDC00", 0xd800, 6),
        (br"\u005Cu0061", 92, 6),
        (br"\uD800\\uDC00", 0xd800, 6),
    ];
    let source = decoded_unit_source();
    {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let pointer = if target == TargetPointerWidth::W32 {
            IntegerWidth::Pointer32
        } else {
            IntegerWidth::Pointer64
        };
        let run = |bytes: &[u8], start: usize, end: usize, expected: (u8, usize, u32)| {
            let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
            for (offset, byte) in bytes.iter().enumerate() {
                padded[start + offset] = unsigned(IntegerWidth::W8, (*byte).into());
            }
            let observation = observe(
                source.as_bytes(),
                &compiled,
                target,
                vec![
                    RuntimeValue::Array(padded.into()),
                    unsigned(pointer, start as u128),
                    unsigned(pointer, end as u128),
                ],
            );
            let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = observation.outcome()
            else {
                panic!("decoded unit: {observation:?}")
            };
            assert_eq!(
                fields.as_ref(),
                &[
                    unsigned(IntegerWidth::W8, expected.0.into()),
                    unsigned(pointer, expected.1 as u128),
                    unsigned(IntegerWidth::W32, expected.2.into()),
                ],
                "{target:?}: {bytes:?}, {start}..{end}"
            );
        };
        for &(bytes, value, consumed) in cases {
            for start in [0, 1, 65536 - bytes.len()] {
                run(
                    bytes,
                    start,
                    start + bytes.len(),
                    (0, start + consumed, value),
                );
            }
        }
        for start in [0, 1, 65536] {
            run(b"", start, start, (1, start, 0));
        }
        for (start, end) in [(2, 1), (65536, 65537), (65537, 65537)] {
            run(b"", start, end, (2, start, 0));
        }
        // A low surrogate physically present OUTSIDE end must not be paired.
        run(br"\uD800\uDC00", 0, 6, (0, 6, 0xd800));
        // Encoded bytes beyond end cannot finish a unit even if the buffer has them.
        run(br"\n", 0, 1, (2, 0, 0));
        run(br"\u0041", 0, 5, (2, 0, 0));
        run(b"\xf0\x9f\x98\x80", 0, 3, (2, 0, 0));
        // Multiple calls over original bytes, including lone-surrogate retention.
        for (bytes, units) in [
            // Decomposition remains two units, unlike the composed U+00E9
            // literals above. Whole-key equality is a separate future consumer.
            (&b"e\xcc\x81"[..], &[(1, 0x65), (3, 0x301)][..]),
            (&br"e\u0301"[..], &[(1, 0x65), (7, 0x301)][..]),
            (
                &br"\uD800\uD800\uDC00"[..],
                &[(6, 0xd800), (18, 0x10000)][..],
            ),
            (
                &br"\u005Cu0061"[..],
                &[(6, 92), (7, 117), (8, 48), (9, 48), (10, 54), (11, 49)][..],
            ),
            (
                &br"\uD800\\uDC00"[..],
                &[
                    (6, 0xd800),
                    (8, 92),
                    (9, 117),
                    (10, 68),
                    (11, 67),
                    (12, 48),
                    (13, 48),
                ][..],
            ),
        ] {
            let mut cursor = 0;
            for &(next, value) in units {
                run(&bytes[cursor..], cursor, bytes.len(), (0, next, value));
                cursor = next;
            }
            run(b"", cursor, cursor, (1, cursor, 0));
        }
    }
}

#[test]
fn decoded_unit_fault_controls_require_specific_wrong_results() {
    let original = decoded_unit_source();
    for (before, after, bytes, expected, faulty) in [
        (
            "value = 65536_u32 + (value - 55296_u32) * 1024_u32 + (low - 56320_u32);",
            "value = 65535_u32 + (value - 55296_u32) * 1024_u32 + (low - 56320_u32);",
            &br"\uD800\uDC00"[..],
            (12_u128, 0x10000_u128),
            (12_u128, 0xffff_u128),
        ),
        (
            "cursor = start + 2_usize;",
            "cursor = start + 1_usize;",
            &br"\n"[..],
            (2, 10),
            (1, 10),
        ),
    ] {
        assert_eq!(original.matches(before).count(), 1);
        let mutated = original.replacen(before, after, 1);
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let pointer = if target == TargetPointerWidth::W32 {
                IntegerWidth::Pointer32
            } else {
                IntegerWidth::Pointer64
            };
            // Each injected fault must execute to its exact WRONG result. A
            // compilation/admission failure or resource stop is not a kill.
            for (source, expected) in [
                (&original, expected),
                (&mutated, faulty),
                (&original, expected),
            ] {
                let compiled =
                    compile_source_with_admission(source.as_bytes(), target, &mut budget())
                        .unwrap();
                let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
                for (offset, byte) in bytes.iter().enumerate() {
                    padded[offset] = unsigned(IntegerWidth::W8, (*byte).into());
                }
                let observation = observe(
                    source.as_bytes(),
                    &compiled,
                    target,
                    vec![
                        RuntimeValue::Array(padded.into()),
                        unsigned(pointer, 0),
                        unsigned(pointer, bytes.len() as u128),
                    ],
                );
                let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) =
                    observation.outcome()
                else {
                    panic!("completed decoder result: {observation:?}")
                };
                assert_eq!(
                    fields.as_ref(),
                    &[
                        unsigned(IntegerWidth::W8, 0),
                        unsigned(pointer, expected.0),
                        unsigned(IntegerWidth::W32, expected.1),
                    ]
                );
            }
            assert_ne!(expected, faulty);
        }
    }
}

#[test]
fn string_scan_fault_controls_require_specific_wrong_results() {
    // Mutate an in-memory source copy, not the working kernel. A compilation or
    // admission failure is NOT a detected semantic mutant: observe must succeed.
    let original = string_scan_source();
    for (before, after, bytes, expected, faulty) in [
        (
            "if pending_high { unicode_valid = false; };",
            "if pending_high { unicode_valid = true; };",
            &br#""\uD800""#[..],
            (0_u8, 8_u128, false),
            (0_u8, 8_u128, true),
        ),
        (
            "var digit = 16_u8;",
            "var digit = 0_u8;",
            &br#""\u12G4""#[..],
            (2_u8, 0_u128, false),
            (0_u8, 8_u128, true),
        ),
    ] {
        assert_eq!(original.matches(before).count(), 1);
        let mutated = original.replacen(before, after, 1);
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let pointer = if target == TargetPointerWidth::W32 {
                IntegerWidth::Pointer32
            } else {
                IntegerWidth::Pointer64
            };
            for (source, expected) in [(&original, expected), (&mutated, faulty)] {
                let compiled =
                    compile_source_with_admission(source.as_bytes(), target, &mut budget())
                        .unwrap();
                let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
                for (offset, byte) in bytes.iter().enumerate() {
                    padded[offset] = unsigned(IntegerWidth::W8, (*byte).into());
                }
                let observation = observe(
                    source.as_bytes(),
                    &compiled,
                    target,
                    vec![
                        RuntimeValue::Array(padded.into()),
                        unsigned(pointer, 0),
                        unsigned(pointer, bytes.len() as u128),
                    ],
                );
                let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) =
                    observation.outcome()
                else {
                    panic!("expected completed token result: {observation:?}")
                };
                assert_eq!(
                    fields.as_ref(),
                    &[
                        unsigned(IntegerWidth::W8, expected.0.into()),
                        unsigned(pointer, expected.1),
                        RuntimeValue::Bool(expected.2),
                    ]
                );
            }
            assert_ne!(expected, faulty);
        }
    }
}

#[test]
fn line_preflight_obeys_exact_and_one_below_reference_budgets() {
    let source = preflight_source();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("function")
        };
        let pointer = match target {
            TargetPointerWidth::W32 => IntegerWidth::Pointer32,
            TargetPointerWidth::W64 => IntegerWidth::Pointer64,
        };
        let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
        padded[0] = unsigned(IntegerWidth::W8, b'{'.into());
        padded[1] = unsigned(IntegerWidth::W8, b'}'.into());
        let arguments = [
            RuntimeValue::Array(padded.into()),
            unsigned(pointer, 0),
            unsigned(pointer, 2),
            unsigned(pointer, 2),
            unsigned(pointer, 1),
        ];
        let run = |limits| {
            let mut admission = budget();
            let typed = arguments
                .iter()
                .cloned()
                .zip(parameters)
                .map(|(value, parameter)| {
                    ValidatedValue::from_untyped(
                        value,
                        parameter.ty.clone(),
                        context.clone(),
                        target,
                        &mut admission,
                    )
                    .unwrap()
                })
                .collect();
            let input = MachineInput::from_typed(
                typed,
                [],
                [],
                limits,
                context.clone(),
                compiled.program.entry(),
                target,
                &mut admission,
            )
            .unwrap();
            Interpreter::new_with_admitted_input(&compiled.graph, input)
                .unwrap()
                .run()
        };
        let baseline = run(diagnostic_limits());
        assert!(baseline.complete());
        assert_eq!(
            baseline.outcome(),
            Some(&Outcome::Return(unsigned(IntegerWidth::W8, 0)))
        );
        let audit = baseline.audit();
        eprintln!("preflight {target:?}: {audit:?}");
        let exact = diagnostic_limits()
            .with_value_elements(audit.value_elements())
            .with_value_bytes(audit.value_bytes())
            .with_transitions(audit.transitions());
        assert_eq!(run(exact), baseline);
        for (limits, expected) in [
            (
                diagnostic_limits().with_value_elements(audit.value_elements() - 1),
                EvaluationLimit::ValueElements,
            ),
            (
                diagnostic_limits().with_value_bytes(audit.value_bytes() - 1),
                EvaluationLimit::ValueBytes,
            ),
            (
                diagnostic_limits().with_transitions(audit.transitions() - 1),
                EvaluationLimit::Transitions,
            ),
        ] {
            let stopped = run(limits);
            assert_eq!(stopped.limit(), Some(expected));
            assert!(
                !stopped.complete() && stopped.outcome().is_none() && stopped.invalid().is_none()
            );
        }
    }
}

#[test]
#[ignore = "slow opt-in full-line experiment; run with an external deadline, not alpha qualification"]
fn utf8_full_line_probe() {
    capacity_probe(true);
}

fn capacity_probe(full_line: bool) {
    let source = utf8_source();
    println!("engine,width,span,profile,complete,limit,transitions,elements,bytes");
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget()).unwrap();
        let context = compiled.program.nominal_context().unwrap();
        let CanonicalType::Function { parameters, .. } =
            context.function_type(compiled.program.entry()).unwrap()
        else {
            panic!("function")
        };
        let pointer = match target {
            TargetPointerWidth::W32 => IntegerWidth::Pointer32,
            TargetPointerWidth::W64 => IntegerWidth::Pointer64,
        };
        for span in [8, 32, 65536] {
            if full_line && span != 65536 {
                continue;
            }
            let arguments = [
                RuntimeValue::Array(vec![unsigned(IntegerWidth::W8, 97); 65536].into()),
                unsigned(pointer, 0),
                unsigned(pointer, span),
            ];
            let input = |limits| {
                let values = arguments
                    .iter()
                    .cloned()
                    .zip(parameters)
                    .map(|(value, parameter)| {
                        ValidatedValue::from_untyped(
                            value,
                            parameter.ty.clone(),
                            context.clone(),
                            target,
                            &mut budget(),
                        )
                        .unwrap()
                    })
                    .collect();
                MachineInput::from_typed(
                    values,
                    [],
                    [],
                    limits,
                    context.clone(),
                    compiled.program.entry(),
                    target,
                    &mut budget(),
                )
                .unwrap()
            };
            for (profile, limits) in [
                ("default", MachineLimits::generous()),
                ("diagnostic", diagnostic_limits()),
                // Frozen from the 8/32-byte slope, not increased on failure.
                // Host-size counters: this experiment requires a 64-bit host.
                (
                    "full-line-probe",
                    MachineLimits::generous()
                        .with_value_elements(usize::try_from(4_400_000_000_u64).unwrap())
                        .with_value_bytes(usize::try_from(4_400_000_000_u64).unwrap())
                        .with_transitions(6_000_000),
                ),
            ] {
                if full_line != (profile == "full-line-probe") {
                    continue;
                }
                if (span == 65536 && profile == "default")
                    || (span != 65536 && profile == "full-line-probe")
                {
                    continue;
                }
                let reference =
                    Interpreter::new_with_admitted_input(&compiled.graph, input(limits))
                        .unwrap()
                        .run();
                let observation = reference.semantic_observation();
                // The literal valid-ASCII answer is independent of either engine.
                assert!(observation.invalid().is_none(), "{observation:?}");
                if observation.complete() {
                    assert_eq!(
                        observation.outcome(),
                        Some(&Outcome::Return(RuntimeValue::Bool(true)))
                    );
                    // Cumulative reference elements, not SSA live elements or RSS.
                    let exact = reference.audit().value_elements();
                    // The fast survey owns exact/one-below checks. Avoid three
                    // repeated full-line executions in the slow follow-up.
                    for (elements, completes) in [(exact, true), (exact - 1, false)]
                        .into_iter()
                        .filter(|_| span != 65536)
                    {
                        let boundary = Interpreter::new_with_admitted_input(
                            &compiled.graph,
                            input(limits.with_value_elements(elements)),
                        )
                        .unwrap()
                        .run();
                        assert_eq!(boundary.complete(), completes);
                        if completes {
                            assert_eq!(boundary.semantic_observation(), observation);
                        } else {
                            assert_eq!(boundary.limit(), Some(EvaluationLimit::ValueElements));
                            assert!(boundary.outcome().is_none() && boundary.invalid().is_none());
                        }
                    }
                } else {
                    assert!(observation.outcome().is_none() && observation.limit().is_some());
                }
                let audit = reference.audit();
                println!(
                    "reference,{},{span},{profile},{},{:?},{},{},{}",
                    target.bits(),
                    reference.complete(),
                    reference.limit(),
                    audit.transitions(),
                    audit.value_elements(),
                    audit.value_bytes()
                );
                if span != 65536 || profile == "full-line-probe" {
                    let output =
                        SsaInterpreter::new_with_admitted_input(&compiled.program, input(limits))
                            .unwrap()
                            .run_with_typed_output(&mut budget())
                            .unwrap()
                            .into_output();
                    let observation = match output {
                        StructurallyValidatedOutput::Complete(value) => value.into_observation(),
                        StructurallyValidatedOutput::Stopped(value) => value,
                    };
                    assert!(observation.invalid().is_none(), "{observation:?}");
                    if observation.complete() {
                        assert_eq!(
                            observation.outcome(),
                            Some(&Outcome::Return(RuntimeValue::Bool(true)))
                        );
                    } else {
                        assert!(observation.outcome().is_none() && observation.limit().is_some());
                    }
                    println!(
                        "ssa,{},{span},{profile},{},{:?},NA,NA,NA",
                        target.bits(),
                        observation.complete(),
                        observation.limit()
                    );
                }
            }
        }
    }
    println!(
        "Survey complete; engine limits have different units. Full-line/profile qualification remains open."
    );
}

#[test]
fn decimal_tokens_execute_in_anvl_without_coercion_or_overflow() {
    let cases: &[(&[u8], u64, Option<u64>)] = &[
        (b"0", 0, Some(0)),
        (b"7", 7, Some(7)),
        (b"8", 7, None),
        (b"4294967295", u32::MAX.into(), Some(u32::MAX.into())),
        (b"4294967296", u32::MAX.into(), None),
        (b"18446744073709551615", u64::MAX, Some(u64::MAX)),
        (b"18446744073709551616", u64::MAX, None),
        (b"", u64::MAX, None),
        (b"00", u64::MAX, None),
        (b"01", u64::MAX, None),
        (b"-0", u64::MAX, None),
        (b"+1", u64::MAX, None),
        (b"1.0", u64::MAX, None),
        (b"1e0", u64::MAX, None),
        (b"true", u64::MAX, None),
        (b"\"7\"", u64::MAX, None),
        (b" 7", u64::MAX, None),
        (b"7 ", u64::MAX, None),
        (b"\xff", u64::MAX, None),
    ];
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source_with_admission(SOURCE, target, &mut budget()).unwrap();
        for &(bytes, maximum, expected) in cases {
            // Offset sentinel guards prove only the supplied token slice is read.
            let mut padded = vec![unsigned(IntegerWidth::W8, 255); 65536];
            for (index, byte) in bytes.iter().enumerate() {
                padded[index + 1] = unsigned(IntegerWidth::W8, (*byte).into());
            }
            let pointer = match target {
                TargetPointerWidth::W32 => IntegerWidth::Pointer32,
                TargetPointerWidth::W64 => IntegerWidth::Pointer64,
            };
            let arguments = vec![
                RuntimeValue::Array(padded.into()),
                unsigned(pointer, 1),
                unsigned(pointer, (bytes.len() + 1) as u128),
                unsigned(IntegerWidth::W64, maximum.into()),
            ];
            // This is correctness under diagnostic limits, not default-budget
            // qualification. Historical default-limit observations are retained
            // in the LOG-003 evidence; unasserted diagnostic reruns are not tests.
            let direct = observe(SOURCE, &compiled, target, arguments);
            let Some(Outcome::Return(RuntimeValue::Record { fields, .. })) = direct.outcome()
            else {
                panic!("unexpected output: {direct:?}")
            };
            assert_eq!(
                fields.as_ref(),
                &[
                    RuntimeValue::Bool(expected.is_some()),
                    unsigned(IntegerWidth::W64, expected.unwrap_or(0).into())
                ],
                "{target:?}: {bytes:?}"
            );
        }
    }
}
