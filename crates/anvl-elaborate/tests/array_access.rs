use anvl_elaborate::{CompilationLimits, compile_source_with_compilation_limits};
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, ReferenceCostPolicy, RuntimeValue,
    TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;

fn limits() -> MachineLimits {
    MachineLimits::generous()
        .with_transitions(100_000_000)
        .with_value_elements(100_000_000)
        .with_value_bytes(1_000_000_000)
}

#[test]
fn v2_element_accounting_has_a_hand_derived_small_example() {
    let source = b"module main; fn main() -> u8 !{panic} { let bytes = [7_u8, 8_u8]; let i = 0_usize; bytes[i] }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source_with_compilation_limits(
            source,
            target,
            CompilationLimits::ordinary_programs(),
        )
        .unwrap();
        let input = MachineInput::new([], [], [], limits()).unwrap();
        let direct = Interpreter::new(&compiled.graph, input.clone())
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run();
        let (ssa, audit) = SsaInterpreter::new(&compiled.program, input)
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run_with_audit();
        assert_eq!(direct.semantic_observation(), ssa);
        // Two byte literals + one array root + usize initializer + usize read
        // + one selected byte = 6 elements. Scope forwarding charges zero.
        // Bytes: 2 + 2 * pointer bytes + 1 = 11 (W32), 19 (W64).
        assert_eq!(direct.audit().value_elements(), 6);
        assert_eq!(
            direct.audit().value_bytes(),
            if target == TargetPointerWidth::W32 {
                11
            } else {
                19
            }
        );
        // SSA peak: array (one root, two bytes) + one live usize index.
        assert_eq!(audit.peak_value_elements, 4);
        assert_eq!(
            audit.peak_value_bytes,
            if target == TargetPointerWidth::W32 {
                6
            } else {
                10
            }
        );
    }
}

#[test]
fn counters_charge_only_the_explicit_extra_copy() {
    let run = |saved: bool| {
        let copy = if saved { "let saved = a;" } else { "" };
        let read = if saved { "saved" } else { "a" };
        let source = format!(
            "module main; fn main() -> u32 !{{panic}} {{ var a = [1_u32; 1000]; {copy} a[0_usize] = 7_u32; {read}[1_usize] }}"
        );
        let compiled = compile_source_with_compilation_limits(
            source.as_bytes(),
            TargetPointerWidth::W64,
            CompilationLimits::ordinary_programs(),
        )
        .unwrap();
        let input = MachineInput::new([], [], [], limits()).unwrap();
        let direct = Interpreter::new(&compiled.graph, input.clone())
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run();
        let (ssa, audit) = SsaInterpreter::new(&compiled.program, input)
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run_with_audit();
        assert_eq!(direct.semantic_observation(), ssa);
        assert!(matches!(
            direct.outcome(),
            Some(Outcome::Return(RuntimeValue::Unsigned { value: 1, .. }))
        ));
        (direct.audit().clone(), audit)
    };
    let (plain, plain_ssa) = run(false);
    let (saved, saved_ssa) = run(true);
    // One array root + 1000 u32 leaves = 1001 elements, 1000 * 4 = 4000 bytes.
    // Forwarding the tail through the extra let scope is a move, so adds zero.
    assert_eq!(saved.value_elements() - plain.value_elements(), 1001);
    assert_eq!(saved.value_bytes() - plain.value_bytes(), 4000);
    // The extra let and read are two reference control nodes; SSA emits one copy.
    assert_eq!(saved.transitions() - plain.transitions(), 2);
    assert_eq!(saved_ssa.transitions - plain_ssa.transitions, 1);
    assert_eq!(
        saved_ssa.peak_value_elements - plain_ssa.peak_value_elements,
        1001
    );
    assert_eq!(
        saved_ssa.peak_value_bytes - plain_ssa.peak_value_bytes,
        4000
    );
}

