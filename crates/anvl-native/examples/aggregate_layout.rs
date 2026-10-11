//! Actual log-source type admission and LLVM layout probes, not app execution.
use anvl_elaborate::{
    CompilationLimits, ElaborationLimits, compile_source_with_admission_and_compilation_limits,
};
use anvl_native::{
    admit,
    layout::{MEMORY_VERSION, MemoryLayout, layout_for},
    scalar::DATA_LAYOUT,
    toolchain::{OptimizationLevel, Toolchain},
};
use anvl_runtime::{ParameterMode, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits, SemanticLimits};
use anvl_ssa::SsaType;
use anvl_type::{CanonicalType, TypeLimits};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fmt::Write, fs, path::PathBuf};

const PLAN: &str = include_str!("../../../experiments/log-cli-001/native-layout-part27-plan.json");
const KERNEL: &str = include_str!("../../../examples/log-analysis/kernel.anvl");

fn budget() -> AdmissionBudget {
    // Existing group_indexed/log003 diagnostic allowance, not product defaults.
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}
fn compilation_limits() -> CompilationLimits {
    // Reuse existing log003_kernel.rs diagnostic settings exactly.
    CompilationLimits {
        semantic: SemanticLimits::new(
            64, 4096, 4096, 131_072, 4096, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512, 524_288,
        )
        .unwrap(),
        type_check: TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 262_144).unwrap(),
        elaboration: ElaborationLimits::new(64, 8192, 128),
        ..CompilationLimits::default()
    }
}
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn probe(layouts: &[&MemoryLayout], variant: &str) -> String {
    let mut queries = vec![];
    for layout in layouts {
        let ty = match variant {
            "widened-byte-fault" => layout.llvm_type().replace("i8", "i64"),
            "packed-record-fault" => layout.llvm_type().replace("{ ", "<{ ").replace(" }", " }>"),
            _ => layout.llvm_type().to_owned(),
        };
        // No inbounds/no-wrap flags: these constants compute offsets from null,
        // never access memory and are not source guest pointers or load probes.
        queries.push(format!(
            "ptrtoint (ptr getelementptr ({ty}, ptr null, i64 1) to i64)"
        ));
        queries.push(format!(
            "ptrtoint (ptr getelementptr ({{ i8, {ty} }}, ptr null, i64 0, i32 1) to i64)"
        ));
        for index in 0..layout.fields().len() {
            queries.push(format!(
                "ptrtoint (ptr getelementptr ({ty}, ptr null, i64 0, i32 {index}) to i64)"
            ));
        }
        if layout.element().is_some() {
            queries.push(format!(
                "ptrtoint (ptr getelementptr ({ty}, ptr null, i64 0, i64 1) to i64)"
            ));
        }
    }
    assert_eq!(queries.len(), 43);
    let mut ir = format!(
        "; {MEMORY_VERSION} qualification only, not source emission\ntarget datalayout = \"{DATA_LAYOUT}\"\ntarget triple = \"{}\"\ndefine void @anvl_entry_v1(ptr %out, i64 %a0, i64 %a1, i64 %a2) {{\nentry:\n  %out_value = getelementptr i64, ptr %out, i64 1\n  %out_reserved = getelementptr i64, ptr %out, i64 2\n  store i64 0, ptr %out_reserved, align 8\n  switch i64 %a0, label %invalid [\n",
        anvl_native::TARGET_TRIPLE
    );
    for index in 0..queries.len() {
        writeln!(ir, "    i64 {index}, label %q{index}").unwrap();
    }
    ir.push_str("  ]\ninvalid:\n  store i64 2, ptr %out, align 8\n  store i64 0, ptr %out_value, align 8\n  ret void\n");
    for (index, value) in queries.iter().enumerate() {
        writeln!(ir,"q{index}:\n  store i64 0, ptr %out, align 8\n  store i64 {value}, ptr %out_value, align 8\n  ret void").unwrap();
    }
    ir.push_str("}\n");
    ir
}

