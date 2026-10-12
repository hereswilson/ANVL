use anvl_elaborate::{
    CompilationLimits, ElaborationLimits, compile_source_with_admission,
    compile_source_with_admission_and_compilation_limits,
};
use anvl_native::{
    admit,
    emit::{EmitError, lower_scalar_with_layouts},
};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
const OLD: &str =
    include_str!("../../../experiments/log-cli-001/native-aggregate-part28-plan.json");
const PLAN: &str = include_str!("../../../experiments/log-cli-001/native-memory-part29-plan.json");
const KERNEL: &str = include_str!("../../../examples/log-analysis/kernel.anvl");

#[test]
fn actual_wide_constructor_is_refused_at_ir_limit_not_ssa_count_limits() {
    let fields = (0..64).map(|id| format!("f{id}:u8,")).collect::<String>();
    let values = (0..64).map(|id| format!("f{id}:seed,")).collect::<String>();
    for length in [512, 4000] {
        let elements = std::iter::repeat_n("item", length)
            .collect::<Vec<_>>()
            .join(",");
        let source = format!(
            "module main; struct Wide {{{fields}}} fn main(seed:u8)->u8 {{ let item=Wide{{{values}}}; let items=[{elements}]; seed }}"
        );
        let mut fuel = AdmissionBudget::new(AdmissionLimits::new(5_000_000, 100_000, 128).unwrap());
        // Diagnostic fixture profile only: ordinary frontend defaults cannot
        // admit this large source. Production limits remain unchanged.
        let limits = CompilationLimits {
            type_check: anvl_type::TypeLimits::new(
                128, 5_000_000, 20_000, 40_000, 128, 40_000, 8_388_608,
            )
            .unwrap(),
            semantic: SemanticLimits::new(
                64, 10_000, 40_000, 1_048_576, 10_000, 40_000, 64, 40_000, 4_194_304, 4_194_304,
                128, 128, 10_000, 4_194_304,
            )
            .unwrap(),
            elaboration: ElaborationLimits::new(64, 10_000, 128),
            ssa: anvl_ssa::SsaLimits::new(
                512, 512, 8192, 20_000, 4096, 8192, 40_000, 1_000_000, 10_000, 128,
            )
            .unwrap(),
            ..CompilationLimits::default()
        };
        let program = compile_source_with_admission_and_compilation_limits(
            source.as_bytes(),
            TargetPointerWidth::W64,
            &mut fuel,
            limits,
        )
        .unwrap()
        .program;
        let function = program.functions()[0].function();
        assert!(function.blocks_ref().len() < 512);
        assert!(
            function
                .blocks_ref()
                .iter()
                .map(|b| b.instructions().len())
                .sum::<usize>()
                < 4096
        );
        assert!(
            function
                .blocks_ref()
                .iter()
                .map(|b| b.parameters().len()
                    + b.instructions()
                        .iter()
                        .map(|i| i.results().len())
                        .sum::<usize>())
                .sum::<usize>()
                < 8192
        );
        assert!(
            function
                .blocks_ref()
                .iter()
                .map(|b| match b.terminator() {
                    anvl_ssa::Terminator::Jump(e) => e.arguments().len(),
                    anvl_ssa::Terminator::CheckedSwitch { success, panic, .. } =>
                        success.arguments().len() + panic.arguments().len(),
                    anvl_ssa::Terminator::Return(_) | anvl_ssa::Terminator::Panic(_) => 0,
                    other => panic!("unexpected fixture terminator: {other:?}"),
                })
                .sum::<usize>()
                < 8192
        );
        let native = admit(program, &mut fuel).unwrap();
        let result = lower_scalar_with_layouts(&native, &mut fuel);
        if length == 512 {
            assert!(result.unwrap().ir().len() < 1_048_576);
        } else {
            assert_eq!(result.unwrap_err(), EmitError::Limit);
        }
    }
}