#[test]
fn seeded_sequences_match_an_independent_always_copy_vec_model() {
    for seed in [0_u64, 1, 2, 3, 7, 19, 42, 97, 255, 1024, 65535, 0x5eed] {
        let mut random = seed;
        let mut next = || {
            random = random
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (random >> 32) as usize
        };
        let mut a = vec![1_u32, 2, 3, 4];
        let mut b = a.clone();
        let mut rows = vec![vec![1_u32, 2, 3, 4], vec![5, 6, 7, 8]];
        let mut sum = 0_u32;
        let mut source = String::from(
            "module main; fn by_value(a: [u32; 4], i: usize, x: u32) -> u32 !{panic} { var b = a; b[i] = x; b[i] } fn put(inout a: [u32; 4], i: usize, x: u32) -> unit !{panic} { a[i] = x; } fn main() -> u32 !{panic} { var a = [1_u32, 2_u32, 3_u32, 4_u32]; var b = a; var rows = [[1_u32, 2_u32, 3_u32, 4_u32], [5_u32, 6_u32, 7_u32, 8_u32]]; var sum = 0_u32; ",
        );
        for step in 0..42 {
            let i = next() % 4;
            let x = (next() % 10) as u32;
            // The first seven steps ensure coverage; subsequent operation kinds
            // and every index/value come from the reproducible generator.
            let operation = if step < 7 { step } else { next() % 7 };
            match operation {
                0 => {
                    sum += a[i];
                    source.push_str(&format!("sum = sum + a[{i}_usize + 0_usize]; "));
                }
                1 => {
                    let mut copy = a.clone();
                    copy[i] = x;
                    a = copy;
                    source.push_str(&format!("a[{i}_usize] = {x}_u32; "));
                }
                2 => {
                    b = a.clone();
                    source.push_str("b = a; ");
                }
                3 => {
                    let mut parameter = a.clone();
                    parameter[i] = x;
                    sum += parameter[i];
                    source.push_str(&format!("sum = sum + by_value(a, {i}_usize, {x}_u32); "));
                }
                4 => {
                    let mut copy = a.clone();
                    copy[i] = x;
                    a = copy;
                    source.push_str(&format!("put(inout a, {i}_usize, {x}_u32); "));
                }
                5 => {
                    let row = next() % 2;
                    let mut copy = rows.clone();
                    copy[row][i] = x;
                    rows = copy;
                    sum += rows[row][i];
                    source.push_str(&format!("rows[{row}_usize][{i}_usize] = {x}_u32; sum = sum + rows[{row}_usize][{i}_usize]; "));
                }
                _ => {
                    let mut copy = b.clone();
                    copy[i] = x;
                    b = copy;
                    sum += a[i] + b[i];
                    source.push_str(&format!(
                        "b[{i}_usize] = {x}_u32; sum = sum + a[{i}_usize] + b[{i}_usize]; "
                    ));
                }
            }
        }
        for i in 0..4 {
            sum += a[i] * 10 + b[i] + rows[0][i] + rows[1][i];
            source.push_str(&format!("sum = sum + a[{i}_usize] * 10_u32 + b[{i}_usize] + rows[0_usize][{i}_usize] + rows[1_usize][{i}_usize]; "));
        }
        source.push_str("sum }");
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source_with_compilation_limits(
                source.as_bytes(),
                target,
                CompilationLimits::ordinary_programs(),
            )
            .unwrap_or_else(|error| panic!("seed {seed}, {target:?}: {error}"));
            let input = MachineInput::new([], [], [], limits()).unwrap();
            let direct = Interpreter::new(&compiled.graph, input.clone())
                .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                .run();
            let ssa = SsaInterpreter::new(&compiled.program, input)
                .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                .run();
            assert_eq!(
                direct.semantic_observation(),
                ssa,
                "failing seed {seed}, {target:?}"
            );
            assert!(
                matches!(direct.outcome(), Some(Outcome::Return(RuntimeValue::Unsigned { value, .. })) if *value == u128::from(sum)),
                "failing seed {seed}, {target:?}: model {sum}, engines {:?}",
                direct.semantic_observation()
            );
        }
    }
}