fn main() {
    let directory = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .expect("fresh absolute test directory"),
    )
    .canonicalize()
    .unwrap();
    assert!(fs::read_dir(&directory).unwrap().next().is_none());
    let plan: Value = serde_json::from_str(PLAN).unwrap();
    assert_eq!(KERNEL.matches("fn main(").count(), 1);
    let source = format!(
        "{}\n{}\n{}",
        KERNEL.replace("fn main(", "fn decimal_entry("),
        plan["grouping_entry"].as_str().unwrap(),
        plan["layout_roots"].as_str().unwrap()
    );
    let mut source_budget = budget();
    let compiled = compile_source_with_admission_and_compilation_limits(
        source.as_bytes(),
        TargetPointerWidth::W64,
        &mut source_budget,
        compilation_limits(),
    )
    .unwrap();
    let native = admit(compiled.program, &mut source_budget).unwrap();
    assert_eq!(native.program().functions().len(), 41);
    let candidates = native
        .program()
        .functions()
        .iter()
        .filter(|function| {
            let signature = function.function().signature();
            signature.parameters().len() == 10
                && matches!(
                    &signature.parameters()[0],
                    SsaType::Language(CanonicalType::Nominal { .. })
                )
                && signature
                    .parameter_modes()
                    .iter()
                    .all(|mode| *mode == ParameterMode::Read)
        })
        .collect::<Vec<_>>();
    let [collector] = candidates.as_slice() else {
        panic!("unique admitted layout-root collector");
    };
    let mut layout_budget = budget();
    let layouts = collector
        .function()
        .signature()
        .parameters()
        .iter()
        .map(|ty| {
            let SsaType::Language(ty) = ty else {
                panic!("language root");
            };
            layout_for(&native, ty, &mut layout_budget).unwrap()
        })
        .collect::<Vec<_>>();
    let mut descriptions = vec![];
    for (layout, literal) in layouts
        .iter()
        .zip(plan["literal_layouts"].as_array().unwrap())
    {
        let root = layout.root();
        let offsets = root
            .fields()
            .iter()
            .map(|field| field.offset())
            .collect::<Vec<_>>();
        let stride = root.element().map(MemoryLayout::size);
        assert_eq!(json!(root.size()), literal["size"]);
        assert_eq!(json!(root.alignment()), literal["alignment"]);
        assert_eq!(json!(offsets), literal["offsets"]);
        assert_eq!(json!(stride), literal["stride"]);
        descriptions.push(json!({"name":literal["name"],"size":root.size(),"alignment":root.alignment(),"offsets":offsets,"stride":stride,"llvm_type":root.llvm_type(),"metadata_nodes":root.node_count(),"definition":root.definition().map(|definition|definition.qualified())}));
        println!(
            "{}: size{}, align{}, stride{stride:?}, metadata{}",
            literal["name"].as_str().unwrap(),
            root.size(),
            root.alignment(),
            root.node_count()
        );
    }
    let debug = format!("{:?}", collector.function());
    fs::write(directory.join("ssa-debug.txt"), debug.as_bytes()).unwrap();
    let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let runner =
        PathBuf::from(std::env::var_os("ANVL_NATIVE_RUNNER").expect("trusted built runner"));
    let runner_sha = std::env::var("ANVL_NATIVE_RUNNER_SHA256").expect("trusted runner hash");
    let admission = directory.join("admission");
    fs::create_dir(&admission).unwrap();
    let mut tools = Toolchain::admit(&repository, &runner, &runner_sha, &admission).unwrap();
    let roots = layouts
        .iter()
        .map(|layout| layout.root())
        .collect::<Vec<_>>();
    let baseline = probe(&roots, "normal");
    let mut artifacts = vec![];
    for (name, level) in [
        ("o0", OptimizationLevel::O0),
        ("o2", OptimizationLevel::O2),
        ("widened-byte-fault", OptimizationLevel::O2),
        ("packed-record-fault", OptimizationLevel::O2),
    ] {
        let ir = probe(&roots, name);
        if name.ends_with("fault") {
            assert_ne!(ir, baseline);
        } else {
            assert_eq!(ir, baseline);
        }
        let work = directory.join(name);
        fs::create_dir(&work).unwrap();
        let object = tools.compile(&work, &ir, level).unwrap();
        artifacts.push(json!({"name":name,"level":if level==OptimizationLevel::O0 {0}else{2},"object":object,"ir_sha256":hash(ir.as_bytes()),"object_sha256":hash(&fs::read(&object).unwrap())}));
    }
    fs::write(directory.join("fixture.json"),serde_json::to_vec_pretty(&json!({"schema":"anvl-native-layout-experiment/1","memory_version":MEMORY_VERSION,"source":source,"source_sha256":hash(source.as_bytes()),"kernel_sha256":hash(KERNEL.as_bytes()),"entry":native.program().entry().qualified(),"ssa_debug_sha256":hash(debug.as_bytes()),"layouts":descriptions,"artifacts":artifacts})).unwrap()).unwrap();
    println!(
        "41 actual-source functions admitted; four LLVM layout probes ready, not ANVL aggregate execution."
    );
}