#[test]
fn scratch_limit_accepts_four_mib_and_rejects_one_more_word() {
    // Eight independent 65,536-word roots: 8 * 65,536 * 8 = 4 MiB.
    // Both sides remain below the per-layout limit and all scalar/CFG limits.
    for extra in [false, true] {
        let roots = (0..8)
            .map(|id| format!("let a{id}=[seed;65536];"))
            .collect::<String>();
        let extra_root = if extra { "let extra=[seed;1];" } else { "" };
        let source = format!(
            "module main; fn main(seed:u64)->u64 !{{panic}} {{ {roots}{extra_root} a7[0_usize] }}"
        );
        let mut fuel = AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
        let program =
            compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
                .unwrap()
                .program;
        let native = admit(program, &mut fuel).unwrap();
        let result = lower_scalar_with_layouts(&native, &mut fuel);
        if extra {
            assert_eq!(result.unwrap_err(), EmitError::Limit);
        } else {
            let artifact = result.unwrap();
            assert_eq!(artifact.scratch_bytes(), 4_194_304);
            assert_eq!(artifact.ir().matches("alloca [65536 x i64]").count(), 8);
        }
    }
}

#[test]
fn borrowed_array_snapshots_keep_the_previous_native_scratch_requirement() {
    let source = "module main; struct Pair { left: u64, right: u64, } fn main(seed: u64) -> u64 !{panic} { let item = Pair { left: seed, right: seed, }; let items = [item; 40960]; var i = 0_usize; while i < 1_usize { let seen = items[i]; i = i + 1_usize; }; seed }";
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
    let compiled =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
            .unwrap();
    let native = admit(compiled.program, &mut fuel).unwrap();
    let artifact = lower_scalar_with_layouts(&native, &mut fuel).unwrap();
    // Constructor + header/exit parameters + entry/backedge/exit buffers:
    // six arrays * 40,960 pairs * 16 bytes = 3.75 MiB, plus small Pair slots.
    // A seventh full array for a borrowed snapshot exceeds the 4 MiB gate.
    assert_eq!(
        artifact
            .ir()
            .matches("alloca [40960 x { i64, i64 }]")
            .count(),
        6
    );
    assert!(artifact.scratch_bytes() < 4_194_304);
}

#[test]
fn full_shape_and_loop_snapshots_use_memory_not_wide_array_values() {
    let old: serde_json::Value = serde_json::from_str(OLD).unwrap();
    let plan: serde_json::Value = serde_json::from_str(PLAN).unwrap();
    for row in old["fixtures"]
        .as_array()
        .unwrap()
        .iter()
        .chain(plan["additional_fixtures"].as_array().unwrap())
    {
        let source = if row["kernel_declarations"].as_bool() == Some(true) {
            format!(
                "{}\n{}",
                KERNEL.split("fn frame_chunk(").next().unwrap(),
                row["source"].as_str().unwrap()
            )
        } else {
            row["source"].as_str().unwrap().to_owned()
        };
        let mut fuel = AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
        let program =
            compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
                .unwrap()
                .program;
        let native = admit(program, &mut fuel).unwrap();
        let artifact = lower_scalar_with_layouts(&native, &mut fuel).unwrap();
        assert_eq!(
            artifact.storage_version(),
            Some("anvl-private-native-storage/1"),
            "{}",
            row["name"]
        );
        assert!(artifact.scratch_bytes() <= 4_194_304);
        for line in artifact.ir().lines() {
            assert!(
                ![
                    "load [",
                    "store [",
                    "insertvalue [",
                    "extractvalue [",
                    "freeze ["
                ]
                .iter()
                .any(|needle| line.contains(needle)),
                "wide value: {line}"
            );
        }
    }
}

#[test]
fn cyclic_checked_aggregate_storage_has_unique_llvm_local_names() {
    let reads = (0..16)
        .map(|index| format!("let bytes{index}=rows[0_usize];"))
        .collect::<String>();
    let source = format!(
        "module main; fn main(seed:u8,n:usize)->u8 !{{panic}} {{ let rows=[[seed;256];2]; var i=0_usize; var byte=0_u8; while i<n {{ {reads} byte=bytes15[255_usize]; i=i+1_usize; }}; byte }}"
    );
    let mut fuel = AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
    let compiled =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
            .unwrap();
    let native = admit(compiled.program, &mut fuel).unwrap();
    let artifact = lower_scalar_with_layouts(&native, &mut fuel).unwrap();
    let mut names = std::collections::HashSet::new();
    for line in artifact.ir().lines() {
        if let Some((name, _)) = line.trim().split_once(" = ") {
            assert!(
                names.insert(name.to_owned()),
                "duplicate LLVM local: {name}"
            );
        }
    }
}