#[test]
fn computed_element_access_has_size_independent_counters() {
    let run = |length, writes| {
        let source = format!(
            "module main; fn main() -> u32 !{{panic}} {{ var a = [0_u32; {length}]; var i = 0_usize; while i < {writes}_usize {{ a[i] = 7_u32; let seen = a[i + 0_usize]; i = i + 1_usize; }}; a[0_usize] }}"
        );
        let compiled = compile_source_with_compilation_limits(
            source.as_bytes(),
            TargetPointerWidth::W64,
            CompilationLimits::ordinary_programs(),
        )
        .unwrap();
        let input = MachineInput::new([], [], [], limits()).unwrap();
        let direct = Interpreter::new(&compiled.graph, input.clone())
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run();
        assert!(direct.complete(), "{:?}", direct.semantic_observation());
        let (ssa, ssa_audit) = SsaInterpreter::new(&compiled.program, input)
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run_with_audit();
        assert_eq!(direct.semantic_observation(), ssa);
        assert!(
            matches!(direct.outcome(), Some(Outcome::Return(RuntimeValue::Unsigned { value, .. })) if *value == if writes == 0 { 0 } else { 7 })
        );
        (
            direct.audit().transitions(),
            direct.audit().value_elements(),
            ssa_audit,
        )
    };
    let mut deltas = Vec::new();
    for length in [1_000, 1_000_000] {
        let creation = run(length, 0);
        let writes = run(length, 10);
        let delta = (
            writes.0 - creation.0,
            writes.1 - creation.1,
            writes.2.transitions - creation.2.transitions,
            writes.2.peak_value_elements - creation.2.peak_value_elements,
        );
        assert_eq!(writes.2.array_copies, 0, "{length}: {writes:?}");
        eprintln!("reference {length}: creation {creation:?}, ten writes/readbacks {delta:?}");
        deltas.push(delta);
    }
    assert_eq!(deltas[0], deltas[1]);
}

#[test]
fn snapshot_element_access_charges_do_not_scale_with_array_size() {
    let mut deltas = Vec::new();
    for length in [1000, 1_000_000] {
        let run = |reads| {
            let source = format!(
                "module main; fn change(inout a: [u32; {length}], i: usize) -> usize !{{panic}} {{ a[i] = 7_u32; i }} fn main() -> u32 !{{panic}} {{ var a = [1_u32; {length}]; var i = 0_usize; while i < {reads}_usize {{ let old = a[change(inout a, i)]; i = i + 1_usize; }}; a[0_usize] }}"
            );
            let compiled = compile_source_with_compilation_limits(
                source.as_bytes(),
                TargetPointerWidth::W64,
                CompilationLimits::ordinary_programs(),
            )
            .unwrap();
            let input = MachineInput::new([], [], [], limits()).unwrap();
            let direct = Interpreter::new(&compiled.graph, input.clone())
                .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                .run();
            let (ssa, audit) = SsaInterpreter::new(&compiled.program, input)
                .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                .run_with_audit();
            assert_eq!(direct.semantic_observation(), ssa);
            assert!(
                matches!(direct.outcome(), Some(Outcome::Return(RuntimeValue::Unsigned { value, .. })) if *value == if reads == 0 { 1 } else { 7 })
            );
            assert_eq!(direct.audit().array_write_copies(), reads);
            assert_eq!(audit.array_copies, reads);
            (
                direct.audit().transitions(),
                direct.audit().value_elements(),
                audit.transitions,
                audit.peak_value_elements,
            )
        };
        let before = run(0);
        let after = run(10);
        let delta = (
            after.0 - before.0,
            after.1 - before.1,
            after.2 - before.2,
            after.3 - before.3,
        );
        eprintln!("snapshot {length}: ten reads/writes {delta:?}");
        deltas.push(delta);
    }
    assert_eq!(deltas[0], deltas[1], "snapshot scaling {deltas:?}");
}

#[test]
fn projected_access_has_size_independent_counters() {
    for record in [false, true] {
        let mut deltas = Vec::new();
        for length in [1000, 1_000_000] {
            let run = |writes| {
                let (definition, creation, path) = if record {
                    (
                        format!("struct Data {{ values: [u32; {length}], }}"),
                        format!("Data {{ values: [0_u32; {length}], }}"),
                        "a.values",
                    )
                } else {
                    (
                        String::new(),
                        format!("[[0_u32; {length}]; 2]"),
                        "a[0_usize]",
                    )
                };
                let source = format!(
                    "module main; {definition} fn main() -> u32 !{{panic}} {{ var a = {creation}; var i = 0_usize; while i < {writes}_usize {{ {path}[i] = 7_u32; let seen = {path}[i + 0_usize]; i = i + 1_usize; }}; {path}[0_usize] }}"
                );
                let compiled = compile_source_with_compilation_limits(
                    source.as_bytes(),
                    TargetPointerWidth::W64,
                    CompilationLimits::ordinary_programs(),
                )
                .unwrap();
                let input = MachineInput::new([], [], [], limits()).unwrap();
                let direct = Interpreter::new(&compiled.graph, input.clone())
                    .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                    .run();
                let (ssa, audit) = SsaInterpreter::new(&compiled.program, input)
                    .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                    .run_with_audit();
                assert_eq!(direct.semantic_observation(), ssa);
                assert!(
                    matches!(direct.outcome(), Some(Outcome::Return(RuntimeValue::Unsigned { value, .. })) if *value == if writes == 0 { 0 } else { 7 })
                );
                assert_eq!(direct.audit().array_write_copies(), 0);
                assert_eq!(audit.array_copies, 0);
                (
                    direct.audit().transitions(),
                    direct.audit().value_elements(),
                    audit.transitions,
                    audit.peak_value_elements,
                )
            };
            let before = run(0);
            let after = run(10);
            deltas.push((
                after.0 - before.0,
                after.1 - before.1,
                after.2 - before.2,
                after.3 - before.3,
            ));
        }
        assert_eq!(deltas[0], deltas[1], "record {record}, scaling {deltas:?}");
    }
}

#[test]
fn constant_projected_writes_require_no_panic_effect() {
    let source = b"module main; fn main() -> u32 !{} { var rows = [[1_u32, 2_u32], [3_u32, 4_u32]]; rows[0_usize][1_usize] = 9_u32; rows[0_usize][1_usize] }";
    let compiled = compile_source_with_compilation_limits(
        source,
        TargetPointerWidth::W64,
        CompilationLimits::ordinary_programs(),
    )
    .unwrap();
    let input = MachineInput::new([], [], [], limits()).unwrap();
    let direct = Interpreter::new(&compiled.graph, input.clone())
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
        .run();
    let ssa = SsaInterpreter::new(&compiled.program, input)
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
        .run();
    assert_eq!(direct.semantic_observation(), ssa);
    assert!(matches!(
        direct.outcome(),
        Some(Outcome::Return(RuntimeValue::Unsigned { value: 9, .. }))
    ));
}

#[test]
fn array_values_preserve_copies_parameters_inout_and_nested_places() {
    for (source, expected) in [
        (
            "module main; fn main() -> u32 !{panic} { var a = [1_u32, 2_u32]; var b = a; a[0_usize] = 3_u32; b[1_usize] = 4_u32; a[0_usize] * 1000_u32 + a[1_usize] * 100_u32 + b[0_usize] * 10_u32 + b[1_usize] }",
            3214,
        ),
        (
            "module main; fn change(a: [u32; 2]) -> u32 !{panic} { var b = a; b[0_usize] = 9_u32; b[0_usize] } fn main() -> u32 !{panic} { let a = [1_u32, 2_u32]; change(a) * 10_u32 + a[0_usize] }",
            91,
        ),
        (
            "module main; fn change(inout a: [u32; 2]) -> usize !{panic} { a[0_usize] = 9_u32; 0_usize } fn main() -> u32 !{panic} { var a = [1_u32, 2_u32]; let old = a[change(inout a)]; old * 10_u32 + a[0_usize] }",
            19,
        ),
        (
            "module main; fn change(inout rows: [[u32; 2]; 2]) -> usize !{panic} { rows[0_usize][1_usize] = 9_u32; 1_usize } fn main() -> u32 !{panic} { var rows = [[1_u32, 2_u32], [3_u32, 4_u32]]; let old = rows[0_usize][change(inout rows)]; old * 10_u32 + rows[0_usize][1_usize] }",
            29,
        ),
        (
            "module main; struct Data { values: [u32; 2], } fn change(inout d: Data) -> usize !{panic} { d.values[1_usize] = 9_u32; 1_usize } fn main() -> u32 !{panic} { var d = Data { values: [1_u32, 2_u32], }; let old = d.values[change(inout d)]; old * 10_u32 + d.values[1_usize] }",
            29,
        ),
        (
            "module main; fn main() -> u32 !{panic} { var rows = [[1_u32, 2_u32], [3_u32, 4_u32]]; let saved = rows; rows[0_usize][1_usize] = 9_u32; rows[0_usize][1_usize] * 10_u32 + saved[0_usize][1_usize] }",
            92,
        ),
        (
            "module main; struct Data { values: [u32; 2], other: u32, } fn main() -> u32 !{panic} { var d = Data { values: [1_u32, 2_u32], other: 3_u32, }; let saved = d; d.values[1_usize] = 9_u32; d.values[1_usize] * 100_u32 + saved.values[1_usize] * 10_u32 + d.other }",
            923,
        ),
        (
            "module main; fn main() -> u32 !{panic} { var a = [0_u32; 3]; var i = 0_usize; while i < 3_usize { a[i] = 7_u32; i = i + 1_usize; }; a[0_usize] + a[1_usize] + a[2_usize] }",
            21,
        ),
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source_with_compilation_limits(
                source.as_bytes(),
                target,
                CompilationLimits::ordinary_programs(),
            )
            .unwrap_or_else(|error| panic!("{source}: {error}"));
            let input = MachineInput::new([], [], [], limits()).unwrap();
            let direct = Interpreter::new(&compiled.graph, input.clone())
                .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                .run();
            assert_eq!(
                direct.semantic_observation(),
                SsaInterpreter::new(&compiled.program, input)
                    .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                    .run(),
                "{source}"
            );
            assert!(
                matches!(direct.outcome(), Some(Outcome::Return(RuntimeValue::Unsigned { value, .. })) if *value == expected),
                "{source}: {:?}",
                direct.semantic_observation()
            );
        }
    }
}

#[test]
fn writing_every_element_of_a_million_element_array_makes_no_storage_copies() {
    let source = b"module main; fn main() -> u8 !{panic} { var a = [0_u8; 1000000]; var i = 0_usize; while i < 1000000_usize { a[i] = 7_u8; i = i + 1_usize; }; a[999999_usize] }";
    let compiled = compile_source_with_compilation_limits(
        source,
        TargetPointerWidth::W64,
        CompilationLimits::ordinary_programs(),
    )
    .unwrap();
    let input = MachineInput::new([], [], [], limits()).unwrap();
    let direct = Interpreter::new(&compiled.graph, input.clone())
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
        .run();
    let (ssa, audit) = SsaInterpreter::new(&compiled.program, input)
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
        .run_with_audit();
    assert_eq!(direct.semantic_observation(), ssa);
    assert!(matches!(
        direct.outcome(),
        Some(Outcome::Return(RuntimeValue::Unsigned { value: 7, .. }))
    ));
    assert_eq!(direct.audit().array_write_copies(), 0);
    assert_eq!(audit.array_copies, 0);
    eprintln!(
        "million-element loop: reference {:?}, SSA {audit:?}",
        direct.audit()
    );
}

#[test]
fn inout_array_writes_do_not_copy_checkpoint_or_caller_storage() {
    let source = b"module main; fn fill(inout a: [u8; 1000]) -> unit !{panic} { var i = 0_usize; while i < 1000_usize { a[i] = 7_u8; i = i + 1_usize; }; } fn main() -> u8 !{panic} { var a = [0_u8; 1000]; fill(inout a); a[999_usize] }";
    let compiled = compile_source_with_compilation_limits(
        source,
        TargetPointerWidth::W64,
        CompilationLimits::ordinary_programs(),
    )
    .unwrap();
    let input = MachineInput::new([], [], [], limits()).unwrap();
    let direct = Interpreter::new(&compiled.graph, input.clone())
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
        .run();
    let (ssa, audit) = SsaInterpreter::new(&compiled.program, input)
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
        .run_with_audit();
    assert_eq!(direct.semantic_observation(), ssa);
    assert!(matches!(
        direct.outcome(),
        Some(Outcome::Return(RuntimeValue::Unsigned { value: 7, .. }))
    ));
    assert_eq!(direct.audit().array_write_copies(), 0);
    assert_eq!(audit.array_copies, 0, "{audit:?}");
}

#[test]
fn nested_inout_write_preserves_the_checkpoint_at_each_ssa_transition() {
    use anvl_runtime::{EvaluationLimit, IntegerWidth};
    let byte = |value| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    };
    let rows = |changed| {
        RuntimeValue::Array(
            vec![
                RuntimeValue::Array(vec![byte(1), byte(if changed { 7 } else { 2 })].into()),
                RuntimeValue::Array(vec![byte(3), byte(4)].into()),
            ]
            .into(),
        )
    };
    let source = b"module main; fn main(inout rows: [[u8; 2]; 2]) -> u8 !{panic} { rows[0_usize][1_usize] = 7_u8; rows[1_usize][2_usize] = 9_u8; 0_u8 }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source_with_compilation_limits(
            source,
            target,
            CompilationLimits::ordinary_programs(),
        )
        .unwrap();
        let input = MachineInput::new([rows(false)], [], [], limits()).unwrap();
        let direct = Interpreter::new(&compiled.graph, input.clone())
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run();
        let ssa = SsaInterpreter::new(&compiled.program, input)
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run();
        assert_eq!(direct.semantic_observation(), ssa);
        assert_eq!(direct.inout_outputs(), &[rows(true)]);
        assert!(
            matches!(direct.outcome(), Some(Outcome::Panic(info)) if info.payload() == &anvl_runtime::PanicPayload::Bounds)
        );
        for steps in 0..=9 {
            let input =
                MachineInput::new([rows(false)], [], [], limits().with_transitions(steps)).unwrap();
            let stopped = SsaInterpreter::new(&compiled.program, input)
                .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                .run();
            assert_eq!(stopped.limit(), Some(EvaluationLimit::Transitions));
            // RHS + first index + bounds/switch + second index + bounds/switch
            // + update = 8 steps. The ninth selects success and commits inout.
            assert_eq!(
                stopped.inout_outputs(),
                &[rows(steps == 9)],
                "{target:?}, step {steps}"
            );
        }
    }
}

#[test]
fn v2_stopped_nested_inout_calls_report_valid_current_entry_values() {
    use anvl_runtime::{EvaluationLimit, IntegerWidth};
    let array = |first| {
        RuntimeValue::Array(
            vec![
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: first,
                },
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value: 2,
                },
            ]
            .into(),
        )
    };
    let source = b"module main; fn stay(inout a: [u8; 2]) -> unit !{panic} { a[0_usize] = 7_u8; while true { 0_u8; }; } fn main(inout a: [u8; 2]) -> unit !{panic} { stay(inout a); }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source_with_compilation_limits(
            source,
            target,
            CompilationLimits::ordinary_programs(),
        )
        .unwrap();
        let input = MachineInput::new([array(1)], [], [], limits().with_transitions(100)).unwrap();
        let direct = Interpreter::new(&compiled.graph, input.clone())
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run();
        let ssa = SsaInterpreter::new(&compiled.program, input)
            .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
            .run();
        assert_eq!(direct.semantic_observation(), ssa);
        assert_eq!(direct.limit(), Some(EvaluationLimit::Transitions));
        assert_eq!(direct.inout_outputs(), &[array(7)]);
    }
}

#[test]
fn v2_recursive_permuted_inout_calls_preserve_values_and_stopped_outputs() {
    use anvl_runtime::{EvaluationLimit, IntegerWidth};
    let array = |values: [u128; 2]| {
        RuntimeValue::Array(
            values
                .map(|value| RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value,
                })
                .into(),
        )
    };
    for (inner, outer, expected, stopped) in [
        ("9_u8", "tag", [[2, 4], [3, 9]], false),
        ("9_u8", "while true { 0_u8; }; tag", [[2, 4], [3, 9]], true),
        ("while true { 0_u8; }; 9_u8", "tag", [[1, 4], [3, 8]], true),
    ] {
        let source = format!(
            "module main; fn walk(inout a: [u8; 2], inout b: [u8; 2], depth: u8) -> u8 !{{panic}} {{ if depth == 0_u8 {{ a[0_usize] = 3_u8; b[1_usize] = 4_u8; {inner} }} else {{ let tag = walk(inout b, inout a, 0_u8); a[0_usize] = a[0_usize] + 1_u8; b[1_usize] = b[1_usize] + 1_u8; {outer} }} }} fn main(inout left: [u8; 2], inout right: [u8; 2]) -> u8 !{{panic}} {{ walk(inout left, inout right, 1_u8) }}"
        );
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source_with_compilation_limits(
                source.as_bytes(),
                target,
                CompilationLimits::ordinary_programs(),
            )
            .unwrap();
            let input = MachineInput::new(
                [array([1, 2]), array([7, 8])],
                [],
                [],
                limits().with_transitions(200),
            )
            .unwrap();
            let direct = Interpreter::new(&compiled.graph, input.clone())
                .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                .run();
            let ssa = SsaInterpreter::new(&compiled.program, input)
                .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
                .run();
            assert_eq!(
                direct.semantic_observation(),
                ssa,
                "{target:?}, {inner}, {outer}"
            );
            assert_eq!(direct.inout_outputs(), &expected.map(array));
            assert_eq!(
                direct.limit(),
                stopped.then_some(EvaluationLimit::Transitions)
            );
        }
    }
}
